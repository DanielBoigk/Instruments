//! Precision of one damped partial: complex one-pole vs textbook two-pole, in `f32` and `f64`.
//!
//! Both resonators are excited by a unit impulse and run for `secs`. From their state the
//! complex signal $w_n$ is reconstructed and compared with the ideal $c\,p^n$ (closed form in
//! `f64`): the unwrapped phase error over the run gives the mean frequency error, the magnitude
//! at the end the decay error.

use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};

/// The two float types under test.
pub trait Real: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> {
    fn from_f64(x: f64) -> Self;
    fn to_f64(self) -> f64;
}

impl Real for f32 {
    fn from_f64(x: f64) -> Self {
        x as f32
    }
    fn to_f64(self) -> f64 {
        self as f64
    }
}

impl Real for f64 {
    fn from_f64(x: f64) -> Self {
        x
    }
    fn to_f64(self) -> f64 {
        self
    }
}

/// Decay rate $\sigma$ (1/s) of a partial with the given T60 (s).
pub fn sigma_from_t60(t60: f64) -> f64 {
    1000f64.ln() / t60
}

/// Errors of one resonator after the run.
#[derive(Clone, Copy, Debug)]
pub struct Accuracy {
    /// Mean frequency error over the run, in cents (signed).
    pub cents: f64,
    /// Frequency error implied by the rounded coefficients alone, in cents (signed).
    pub coef_cents: f64,
    /// Relative amplitude error at the end of the run, `actual / ideal - 1` (signed).
    pub decay_err: f64,
    /// The same as an error of the T60 (decay time), relative, signed.
    pub t60_err: f64,
}

/// Ideal pole $p = e^{(-\sigma + i\,2\pi f)/f_s}$ as (re, im).
fn pole(f: f64, sigma: f64, fs: f64) -> (f64, f64) {
    let r = (-sigma / fs).exp();
    let th = 2.0 * PI * f / fs;
    (r * th.cos(), r * th.sin())
}

fn cents(f_actual: f64, f: f64) -> f64 {
    1200.0 * (f_actual / f).log2()
}

/// Follows the reconstructed complex signal `w(n)` against `c p^n`; returns (phase error at the
/// end in rad, unwrapped; relative magnitude error at the end).
fn track(
    n: usize,
    f: f64,
    sigma: f64,
    fs: f64,
    c: (f64, f64),
    mut w: impl FnMut() -> (f64, f64),
) -> (f64, f64) {
    let th = 2.0 * PI * f / fs;
    let c_arg = c.1.atan2(c.0);
    let c_abs = c.0.hypot(c.1);
    let mut err = 0.0; // unwrapped phase error
    let mut last = 0.0; // wrapped phase error of the previous sample
    let mut mag = (1.0, 1.0);
    for k in 0..n {
        let (re, im) = w();
        // wrapped error of this sample: arg(w) - (arg c + θ k), reduced to (-π, π]
        let e = (im.atan2(re) - c_arg - th * k as f64).rem_euclid(2.0 * PI);
        let e = if e > PI { e - 2.0 * PI } else { e };
        let mut d = e - last;
        if d > PI {
            d -= 2.0 * PI;
        } else if d < -PI {
            d += 2.0 * PI;
        }
        err += d;
        last = e;
        mag = (re.hypot(im), c_abs * (-sigma * k as f64 / fs).exp());
    }
    (err, mag.0 / mag.1 - 1.0)
}

fn accuracy(
    n: usize,
    f: f64,
    sigma: f64,
    fs: f64,
    phase_err: f64,
    mag_err: f64,
    coef_f: f64,
) -> Accuracy {
    // the error accumulated over n-1 steps
    let t = (n - 1) as f64 / fs;
    // |z| = e^{-σ' t}  →  σ'/σ = 1 - ln(1 + mag_err)/(σ t);  T60'/T60 = σ/σ'
    let rate = 1.0 - (1.0 + mag_err).ln() / (sigma * t);
    let df = phase_err / (2.0 * PI * t);
    Accuracy {
        cents: cents(f + df, f),
        coef_cents: cents(coef_f, f),
        decay_err: mag_err,
        t60_err: 1.0 / rate - 1.0,
    }
}

