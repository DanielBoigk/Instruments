//! Microtuning shared by all instruments (T-049): Scala `.scl`/`.kbm` files and the MTS-ESP
//! client. Both give frequencies per MIDI note; an instrument maps them onto its own keys.

#![deny(unsafe_code)]

#[allow(unsafe_code)] // dynamic loading and the libMTS ABI, the crate's only unsafe code
pub mod mts;
pub mod scala;

pub use mts::{LibMts, MtsClient};
pub use scala::{KeyboardMap, NoteTuning, ScalaError, Scale, note_tunings};
