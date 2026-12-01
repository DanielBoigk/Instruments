---
title: "T-042 — Hammer contact at the onset: spread each strike over the contact time instead of an impulse, so notes stop clicking"
---
# T-042 — Hammer contact at the onset: spread each strike over the contact time instead of an impulse, so notes stop clicking

**Status:** open — D1–D6 proposed, awaiting the maintainer · **Area:** julia, rust, piano · **Depends on:** T-007, T-008, T-009

**Read for that:** [[piano-05-the-hammer|Piano 05]] (contact time, the pulse as a low-pass, *precomputed excitation*), [[piano-model-file|Piano model file]] (v1: excitation, validation, the format-version rule), [[t-007-modal-reference-piano|T-007]] (H1's impulse; *the onset gate is not in the reference*; the attack-level check), [[t-008-rust-engine-stage-1|T-008]] (*Outcome*: `CoeffSet`, `Bank`, the kernel), [[t-040-demo-renders|T-040]] (refreshing the demos), `training/src/ReferencePiano.jl` (`render_events`, `advance!`), `crates/dsp/src/piano/{engine,resonator,coeffs}.rs`.

**Why:** the maintainer's listening to the demo renders: the piano sounds like a piano, but **every note starts with a click**. Cause: format v1's excitation is an impulse (T-007 H1). A note-on adds each mode's full amplitude to its state at one sample, so the output jumps from silence to almost the note's peak in a single sample. Measured for this page with the engine and the committed model (`2026-12-01-r2`), at velocities 0.3, 0.6 and 1.0:

| key | first sample, % of the note's peak | that jump compared with the largest sample-to-sample step after 1 ms |
| --- | --- | --- |
| A0 | 44–49 % | 10–14× |
| C3 | 8–25 % | 2–4× |
| C4 | 88–91 % | 7–16× |
| A4 | 98–99 % | 8–17× |
| C5 | 69–92 % | 3–8× |
| C7, C8 | 48–62 % | 1.3–2× |

The recordings do not do this: T-036's fits of C4 v8 have an attack rise time of τ = 0.2–0.7 ms per mic, and T-007 lists 0.002–8 ms over the samples. A real hammer stays on the string for 1–4 ms ([[piano-05-the-hammer|Piano 05]]), so the string is driven over that time, not at one instant. This task makes the excitation a **contact pulse**: the step toward Piano 13's precomputed hammer pulses, built on the measured excitation of format v1.

## The catch: the fitted excitation already holds the hammer's low-pass

A pulse of duration $T_c$ filters the impulse: a raised-cosine (Hann) pulse is, relative to its level at 0 Hz:

| pulse | 250 Hz | 500 Hz | 1 kHz | 2 kHz | 4 kHz |
| --- | --- | --- | --- | --- | --- |
| Hann 0.5 ms | −0.1 | −0.4 | −1.4 | −6.1 | −61 dB |
| Hann 1 ms | −0.4 | −1.4 | −6.0 | −67 | −81 dB |
| Hann 2 ms | −1.4 | −6.0 | −73 | −87 | −100 dB |

The model's excitation $E$ and gains $G_c$ were fitted to the recordings' partial amplitudes, which **already contain** the real hammer's filtering (and its velocity-dependent brightness, through the four layers). Feeding the fitted modes a physical pulse filters them a second time: with 2 ms, everything above 1 kHz would be gone. Dividing the excitation by the pulse's response cannot undo it (−70 dB and spectral zeros). D1 resolves this by letting the pulse shape **when** each mode gets its energy, not **how much**.

## What

1. **Mechanism (D1, D2, D5):** a note-on no longer adds $a_m = 10^{E_m/20}$ to a mode's state at once. It adds it to a **pending** state $u_m$ that rings with the mode's own coefficient; for the $L = T_c f_s$ samples of contact, the mode takes the share $C(n{+}1/L) - C(n/L)$ of the pending state each sample, with $C(x) = x - \sin(2\pi x)/(2\pi)$ the running integral of a Hann pulse. Each mode's amplitude therefore rises smoothly as $C$ (10–90 % in $0.48\,T_c$) and, at the end of contact, holds exactly the amplitude and phase it holds today. After contact the output equals today's sample for sample; during contact it is today's output scaled by $C$, mode by mode.
2. **Contact time (D3):** $T_c$ per key and velocity layer, measured from the recordings' onset rise and smoothed into a law.
3. **Model file (D4):** format **v2** = v1 + `[excitation] kind = "hann_contact"` + the table `key.contact_s` [V, K]. Julia writes it, Rust reads it; a new model directory.
4. **Julia reference:** `render_events` and `advance!` implement the pending state and the contact; the golden vectors are rendered again with events that exercise the contact (D6).
5. **Rust engine:** `PianoEngine` implements the same (D5); the plugin compiles in the new model.
6. **Pages:** [[piano-model-file|Piano model file]] (v2), [[piano-13-real-time-implementation|Piano 13]] (what exists), [[t-007-modal-reference-piano|T-007]] gets a pointer here; demo renders refreshed (T-040).

## Decisions

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | What the pulse does to the spectrum | (a) **a physical pulse on top of the fitted excitation** (each mode driven by the pulse): filters the fitted tone a second time (table above: Hann 2 ms takes 1 kHz down by 73 dB); (b) **(a) with the excitation divided by the pulse's response** at each mode's frequency, so the level after contact is the fit's: impossible past the pulse's first zero (−60…−100 dB to undo), and modes near a zero would swing wildly during contact; (c) **per-mode rise:** each mode's amplitude follows the pulse's running integral $C$ and reaches its fitted amplitude and phase at the end of contact; the spectrum after contact is today's, the velocity-dependent brightness stays in the measured layers | **(c)**: it removes the step without touching the fitted tone, and it is exact (a closed form to test against). The hammer's spectral shaping as a *mechanism* (felt stiffness, strike position) needs an excitation that is no longer measured per partial: T-035 and the coupled hammer of T-010, which then replace (c) |
| **D2** | Pulse shape | (a) **Hann** (raised cosine): force and its slope are zero at both ends, so the amplitude envelope $C$ has no corner; closed form, no tables; (b) half-sine (Piano 05's usual sketch): the envelope $(1-\cos\pi x)/2$, a corner in the force at both ends; (c) simulated felt pulses ($F = K u^p$) as tables per key and velocity | **(a)**: the smoothest envelope at the same rise time, and nothing to store or resample. Under (c) the pulse's shape only changes the first millisecond's envelope (D1), which does not justify tables; (c) belongs to the coupled hammer |
| **D3** | Contact time $T_c$ per key and velocity | (a) **measured:** per Salamander sample (119) and mic, fit the onset rise of the broadband envelope (as T-036's τ: the 10–90 % time of an envelope following the onset), take $T_c = t_{10-90}/0.48$, average the two mics, smooth over the keys per layer (as T-037's curves), clamp to 0.3–5 ms; layers between and below as the excitation (linear in velocity between layers, held outside); (b) **literature law:** 4 ms at A0 to 1 ms at C8 (log-linear over the keys), ×1.3 at v4 to ×0.8 at v16; (c) one value for every note (1 ms) | **(a)**, with (b) as the fallback for any key where the fit is unreliable (rise below 2 samples or above 10 ms); the one data point at hand (C4 v8: τ 0.2–0.7 ms → $T_c$ ≈ 1 ms) is within (b)'s range. Check: the reference's rise time against each recording's, median within 30 % per register |
| **D4** | Where $T_c$ lives | (a) **in the model file**: format **v2** = v1 + `[excitation] kind = "hann_contact"` + `key.contact_s` [V, K] `f32` (positive, ≤ 10 ms); Rust reads v2 only, as the page's rule says (one supported version), and the committed model is rebuilt as `models/piano/salamander-c5/<date>/` with `MODEL_VERSION` bumped; (b) as constants of the engine and the reference (the model file unchanged) | **(a)**: $T_c$ is fitted from the recordings, so it is model data, and Julia and Rust must agree on it through the file, not through two copies of a law |
| **D5** | How the engine runs the contact | (a) **pending state:** a second complex state per mode, `ur`/`ui` in the `Bank`, advanced with the same coefficient (free or damped) as $z$; per key a contact counter and length; keys in contact go through an **attack variant of the pulp kernel** (two states per mode, the share $\Delta C_n$ per sample computed once per sample per key: one `sin`), all other keys through today's kernel unchanged; a **re-strike during contact** adds to $u$ and restarts the counter (the first strike's remainder follows the new pulse; no step); a **release** during contact uses the damped coefficient for both states; the activity bound includes $u$; (b) as (a), but keys in contact run the scalar reference loop (simpler; slower for chords) | **(a)**, with the scalar version as the test oracle, as T-008 did. Cost: about 2× per mode, for 1–5 ms per strike; the chord benchmark below decides whether that matters |
| **D6** | Golden vectors and the order of work | (a) **Julia first:** reference, $T_c$ fit, model v2 and golden vectors (the existing event list plus a re-strike inside the contact and a release during the contact), then Rust against them; tolerance unchanged (1e-4 of the peak at block sizes 1, 64, 513); (b) Rust first with constants, Julia after | **(a)**: the golden vectors stay the contract between the two; Rust never defines what the piano sounds like |

## Done when

Tests first.

- **Julia:** for one mode struck once, the reference's output equals $C(t/T_c)$ times the impulse response during contact and equals the impulse response exactly after it (closed form, `Float64`); a re-strike inside contact and a release during contact are continuous (no sample-to-sample step larger than the note's largest step after the contact); T-007's attack-level table (each partial's peak in the first 0.5 s, model − recording) moves by less than 0.5 dB in every register; the rise times match per D3. `Pkg.test()` green.
- **Model file:** v2 written and read; validation covers `key.contact_s` (shape, finite, 0 < $T_c$ ≤ 10 ms) and `excitation.kind`; a v1 file is rejected with a message naming the version.
- **Rust:** the golden test passes at block sizes 1, 64, 513; an **onset test** over A0, C3, C4, A4, C5, C7, C8 at velocities 0.3, 0.6, 1.0: the first sample is below 1 % of the note's peak, and no sample-to-sample step in the first $T_c$ exceeds the largest step after it; the SIMD attack kernel equals the scalar loop; `render` stays allocation-free with keys in contact (`no_alloc`); a benchmark of a 10-note chord's first 5 ms against today's engine, recorded on this page.
- **Plugin and demos:** the plugin gates (bundle, `clap-validator`), demo renders refreshed with a line in `demos/CHANGES.md` and published; the maintainer listens for the click.

Out of scope, noted here: the later mic's onset delay (up to 10 ms in the recordings; both mics share one state, T-007) and the hammer knock and key-bottom noises ([[piano-10-mechanical-noises|Piano 10]], T-010) — once the click is gone, a missing knock may make the treble attack sound soft.
