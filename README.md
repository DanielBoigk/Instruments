# Listening files

Renders for listening, kept off `main` so its history stays free of audio.

## demos/ — demo renders of the current piano

See [demos/README.md](demos/README.md): a few pieces rendered with the current piano, refreshed by every task that changes the sound (T-040).

## t039/ — T-039 release fit

`release_<note>_placeholder_then_fitted.wav`: the reference piano plays the key at velocity 80, holds it 1 s and releases it. The first render uses T-007's placeholder dampers (T60 0.3 s), then 0.5 s of silence, then the dampers fitted in T-039 (T60 about 1.1–2.7 s). Stereo, 48 kHz, the two Salamander mic positions; normalised to a peak of 0.5. See `docs/backlog/t-039-release-fit.md` on `main`.

Rendered from the model `models/piano/salamander-c5/2026-12-01-r2/` (CC BY 4.0), fitted to the Salamander Grand Piano V3 by Alexander Holm (CC BY 3.0).
