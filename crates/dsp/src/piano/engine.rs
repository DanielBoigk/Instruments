//! [`PianoEngine`]: events, pedal, dampers, activity and block processing.

use instruments_model_format::piano::{KEYS, PianoModelV2};

use super::coeffs::CoeffSet;
use super::contact;
use super::key::KeyState;
use super::model::{ModelError, PianoModel};
use super::resonator::{self, MAX_BLOCK, Span};
use crate::ftz::DenormalGuard;
use crate::{Event, Processor};

/// A key stops being computed when an upper bound of its output, $\sum \lvert G\rvert\,
/// (\lvert z_r\rvert + \lvert z_i\rvert + \lvert u_r\rvert + \lvert u_i\rvert)$ over its
/// modes ($u$: the pending state of a key in hammer contact), falls below this (−110 dBFS; T-008
/// D5). Checked about once per [`MAX_BLOCK`] samples.
pub const ACTIVITY_THRESHOLD: f32 = 3.162_277_7e-6;
/// Gain smoothing time constant in seconds.
const GAIN_SMOOTH_S: f64 = 0.020;
/// Default rate until `prepare` is called.
const DEFAULT_RATE: f64 = 48_000.0;

/// The stage-1 piano engine: plays a format-v2 model (see the module docs of `piano`).
///
/// Built off the audio thread with [`PianoEngine::new`]; [`Processor::prepare`] computes the
/// coefficients for the host's rate (allocates); [`Processor::event`] and
/// [`Processor::render`] never allocate, lock or block. `render` sets flush-to-zero for its own
/// duration.
#[derive(Debug, Clone)]
pub struct PianoEngine {
    model: PianoModel,
    set: CoeffSet,
    keys: [KeyState; KEYS],
    pedal: bool,
    /// Scratch list of the active keys' spans, capacity [`KEYS`].
    spans: [Span; KEYS],
    arch: pulp::Arch,
    sample_rate: f64,
    gain: f32,
    gain_target: f32,
    gain_coef: f32,
    since_check: usize,
}

impl PianoEngine {
    /// Copies the model into the engine's layout and prepares it for 48 kHz. Allocates.
    pub fn new(model: &PianoModelV2) -> Result<Self, ModelError> {
        let mut e = Self {
            model: PianoModel::new(model)?,
            set: CoeffSet::default(),
            keys: [KeyState::default(); KEYS],
            pedal: false,
            spans: [Span::default(); KEYS],
            arch: pulp::Arch::new(),
            sample_rate: DEFAULT_RATE,
            gain: 1.0,
            gain_target: 1.0,
            gain_coef: 0.0,
            since_check: 0,
        };
        e.prepare(DEFAULT_RATE, MAX_BLOCK);
        Ok(e)
    }

    /// The rate the coefficients were computed for.
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// Number of keys being computed.
    pub fn active_keys(&self) -> usize {
        self.keys.iter().filter(|k| k.active).count()
    }

    /// Modes computed per sample while every key is active (padding included).
    pub fn modes(&self) -> usize {
        self.set.bank.len()
    }

    fn silence(&mut self) {
        self.set.bank.zr.fill(0.0);
        self.set.bank.zi.fill(0.0);
        self.set.bank.ur.fill(0.0);
        self.set.bank.ui.fill(0.0);
        self.keys = [KeyState::default(); KEYS];
        self.pedal = false;
        self.since_check = 0;
    }

    /// Immediately silences one key without changing the damper pedal.
    pub fn choke(&mut self, key: u8) {
        if let Some(k) = Self::key_index(key) {
            let span = self.set.spans[k];
            self.set.bank.clear(span);
            self.keys[k] = KeyState::default();
        }
    }

    fn key_index(key: u8) -> Option<usize> {
        PianoModelV2::key_index(key)
    }

    fn note_on(&mut self, k: usize, midi_velocity: f64) {
        let (j, w, offset) = self.model.velocity_weights(midi_velocity);
        let set = &mut self.set;
        let total = set.bank.len();
        let start = set.spans[k].start;
        for b in start..start + set.modes[k] {
            let lo = f64::from(set.excite_db[j * total + b]);
            let e = if w > 0.0 {
                let hi = f64::from(set.excite_db[(j + 1) * total + b]);
                (1.0 - w) * lo + w * hi
            } else {
                lo
            } + offset;
            // the strike goes to the pending state; a re-strike adds to what is still pending
            // (it follows the new contact) and the mode keeps what it holds
            set.bank.ur[b] += 10f64.powf(e / 20.0) as f32;
        }
        let len = self.model.contact_s(k, midi_velocity) * self.sample_rate;
        let ks = &mut self.keys[k];
        ks.len = len;
        ks.steps = contact::steps(len);
        ks.step = 0;
        ks.held = true;
        ks.active = true;
    }

