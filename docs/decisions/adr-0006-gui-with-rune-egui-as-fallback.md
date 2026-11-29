---
title: "ADR-0006 — The plugin GUI is written with Rune if a spike shows it embeds in a host; otherwise egui"
---
# ADR-0006 — The plugin GUI is written with Rune if a spike shows it embeds in a host; otherwise egui

**Status:** proposed — decided by [[t-006-spike-rune-in-a-clap-gui|T-006]]

**Context:** The GUI is Rust ([[adr-0001-clap-first-with-clack|ADR-0001]]). [Rune](https://github.com/anomalyco/rune) (MIT, Anomaly) is a GPU-rendered (wgpu) Rust UI framework with its own layout, text and spring animation, and a headless mode that renders PNGs and dumps the element tree — good for testing a GUI without a host. But it is made for apps that own their window and event loop, and a plugin GUI does neither: the host hands over a parent window (X11 window id, HWND or NSView) and keeps its own event loop. What Rune offers towards that, as of rev `7e4730f0559b` (Nov 2026):

| Needed for a plugin | In Rune |
| --- | --- |
| Draw into a window it does not own | **Apple only:** `rune::embed::LayerHost::from_core_animation_layer` renders into a caller-supplied `CAMetalLayer`, frames driven by the caller (`LayerHost::frame`, `resize`). Android has the same for `ANativeWindow`. **No constructor for an X11 window or HWND.** |
| No event loop of its own | `LayerHost` has none (the caller calls `frame()`); the winit loop is only used by `rune::run`. |
| Input from the host's window | Public `Runtime` input API: `pointer_move/down/up/leave`, `key_down/up`, scroll — fed from baseview's events. |
| Several plugin instances in one process | One GPU device shared through a process-wide `OnceLock` (Apple path): fine for instances; unknown when the host unloads and reloads the library. |

**Decision (proposed):** Try Rune first in a spike ([[t-006-spike-rune-in-a-clap-gui|T-006]]): baseview opens a child window in the host's parent; Rune draws into it; a CLAP timer (or baseview's frame callback) drives `frame()`; baseview's events go to the Runtime input API. On macOS through `LayerHost` directly. On Linux and Windows a `LayerHost` constructor from a raw window handle is missing: build the wgpu surface ourselves if Rune's public API allows it, otherwise ask upstream in an issue (Rune takes no pull requests, only issues). If the spike fails its criteria, use **egui** through **egui-baseview** (the established route for Rust plugin GUIs: child-window embedding on X11, Windows and macOS, used by nih-plug).

**Rejected alternative:** Rune through `rune::run` (opens its own top-level window with its own winit event loop: two event loops on the host's main thread, no embedding in the host's plugin window). Deciding without a spike (Rune may well work; it may not; only a host can tell).

**Consequences:** Rune is pre-release: pin one `dev` rev, and copy its `[patch.crates-io]` block (winit, wgpu-hal, naga, parley_engine, accesskit, … — the list in Rune's `Cargo.toml` at that rev) into our workspace root at the same rev. wgpu makes the plugin binary larger and creates a GPU device per process. Keep GUI code behind a small `Editor` trait in the plugin crate so the fallback swaps one module, not the plugin.
