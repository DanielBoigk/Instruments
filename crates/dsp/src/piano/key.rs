//! One key's playing state (Piano 13: 88 key states, not a voice pool). Its modes' complex
//! states live in the engine's [`Bank`](super::resonator::Bank), in the key's span.

/// The state of one key besides its modes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyState {
    /// The key is down.
    pub held: bool,
    /// The modes are computed; false once they have decayed below the activity threshold.
    pub active: bool,
}

impl KeyState {
    /// Whether the key's modes decay at the damped rates (format v1, *Damper*).
    pub fn damped(&self, has_damper: bool, pedal: bool) -> bool {
        has_damper && !self.held && !pedal
    }
}
