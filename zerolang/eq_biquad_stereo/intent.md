# eq_biquad_stereo

Profile: `zerolang-simd-v1` (x86-64 SysV & Win64 ABI)
Symbol: `glint_zero_eq_biquad_stereo_sse2(lr: *mut [f64; 2], preamp: *const f64, coefs: *const [f64; 5], state: *mut [f64; 4], active: usize)`

Processes a stereo `(L, R)` sample pair simultaneously through `active` transposed-direct-form-II biquad filter stages in `f64x2` (`xmm`) SSE2 registers (`mulpd`, `addpd`, `subpd`).
