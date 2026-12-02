---
title: "T-043 — Preserve pending Gain edits and overlapping piano note ownership"
---
# T-043 — Preserve pending Gain edits and overlapping piano note ownership

**Status:** done · **Area:** rust · **Depends on:** T-041

**Read for that:** [[t-041-piano-review-fixes|T-041]], [[plugin-formats|Plugin formats]].

**What:** Address issues [#18](https://github.com/DanielBoigk/Instruments/issues/18), [#19](https://github.com/DanielBoigk/Instruments/issues/19) and [#20](https://github.com/DanielBoigk/Instruments/issues/20). Preserve GUI Gain values through host automation and output backpressure. Keep overlapping note addresses held independently on each physical key.

**Done when:** Regression tests cover the Gain interleaving, rejected output and overlapping same-key note-off and choke. Rust, Julia and plugin gates pass.


## Implementation

- Host automation and pending GUI Gain use separate atomic values. A state load discards a pending GUI value, so the loaded Gain wins. A rejected event stays pending, with gesture state advancing only after the host accepts it. Process and both kinds of flush request a main-thread callback to schedule another delivery opportunity.
- The adapter stores up to 32 distinct addresses per physical key. A repeat strike reuses its slot and released slots can be reclaimed. At capacity, a new distinct strike is ignored while all slots are held. One resonator bank serves the key, so a choke leaves it ringing while another address holds it.
- The demo renderer calls the engine directly. Its model, DSP and MIDI event handling stay the same.

## Verification

The pinned Rust gates passed all 70 tests. The release CLAP bundle passed validation with 35 passes, zero failures and nine skips. The X11 editor smoke test passed.
The Julia suite passed all 2,439 tests after Pkg resolved dependencies in its temporary test environment.
