//! The plugin's parameters, shared between the main thread, the audio thread and the GUI.
//!
//! The only exchange between threads is through atomics: the audio thread never waits.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use clack_plugin::events::event_types::{
    ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent,
};
use clack_plugin::prelude::*;
use instruments_dsp::piano::{Settings, SettingsRequests};

/// Parameter ids. Stable forever: hosts store automation by id.
pub const PARAM_GAIN: ClapId = ClapId::new(1);
pub const PARAM_SUSTAIN: ClapId = ClapId::new(2);
pub const PARAM_A4: ClapId = ClapId::new(3);

/// Range and default of the gain parameter, in dB.
pub const GAIN_MIN_DB: f32 = -60.0;
pub const GAIN_MAX_DB: f32 = 6.0;
pub const GAIN_DEFAULT_DB: f32 = 0.0;

pub struct Param {
    pub id: ClapId,
    pub name: &'static [u8],
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
}

pub const PARAMETERS: [Param; 3] = [
    Param {
        id: PARAM_GAIN,
        name: b"Gain",
        min: GAIN_MIN_DB,
        max: GAIN_MAX_DB,
        default: GAIN_DEFAULT_DB,
        unit: "dB",
    },
    Param {
        id: PARAM_SUSTAIN,
        name: b"Sustain",
        min: Settings::SUSTAIN_MIN,
        max: Settings::SUSTAIN_MAX,
        default: Settings::SUSTAIN_DEFAULT,
        unit: "×",
    },
    Param {
        id: PARAM_A4,
        name: b"A4",
        min: Settings::A4_MIN,
        max: Settings::A4_MAX,
        default: Settings::A4_DEFAULT,
        unit: "Hz",
    },
];

// A reserved NaN encoding. Valid gain values are finite.
const NO_GUI_GAIN: u32 = u32::MAX;

/// Clamps a gain value in dB to the parameter's range.
pub fn clamp_gain_db(db: f32) -> f32 {
    if db.is_nan() {
        GAIN_DEFAULT_DB
    } else {
        db.clamp(GAIN_MIN_DB, GAIN_MAX_DB)
    }
}

/// Bits of a gain word: the value's `f32` bits in the low half.
const VALUE: u64 = 0xFFFF_FFFF;
/// In the applied gain word: the main thread changed the value, the audio thread applies it.
const HOST_CHANGED: u64 = 1 << 32;
/// In the applied gain word, the main thread's write count; in the GUI word, the edit count.
const COUNT_SHIFT: u32 = 33;

fn count_of(word: u64) -> u32 {
    (word >> COUNT_SHIFT) as u32
}

fn with_count(count: u32, word: u64) -> u64 {
    (u64::from(count & (u32::MAX >> 1)) << COUNT_SHIFT) | (word & (HOST_CHANGED | VALUE))
}

fn bits(db: f32) -> u64 {
    u64::from(db.to_bits())
}

/// Parameter state visible to every thread.
///
/// Each value lives in one 64-bit word with a write count, so that a write which raced another
/// thread's can be detected with one compare-exchange; the audio thread never loops on one.
#[derive(Debug)]
pub struct SharedParams {
    pub recompute: Arc<SettingsRequests>,
    /// Current gain in dB (`VALUE` bits): the value the host, the GUI and the audio thread
    /// agree on. `HOST_CHANGED` is set with every main-thread write (flush while inactive,
    /// state load) in the same atomic step, and the count advances with it, so the audio
    /// thread's write-back of a value it applied cannot overwrite such a write (see
    /// `publish_gain_db`).
    gain: AtomicU64,
    /// Latest pending GUI value (`VALUE` bits, `NO_GUI_GAIN` when none), kept separate from
    /// host automation until the host accepts it; the count advances with every GUI edit and
    /// state load, so an accepted event clears only the edit it carried.
    gui_gain: AtomicU64,
    /// Whether the user is currently dragging the gain control (for host gesture events).
    gui_gesture: AtomicBool,
    gesture_reported: AtomicBool,
}

