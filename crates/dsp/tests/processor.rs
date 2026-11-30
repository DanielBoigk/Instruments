//! Behaviour every processor must have, checked on the placeholder `SineVoices`.

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use instruments_dsp::{Event, Processor, SineVoices};

#[cfg(debug_assertions)]
#[global_allocator]
static ALLOC: AllocDisabler = AllocDisabler;

const RATE: f64 = 48_000.0;

/// Renders `len` samples in blocks of `block`, applying `events` (sample offset, event) exactly at
/// their offsets — the way the plugin does it.
fn render(block: usize, len: usize, events: &[(usize, Event)]) -> Vec<f32> {
    let mut p = SineVoices::default();
    p.prepare(RATE, block);
    let (mut left, mut right) = (vec![0.0; len], vec![0.0; len]);
    let mut next = 0;
    let mut pos = 0;
    while pos < len {
        let end = (pos + block).min(len);
        let mut start = pos;
        while next < events.len() && events[next].0 < end {
            let at = events[next].0.max(start);
            p.render(&mut left[start..at], &mut right[start..at]);
            p.event(events[next].1);
            start = at;
            next += 1;
        }
        p.render(&mut left[start..end], &mut right[start..end]);
        pos = end;
    }
    left
}

fn script() -> Vec<(usize, Event)> {
    vec![
        (0, Event::Gain(0.5)),
        (
            10,
            Event::NoteOn {
                key: 60,
                velocity: 0.8,
            },
        ),
        (
            777,
            Event::NoteOn {
                key: 64,
                velocity: 0.5,
            },
        ),
        (3000, Event::NoteOff { key: 60 }),
        (
            4100,
            Event::NoteOn {
                key: 60,
                velocity: 1.0,
            },
        ),
        (9000, Event::AllNotesOff),
    ]
}

#[test]
fn output_does_not_depend_on_block_size() {
    let len = 20_000;
    let reference = render(1, len, &script());
    for block in [64, 513, 4096] {
        let out = render(block, len, &script());
        let max_diff = reference
            .iter()
            .zip(&out)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(max_diff < 1e-6, "block {block}: max diff {max_diff}");
    }
}

#[test]
fn silent_without_notes() {
    let out = render(64, 4800, &[]);
    assert!(out.iter().all(|&s| s == 0.0));
}

#[test]
fn notes_sound_and_release_to_silence() {
    // AllNotesOff at sample 9000; the release time constant is 150 ms, so ~1.5 s later
    // (10 time constants) the output must be practically silent.
    let out = render(64, 96_000, &script());
    let peak = out[..9000].iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak > 0.01, "notes should be audible, peak {peak}");
    let tail = out[80_000..].iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(tail < 1e-4, "released notes should decay, tail {tail}");

    let mut p = SineVoices::default();
    p.prepare(RATE, 64);
    p.event(Event::NoteOn {
        key: 60,
        velocity: 1.0,
    });
    let (mut l, mut r) = (vec![0.0; 64], vec![0.0; 64]);
    p.render(&mut l, &mut r);
    assert!(p.is_active());
    p.event(Event::NoteOff { key: 60 });
    for _ in 0..1000 {
        p.render(&mut l, &mut r);
    }
    assert!(!p.is_active(), "a released key must become inactive");
}

#[test]
fn zero_velocity_note_on_is_a_note_off() {
    let mut p = SineVoices::default();
    p.prepare(RATE, 64);
    p.event(Event::NoteOn {
        key: 60,
        velocity: 0.8,
    });
    p.event(Event::NoteOn {
        key: 60,
        velocity: 0.0,
    });
    assert!(p.is_active(), "release must run first");
    let (mut l, mut r) = (vec![0.0; 64], vec![0.0; 64]);
    for _ in 0..2000 {
        p.render(&mut l, &mut r);
    }
    assert!(
        !p.is_active(),
        "a zero-velocity note-on must release to silence"
    );

    p.event(Event::NoteOn {
        key: 60,
        velocity: 0.8,
    });
    p.event(Event::NoteOn {
        key: 60,
        velocity: 0.0,
    });
    p.event(Event::NoteOn {
        key: 64,
        velocity: 0.8,
    });
    p.event(Event::NoteOn {
        key: 64,
        velocity: 0.0,
    });
    for _ in 0..2000 {
        p.render(&mut l, &mut r);
    }
    assert!(!p.is_active(), "every struck key must have released");
}

#[test]
fn event_and_render_do_not_allocate() {
    let mut p = SineVoices::default();
    p.prepare(RATE, 512);
    let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
    assert_no_alloc(|| {
        p.event(Event::NoteOn {
            key: 48,
            velocity: 0.7,
        });
        p.render(&mut l, &mut r);
        p.event(Event::Gain(0.25));
        p.event(Event::NoteOff { key: 48 });
        p.render(&mut l, &mut r);
    });
}
