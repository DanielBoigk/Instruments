//! The coefficient set for one sample rate: the [`Bank`] with delta-form coefficients and
//! gains, each key's [`Span`], and the excitation tables in bank order. Built at `prepare`, off
//! the audio thread.

use super::model::PianoModel;
use super::resonator::{Bank, PAD, Span, delta_coeff};

/// Everything rate-dependent the engine needs.
#[derive(Debug, Clone, Default)]
pub struct CoeffSet {
    /// All modes of all keys.
    pub bank: Bank,
    /// Per key, its modes in the bank (`damped` unused here).
    pub spans: Vec<Span>,
    /// Per key, the modes that are not padding (the first ones of its span).
    pub modes: Vec<usize>,
    /// Excitation in dB, `[layer][bank mode]`: `excite_db[v * bank.len() + i]`.
    pub excite_db: Vec<f32>,
    /// Per mode, the larger of its two output gains' magnitudes (for the activity bound).
    pub gain_abs: Vec<f32>,
}

impl CoeffSet {
    /// Builds the set for `fs`. Modes at or above Nyquist are left out (format v2: culled at
    /// `activate`, as the Julia reference does). Allocates.
    pub fn new(model: &PianoModel, fs: f64) -> Self {
        let kept: Vec<Vec<usize>> = model
            .keys
            .iter()
            .map(|k| {
                (0..k.modes.len())
                    .filter(|&i| k.modes[i].freq < fs / 2.0)
                    .collect()
            })
            .collect();
        let mut spans = Vec::with_capacity(kept.len());
        let mut start = 0;
        for kk in &kept {
            let len = kk.len().div_ceil(PAD) * PAD;
            spans.push(Span {
                start,
                len,
                damped: false,
            });
            start += len;
        }
        let total = start;
        let layers = model.layers.len();
        let mut bank = Bank::zeros(total);
        let mut excite_db = vec![0.0; layers * total];
        let mut gain_abs = vec![0.0; total];
        for ((key, kk), sp) in model.keys.iter().zip(&kept).zip(&spans) {
            let n = key.modes.len();
            for (j, &i) in kk.iter().enumerate() {
                let b = sp.start + j;
                let m = &key.modes[i];
                let (cr, ci) = delta_coeff(m.decay, m.freq, fs);
                let (dr, di) = delta_coeff(m.damped, m.freq, fs);
                bank.cr[b] = cr as f32;
                bank.ci[b] = ci as f32;
                bank.dr[b] = dr as f32;
                bank.di[b] = di as f32;
                let [l_re, l_im, r_re, r_im] = m.gain;
                bank.g0r[b] = l_re;
                bank.g0n[b] = -l_im;
                bank.g1r[b] = r_re;
                bank.g1n[b] = -r_im;
                gain_abs[b] = l_re.hypot(l_im).max(r_re.hypot(r_im));
                for v in 0..layers {
                    excite_db[v * total + b] = key.excite_db[v * n + i];
                }
            }
        }
        Self {
            bank,
            spans,
            modes: kept.iter().map(Vec::len).collect(),
            excite_db,
            gain_abs,
        }
    }
}
