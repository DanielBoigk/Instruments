//! GUI smoke test on X11: opens the editor the way a CLAP host does — `create` for embedded X11,
//! `set_parent` with a window we own, `show` — then checks that the editor became a child of that
//! window and drew something, and that `destroy` removes it.
//!
//! Needs an X server with OpenGL, so it is ignored by default. Run it with
//! `scripts/gui-smoke-test.sh` (starts Xvfb with Mesa), or on a desktop with
//! `cargo test -p instruments-piano --test gui_x11 -- --ignored`.
//! If `GUI_SMOKE_PPM` is set, the sounding chord is captured as a PPM image.
//! Use `GUI_SMOKE_THEME=light|dark` to select the project theme, and optionally
//! `GUI_SMOKE_SCALE=1|1.5|2` to set the CLAP scale (on Xvfb). `GUI_SMOKE_SIZE=WxH` (logical
//! points) resizes the open editor through `set_size` before the capture (T-045).

#![cfg(target_os = "linux")]

mod common;

use std::time::{Duration, Instant};

use clack_extensions::gui::{GuiApiType, GuiConfiguration, PluginGui, Window};
use clack_extensions::state::PluginState;
use clack_host::events::event_types::{MidiEvent, NoteOffEvent, NoteOnEvent};
use clack_host::prelude::*;
use clack_host::process::StartedPluginAudioProcessor;
use common::{Host, HostAudio, load};
use instruments_params::{Snapshot, Theme};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, CreateWindowAux, ImageFormat, MapState, WindowClass};

