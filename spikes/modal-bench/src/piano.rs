//! Synthetic partial tables for 88 keys and the quality levels of Piano 14.
//!
//! The counting rules are a port of `tools/piano_cost_model.py` (same $B$ curve, same string
//! counts, same level settings), so the resonator counts here and there agree; the tests check
//! them against the script's table. Decays are plausible, not fitted: the fundamental's T60
//! falls from 20 s at A0 to 1 s at C8, and higher partials decay faster
//! ($\sigma_n = \sigma_1 + 2\cdot10^{-6} f_n^2$).

use crate::bank::Mode;
use crate::precision::sigma_from_t60;

/// MIDI keys of the piano, A0..C8.
pub const KEYS: std::ops::RangeInclusive<u8> = 21..=108;

pub fn f0(key: u8) -> f64 {
    440.0 * 2f64.powf((key as f64 - 69.0) / 12.0)
}

/// Log-linear $B$ curve through A0 3e-4, A2 1e-4, C4 4e-4, C8 1.5e-2 (as in the script).
pub fn inharmonicity(key: u8) -> f64 {
    const PTS: [(f64, f64); 4] = [(21.0, 3e-4), (45.0, 1e-4), (60.0, 4e-4), (108.0, 1.5e-2)];
    let k = key as f64;
    for w in PTS.windows(2) {
        let ((k0, b0), (k1, b1)) = (w[0], w[1]);
        if k0 <= k && k <= k1 {
            let t = (k - k0) / (k1 - k0);
            return (b0.ln() + t * (b1.ln() - b0.ln())).exp();
        }
    }
    PTS[3].1
}

pub fn strings(key: u8) -> usize {
    if key < 31 {
        1
    } else if key < 49 {
        2
    } else {
        3
    }
}

/// Frequency of partial `n` (1-based) of `key`.
pub fn partial_freq(key: u8, n: usize) -> f64 {
    let n = n as f64;
    n * f0(key) * (1.0 + inharmonicity(key) * n * n).sqrt()
}

pub fn partials_below(key: u8, fmax: f64) -> usize {
    let mut n = 0;
    while partial_freq(key, n + 1) < fmax {
        n += 1;
    }
    n
}

/// A quality level of Piano 14 (the settings that change the resonator count).
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub name: &'static str,
    pub fmax: f64,
    /// Strings kept separate for the first … partials.
    pub separate_partials: usize,
    /// Second polarisation for the first … partials.
    pub second_pol_partials: usize,
    pub symp_fmax: f64,
    pub symp_partials: usize,
    pub symp_rate_div: usize,
    /// Average fraction of a note's partials above the cull level over its life.
    pub sustain_factor: f64,
}

pub const LEVELS: [Level; 4] = [
    Level {
        name: "Ultra",
        fmax: 16_000.0,
        separate_partials: usize::MAX,
        second_pol_partials: usize::MAX,
        symp_fmax: 4000.0,
        symp_partials: 16,
        symp_rate_div: 1,
        sustain_factor: 0.5,
    },
    Level {
        name: "High",
        fmax: 10_000.0,
        separate_partials: 24,
        second_pol_partials: 16,
        symp_fmax: 2000.0,
        symp_partials: 8,
        symp_rate_div: 1,
        sustain_factor: 0.4,
    },
    Level {
        name: "Medium",
        fmax: 6000.0,
        separate_partials: 12,
        second_pol_partials: 8,
        symp_fmax: 1000.0,
        symp_partials: 4,
        symp_rate_div: 4,
        sustain_factor: 0.35,
    },
    Level {
        name: "Low",
        fmax: 4000.0,
        separate_partials: 4,
        second_pol_partials: 0,
        symp_fmax: 1000.0,
        symp_partials: 0,
        symp_rate_div: 1,
        sustain_factor: 0.3,
    },
];

/// How one key's partials map onto resonators.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub fmax: f64,
    pub separate_partials: usize,
    pub second_pol_partials: usize,
    /// Overrides the key's string count (T-011's "2 strings × 2 polarisations" scenario).
    pub strings: Option<usize>,
}

impl From<&Level> for Layout {
    fn from(l: &Level) -> Self {
        Layout {
            fmax: l.fmax,
            separate_partials: l.separate_partials,
            second_pol_partials: l.second_pol_partials,
            strings: None,
        }
    }
}

/// Fundamental T60 (s): 20 s at A0 down to 1 s at C8, log-linear in the key.
pub fn t60_fundamental(key: u8) -> f64 {
    let t = (key as f64 - 21.0) / 87.0;
    20f64 * (1.0f64 / 20.0).powf(t)
}