impl Default for SharedParams {
    fn default() -> Self {
        Self {
            recompute: Arc::new(SettingsRequests::default()),
            gain: AtomicU64::new(bits(GAIN_DEFAULT_DB)),
            gui_gain: AtomicU64::new(u64::from(NO_GUI_GAIN)),
            gui_gesture: AtomicBool::new(false),
            gesture_reported: AtomicBool::new(false),
        }
    }
}

impl SharedParams {
    pub fn value(&self, id: ClapId) -> Option<f32> {
        match id {
            PARAM_GAIN => Some(self.gain_db()),
            PARAM_SUSTAIN => Some(self.recompute.settings().sustain),
            PARAM_A4 => Some(self.recompute.settings().a4_hz),
            _ => None,
        }
    }

    pub fn set_recompute_from_host(&self, id: Option<ClapId>, value: f32) {
        match id {
            Some(PARAM_SUSTAIN) => self.recompute.set_sustain(value),
            Some(PARAM_A4) => self.recompute.set_a4_hz(value),
            _ => {}
        }
    }

    pub fn gain_db(&self) -> f32 {
        match self.gui_gain.load(Ordering::Acquire) as u32 {
            NO_GUI_GAIN => self.applied_gain_db(),
            pending => f32::from_bits(pending),
        }
    }