/// Complex one-pole $z_k = p\,z_{k-1}$, $z_0 = 1$; the output is $\operatorname{Re} z$.
pub fn complex_one_pole<T: Real>(f: f64, t60: f64, fs: f64, secs: f64) -> Accuracy {
    let sigma = sigma_from_t60(t60);
    let (pr64, pi64) = pole(f, sigma, fs);
    let (pr, pi) = (T::from_f64(pr64), T::from_f64(pi64));
    let n = (secs * fs) as usize;
    let mut z = (T::from_f64(1.0), T::from_f64(0.0));
    let mut first = true;
    let (pe, me) = track(n, f, sigma, fs, (1.0, 0.0), || {
        if !first {
            z = (pr * z.0 - pi * z.1, pr * z.1 + pi * z.0);
        }
        first = false;
        (z.0.to_f64(), z.1.to_f64())
    });
    let coef_f = pi.to_f64().atan2(pr.to_f64()) * fs / (2.0 * PI);
    accuracy(n, f, sigma, fs, pe, me, coef_f)
}

/// Complex one-pole in *delta form*: $z_k = z_{k-1} + c\,z_{k-1}$ with $c = p - 1$ stored
/// instead of $p$. Near DC $|p|$ is within $10^{-5}$ of 1, so rounding $p$ to `f32` (spacing
/// $6\cdot10^{-8}$ there) moves the decay rate by up to ~0.4 %; $c$ is small and keeps its
/// full relative precision. With FMA it costs the same: `r + cr*r - ci*i` is two FMAs.
pub fn complex_delta<T: Real>(f: f64, t60: f64, fs: f64, secs: f64) -> Accuracy {
    let sigma = sigma_from_t60(t60);
    let (pr64, pi64) = pole(f, sigma, fs);
    // p - 1 without cancellation: e^{x} - 1 with x = (-σ + iθ)/fs
    let (x, th) = (-sigma / fs, 2.0 * PI * f / fs);
    let cr64 = x.exp_m1() * th.cos() - 2.0 * (th / 2.0).sin().powi(2);
    debug_assert!((cr64 - (pr64 - 1.0)).abs() < 1e-12);
    let (cr, ci) = (T::from_f64(cr64), T::from_f64(pi64));
    let n = (secs * fs) as usize;
    let mut z = (T::from_f64(1.0), T::from_f64(0.0));
    let mut first = true;
    let (pe, me) = track(n, f, sigma, fs, (1.0, 0.0), || {
        if !first {
            z = (z.0 + (cr * z.0 - ci * z.1), z.1 + (cr * z.1 + ci * z.0));
        }
        first = false;
        (z.0.to_f64(), z.1.to_f64())
    });
    let coef_f = ci.to_f64().atan2(1.0 + cr.to_f64()) * fs / (2.0 * PI);
    accuracy(n, f, sigma, fs, pe, me, coef_f)
}

