---
title: "T-028 — Raspberry Pi 3: cross-build for aarch64, USB audio and latency, quality levels, Wi-Fi hotspot, Bluetooth LE MIDI"
---
# T-028 — Raspberry Pi 3: cross-build for aarch64, USB audio and latency, quality levels, Wi-Fi hotspot, Bluetooth LE MIDI

**Status:** in progress — page written, aarch64 build checked in a cloud session (no Pi at hand) · **Area:** rust, ops, nix · **Depends on:** T-026, T-011

**Read for that:** [[standalone-and-remote-control|Standalone and remote]] (*Raspberry Pi*, *Bluetooth*), [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] (the `scenario` benchmark and its pending Pi run), [[piano-14-computational-cost|Piano 14]] (quality levels, projected Pi column), [[problem-log|P-004]], [[toolchain|Toolchain]] (Nix).

**What:** make the instruments run standalone on a Raspberry Pi 3 (aarch64, 4 × Cortex-A53, 1 GB RAM):

1. **Cross-build:** a Nix cross-build (or `cross`) of `crates/standalone` and the benchmark for `aarch64-unknown-linux-gnu`; until Nix is in the loop, a plain `cargo build --release --target aarch64-unknown-linux-gnu` from an aarch64 host is the same architecture and was checked in a cloud session (see *Outcome*). glibc target: `gnu`, not `musl` (Raspberry Pi OS is glibc).
2. **Benchmark run on the Pi:** `cargo run --release -p modal-bench --bin scenario` on the Pi (one core and four), results into the tables on the [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] page; decides whether T-024 (multithreading) is needed and which quality level fits with headroom ([[problem-log|P-004]]).
3. **USB audio:** cpal with a USB audio interface (or audio HAT), buffers 64–128 frames at 48 kHz, `PREEMPT_RT` kernel and governor `performance`; measure output latency.
4. **Quality levels on the Pi:** map Piano 14's levels (Ultra/High/Medium/Low) to what fits the Pi, as a default setting of the standalone app.
5. **Network:** join Wi-Fi, or run a hotspot when there is none (for the web remote, T-027).
6. **Bluetooth LE MIDI** in through BlueZ; controllers map to parameters via MIDI learn.

**Done when:** the standalone binary built for aarch64 runs on a Pi 3 and plays through a USB interface with a measured latency entered here; the T-011 scenario numbers from the Pi are on the T-011 page and P-004 is updated; the quality-level default is decided from those numbers; hotspot mode and BLE MIDI are demonstrated once.

## Decisions

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | Build route | (a) Nix cross-build / `cross`; (b) plain `cargo build --target aarch64-unknown-linux-gnu` from an aarch64 host or any host with the target installed | **(a)** as the shipped route (reproducible, matches [[toolchain|Toolchain]]); (b) is the quick check — same architecture, glibc `gnu` |
| **D2** | libc target | (a) `aarch64-unknown-linux-gnu` (glibc, matches Raspberry Pi OS); (b) `musl` (static, but cpal/BlueZ integration suffers) | **(a)** |
| **D3** | Kernel / latency | stock kernel vs `PREEMPT_RT` (mainline since Linux 6.12), governor `performance` | PREEMPT_RT + performance; measure both if cheap |

## Outcome

- 2026-12-04, cloud session (aarch64 VM, 4 vCPU / 1 GB RAM, no Pi at hand, no Nix in the session): `CARGO_BUILD_JOBS=2 cargo build --release -p modal-bench --bin scenario --bin precision` succeeds in 2 m 40 s and produces **ELF 64-bit ARM aarch64, dynamically linked (glibc)** binaries (`target/release/scenario`, `target/release/precision`) — the Pi 3's architecture and libc, so they run on Raspberry Pi OS as built. The same command with `--target aarch64-unknown-linux-gnu` from any host with `rustup target add aarch64-unknown-linux-gnu` is the cross-build check. A full `cargo build --release --workspace` does **not** fit this 1 GB VM (rustc is OOM-killed on the egui/clack crates with `codegen-units = 1`): cross-building off the Pi is not just reproducible, it is required — the same will hold on the 1 GB Pi 3 itself. The run on the Pi stays with the maintainer (see *What* 2); command: `cargo run --release -p modal-bench --bin scenario` on the Pi, or copy `target/release/scenario` over.
