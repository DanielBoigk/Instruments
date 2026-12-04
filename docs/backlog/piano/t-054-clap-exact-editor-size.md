---
title: "T-054 — Preserve exact CLAP editor dimensions"
---
# T-054 — Preserve exact CLAP editor dimensions

**Status:** done · **Area:** rust

[GitHub issue #25](https://github.com/MathStruct/Instruments/issues/25) follows up on [[t-045-resizable-editor|T-045]].

## Scope

Keep exact host dimensions during size negotiation and preserve logical dimensions in project state. Test odd physical pixels at 2× scale.

## Outcome

CLAP size negotiation and the native editor use exact host dimensions. Project state stores rounded logical points. The host test checks 1001 × 801 pixels at 2× and the X11 smoke test checks the actual child geometry after an odd-pixel resize at 2×.
