# Intent: Glint Cover Backdrop 1D Box Blur (R=4, SSE2)

## Goal
Provide a standalone Linux x86-64 SSE2 (`zerolang-simd-v1`) sliding-window 1D box blur leaf (`src/x86_64/blur_row_sse2.hex`, 154 bytes) replacing the naive O(N * 9) scalar loop in `crates/glint/src/media/artwork.rs::melt`.

## ABI (System V AMD64)
- `rdi`: `*const f32` input RGBA buffer (4 floats per pixel)
- `rsi`: `*mut f32` output RGBA buffer (4 floats per pixel)
- `rdx`: `usize` number of pixels along the blur axis
- `rcx`: `usize` byte stride between adjacent pixels (`16` for horizontal, `w * 16` for vertical)
- `r8`: `*const [f32; 4]` pointer to `[1.0/9.0; 4]`

## Guarantees
- Zero stack usage, zero callee-saved register clobbers.
- O(N) sliding window over all 4 RGBA channels simultaneously in `xmm0..xmm2`.
- Clamp-to-edge boundary handling matching the original `melt` pass.
- Verify with `zero verify-leaf --file zerolang/blur_box_r4/src/x86_64/blur_row_sse2.hex --profile zerolang-simd-v1`.
