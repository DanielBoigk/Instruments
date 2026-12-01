//! Playing events through a processor the way a host does: blocks of [`BLOCK`] samples, each
//! split at its events' offsets.

use instruments_dsp::Processor;

use crate::midi::Timed;

/// Samples per host block (T-009's plugin tests use the same).
pub const BLOCK: usize = 64;

/// Renders `left.len()` samples of `events` (sorted by `sample`) into `left` and `right`.
/// Events at or past the end are dropped. Never allocates, so it can run under
/// `assert_no_alloc`: the buffers are the caller's.
pub fn render_into<P: Processor>(
    processor: &mut P,
    events: &[Timed],
    left: &mut [f32],
    right: &mut [f32],
) {
    assert_eq!(left.len(), right.len());
    let len = left.len();
    let mut next = 0;
    let mut pos = 0;
    while pos < len {
        let block_end = (pos + BLOCK).min(len);
        // within a block, render up to each event's offset, apply it, continue
        while pos < block_end {
            while next < events.len() && events[next].sample <= pos as u64 {
                processor.event(events[next].event);
                next += 1;
            }
            let until = match events.get(next) {
                Some(e) if (e.sample as usize) < block_end => e.sample as usize,
                _ => block_end,
            };
            processor.render(&mut left[pos..until], &mut right[pos..until]);
            pos = until;
        }
    }
}

/// The largest absolute sample of both channels.
pub fn peak(left: &[f32], right: &[f32]) -> f32 {
    left.iter().chain(right).fold(0.0f32, |m, x| m.max(x.abs()))
}

/// A linear fade to silence over the last `samples` samples.
pub fn fade_out(left: &mut [f32], right: &mut [f32], samples: usize) {
    let n = samples.min(left.len());
    let start = left.len() - n;
    for i in 0..n {
        let g = (n - i) as f32 / n as f32;
        left[start + i] *= g;
        right[start + i] *= g;
    }
}
