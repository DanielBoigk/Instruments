---
title: "T-014 — Download scripts for the datasets, with checksums, into data/"
---
# T-014 — Download scripts for the datasets, with checksums, into data/

**Status:** open · **Area:** julia · **Depends on:** T-004

**Read for that:** [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]], [[piano-12-fitting-to-recordings|Piano 12]] (datasets table).

**What:** `training/scripts/download.jl <dataset>` fetching from the **official** source into the gitignored `data/<dataset>/`, verifying SHA-256 against checksums committed in `training/data-sources.toml` (with URL, licence, attribution text and size per dataset):

- **Salamander Grand Piano v3** (CC BY 3.0) — the original release (check the official links from the sfz instruments page); the FLAC/WAV samples, not a repackaged variant.
- **MAPS** (CC BY-NC-SA 2.0 FR) — the ISOL subset for the two Disklavier setups; the official download may require accepting terms in a browser: then the script verifies files the maintainer placed in `data/maps/` instead of downloading.
- **MAESTRO v3** (CC BY-NC-SA 4.0) — ~120 GB as one zip; download **only a chosen subset** (e.g. range requests into the zip, or the MIDI-only package plus selected audio files); document the subset.

A cloud session's network policy may block some hosts; then the task ends with the scripts written and checksums recorded on a machine that can download, and the blocked hosts listed here.

**Done when:** each dataset downloads (or verifies) reproducibly; sizes and licences are recorded; nothing under `data/` is tracked by git.