/// Two-pole $y_k = a_1 y_{k-1} - a_2 y_{k-2} + x_k$ with $a_1 = 2r\cos\theta$, $a_2 = r^2$,
/// unit impulse at $k = 0$. Ideally $y_k = \operatorname{Re}(c\,p^k)$ with
/// $c = -i\,p/(r\sin\theta)$; $w_k$ is reconstructed from $(y_k, y_{k-1})$ with the ideal $p$.
pub fn two_pole<T: Real>(f: f64, t60: f64, fs: f64, secs: f64) -> Accuracy {
    let sigma = sigma_from_t60(t60);
    let (pr, pi) = pole(f, sigma, fs);
    let r = pr.hypot(pi);
    let a1 = T::from_f64(2.0 * pr);
    let a2 = T::from_f64(r * r);
    let n = (secs * fs) as usize;
    // c = -i p / (r sin θ) = -i p / Im p
    let c = (1.0, -pr / pi);
    // w = 2 (y_k - conj(p) y_{k-1}) / (1 - conj(p)/p);  conj(p)/p = e^{-2iθ}
    let th = pi.atan2(pr);
    let den = (1.0 - (2.0 * th).cos(), (2.0 * th).sin());
    let den_abs2 = den.0 * den.0 + den.1 * den.1;
    let (mut y1, mut y2) = (T::from_f64(0.0), T::from_f64(0.0));
    let mut k = 0usize;
    let (pe, me) = track(n, f, sigma, fs, c, || {
        let x = T::from_f64(if k == 0 { 1.0 } else { 0.0 });
        let y = a1 * y1 - a2 * y2 + x;
        y2 = y1;
        y1 = y;
        k += 1;
        let (y, yp) = (y1.to_f64(), y2.to_f64());
        let num = (2.0 * (y - pr * yp), 2.0 * (pi * yp)); // 2 (y - conj(p) yp)
        (
            (num.0 * den.0 + num.1 * den.1) / den_abs2,
            (num.1 * den.0 - num.0 * den.1) / den_abs2,
        )
    });
    let (a1, a2) = (a1.to_f64(), a2.to_f64());
    let coef_f = (a1 / (2.0 * a2.sqrt())).clamp(-1.0, 1.0).acos() * fs / (2.0 * PI);
    accuracy(n, f, sigma, fs, pe, me, coef_f)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f64; 3] = [44_100.0, 48_000.0, 96_000.0];

    /// The rule of Piano 13 (a 27.5 Hz partial, 20 s T60, frequency within 0.1 cent, decay
    /// within 1 % after 20 s) is met in `f32` by the delta form, at 44.1, 48 and 96 kHz.
    #[test]
    fn delta_form_f32_meets_the_rule_at_a0() {
        for fs in RATES {
            let a = complex_delta::<f32>(27.5, 20.0, fs, 20.0);
            assert!(a.cents.abs() <= 0.1, "{fs} Hz: {a:?}");
            assert!(a.decay_err.abs() <= 0.01, "{fs} Hz: {a:?}");
        }
    }

    /// The plain complex one-pole keeps the frequency in `f32`, but rounding |p| near 1 costs
    /// up to 5 % of amplitude after 20 s at 96 kHz (a T60 error below 1 %).
    #[test]
    fn complex_one_pole_f32_keeps_frequency_but_not_decay() {
        for fs in RATES {
            let a = complex_one_pole::<f32>(27.5, 20.0, fs, 20.0);
            assert!(a.cents.abs() <= 0.1, "{fs} Hz: {a:?}");
            assert!(a.t60_err.abs() <= 0.01, "{fs} Hz: {a:?}");
        }
        assert!(
            complex_one_pole::<f32>(27.5, 20.0, 96_000.0, 20.0)
                .decay_err
                .abs()
                > 0.01
        );
    }

    #[test]
    fn delta_form_f32_is_accurate_across_the_keyboard() {
        for (f, t60) in [
            (55.0, 15.0),
            (261.6, 8.0),
            (1000.0, 1.0),
            (4186.0, 0.5),
            (9000.0, 0.05),
        ] {
            let a = complex_delta::<f32>(f, t60, 48_000.0, t60);
            assert!(
                a.cents.abs() <= 0.1 && a.decay_err.abs() <= 0.01,
                "{f} Hz: {a:?}"
            );
        }
    }

    #[test]
    fn f64_is_exact_for_both_forms() {
        for fs in RATES {
            for a in [
                complex_one_pole::<f64>(27.5, 20.0, fs, 20.0),
                complex_delta::<f64>(27.5, 20.0, fs, 20.0),
                two_pole::<f64>(27.5, 20.0, fs, 20.0),
            ] {
                assert!(a.cents.abs() < 1e-6, "{fs} Hz: {a:?}");
                assert!(a.decay_err.abs() < 1e-6, "{fs} Hz: {a:?}");
            }
        }
    }

    /// The reason for the rule: the textbook two-pole in `f32` misses A0 by cents.
    #[test]
    fn two_pole_f32_fails_at_a0() {
        let a = two_pole::<f32>(27.5, 20.0, 48_000.0, 20.0);
        assert!(a.cents.abs() > 1.0, "{a:?}");
    }

    /// The measurement itself: an exact resonator 1 cent sharp, tracked against the nominal
    /// frequency, reads as +1 cent with no decay error.
    #[test]
    fn measurement_sees_a_known_error() {
        let (f, fs, sigma) = (27.5, 48_000.0, sigma_from_t60(20.0));
        let f_sharp = f * 2f64.powf(1.0 / 1200.0);
        let (pr, pi) = pole(f_sharp, sigma, fs);
        let n = (20.0 * fs) as usize;
        let mut z = (1.0, 0.0);
        let mut first = true;
        let (pe, me) = track(n, f, sigma, fs, (1.0, 0.0), || {
            if !first {
                z = (pr * z.0 - pi * z.1, pr * z.1 + pi * z.0);
            }
            first = false;
            z
        });
        let a = accuracy(n, f, sigma, fs, pe, me, f);
        assert!((a.cents - 1.0).abs() < 1e-6, "{a:?}");
        assert!(a.decay_err.abs() < 1e-9, "{a:?}");
    }
}
