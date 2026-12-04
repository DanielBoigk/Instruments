//! The coefficient set for one sample rate: the [`Bank`] with delta-form coefficients and
//! gains, each key's [`Span`], and the excitation tables in bank order. Built off the audio thread.

use super::model::PianoModel;
use super::resonator::{Bank, PAD, Span, delta_coeff};
use super::tuning::{KeyTargets, key_cents, recorded_cents, recorded_hz};

/// Controls that require rebuilding the coefficients.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Multiplier on free decay times.
    pub sustain: f32,
    /// Reference pitch in Hz.
    pub a4_hz: f32,
    /// Base tuning: recorded or computed from B.
    pub tuning: usize,
    /// Percent of the computed stretch to apply.
    pub stretch: f32,
    /// Historical temperament table index.
    pub temperament: usize,
    /// Pitch class of the temperament root, with C at zero.
    pub root: usize,
    /// Follow an MTS-ESP master when one is connected (T-049 D4).
    pub mts: bool,
}

impl Settings {
    pub const SUSTAIN_MIN: f32 = 0.25;
    pub const SUSTAIN_MAX: f32 = 4.0;
    pub const SUSTAIN_DEFAULT: f32 = 1.0;
    pub const A4_MIN: f32 = 415.0;
    pub const A4_MAX: f32 = 466.0;
    pub const A4_DEFAULT: f32 = 440.0;
    pub const TUNING_RECORDED: usize = 0;
    pub const TUNING_STRETCHED: usize = 1;
    /// The loaded Scala scale (T-049 D5); *Recorded* while none is loaded.
    pub const TUNING_SCALA: usize = 2;
    pub const TUNING_MIN: usize = Self::TUNING_RECORDED;
    pub const TUNING_MAX: usize = Self::TUNING_SCALA;
    pub const TUNING_DEFAULT: usize = Self::TUNING_RECORDED;
    pub const STRETCH_MIN: f32 = 0.0;
    pub const STRETCH_MAX: f32 = 200.0;
    pub const STRETCH_DEFAULT: f32 = 100.0;
    pub const TEMPERAMENT_MIN: usize = 0;
    pub const TEMPERAMENT_MAX: usize = 6;
    pub const TEMPERAMENT_DEFAULT: usize = 0;
    pub const ROOT_MIN: usize = 0;
    pub const ROOT_MAX: usize = 11;
    pub const ROOT_DEFAULT: usize = 0;
    pub const MTS_DEFAULT: bool = true;
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sustain: Self::SUSTAIN_DEFAULT,
            a4_hz: Self::A4_DEFAULT,
            tuning: Self::TUNING_DEFAULT,
            stretch: Self::STRETCH_DEFAULT,
            temperament: Self::TEMPERAMENT_DEFAULT,
            root: Self::ROOT_DEFAULT,
            mts: Self::MTS_DEFAULT,
        }
    }
}

/// Everything rate-dependent the engine needs.
#[derive(Debug, Default)]
pub struct CoeffSet {
    /// All modes of all keys.
    pub bank: Bank,
    /// Per key, its modes in the bank (`damped` unused here).
    pub spans: Vec<Span>,
    /// Per key, the modes that are not padding (the first ones of its span).
    pub modes: Vec<usize>,
    /// Excitation in dB, `[layer][bank mode]`: `excite_db[v * bank.len() + i]`.
    pub excite_db: Vec<f32>,
    /// Per mode, dB per velocity step below the first layer: the level slope plus the mode's
    /// tilt (format v4, T-035), so that there `E = E[0] + d · below_db` with `d ≤ 0`.
    pub below_db: Vec<f32>,
    /// Per mode, the larger of its two output gains' magnitudes (for the activity bound).
    pub gain_abs: Vec<f32>,
    /// Modes retained by the layout but muted by the current tuning.
    pub muted: Vec<bool>,
    #[cfg(test)]
    pub settings: Settings,
    #[cfg(test)]
    pub drop_probe: Option<super::exchange::DropProbe>,
}

impl Clone for CoeffSet {
    fn clone(&self) -> Self {
        Self {
            bank: self.bank.clone(),
            spans: self.spans.clone(),
            modes: self.modes.clone(),
            excite_db: self.excite_db.clone(),
            below_db: self.below_db.clone(),
            gain_abs: self.gain_abs.clone(),
            muted: self.muted.clone(),
            #[cfg(test)]
            settings: self.settings,
            #[cfg(test)]
            drop_probe: None,
        }
    }
}

impl CoeffSet {
    /// Builds for `fs` and `settings`. Untuned frequencies determine the layout, as in the Julia
    /// reference. Tuning can mute modes in that layout. Allocates.
    #[cfg(test)]
    pub fn new(model: &PianoModel, fs: f64, settings: &Settings) -> Self {
        Self::with_targets(model, fs, settings, None)
    }

    /// As [`Self::new`], with each key that has a target in `targets` moved there (T-049): its
    /// first partial to the target, all its other modes by the same ratio. Allocates.
    pub fn with_targets(
        model: &PianoModel,
        fs: f64,
        settings: &Settings,
        targets: Option<&KeyTargets>,
    ) -> Self {
        let tuning = f64::from(settings.a4_hz) / f64::from(Settings::A4_DEFAULT);
        let target = key_cents(model, settings);
        let sustain = f64::from(settings.sustain);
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
        let mut below_db = vec![0.0; total];
        let mut gain_abs = vec![0.0; total];
        let mut muted = vec![false; total];
        for (k, ((key, kk), sp)) in model.keys.iter().zip(&kept).zip(&spans).enumerate() {
            let shift = target[k] - recorded_cents(model, k);
            let external = targets.and_then(|t| t.key_hz(k, f64::from(settings.a4_hz)));
            let tuning = if let Some(hz) = external {
                hz / recorded_hz(model, k)
            } else if shift == 0.0 {
                // Retain the legacy A4 multiplier when there is no per-key adjustment.
                tuning
            } else {
                (shift / 1200.0).exp2() * tuning
            };
            let n = key.modes.len();
            for (j, &i) in kk.iter().enumerate() {
                let b = sp.start + j;
                let m = &key.modes[i];
                let freq = m.freq * tuning;
                if freq >= fs / 2.0 {
                    muted[b] = true;
                    continue;
                }
                let free = m.decay / sustain;
                let (cr, ci) = delta_coeff(free, freq, fs);
                let (dr, di) = delta_coeff(m.damped.max(free), freq, fs);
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
                let tilt = key
                    .tilt_db_per_velocity
                    .get(i)
                    .map_or(0.0, |&t| f64::from(t));
                below_db[b] = (model.below_first_db_per_velocity + tilt) as f32;
            }
        }
        Self {
            bank,
            spans,
            modes: kept.iter().map(Vec::len).collect(),
            excite_db,
            below_db,
            gain_abs,
            muted,
            #[cfg(test)]
            settings: *settings,
            #[cfg(test)]
            drop_probe: None,
        }
    }
}
