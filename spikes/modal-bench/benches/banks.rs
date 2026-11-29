//! T-011 item 2: throughput of complex one-pole banks, one block of 64 samples per iteration.
//!
//!     cargo bench -p modal-bench --bench banks
//!
//! Throughput is reported in elements = resonator-samples. The `scenario` binary prints the
//! same measurement as a table, plus the real-time scenarios.
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use modal_bench::bank::{Bank, Form, Kernel, MAX_BLOCK, Mode, plain_dispatch, pulp_f64};
use modal_bench::ftz;
use std::hint::black_box;
use std::time::Duration;

fn modes(n: usize) -> Vec<Mode> {
    (0..n)
        .map(|i| Mode {
            freq: 20.0 + (i % 400) as f64 * 24.0,
            sigma: 0.5 + (i % 7) as f64,
            gain: 0.01,
        })
        .collect()
}

const SIZES: [usize; 4] = [1_000, 4_000, 10_000, 40_000];

fn f32_banks(c: &mut Criterion) {
    let _ = ftz::enable();
    let arch = pulp::Arch::new();
    for (name, with_force) in [("f32 sustain", false), ("f32 with force", true)] {
        let mut g = c.benchmark_group(name);
        g.warm_up_time(Duration::from_millis(300))
            .measurement_time(Duration::from_secs(1))
            .sample_size(20);
        let force: Vec<f32> = (0..MAX_BLOCK).map(|k| (k as f32 * 0.1).sin()).collect();
        let sizes: &[usize] = if with_force { &[10_000] } else { &SIZES };
        for &n in sizes {
            g.throughput(Throughput::Elements((n * MAX_BLOCK) as u64));
            for k in Kernel::ALL {
                let mut b = Bank::<f32>::with_form(&modes(n), 48_000.0, k.form());
                b.reset(0.1);
                let mut out = [0.0f32; MAX_BLOCK];
                g.bench_with_input(BenchmarkId::new(k.name(), n), &n, |bch, _| {
                    bch.iter(|| {
                        k.run_f32(arch, &mut b, with_force.then_some(&force[..]), &mut out);
                        black_box(&mut out);
                    })
                });
            }
        }
        g.finish();
    }
}

fn f64_banks(c: &mut Criterion) {
    let _ = ftz::enable();
    let arch = pulp::Arch::new();
    let mut g = c.benchmark_group("f64 sustain");
    g.warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1))
        .sample_size(20);
    for n in [1_000, 4_000] {
        g.throughput(Throughput::Elements((n * MAX_BLOCK) as u64));
        let mut b = Bank::<f64>::with_form(&modes(n), 48_000.0, Form::Pole);
        b.reset(0.1);
        let mut out = [0.0f64; MAX_BLOCK];
        g.bench_with_input(BenchmarkId::new("plain+dispatch L=16", n), &n, |bch, _| {
            bch.iter(|| {
                plain_dispatch::<f64, 16, false, false>(arch, &mut b, &[], &mut out);
                black_box(&mut out);
            })
        });
        g.bench_with_input(BenchmarkId::new("pulp K=2", n), &n, |bch, _| {
            bch.iter(|| {
                pulp_f64::<2, false, false>(arch, &mut b, &[], &mut out);
                black_box(&mut out);
            })
        });
    }
    g.finish();
}

criterion_group!(benches, f32_banks, f64_banks);
criterion_main!(benches);
