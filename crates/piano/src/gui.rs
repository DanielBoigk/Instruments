//! The plugin GUI: egui through egui-baseview, embedded in the window the host provides
//! (ADR-0006). It talks to the audio thread only through `SharedParams` atomics.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use clack_extensions::gui::{GuiApiType, GuiConfiguration, GuiSize, PluginGuiImpl, Window};
use clack_plugin::prelude::*;
use egui_baseview::baseview::dpi::LogicalSize;
use egui_baseview::{EguiWindow, EguiWindowSettings, RepaintNotifier};

use instruments_params::Scale;

use crate::params::{GAIN, SharedParams};
use crate::{PianoMainThread, request_parameter_flush};

/// Logical size of the editor window.
const WIDTH: u32 = 460;
const HEIGHT: u32 = 200;

/// An open editor window.
pub struct PianoGui<'host> {
    window: egui_baseview::baseview::Window,
    repaint: RepaintNotifier,
    params: Arc<SharedParams>,
    host: EditorHost<'host>,
}

impl<'host> PianoGui<'host> {
    fn open(
        parent: Window<'_, '_>,
        params: &Arc<SharedParams>,
        attribution: String,
        scale: f64,
        host: HostSharedHandle<'host>,
    ) -> Result<Self, PluginError> {
        let repaint = RepaintNotifier::new();
        let settings = EguiWindowSettings::new()
            .with_title(crate::PLUGIN_NAME)
            .with_size(LogicalSize::new(WIDTH as f64, HEIGHT as f64))
            .with_parent(&parent)
            .with_fallback_scale_factor(scale)
            .with_repaint_notifier(repaint.clone())
            .with_repaint_poll_interval(Duration::from_millis(30));
        let host = EditorHost::new(host);
        let app = EditorApp {
            host: Arc::clone(&host.handle),
            params: Arc::clone(params),
            attribution,
        };
        // The host only sees a generic error; print the cause for its log (main thread, not
        // the audio thread, so writing to stderr is fine here).
        let window = EguiWindow::create(settings, app).map_err(|e| {
            eprintln!(
                "{}: could not open the editor window: {e:?}",
                crate::PLUGIN_NAME
            );
            PluginError::Message("Could not open the editor window")
        })?;
        Ok(Self {
            window,
            repaint,
            host,
            params: Arc::clone(params),
        })
    }

    /// Asks the window to redraw (e.g. after automation changed a parameter).
    pub fn request_repaint(&self) {
        self.repaint.request_repaint();
    }
}

impl Drop for PianoGui<'_> {
    fn drop(&mut self) {
        let mut gesture_changed = false;
        for param in self.params.store.cells() {
            gesture_changed |= param.set_gesture(false);
        }
        if gesture_changed {
            request_flush(&self.host.handle);
        }
    }
}

/// Keeps the CLAP callback available only for the lifetime of the owning editor.
struct EditorHost<'host> {
    handle: Arc<Mutex<Option<HostSharedHandle<'static>>>>,
    lifetime: PhantomData<HostSharedHandle<'host>>,
}

impl<'host> EditorHost<'host> {
    fn new(host: HostSharedHandle<'host>) -> Self {
        // SAFETY: this private handle is accessed only while holding its mutex. Drop clears it
        // before the plugin can be destroyed, including if window creation fails.
        let host = unsafe { host.with_arbitrary_lifetime() };
        Self {
            handle: Arc::new(Mutex::new(Some(host))),
            lifetime: PhantomData,
        }
    }
}

impl Drop for EditorHost<'_> {
    fn drop(&mut self) {
        self.handle.lock().unwrap().take();
    }
}

fn request_flush(handle: &Mutex<Option<HostSharedHandle<'static>>>) {
    if let Some(host) = handle.lock().unwrap().as_ref() {
        request_parameter_flush(host);
    }
}

