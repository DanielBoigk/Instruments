//! Piano parameter descriptions and their CLAP and coefficient-worker adapters.

use std::ffi::{CStr, CString};
use std::io::{Read, Write as _};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use clack_extensions::log::{HostLog, LogSeverity};
use clack_extensions::params::*;
use clack_extensions::state::PluginStateImpl;
use clack_plugin::events::event_types::{
    ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent,
};
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::prelude::*;
use clack_plugin::stream::{InputStream, OutputStream};
use instruments_dsp::piano::{Settings, SettingsRequests};
use instruments_params::{
    Class, GuiEvent, ModelId, ParamCell, ParamDesc, ParamStore, ParamTable, Scale, Snapshot,
};

use crate::PianoMainThread;
use crate::tuning::{self, ScalaSlot};

pub const GAIN: usize = 0;
const SUSTAIN: usize = 1;
const A4: usize = 2;
pub const VELOCITY_CURVE: usize = 3;
pub const TUNING: usize = 4;
const STRETCH: usize = 5;
const TEMPERAMENT: usize = 6;
const ROOT: usize = 7;
pub const HARDEST_TOUCH: usize = 8;
pub const MTS: usize = 9;
pub const PARAM_COUNT: usize = 10;

// IDs are stable forever. Hosts store automation and state by id.
const GAIN_ID: u32 = 1;
const SUSTAIN_ID: u32 = 2;
const A4_ID: u32 = 3;
const VELOCITY_CURVE_ID: u32 = 4;
const TUNING_ID: u32 = 5;
const STRETCH_ID: u32 = 6;
const TEMPERAMENT_ID: u32 = 7;
const ROOT_ID: u32 = 8;
const HARDEST_TOUCH_ID: u32 = 9;
const MTS_ID: u32 = 10;
const LEGACY_STATE: &[&[u32]] = &[&[GAIN_ID], &[GAIN_ID, SUSTAIN_ID, A4_ID]];

const GAIN_MIN_DB: f32 = -60.0;
const GAIN_MAX_DB: f32 = 6.0;
const GAIN_DEFAULT_DB: f32 = 0.0;

