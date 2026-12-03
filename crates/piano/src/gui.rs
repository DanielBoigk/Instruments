//! The plugin GUI: egui through egui-baseview, embedded in the window the host provides
//! (ADR-0006). Parameters and engine telemetry cross threads through atomics.

mod keyboard;
mod meter;
mod palette;
mod system_theme;
mod wordmark;

use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use clack_extensions::gui::{GuiApiType, GuiConfiguration, GuiSize, PluginGuiImpl, Window};
use clack_plugin::prelude::*;
use egui_baseview::baseview::dpi::LogicalSize;
use egui_baseview::{EguiWindow, EguiWindowSettings, RepaintNotifier};

use egui::{RichText, Ui};
use instruments_params::{ParamCell, Scale, Theme};

use self::palette::Palette;

use crate::params::SharedParams;
use crate::view::{EngineView, KeySnapshot};
use crate::{PianoMainThread, request_parameter_flush};

/// Logical size of the editor window.
const WIDTH: u32 = 720;
const HEIGHT: u32 = 400;
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const IDLE_INTERVAL: Duration = Duration::from_millis(250);
const SLIDER_WIDTH: f32 = 125.0;
const VALUE_WIDTH: f32 = 80.0;

fn repaint_interval(meters_active: [bool; 2], keys: &KeySnapshot, pointer_over: bool) -> Duration {
    if meters_active.into_iter().any(|active| active)
        || !keys.held.is_empty()
        || !keys.sounding.is_empty()
        || pointer_over
    {
        FRAME_INTERVAL
    } else {
        IDLE_INTERVAL
    }
}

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

/// The size reported to the host: CLAP sizes are physical pixels on Windows/X11 and logical
/// points on macOS.
fn host_size(scale: f64) -> [u32; 2] {
    let scale = if cfg!(target_os = "macos") {
        1.0
    } else {
        scale
    };
    [WIDTH, HEIGHT].map(|logical| (logical as f64 * scale).round() as u32)
}

/// The size the window is created with. baseview 0.4.2 on X11 sizes a new window by `Xft.dpi`
/// (or 1.0 when unset) and ignores the fallback scale it then draws with, so a host scale of 2
/// gave a 720 × 400 window drawn at 1440 × 800. On X11 the window gets the physical size
/// reported to the host instead.
fn window_size(scale: f64) -> egui_baseview::baseview::dpi::Size {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        LogicalSize::new(WIDTH as f64, HEIGHT as f64).into()
    } else {
        let [width, height] = host_size(scale);
        egui_baseview::baseview::dpi::PhysicalSize::new(width, height).into()
    }
}

