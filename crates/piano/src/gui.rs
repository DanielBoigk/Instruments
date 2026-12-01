//! The plugin GUI: egui through egui-baseview, embedded in the window the host provides
//! (ADR-0006). It talks to the audio thread only through `SharedParams` atomics.

use std::sync::Arc;
use std::time::Duration;

use clack_extensions::gui::{GuiApiType, GuiConfiguration, GuiSize, PluginGuiImpl, Window};
use clack_plugin::prelude::*;
use egui_baseview::baseview::dpi::LogicalSize;
use egui_baseview::{EguiWindow, EguiWindowSettings, RepaintNotifier};

use crate::PianoMainThread;
use crate::params::{GAIN_MAX_DB, GAIN_MIN_DB, SharedParams};

/// Logical size of the editor window.
const WIDTH: u32 = 460;
const HEIGHT: u32 = 200;

/// An open editor window.
pub struct PianoGui {
    window: egui_baseview::baseview::Window,
    repaint: RepaintNotifier,
    params: Arc<SharedParams>,
}

impl PianoGui {
    fn open(
        parent: Window<'_, '_>,
        params: &Arc<SharedParams>,
        attribution: String,
        scale: f64,
    ) -> Result<Self, PluginError> {
        let repaint = RepaintNotifier::new();
        let settings = EguiWindowSettings::new()
            .with_title(crate::PLUGIN_NAME)
            .with_size(LogicalSize::new(WIDTH as f64, HEIGHT as f64))
            .with_parent(&parent)
            .with_fallback_scale_factor(scale)
            .with_repaint_notifier(repaint.clone())
            .with_repaint_poll_interval(Duration::from_millis(30));
        let app = EditorApp {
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
        window.show().map_err(|e| {
            eprintln!(
                "{}: could not show the editor window: {e:?}",
                crate::PLUGIN_NAME
            );
            PluginError::Message("Could not show the editor window")
        })?;
        params.set_gui_open(true);
        Ok(Self {
            window,
            repaint,
            params: Arc::clone(params),
        })
    }

    /// Asks the window to redraw (e.g. after automation changed a parameter).
    pub fn request_repaint(&self) {
        self.repaint.request_repaint();
    }
}

impl Drop for PianoGui {
    fn drop(&mut self) {
        self.params.set_gesture(false);
        self.params.set_gui_open(false);
        // Dropping the baseview window closes it.
        let _ = &self.window;
    }
}

/// The egui application: draws the controls every frame from the shared parameter values.
struct EditorApp {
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

            let mut gain_db = self.params.gain_db();
            let slider = ui.add(
                egui::Slider::new(&mut gain_db, GAIN_MIN_DB..=GAIN_MAX_DB)
                    .text("Gain")
                    .suffix(" dB")
                    .fixed_decimals(1),
            );
            if slider.changed() {
                self.params.set_gain_db_from_gui(gain_db);
            }
            self.params
                .set_gesture(slider.is_pointer_button_down_on() || slider.dragged());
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
        )?;
        self.gui.replace(Some(gui));
        Ok(())
    }

    fn set_transient(&self, _window: Window) -> Result<(), PluginError> {
        Ok(())
    }

    fn show(&self) -> Result<(), PluginError> {
        if let Some(gui) = self.gui.borrow().as_ref() {
            gui.request_repaint();
        }
        Ok(())
    }

    fn hide(&self) -> Result<(), PluginError> {
        Ok(())
    }
}
