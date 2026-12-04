use super::*;
use crate::piano::coeffs::CoeffSet;
use crate::piano::resonator::delta_coeff;
use instruments_model_format::piano::PianoModelV4;
use std::path::Path;

fn salamander() -> PianoModel {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/piano/salamander-c5/2026-12-04");
    PianoModel::new(&PianoModelV4::load(&path).unwrap()).unwrap()
}

fn equal_frequency(key: usize) -> f64 {
    440.0 * 2.0_f64.powf((key as f64 - 48.0) / 12.0)
}

#[test]
fn recorded_equal_keeps_legacy_coefficients_bit_for_bit() {
    let model = salamander();
    let rate = 48_000.0;
    for a4_hz in [440.0, 466.0] {
        let settings = Settings {
            a4_hz,
            ..Settings::default()
        };
        let coeffs = CoeffSet::new(&model, rate, &settings);
        for (key, span) in model.keys.iter().zip(&coeffs.spans) {
            for (j, mode) in key
                .modes
                .iter()
                .filter(|mode| mode.freq < rate / 2.0)
                .enumerate()
            {
                let index = span.start + j;
                let frequency = mode.freq * (f64::from(a4_hz) / 440.0);
                assert_eq!(coeffs.muted[index], frequency >= rate / 2.0);
                if frequency < rate / 2.0 {
                    let (cr, ci) = delta_coeff(mode.decay, frequency, rate);
                    assert_eq!(coeffs.bank.cr[index].to_bits(), (cr as f32).to_bits());
                    assert_eq!(coeffs.bank.ci[index].to_bits(), (ci as f32).to_bits());
                }
            }
        }
    }
}

#[test]
fn stretch_anchors_a4_and_is_linear_with_pure_octaves_at_full_stretch() {
    let mut model = salamander();
    let settings = Settings {
        tuning: 1,
        stretch: 0.0,
        ..Settings::default()
    };
    assert_eq!(key_cents(&model, &settings), [0.0; KEYS]);
    let full = key_cents(
        &model,
        &Settings {
            stretch: 100.0,
            ..settings
        },
    );
    let half = key_cents(
        &model,
        &Settings {
            stretch: 50.0,
            ..settings
        },
    );
    let double = key_cents(
        &model,
        &Settings {
            stretch: 200.0,
            ..settings
        },
    );
    assert_eq!(full[48], 0.0);
    for (i, &cents) in full.iter().enumerate() {
        assert_eq!(half[i], 0.5 * cents);
        assert_eq!(double[i], 2.0 * cents);
    }
    for i in 36..48 {
        assert!((full[i] - full[36] * (48 - i) as f64 / 12.0).abs() < 1e-10);
    }
    let log10_b = model.log10_b.unwrap();
    for i in 0..KEYS - 12 {
        let first = |k| equal_frequency(k) * 2.0_f64.powf(full[k] / 1200.0);
        let b = 10.0_f64.powf(log10_b[i]);
        let second = first(i) * 2.0 * ((1.0 + 4.0 * b) / (1.0 + b)).sqrt();
        assert!(
            (1200.0 * (first(i + 12) / second).log2()).abs() < 0.01,
            "key {i}"
        );
        let modes = &model.keys[i].modes;
        let measured_second = first(i) * modes[1].freq / modes[0].freq;
        assert!(
            (1200.0 * (first(i + 12) / measured_second).log2()).abs() < 0.01,
            "recorded partials at key {i}"
        );
    }
    model.log10_b = None;
    assert_eq!(
        key_cents(
            &model,
            &Settings {
                stretch: 100.0,
                ..settings
            }
        ),
        [0.0; KEYS]
    );
}

#[test]
fn temperaments_match_published_intervals_shift_root_and_preserve_a() {
    // Intervals above C from the Yamaha HD-200 manual and the Vallotti/Young fifths.
    let intervals = [
        [
            0., 100., 200., 300., 400., 500., 600., 700., 800., 900., 1000., 1100.,
        ],
        [
            0., 113.7, 203.9, 294.1, 407.8, 498., 611.7, 702., 815.6, 905.9, 996.1, 1109.8,
        ],
        [
            0., 76., 193.2, 310.3, 386.3, 503.4, 579.5, 696.6, 772.6, 889.7, 1006.8, 1082.9,
        ],
        [
            0., 90.2, 192.2, 294.1, 390.2, 498., 588.3, 696.1, 792.2, 888.3, 996.1, 1092.2,
        ],
        [
            0., 90.2, 193.2, 294.1, 386.3, 498., 590.2, 696.6, 792.2, 889.7, 996.1, 1088.3,
        ],
        [
            0., 94.1, 196.1, 298., 392.2, 502., 592.2, 698., 796.1, 894.1, 1000., 1090.2,
        ],
        [
            0., 90.2, 196.1, 294.1, 392.2, 498., 588.3, 698., 792.2, 894.1, 996.1, 1090.2,
        ],
    ];
    let model = salamander();
    for (temperament, scale) in intervals.into_iter().enumerate() {
        for root in 0..12 {
            let cents = key_cents(
                &model,
                &Settings {
                    tuning: 1,
                    stretch: 0.0,
                    temperament,
                    root,
                    ..Settings::default()
                },
            );
            assert_eq!(cents[48], 0.0);
            let offset = |pc| scale[pc] - 100.0 * pc as f64;
            for (key, actual) in cents.into_iter().enumerate() {
                let pc = (21 + key + 12 - root) % 12;
                let a = (9 + 12 - root) % 12;
                let expected = offset(pc) - offset(a);
                assert!(
                    (actual - expected).abs() <= 0.1,
                    "table {temperament}, root {root}, key {key}"
                );
            }
        }
    }
}

#[test]
fn stretched_coefficients_scale_a4_and_mute_modes_crossing_nyquist() {
    let mut model = salamander();
    let rate = 48_000.0;
    let key = 48;
    model.keys[key].modes[1].freq = 23_950.0;
    let settings = Settings {
        tuning: 1,
        stretch: 0.0,
        a4_hz: 466.0,
        ..Settings::default()
    };
    let coeffs = CoeffSet::new(&model, rate, &settings);
    let index = coeffs.spans[key].start;
    let (cr, ci) = delta_coeff(model.keys[key].modes[0].decay, 466.0, rate);
    assert_eq!(coeffs.bank.cr[index], cr as f32);
    assert_eq!(coeffs.bank.ci[index], ci as f32);
    assert!(coeffs.muted[index + 1]);
    assert_eq!(coeffs.gain_abs[index + 1], 0.0);
}
