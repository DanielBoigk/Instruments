//! The piano engine (T-008) against the committed model's golden vectors, and its behaviour.

use std::path::PathBuf;
use std::sync::OnceLock;

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use instruments_dsp::{Event, PianoEngine, Processor};
use instruments_model_format::piano::{EventKind, PianoGolden, PianoModelV1};

#[cfg(debug_assertions)]
#[global_allocator]
static ALLOC: AllocDisabler = AllocDisabler;

fn model_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/piano/salamander-c5/2026-12-01-r2")
}

fn model() -> &'static (PianoModelV1, PianoGolden) {
    static M: OnceLock<(PianoModelV1, PianoGolden)> = OnceLock::new();
    M.get_or_init(|| {
        let m = PianoModelV1::load(&model_dir()).expect("committed model loads");
        let g = PianoGolden::load(&model_dir(), &m).expect("golden vectors load");
        (m, g)
    })
}

fn engine(rate: f64) -> PianoEngine {
    let mut e = PianoEngine::new(&model().0).expect("engine");
    e.prepare(rate, 512);
    e
}

fn note_on(key: u8, midi_velocity: f32) -> Event {
    Event::NoteOn {
        key,
        velocity: midi_velocity / 127.0,
    }
}

/// Renders `len` samples in blocks of `block`, applying `events` (sample, event) exactly at their
/// samples, the way the plugin does; `event` and `render` run with allocation forbidden.
fn render(
    e: &mut PianoEngine,
    block: usize,
    len: usize,
    events: &[(usize, Event)],
) -> [Vec<f32>; 2] {
    let (mut left, mut right) = (vec![0.0; len], vec![0.0; len]);
    let mut next = 0;
    let mut pos = 0;
    while pos < len {
        let end = (pos + block).min(len);
        let mut start = pos;
        assert_no_alloc(|| {
            while next < events.len() && events[next].0 < end {
                let at = events[next].0.max(start);
                e.render(&mut left[start..at], &mut right[start..at]);
                e.event(events[next].1);
                start = at;
                next += 1;
            }
            e.render(&mut left[start..end], &mut right[start..end]);
        });
        pos = end;
    }
    [left, right]
}

fn golden_events() -> Vec<(usize, Event)> {
    model()
        .1
        .events()
        .iter()
        .map(|g| {
            let ev = match g.kind {
                EventKind::NoteOn => note_on(g.key, g.velocity),
                EventKind::NoteOff => Event::NoteOff { key: g.key },
                EventKind::PedalDown => Event::Sustain(true),
                EventKind::PedalUp => Event::Sustain(false),
            };
            (g.sample as usize, ev)
        })
        .collect()
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |m, v| m.max(v.abs()))
}

#[test]
fn matches_the_golden_vectors_at_every_block_size() {
    let (_, golden) = model();
    let spec = golden.spec();
    let out = golden.output();
    let (n, c) = (out.shape()[0], out.shape()[1]);
    assert_eq!(c, 2);
    let want: [Vec<f32>; 2] = [0, 1].map(|ch| (0..n).map(|t| out.at(&[t, ch])).collect());
    let pk = peak(&want[0]).max(peak(&want[1]));
    let tol = spec.max_abs_error_rel_peak as f32 * pk;
    let events = golden_events();
    for &block in &spec.block_sizes {
        let mut e = engine(f64::from(spec.rate_hz));
        let got = render(&mut e, block, n, &events);
        for ch in 0..2 {
            let (worst, at) = got[ch]
                .iter()
                .zip(&want[ch])
                .enumerate()
                .map(|(t, (g, w))| ((g - w).abs(), t))
                .fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
            eprintln!(
                "block {block}, channel {ch}: max error {:.2e} of the peak",
                worst / pk
            );
            assert!(
                worst <= tol,
                "block {block}, channel {ch}: error {worst:.3e} at sample {at} > {tol:.3e} \
                 ({:.2e} of the peak)",
                worst / pk
            );
        }
    }
}

/// Energy of a signal in a window.
fn energy(x: &[f32]) -> f64 {
    x.iter().map(|v| f64::from(*v).powi(2)).sum()
}

#[test]
fn a_restrike_adds_to_the_ringing_state() {
    let rate = 48_000.0;
    let strike = 4_800;
    let len = 9_600;
    // the same note struck twice equals the sum of the two strikes alone (linear model)
    let both = render(
        &mut engine(rate),
        64,
        len,
        &[(0, note_on(60, 80.0)), (strike, note_on(60, 80.0))],
    );
    let first = render(&mut engine(rate), 64, len, &[(0, note_on(60, 80.0))]);
    let second = render(&mut engine(rate), 64, len, &[(strike, note_on(60, 80.0))]);
    for t in 0..len {
        let sum = first[0][t] + second[0][t];
        assert!(
            (both[0][t] - sum).abs() <= 1e-5 * peak(&both[0]),
            "sample {t}"
        );
    }
}

