//! Flush-to-zero and denormals-are-zero for the calling thread (T-011, *Subnormals*).
//!
//! Decaying resonators pass through subnormal numbers, which made the modal kernel 130–220×
//! slower in T-011. [`DenormalGuard`] sets FTZ/DAZ (x86-64: MXCSR bits 15 and 6; aarch64:
//! FPCR.FZ) for the current thread and restores the previous mode when dropped, so a caller's
//! floating-point environment is untouched after `render` returns. On other targets it does
//! nothing.
//!
//! The only module of the crate with `unsafe` code: two control-register accesses.

/// Sets FTZ/DAZ while it lives; restores the previous mode on drop. Not `Send`: the mode is
/// per thread.
#[derive(Debug)]
pub struct DenormalGuard {
    old: u32,
    _not_send: core::marker::PhantomData<*const ()>,
}

impl DenormalGuard {
    /// Enables FTZ/DAZ on this thread.
    #[inline]
    #[must_use = "the mode is restored when the guard is dropped"]
    pub fn new() -> Self {
        Self {
            old: enable(),
            _not_send: core::marker::PhantomData,
        }
    }
}

impl Default for DenormalGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DenormalGuard {
    #[inline]
    fn drop(&mut self) {
        restore(self.old);
    }
}

#[cfg(target_arch = "x86_64")]
#[inline]
fn enable() -> u32 {
    let mut old: u32 = 0;
    // SAFETY: reads and writes the SSE control register of this thread only; FTZ and DAZ change
    // results of subnormal arithmetic, nothing else.
    unsafe {
        core::arch::asm!("stmxcsr [{}]", in(reg) &mut old, options(nostack));
        let new = old | (1 << 15) | (1 << 6);
        core::arch::asm!("ldmxcsr [{}]", in(reg) &new, options(nostack));
    }
    old
}

#[cfg(target_arch = "x86_64")]
#[inline]
fn restore(old: u32) {
    // SAFETY: writes back a control word read from this thread.
    unsafe { core::arch::asm!("ldmxcsr [{}]", in(reg) &old, options(nostack)) }
}

#[cfg(target_arch = "aarch64")]
#[inline]
fn enable() -> u32 {
    let old: u64;
    // SAFETY: reads and writes the floating-point control register of this thread only.
    unsafe {
        core::arch::asm!("mrs {}, fpcr", out(reg) old, options(nomem, nostack));
        core::arch::asm!("msr fpcr, {}", in(reg) old | (1 << 24), options(nomem, nostack));
    }
    old as u32
}

#[cfg(target_arch = "aarch64")]
#[inline]
fn restore(old: u32) {
    // SAFETY: writes back a control word read from this thread.
    unsafe { core::arch::asm!("msr fpcr, {}", in(reg) old as u64, options(nomem, nostack)) }
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn enable() -> u32 {
    0
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn restore(_old: u32) {}

#[cfg(test)]
mod tests {
    use super::DenormalGuard;
    use std::hint::black_box;

    #[test]
    fn flushes_while_alive_and_restores_after() {
        let tiny = f32::MIN_POSITIVE;
        assert!(black_box(tiny) * 0.5 > 0.0, "subnormal before");
        {
            let _g = DenormalGuard::new();
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            assert_eq!(black_box(tiny) * 0.5, 0.0);
        }
        assert!(black_box(tiny) * 0.5 > 0.0, "restored");
    }
}
