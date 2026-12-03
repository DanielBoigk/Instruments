# Demo renders

A few pieces rendered offline with the current piano: the plugin's engine (`instruments_dsp::PianoEngine`) and the model it compiles in, at 48 kHz in 64-sample blocks, as a host plays it ([T-040](../docs/backlog/piano/t-040-demo-renders.md)). The rendered audio is **not** on `main`; it is on the branch [`listening`](https://github.com/DanielBoigk/Instruments/tree/listening/demos), in `demos/current/` with the renders before the last refresh in `demos/previous/`.

Every task that changes the sound (model, engine, plugin DSP) refreshes them and adds a line to [CHANGES.md](CHANGES.md):

```bash
cargo xtask render-demos      # → target/demos/{wav,ogg}/, listing.md (needs oggenc: nix shell)
scripts/publish-demos.sh      # after the task's commit: force-pushes `listening` (current + previous)
```

All pieces get the same fixed gain (−6 dB, `GAIN_DB` in `crates/demos/src/lib.rs`), so a change in loudness between two refreshes is audible; it is lowered for all of them alike only if one would clip. Long pieces are cut (the keys and the pedal are let go there), and each render ends with 4 s of release, the last 1.5 s faded out. The MIDI is sequenced (most files have one velocity throughout), so the playing sounds mechanical: listen to the instrument, not the performance.

## The pieces

| File | Piece | Source and licence | Listen for |
| --- | --- | --- | --- |
| `midi/bach-prelude-c.mid` | J. S. Bach: Prelude in C major, BWV 846 (WTC I), first 90 s | [Mutopia](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=5) Mutopia-2011/09/12-5, typeset by Tobias Erbsland; **public domain** | Evenness from key to key in the middle register, the overlap of held arpeggio notes, no pedal |
| `midi/chopin-prelude-op28-4.mid` | F. Chopin: Prelude in E minor, Op. 28 No. 4, first 90 s | [Mutopia](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=468) Mutopia-2016/10/28-468 (Peters, 1879), typeset by Magnus Lewis-Smith; **public domain** | The pedal (the file has CC 64), repeated soft chords in the left hand, a melody over them |
| `midi/satie-gymnopedie-1.mid` | E. Satie: Gymnopédie No. 1, first 90 s | [Mutopia](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=37) Mutopia-2014/12/14-37, typeset by Evin Robertson; **public domain** | Sparse and slow: the decay of single notes and chords, bass notes, velocities 62–95 (the file has dynamics), releases without pedal |
| `midi/joplin-maple-leaf-rag.mid` | S. Joplin: Maple Leaf Rag, first 75 s | [Mutopia](https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=23) Mutopia-2011/11/13-23, typeset by Chris Sawer; **public domain** | Attacks in fast passages, leaps between bass and treble, repeated notes |
| `midi/boogie.mid` | Boogie in C: 12-bar blues, two choruses, swung at 112 bpm | Written for the demos (`crates/demos/src/compose.rs`); MIT | The walking bass in the second octave, chord stabs, repeated triplet double stops in the treble, a low C1 chord with pedal at the end |
| `midi/ballad.mid` | Ballad: I–V/3–vi–IV broken chords, a melody over them, then ii–V–I in rootless jazz voicings | Written for the demos; MIT | Legato pedalling (a change every bar), soft broken chords, voicings in the tenor register, the last chord ringing |
| `midi/test-velocity-register.mid` | Test: C4 at velocities 10–127; A0, C1 … C8 at velocity 80; 16 repeated G4 without and with pedal; a chord over the whole keyboard held 6 s with the pedal, then damped | Written for the demos; MIT | The blend of the velocity layers, the register from A0 to C8, re-strikes, sustain and damping |

The composed pieces are generated: change `compose.rs`, then `cargo run -p instruments-demos -- compose` (a test checks the committed files match).

**Licence of the renders:** they are played by the model `salamander-c5` (CC BY 4.0), fitted from the Salamander Grand Piano V3 by Alexander Holm (CC BY 3.0), so they are published under CC BY 4.0 with that attribution ([ADR-0007](../docs/decisions/adr-0007-licences-of-data-and-fitted-parameters.md)). The Mutopia pieces are in the public domain, the composed ones are the project's own.
