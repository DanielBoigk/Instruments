//! The plugin GUI: egui through egui-baseview, embedded in the window the host provides
//! (ADR-0006). Parameters and engine telemetry cross threads through atomics.

mod keyboard;
mod meter;

use std::marker::PhantomData;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use clack_extensions::gui::{GuiApiType, GuiConfiguration, GuiSize, PluginGuiImpl, Window};
use clack_plugin::prelude::*;
use egui_baseview::baseview::dpi::LogicalSize;
use egui_baseview::{EguiWindow, EguiWindowSettings, RepaintNotifier};

use egui::{Color32, Ui};
use instruments_params::{ParamCell, Scale};

use crate::params::SharedParams;
use crate::view::EngineView;
use crate::{PianoMainThread, request_parameter_flush};

/// Logical size of the editor window.
const WIDTH: u32 = 720;
const HEIGHT: u32 = 400;
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const ACCENT: Color32 = Color32::from_rgb(105, 212, 188);
const GOLD: Color32 = Color32::from_rgb(234, 173, 79);
const DIM: Color32 = Color32::from_rgb(158, 171, 177);

const GROUPS: [&str; 6] = [
    "Tuning",
    "Hammer",
    "Strings",
    "Soundboard & mics",
    "Resonance & noises",
    "Output",
];

fn control_sections(
    cells: &[ParamCell],
) -> impl Iterator<Item = (&'static str, impl Iterator<Item = &ParamCell>)> {
    GROUPS.into_iter().filter_map(|group| {
        let mut controls = cells
            .iter()
            .filter(move |cell| cell.desc().group == group)
            .peekable();
        controls.peek()?;
        Some((group, controls))
    })
}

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
        shared: &crate::PianoShared,
        scale: f64,
        host: HostSharedHandle<'host>,
    ) -> Result<Self, PluginError> {
        let repaint = RepaintNotifier::new();
        let settings = EguiWindowSettings::new()
            .with_title(crate::PLUGIN_NAME)
            .with_size(LogicalSize::new(WIDTH as f64, HEIGHT as f64))
            .with_resizable(false)
            .with_parent(&parent)
            .with_fallback_scale_factor(scale)
            .with_repaint_notifier(repaint.clone())
            .with_repaint_poll_interval(FRAME_INTERVAL);
        let host = EditorHost::new(host);
        let app = EditorApp {
            host: Arc::clone(&host.handle),
            params: Arc::clone(&shared.params),
            view: Arc::clone(&shared.view),
            meters: Default::default(),
            attribution: crate::model::attribution(shared.model),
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
            params: Arc::clone(&shared.params),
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
    view: Arc<EngineView>,
    meters: [meter::Meter; 2],
    attribution: String,
}

impl egui_baseview::App for EditorApp {
    fn build(
        &mut self,
        ctx: egui::Context,
        _frame: &mut egui_baseview::Frame,
    ) -> Result<(), egui_baseview::baseview::HandlerError> {
        // egui-baseview resizes its window when egui's zoom factor changes.
        ctx.options_mut(|options| options.zoom_with_keyboard = false);
        Ok(())
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut egui_baseview::Frame) {
        self.draw(ui);
    }
}

impl EditorApp {
    fn draw(&mut self, ui: &mut Ui) {
        ui.ctx().request_repaint_after(FRAME_INTERVAL);
        let now = Instant::now();
        for (meter, peak) in self.meters.iter_mut().zip(self.view.take_peaks()) {
            meter.update(peak, now);
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(25, 32, 36))
                    .inner_margin(16),
            )
            .show(ui, |ui| {
                ui.heading(crate::PLUGIN_NAME);
                ui.colored_label(DIM, &self.attribution);
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        egui::ScrollArea::vertical()
                            .max_height(178.0)
                            .show(ui, |ui| {
                                ui.set_width(386.0);
                                ui.spacing_mut().slider_width = 210.0;
                                ui.visuals_mut().slider_trailing_fill = true;
                                for (group, controls) in control_sections(self.params.store.cells())
                                {
                                    ui.push_id(group, |ui| {
                                        ui.strong(group);
                                        for param in controls {
                                            ui.push_id(param.desc().id, |ui| {
                                                self.control(ui, param)
                                            });
                                        }
                                        ui.add_space(5.0);
                                    });
                                }
                            });
                    });

                    ui.add_space(15.0);
                    ui.vertical(|ui| {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(32, 41, 46))
                            .corner_radius(6)
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.strong("Output level · dBFS");
                                ui.add_space(5.0);
                                let width = ui.available_width();
                                for (meter, channel) in self.meters.iter_mut().zip(["L", "R"]) {
                                    meter.show(ui, channel, width);
                                }
                            });
                    });
                });

                ui.add_space((ui.available_height() - 112.0).max(0.0));
                ui.separator();
                keyboard::show(ui, self.view.keys());
            });
    }

    fn control(&self, ui: &mut Ui, param: &ParamCell) {
        let desc = param.desc();
        let original = param.value();
        let mut value = original;
        let dragging = ui
            .horizontal(|ui| {
                let label = ui.add_sized([78.0, 18.0], egui::Label::new(desc.name));
                if !desc.labels.is_empty() {
                    let mut selected = original as usize;
                    egui::ComboBox::from_id_salt(desc.id)
                        .width(165.0)
                        .selected_text(desc.labels[selected])
                        .show_ui(ui, |ui| {
                            for (index, label) in desc.labels.iter().enumerate() {
                                ui.selectable_value(&mut selected, index, *label);
                            }
                        })
                        .response
                        .labelled_by(label.id);
                    value = selected as f32;
                    return false;
                }
                let range = desc.min..=desc.max;
                let rail = ui
                    .add(
                        egui::Slider::new(&mut value, range.clone())
                            .logarithmic(desc.scale == Scale::Log)
                            .show_value(false),
                    )
                    .labelled_by(label.id);
                // The rail has drag sense. Check the pointer's double-click over this rail, leaving
                // the numeric field free for text entry.
                let reset = rail.contains_pointer()
                    && ui.input(|input| {
                        input
                            .pointer
                            .button_double_clicked(egui::PointerButton::Primary)
                    });
                let field = ui
                    .add_sized(
                        [80.0, 18.0],
                        egui::DragValue::new(&mut value)
                            .range(range)
                            .speed((desc.max - desc.min) / ui.spacing().slider_width)
                            .fixed_decimals(desc.decimals)
                            .update_while_editing(false)
                            .custom_formatter(|value, _| {
                                let mut text = String::new();
                                desc.format(value, &mut text)
                                    .expect("formatting into a String");
                                text
                            })
                            .custom_parser(|text| desc.parse(text)),
                    )
                    .labelled_by(label.id);
                if reset {
                    value = desc.default;
                }
                rail.is_pointer_button_down_on() || field.dragged()
            })
            .inner;
        if value != original {
            param.set_from_gui(value);
        }
        let gesture_changed = param.set_gesture(dragging);
        if value != original || gesture_changed {
            request_flush(&self.host);
        }
    }
}

#[cfg(test)]
mod tests;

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
            self.shared,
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