const DESCRIPTIONS: [ParamDesc; PARAM_COUNT] = [
    ParamDesc {
        id: GAIN_ID,
        name: "Gain",
        group: "Output",
        unit: "dB",
        labels: &[],
        min: GAIN_MIN_DB,
        max: GAIN_MAX_DB,
        default: GAIN_DEFAULT_DB,
        scale: Scale::Linear,
        class: Class::Smoothed,
        decimals: 1,
        automatable: true,
    },
    ParamDesc {
        id: SUSTAIN_ID,
        name: "String sustain",
        group: "Strings",
        unit: "×",
        labels: &[],
        min: Settings::SUSTAIN_MIN,
        max: Settings::SUSTAIN_MAX,
        default: Settings::SUSTAIN_DEFAULT,
        scale: Scale::Log,
        class: Class::Recompute,
        decimals: 2,
        automatable: true,
    },
    ParamDesc {
        id: A4_ID,
        name: "A4",
        group: "Tuning",
        unit: "Hz",
        labels: &[],
        min: Settings::A4_MIN,
        max: Settings::A4_MAX,
        default: Settings::A4_DEFAULT,
        scale: Scale::Linear,
        class: Class::Recompute,
        decimals: 2,
        automatable: true,
    },
    ParamDesc {
        id: VELOCITY_CURVE_ID,
        name: "Velocity curve",
        group: "Hammer",
        unit: "%",
        labels: &[],
        min: -100.0,
        max: 100.0,
        default: 0.0,
        scale: Scale::Linear,
        class: Class::AtStrike,
        decimals: 0,
        automatable: true,
    },
    ParamDesc {
        id: TUNING_ID,
        name: "Tuning",
        group: "Tuning",
        unit: "",
        // T-049 D4: *Scala* appended, so saved indices keep their meaning.
        labels: &["Recorded", "Stretched from B", "Scala"],
        min: Settings::TUNING_MIN as f32,
        max: Settings::TUNING_MAX as f32,
        default: Settings::TUNING_DEFAULT as f32,
        scale: Scale::Linear,
        class: Class::Recompute,
        decimals: 0,
        automatable: true,
    },
    ParamDesc {
        id: STRETCH_ID,
        name: "Stretch",
        group: "Tuning",
        unit: "%",
        labels: &[],
        min: Settings::STRETCH_MIN,
        max: Settings::STRETCH_MAX,
        default: Settings::STRETCH_DEFAULT,
        scale: Scale::Linear,
        class: Class::Recompute,
        decimals: 0,
        automatable: true,
    },
    ParamDesc {
        id: TEMPERAMENT_ID,
        name: "Temperament",
        group: "Tuning",
        unit: "",
        labels: &[
            "Equal",
            "Pythagorean",
            "¼-comma meantone",
            "Werckmeister III",
            "Kirnberger III",
            "Vallotti",
            "Young (1799)",
        ],
        min: Settings::TEMPERAMENT_MIN as f32,
        max: Settings::TEMPERAMENT_MAX as f32,
        default: Settings::TEMPERAMENT_DEFAULT as f32,
        scale: Scale::Linear,
        class: Class::Recompute,
        decimals: 0,
        automatable: true,
    },
    ParamDesc {
        id: ROOT_ID,
        name: "Root",
        group: "Tuning",
        unit: "",
        labels: &[
            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
        ],
        min: Settings::ROOT_MIN as f32,
        max: Settings::ROOT_MAX as f32,
        default: Settings::ROOT_DEFAULT as f32,
        scale: Scale::Linear,
        class: Class::Recompute,
        decimals: 0,
        automatable: true,
    },
    // T-050 D2: the input MIDI velocity that strikes as hard as the loudest key press; the input
    // range below it is stretched to the full range (`audio::shape_velocity`). Appended so that
    // index = id − 1 stays true; the editor shows it beside the Velocity curve (same group).
    ParamDesc {
        id: HARDEST_TOUCH_ID,
        name: "Hardest touch",
        group: "Hammer",
        unit: "",
        labels: &[],
        min: 64.0,
        max: 127.0,
        default: 127.0,
        scale: Scale::Linear,
        class: Class::AtStrike,
        decimals: 0,
        automatable: true,
    },
    // T-049 D4: follow an MTS-ESP master when one is connected; it then overrides the other
    // tuning controls. Appended (index = id − 1); the editor shows it on the Edit tab.
    ParamDesc {
        id: MTS_ID,
        name: "MTS-ESP",
        group: "Microtuning",
        unit: "",
        labels: &["Off", "On"],
        min: 0.0,
        max: 1.0,
        default: 1.0,
        scale: Scale::Linear,
        class: Class::Recompute,
        decimals: 0,
        automatable: true,
    },
];
pub const PARAMETERS: ParamTable = ParamTable::new(&DESCRIPTIONS);

/// Whether a tuning control has no effect at the moment (T-049 D4, D5); the editor greys it.
/// `mts_following`: *MTS-ESP* is on and a master is connected.
pub fn is_inactive(
    index: usize,
    cells: &[ParamCell],
    mts_following: bool,
    scala_has_mapping: bool,
) -> bool {
    let scala = cells[TUNING].value() as usize == Settings::TUNING_SCALA;
    match index {
        A4 => mts_following || (scala && scala_has_mapping),
        TUNING => mts_following,
        STRETCH | TEMPERAMENT | ROOT => mts_following || scala,
        _ => false,
    }
}

pub fn param_index(id: ClapId) -> Option<usize> {
    PARAMETERS.index(id.get())
}

pub struct SharedParams {
    pub store: ParamStore,
    pub recompute: Arc<SettingsRequests>,
    /// The loaded Scala tuning (T-049).
    pub scala: ScalaSlot,
}

impl Default for SharedParams {
    fn default() -> Self {
        Self {
            store: ParamStore::new(PARAMETERS),
            recompute: Arc::new(SettingsRequests::default()),
            scala: ScalaSlot::default(),
        }
    }
}