    pub fn applied_gain_db(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Acquire) as u32)
    }

    /// Sets the gain from the host side on the main thread (flush while inactive, state load):
    /// no report back to the host; the audio thread applies it when it takes the flag.
    pub fn set_gain_db_from_host(&self, db: f32) {
        let value = bits(clamp_gain_db(db)) | HOST_CHANGED;
        let _ = self
            .gain
            .try_update(Ordering::AcqRel, Ordering::Acquire, |word| {
                Some(with_count(count_of(word).wrapping_add(1), value))
            });
    }

    /// The main thread's write count.
    pub fn gain_epoch(&self) -> u32 {
        count_of(self.gain.load(Ordering::Acquire))
    }

    /// Sets the gain from a loaded state: the loaded value replaces any GUI edit that has not
    /// reached the host yet, which would otherwise override it at the next flush.
    pub fn load_gain_db(&self, db: f32) {
        self.set_gui_word(NO_GUI_GAIN);
        self.set_gain_db_from_host(db);
    }

    /// Publishes the gain the audio thread has already applied (host automation in `process`
    /// or the active `flush`), so the GUI and a state save see it. Sets no flag: the audio
    /// thread would only re-apply its own value. `since` is [`Self::gain_epoch`] read before
    /// the value was applied: if the main thread wrote the gain since (a state load), its value
    /// and its flag stay, so the audio thread applies it in the next block.
    pub fn publish_gain_db(&self, db: f32, since: u32) {
        let word = self.gain.load(Ordering::Acquire);
        if count_of(word) != since {
            return;
        }
        // Only a main-thread write can change the word meanwhile, and it advances the count,
        // so a failed exchange means that write wins: no retry.
        let _ = self.gain.compare_exchange(
            word,
            (word & !VALUE) | bits(clamp_gain_db(db)),
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    }

    /// Takes the "changed from the host side" flag, with the main thread's write count at that
    /// moment: the `since` for [`Self::publish_gain_db`] of what the audio thread applies after
    /// it. Read in the same atomic step, so a load is either seen here (flag and value) or
    /// rejects the write-back (and its flag stays for the next block).
    pub fn take_host_change(&self) -> (bool, u32) {
        let word = self.gain.fetch_and(!HOST_CHANGED, Ordering::AcqRel);
        (word & HOST_CHANGED != 0, count_of(word))
    }

    /// Sets the gain from the GUI: the audio thread reports it to the host.
    pub fn set_gain_db_from_gui(&self, db: f32) {
        self.set_gui_word(clamp_gain_db(db).to_bits());
    }

    fn set_gui_word(&self, value: u32) {
        let _ = self
            .gui_gain
            .try_update(Ordering::AcqRel, Ordering::Acquire, |word| {
                Some(with_count(count_of(word).wrapping_add(1), u64::from(value)))
            });
    }

    pub fn set_gesture(&self, active: bool) -> bool {
        self.gui_gesture.swap(active, Ordering::AcqRel) != active
    }

    pub fn needs_gui_flush(&self) -> bool {
        self.gui_gain.load(Ordering::Acquire) as u32 != NO_GUI_GAIN
            || self.gui_gesture.load(Ordering::Acquire)
                != self.gesture_reported.load(Ordering::Relaxed)
    }

    /// Sends pending editor events from either parameter flush or process. CLAP serializes them.
    pub fn emit_gui_change(&self, output: &mut OutputEvents) -> Option<f32> {
        // Read before the pending value: a state load clears it before it writes the gain.
        let since = self.gain_epoch();
        let pending = self.gui_gain.load(Ordering::Acquire);
        let pending_value = pending as u32;
        let gesture = self.gui_gesture.load(Ordering::Acquire);
        let mut reported = self.gesture_reported.load(Ordering::Relaxed);

        // A click or keyboard edit may have ended before the host schedules a callback.
        if (gesture || pending_value != NO_GUI_GAIN) && !reported {
            output
                .try_push(ParamGestureBeginEvent::new(0, PARAM_GAIN))
                .ok()?;
            self.gesture_reported.store(true, Ordering::Relaxed);
            reported = true;
        }

        let mut applied = None;
        if pending_value != NO_GUI_GAIN {
            let gain = f32::from_bits(pending_value);
            output
                .try_push(ParamValueEvent::new(
                    0,
                    PARAM_GAIN,
                    Pckn::match_all(),
                    f64::from(gain),
                ))
                .ok()?;
            self.publish_gain_db(gain, since);
            // Clears only the edit this event carried: a newer edit or a load since then
            // advanced the count. Only the GUI and the main thread write the word, so a failed
            // exchange needs no retry.
            let _ = self.gui_gain.compare_exchange(
                pending,
                (pending & !VALUE) | u64::from(NO_GUI_GAIN),
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            applied = Some(gain);
        }

        if !gesture
            && reported
            && output
                .try_push(ParamGestureEndEvent::new(0, PARAM_GAIN))
                .is_ok()
        {
            self.gesture_reported.store(false, Ordering::Relaxed);
        }
        applied
    }
}

/// Plugin state format, saved by the host with the project.
///
/// Version 1 stores gain in dB. Version 2 stores gain in dB, sustain, and A4 in Hz.
/// Both start with one version byte followed by the values as little-endian f32s.
pub mod state {
    use super::Settings;

    pub const VERSION: u8 = 2;

    pub fn encode(gain_db: f32, settings: Settings) -> [u8; 13] {
        let mut bytes = [VERSION; 13];
        for (out, value) in bytes[1..].as_chunks_mut::<4>().0.iter_mut().zip([
            gain_db,
            settings.sustain,
            settings.a4_hz,
        ]) {
            *out = value.to_le_bytes();
        }
        bytes
    }

    /// Rejects unknown versions and incorrect payload lengths.
    pub fn decode(bytes: &[u8]) -> Option<(f32, Settings)> {
        let (&version, data) = bytes.split_first()?;
        let mut values = data
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(f32::from_le_bytes);
        match (version, data.len()) {
            (1, 4) => Some((values.next()?, Settings::default())),
            (VERSION, 12) => Some((
                values.next()?,
                Settings {
                    sustain: values.next()?,
                    a4_hz: values.next()?,
                },
            )),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clack_plugin::events::io::EventBuffer;

    #[test]
    fn state_round_trip() {
        let settings = Settings {
            sustain: 2.0,
            a4_hz: 450.0,
        };
        assert_eq!(
            state::decode(&state::encode(-12.5, settings)),
            Some((-12.5, settings))
        );
        assert_eq!(state::decode(&[2, 0, 0, 0, 0]), None);
        assert_eq!(state::decode(&[1, 0]), None);
        assert_eq!(
            state::decode(&[1, 0, 0, 0, 0, 0]),
            None,
            "no trailing bytes"
        );
    }

    #[test]
    fn gain_is_clamped() {
        let p = SharedParams::default();
        p.set_gain_db_from_host(100.0);
        assert_eq!(p.gain_db(), GAIN_MAX_DB);
        assert!(p.take_host_change().0, "a host-side set must set the flag");
        assert!(!p.take_host_change().0, "the flag must be taken once");
        p.set_gain_db_from_gui(-1000.0);
        assert_eq!(p.gain_db(), GAIN_MIN_DB);
        let mut events = EventBuffer::new();
        assert_eq!(
            p.emit_gui_change(&mut events.as_output()),
            Some(GAIN_MIN_DB)
        );
        assert_eq!(p.emit_gui_change(&mut events.as_output()), None);
        let event = events
            .iter()
            .find_map(|event| event.as_event::<ParamValueEvent>())
            .unwrap();
        assert_eq!(event.value(), f64::from(GAIN_MIN_DB));
    }

    #[test]
    fn host_automation_preserves_the_pending_gui_gain() {
        let params = SharedParams::default();
        params.set_gain_db_from_gui(-12.0);
        params.publish_gain_db(-3.0, params.gain_epoch());

        let mut events = EventBuffer::new();
        assert_eq!(params.emit_gui_change(&mut events.as_output()), Some(-12.0));
        let value = events
            .iter()
            .find_map(|event| event.as_event::<ParamValueEvent>());
        assert_eq!(value.unwrap().value(), -12.0);
    }

    #[test]
    fn rejected_events_resume_without_duplicates() {
        use clack_plugin::events::io::{OutputEventBuffer, TryPushError};

        struct Limited {
            events: EventBuffer,
            remaining: usize,
        }

        impl OutputEventBuffer for Limited {
            fn try_push(&mut self, event: &UnknownEvent) -> Result<(), TryPushError> {
                if self.remaining == 0 {
                    return Err(TryPushError::new());
                }
                self.remaining -= 1;
                self.events.push(event);
                Ok(())
            }
        }

        let params = SharedParams::default();
        params.set_gain_db_from_gui(-12.0);
        let mut output = Limited {
            events: EventBuffer::new(),
            remaining: 1,
        };

        // Accept begin, reject value.
        assert_eq!(
            params.emit_gui_change(&mut OutputEvents::from_buffer(&mut output)),
            None
        );
        assert!(params.needs_gui_flush());
        params.publish_gain_db(-3.0, params.gain_epoch());

        // Accept the original value, reject end.
        output.remaining = 1;
        assert_eq!(
            params.emit_gui_change(&mut OutputEvents::from_buffer(&mut output)),
            Some(-12.0)
        );
        assert!(params.needs_gui_flush());

        output.remaining = 1;
        assert_eq!(
            params.emit_gui_change(&mut OutputEvents::from_buffer(&mut output)),
            None
        );
        assert!(!params.needs_gui_flush());
        let mut events = output.events.iter();
        assert!(
            events
                .next()
                .unwrap()
                .as_event::<ParamGestureBeginEvent>()
                .is_some()
        );
        assert_eq!(
            events
                .next()
                .unwrap()
                .as_event::<ParamValueEvent>()
                .unwrap()
                .value(),
            -12.0
        );
        assert!(
            events
                .next()
                .unwrap()
                .as_event::<ParamGestureEndEvent>()
                .is_some()
        );
        assert!(events.next().is_none());
    }

    #[test]
    fn state_load_discards_the_pending_gui_gain() {
        let params = SharedParams::default();
        params.set_gain_db_from_gui(-12.0);
        params.load_gain_db(-3.0);
        assert_eq!(params.gain_db(), -3.0);
        assert!(params.take_host_change().0);

        let mut events = EventBuffer::new();
        assert_eq!(params.emit_gui_change(&mut events.as_output()), None);
        assert!(
            events
                .iter()
                .all(|event| event.as_event::<ParamValueEvent>().is_none())
        );
        assert_eq!(params.applied_gain_db(), -3.0);
    }

    /// Accepts every event and runs a main-thread state load while the pending GUI value is
    /// pushed: a legal interleaving, since `state.load` may run while `process` does.
    struct LoadDuringValuePush<'a> {
        events: EventBuffer,
        params: &'a SharedParams,
    }

    impl clack_plugin::events::io::OutputEventBuffer for LoadDuringValuePush<'_> {
        fn try_push(
            &mut self,
            event: &UnknownEvent,
        ) -> Result<(), clack_plugin::events::io::TryPushError> {
            if event.as_event::<ParamValueEvent>().is_some() {
                self.params.load_gain_db(-3.0);
            }
            self.events.push(event);
            Ok(())
        }
    }

    #[test]
    fn state_load_wins_over_an_in_flight_gui_emit() {
        let params = SharedParams::default();
        params.set_gain_db_from_gui(-12.0);
        let mut output = LoadDuringValuePush {
            events: EventBuffer::new(),
            params: &params,
        };
        params.emit_gui_change(&mut OutputEvents::from_buffer(&mut output));

        assert!(params.take_host_change().0, "the load sets the flag");
        assert_eq!(params.applied_gain_db(), -3.0, "the loaded value is kept");
        assert_eq!(params.gain_db(), -3.0);
        let mut events = EventBuffer::new();
        assert_eq!(params.emit_gui_change(&mut events.as_output()), None);
    }

    /// While the pending GUI value is pushed, a state load runs and the user then makes a new
    /// edit with the same value (an ABA on the pending slot).
    struct LoadAndReeditDuringValuePush<'a> {
        events: EventBuffer,
        params: &'a SharedParams,
    }

    impl clack_plugin::events::io::OutputEventBuffer for LoadAndReeditDuringValuePush<'_> {
        fn try_push(
            &mut self,
            event: &UnknownEvent,
        ) -> Result<(), clack_plugin::events::io::TryPushError> {
            if event.as_event::<ParamValueEvent>().is_some() {
                self.params.load_gain_db(-3.0);
                self.params.set_gain_db_from_gui(-12.0);
            }
            self.events.push(event);
            Ok(())
        }
    }

    #[test]
    fn a_new_gui_edit_with_the_same_value_survives_an_older_emit() {
        let params = SharedParams::default();
        params.set_gain_db_from_gui(-12.0);
        let mut output = LoadAndReeditDuringValuePush {
            events: EventBuffer::new(),
            params: &params,
        };
        params.emit_gui_change(&mut OutputEvents::from_buffer(&mut output));
        assert!(params.needs_gui_flush(), "the new edit is still pending");
        assert_eq!(params.gain_db(), -12.0);
        let mut events = EventBuffer::new();
        assert_eq!(params.emit_gui_change(&mut events.as_output()), Some(-12.0));
    }

    #[test]
    fn state_load_wins_over_a_concurrent_automation_write_back() {
        let params = SharedParams::default();
        let since = params.gain_epoch(); // the audio thread starts a block
        params.load_gain_db(-3.0); // main thread, during that block
        params.publish_gain_db(-6.0, since); // host automation applied in the block
        assert_eq!(params.applied_gain_db(), -3.0);
        assert!(params.take_host_change().0);
    }

    /// The audio thread's order in `process` and the active `flush`: take the host flag (and
    /// apply the shared value if set), apply input automation, write it back.
    fn audio_block(params: &SharedParams, dsp: &mut f32, automation: Option<f32>, load: bool) {
        let since = params.take_host_change();
        if load {
            // the main thread, between the flag and the automation
            params.load_gain_db(-3.0);
        }
        let (changed, since) = since;
        if changed {
            *dsp = params.applied_gain_db();
        }
        if let Some(db) = automation {
            *dsp = db;
            params.publish_gain_db(db, since);
        }
    }

    #[test]
    fn dsp_and_shared_gain_agree_after_a_load_during_a_block() {
        for load_after_take in [false, true] {
            let params = SharedParams::default();
            let mut dsp = 0.0;
            if !load_after_take {
                params.load_gain_db(-3.0);
            }
            audio_block(&params, &mut dsp, Some(-6.0), load_after_take);
            audio_block(&params, &mut dsp, None, false); // the next block, no events
            assert_eq!(
                dsp,
                params.applied_gain_db(),
                "load after take: {load_after_take}"
            );
        }
    }

    #[test]
    fn audio_thread_publish_sets_no_flag() {
        let p = SharedParams::default();
        p.publish_gain_db(-6.0, p.gain_epoch());
        assert_eq!(p.gain_db(), -6.0);
        assert!(
            !p.take_host_change().0,
            "the audio thread's own write-back must not ask it to re-apply the gain"
        );
        assert!(!p.needs_gui_flush());
    }
}