/// The egui application: draws the controls every frame from the shared parameter values.
struct EditorApp {
    host: Arc<Mutex<Option<HostSharedHandle<'static>>>>,
    params: Arc<SharedParams>,
    /// The model's attribution line (CC BY; T-009 D4).
    attribution: String,
}

impl egui_baseview::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut egui_baseview::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(crate::PLUGIN_NAME);
            ui.label("Work in progress: modal piano, stage 1.");
            ui.small(&self.attribution);
            ui.add_space(8.0);

            let gain = &self.params.store.cells()[GAIN];
            let desc = gain.desc();
            let mut value = gain.value();
            let slider = ui.add(
                egui::Slider::new(&mut value, desc.min..=desc.max)
                    .text(desc.name)
                    .logarithmic(desc.scale == Scale::Log)
                    .fixed_decimals(desc.decimals)
                    .custom_formatter(|value, _| {
                        let mut text = String::new();
                        desc.format(value, &mut text)
                            .expect("formatting into a String");
                        text
                    })
                    .custom_parser(|text| desc.parse(text)),
            );
            if slider.changed() {
                gain.set_from_gui(value);
            }
            let gesture_changed =
                gain.set_gesture(slider.is_pointer_button_down_on() || slider.dragged());
            if slider.changed() || gesture_changed {
                request_flush(&self.host);
            }
        });
    }
}

impl PluginGuiImpl for PianoMainThread<'_> {
    fn is_api_supported(&self, configuration: GuiConfiguration) -> bool {
        GuiApiType::default_for_current_platform() == Some(configuration.api_type)
            && !configuration.is_floating
    }

    fn get_preferred_api(&self) -> Option<GuiConfiguration<'_>> {
        Some(GuiConfiguration {
            api_type: GuiApiType::default_for_current_platform()?,
            is_floating: false,
        })
    }

    fn create(&self, configuration: GuiConfiguration) -> Result<(), PluginError> {
        if self.is_api_supported(configuration) {
            Ok(())
        } else {
            Err(PluginError::Message(
                "Only embedded windows of the platform's API are supported",
            ))
        }
    }

    fn destroy(&self) {
        drop(self.gui.take());
    }

    fn set_scale(&self, scale: f64) -> Result<(), PluginError> {
        self.gui_scale.set(scale);
        Ok(())
    }

    fn get_size(&self) -> Option<GuiSize> {
        // CLAP sizes are physical pixels on Windows/X11 and logical points on macOS.
        let scale = if cfg!(target_os = "macos") {
            1.0
        } else {
            self.gui_scale.get()
        };
        Some(GuiSize {
            width: (WIDTH as f64 * scale).round() as u32,
            height: (HEIGHT as f64 * scale).round() as u32,
        })
    }

    fn can_resize(&self) -> bool {
        false
    }

    fn set_size(&self, _size: GuiSize) -> Result<(), PluginError> {
        Err(PluginError::Message("The editor has a fixed size"))
    }

    fn set_parent(&self, window: Window) -> Result<(), PluginError> {
        let gui = PianoGui::open(
            window,
            &self.shared.params,
            crate::model::attribution(self.shared.model),
            self.gui_scale.get(),
            self.host.shared(),
        )?;
        self.gui.replace(Some(gui));
        Ok(())
    }

    fn set_transient(&self, _window: Window) -> Result<(), PluginError> {
        Ok(())
    }

    fn show(&self) -> Result<(), PluginError> {
        let gui = self.gui.borrow();
        let gui = gui
            .as_ref()
            .ok_or(PluginError::Message("Editor has no parent"))?;
        gui.window
            .show()
            .map_err(|_| PluginError::Message("Could not show the editor window"))?;
        gui.request_repaint();
        Ok(())
    }

    fn hide(&self) -> Result<(), PluginError> {
        let gui = self.gui.borrow();
        let gui = gui
            .as_ref()
            .ok_or(PluginError::Message("Editor has no parent"))?;
        gui.window
            .hide()
            .map_err(|_| PluginError::Message("Could not hide the editor window"))
    }
}
