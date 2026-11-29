---
title: "ADR-0001 — CLAP and VST3 from one codebase with nice-plug; AU later via clap-wrapper"
---
# ADR-0001 — CLAP and VST3 from one codebase with nice-plug; AU later via clap-wrapper

**Status:** proposed

**Context:** The instruments must load in common DAWs on Linux, Windows and macOS. CLAP fits Rust best (C ABI, per-note expression) but Ableton Live and Logic don't load it; VST3 covers Live and most others, and its SDK is MIT since 3.8. nih-plug, the standard Rust framework, is in maintenance mode; its community continuation nice-plug keeps the API and uses MIT VST3 bindings. See [[plugin-formats|Plugin formats]].

**Decision:** Each instrument is a nice-plug plugin exporting CLAP and VST3, plus a standalone binary. AU (for Logic) is added later by wrapping the CLAP with clap-wrapper.

**Rejected alternative:** VST3 only (loses CLAP's per-note expression and polyphonic modulation, which matter for instruments). clack directly (more control, much more code for parameters, state and GUI). LV2 (Linux only, covered by CLAP/VST3).

**Consequences:** One code path, two formats for free. Depends on a community fork; [[adr-0002-dsp-core-independent-of-the-plugin-framework|ADR-0002]] keeps a switch cheap. Using the "VST" name or logo must follow Steinberg's trademark rules.
