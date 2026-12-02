//! One key's playing state (Piano 13: 88 key states, not a voice pool). Its modes' complex
//! states live in the engine's [`ModeState`](super::resonator::ModeState), in the key's span.

#[cfg(doc)]
use super::contact;

/// The state of one key besides its modes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct KeyState {
    /// The key is down.
    pub held: bool,
    /// The modes are computed; false once they have decayed below the activity threshold.
    pub active: bool,
    /// Hammer contact (T-042): the next contact step (0 after a note-on).
    pub step: u32,
    /// Number of contact steps, [`contact::steps`] of `len`; `step < steps` while in contact.
    pub steps: u32,
    /// Contact length in samples, $T_c f_s$.
    pub len: f64,
}

impl KeyState {
    /// Whether the key's modes decay at the damped rates (format v2, *Damper*).
    pub fn damped(&self, has_damper: bool, pedal: bool) -> bool {
        has_damper && !self.held && !pedal
    }

    /// Whether the hammer is still in contact (the modes have a pending state).
    pub fn in_contact(&self) -> bool {
        self.step < self.steps
    }
}