impl SharedParams {
    /// Refreshes the worker mailbox from the applied store, including on activation and
    /// after a concurrent state load and audio callback crossed while updating the mailbox.
    pub fn sync_recompute(&self) {
        let cells = self.store.cells();
        let settings = Settings {
            sustain: cells[SUSTAIN].applied_value(),
            a4_hz: cells[A4].applied_value(),
            tuning: cells[TUNING].applied_value() as usize,
            stretch: cells[STRETCH].applied_value(),
            temperament: cells[TEMPERAMENT].applied_value() as usize,
            root: cells[ROOT].applied_value() as usize,
            mts: cells[MTS].applied_value() >= 0.5,
        };
        if self.recompute.settings() != settings {
            self.recompute.request(settings);
        }
    }

    pub fn update_recompute(&self, index: usize) {
        let value = self.store.cells()[index].applied_value();
        match index {
            SUSTAIN => self.recompute.set_sustain(value),
            A4 => self.recompute.set_a4_hz(value),
            TUNING => self.recompute.set_tuning(value as usize),
            STRETCH => self.recompute.set_stretch(value),
            TEMPERAMENT => self.recompute.set_temperament(value as usize),
            ROOT => self.recompute.set_root(value as usize),
            MTS => self.recompute.set_mts(value >= 0.5),
            _ => {}
        }
    }

    pub fn emit_gui_changes(&self, output: &mut OutputEvents, mut apply_gain: impl FnMut(f32)) {
        self.store.emit_gui_changes(
            |index, event| {
                let id = ClapId::new(PARAMETERS.entries()[index].id);
                match event {
                    GuiEvent::Begin => output.try_push(ParamGestureBeginEvent::new(0, id)),
                    GuiEvent::Value(value) => output.try_push(ParamValueEvent::new(
                        0,
                        id,
                        Pckn::match_all(),
                        f64::from(value),
                    )),
                    GuiEvent::End => output.try_push(ParamGestureEndEvent::new(0, id)),
                }
                .is_ok()
            },
            |index, value| {
                if index == GAIN {
                    apply_gain(value);
                } else {
                    self.update_recompute(index);
                }
            },
        );
    }
}

impl PluginMainThreadParams for PianoMainThread<'_> {
    fn count(&self) -> u32 {
        PARAM_COUNT as u32
    }

    fn get_info(&self, param_index: u32, info: &mut ParamInfoWriter) {
        if let Some(param) = PARAMETERS.entries().get(param_index as usize) {
            let mut flags = ParamInfoFlags::empty();
            if param.automatable {
                flags |= ParamInfoFlags::IS_AUTOMATABLE;
            }
            if !param.labels.is_empty() {
                flags |= ParamInfoFlags::IS_STEPPED | ParamInfoFlags::IS_ENUM;
            }
            info.set(&ParamInfo {
                id: ClapId::new(param.id),
                flags,
                cookie: Default::default(),
                name: param.name.as_bytes(),
                module: param.group.as_bytes(),
                min_value: f64::from(param.min),
                max_value: f64::from(param.max),
                default_value: f64::from(param.default),
            });
        }
    }

    fn get_value(&self, param_id: ClapId) -> Option<f64> {
        let index = param_index(param_id)?;
        Some(f64::from(self.shared.params.store.cells()[index].value()))
    }

    fn value_to_text(
        &self,
        param_id: ClapId,
        value: f64,
        writer: &mut ParamDisplayWriter,
    ) -> std::fmt::Result {
        let index = param_index(param_id).ok_or(std::fmt::Error)?;
        PARAMETERS.entries()[index].format(value, writer)
    }

    fn text_to_value(&self, param_id: ClapId, text: &CStr) -> Option<f64> {
        PARAMETERS.entries()[param_index(param_id)?].parse(text.to_str().ok()?)
    }

    /// Parameter changes while the audio processor is not active.
    fn flush(&self, input: &InputEvents, output: &mut OutputEvents) {
        let params = &self.shared.params;
        params.emit_gui_changes(output, |_| {});
        for event in input {
            if let Some(CoreEventSpace::ParamValue(event)) = event.as_core_event()
                && let Some(index) = event.param_id().and_then(param_index)
            {
                params.store.cells()[index].set_from_host(event.value() as f32);
                if PARAMETERS.entries()[index].class == Class::Recompute {
                    params.update_recompute(index);
                }
            }
        }
        self.warn_if_stretch_unavailable();
        if params.store.needs_gui_flush() {
            self.host.request_callback();
        }
    }
}