    /// Marks keys whose output bound fell below [`ACTIVITY_THRESHOLD`] inactive and zeroes them.
    fn check_activity(&mut self) {
        let b = &mut self.set.bank;
        for (k, ks) in self.keys.iter_mut().enumerate() {
            if !ks.active {
                continue;
            }
            let sp = self.set.spans[k];
            let r = sp.start..sp.start + sp.len;
            let bound: f32 = (b.zr[r.clone()].iter().zip(&b.zi[r.clone()]))
                .zip(b.ur[r.clone()].iter().zip(&b.ui[r.clone()]))
                .zip(&self.set.gain_abs[r])
                .map(|(((zr, zi), (ur, ui)), g)| g * (zr.abs() + zi.abs() + ur.abs() + ui.abs()))
                .sum();
            if bound < ACTIVITY_THRESHOLD {
                b.clear(sp);
                *ks = KeyState {
                    held: ks.held,
                    ..KeyState::default()
                };
            }
        }
    }

    fn render_chunk(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let mut count = 0;
        for (k, ks) in self.keys.iter_mut().enumerate() {
            if !ks.active {
                continue;
            }
            let span = Span {
                damped: ks.damped(self.model.keys[k].has_damper, self.pedal),
                ..self.set.spans[k]
            };
            if ks.in_contact() {
                // T-042: the attack kernel, with the pending state and this key's shares
                let mut shares = [0.0; MAX_BLOCK];
                contact::shares(ks.step, ks.len, &mut shares[..n]);
                resonator::process_attack(
                    self.arch,
                    &mut self.set.bank,
                    span,
                    &shares[..n],
                    left,
                    right,
                );
                ks.step = ks.step.saturating_add(n as u32);
                if !ks.in_contact() {
                    // contact over: nothing is pending (the last share took it all)
                    self.set.bank.clear_pending(span);
                }
            } else {
                self.spans[count] = span;
                count += 1;
            }
        }
        resonator::process(
            self.arch,
            &mut self.set.bank,
            &self.spans[..count],
            left,
            right,
        );
        if self.gain != 1.0 || self.gain_target != 1.0 {
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                self.gain += (self.gain_target - self.gain) * self.gain_coef;
                *l *= self.gain;
                *r *= self.gain;
            }
        }
        self.since_check += left.len();
        if self.since_check >= MAX_BLOCK {
            self.since_check = 0;
            self.check_activity();
        }
    }
}

impl Processor for PianoEngine {
    fn prepare(&mut self, sample_rate: f64, _max_block: usize) {
        self.sample_rate = sample_rate;
        self.set = CoeffSet::new(&self.model, sample_rate);
        self.gain_coef = (1.0 - (-1.0 / (GAIN_SMOOTH_S * sample_rate)).exp()) as f32;
        self.reset();
    }

    fn reset(&mut self) {
        self.silence();
        self.gain = self.gain_target;
    }

    fn event(&mut self, event: Event) {
        match event {
            Event::NoteOn { key, velocity } => {
                let Some(k) = Self::key_index(key) else {
                    return;
                };
                // a note-on without velocity is a note-off, as in MIDI
                if velocity <= 0.0 {
                    self.keys[k].held = false;
                } else {
                    self.note_on(k, f64::from(velocity) * 127.0);
                }
            }
            Event::NoteOff { key } => {
                if let Some(k) = Self::key_index(key) {
                    self.keys[k].held = false;
                }
            }
            Event::Sustain(down) => self.pedal = down,
            Event::AllNotesOff => self.silence(),
            Event::Gain(g) => self.gain_target = g.max(0.0),
        }
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        debug_assert_eq!(left.len(), right.len());
        let _ftz = DenormalGuard::new();
        left.fill(0.0);
        right.fill(0.0);
        for (l, r) in left.chunks_mut(MAX_BLOCK).zip(right.chunks_mut(MAX_BLOCK)) {
            self.render_chunk(l, r);
        }
    }

    fn is_active(&self) -> bool {
        self.keys.iter().any(|k| k.active)
    }
}
