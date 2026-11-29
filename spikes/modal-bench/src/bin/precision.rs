//! T-011 item 1: frequency and decay error of a 27.5 Hz partial with a 20 s T60.
//!
//!     cargo run --release -p modal-bench --bin precision
use modal_bench::precision::{Accuracy, complex_delta, complex_one_pole, two_pole};

fn main() {
    println!(
        "| form | type | fs (Hz) | run (s) | freq error (cent) | coefficient error (cent) | decay error after the run (%) | T60 error (%) |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for secs in [20.0, 60.0] {
        for fs in [44_100.0, 48_000.0, 96_000.0] {
            let rows: [(&str, &str, Accuracy); 6] = [
                (
                    "complex one-pole",
                    "f32",
                    complex_one_pole::<f32>(27.5, 20.0, fs, secs),
                ),
                (
                    "complex one-pole",
                    "f64",
                    complex_one_pole::<f64>(27.5, 20.0, fs, secs),
                ),
                (
                    "complex, delta form",
                    "f32",
                    complex_delta::<f32>(27.5, 20.0, fs, secs),
                ),
                (
                    "complex, delta form",
                    "f64",
                    complex_delta::<f64>(27.5, 20.0, fs, secs),
                ),
                ("two-pole", "f32", two_pole::<f32>(27.5, 20.0, fs, secs)),
                ("two-pole", "f64", two_pole::<f64>(27.5, 20.0, fs, secs)),
            ];
            for (form, ty, a) in rows {
                println!(
                    "| {form} | {ty} | {fs} | {secs} | {:+.4} | {:+.4} | {:+.3} | {:+.3} |",
                    a.cents,
                    a.coef_cents,
                    100.0 * a.decay_err,
                    100.0 * a.t60_err
                );
            }
        }
    }
}
