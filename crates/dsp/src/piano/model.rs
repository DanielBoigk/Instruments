//! The engine's own copy of a v2 model: per key, the list of its modes with everything the
//! engine needs, independent of the sample rate. Built off the audio thread from
//! `instruments_model_format::piano::PianoModelV2` (T-015), which has already validated it.

use instruments_model_format::piano::{Curve, FIRST_MIDI, KEYS, PianoModelV2};

/// Why a model cannot be played by this engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// The engine renders stereo; a model with more than two channels needs a mixdown rule.
    TooManyChannels(usize),
}

impl core::fmt::Display for ModelError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooManyChannels(c) => {
                write!(
                    f,
                    "the piano engine plays 1 or 2 channels, the model has {c}"
                )
            }
        }
    }
}

impl std::error::Error for ModelError {}

/// One mode (a component of a partial on one polarisation), rate-independent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    /// Frequency (Hz).
    pub freq: f64,
    /// Free decay rate σ (1/s).
    pub decay: f64,
    /// Decay rate with the damper down (1/s).
    pub damped: f64,
    /// Output gains `[left re, left im, right re, right im]`.
    pub gain: [f32; 4],
}

/// One key's modes and their excitation per velocity layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyModel {
    /// Whether the key has a damper.
    pub has_damper: bool,
    /// The modes, in the order (string, polarisation, partial).
    pub modes: Vec<Mode>,
    /// Excitation in dB, `[layer][mode]` flattened: `excite_db[v * modes.len() + i]`.
    pub excite_db: Vec<f32>,
    /// Hammer contact time (s) per layer (T-042).
    pub contact_s: Vec<f64>,
}

/// The rate-independent model the engine plays.
#[derive(Debug, Clone, PartialEq)]
pub struct PianoModel {
    /// 88 keys, key `k` is MIDI `21 + k`.
    pub keys: Vec<KeyModel>,
    /// Fitted log10 inharmonicity at each MIDI key, when supplied.
    pub log10_b: Option<[f64; KEYS]>,
    /// MIDI velocity of each excitation layer, strictly increasing.
    pub layers: Vec<f64>,
    /// Slope below the first layer, dB per decade of velocity.
    pub below_first_db_per_decade: f64,
}

impl PianoModel {
    /// Copies a validated v2 model into the engine's layout. Allocates.
    pub fn new(m: &PianoModelV2) -> Result<Self, ModelError> {
        let man = m.manifest();
        let (s_n, q_n, v_n, c_n) = (
            man.max_strings,
            man.polarisations,
            man.velocity_layers,
            man.channels,
        );
        if c_n > 2 {
            return Err(ModelError::TooManyChannels(c_n));
        }
        let right = c_n - 1; // C = 1: both sides hear channel 0
        let keys = (0..KEYS)
            .map(|k| {
                let mut modes = Vec::new();
                let mut index = Vec::new(); // (s, q, n) per mode, for the excitation
                for s in 0..s_n {
                    let np = usize::from(m.n_partials().at(&[k, s]));
                    for q in 0..q_n {
                        for n in 0..np {
                            let g = |c: usize, part: usize| m.out_gain().at(&[c, k, s, q, n, part]);
                            modes.push(Mode {
                                freq: f64::from(m.freq_hz().at(&[k, s, q, n])),
                                decay: f64::from(m.decay().at(&[k, s, q, n])),
                                damped: f64::from(m.damped_decay().at(&[k, s, n])),
                                gain: [g(0, 0), g(0, 1), g(right, 0), g(right, 1)],
                            });
                            index.push((s, q, n));
                        }
                    }
                }
                let excite_db = (0..v_n)
                    .flat_map(|v| index.iter().map(move |&(s, q, n)| (v, s, q, n)))
                    .map(|(v, s, q, n)| m.excite_db().at(&[v, k, s, q, n]))
                    .collect();
                KeyModel {
                    has_damper: m.has_damper().at(&[k]) == 1,
                    modes,
                    excite_db,
                    contact_s: (0..v_n)
                        .map(|v| f64::from(m.contact_s().at(&[v, k])))
                        .collect(),
                }
            })
            .collect();
        Ok(Self {
            keys,
            log10_b: m.curves().get("log10_B").map(|curve| {
                std::array::from_fn(|key| curve_at(curve, f32::from(FIRST_MIDI) + key as f32))
            }),
            layers: m
                .velocity_layers()
                .data()
                .iter()
                .map(|&v| f64::from(v))
                .collect(),
            below_first_db_per_decade: man.excitation.below_first_layer_db_per_decade,
        })
    }

    /// Where MIDI velocity `vel` falls between the layers: `(lower layer, weight of the upper
    /// layer, dB offset)`, so that `E = (1 − w)·E[j] + w·E[j+1] + offset` (format v2,
    /// *Excitation*; the Julia reference's `excitation_db`). `j + 1` is only read when `w > 0`.
    pub fn velocity_weights(&self, vel: f64) -> (usize, f64, f64) {
        let l = &self.layers;
        let last = l.len() - 1;
        if vel <= l[0] {
            (
                0,
                0.0,
                self.below_first_db_per_decade * (vel.max(1e-3) / l[0]).log10(),
            )
        } else if vel >= l[last] {
            (last, 0.0, 0.0)
        } else {
            let j = l.iter().rposition(|&x| x <= vel).unwrap_or(0);
            (j, (vel - l[j]) / (l[j + 1] - l[j]), 0.0)
        }
    }

    /// The hammer contact time (s) of key `k` at MIDI velocity `vel`: linear in velocity
    /// between the layers, held outside them (the Julia reference's `contact_s`).
    pub fn contact_s(&self, k: usize, vel: f64) -> f64 {
        let (j, w, _) = self.velocity_weights(vel);
        let c = &self.keys[k].contact_s;
        if w > 0.0 {
            (1.0 - w) * c[j] + w * c[j + 1]
        } else {
            c[j]
        }
    }
}

// Curves may also be supplied as sparse MIDI knots; hold the endpoints and
// interpolate linearly in the stored units between knots.
fn curve_at(curve: &Curve, midi: f32) -> f64 {
    let upper = curve.knots.partition_point(|&knot| knot <= midi);
    if upper == 0 {
        return f64::from(curve.values[0]);
    }
    let lower = upper - 1;
    let low = f64::from(curve.values[lower]);
    if upper == curve.knots.len() || midi == curve.knots[lower] {
        return low;
    }
    let start = f64::from(curve.knots[lower]);
    let amount = (f64::from(midi) - start) / (f64::from(curve.knots[upper]) - start);
    low + amount * (f64::from(curve.values[upper]) - low)
}
