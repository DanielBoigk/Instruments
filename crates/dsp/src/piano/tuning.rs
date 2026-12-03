//! First-partial targets for the measured piano.

use instruments_model_format::piano::{FIRST_MIDI, KEYS};

use super::coeffs::Settings;
use super::model::PianoModel;

const OCTAVE: usize = 12;
const A4: usize = (69 - FIRST_MIDI) as usize;
const A3: usize = A4 - OCTAVE;

// Deviations from equal temperament, with C at zero. The first historical rows
// follow the Yamaha HD-200 reference table. Vallotti and Young (1799, practical
// scheme) narrow six consecutive fifths by 1/6 of a Pythagorean comma, from F
// and C respectively. See T-018 for the sources.
const TEMPERAMENTS: [[f64; OCTAVE]; 7] = [
    [0.0; OCTAVE],
    [
        0.0, 13.7, 3.9, -5.9, 7.8, -2.0, 11.7, 2.0, 15.6, 5.9, -3.9, 9.8,
    ],
    [
        0.0, -24.0, -6.8, 10.3, -13.7, 3.4, -20.5, -3.4, -27.4, -10.3, 6.8, -17.1,
    ],
    [
        0.0, -9.8, -7.8, -5.9, -9.8, -2.0, -11.7, -3.9, -7.8, -11.7, -3.9, -7.8,
    ],
    [
        0.0, -9.8, -6.8, -5.9, -13.7, -2.0, -9.8, -3.4, -7.8, -10.3, -3.9, -11.7,
    ],
    [
        0.0, -5.865, -3.910, -1.955, -7.820, 1.955, -7.820, -1.955, -3.910, -5.865, 0.0, -9.775,
    ],
    [
        0.0, -9.775, -3.910, -5.865, -7.820, -1.955, -11.730, -1.955, -7.820, -5.865, -3.910,
        -9.775,
    ],
];

pub(super) fn recorded_cents(model: &PianoModel, key: usize) -> f64 {
    let equal = 440.0 * ((key as f64 - A4 as f64) / OCTAVE as f64).exp2();
    // Modes start with component 0, partial 1. Empty keys can occur in synthetic models.
    model.keys[key]
        .modes
        .first()
        .map_or(0.0, |partial| 1200.0 * (partial.freq / equal).log2())
}

/// First-partial offsets from 12-TET, in cents at A4 = 440 Hz.
pub(super) fn key_cents(model: &PianoModel, settings: &Settings) -> [f64; KEYS] {
    let mut cents = if settings.tuning == Settings::TUNING_RECORDED {
        std::array::from_fn(|key| recorded_cents(model, key))
    } else {
        stretched_cents(model.log10_b.as_ref(), f64::from(settings.stretch) / 100.0)
    };
    let offsets = &TEMPERAMENTS[settings.temperament.min(Settings::TEMPERAMENT_MAX)];
    let root = settings.root % OCTAVE;
    let relative_pc = |key| (usize::from(FIRST_MIDI) + key + OCTAVE - root) % OCTAVE;
    let a = offsets[relative_pc(A4)];
    for (key, cents) in cents.iter_mut().enumerate() {
        *cents += offsets[relative_pc(key)] - a;
    }
    cents
}

fn stretched_cents(log10_b: Option<&[f64; KEYS]>, amount: f64) -> [f64; KEYS] {
    let mut cents = [0.0; KEYS];
    let Some(log10_b) = log10_b.filter(|_| amount != 0.0) else {
        return cents;
    };
    let octave_excess = |key: usize| {
        let b = 10.0_f64.powf(log10_b[key]);
        // Equivalent to 1200 * log2(sqrt(1 + 4B) / sqrt(1 + B)).
        // log1p preserves tiny deviations; the reciprocal keeps large B finite.
        let fraction = 3.0 / (1.0 + b.recip());
        600.0 * fraction.ln_1p() / std::f64::consts::LN_2
    };

    let a3 = -octave_excess(A3);
    for (semitone, cents) in cents[A3..A4].iter_mut().enumerate() {
        *cents = a3 * (OCTAVE - semitone) as f64 / OCTAVE as f64;
    }
    for key in (0..A3).rev() {
        cents[key] = cents[key + OCTAVE] - octave_excess(key);
    }
    for key in A4 + 1..KEYS {
        cents[key] = cents[key - OCTAVE] + octave_excess(key - OCTAVE);
    }
    cents.map(|cents| cents * amount)
}

#[cfg(test)]
mod tests;
