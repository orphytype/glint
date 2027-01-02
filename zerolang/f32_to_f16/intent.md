# Intent: Glint Shader Texture F32-to-F16 Packer (x86-64)

## Goal
Provide a standalone Linux x86-64 (`zerolang-leaf-v1`) IEEE-754 f32-to-f16 batch conversion leaf (`src/x86_64/f32_to_f16.hex`, 91 bytes) for per-frame GPU texture uploads in `crates/glint/src/graphics/gpu/resources.rs` (`set_wave`, `set_snow_sim`).

## ABI (System V AMD64)
- `rdi`: `*const f32` input slice
- `rsi`: `*mut u16` output IEEE-754 binary16 slice
- `rdx`: `usize` element count

## Guarantees
- Bit-exact match with `resources.rs::half`.
- Zero stack usage, zero callee-saved register clobbers, bounded single loop.
- Verify with `zero verify-leaf --file zerolang/f32_to_f16/src/x86_64/f32_to_f16.hex --profile zerolang-leaf-v1`.
