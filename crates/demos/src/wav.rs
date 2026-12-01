//! Stereo WAV, 24-bit PCM.

/// Encodes `left`/`right` times `gain` as a 24-bit stereo WAV file. Samples are rounded to the
/// nearest step and clipped at full scale; no dither, so the bytes are deterministic.
pub fn wav24(sample_rate: u32, left: &[f32], right: &[f32], gain: f32) -> Vec<u8> {
    assert_eq!(left.len(), right.len());
    const CHANNELS: u16 = 2;
    const BYTES: u16 = 3;
    let data_len = (left.len() * usize::from(CHANNELS * BYTES)) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&CHANNELS.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * u32::from(CHANNELS * BYTES)).to_le_bytes());
    out.extend_from_slice(&(CHANNELS * BYTES).to_le_bytes());
    out.extend_from_slice(&(BYTES * 8).to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    const FULL: f32 = 8_388_607.0;
    for (l, r) in left.iter().zip(right) {
        for x in [l, r] {
            let v = (x * gain * FULL).round().clamp(-FULL, FULL) as i32;
            out.extend_from_slice(&v.to_le_bytes()[..3]);
        }
    }
    out
}
