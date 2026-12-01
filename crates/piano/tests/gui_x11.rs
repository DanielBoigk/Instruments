//! GUI smoke test on X11: opens the editor the way a CLAP host does — `create` for embedded X11,
//! `set_parent` with a window we own, `show` — then checks that the editor became a child of that
//! window and drew something, and that `destroy` removes it.
//!
//! Needs an X server with OpenGL, so it is ignored by default. Run it with
//! `scripts/gui-smoke-test.sh` (starts Xvfb with Mesa), or on a desktop with
//! `cargo test -p instruments-piano --test gui_x11 -- --ignored`.
//! If `GUI_SMOKE_PPM` is set, the editor's pixels are written there as a PPM image.

#![cfg(target_os = "linux")]

mod common;

use std::time::{Duration, Instant};

use clack_extensions::gui::{GuiApiType, GuiConfiguration, PluginGui, Window};
use common::load;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, CreateWindowAux, ImageFormat, MapState, WindowClass};

#[test]
#[ignore = "needs an X server with OpenGL; run scripts/gui-smoke-test.sh"]
fn editor_embeds_in_a_parent_window_and_draws() {
    let (conn, screen_num) = x11rb::connect(None).expect("X server (DISPLAY)");
    let screen = &conn.setup().roots[screen_num];
    let parent = conn.generate_id().unwrap();
    conn.create_window(
        screen.root_depth,
        parent,
        screen.root,
        0,
        0,
        800,
        400,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new().background_pixel(screen.black_pixel),
    )
    .unwrap();
    conn.map_window(parent).unwrap();
    conn.flush().unwrap();

    let (_entry, mut plugin) = load();
    let handle = plugin.plugin_handle();
    let gui = handle.get_extension::<PluginGui>().expect("gui extension");
    let config = GuiConfiguration {
        api_type: GuiApiType::X11,
        is_floating: false,
    };
    assert!(gui.is_api_supported(&handle, config));
    assert!(!gui.is_api_supported(
        &handle,
        GuiConfiguration {
            api_type: GuiApiType::X11,
            is_floating: true
        }
    ));
    gui.create(&handle, config).expect("create");
    let size = gui.get_size(&handle).expect("size");
    assert!(size.width > 0 && size.height > 0);

    // SAFETY: `parent` is a live X11 window we created and keep alive until after `destroy`.
    unsafe { gui.set_parent(&handle, Window::from_x11_handle(parent as _)) }.expect("set_parent");
    gui.show(&handle).expect("show");

    let child = wait_for(Duration::from_secs(5), || {
        let tree = conn.query_tree(parent).ok()?.reply().ok()?;
        tree.children.first().copied()
    })
    .expect("the editor window must become a child of the host's window");

    // Give egui a few frames, then read back the editor's pixels.
    std::thread::sleep(Duration::from_millis(1500));
    let geometry = conn.get_geometry(child).unwrap().reply().unwrap();
    let image = conn
        .get_image(
            ImageFormat::Z_PIXMAP,
            child,
            0,
            0,
            geometry.width,
            geometry.height,
            !0,
        )
        .unwrap()
        .reply()
        .unwrap();
    let pixels: Vec<[u8; 3]> = image
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| [p[2], p[1], p[0]])
        .collect();
    if let Ok(path) = std::env::var("GUI_SMOKE_PPM") {
        let mut ppm = format!("P6\n{} {}\n255\n", geometry.width, geometry.height).into_bytes();
        ppm.extend(pixels.iter().flatten());
        std::fs::write(path, ppm).unwrap();
    }
    let mut distinct: Vec<[u8; 3]> = pixels.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(
        distinct.len() > 8,
        "the editor should draw text and a slider, found {} distinct colours",
        distinct.len()
    );

    gui.hide(&handle).expect("hide");
    let visibility = |state| {
        wait_for(Duration::from_secs(5), || {
            let attrs = conn.get_window_attributes(child).ok()?.reply().ok()?;
            (attrs.map_state == state).then_some(())
        })
    };
    assert!(
        visibility(MapState::UNMAPPED).is_some(),
        "hide must unmap the child"
    );
    gui.show(&handle).expect("show again");
    assert!(
        visibility(MapState::VIEWABLE).is_some(),
        "show must remap the child"
    );

    gui.destroy(&handle);
    let gone = wait_for(Duration::from_secs(5), || {
        let tree = conn.query_tree(parent).ok()?.reply().ok()?;
        tree.children.is_empty().then_some(())
    });
    assert!(gone.is_some(), "destroy must remove the editor window");
}

fn wait_for<T>(timeout: Duration, mut f: impl FnMut() -> Option<T>) -> Option<T> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if let Some(v) = f() {
            return Some(v);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}
