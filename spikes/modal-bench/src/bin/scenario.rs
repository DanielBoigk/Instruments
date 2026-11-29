//! T-011 items 2, 3 and 5: bank throughput, the 50-key scenario and Piano 14's quality
//! levels, as markdown tables.
//!
//!     cargo run --release -p modal-bench --bin scenario            # everything (~2 min)
//!     cargo run --release -p modal-bench --bin scenario -- --quick  # shorter runs
//!
//! Real-time factor (RTF) = wall time / audio time on the given number of cores; below 1 runs
//! in real time, 0.5 uses half of each core. Each number is the best of several runs.
use modal_bench::bank::{Bank, Form, Kernel, MAX_BLOCK, Mode, plain_dispatch, pulp_f64};
use modal_bench::engine::{BLOCK, Engine, FS, build};
use modal_bench::ftz;
use modal_bench::piano::{
    KEYS, LEVELS, Layout, key_modes, played_keys, spread_keys, sympathetic_modes,
};
use std::time::Instant;

struct Opts {
    repeats: usize,
    /// Audio seconds per scenario run.
    secs: f64,
}

/// The instruction sets to compare: what pulp's runtime dispatch can select on this CPU.
fn isas() -> Vec<(&'static str, pulp::Arch)> {
    #[allow(unused_mut)]
    let mut v = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        use pulp::x86::{V3, V4};
        if let Some(s) = V4::try_new() {
            v.push(("AVX-512", pulp::Arch::V4(s)));
        }
        if let Some(s) = V3::try_new() {
            v.push(("AVX2", pulp::Arch::V3(s)));
        }
    }
    if v.is_empty() {
        v.push((
            if cfg!(target_arch = "aarch64") {
                "NEON"
            } else {
                "scalar"
            },
            pulp::Arch::new(),
        ));
    }
    v
}

/// Kernels whose code depends on the runtime-selected instruction set.
fn dispatched(k: Kernel) -> bool {
    !matches!(
        k,
        Kernel::Plain8
            | Kernel::Plain16
            | Kernel::Plain32
            | Kernel::Wide1
            | Kernel::Wide2
            | Kernel::Wide4
    )
}

/// (label, kernel, arch) for every kernel, the dispatched ones once per instruction set.
fn variants(kernels: &[Kernel]) -> Vec<(String, Kernel, pulp::Arch)> {
    let base = if cfg!(target_feature = "avx2") {
        "compiled AVX2"
    } else {
        "baseline"
    };
    let mut v = Vec::new();
    for &k in kernels {
        if dispatched(k) {
            for (isa, arch) in isas() {
                v.push((format!("{} · {isa}", k.name()), k, arch));
            }
        } else {
            v.push((format!("{} · {base}", k.name()), k, pulp::Arch::new()));
        }
    }
    v
}

fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("model name") || l.starts_with("Model"))
                .and_then(|l| l.split(':').nth(1))
                .map(|s| s.trim().to_string())
        })
        .unwrap_or_else(|| "unknown".into())
}

fn modes(n: usize) -> Vec<Mode> {
    (0..n)
        .map(|i| Mode {
            freq: 20.0 + (i % 400) as f64 * 24.0,
            sigma: 0.5 + (i % 7) as f64,
            gain: 0.01,
        })
        .collect()
}

/// Best ns per resonator-sample of `f` run over `n` partials × one block.
fn time_ns(o: &Opts, n: usize, mut f: impl FnMut()) -> f64 {
    let iters = (2_000_000 / n).max(20);
    for _ in 0..iters / 4 {
        f();
    }
    let mut best = f64::MAX;
    for _ in 0..o.repeats {
        let t = Instant::now();
        for _ in 0..iters {
            f();
        }
        best = best.min(t.elapsed().as_secs_f64() * 1e9 / (iters * n * MAX_BLOCK) as f64);
    }
    best
}

