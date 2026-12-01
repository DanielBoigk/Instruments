//! The demo pieces written in the repository (T-040 D1 (b)): genres whose repertoire is still in
//! copyright, and an exact test of velocity and register. Written as MIDI by
//! `render-demos compose`; a test checks that the committed files in `demos/midi/` match.
//! The music here is the project's own (MIT, like the code).

use midly::num::{u4, u7, u15, u24, u28};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};

/// Ticks per beat of the written files.
const TPB: u16 = 480;

/// A piece's events in beats, written out as a format-0 MIDI file.
struct Seq {
    bpm: f64,
    /// (tick, order, kind): order puts keys up before controllers before keys down.
    events: Vec<(u32, u8, TrackEventKind<'static>)>,
}

impl Seq {
    fn new(bpm: f64) -> Self {
        Self {
            bpm,
            events: Vec::new(),
        }
    }

    fn tick(beat: f64) -> u32 {
        (beat * f64::from(TPB)).round() as u32
    }

    fn midi(message: MidiMessage) -> TrackEventKind<'static> {
        TrackEventKind::Midi {
            channel: u4::new(0),
            message,
        }
    }

    fn note(&mut self, at: f64, len: f64, key: u8, vel: u8) {
        let (key, vel) = (u7::new(key), u7::new(vel.clamp(1, 127)));
        self.events.push((
            Self::tick(at),
            2,
            Self::midi(MidiMessage::NoteOn { key, vel }),
        ));
        self.events.push((
            Self::tick(at + len),
            0,
            Self::midi(MidiMessage::NoteOff {
                key,
                vel: u7::new(64),
            }),
        ));
    }

    fn chord(&mut self, at: f64, len: f64, keys: &[u8], vel: u8) {
        for &k in keys {
            self.note(at, len, k, vel);
        }
    }

    /// A chord spread from the bottom up, `step` beats between its notes, all ending together.
    fn rolled(&mut self, at: f64, len: f64, keys: &[u8], vel: u8, step: f64) {
        for (i, &k) in keys.iter().enumerate() {
            let d = i as f64 * step;
            self.note(at + d, len - d, k, vel);
        }
    }

    fn pedal(&mut self, at: f64, down: bool) {
        let value = u7::new(if down { 127 } else { 0 });
        self.events.push((
            Self::tick(at),
            1,
            Self::midi(MidiMessage::Controller {
                controller: u7::new(64),
                value,
            }),
        ));
    }

    /// Legato pedalling: up on the beat, down again a moment later.
    fn change_pedal(&mut self, at: f64) {
        self.pedal(at, false);
        self.pedal(at + 0.12, true);
    }

    fn bytes(mut self, name: &'static str) -> Vec<u8> {
        self.events.sort_by_key(|&(t, o, _)| (t, o));
        let mut track: Vec<TrackEvent<'static>> = vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes())),
            },
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(
                    (60e6 / self.bpm).round() as u32
                ))),
            },
        ];
        let mut last = 0;
        for (t, _, kind) in self.events {
            track.push(TrackEvent {
                delta: u28::new(t - last),
                kind,
            });
            last = t;
        }
        track.push(TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        });
        let mut smf = Smf::new(Header::new(
            Format::SingleTrack,
            Timing::Metrical(u15::new(TPB)),
        ));
        smf.tracks.push(track);
        let mut out = Vec::new();
        smf.write_std(&mut out).expect("writing to a Vec");
        out
    }
}

/// Writes one piece as a MIDI file.
pub type Compose = fn() -> Vec<u8>;

/// The composed pieces: file stem and generator.
pub const COMPOSED: &[(&str, Compose)] = &[
    ("boogie", boogie),
    ("ballad", ballad),
    ("test-velocity-register", test_velocity_register),
];

/// A 12-bar boogie-woogie in C, two choruses and an ending, swung eighths at 112 bpm:
/// a walking bass in the second octave, chord stabs, then repeated-note triplets in the treble.
pub fn boogie() -> Vec<u8> {
    let mut s = Seq::new(112.0);
    // the swung eighth: on the beat and two thirds into it
    let swing = |eighth: usize| (eighth / 2) as f64 + if eighth % 2 == 1 { 2.0 / 3.0 } else { 0.0 };
    // bass roots: C2, F2, G2
    let form: [u8; 12] = [36, 36, 36, 36, 41, 41, 36, 36, 43, 41, 36, 43];
    let walk: [u8; 8] = [0, 4, 7, 9, 10, 9, 7, 4];
    for chorus in 0..2 {
        for (b, &root) in form.iter().enumerate() {
            let bar = ((chorus * 12 + b) * 4) as f64;
            for (e, &step) in walk.iter().enumerate() {
                let len = if e % 2 == 0 { 0.6 } else { 0.3 };
                let accent = if e % 4 == 0 { 84 } else { 72 };
                s.note(bar + swing(e), len, root + step, accent);
            }
            // dominant-seventh voicings around middle C
            let chord: [u8; 4] = match root {
                36 => [64, 67, 70, 72],
                41 => [63, 65, 69, 72],
                _ => [65, 67, 71, 74],
            };
            if chorus == 0 {
                s.chord(bar + swing(3), 0.3, &chord, 70);
                s.chord(bar + 3.0, 0.5, &chord, 76);
            } else {
                // repeated double stops in triplets, then a blue-note slide onto the top note
                let top = [chord[2] + 12, chord[3] + 12];
                for i in 0..6 {
                    let vel = if i % 3 == 0 { 92 } else { 74 };
                    s.chord(bar + i as f64 / 3.0, 0.25, &top, vel);
                }
                s.note(bar + 2.0, 0.12, top[1] - 1, 70);
                s.note(bar + 2.12, 1.3, top[1], 88);
                s.chord(bar + 3.5, 0.4, &chord, 72);
            }
        }
    }
    // ending: a low octave and a rolled C9 chord, held with the pedal
    let end = 96.0;
    s.pedal(end - 0.05, true);
    s.chord(end, 3.0, &[24, 36], 100);
    s.rolled(end, 3.0, &[52, 58, 62, 64, 67, 72, 76], 96, 0.04);
    s.pedal(end + 4.0, false);
    s.bytes("Boogie in C (Instruments demo)")
}

