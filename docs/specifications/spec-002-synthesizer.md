---
title: "Spec 002 — A synthesizer from oscillators, modulators and SSMs (last)"
---
# Spec 002 — A synthesizer from oscillators, modulators and SSMs (last)

> [!info] Status
> Placeholder. Last priority: starts after all physical instruments (piano, electric piano, Hammond organ, pipe organ; [[roadmap|Roadmap]]).

The second project builds a **synthesizer** from three kinds of building blocks — **oscillators**, **modulating functions and systems** (envelopes, LFOs, filters, coupled dynamical systems) and **state-space models** (learned, from the [[model-pipeline|model pipeline]]) — and uses them as the **second implementation variant of each instrument**: piano, electric piano, Hammond organ and pipe organ rebuilt from those blocks, with a **UI in which the blocks are editable**, each compared with its physical model (the piano's is [[spec-001-physical-piano|Spec 001]]).

To be specified: the block set and how blocks connect; which parts are learned and from what data; what the editing UI shows and lets the user change; how each variant is judged against its physical model.
