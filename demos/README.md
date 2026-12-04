# Demo renders

The current piano playing the demo set of `demos/` on `main` (T-040): rendered offline with the plugin's engine and model, Ogg Vorbis q 6. Rendered from `main` at `8025d96` on 2026-12-04.

## Current

| Piece | File | Length | Peak |
| --- | --- | --- | --- |
| J. S. Bach: Prelude in C major, BWV 846 | [bach-prelude-c.ogg](current/bach-prelude-c.ogg) | 1:34 | -9.2 dBFS |
| F. Chopin: Prelude in E minor, Op. 28 No. 4 | [chopin-prelude-op28-4.ogg](current/chopin-prelude-op28-4.ogg) | 1:34 | -4.1 dBFS |
| E. Satie: Gymnopédie No. 1 | [satie-gymnopedie-1.ogg](current/satie-gymnopedie-1.ogg) | 1:34 | -7.1 dBFS |
| S. Joplin: Maple Leaf Rag | [joplin-maple-leaf-rag.ogg](current/joplin-maple-leaf-rag.ogg) | 1:19 | -3.2 dBFS |
| Boogie in C (written for the demos) | [boogie.ogg](current/boogie.ogg) | 0:57 | -4.6 dBFS |
| Ballad and jazz voicings (written for the demos) | [ballad.ogg](current/ballad.ogg) | 0:57 | -8.7 dBFS |
| Test: velocity ladder, register A0–C8, repeated notes, pedal | [test-velocity-register.ogg](current/test-velocity-register.ogg) | 0:39 | -2.0 dBFS |

Gain -6.0 dB; 48000 Hz, rendered in 64-sample blocks with `Model salamander-c5 2026-12-04 (CC-BY-4.0), fitted from Salamander Grand Piano V3 by Alexander Holm (CC BY 3.0)`.

What changed in the sound (the latest lines of `demos/CHANGES.md`):

- 2026-12-02 — T-042 — No more click at the start of each note: each strike is spread over a hammer contact of about 1–5 ms (4 ms at A0 to 1 ms at C8, longer for soft notes) instead of reaching the note's full level in one sample; model `salamander-c5` 2026-12-02. From the end of the contact on, each note is sample for sample what it was. The attack is still crisper than the recordings', whose sound builds up at the mics over several ms (soundboard and room, not modelled); the treble's contact (1 ms by the textbook law) may want to be longer.
- 2026-12-03 — T-050 — Notes struck softer than MIDI velocity 40 are louder than before: below the model's first layer the level now falls by 0.36 dB per velocity step, fitted on Salamander's own soft layers v1–v3 (model `salamander-c5` 2026-12-03), instead of the guessed 40 dB per decade (velocity 20: −7.2 dB from velocity 40, was −12 dB; velocity 10: −10.8 dB, was −24 dB). Notes at velocity 40 and above are unchanged, sample for sample; the default velocity curve is unchanged.
- 2026-12-04 — T-035 — Notes struck softer than MIDI velocity 40 are now darker, as Salamander's own soft layers v1–v3 are: below the model's first layer each partial falls by an extra s · (log2 p − 0.244) dB per velocity step (p the partial number), s 0.115 dB per octave in the low bass (up to C2), 0.32 around C3, 0.30 at F#4, 0.12 at F#5 and 0 from F#6 up (model `salamander-c5` 2026-12-04, format v4). At velocity 13 a C4's 8th partial is about 25 dB weaker against its fundamental than before. The level summed over the first six harmonics stays where T-050 put it (on average). Notes at velocity 40 and above are unchanged, sample for sample.

## Previous

The renders before this refresh, for an A/B comparison:

| Piece | File | Length | Peak |
| --- | --- | --- | --- |
| J. S. Bach: Prelude in C major, BWV 846 | [bach-prelude-c.ogg](previous/bach-prelude-c.ogg) | 1:34 | -9.2 dBFS |
| F. Chopin: Prelude in E minor, Op. 28 No. 4 | [chopin-prelude-op28-4.ogg](previous/chopin-prelude-op28-4.ogg) | 1:34 | -4.1 dBFS |
| E. Satie: Gymnopédie No. 1 | [satie-gymnopedie-1.ogg](previous/satie-gymnopedie-1.ogg) | 1:34 | -7.1 dBFS |
| S. Joplin: Maple Leaf Rag | [joplin-maple-leaf-rag.ogg](previous/joplin-maple-leaf-rag.ogg) | 1:19 | -3.2 dBFS |
| Boogie in C (written for the demos) | [boogie.ogg](previous/boogie.ogg) | 0:57 | -4.6 dBFS |
| Ballad and jazz voicings (written for the demos) | [ballad.ogg](previous/ballad.ogg) | 0:57 | -8.7 dBFS |
| Test: velocity ladder, register A0–C8, repeated notes, pedal | [test-velocity-register.ogg](previous/test-velocity-register.ogg) | 0:39 | -2.0 dBFS |

Gain -6.0 dB; 48000 Hz, rendered in 64-sample blocks with `Model salamander-c5 2026-12-03 (CC-BY-4.0), fitted from Salamander Grand Piano V3 by Alexander Holm (CC BY 3.0)`.

Sources and licences of the pieces: `demos/README.md` on `main`.
