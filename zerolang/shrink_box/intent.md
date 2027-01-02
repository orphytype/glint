# shrink_box

Profile: `zerolang-simd-v1` (x86-64 SysV ABI)
Symbol: `glint_zero_sum_rgba8_sse2(src: *const u8, count: usize, acc: *mut u32)`

Accumulates `count` contiguous RGBA8 pixels (`4 * count` bytes) into a 4-lane `u32` channel accumulator `[r, g, b, a]` using SSE2 16-byte loads (`movdqu`), `punpcklbw`/`punpckhbw`, `paddw`, `punpcklwd`/`punpckhwd`, and `paddd`, with a 1-pixel SSE2 tail loop for `count & 3`.
