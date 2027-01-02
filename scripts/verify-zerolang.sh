#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

zero verify-simd zerolang/blur_box_r4/src/x86_64/blur_row_sse2.hex --profile zerolang-simd-v1
zero verify-leaf zerolang/f32_to_f16/src/x86_64/f32_to_f16.hex --profile zerolang-leaf-v1
zero verify-simd zerolang/shrink_box/src/x86_64/sum_rgba8_sse2.hex --profile zerolang-simd-v1
zero verify-simd zerolang/kmeans_assign/src/x86_64/kmeans_assign_sse2.hex --profile zerolang-simd-v1
zero verify-simd zerolang/eq_biquad_stereo/src/x86_64/eq_biquad_stereo_sse2.hex --profile zerolang-simd-v1
zero verify-simd zerolang/waveform_rms/src/x86_64/stereo_sum_sq_f32_sse2.hex --profile zerolang-simd-v1