impl PluginStateImpl for PianoMainThread<'_> {
    fn save(&self, output: &mut OutputStream) -> Result<(), PluginError> {
        let manifest = self.shared.model.manifest();
        let model = ModelId {
            name: manifest.name.clone(),
            version: manifest.model_version.clone(),
        };
        let mut snapshot = self.shared.params.store.snapshot(Some(model));
        snapshot.theme = self.shared.theme.load(Ordering::Relaxed).into();
        snapshot.editor_size = self.shared.editor_size.kept();
        snapshot.tuning = self.shared.params.scala.files();
        let bytes = snapshot.to_state().ok_or(PluginError::Message(
            "Instruments Piano state exceeds the format limits",
        ))?;
        output.write_all(&bytes)?;
        Ok(())
    }

    fn load(&self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut bytes = Vec::new();
        input
            .take((ParamStore::MAX_STATE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        let snapshot = Snapshot::from_state(&bytes, LEGACY_STATE).ok_or(PluginError::Message(
            "Unknown or corrupt Instruments Piano state",
        ))?;
        self.apply_snapshot(&snapshot).map_err(|error| {
            eprintln!("{}: state not loaded: {error}", crate::PLUGIN_NAME);
            PluginError::Message("Invalid Scala tuning in the Instruments Piano state")
        })?;
        self.shared
            .theme
            .store(snapshot.theme as u8, Ordering::Relaxed);
        self.shared.editor_size.restore(snapshot.editor_size);
        if self.gui.borrow().is_none() {
            self.gui_host_size.set(None);
        }
        Ok(())
    }
}

impl PianoMainThread<'_> {
    pub(crate) fn warn_if_stretch_unavailable(&self) {
        if self.shared.params.store.cells()[TUNING].applied_value() as usize
            != Settings::TUNING_STRETCHED
            || self.shared.model.curves().contains_key("log10_B")
            || self.warned_missing_b.replace(true)
        {
            return;
        }

        let message = c"Instruments Piano: model has no curve.log10_B. Using 0% stretch.";
        if let Some(log) = self.host.get_extension::<HostLog>() {
            log.log(self.host.as_shared(), LogSeverity::Warning, message);
        } else {
            eprintln!("{}", message.to_string_lossy());
        }
    }

    /// Apply either project state or a preset, with the same worker and host notifications.
    /// A Scala tuning that does not parse refuses the whole snapshot, before anything changes.
    pub(crate) fn apply_snapshot(&self, snapshot: &Snapshot) -> Result<(), String> {
        if let Some(files) = &snapshot.tuning {
            tuning::parse(files)?;
        }
        let params = &self.shared.params;
        params
            .scala
            .install(&params.recompute, snapshot.tuning.clone())
            .expect("parsed above");
        params.store.apply_snapshot(snapshot);
        params.sync_recompute();
        self.warn_if_stretch_unavailable();
        let current = self.shared.model.manifest();
        if let Some(saved) = &snapshot.model
            && (saved.name != current.name || saved.version != current.model_version)
            && let Some(log) = self.host.get_extension::<HostLog>()
        {
            // Debug formatting quotes and escapes the identities, including newlines and NULs.
            let message = CString::new(format!(
                "Instruments Piano settings use model {:?} {:?}. The loaded model is {:?} {:?}.",
                saved.name, saved.version, current.name, current.model_version,
            ))
            .unwrap();
            log.log(self.host.as_shared(), LogSeverity::Warning, &message);
        }
        if let Some(host_params) = self.host.get_extension::<HostParams>() {
            host_params.rescan(&self.host, ParamRescanFlags::VALUES);
        }
        if let Some(gui) = self.gui.borrow().as_ref() {
            gui.request_repaint();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    /// The editor's default egui fonts lack symbols such as ♯ and ♭ (shown as boxes in Reaper,
    /// T-018); names, units and labels stay within Latin-1, which they cover.
    #[test]
    fn parameter_text_uses_characters_the_editor_font_has() {
        for desc in PARAMETERS.entries() {
            for text in [desc.name, desc.group, desc.unit]
                .into_iter()
                .chain(desc.labels.iter().copied())
            {
                assert!(
                    text.chars().all(|c| u32::from(c) <= 0xFF),
                    "{text:?} of parameter {} has a character outside Latin-1",
                    desc.id
                );
            }
        }
    }
    use super::*;
    use clack_plugin::events::io::{EventBuffer, OutputEventBuffer, TryPushError};

    #[test]
    fn sustain_and_a4_gui_edits_send_clap_gestures_and_reach_the_worker() {
        let params = SharedParams::default();
        for (index, id, value) in [(SUSTAIN, SUSTAIN_ID, 2.0), (A4, A4_ID, 450.0)] {
            let cell = &params.store.cells()[index];
            assert!(cell.set_gesture(true));
            cell.set_from_gui(value);
            let mut events = EventBuffer::new();
            params.emit_gui_changes(&mut events.as_output(), |_| panic!("unexpected Gain"));
            assert!(cell.set_gesture(false));
            params.emit_gui_changes(&mut events.as_output(), |_| panic!("unexpected Gain"));
            let id = ClapId::new(id);
            let mut events = events.iter();
            assert_eq!(
                events
                    .next()
                    .unwrap()
                    .as_event::<ParamGestureBeginEvent>()
                    .unwrap()
                    .param_id(),
                Some(id)
            );
            let event = events
                .next()
                .unwrap()
                .as_event::<ParamValueEvent>()
                .unwrap();
            assert_eq!(event.param_id(), Some(id));
            assert_eq!(event.value(), f64::from(value));
            assert_eq!(
                events
                    .next()
                    .unwrap()
                    .as_event::<ParamGestureEndEvent>()
                    .unwrap()
                    .param_id(),
                Some(id)
            );
            assert!(events.next().is_none());
        }
        assert_eq!(
            params.recompute.settings(),
            Settings {
                sustain: 2.0,
                a4_hz: 450.0,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn state_load_during_a4_emit_keeps_the_loaded_worker_setting() {
        struct LoadDuringPush<'a>(&'a SharedParams);

        impl OutputEventBuffer for LoadDuringPush<'_> {
            fn try_push(&mut self, event: &UnknownEvent) -> Result<(), TryPushError> {
                if event.as_event::<ParamValueEvent>().is_some() {
                    let mut state = vec![2];
                    for value in [-3.0f32, 1.0, 435.0] {
                        state.extend(value.to_le_bytes());
                    }
                    assert!(self.0.store.load_state(&state, LEGACY_STATE));
                    self.0.sync_recompute();
                }
                Ok(())
            }
        }

        let params = SharedParams::default();
        params.store.cells()[A4].set_from_gui(450.0);
        let mut output = LoadDuringPush(&params);
        params.emit_gui_changes(&mut OutputEvents::from_buffer(&mut output), |_| {});
        assert_eq!(params.store.cells()[A4].applied_value(), 435.0);
        assert_eq!(params.recompute.settings().a4_hz, 435.0);
    }

    /// T-049 D4, D5: what a followed master, a Scala scale and its mapping leave without effect.
    #[test]
    fn inactive_tuning_controls_follow_the_active_source() {
        let params = SharedParams::default();
        let cells = params.store.cells();
        let inactive = |mts, mapping| {
            (0..PARAM_COUNT)
                .filter(|&index| is_inactive(index, cells, mts, mapping))
                .collect::<Vec<_>>()
        };
        assert_eq!(inactive(false, false), [] as [usize; 0]);
        assert_eq!(inactive(false, true), [] as [usize; 0]);
        assert_eq!(
            inactive(true, false),
            [A4, TUNING, STRETCH, TEMPERAMENT, ROOT]
        );
        cells[TUNING].set_from_gui(Settings::TUNING_SCALA as f32);
        assert_eq!(inactive(false, false), [STRETCH, TEMPERAMENT, ROOT]);
        assert_eq!(inactive(false, true), [A4, STRETCH, TEMPERAMENT, ROOT]);
        assert_eq!(
            inactive(true, true),
            [A4, TUNING, STRETCH, TEMPERAMENT, ROOT]
        );
    }
}