/// Energy of key `key` in the last 0.1 s of a 1 s render after a note-on at 0 and the given
/// events at 0.2 s.
fn tail_energy(key: u8, release: &[Event]) -> f64 {
    let rate = 48_000.0;
    let mut events = vec![(0, note_on(key, 100.0))];
    events.extend(release.iter().map(|&e| (9_600, e)));
    // 3 s, the last 0.2 s: 2.6 s after the release, a damped C4 (T60 about 1.5 s, T-039) has
    // fallen by about 100 dB
    let y = render(&mut engine(rate), 64, 144_000, &events);
    energy(&y[0][134_400..])
}

#[test]
fn dampers_follow_key_and_pedal() {
    let held = tail_energy(60, &[]);
    let released = tail_energy(60, &[Event::NoteOff { key: 60 }]);
    let pedalled = tail_energy(60, &[Event::Sustain(true), Event::NoteOff { key: 60 }]);
    assert!(
        released < 1e-6 * held,
        "released {released:e} vs held {held:e}"
    );
    assert!(
        (pedalled / held - 1.0).abs() < 1e-6,
        "pedal holds the dampers off"
    );
    // E7 (MIDI 100) has no damper: releasing it changes nothing
    let e7_held = tail_energy(100, &[]);
    let e7_released = tail_energy(100, &[Event::NoteOff { key: 100 }]);
    assert!((e7_released / e7_held - 1.0).abs() < 1e-6);
}

#[test]
fn a_released_key_goes_inactive() {
    let mut e = engine(48_000.0);
    assert!(!e.is_active());
    render(
        &mut e,
        64,
        4_800,
        &[(0, note_on(60, 100.0)), (2_400, Event::NoteOff { key: 60 })],
    );
    assert_eq!(e.active_keys(), 1);
    // the fitted damper (T-039, C4: T60 about 1.5 s) reaches −110 dBFS well within 4 s
    render(&mut e, 512, 192_000, &[]);
    assert!(!e.is_active(), "still {} keys active", e.active_keys());
}

#[test]
fn partials_above_nyquist_are_culled_at_lower_rates() {
    let at_48 = engine(48_000.0).modes();
    let at_44 = engine(44_100.0).modes();
    let at_96 = engine(96_000.0).modes();
    assert!(at_44 <= at_48 && at_48 <= at_96);
    // the model has partials between 22.05 and 24 kHz in the treble
    let max_f = model()
        .0
        .freq_hz()
        .data()
        .iter()
        .fold(0.0f32, |m, &f| m.max(f));
    if max_f >= 22_050.0 {
        assert!(
            at_44 < at_48,
            "no mode culled at 44.1 kHz although f_max = {max_f}"
        );
    }
    // and the engine renders at every rate without non-finite output
    for rate in [44_100.0, 96_000.0] {
        let y = render(
            &mut engine(rate),
            64,
            4_800,
            &[(0, note_on(108, 127.0)), (0, note_on(21, 127.0))],
        );
        assert!(y[0].iter().chain(&y[1]).all(|v| v.is_finite()) && peak(&y[0]) > 1e-3);
    }
}

#[test]
fn keys_off_the_keyboard_and_all_notes_off() {
    let mut e = engine(48_000.0);
    let y = render(
        &mut e,
        64,
        256,
        &[(0, note_on(20, 100.0)), (0, note_on(109, 100.0))],
    );
    assert_eq!(peak(&y[0]), 0.0);
    assert!(!e.is_active());
    render(
        &mut e,
        64,
        256,
        &[(0, note_on(60, 100.0)), (0, Event::Sustain(true))],
    );
    let y = render(&mut e, 64, 256, &[(0, Event::AllNotesOff)]);
    assert_eq!(peak(&y[0]), 0.0);
    assert!(!e.is_active());
    // a note-on with velocity 0 is a note-off
    let quiet = tail_energy(60, &[note_on(60, 0.0)]);
    let released = tail_energy(60, &[Event::NoteOff { key: 60 }]);
    assert_eq!(quiet, released);
}

#[test]
fn cloned_engine_renders_without_allocating() {
    let mut cloned = engine(48_000.0).clone();
    let mut left = [0.0; 64];
    let mut right = [0.0; 64];
    assert_no_alloc(|| {
        cloned.event(Event::NoteOn {
            key: 60,
            velocity: 0.8,
        });
        cloned.render(&mut left, &mut right);
    });
    assert!(left.iter().any(|sample| *sample != 0.0));
}
