# Changes in the sound of the demo renders

One line per refresh of the renders on the `listening` branch (newest last). The `main` commit each refresh was rendered from is named in that branch's `demos/README.md` and commit message; the task's commit is found with `git log --grep <task>`.

| Date | Task | What changed in the sound |
| --- | --- | --- |
| 2026-12-01 | T-040 | First renders. The stage-1 modal piano (model `salamander-c5` 2026-12-01-r2): Salamander's partials as free decaying modes, three velocity layers blended, no hammer or soundboard model. Dampers fitted to Salamander's release samples (T-039): a released key dies away with T60 ≈ 1.1–1.4 s up to B3 and 1.4–2.7 s above (keys from F#6 up have no damper and ring on); the residual after the first 30 dB is not modelled, so releases end cleaner than the recordings. |
| 2026-12-02 | T-042 | No more click at the start of each note: each strike is spread over a hammer contact of about 1–5 ms (4 ms at A0 to 1 ms at C8, longer for soft notes) instead of reaching the note's full level in one sample; model `salamander-c5` 2026-12-02. From the end of the contact on, each note is sample for sample what it was. The attack is still crisper than the recordings', whose sound builds up at the mics over several ms (soundboard and room, not modelled); the treble's contact (1 ms by the textbook law) may want to be longer. |