/// An open editor window.
pub struct PianoGui<'host> {
    window: egui_baseview::baseview::Window,
    repaint: RepaintNotifier,
    params: Arc<SharedParams>,
    host: EditorHost<'host>,
    theme_detection: Option<JoinHandle<()>>,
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
            .with_size(window_size(scale))
            .with_resizable(false)
            .with_parent(&parent)
            .with_fallback_scale_factor(scale)
            .with_repaint_notifier(repaint.clone())
            .with_repaint_poll_interval(FRAME_INTERVAL);
        let host = EditorHost::new(host);
        let system_theme = Arc::new(AtomicU8::new(Theme::Light as u8));
        let app = EditorApp {
            host: Arc::clone(&host.handle),
            params: Arc::clone(&shared.params),
            view: Arc::clone(&shared.view),
            meters: Default::default(),
            theme: Arc::clone(&shared.theme),
            theme_dirty: Arc::clone(&shared.theme_dirty),
            system_theme: Arc::clone(&system_theme),
            tab: Tab::Play,
            details_open: false,
            model_name: shared.model.manifest().name.clone(),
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
        let theme_repaint = repaint.clone();
        let theme_detection = thread::Builder::new()
            .name("piano-system-theme".into())
            .spawn(move || {
                let theme = system_theme::detect().unwrap_or(Theme::Light);
                system_theme.store(theme as u8, Ordering::Relaxed);
                theme_repaint.request_repaint();
            })
            .ok();
        Ok(Self {
            window,
            theme_detection,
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
        finish_gestures(&self.params, &self.host.handle);
        // Keep plugin code loaded until the one-shot query returns (bounded by its deadline).
        if let Some(worker) = self.theme_detection.take() {
            let _ = worker.join();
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

fn finish_gestures(params: &SharedParams, host: &Mutex<Option<HostSharedHandle<'static>>>) {
    let mut changed = false;
    for param in params.store.cells() {
        changed |= param.set_gesture(false);
    }
    if changed {
        request_flush(host);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Play,
    Edit,
}

/// The egui application: draws the controls every frame from the shared parameter values.
struct EditorApp {
    host: Arc<Mutex<Option<HostSharedHandle<'static>>>>,
    params: Arc<SharedParams>,
    view: Arc<EngineView>,
    meters: [meter::Meter; 2],
    theme: Arc<AtomicU8>,
    theme_dirty: Arc<AtomicBool>,
    system_theme: Arc<AtomicU8>,
    tab: Tab,
    details_open: bool,
    model_name: String,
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
        Self::configure(&ctx);
        Ok(())
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut egui_baseview::Frame) {
        self.draw(ui);
    }
}

impl EditorApp {
    fn configure(ctx: &egui::Context) {
        wordmark::install_fonts(ctx);
        ctx.set_visuals_of(egui::Theme::Light, Palette::LIGHT.visuals());
        ctx.set_visuals_of(egui::Theme::Dark, Palette::DARK.visuals());
        ctx.all_styles_mut(|style| {
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
            style.spacing.item_spacing = egui::vec2(8.0, 4.0);
            style.spacing.slider_width = SLIDER_WIDTH;
        });
    }

    fn draw(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        for (meter, peak) in self.meters.iter_mut().zip(self.view.take_peaks()) {
            meter.update(peak, now);
        }
        let keys = self.view.keys();
        let pointer_over = ui.input(|input| {
            input
                .pointer
                .hover_pos()
                .is_some_and(|pos| input.viewport_rect().contains(pos))
        });
        ui.ctx().request_repaint_after(repaint_interval(
            self.meters.each_ref().map(meter::Meter::is_active),
            &keys,
            pointer_over,
        ));

        let theme = match Theme::from(self.theme.load(Ordering::Relaxed)) {
            Theme::System => self.system_theme.load(Ordering::Relaxed).into(),
            chosen => chosen,
        };
        let (palette, egui_theme) = if theme == Theme::Dark {
            (Palette::DARK, egui::Theme::Dark)
        } else {
            (Palette::LIGHT, egui::Theme::Light)
        };
        ui.ctx().set_theme(egui_theme);
        ui.set_style(ui.ctx().global_style());
        let frame = || {
            egui::Frame::new()
                .fill(palette.surface)
                .inner_margin(egui::Margin::symmetric(16, 8))
        };

        egui::Panel::top("editor_header")
            .resizable(false)
            .frame(frame())
            .show(ui, |ui| self.header(ui, palette));
        egui::Panel::bottom("editor_dock")
            .resizable(false)
            .frame(frame())
            .show(ui, |ui| keyboard::show(ui, &keys, palette));
        egui::CentralPanel::default().frame(frame()).show(ui, |ui| {
            if self.details_open {
                self.details(ui, palette);
            } else {
                match self.tab {
                    Tab::Play => self.play(ui, palette),
                    Tab::Edit => {
                        egui::ScrollArea::vertical().id_salt("edit").show(ui, |ui| {
                            ui.label("The model inspector is planned for T-047.");
                        });
                    }
                }
            }
        });
    }

    fn header(&mut self, ui: &mut Ui, palette: Palette) {
        ui.horizontal(|ui| {
            wordmark::show(ui, palette.ink);
            ui.add_space(12.0);
            ui.label(RichText::new(&self.model_name).color(palette.secondary));
            ui.add_space(12.0);
            let old_tab = self.tab;
            let details_were_open = self.details_open;
            for (tab, label) in [(Tab::Play, "Play"), (Tab::Edit, "Edit")] {
                if ui.selectable_value(&mut self.tab, tab, label).clicked() {
                    self.details_open = false;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.selectable_label(self.details_open, "Details").clicked() {
                    self.details_open = !self.details_open;
                }
                let original = Theme::from(self.theme.load(Ordering::Relaxed));
                let mut selected = original;
                let choices = [
                    (Theme::System, "System"),
                    (Theme::Light, "Light"),
                    (Theme::Dark, "Dark"),
                ];
                let label = choices
                    .iter()
                    .find(|(theme, _)| *theme == original)
                    .unwrap()
                    .1;
                ui.horizontal(|ui| {
                    let response = egui::ComboBox::from_id_salt("theme")
                        .width(79.0)
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            for (theme, name) in choices {
                                ui.selectable_value(&mut selected, theme, name);
                            }
                        })
                        .response;
                    response.labelled_by(ui.label("Theme").id);
                });
                if original != selected
                    && let Some(host) = self.host.lock().unwrap().as_ref()
                {
                    self.theme.store(selected as u8, Ordering::Relaxed);
                    self.theme_dirty.store(true, Ordering::Release);
                    host.request_callback();
                    ui.ctx().request_repaint();
                }
            });
            if old_tab != self.tab || details_were_open != self.details_open {
                finish_gestures(&self.params, &self.host);
            }
        });
    }

    fn play(&mut self, ui: &mut Ui, palette: Palette) {
        egui::ScrollArea::vertical().id_salt("play").show(ui, |ui| {
            let column_width = (ui.available_width() - 24.0) / 2.0;
            let mut sections = control_sections(self.params.store.cells()).peekable();
            let host = &self.host;
            let meters = &mut self.meters;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                ui.vertical(|ui| {
                    ui.set_width(column_width);
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if sections
                        .peek()
                        .is_some_and(|(group, _)| *group == GROUPS[0])
                        && let Some((group, controls)) = sections.next()
                    {
                        Self::control_section(ui, group, controls, host);
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width(column_width);
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (group, controls) in sections {
                        Self::control_section(ui, group, controls, host);
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Output after Gain").strong());
                ui.label(RichText::new("dBFS").color(palette.secondary));
                ui.add_space(8.0);
                let meter_width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
                for (meter, channel) in meters.iter_mut().zip(["L", "R"]) {
                    ui.allocate_ui_with_layout(
                        egui::vec2(meter_width, 28.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| meter.show(ui, channel, palette),
                    );
                }
            });
        });
    }

    fn control_section<'a>(
        ui: &mut Ui,
        group: &'static str,
        controls: impl Iterator<Item = &'a ParamCell>,
        host: &Mutex<Option<HostSharedHandle<'static>>>,
    ) {
        ui.push_id(group, |ui| {
            ui.strong(group);
            for param in controls {
                ui.push_id(param.desc().id, |ui| Self::control(ui, param, host));
            }
        });
    }

    fn details(&self, ui: &mut Ui, palette: Palette) {
        egui::ScrollArea::vertical().id_salt("details").show(ui, |ui| {
            ui.strong("Model details");
            ui.label(&self.attribution);
            ui.separator();
            for (credit, licence) in [
                (
                    "Wordmark serif based on Liberation Serif (© 2010 Google Corporation, © 2012 Red Hat, Inc.)",
                    include_str!("../assets/fonts/OFL-LiberationSerif.txt"),
                ),
                (
                    "Wordmark clef based on Bravura (© Steinberg Media Technologies GmbH)",
                    include_str!("../assets/fonts/OFL-Bravura.txt"),
                ),
            ] {
                ui.label(credit);
                egui::CollapsingHeader::new(RichText::new("SIL OFL 1.1").color(palette.secondary))
                    .id_salt(credit)
                    .show(ui, |ui| { ui.label(licence); });
                ui.add_space(6.0);
            }
        });
    }

    fn control(ui: &mut Ui, param: &ParamCell, host: &Mutex<Option<HostSharedHandle<'static>>>) {
        let desc = param.desc();
        let original = param.value();
        let mut value = original;
        let dragging = ui
            .horizontal(|ui| {
                let label = ui
                    .allocate_ui_with_layout(
                        egui::vec2(106.0, 18.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(106.0);
                            ui.label(desc.name)
                        },
                    )
                    .inner;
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
                if rail.has_focus() {
                    ui.painter().rect_stroke(
                        rail.rect.expand(1.0),
                        3,
                        ui.visuals().widgets.active.bg_stroke,
                        egui::StrokeKind::Inside,
                    );
                }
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
                        [VALUE_WIDTH, 18.0],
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
            request_flush(host);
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
        let [width, height] = host_size(self.gui_scale.get());
        Some(GuiSize { width, height })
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
