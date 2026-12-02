//! The plugin's parameters, shared between the main thread, the audio thread and the GUI.
//!
//! The only exchange between threads is through atomics: the audio thread never waits.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use clack_plugin::events::event_types::{
    ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent,
};
use clack_plugin::prelude::*;

/// Parameter ids. Stable forever: hosts store automation by id.
pub const PARAM_GAIN: ClapId = ClapId::new(1);

/// Range and default of the gain parameter, in dB.
pub const GAIN_MIN_DB: f32 = -60.0;
pub const GAIN_MAX_DB: f32 = 6.0;
pub const GAIN_DEFAULT_DB: f32 = 0.0;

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

/// An `f32` that can be read and written from any thread without locking.
#[derive(Debug)]
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    pub fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    pub fn load(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    pub fn store(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
}

/// Parameter state visible to every thread.
#[derive(Debug)]
pub struct SharedParams {
    /// Current gain in dB: the value the host, the GUI and the audio thread agree on.
    gain_db: AtomicF32,
    /// Latest pending GUI value, kept separate from host automation until accepted.
    gui_gain: AtomicU32,
    /// Set when the main thread changed the gain for the host (flush while inactive, state
    /// load); the audio thread takes it and applies the new value. Automation reaching the
    /// audio thread itself does not set it (see `publish_gain_db`).
    host_changed: AtomicBool,
    /// Whether the user is currently dragging the gain control (for host gesture events).
    gui_gesture: AtomicBool,
    gesture_reported: AtomicBool,
}

impl Default for SharedParams {
    fn default() -> Self {
        Self {
            gain_db: AtomicF32::new(GAIN_DEFAULT_DB),
            gui_gain: AtomicU32::new(NO_GUI_GAIN),
            host_changed: AtomicBool::new(false),
            gui_gesture: AtomicBool::new(false),
            gesture_reported: AtomicBool::new(false),
        }
    }
}

impl SharedParams {
    pub fn gain_db(&self) -> f32 {
        match self.gui_gain.load(Ordering::Acquire) {
            NO_GUI_GAIN => self.applied_gain_db(),
            pending => f32::from_bits(pending),
        }
    }

    pub fn applied_gain_db(&self) -> f32 {
        self.gain_db.load()
    }

    /// Sets the gain from the host side on the main thread (flush while inactive, state load):
    /// no report back to the host; the audio thread applies it when it takes the flag.
    pub fn set_gain_db_from_host(&self, db: f32) {
        self.gain_db.store(clamp_gain_db(db));
        self.host_changed.store(true, Ordering::Release);
    }

    /// Sets the gain from a loaded state: the loaded value replaces any GUI edit that has not
    /// reached the host yet, which would otherwise override it at the next flush.
    pub fn load_gain_db(&self, db: f32) {
        self.gui_gain.store(NO_GUI_GAIN, Ordering::Release);
        self.set_gain_db_from_host(db);
    }

    /// Publishes the gain the audio thread has already applied (host automation in `process`
    /// or the active `flush`), so the GUI and a state save see it. Sets no flag: the audio
    /// thread would only re-apply its own value.
    pub fn publish_gain_db(&self, db: f32) {
        self.gain_db.store(clamp_gain_db(db));
    }

    /// Takes the "changed from the host side" flag.
    pub fn take_host_change(&self) -> bool {
        self.host_changed.swap(false, Ordering::Acquire)
    }

    /// Sets the gain from the GUI: the audio thread reports it to the host.
    pub fn set_gain_db_from_gui(&self, db: f32) {
        self.gui_gain
            .store(clamp_gain_db(db).to_bits(), Ordering::Release);
    }

    pub fn set_gesture(&self, active: bool) -> bool {
        self.gui_gesture.swap(active, Ordering::AcqRel) != active
    }

    pub fn needs_gui_flush(&self) -> bool {
        self.gui_gain.load(Ordering::Acquire) != NO_GUI_GAIN
            || self.gui_gesture.load(Ordering::Acquire)
                != self.gesture_reported.load(Ordering::Relaxed)
    }

    /// Sends pending editor events from either parameter flush or process. CLAP serializes them.
    pub fn emit_gui_change(&self, output: &mut OutputEvents) -> Option<f32> {
        let pending = self.gui_gain.load(Ordering::Acquire);
        let gesture = self.gui_gesture.load(Ordering::Acquire);
        let mut reported = self.gesture_reported.load(Ordering::Relaxed);

        // A click or keyboard edit may have ended before the host schedules a callback.
        if (gesture || pending != NO_GUI_GAIN) && !reported {
            output
                .try_push(ParamGestureBeginEvent::new(0, PARAM_GAIN))
                .ok()?;
            self.gesture_reported.store(true, Ordering::Relaxed);
            reported = true;
        }

        let mut applied = None;
        if pending != NO_GUI_GAIN {
            let gain = f32::from_bits(pending);
            output
                .try_push(ParamValueEvent::new(
                    0,
                    PARAM_GAIN,
                    Pckn::match_all(),
                    f64::from(gain),
                ))
                .ok()?;
            self.publish_gain_db(gain);
            // A newer edit may have arrived while the host was accepting this event.
            let _ = self.gui_gain.compare_exchange(
                pending,
                NO_GUI_GAIN,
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
/// Version 1: `[1u8][gain_db: f32 little-endian]`.
pub mod state {
    pub const VERSION: u8 = 1;

    pub fn encode(gain_db: f32) -> [u8; 5] {
        let g = gain_db.to_le_bytes();
        [VERSION, g[0], g[1], g[2], g[3]]
    }

    /// Decodes a saved state; `None` for an unknown version or any other length than five
    /// bytes, so a future longer format must bump the version, never extend version 1.
    pub fn decode(bytes: &[u8]) -> Option<f32> {
        match bytes {
            [VERSION, a, b, c, d] => Some(f32::from_le_bytes([*a, *b, *c, *d])),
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
        assert_eq!(state::decode(&state::encode(-12.5)), Some(-12.5));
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
        assert!(p.take_host_change(), "a host-side set must set the flag");
        assert!(!p.take_host_change(), "the flag must be taken once");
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
        params.publish_gain_db(-3.0);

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
        params.publish_gain_db(-3.0);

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
        assert!(params.take_host_change());

        let mut events = EventBuffer::new();
        assert_eq!(params.emit_gui_change(&mut events.as_output()), None);
        assert!(
            events
                .iter()
                .all(|event| event.as_event::<ParamValueEvent>().is_none())
        );
        assert_eq!(params.applied_gain_db(), -3.0);
    }

    #[test]
    fn audio_thread_publish_sets_no_flag() {
        let p = SharedParams::default();
        p.publish_gain_db(-6.0);
        assert_eq!(p.gain_db(), -6.0);
        assert!(
            !p.take_host_change(),
            "the audio thread's own write-back must not ask it to re-apply the gain"
        );
        assert!(!p.needs_gui_flush());
    }
}
