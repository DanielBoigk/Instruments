---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-014-dataset-download-scripts|T-014]] done (MAPS checksums pending)**: `InstrumentsTraining.Datasets` + `training/scripts/download.jl` fetch each dataset from its official source into the gitignored `data/<id>/` and verify size + SHA-256 against `training/data-sources.toml` (URL, licence, attribution, notes per dataset). **Salamander** V3 48 kHz/24 bit WAV from freepats (1.26 GB, extracted to `data/salamander/samples/`, 1.96 GB) and **MAESTRO** v3 (MIDI package, CSV, and 10 test-split pieces, ~24 min, read out of the 108 GB zip by HTTP range requests; 318 MB) are downloaded, recorded and verified. **MAPS** is behind a registration form: verify-only, nothing recorded yet. Offline tests cover zips (plain and zip64), tar.xz, resume, corrupt files.

## Next task

**T-006 — per-note analysis of Salamander** ([[piano-12-fitting-to-recordings|Piano 12]] steps 1–2), then the T-013 fit on Salamander C4. T-006 has only a backlog row: write its page first and stop for review if it holds a real decision. T-005 (golden vectors in Rust) can also start. **For the maintainer:** (1) MAPS: register on the MAPS page, download ENSTDkCl and ENSTDkAm into `data/maps/`, run `julia --project=training training/scripts/download.jl record maps`, paste into `data-sources.toml`, commit. (2) The Pi 5 run of T-011 is still open (tables on the T-011 page, item 4).

- **Read for that:** [[piano-12-fitting-to-recordings|Piano 12]] (steps 1–2, datasets), the [[t-013-spike-differentiable-fit-of-one-note|T-013 page]] (results, what a real note adds), [[piano-04-stiffness-and-inharmonicity|Piano 04]] and [[piano-07-unisons-and-coupled-strings|Piano 07]] as needed. Not needed: `Datasets` code.

## Hints for the next session

- **Data in a cloud session:** run the session in the personal environment **`instruments`** (it allows freepats.zenvoid.org, sfzinstruments.github.io, archive.org, adasp.telecom-paris.fr, pkg.julialang.org); the Default one blocks the Salamander host. Then `julia --project=training training/scripts/download.jl salamander` (~2 min download + extraction) and `… maestro` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav` etc.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments; GitHub's API is blocked there). It prints "Updated input" / lock-file notices — harmless. First entry builds clap-validator from source (a few minutes, then cached).
- Julia: `training/Manifest.toml` was resolved with Julia 1.13.4 (manifest format 2.1). Packages are fetched on first `Pkg.test()` from pkg.julialang.org (allowed in `instruments`; right after the host was added it was still refused here, harmless with a warm cache).
- `Pkg.test()` loads Enzyme (first run precompiles for a few minutes; tests ~30 s). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- The cloud VM (4 vCPU Xeon, AVX-512) is noisy: benchmark numbers vary ±20 % between runs; compare kernels within one run.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's. See [[toolchain|Toolchain]].
- Plugin gates when touching Rust plugin code: bundle + `clap-validator`; GUI code: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh` (see [[testing-and-evaluation|Testing and evaluation]]).
- `just docs-serve` previews the vault on http://localhost:8080.
