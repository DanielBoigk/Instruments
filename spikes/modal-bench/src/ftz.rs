//! Flush-to-zero and denormals-are-zero for the calling thread.
//!
//! Decaying resonators pass through subnormal numbers, which cost tens to hundreds of cycles
//! per operation on x86 unless FTZ/DAZ are set. Culling at −90 dB normally removes partials
//! long before, but a plugin's audio thread should set both anyway (per thread; restored when
//! `process` returns). The benchmarks set them so long runs do not measure subnormal stalls.

/// Sets FTZ (and DAZ on x86-64) for this thread; returns the previous control word.
#[cfg(target_arch = "x86_64")]
pub fn enable() -> u32 {
    let mut old: u32 = 0;
    // SAFETY: reads and writes the SSE control register of this thread only.
    unsafe {
        std::arch::asm!("stmxcsr [{}]", in(reg) &mut old, options(nostack));
        let new = old | (1 << 15) | (1 << 6); // FTZ, DAZ
        std::arch::asm!("ldmxcsr [{}]", in(reg) &new, options(nostack));
    }
    old
}

/// Sets FZ in FPCR for this thread; returns the previous FPCR (low 32 bits).
#[cfg(target_arch = "aarch64")]
pub fn enable() -> u32 {
    let old: u64;
    // SAFETY: reads and writes the floating-point control register of this thread only.
    unsafe {
        std::arch::asm!("mrs {}, fpcr", out(reg) old, options(nomem, nostack));
        std::arch::asm!("msr fpcr, {}", in(reg) old | (1 << 24), options(nomem, nostack));
    }
    old as u32
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn enable() -> u32 {
    0
}

/// Clears FTZ/DAZ (FZ) for this thread; returns the previous control word.
pub fn disable() -> u32 {
    let old = enable();
    #[cfg(target_arch = "x86_64")]
    restore(old & !((1 << 15) | (1 << 6)));
    #[cfg(target_arch = "aarch64")]
    restore(old & !(1 << 24));
    old
}

/// Restores the control word returned by [`enable`] or [`disable`].
#[cfg(target_arch = "x86_64")]
pub fn restore(old: u32) {
    // SAFETY: writes back a control word read from this thread.
    unsafe { std::arch::asm!("ldmxcsr [{}]", in(reg) &old, options(nostack)) }
}

/// Restores the control word returned by [`enable`].
#[cfg(target_arch = "aarch64")]
pub fn restore(old: u32) {
    // SAFETY: writes back a control word read from this thread.
    unsafe { std::arch::asm!("msr fpcr, {}", in(reg) old as u64, options(nomem, nostack)) }
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn restore(_old: u32) {}

#[cfg(test)]
mod tests {
    #[test]
    fn subnormals_flush_to_zero() {
        let tiny = std::hint::black_box(f32::MIN_POSITIVE);
        assert!(tiny * 0.5 > 0.0, "subnormal before");
        let old = super::enable();
        let flushed = std::hint::black_box(tiny) * 0.5;
        super::restore(old);
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        assert_eq!(flushed, 0.0);
        assert!(std::hint::black_box(tiny) * 0.5 > 0.0, "restored");
        let _ = super::enable();
        let old = super::disable();
        assert!(std::hint::black_box(tiny) * 0.5 > 0.0, "disabled");
        super::restore(old);
    }
}
