//! The plugin's parameters, shared between the main thread, the audio thread and the GUI.
//!
//! The only exchange between threads is through atomics: the audio thread never waits.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use clack_plugin::prelude::*;

/// Parameter ids. Stable forever: hosts store automation by id.
pub const PARAM_GAIN: ClapId = ClapId::new(1);

/// Range and default of the gain parameter, in dB.
pub const GAIN_MIN_DB: f32 = -60.0;
pub const GAIN_MAX_DB: f32 = 6.0;
pub const GAIN_DEFAULT_DB: f32 = 0.0;

/// Clamps a gain value in dB to the parameter's range.
pub fn clamp_gain_db(db: f32) -> f32 {
    db.clamp(GAIN_MIN_DB, GAIN_MAX_DB)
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
    /// Set by the GUI when it changed the gain; the audio thread takes it, applies it and
    /// reports it to the host.
    gui_changed: AtomicBool,
    /// Set when the main thread changed the gain for the host (flush while inactive, state
    /// load); the audio thread takes it and applies the new value. Automation reaching the
    /// audio thread itself does not set it (see `publish_gain_db`).
    host_changed: AtomicBool,
    /// Whether the user is currently dragging the gain control (for host gesture events).
    gui_gesture: AtomicBool,
    /// Whether the GUI is open (keeps processing alive so GUI edits reach the host).
    gui_open: AtomicBool,
}

impl Default for SharedParams {
    fn default() -> Self {
        Self {
            gain_db: AtomicF32::new(GAIN_DEFAULT_DB),
            gui_changed: AtomicBool::new(false),
            host_changed: AtomicBool::new(false),
            gui_gesture: AtomicBool::new(false),
            gui_open: AtomicBool::new(false),
        }
    }
}

impl SharedParams {
    pub fn gain_db(&self) -> f32 {
        self.gain_db.load()
    }

    /// Sets the gain from the host side on the main thread (flush while inactive, state load):
    /// no report back to the host; the audio thread applies it when it takes the flag.
    pub fn set_gain_db_from_host(&self, db: f32) {
        self.gain_db.store(clamp_gain_db(db));
        self.host_changed.store(true, Ordering::Release);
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
        self.gain_db.store(clamp_gain_db(db));
        self.gui_changed.store(true, Ordering::Release);
    }

    /// Takes the "changed by the GUI" flag.
    pub fn take_gui_change(&self) -> bool {
        self.gui_changed.swap(false, Ordering::Acquire)
    }

    pub fn set_gesture(&self, active: bool) {
        self.gui_gesture.store(active, Ordering::Relaxed)
    }
    pub fn gesture(&self) -> bool {
        self.gui_gesture.load(Ordering::Relaxed)
    }

    pub fn set_gui_open(&self, open: bool) {
        self.gui_open.store(open, Ordering::Relaxed)
    }
    pub fn gui_open(&self) -> bool {
        self.gui_open.load(Ordering::Relaxed)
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
        assert!(p.take_gui_change());
        assert!(!p.take_gui_change());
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
        assert!(!p.take_gui_change());
    }
}
