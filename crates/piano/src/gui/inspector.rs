//! The Edit tab's inspector (T-047): an *Instrument* scope with the model groups' parameters
//! and a *Note* scope with the per-note edits of the selected note (D1, D2), a note list beside
//! the rows (or a selector above them when narrow, D7), a *Modified* filter and resets (D8),
//! drafts that commit on Enter and restore on Escape (D9).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use clack_plugin::prelude::HostSharedHandle;
use egui::{RichText, Ui, vec2};
use instruments_dsp::piano::{NoteEdits, NoteField};
use instruments_params::{ParamCell, note_name};

use super::palette::Palette;
use super::size::WidthClass;
use super::{EditorApp, control_sections, eyebrow, pill, slider};
use crate::params::{NOTE_HELP, SharedParams, instrument_index, note_desc};

/// The parameter groups of the Instrument scope (D3).
pub(super) const INSTRUMENT_GROUPS: [&str; 2] = ["Strings", "Voicing"];
/// Width of the note list (D7).
pub(super) const LIST_WIDTH: f32 = 168.0;
const ROW_HEIGHT: f32 = 18.0;
/// The value field: wide enough for `-1.50 dB/oct`.
const VALUE_WIDTH: f32 = 96.0;
/// The row label: wide enough for *Hammer contact*.
const LABEL_WIDTH: f32 = 112.0;
const LOWEST: u8 = 21;
const HIGHEST: u8 = 108;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Instrument,
    Note,
}

/// Text typed into a row's field and not yet committed.
struct Draft {
    text: String,
    invalid: bool,
}

/// The inspector's state in an open editor; the edits themselves live in the worker's mailbox.
pub(super) struct Inspector {
    pub(super) scope: Scope,
    pub(super) modified_only: bool,
    confirm_reset_all: bool,
    drafts: HashMap<(u8, NoteField), Draft>,
    /// The selection the note list last scrolled to.
    listed: Option<u8>,
}

/// What the inspector uses of the editor in one frame.
pub(super) struct Frame<'a> {
    pub params: &'a SharedParams,
    pub host: &'a Mutex<Option<HostSharedHandle<'static>>>,
    pub state_dirty: &'a AtomicBool,
    pub palette: Palette,
    pub class: WidthClass,
    /// Height for the note list, so that it scrolls on its own.
    pub list_height: f32,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            scope: Scope::Note,
            modified_only: false,
            confirm_reset_all: false,
            drafts: HashMap::new(),
            listed: None,
        }
    }
}

/// The note the rows edit: *C4 · MIDI 60*.
fn target_name(ui: &mut Ui, palette: Palette, note: u8) {
    ui.label(
        RichText::new(format!("{} · MIDI {note}", note_name(note)))
            .strong()
            .color(palette.ink),
    );
}

/// `value` formatted with the field's unit.
fn format(cell_or_desc: &instruments_params::ParamDesc, value: f32) -> String {
    let mut text = String::new();
    cell_or_desc
        .format(f64::from(value), &mut text)
        .expect("formatting into a String");
    text
}

/// The instrument-scope parameters `modified_only` keeps: those away from their default.
fn is_modified(cell: &ParamCell) -> bool {
    cell.value() != cell.desc().default
}