/// Resonators of one key at its attack, ordered by partial number. A partial below
/// `separate_partials` gets one resonator per string (detuned ±0.4 cent) and per polarisation
/// (the second one decays twice as slowly, the two-stage decay); above it, one resonator.
pub fn key_modes(key: u8, layout: &Layout) -> Vec<Mode> {
    let n = partials_below(key, layout.fmax);
    let s = layout.strings.unwrap_or_else(|| strings(key));
    let sigma1 = sigma_from_t60(t60_fundamental(key));
    let x0 = 0.12; // strike position as a fraction of the length
    let mut modes = Vec::new();
    for i in 0..n {
        let f = partial_freq(key, i + 1);
        let sigma = sigma1 + 2e-6 * f * f;
        let gain = (std::f64::consts::PI * (i + 1) as f64 * x0).sin() / (i + 1) as f64;
        if i < layout.separate_partials {
            let pols = if i < layout.second_pol_partials { 2 } else { 1 };
            for st in 0..s {
                let detune = 2f64.powf(0.4 * (st as f64 - (s - 1) as f64 / 2.0) / 1200.0);
                for p in 0..pols {
                    let sg = if p == 0 { sigma } else { 0.5 * sigma };
                    modes.push(Mode {
                        freq: f * detune,
                        sigma: sg,
                        gain,
                    });
                }
            }
        } else {
            modes.push(Mode {
                freq: f,
                sigma,
                gain,
            });
        }
    }
    modes
}

/// Sympathetic resonators of an undamped key: the lowest `symp_partials` partials below
/// `symp_fmax`, one per string.
pub fn sympathetic_modes(key: u8, level: &Level) -> Vec<Mode> {
    if level.symp_partials == 0 {
        return Vec::new();
    }
    let layout = Layout {
        fmax: level.symp_fmax,
        separate_partials: usize::MAX,
        second_pol_partials: 0,
        strings: None,
    };
    let n = partials_below(key, level.symp_fmax).min(level.symp_partials);
    let mut m = key_modes(key, &layout);
    m.truncate(n * strings(key));
    m
}

/// The keys struck in Piano 14's dense passage: `count` keys spread over C2..C6.
pub fn played_keys(count: usize) -> Vec<u8> {
    let (lo, hi) = (36.0, 84.0);
    (0..count)
        .map(|i| (lo + i as f64 * (hi - lo) / (count - 1) as f64).round_ties_even() as u8)
        .collect()
}

/// `count` keys spread over the whole keyboard (T-011's 50-key scenario).
pub fn spread_keys(count: usize) -> Vec<u8> {
    (0..count)
        .map(|i| (21.0 + i as f64 * 87.0 / (count - 1) as f64).round() as u8)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table on Piano 14 (`python3 tools/piano_cost_model.py`).
    #[test]
    fn partial_counts_match_the_cost_model() {
        let want = [
            (21, 139),
            (33, 105),
            (45, 73),
            (60, 32),
            (72, 16),
            (84, 8),
            (96, 4),
            (108, 2),
        ];
        for (key, n) in want {
            assert_eq!(partials_below(key, 10_000.0), n, "key {key}");
        }
        assert_eq!((strings(21), strings(33), strings(60)), (1, 2, 3));
    }

    /// Resonators at attack in the 40-key scenario, as the script prints them.
    #[test]
    fn scenario_counts_match_the_cost_model() {
        let played = played_keys(40);
        let want = [
            (11_108, 714.0),
            (4_580, 336.0),
            (2_646, 36.75),
            (1_030, 0.0),
        ];
        for (lvl, (attack, symp)) in LEVELS.iter().zip(want) {
            let a: usize = played
                .iter()
                .map(|&k| key_modes(k, &lvl.into()).len())
                .sum();
            assert_eq!(a, attack, "{}", lvl.name);
            let s: usize = KEYS
                .filter(|k| !played.contains(k))
                .map(|k| sympathetic_modes(k, lvl).len())
                .sum();
            assert_eq!(s as f64 / lvl.symp_rate_div as f64, symp, "{}", lvl.name);
        }
    }

    #[test]
    fn decays_and_gains_are_plausible() {
        let m = key_modes(21, &(&LEVELS[1]).into());
        assert!((sigma_from_t60(20.0) - m[0].sigma).abs() < 1e-2);
        assert!(
            m.iter()
                .all(|m| m.sigma > 0.0 && m.freq < 10_000.0 && m.gain.abs() <= 1.0)
        );
        assert!(m.last().unwrap().sigma > 10.0 * m[0].sigma);
    }
}