fn throughput(o: &Opts) {
    let sizes = [1_000, 4_000, 10_000, 40_000];
    println!("\n### Bank throughput: ns per resonator-sample (one block of 64), one core\n");
    print!("| kernel · instruction set |");
    for n in sizes {
        print!(" N={n} |");
    }
    println!(" resonators in real time at 48 kHz (N=10k) |");
    println!("|{}", " --- |".repeat(sizes.len() + 2));
    let force: Vec<f32> = (0..MAX_BLOCK).map(|k| (k as f32 * 0.1).sin()).collect();
    let row = |name: &str, ns: &[f64]| {
        print!("| {name} |");
        for x in ns {
            print!(" {x:.3} |");
        }
        println!(" {:.0} |", 1e9 / (ns[2] * FS));
    };
    let f32_row = |label: &str, k: Kernel, arch: pulp::Arch, with_force: bool| {
        let ns: Vec<f64> = sizes
            .iter()
            .map(|&n| {
                let mut b = Bank::<f32>::with_form(&modes(n), FS, k.form());
                b.reset(0.1);
                let mut out = [0.0f32; MAX_BLOCK];
                let f = with_force.then_some(&force[..]);
                time_ns(o, n, || {
                    k.run_f32(arch, &mut b, f, std::hint::black_box(&mut out))
                })
            })
            .collect();
        row(label, &ns);
    };
    for (label, k, arch) in variants(&Kernel::ALL) {
        f32_row(&label, k, arch, false);
    }
    for (label, k, arch) in variants(&[
        Kernel::Plain8,
        Kernel::Dispatch16,
        Kernel::Pulp4,
        Kernel::DeltaPulp4,
    ]) {
        f32_row(&format!("{label} (with force)"), k, arch, true);
    }
    for (isa, arch) in isas() {
        for (name, pulp) in [("f64 plain+dispatch L=16", false), ("f64 pulp K=2", true)] {
            let ns: Vec<f64> = sizes
                .iter()
                .map(|&n| {
                    let mut b = Bank::<f64>::new(&modes(n), FS);
                    b.reset(0.1);
                    let mut out = [0.0f64; MAX_BLOCK];
                    time_ns(o, n, || {
                        let out = std::hint::black_box(&mut out);
                        match pulp {
                            true => pulp_f64::<2, false, false>(arch, &mut b, &[], out),
                            false => {
                                plain_dispatch::<f64, 16, false, false>(arch, &mut b, &[], out)
                            }
                        }
                    })
                })
                .collect();
            row(&format!("{name} · {isa}"), &ns);
        }
    }
}

/// Best of `repeats` runs: RTF on `threads` threads.
fn rtf(o: &Opts, e: &Engine, arch: pulp::Arch, kernel: Kernel, threads: usize) -> f64 {
    let blocks = (o.secs * FS / BLOCK as f64) as usize;
    let mut best = f64::MAX;
    for _ in 0..o.repeats {
        let run = match threads {
            1 => e.clone().render(arch, kernel, blocks),
            t => e.render_threads(arch, kernel, blocks, t),
        };
        assert!(run.checksum.is_finite());
        best = best.min(run.real_time_factor(blocks));
    }
    best
}

/// Kernels also run on 2 and 4 threads in the 50-key scenario.
const THREADED: [Kernel; 3] = [Kernel::Plain8, Kernel::Pulp4, Kernel::DeltaPulp4];
/// Kernels measured at every quality level.
const LEVEL_KERNELS: [Kernel; 3] = [Kernel::Plain8, Kernel::Pulp4, Kernel::DeltaPulp4];

fn fifty_keys(o: &Opts) {
    let layout = Layout {
        fmax: 10_000.0,
        separate_partials: usize::MAX,
        second_pol_partials: usize::MAX,
        strings: Some(2),
    };
    let struck: Vec<_> = spread_keys(50)
        .into_iter()
        .map(|k| (k, key_modes(k, &layout)))
        .collect();
    let n: usize = struck.iter().map(|(_, m)| m.len()).sum();
    println!(
        "\n### 50 keys over A0..C8, 2 strings × 2 polarisations, all partials < 10 kHz: {n} resonators, 48 kHz, block 64\n"
    );
    println!("| kernel · instruction set | RTF 1 core | RTF 2 threads | RTF 4 threads |");
    println!("| --- | --- | --- | --- |");
    for (label, k, arch) in variants(&Kernel::ALL) {
        let e = build(k.form(), &struck, &[], 1, 1.0, false);
        let one = rtf(o, &e, arch, k, 1);
        let more = match THREADED.contains(&k) {
            true => format!(
                "{:.3} | {:.3}",
                rtf(o, &e, arch, k, 2),
                rtf(o, &e, arch, k, 4)
            ),
            false => "– | –".into(),
        };
        println!("| {label} | {one:.3} | {more} |");
    }
    for (isa, arch) in isas() {
        let e = build(Form::Pole, &struck, &[], 1, 1.0, true);
        println!(
            "| pulp K=4 (f64 banks: K=2), lowest octave (A0..G#1) in f64 · {isa} | {:.3} | – | – |",
            rtf(o, &e, arch, Kernel::Pulp4, 1)
        );
    }
}