impl Inspector {
    /// Draws the inspector; returns a note the user selected in it, if any.
    pub(super) fn show(&mut self, ui: &mut Ui, frame: &Frame, selected: u8) -> Option<u8> {
        let palette = frame.palette;
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label(eyebrow("Inspector", palette));
            ui.add_space(4.0);
            for (scope, label) in [(Scope::Instrument, "Instrument"), (Scope::Note, "Note")] {
                if pill(ui, label, self.scope == scope, palette).clicked() {
                    self.scope = scope;
                }
            }
            ui.add_space(8.0);
            if pill(ui, "Modified", self.modified_only, palette)
                .on_hover_text("Show only edited values (and, in Note, edited notes)")
                .clicked()
            {
                self.modified_only = !self.modified_only;
            }
        });
        ui.add_space(4.0);
        match self.scope {
            Scope::Instrument => {
                self.instrument(ui, frame);
                None
            }
            Scope::Note => self.note(ui, frame, selected),
        }
    }

    fn instrument(&mut self, ui: &mut Ui, frame: &Frame) {
        let cells = frame.params.store.cells();
        let modified_only = self.modified_only;
        let mut shown = false;
        for (group, controls) in control_sections(cells, &INSTRUMENT_GROUPS) {
            let mut controls = controls
                .filter(|cell| !modified_only || is_modified(cell))
                .peekable();
            if controls.peek().is_none() {
                continue;
            }
            shown = true;
            EditorApp::control_section(ui, group, controls, frame.host, frame.palette, &|_| true);
        }
        if !shown {
            ui.label(
                RichText::new("No instrument value differs from its default.")
                    .color(frame.palette.secondary),
            );
        }
    }

    fn note(&mut self, ui: &mut Ui, frame: &Frame, selected: u8) -> Option<u8> {
        let mut edits = frame.params.recompute.note_edits();
        let before = edits.clone();
        let mut picked = None;
        if frame.class == WidthClass::Narrow {
            picked = self.selector(ui, frame, &edits, selected);
            self.target(ui, frame, &mut edits, selected, false);
            self.rows(ui, frame, &mut edits, selected);
        } else {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(LIST_WIDTH);
                    picked = self.list(ui, frame, &edits, selected);
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    self.target(ui, frame, &mut edits, selected, true);
                    self.rows(ui, frame, &mut edits, selected);
                });
            });
        }
        if edits != before {
            frame.params.recompute.set_note_edits(&edits);
            // D9: a committed note edit marks the project changed (on the main thread).
            frame.state_dirty.store(true, Ordering::Release);
            if let Some(host) = frame.host.lock().unwrap().as_ref() {
                host.request_callback();
            }
        }
        picked
    }

    /// The narrow layout's selector: previous and next note around the target.
    fn selector(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        edits: &NoteEdits,
        selected: u8,
    ) -> Option<u8> {
        let notes = self.notes(edits, selected);
        let at = notes.iter().position(|&n| n == selected).unwrap_or(0);
        let mut picked = None;
        ui.horizontal(|ui| {
            if pill(ui, "«", false, frame.palette)
                .on_hover_text("Previous note")
                .clicked()
                && at > 0
            {
                picked = Some(notes[at - 1]);
            }
            target_name(ui, frame.palette, selected);
            if pill(ui, "»", false, frame.palette)
                .on_hover_text("Next note")
                .clicked()
                && at + 1 < notes.len()
            {
                picked = Some(notes[at + 1]);
            }
        });
        picked
    }

    /// The notes the list offers: all 88, or the edited ones (and the selection) when filtered.
    fn notes(&self, edits: &NoteEdits, selected: u8) -> Vec<u8> {
        (LOWEST..=HIGHEST)
            .filter(|&n| !self.modified_only || edits.count(n) > 0 || n == selected)
            .collect()
    }

    /// The note list (D7): name, MIDI number and how many fields are edited, per row.
    fn list(&mut self, ui: &mut Ui, frame: &Frame, edits: &NoteEdits, selected: u8) -> Option<u8> {
        let palette = frame.palette;
        let notes = self.notes(edits, selected);
        let spacing = ui.spacing().item_spacing.y;
        let height = frame.list_height.max(4.0 * (ROW_HEIGHT + spacing));
        let mut area = egui::ScrollArea::vertical()
            .id_salt("note_list")
            .max_height(height)
            .auto_shrink([false, true]);
        if self.listed != Some(selected) {
            self.listed = Some(selected);
            if let Some(index) = notes.iter().position(|&n| n == selected) {
                let row = ROW_HEIGHT + spacing;
                area = area.vertical_scroll_offset(
                    (index as f32 * row - height / 2.0 + row / 2.0).max(0.0),
                );
            }
        }
        let mut picked = None;
        area.show_rows(ui, ROW_HEIGHT, notes.len(), |ui, range| {
            for &note in &notes[range] {
                let count = edits.count(note);
                let edited = match count {
                    0 => String::new(),
                    1 => "1 edit".into(),
                    n => format!("{n} edits"),
                };
                let text = format!("{:<4}{:>4}  {:<8}", note_name(note), note, edited);
                let on = note == selected;
                let (fill, colour) = if on {
                    (palette.ink, palette.surface)
                } else {
                    (egui::Color32::TRANSPARENT, palette.ink)
                };
                let button =
                    egui::Button::new(RichText::new(text).monospace().size(12.0).color(colour))
                        .fill(fill)
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(super::PILL);
                if ui
                    .add_sized(vec2(LIST_WIDTH - 12.0, ROW_HEIGHT), button)
                    .clicked()
                {
                    picked = Some(note);
                }
            }
        });
        picked
    }

    /// The target line: which note the rows edit (unless the selector shows it), and the
    /// resets (D8).
    fn target(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        edits: &mut NoteEdits,
        selected: u8,
        name: bool,
    ) {
        ui.horizontal(|ui| {
            if name {
                target_name(ui, frame.palette, selected);
                ui.add_space(8.0);
            }
            let count = edits.count(selected);
            if ui
                .add_enabled(
                    count > 0,
                    egui::Button::new("Reset note").corner_radius(super::PILL),
                )
                .on_hover_text("Remove every edit of this note")
                .clicked()
            {
                edits.clear_note(selected);
                self.drafts.retain(|(note, _), _| *note != selected);
            }
            if self.confirm_reset_all {
                ui.label("Reset all notes?");
                if ui.button("Yes").clicked() {
                    *edits = NoteEdits::default();
                    self.drafts.clear();
                    self.confirm_reset_all = false;
                }
                if ui.button("No").clicked() {
                    self.confirm_reset_all = false;
                }
            } else if ui
                .add_enabled(
                    !edits.is_empty(),
                    egui::Button::new("Reset all notes").corner_radius(super::PILL),
                )
                .on_hover_text("Remove the edits of every note (asks first)")
                .clicked()
            {
                self.confirm_reset_all = true;
            }
        });
        ui.add_space(2.0);
    }

    fn rows(&mut self, ui: &mut Ui, frame: &Frame, edits: &mut NoteEdits, note: u8) {
        let mut shown = false;
        for field in NoteField::ALL {
            if self.modified_only && edits.get(note, field).is_none() {
                continue;
            }
            shown = true;
            ui.push_id(("note_field", field as usize), |ui| {
                self.row(ui, frame, edits, note, field);
            });
        }
        if !shown {
            ui.label(RichText::new("This note has no edits.").color(frame.palette.secondary));
        }
    }

    /// One field: mark, label, slider, value field, reset; below it the scope and the effective
    /// value with its source (D2), and a message while the typed text is not a number (D9).
    fn row(
        &mut self,
        ui: &mut Ui,
        frame: &Frame,
        edits: &mut NoteEdits,
        note: u8,
        field: NoteField,
    ) {
        let palette = frame.palette;
        let desc = note_desc(field);
        let overridden = edits.get(note, field).is_some();
        let key = (note, field);
        ui.horizontal(|ui| {
            // the override mark: a dot before the label (geometry, not colour)
            let (mark, _) = ui.allocate_exact_size(vec2(8.0, 18.0), egui::Sense::hover());
            if overridden {
                ui.painter().circle_filled(mark.center(), 3.0, palette.ink);
            }
            let label = ui
                .allocate_ui_with_layout(
                    vec2(LABEL_WIDTH, 18.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(LABEL_WIDTH);
                        ui.label(desc.name)
                    },
                )
                .inner
                .on_hover_text(NOTE_HELP[field as usize]);
            let mut value = edits.value(note, field);
            let rail = slider::show(
                ui,
                &mut value,
                desc.min..=desc.max,
                desc.scale == instruments_params::Scale::Log,
                palette,
            )
            .labelled_by(label.id);
            if rail.changed() {
                edits.set(note, field, desc.clamp(value));
                self.drafts.remove(&key);
            }
            let mut text = self.drafts.get(&key).map_or_else(
                || format(desc, edits.value(note, field)),
                |d| d.text.clone(),
            );
            let response = ui
                .add_sized(
                    [VALUE_WIDTH, 18.0],
                    egui::TextEdit::singleline(&mut text).id_salt("value"),
                )
                .labelled_by(label.id);
            if response.changed() {
                self.drafts.insert(
                    key,
                    Draft {
                        text,
                        invalid: false,
                    },
                );
            }
            if response.lost_focus() {
                if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                    self.drafts.remove(&key);
                } else if let Some(draft) = self.drafts.get_mut(&key) {
                    match desc.parse(&draft.text) {
                        Some(parsed) => {
                            edits.set(note, field, parsed as f32);
                            self.drafts.remove(&key);
                        }
                        None => draft.invalid = true,
                    }
                }
            }
            if overridden
                && ui
                    .add(egui::Button::new("Reset").corner_radius(super::PILL))
                    .on_hover_text("Remove this edit; the note inherits again")
                    .clicked()
            {
                edits.clear(note, field);
                self.drafts.remove(&key);
            }
        });
        let (scope, source) = self.source(frame, edits, note, field);
        ui.horizontal(|ui| {
            ui.add_space(8.0 + ui.spacing().item_spacing.x);
            ui.label(eyebrow(scope, palette));
            ui.label(RichText::new(source).size(12.0).color(palette.secondary));
        });
        if self.drafts.get(&key).is_some_and(|d| d.invalid) {
            ui.horizontal(|ui| {
                ui.add_space(8.0 + ui.spacing().item_spacing.x);
                ui.label(
                    RichText::new(format!(
                        "Not a number: type a value from {} to {}; Escape restores.",
                        format(desc, desc.min),
                        format(desc, desc.max)
                    ))
                    .size(12.0)
                    .color(palette.ink),
                );
            });
        }
        ui.add_space(2.0);
    }

    /// The row's scope tag and where its effective value comes from (D2).
    fn source(
        &self,
        frame: &Frame,
        edits: &NoteEdits,
        note: u8,
        field: NoteField,
    ) -> (&'static str, String) {
        let desc = note_desc(field);
        let overridden = edits.get(note, field).is_some();
        let scope = if overridden { "Note" } else { "Instrument" };
        let text = match instrument_index(field) {
            None => {
                let inherited = if field == NoteField::Tune {
                    "the tuning"
                } else {
                    "Gain"
                };
                if overridden {
                    format!("on top of {inherited}")
                } else {
                    format!("inherits {inherited}")
                }
            }
            Some(index) => {
                let cell = &frame.params.store.cells()[index];
                let instrument = cell.value();
                let effective = field.compose(instrument, edits.value(note, field));
                if overridden {
                    format!(
                        "effective {} with {} {}",
                        format(desc, effective),
                        cell.desc().name,
                        format(cell.desc(), instrument)
                    )
                } else {
                    format!(
                        "inherits {} from {}",
                        format(desc, effective),
                        cell.desc().name
                    )
                }
            }
        };
        (scope, text)
    }
}