#[test]
#[ignore = "needs an X server with OpenGL; run scripts/gui-smoke-test.sh"]
fn editor_embeds_in_a_parent_window_and_draws() {
    let theme = match std::env::var("GUI_SMOKE_THEME").as_deref() {
        Ok("light") => Theme::Light,
        Ok("dark") => Theme::Dark,
        Ok("system") | Err(std::env::VarError::NotPresent) => Theme::System,
        _ => panic!("GUI_SMOKE_THEME must be system, light or dark"),
    };
    let scale = match std::env::var("GUI_SMOKE_SCALE").as_deref() {
        Ok("1") | Err(std::env::VarError::NotPresent) => 1.0,
        Ok("1.5") => 1.5,
        Ok("2") => 2.0,
        _ => panic!("GUI_SMOKE_SCALE must be 1, 1.5 or 2"),
    };
    let logical = match std::env::var("GUI_SMOKE_SIZE") {
        Err(std::env::VarError::NotPresent) => None,
        Ok(text) => {
            let (width, height) = text.split_once('x').expect("GUI_SMOKE_SIZE must be WxH");
            Some((
                width.parse::<f64>().expect("width"),
                height.parse::<f64>().expect("height"),
            ))
        }
        Err(error) => panic!("GUI_SMOKE_SIZE: {error}"),
    };
    let physical = |(width, height): (f64, f64)| ((width * scale) as u16, (height * scale) as u16);
    let initial_size = physical((720.0, 400.0));
    let expected_size = logical.map_or(initial_size, physical);
    let (conn, screen_num) = x11rb::connect(None).expect("X server (DISPLAY)");
    let screen = &conn.setup().roots[screen_num];
    let parent = conn.generate_id().unwrap();
    conn.create_window(
        screen.root_depth,
        parent,
        screen.root,
        0,
        0,
        expected_size.0.max(initial_size.0),
        expected_size.1.max(initial_size.1),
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
    let state = handle
        .get_extension::<PluginState>()
        .expect("state extension");
    let bytes = Snapshot {
        params: Vec::new(),
        model: None,
        theme,
        editor_size: None,
        tuning: None,
    }
    .to_state()
    .unwrap();
    state
        .load(&handle, &mut bytes.as_slice())
        .expect("load editor theme");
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
    gui.set_scale(&handle, scale).expect("set scale");
    let size = gui.get_size(&handle).expect("size");
    assert_eq!(
        (size.width, size.height),
        (u32::from(initial_size.0), u32::from(initial_size.1))
    );
    assert!(gui.can_resize(&handle));

    // SAFETY: `parent` is a live X11 window we created and keep alive until after `destroy`.
    unsafe { gui.set_parent(&handle, Window::from_x11_handle(parent as _)) }.expect("set_parent");
    gui.show(&handle).expect("show");

    let child = wait_for(Duration::from_secs(5), || {
        let tree = conn.query_tree(parent).ok()?.reply().ok()?;
        tree.children.first().copied()
    })
    .expect("the editor window must become a child of the host's window");

    if expected_size != initial_size {
        // Resize the open editor as a host does after the user dragged its frame.
        let size = clack_extensions::gui::GuiSize {
            width: u32::from(expected_size.0),
            height: u32::from(expected_size.1),
        };
        let adjusted = gui.adjust_size(&handle, size).expect("adjust_size");
        assert_eq!((adjusted.width, adjusted.height), (size.width, size.height));
        gui.set_size(&handle, adjusted).expect("set_size");
        let resized = wait_for(Duration::from_secs(5), || {
            let geometry = conn.get_geometry(child).ok()?.reply().ok()?;
            ((geometry.width, geometry.height) == expected_size).then_some(())
        });
        assert!(resized.is_some(), "set_size must resize the editor window");
        let size = gui.get_size(&handle).expect("size");
        assert_eq!(
            (size.width, size.height),
            (u32::from(expected_size.0), u32::from(expected_size.1))
        );
    }

    // Check that the editor is drawable while the host is processing a chord.
    let resized_at = Instant::now();
    let processor = play_chord(&mut plugin);
    // After a resize the first frame at the new size can come late (debug build, software
    // OpenGL on Xvfb: ~0.5 s): wait until the right edge, outside the old size, is drawn.
    let drawn = wait_for(Duration::from_secs(5), || {
        let (width, height) = expected_size;
        let pixel = conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                child,
                width as i16 - 4,
                height as i16 / 2,
                1,
                1,
                !0,
            )
            .ok()?
            .reply()
            .ok()?;
        (pixel.data[..3] != [0, 0, 0]).then_some(())
    });
    assert!(drawn.is_some(), "the editor must draw at its new size");
    if expected_size != initial_size {
        eprintln!(
            "first frame at the new size within {:?}",
            resized_at.elapsed()
        );
    }
    let geometry = conn.get_geometry(child).unwrap().reply().unwrap();
    assert_eq!((geometry.width, geometry.height), expected_size);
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
    let surface = match theme {
        Theme::System => None,
        Theme::Light => Some([0xfa, 0xfa, 0xf9]),
        Theme::Dark => Some([0x0a, 0x0a, 0x0a]),
    };
    if let Some(surface) = surface {
        assert!(
            pixels.iter().filter(|pixel| **pixel == surface).count() > pixels.len() / 4,
            "the editor should draw the surface colour for {theme:?}"
        );
    }
    let mut distinct: Vec<[u8; 3]> = pixels.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(
        distinct.len() > 8,
        "the editor should draw text and a slider, found {} distinct colours",
        distinct.len()
    );

    plugin.deactivate(processor.stop_processing());
    let handle = plugin.plugin_handle();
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

fn play_chord(plugin: &mut PluginInstance<Host>) -> StartedPluginAudioProcessor<Host> {
    const BLOCK: usize = 480;
    let config = PluginAudioConfiguration {
        sample_rate: 48_000.0,
        min_frames_count: 1,
        max_frames_count: BLOCK as u32,
    };
    let mut processor = plugin
        .activate(|_, _| HostAudio, config)
        .unwrap()
        .start_processing()
        .unwrap();

    let mut chord = EventBuffer::with_capacity(8);
    chord.push(&MidiEvent::new(0, 0, [0xB0, 64, 127]));
    for key in [36u16, 48, 60, 64, 67, 72] {
        chord.push(&NoteOnEvent::new(0, Pckn::new(0u16, 0u16, key, 0u32), 0.8));
    }
    let mut release = EventBuffer::with_capacity(2);
    for key in [48u16, 64] {
        release.push(&NoteOffEvent::new(0, Pckn::new(0u16, 0u16, key, 0u32), 0.0));
    }
    let empty = EventBuffer::new();
    let mut out = [[0.0f32; BLOCK]; 2];
    let mut ports = AudioPorts::with_capacity(2, 1);
    let mut output_events = EventBuffer::with_capacity(8);
    let inputs = InputAudioBuffers::empty();
    let start = Instant::now();
    for block in 0..40 {
        let input = match block {
            0 => &chord,
            20 => &release,
            _ => &empty,
        };
        let mut outputs = ports.with_output_buffers([AudioPortBuffer {
            channels: AudioPortBufferType::f32_output_only(
                out.iter_mut().map(|b| b.as_mut_slice()),
            ),
            latency: 0,
        }]);
        processor
            .process(
                &inputs,
                &mut outputs,
                &input.as_input(),
                &mut output_events.as_output(),
                None,
                None,
            )
            .unwrap();
        let next = start + Duration::from_millis((block + 1) * 10);
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    assert!(
        out.iter()
            .all(|ch| ch.iter().any(|sample| sample.abs() > 0.001))
    );
    processor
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
