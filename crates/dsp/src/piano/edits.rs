//! Per-note edits on top of the fitted model (T-047 D1, D2): six fields per key, each an offset
//! that composes with the instrument-wide value of the same quantity. Built and changed off the
//! audio thread; the coefficient worker applies them in [`CoeffSet`](super::coeffs::CoeffSet).

use instruments_model_format::piano::{FIRST_MIDI, KEYS};

/// One editable quantity of a note. The discriminant is the field's index in [`NoteEdits`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum NoteField {
    /// Cents; every mode of the key by one ratio, on top of the tuning.
    Tune = 0,
    /// dB, added to the key's excitation in every layer.
    Level = 1,
    /// dB per octave of partial number, added to the excitation (`b · log2 p`).
    Brightness = 2,
    /// Factor on the free decay times.
    Sustain = 3,
    /// Factor on the damped decay times (longer release above 1).
    Release = 4,
    /// Factor on the hammer contact time of every layer.
    Contact = 5,
}

impl NoteField {
    pub const COUNT: usize = 6;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Tune,
        Self::Level,
        Self::Brightness,
        Self::Sustain,
        Self::Release,
        Self::Contact,
    ];

    /// The value that changes nothing.
    pub const fn neutral(self) -> f32 {
        match self {
            Self::Tune | Self::Level | Self::Brightness => 0.0,
            Self::Sustain | Self::Release | Self::Contact => 1.0,
        }
    }

    /// Whether the field composes by multiplication (else by addition).
    pub const fn is_factor(self) -> bool {
        matches!(self, Self::Sustain | Self::Release | Self::Contact)
    }

    /// The effective value of `note` on top of `instrument` (D2).
    pub fn compose(self, instrument: f32, note: f32) -> f32 {
        if self.is_factor() {
            instrument * note
        } else {
            instrument + note
        }
    }
}

/// The edits of all 88 keys: a value per field and whether the field is overridden. A field
/// that is not overridden holds its neutral value, so the coefficients only read `value`.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteEdits {
    values: [[f32; NoteField::COUNT]; KEYS],
    present: [u8; KEYS],
}

impl Default for NoteEdits {
    fn default() -> Self {
        Self {
            values: [NoteField::ALL.map(NoteField::neutral); KEYS],
            present: [0; KEYS],
        }
    }
}

impl NoteEdits {
    fn index(midi: u8) -> Option<usize> {
        let k = usize::from(midi.checked_sub(FIRST_MIDI)?);
        (k < KEYS).then_some(k)
    }

    /// The note's value of `field`, neutral when not overridden (or outside the keyboard).
    pub fn value(&self, midi: u8, field: NoteField) -> f32 {
        Self::index(midi).map_or(field.neutral(), |k| self.values[k][field as usize])
    }

    /// The same by key index 0..88 (A0 = 0).
    pub fn key_value(&self, k: usize, field: NoteField) -> f32 {
        self.values[k][field as usize]
    }

    /// The override, if the note has one.
    pub fn get(&self, midi: u8, field: NoteField) -> Option<f32> {
        let k = Self::index(midi)?;
        (self.present[k] & (1 << field as usize) != 0).then_some(self.values[k][field as usize])
    }

    /// Overrides `field` of `midi`. A non-finite value or a note outside the keyboard is
    /// ignored and returns `false`. An override equal to the neutral value is kept (Spec 003).
    pub fn set(&mut self, midi: u8, field: NoteField, value: f32) -> bool {
        let Some(k) = Self::index(midi).filter(|_| value.is_finite()) else {
            return false;
        };
        self.values[k][field as usize] = value;
        self.present[k] |= 1 << field as usize;
        true
    }

    /// Removes the override (reset).
    pub fn clear(&mut self, midi: u8, field: NoteField) {
        if let Some(k) = Self::index(midi) {
            self.values[k][field as usize] = field.neutral();
            self.present[k] &= !(1 << field as usize);
        }
    }

    /// Removes every override of one note.
    pub fn clear_note(&mut self, midi: u8) {
        for field in NoteField::ALL {
            self.clear(midi, field);
        }
    }

    /// Number of overridden fields of a note.
    pub fn count(&self, midi: u8) -> u32 {
        Self::index(midi).map_or(0, |k| self.present[k].count_ones())
    }

    pub fn is_empty(&self) -> bool {
        self.present.iter().all(|&p| p == 0)
    }

    /// Every override as `(midi, field, value)`, in note and field order.
    pub fn iter(&self) -> impl Iterator<Item = (u8, NoteField, f32)> + '_ {
        (0..KEYS).flat_map(move |k| {
            NoteField::ALL
                .into_iter()
                .filter(move |&f| self.present[k] & (1 << f as usize) != 0)
                .map(move |f| (FIRST_MIDI + k as u8, f, self.values[k][f as usize]))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_get_clear_count_and_iterate() {
        let mut edits = NoteEdits::default();
        assert!(edits.is_empty());
        assert_eq!(edits.value(60, NoteField::Sustain), 1.0);
        assert!(edits.set(60, NoteField::Tune, 3.0));
        assert!(edits.set(60, NoteField::Sustain, 1.0)); // neutral, still an override
        assert!(edits.set(21, NoteField::Level, -2.0));
        assert!(!edits.set(20, NoteField::Level, 1.0));
        assert!(!edits.set(109, NoteField::Level, 1.0));
        assert!(!edits.set(60, NoteField::Level, f32::NAN));
        assert_eq!(edits.get(60, NoteField::Tune), Some(3.0));
        assert_eq!(edits.get(60, NoteField::Sustain), Some(1.0));
        assert_eq!(edits.get(60, NoteField::Level), None);
        assert_eq!(edits.count(60), 2);
        assert_eq!(
            edits.iter().collect::<Vec<_>>(),
            [
                (21, NoteField::Level, -2.0),
                (60, NoteField::Tune, 3.0),
                (60, NoteField::Sustain, 1.0)
            ]
        );
        edits.clear(60, NoteField::Tune);
        assert_eq!(edits.get(60, NoteField::Tune), None);
        assert_eq!(edits.value(60, NoteField::Tune), 0.0);
        edits.clear_note(60);
        edits.clear_note(21);
        assert!(edits.is_empty());
        assert_eq!(edits, NoteEdits::default());
    }

    #[test]
    fn composition_adds_offsets_and_multiplies_factors() {
        assert_eq!(NoteField::Tune.compose(-5.0, 3.0), -2.0);
        assert_eq!(NoteField::Brightness.compose(1.0, 0.5), 1.5);
        assert_eq!(NoteField::Sustain.compose(2.0, 0.5), 1.0);
        for field in NoteField::ALL {
            assert_eq!(field.compose(0.75, field.neutral()), 0.75);
        }
    }
}
