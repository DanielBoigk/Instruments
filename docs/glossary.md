---
title: "Glossary — terms from block size to SSM"
---
# Glossary — terms from block size to SSM

| Term | Meaning |
| --- | --- |
| **Host / DAW** | The program that loads a plugin and calls its `process` function (Bitwig, Reaper, Ableton Live, Logic, …). |
| **CLAP** | CLever Audio Plugin: an open (MIT) plugin standard with a plain C ABI. See [[plugin-formats\|Plugin formats]]. |
| **VST3** | Steinberg's plugin standard; the SDK is MIT-licensed since 3.8 (Oct 2025). |
| **AU / AUv3** | Apple's Audio Unit formats; the only formats Logic Pro loads. |
| **Audio thread** | The host thread that calls `process`. No allocation, locks, I/O or unbounded work there. |
| **Block** | The buffer of samples one `process` call handles; its size varies from call to call. |
| **DSP core** | The crate holding the instrument's signal processing, independent of any plugin framework. |
| **SSM** | State-space model: `x' = A x + B u`, `y = C x + D u`, often stacked with nonlinearities (S4, S5, Mamba). Recurrent at inference: O(state) work per sample. |
| **Discretisation** | Turning continuous `(A, B)` into a per-sample update for a step `Δ = 1 / sample rate` (zero-order hold, bilinear). |
| **Model file** | The trained weights in safetensors plus a manifest (architecture, hyperparameters, version). The only thing Julia hands to Rust. |
| **Golden vectors** | Input/output pairs computed in Julia and stored with the model file; Rust tests reproduce them within a tolerance. |