fn levels(o: &Opts) {
    println!(
        "\n### Piano 14's dense pedalled passage (40 keys over C2..C6, every other key sympathetic), 48 kHz, block 64\n"
    );
    println!(
        "| level | case | resonators (sympathetic weighted by rate) | kernel | RTF 1 core | RTF 4 threads | ns per resonator-sample |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- |");
    let played = played_keys(40);
    for lvl in &LEVELS {
        let struck: Vec<_> = played
            .iter()
            .map(|&k| (k, key_modes(k, &lvl.into())))
            .collect();
        let symp: Vec<_> = KEYS
            .filter(|k| !played.contains(k))
            .map(|k| (k, sympathetic_modes(k, lvl)))
            .collect();
        for (case, fraction) in [("peak", 1.0), ("average", lvl.sustain_factor)] {
            for (label, k, arch) in variants(&LEVEL_KERNELS) {
                let e = build(k.form(), &struck, &symp, lvl.symp_rate_div, fraction, false);
                let r = e.resonators();
                let one = rtf(o, &e, arch, k, 1);
                let four = rtf(o, &e, arch, k, 4);
                let ns = one * 1e9 / (FS * r);
                println!(
                    "| {} | {case} | {r:.0} | {label} | {one:.3} | {four:.3} | {ns:.3} |",
                    lvl.name
                );
            }
        }
    }
}

/// The same bank with states in the subnormal range, with and without FTZ/DAZ.
fn subnormals(o: &Opts) {
    println!("\n### Subnormal states (10k partials, |z| ≈ 1e-39), ns per resonator-sample\n");
    println!("| kernel · instruction set | FTZ/DAZ off | FTZ/DAZ on |");
    println!("| --- | --- | --- |");
    let n = 10_000;
    for (label, k, arch) in variants(&[Kernel::Plain8, Kernel::Pulp4]) {
        let mut row = Vec::new();
        for ftz_on in [false, true] {
            let old = if ftz_on {
                ftz::enable()
            } else {
                ftz::disable()
            };
            let mut b = Bank::<f32>::with_form(&modes(n), FS, k.form());
            // undamped coefficients keep the states subnormal for the whole measurement
            for i in 0..b.modes {
                let th = 2.0 * std::f64::consts::PI * (100.0 + i as f64) / FS;
                b.pr[i] = th.cos() as f32;
                b.pi[i] = th.sin() as f32;
            }
            let mut out = [0.0f32; MAX_BLOCK];
            let ns = time_ns(o, n, || {
                b.reset(1e-39);
                k.run_f32(arch, &mut b, None, std::hint::black_box(&mut out))
            });
            ftz::restore(old);
            row.push(ns);
        }
        println!("| {label} | {:.3} | {:.3} |", row[0], row[1]);
    }
}

fn main() {
    // FTZ/DAZ for the whole run (as the audio thread will have); `subnormals` turns it off
    let _ = ftz::enable();
    let quick = std::env::args().any(|a| a == "--quick");
    let o = Opts {
        repeats: if quick { 2 } else { 5 },
        secs: if quick { 0.5 } else { 2.0 },
    };
    let isa: Vec<_> = isas().iter().map(|(n, _)| *n).collect();
    println!(
        "CPU: {} · runtime dispatch: {} · {} threads available",
        cpu_model(),
        isa.join(", "),
        {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        }
    );
    println!(
        "Build: target {} {}",
        std::env::consts::ARCH,
        if cfg!(target_feature = "avx2") {
            "(compiled with AVX2)"
        } else {
            "(baseline target features)"
        }
    );
    throughput(&o);
    subnormals(&o);
    fifty_keys(&o);
    levels(&o);
}
