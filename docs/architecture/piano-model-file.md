---
title: "Piano model file — the contract between the Julia fit and the Rust engine"
---
# Piano model file — the contract between the Julia fit and the Rust engine

The piano's instance of the general model file of [[model-pipeline|Model pipeline]] ([[adr-0003-julia-trains-rust-infers-via-safetensors|ADR-0003]]). Julia writes it ([[piano-12-fitting-to-recordings|Piano 12]]); Rust reads and validates it ([[piano-13-real-time-implementation|Piano 13]]). Anything not in this file is not part of the model.

## Layout

```text
models/piano/<name>/<version>/
  manifest.toml         format, version, units, dimensions, sources, licence, provenance
  model.safetensors     all tables (below)
  golden.safetensors    test events and expected output
  LICENSE               per ADR-0007
  ATTRIBUTION.md        sources and credits
```

## `manifest.toml`

```toml
format = "piano-modal"
format_version = 1                  # bump on any change that alters meaning or shapes
name = "salamander-c5"
model_version = "2027-01-15"
keys = { first_midi = 21, count = 88 }
max_strings = 3
max_partials = 400                  # P_max; per-string counts in n_partials
polarisations = 2
units = "SI"                        # Hz, 1/s, m, kg, m/s, N; times in s
reference_rate_hz = 48000           # sample rate of sampled tables (IRs, pulses, noises)
breaks = [ ... ]                    # key indices where the string type changes (1→2→3 strings, wound→plain)
license = "CC-BY-4.0"               # ADR-0007: most restrictive source
sources = [ { name = "Salamander Grand Piano v3", license = "CC-BY-3.0", sha256 = "..." } ]
fit = { commit = "...", julia_manifest_sha256 = "...", loss = 0.0 }
```

## Tables in `model.safetensors`

Row-major, little-endian; Julia's column-major arrays are permuted on export ([[model-pipeline|Model pipeline]]). `f32` unless noted. Dimensions: K = 88 keys, S = 3 strings, Q = 2 polarisations, P = `max_partials`.

| Tensor | Shape | Meaning |
| --- | --- | --- |
| `key.n_strings` | [K] `u8` | strings per key (1–3) |
| `key.strike_pos` | [K] | $x_0/L$ |
| `key.hammer_mass`, `key.felt_k`, `key.felt_p`, `key.felt_alpha` | [K] | hammer ([[piano-05-the-hammer\|05]]); stage 2 |
| `key.has_damper` | [K] `u8` | top keys have none |
| `string.n_partials` | [K, S] `u16` | valid partials per string |
| `partial.freq_hz` | [K, S, Q, P] | $f_n$ per string and polarisation (includes detune and inharmonicity) |
| `partial.decay` | [K, S, Q, P] | free decay rate $\sigma_n$ (1/s) |
| `partial.gain` | [K, S, Q, P] | coupling of the hammer force into the mode (mode shape at $x_0$, polarisation share) |
| `partial.bridge_gain` | [K, S, Q, P] | contribution of the mode to the bridge force |
| `partial.damped_decay` | [K, S, P] | decay with the damper down ([[piano-09-dampers-pedals-sympathetic\|09]]) |
| `hammer.velocities` | [V] | hammer speeds (m/s) of the stored pulses |
| `hammer.pulse` | [V, K', N] | precomputed force pulses (stage 1) for K' key regions, at `reference_rate_hz` |
| `soundboard.ir` | [C, M] | radiation responses per virtual mic channel ([[piano-06-bridge-and-soundboard\|06]]) |
| `noise.<kind>` | [N] | key, knock, damper, pedal excitations ([[piano-10-mechanical-noises\|10]]) |
| `curve.<name>.knots`, `curve.<name>.values` | [J] | the smooth per-key curves the tables were expanded from (documentation and editing; Rust uses the tables) |

Invalid partials (beyond `n_partials`) are zero and never computed. Sizes: the partial tables are 88 × 3 × 2 × 400 × 4 bytes ≈ 0.8 MB each — a few MB in total, plus IRs; Git LFS if a model exceeds a few MB.

## Draft `format_version = 0`: the measured modal reference (T-007)

[[t-007-modal-reference-piano|T-007]] writes the fitted piano before T-015 fixes v1 (decisions H1, H2, H6 there). The axes keep their names, with a stage-1 meaning:

- **S = 3 "strings" are the fitted components** of each partial: `prompt` (at $f_n$), `slow` (at $f_n$), `slow_partner` (at $f_n + f_b$, the slow rate); **Q = 1**. The manifest says so (`components`, `excitation = "impulse"`).
- No hammer pulses, mode gains or soundboard IR yet. A note-on adds a real **excitation** $10^{E/20}$ to each mode's state; channel $c$ hears $\operatorname{Re}(G_c z)$:

| Tensor | Shape | Meaning |
| --- | --- | --- |
| `partial.excite_db` | [V, K, S, Q, P] | excitation $E$ (dB) per velocity layer; one value per partial (the same for its components) |
| `velocity.layers` | [V] | MIDI velocity of each layer; $E$ is linear in dB between them, held above the last, $+40\log_{10}(v/v_1)$ below the first |
| `partial.out_gain` | [C, K, S, Q, P, 2] | complex response $G_c$ of each mode at mic $c$ (re, im); velocity-independent, since one state per mode serves every strike and both mics |
| `partial.freq_hz`, `partial.decay`, `partial.damped_decay`, `string.n_partials`, `key.has_damper` | as above | `damped_decay` is a placeholder (T60 0.3 s) until the release fit |
| `curve.<name>.knots/values` | [88] | the tuning, $\log_{10} B$ and decay-law curves at the keys |

The golden file holds `events` [E, 4] (sample, kind 1–4 = note-on, note-off, pedal down, pedal up, key, velocity; events at a sample apply before its output) and `output` [N, 2].

## Golden vectors (`golden.safetensors`)

A short event list (note-ons at several velocities across the keyboard, a repeated note, a release, pedal down/up) and the expected stereo output at 48 kHz for the first second, rendered by the Julia reference model. Rust must match within a tolerance stated in the manifest (e.g. max abs error 1e-4 relative to peak), at block sizes 1, 64 and 513.

## Rules

- Rust **validates everything** at load: format and version, every tensor's presence, dtype and shape, value ranges (frequencies below Nyquist after rate conversion, decays positive, gains finite). A model that fails is refused with an error, never half-loaded.
- Sampled tables are **resampled at `activate`** when the host rate differs from `reference_rate_hz`; partial tables are rate-independent.
- `format_version` changes when meaning or shapes change; Rust supports the current version and states which one it needs.
