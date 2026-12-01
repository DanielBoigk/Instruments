# Changes in the sound of the demo renders

One line per refresh of the renders on the `listening` branch (newest last). The `main` commit each refresh was rendered from is named in that branch's `demos/README.md` and commit message; the task's commit is found with `git log --grep <task>`.

| Date | Task | What changed in the sound |
| --- | --- | --- |
| 2026-12-01 | T-040 | First renders. The stage-1 modal piano (model `salamander-c5` 2026-12-01-r2): Salamander's partials as free decaying modes, three velocity layers blended, no hammer or soundboard model. Dampers fitted to Salamander's release samples (T-039): a released key dies away with T60 ≈ 1.1–1.4 s up to B3 and 1.4–2.7 s above (keys from F#6 up have no damper and ring on); the residual after the first 30 dB is not modelled, so releases end cleaner than the recordings. |
