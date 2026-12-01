//! The piano engine, stage 1: the *measured modal* model of format v1 (T-008).
//!
//! 88 key states whose modes are complex one-pole resonators in delta form (Piano 13), excited
//! by an impulse per note-on, heard through complex gains per output channel, damped by the
//! key's damper when the key is up and the sustain pedal is not held. It plays a
//! `PianoModelV1` exactly as the Julia reference renders it (`ReferencePiano.render_events`),
//! checked against the model's golden vectors.

mod coeffs;
mod engine;
mod key;
mod model;
pub mod resonator;

pub use engine::{ACTIVITY_THRESHOLD, PianoEngine};
pub use model::ModelError;