/// A pop-ballad pattern (I–V/3–vi–IV, broken chords, then a melody over it) followed by jazz
/// voicings (ii–V–I with rootless voicings), all with legato pedalling, at 72 bpm.
pub fn ballad() -> Vec<u8> {
    let mut s = Seq::new(72.0);
    // bass, broken-chord pattern
    let bars: [(u8, [u8; 8]); 4] = [
        (36, [60, 64, 67, 72, 76, 72, 67, 64]),
        (35, [59, 62, 67, 71, 74, 71, 67, 62]),
        (33, [57, 60, 64, 69, 72, 69, 64, 60]),
        (29, [57, 60, 65, 69, 72, 69, 65, 60]),
    ];
    // melody of the second time through: (beat in the bar, length, key)
    let melody: [&[(f64, f64, u8)]; 4] = [
        &[(0.0, 2.0, 76), (2.0, 1.0, 74), (3.0, 1.0, 72)],
        &[(0.0, 3.0, 74), (3.0, 1.0, 71)],
        &[(0.0, 2.0, 72), (2.0, 2.0, 76)],
        &[(0.0, 2.0, 81), (2.0, 1.0, 79), (3.0, 1.0, 77)],
    ];
    s.pedal(0.0, true);
    for time in 0..2 {
        for (b, (bass, pattern)) in bars.iter().enumerate() {
            let bar = ((time * 4 + b) * 4) as f64;
            if bar > 0.0 {
                s.change_pedal(bar);
            }
            s.chord(bar, 3.9, &[*bass, bass + 12], 64);
            let soft = if time == 0 { 56 } else { 44 };
            for (e, &k) in pattern.iter().enumerate() {
                s.note(bar + e as f64 * 0.5, 0.5, k, soft + (e % 2 == 0) as u8 * 6);
            }
            if time == 1 {
                for &(at, len, k) in melody[b] {
                    s.note(bar + at, len, k + 12, 82);
                }
            }
        }
    }
    // ii–V–I: Dm9, G13, Cmaj9 (rootless voicings over the root), two bars each
    let jazz: [(u8, [u8; 4]); 3] = [
        (38, [53, 57, 60, 64]),
        (31, [53, 57, 59, 64]),
        (36, [52, 55, 59, 62]),
    ];
    for (i, (root, voicing)) in jazz.iter().enumerate() {
        let bar = 32.0 + i as f64 * 8.0;
        s.change_pedal(bar);
        s.note(bar, 7.5, *root, 60);
        s.rolled(bar, 3.4, voicing, 58, 0.03);
        s.change_pedal(bar + 3.5);
        s.chord(bar + 3.5, 4.0, voicing, 48);
        // a short line on top, softly
        let top = voicing[3] + 12;
        s.note(bar + 5.0, 1.0, top, 62);
        s.note(bar + 6.0, 1.5, top - 2, 56);
    }
    // the last chord, let ring with the pedal
    s.change_pedal(56.0);
    s.chord(56.0, 2.0, &[24, 36], 70);
    s.rolled(56.0, 2.0, &[52, 55, 59, 62, 67, 71, 74], 60, 0.05);
    s.pedal(64.0, false);
    s.bytes("Ballad and jazz voicings (Instruments demo)")
}

/// An exact test at 60 bpm (a beat is a second): a velocity ladder on middle C, the register from
/// A0 to C8, repeated notes without and with the pedal, and a chord over the whole keyboard held
/// with the pedal, then damped.
pub fn test_velocity_register() -> Vec<u8> {
    let mut s = Seq::new(60.0);
    let mut t = 0.0;
    for vel in [10, 25, 40, 55, 70, 85, 100, 115, 127] {
        s.note(t, 0.5, 60, vel);
        t += 0.75;
    }
    t += 1.0;
    for key in [21, 24, 36, 48, 60, 72, 84, 96, 108] {
        s.note(t, 1.0, key, 80);
        t += 1.6;
    }
    t += 0.5;
    for pedal in [false, true] {
        if pedal {
            s.pedal(t - 0.1, true);
        }
        for i in 0..16 {
            s.note(t + i as f64 * 0.125, 0.1, 67, 70);
        }
        t += 2.0;
        if pedal {
            s.pedal(t + 1.0, false);
        }
        t += 1.5;
    }
    s.pedal(t - 0.1, true);
    s.chord(
        t,
        0.5,
        &[
            24, 36, 43, 48, 52, 55, 60, 64, 67, 72, 76, 79, 84, 88, 91, 96,
        ],
        90,
    );
    s.pedal(t + 6.0, false);
    s.bytes("Velocity and register test (Instruments demo)")
}
