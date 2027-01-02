# waveform_rms

Profile: `zerolang-simd-v1` (x86-64 SysV & Win64 ABI)
Symbol: `glint_zero_stereo_sum_sq_f32_sse2(src: *const f32, frames: usize, out_sum: *mut f64)`

Downmixes interleaved stereo `f32` frames to mono `0.5 * (L + R)` two frames at a time in SSE2 (`shufps`, `addps`, `mulps`) and accumulates exact squared magnitudes into `f64` (`cvtps2pd`, `addpd`).
