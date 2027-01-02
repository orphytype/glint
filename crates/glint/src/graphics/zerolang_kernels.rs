#![allow(clippy::undocumented_unsafe_blocks)]

#[cfg(all(target_arch = "x86_64", any(unix, windows)))]
include!(concat!(env!("OUT_DIR"), "/zerolang_asm.rs"));

#[cfg(all(target_arch = "x86_64", any(unix, windows)))]
unsafe extern "C" {
    fn glint_zero_blur_1d_r4_sse2(src: *const f32, dst: *mut f32, count: usize, stride_bytes: usize, inv9: *const f32);
    fn glint_zero_f32_to_f16(src: *const f32, dst: *mut u16, count: usize);
    fn glint_zero_sum_rgba8_sse2(src: *const u8, count: usize, acc: *mut u32);
}

#[cfg(all(target_arch = "x86_64", any(unix, windows)))]
const INV_9: [f32; 4] = [1.0 / 9.0; 4];

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn sum_rgba8_neon(src: *const u8, count: usize, acc: &mut [u32; 4]) {
    use core::arch::aarch64::{vaddq_u16, vaddq_u32, vget_high_u8, vget_high_u16, vget_low_u8, vget_low_u16, vld1q_u8, vld1q_u32, vmovl_u8, vmovl_u16, vst1q_u32};
    let mut v_acc = unsafe { vld1q_u32(acc.as_ptr()) };
    let mut i = 0usize;
    while i + 4 <= count {
        let v = unsafe { vld1q_u8(src.add(i * 4)) };
        let lo = unsafe { vmovl_u8(vget_low_u8(v)) };
        let hi = unsafe { vmovl_u8(vget_high_u8(v)) };
        let s16 = unsafe { vaddq_u16(lo, hi) };
        v_acc = unsafe { vaddq_u32(v_acc, vmovl_u16(vget_low_u16(s16))) };
        v_acc = unsafe { vaddq_u32(v_acc, vmovl_u16(vget_high_u16(s16))) };
        i += 4;
    }
    unsafe { vst1q_u32(acc.as_mut_ptr(), v_acc) };
    while i < count {
        let p = unsafe { src.add(i * 4) };
        acc[0] += unsafe { u32::from(*p) };
        acc[1] += unsafe { u32::from(*p.add(1)) };
        acc[2] += unsafe { u32::from(*p.add(2)) };
        acc[3] += unsafe { u32::from(*p.add(3)) };
        i += 1;
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn blur_1d_r4_neon(src: &[f32], dst: &mut [f32], count: usize, stride_floats: usize) {
    use core::arch::aarch64::{vaddq_f32, vdupq_n_f32, vld1q_f32, vmulq_f32, vst1q_f32, vsubq_f32};
    if count == 0 {
        return;
    }
    let last = count - 1;
    let inv9 = unsafe { vdupq_n_f32(1.0 / 9.0) };
    let mut acc = unsafe { vmulq_f32(vld1q_f32(src.as_ptr()), vdupq_n_f32(5.0)) };
    for d in 1..=4 {
        let o = d.min(last) * stride_floats;
        acc = unsafe { vaddq_f32(acc, vld1q_f32(src.as_ptr().add(o))) };
    }
    for i in 0..count {
        let dst_o = i * stride_floats;
        unsafe { vst1q_f32(dst.as_mut_ptr().add(dst_o), vmulq_f32(acc, inv9)) };
        let out_o = i.saturating_sub(4) * stride_floats;
        let in_o = (i + 5).min(last) * stride_floats;
        let v_in = unsafe { vld1q_f32(src.as_ptr().add(in_o)) };
        let v_out = unsafe { vld1q_f32(src.as_ptr().add(out_o)) };
        acc = unsafe { vaddq_f32(acc, vsubq_f32(v_in, v_out)) };
    }
}

#[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
fn blur_1d_r4_fallback(src: &[f32], dst: &mut [f32], count: usize, stride_floats: usize) {
    if count == 0 {
        return;
    }
    let last = count - 1;
    let mut acc = [0.0f32; 4];
    for c in 0..4 {
        acc[c] = src[c] * 5.0;
    }
    for d in 1..=4 {
        let o = d.min(last) * stride_floats;
        for c in 0..4 {
            acc[c] += src[o + c];
        }
    }
    for i in 0..count {
        let dst_o = i * stride_floats;
        for c in 0..4 {
            dst[dst_o + c] = acc[c] * (1.0 / 9.0);
        }
        let out_o = i.saturating_sub(4) * stride_floats;
        let in_o = (i + 5).min(last) * stride_floats;
        for c in 0..4 {
            acc[c] += src[in_o + c] - src[out_o + c];
        }
    }
}

pub(crate) fn shrink_rgba(w: u32, h: u32, rgba: &[u8], n: u32) -> Vec<u8> {
    let (wu, hu, nu) = (w as usize, h as usize, n as usize);
    if wu == 0 || hu == 0 || nu == 0 || rgba.len() < wu * hu * 4 {
        return Vec::new();
    }
    let mut out = vec![0u8; nu * nu * 4];
    for ty in 0..nu {
        let y0 = ty * hu / nu;
        let y1 = ((ty + 1) * hu / nu).max(y0 + 1).min(hu);
        for tx in 0..nu {
            let x0 = tx * wu / nu;
            let x1 = ((tx + 1) * wu / nu).max(x0 + 1).min(wu);
            let span = x1 - x0;
            let mut acc = [0u32; 4];
            for y in y0..y1 {
                let row_off = (y * wu + x0) * 4;
                #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
                // SAFETY: row_off and span stay within the validated rgba buffer and acc has four lanes.
                unsafe {
                    glint_zero_sum_rgba8_sse2(rgba.as_ptr().add(row_off), span, acc.as_mut_ptr());
                }
                #[cfg(target_arch = "aarch64")]
                // SAFETY: row_off and span stay within the validated rgba buffer and acc has four lanes.
                unsafe {
                    sum_rgba8_neon(rgba.as_ptr().add(row_off), span, &mut acc);
                }
                #[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
                for x in 0..span {
                    let i = row_off + x * 4;
                    acc[0] += u32::from(rgba[i]);
                    acc[1] += u32::from(rgba[i + 1]);
                    acc[2] += u32::from(rgba[i + 2]);
                    acc[3] += u32::from(rgba[i + 3]);
                }
            }
            let cnt = ((y1 - y0) * span).max(1) as u32;
            let o = (ty * nu + tx) * 4;
            out[o] = (acc[0] / cnt) as u8;
            out[o + 1] = (acc[1] / cnt) as u8;
            out[o + 2] = (acc[2] / cnt) as u8;
            out[o + 3] = (acc[3] / cnt) as u8;
        }
    }
    out
}

pub(crate) fn melt_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return Vec::new();
    }
    let len = w * h * 4;
    let mut a: Vec<f32> = rgba[..len].iter().map(|&v| f32::from(v)).collect();
    let mut b = vec![0.0f32; len];
    let row_stride_f = w * 4;

    for _ in 0..3 {
        for y in 0..h {
            let base = y * row_stride_f;
            #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
            // SAFETY: base starts a full row of w RGBA pixels in both a and b.
            unsafe {
                glint_zero_blur_1d_r4_sse2(a.as_ptr().add(base), b.as_mut_ptr().add(base), w, 16, INV_9.as_ptr());
            }
            #[cfg(target_arch = "aarch64")]
            // SAFETY: base starts a full row of w RGBA pixels in both a and b.
            unsafe {
                blur_1d_r4_neon(&a[base..], &mut b[base..], w, 4);
            }
            #[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
            blur_1d_r4_fallback(&a[base..], &mut b[base..], w, 4);
        }
        std::mem::swap(&mut a, &mut b);

        for x in 0..w {
            let base = x * 4;
            #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
            // SAFETY: base starts a column of h RGBA pixels with row_stride_f floats per row.
            unsafe {
                glint_zero_blur_1d_r4_sse2(a.as_ptr().add(base), b.as_mut_ptr().add(base), h, row_stride_f * 4, INV_9.as_ptr());
            }
            #[cfg(target_arch = "aarch64")]
            // SAFETY: base starts a column of h RGBA pixels with row_stride_f floats per row.
            unsafe {
                blur_1d_r4_neon(&a[base..], &mut b[base..], h, row_stride_f);
            }
            #[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
            blur_1d_r4_fallback(&a[base..], &mut b[base..], h, row_stride_f);
        }
        std::mem::swap(&mut a, &mut b);
    }

    let mut out = vec![0u8; len];
    for (px, o) in a.as_chunks::<4>().0.iter().zip(out.as_chunks_mut::<4>().0.iter_mut()) {
        let grey = px[0] * 0.2126 + px[1] * 0.7152 + px[2] * 0.0722;
        o[0] = (grey + (px[0] - grey) * 1.25).round().clamp(0.0, 255.0) as u8;
        o[1] = (grey + (px[1] - grey) * 1.25).round().clamp(0.0, 255.0) as u8;
        o[2] = (grey + (px[2] - grey) * 1.25).round().clamp(0.0, 255.0) as u8;
        o[3] = 255;
    }
    out
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn soft_stage_sse2(rgba: &mut [u8], canvas: [f32; 3], light: bool) {
    use core::arch::x86_64::{
        _mm_add_ps, _mm_and_ps, _mm_andnot_ps, _mm_cmpgt_ps, _mm_cvttps_epi32, _mm_div_ps, _mm_max_ps, _mm_min_ps, _mm_mul_ps, _mm_or_ps, _mm_set_ps, _mm_set1_ps, _mm_storeu_ps,
        _mm_storeu_si128, _mm_sub_ps,
    };
    let n_px = rgba.len() / 4;
    if n_px == 0 {
        return;
    }
    let bg = [canvas[0] * 255.0, canvas[1] * 255.0, canvas[2] * 255.0];
    let wr = unsafe { _mm_set1_ps(0.2126) };
    let wg = unsafe { _mm_set1_ps(0.7152) };
    let wb = unsafe { _mm_set1_ps(0.0722) };
    let v_zero = unsafe { _mm_set1_ps(0.0) };
    let v_255 = unsafe { _mm_set1_ps(255.0) };
    let v_half = unsafe { _mm_set1_ps(0.5) };
    let mut v_sum = v_zero;
    let mut v_max = v_zero;
    let mut i = 0usize;
    let ptr = rgba.as_ptr();
    while i + 4 <= n_px {
        let b = i * 4;
        let r = unsafe { _mm_set_ps(f32::from(*ptr.add(b + 12)), f32::from(*ptr.add(b + 8)), f32::from(*ptr.add(b + 4)), f32::from(*ptr.add(b))) };
        let g = unsafe { _mm_set_ps(f32::from(*ptr.add(b + 13)), f32::from(*ptr.add(b + 9)), f32::from(*ptr.add(b + 5)), f32::from(*ptr.add(b + 1))) };
        let bl = unsafe { _mm_set_ps(f32::from(*ptr.add(b + 14)), f32::from(*ptr.add(b + 10)), f32::from(*ptr.add(b + 6)), f32::from(*ptr.add(b + 2))) };
        let l = unsafe { _mm_add_ps(_mm_add_ps(_mm_mul_ps(wr, r), _mm_mul_ps(wg, g)), _mm_mul_ps(wb, bl)) };
        v_sum = unsafe { _mm_add_ps(v_sum, l) };
        v_max = unsafe { _mm_max_ps(v_max, l) };
        i += 4;
    }
    let mut sum_arr = [0.0f32; 4];
    let mut max_arr = [0.0f32; 4];
    unsafe {
        _mm_storeu_ps(sum_arr.as_mut_ptr(), v_sum);
        _mm_storeu_ps(max_arr.as_mut_ptr(), v_max);
    }
    let mut luma_sum = sum_arr[0] + sum_arr[1] + sum_arr[2] + sum_arr[3];
    let mut max_luma = max_arr[0].max(max_arr[1]).max(max_arr[2]).max(max_arr[3]);
    while i < n_px {
        let b = i * 4;
        let l = 0.2126 * f32::from(rgba[b]) + 0.7152 * f32::from(rgba[b + 1]) + 0.0722 * f32::from(rgba[b + 2]);
        luma_sum += l;
        if l > max_luma {
            max_luma = l;
        }
        i += 1;
    }
    let inv255 = 1.0 / 255.0;
    let avg_luma = ((luma_sum * inv255) / n_px as f32).clamp(0.02, 1.0);
    max_luma *= inv255;

    let mptr = rgba.as_mut_ptr();
    if light {
        let alpha = 0.38f32;
        let sat = 1.24f32;
        let v_sat = unsafe { _mm_set1_ps(sat) };
        let v_alpha = unsafe { _mm_set1_ps(alpha) };
        let v_bgr = unsafe { _mm_set1_ps(bg[0] * (1.0 - alpha)) };
        let v_bgg = unsafe { _mm_set1_ps(bg[1] * (1.0 - alpha)) };
        let v_bgb = unsafe { _mm_set1_ps(bg[2] * (1.0 - alpha)) };
        let mut j = 0usize;
        while j + 4 <= n_px {
            let b = j * 4;
            let r = unsafe { _mm_set_ps(f32::from(*mptr.add(b + 12)), f32::from(*mptr.add(b + 8)), f32::from(*mptr.add(b + 4)), f32::from(*mptr.add(b))) };
            let g = unsafe { _mm_set_ps(f32::from(*mptr.add(b + 13)), f32::from(*mptr.add(b + 9)), f32::from(*mptr.add(b + 5)), f32::from(*mptr.add(b + 1))) };
            let bl = unsafe { _mm_set_ps(f32::from(*mptr.add(b + 14)), f32::from(*mptr.add(b + 10)), f32::from(*mptr.add(b + 6)), f32::from(*mptr.add(b + 2))) };
            let grey = unsafe { _mm_add_ps(_mm_add_ps(_mm_mul_ps(wr, r), _mm_mul_ps(wg, g)), _mm_mul_ps(wb, bl)) };
            let sr = unsafe { _mm_min_ps(_mm_max_ps(_mm_add_ps(grey, _mm_mul_ps(_mm_sub_ps(r, grey), v_sat)), v_zero), v_255) };
            let sg = unsafe { _mm_min_ps(_mm_max_ps(_mm_add_ps(grey, _mm_mul_ps(_mm_sub_ps(g, grey), v_sat)), v_zero), v_255) };
            let sb = unsafe { _mm_min_ps(_mm_max_ps(_mm_add_ps(grey, _mm_mul_ps(_mm_sub_ps(bl, grey), v_sat)), v_zero), v_255) };
            let or = unsafe { _mm_cvttps_epi32(_mm_add_ps(_mm_min_ps(_mm_max_ps(_mm_add_ps(v_bgr, _mm_mul_ps(sr, v_alpha)), v_zero), v_255), v_half)) };
            let og = unsafe { _mm_cvttps_epi32(_mm_add_ps(_mm_min_ps(_mm_max_ps(_mm_add_ps(v_bgg, _mm_mul_ps(sg, v_alpha)), v_zero), v_255), v_half)) };
            let ob = unsafe { _mm_cvttps_epi32(_mm_add_ps(_mm_min_ps(_mm_max_ps(_mm_add_ps(v_bgb, _mm_mul_ps(sb, v_alpha)), v_zero), v_255), v_half)) };
            let mut rr = [0i32; 4];
            let mut gg = [0i32; 4];
            let mut bb = [0i32; 4];
            unsafe {
                _mm_storeu_si128(rr.as_mut_ptr().cast(), or);
                _mm_storeu_si128(gg.as_mut_ptr().cast(), og);
                _mm_storeu_si128(bb.as_mut_ptr().cast(), ob);
                for k in 0..4 {
                    *mptr.add(b + k * 4) = rr[k] as u8;
                    *mptr.add(b + k * 4 + 1) = gg[k] as u8;
                    *mptr.add(b + k * 4 + 2) = bb[k] as u8;
                    *mptr.add(b + k * 4 + 3) = 255;
                }
            }
            j += 4;
        }
        while j < n_px {
            let b = j * 4;
            let (r, g, bl) = (f32::from(rgba[b]), f32::from(rgba[b + 1]), f32::from(rgba[b + 2]));
            let grey = 0.2126 * r + 0.7152 * g + 0.0722 * bl;
            let src = [(grey + (r - grey) * sat).clamp(0.0, 255.0), (grey + (g - grey) * sat).clamp(0.0, 255.0), (grey + (bl - grey) * sat).clamp(0.0, 255.0)];
            for c in 0..3 {
                rgba[b + c] = (bg[c] * (1.0 - alpha) + src[c] * alpha).round().clamp(0.0, 255.0) as u8;
            }
            rgba[b + 3] = 255;
            j += 1;
        }
    } else {
        let target_luma = if avg_luma > 0.55 {
            0.18
        } else if avg_luma < 0.16 {
            0.20
        } else {
            0.22
        };
        let peak_cap = (0.52 / max_luma.max(0.05)).clamp(0.24, 1.65);
        let gain = (target_luma / avg_luma).clamp(0.18, peak_cap);
        let sat = 1.32f32;
        let floor_mix = 0.14f32;
        const KNEE: f32 = 0.26;
        const CEIL: f32 = 0.39;
        const SPAN: f32 = CEIL - KNEE;
        let v_gain = unsafe { _mm_set1_ps(gain) };
        let v_sat = unsafe { _mm_set1_ps(sat) };
        let v_inv255 = unsafe { _mm_set1_ps(inv255) };
        let v_knee = unsafe { _mm_set1_ps(KNEE) };
        let v_span = unsafe { _mm_set1_ps(SPAN) };
        let v_one = unsafe { _mm_set1_ps(1.0) };
        let v_eps = unsafe { _mm_set1_ps(1e-9) };
        let v_inv_floor = unsafe { _mm_set1_ps(1.0 - floor_mix) };
        let v_bgr = unsafe { _mm_set1_ps(bg[0] * floor_mix) };
        let v_bgg = unsafe { _mm_set1_ps(bg[1] * floor_mix) };
        let v_bgb = unsafe { _mm_set1_ps(bg[2] * floor_mix) };
        let mut j = 0usize;
        while j + 4 <= n_px {
            let b = j * 4;
            let r = unsafe { _mm_mul_ps(_mm_set_ps(f32::from(*mptr.add(b + 12)), f32::from(*mptr.add(b + 8)), f32::from(*mptr.add(b + 4)), f32::from(*mptr.add(b))), v_gain) };
            let g = unsafe { _mm_mul_ps(_mm_set_ps(f32::from(*mptr.add(b + 13)), f32::from(*mptr.add(b + 9)), f32::from(*mptr.add(b + 5)), f32::from(*mptr.add(b + 1))), v_gain) };
            let bl =
                unsafe { _mm_mul_ps(_mm_set_ps(f32::from(*mptr.add(b + 14)), f32::from(*mptr.add(b + 10)), f32::from(*mptr.add(b + 6)), f32::from(*mptr.add(b + 2))), v_gain) };
            let grey = unsafe { _mm_add_ps(_mm_add_ps(_mm_mul_ps(wr, r), _mm_mul_ps(wg, g)), _mm_mul_ps(wb, bl)) };
            let l = unsafe { _mm_max_ps(_mm_mul_ps(grey, v_inv255), v_zero) };
            let excess = unsafe { _mm_max_ps(_mm_sub_ps(l, v_knee), v_zero) };
            let roll_hi = unsafe { _mm_div_ps(_mm_add_ps(v_knee, _mm_mul_ps(v_span, _mm_div_ps(excess, _mm_add_ps(excess, v_span)))), _mm_max_ps(l, v_eps)) };
            let mask = unsafe { _mm_cmpgt_ps(l, v_knee) };
            let roll = unsafe { _mm_or_ps(_mm_and_ps(mask, roll_hi), _mm_andnot_ps(mask, v_one)) };
            let sr = unsafe { _mm_min_ps(_mm_max_ps(_mm_mul_ps(_mm_add_ps(grey, _mm_mul_ps(_mm_sub_ps(r, grey), v_sat)), roll), v_zero), v_255) };
            let sg = unsafe { _mm_min_ps(_mm_max_ps(_mm_mul_ps(_mm_add_ps(grey, _mm_mul_ps(_mm_sub_ps(g, grey), v_sat)), roll), v_zero), v_255) };
            let sb = unsafe { _mm_min_ps(_mm_max_ps(_mm_mul_ps(_mm_add_ps(grey, _mm_mul_ps(_mm_sub_ps(bl, grey), v_sat)), roll), v_zero), v_255) };
            let or = unsafe { _mm_cvttps_epi32(_mm_add_ps(_mm_min_ps(_mm_max_ps(_mm_add_ps(v_bgr, _mm_mul_ps(sr, v_inv_floor)), v_zero), v_255), v_half)) };
            let og = unsafe { _mm_cvttps_epi32(_mm_add_ps(_mm_min_ps(_mm_max_ps(_mm_add_ps(v_bgg, _mm_mul_ps(sg, v_inv_floor)), v_zero), v_255), v_half)) };
            let ob = unsafe { _mm_cvttps_epi32(_mm_add_ps(_mm_min_ps(_mm_max_ps(_mm_add_ps(v_bgb, _mm_mul_ps(sb, v_inv_floor)), v_zero), v_255), v_half)) };
            let mut rr = [0i32; 4];
            let mut gg = [0i32; 4];
            let mut bb = [0i32; 4];
            unsafe {
                _mm_storeu_si128(rr.as_mut_ptr().cast(), or);
                _mm_storeu_si128(gg.as_mut_ptr().cast(), og);
                _mm_storeu_si128(bb.as_mut_ptr().cast(), ob);
                for k in 0..4 {
                    *mptr.add(b + k * 4) = rr[k] as u8;
                    *mptr.add(b + k * 4 + 1) = gg[k] as u8;
                    *mptr.add(b + k * 4 + 2) = bb[k] as u8;
                    *mptr.add(b + k * 4 + 3) = 255;
                }
            }
            j += 4;
        }
        while j < n_px {
            let b = j * 4;
            let (r, g, bl) = (f32::from(rgba[b]) * gain, f32::from(rgba[b + 1]) * gain, f32::from(rgba[b + 2]) * gain);
            let grey = 0.2126 * r + 0.7152 * g + 0.0722 * bl;
            let l = (grey * inv255).max(0.0);
            let roll = if l > KNEE {
                let excess = l - KNEE;
                (KNEE + SPAN * (excess / (excess + SPAN))) / l
            } else {
                1.0
            };
            let sat_rgb =
                [((grey + (r - grey) * sat) * roll).clamp(0.0, 255.0), ((grey + (g - grey) * sat) * roll).clamp(0.0, 255.0), ((grey + (bl - grey) * sat) * roll).clamp(0.0, 255.0)];
            for c in 0..3 {
                let v = bg[c] * floor_mix + sat_rgb[c] * (1.0 - floor_mix);
                rgba[b + c] = v.round().clamp(0.0, 255.0) as u8;
            }
            rgba[b + 3] = 255;
            j += 1;
        }
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn soft_stage_neon(rgba: &mut [u8], canvas: [f32; 3], light: bool) {
    use core::arch::aarch64::{
        vaddq_f32, vaddvq_f32, vbslq_f32, vcgtq_f32, vcvtq_f32_u32, vcvtq_u32_f32, vdivq_f32, vdupq_n_f32, vfmaq_f32, vld1q_u32, vmaxq_f32, vmaxvq_f32, vminq_f32, vmulq_f32,
        vst1q_u32, vsubq_f32,
    };
    let n_px = rgba.len() / 4;
    if n_px == 0 {
        return;
    }
    let bg = [canvas[0] * 255.0, canvas[1] * 255.0, canvas[2] * 255.0];
    let wr = unsafe { vdupq_n_f32(0.2126) };
    let wg = unsafe { vdupq_n_f32(0.7152) };
    let wb = unsafe { vdupq_n_f32(0.0722) };
    let v_zero = unsafe { vdupq_n_f32(0.0) };
    let v_255 = unsafe { vdupq_n_f32(255.0) };
    let v_half = unsafe { vdupq_n_f32(0.5) };
    let mut v_sum = v_zero;
    let mut v_max = v_zero;
    let mut i = 0usize;
    while i + 4 <= n_px {
        let b = i * 4;
        let r_arr = [u32::from(rgba[b]), u32::from(rgba[b + 4]), u32::from(rgba[b + 8]), u32::from(rgba[b + 12])];
        let g_arr = [u32::from(rgba[b + 1]), u32::from(rgba[b + 5]), u32::from(rgba[b + 9]), u32::from(rgba[b + 13])];
        let b_arr = [u32::from(rgba[b + 2]), u32::from(rgba[b + 6]), u32::from(rgba[b + 10]), u32::from(rgba[b + 14])];
        let r = unsafe { vcvtq_f32_u32(vld1q_u32(r_arr.as_ptr())) };
        let g = unsafe { vcvtq_f32_u32(vld1q_u32(g_arr.as_ptr())) };
        let bl = unsafe { vcvtq_f32_u32(vld1q_u32(b_arr.as_ptr())) };
        let l = unsafe { vfmaq_f32(vfmaq_f32(vmulq_f32(wr, r), wg, g), wb, bl) };
        v_sum = unsafe { vaddq_f32(v_sum, l) };
        v_max = unsafe { vmaxq_f32(v_max, l) };
        i += 4;
    }
    let mut luma_sum = unsafe { vaddvq_f32(v_sum) };
    let mut max_luma = unsafe { vmaxvq_f32(v_max) };
    while i < n_px {
        let b = i * 4;
        let l = 0.2126 * f32::from(rgba[b]) + 0.7152 * f32::from(rgba[b + 1]) + 0.0722 * f32::from(rgba[b + 2]);
        luma_sum += l;
        if l > max_luma {
            max_luma = l;
        }
        i += 1;
    }
    let inv255 = 1.0 / 255.0;
    let avg_luma = ((luma_sum * inv255) / n_px as f32).clamp(0.02, 1.0);
    max_luma *= inv255;

    if light {
        let alpha = 0.38f32;
        let sat = 1.24f32;
        let v_sat = unsafe { vdupq_n_f32(sat) };
        let v_alpha = unsafe { vdupq_n_f32(alpha) };
        let v_bgr = unsafe { vdupq_n_f32(bg[0] * (1.0 - alpha)) };
        let v_bgg = unsafe { vdupq_n_f32(bg[1] * (1.0 - alpha)) };
        let v_bgb = unsafe { vdupq_n_f32(bg[2] * (1.0 - alpha)) };
        let mut j = 0usize;
        while j + 4 <= n_px {
            let b = j * 4;
            let r_arr = [u32::from(rgba[b]), u32::from(rgba[b + 4]), u32::from(rgba[b + 8]), u32::from(rgba[b + 12])];
            let g_arr = [u32::from(rgba[b + 1]), u32::from(rgba[b + 5]), u32::from(rgba[b + 9]), u32::from(rgba[b + 13])];
            let b_arr = [u32::from(rgba[b + 2]), u32::from(rgba[b + 6]), u32::from(rgba[b + 10]), u32::from(rgba[b + 14])];
            let r = unsafe { vcvtq_f32_u32(vld1q_u32(r_arr.as_ptr())) };
            let g = unsafe { vcvtq_f32_u32(vld1q_u32(g_arr.as_ptr())) };
            let bl = unsafe { vcvtq_f32_u32(vld1q_u32(b_arr.as_ptr())) };
            let grey = unsafe { vfmaq_f32(vfmaq_f32(vmulq_f32(wr, r), wg, g), wb, bl) };
            let sr = unsafe { vminq_f32(vmaxq_f32(vfmaq_f32(grey, vsubq_f32(r, grey), v_sat), v_zero), v_255) };
            let sg = unsafe { vminq_f32(vmaxq_f32(vfmaq_f32(grey, vsubq_f32(g, grey), v_sat), v_zero), v_255) };
            let sb = unsafe { vminq_f32(vmaxq_f32(vfmaq_f32(grey, vsubq_f32(bl, grey), v_sat), v_zero), v_255) };
            let or = unsafe { vcvtq_u32_f32(vaddq_f32(vminq_f32(vmaxq_f32(vfmaq_f32(v_bgr, sr, v_alpha), v_zero), v_255), v_half)) };
            let og = unsafe { vcvtq_u32_f32(vaddq_f32(vminq_f32(vmaxq_f32(vfmaq_f32(v_bgg, sg, v_alpha), v_zero), v_255), v_half)) };
            let ob = unsafe { vcvtq_u32_f32(vaddq_f32(vminq_f32(vmaxq_f32(vfmaq_f32(v_bgb, sb, v_alpha), v_zero), v_255), v_half)) };
            let mut rr = [0u32; 4];
            let mut gg = [0u32; 4];
            let mut bb = [0u32; 4];
            unsafe {
                vst1q_u32(rr.as_mut_ptr(), or);
                vst1q_u32(gg.as_mut_ptr(), og);
                vst1q_u32(bb.as_mut_ptr(), ob);
            }
            for k in 0..4 {
                rgba[b + k * 4] = rr[k] as u8;
                rgba[b + k * 4 + 1] = gg[k] as u8;
                rgba[b + k * 4 + 2] = bb[k] as u8;
                rgba[b + k * 4 + 3] = 255;
            }
            j += 4;
        }
        while j < n_px {
            let b = j * 4;
            let (r, g, bl) = (f32::from(rgba[b]), f32::from(rgba[b + 1]), f32::from(rgba[b + 2]));
            let grey = 0.2126 * r + 0.7152 * g + 0.0722 * bl;
            let src = [(grey + (r - grey) * sat).clamp(0.0, 255.0), (grey + (g - grey) * sat).clamp(0.0, 255.0), (grey + (bl - grey) * sat).clamp(0.0, 255.0)];
            for c in 0..3 {
                rgba[b + c] = (bg[c] * (1.0 - alpha) + src[c] * alpha).round().clamp(0.0, 255.0) as u8;
            }
            rgba[b + 3] = 255;
            j += 1;
        }
    } else {
        let target_luma = if avg_luma > 0.55 {
            0.18
        } else if avg_luma < 0.16 {
            0.20
        } else {
            0.22
        };
        let peak_cap = (0.52 / max_luma.max(0.05)).clamp(0.24, 1.65);
        let gain = (target_luma / avg_luma).clamp(0.18, peak_cap);
        let sat = 1.32f32;
        let floor_mix = 0.14f32;
        const KNEE: f32 = 0.26;
        const CEIL: f32 = 0.39;
        const SPAN: f32 = CEIL - KNEE;
        let v_gain = unsafe { vdupq_n_f32(gain) };
        let v_sat = unsafe { vdupq_n_f32(sat) };
        let v_inv255 = unsafe { vdupq_n_f32(inv255) };
        let v_knee = unsafe { vdupq_n_f32(KNEE) };
        let v_span = unsafe { vdupq_n_f32(SPAN) };
        let v_one = unsafe { vdupq_n_f32(1.0) };
        let v_eps = unsafe { vdupq_n_f32(1e-9) };
        let v_inv_floor = unsafe { vdupq_n_f32(1.0 - floor_mix) };
        let v_bgr = unsafe { vdupq_n_f32(bg[0] * floor_mix) };
        let v_bgg = unsafe { vdupq_n_f32(bg[1] * floor_mix) };
        let v_bgb = unsafe { vdupq_n_f32(bg[2] * floor_mix) };
        let mut j = 0usize;
        while j + 4 <= n_px {
            let b = j * 4;
            let r_arr = [u32::from(rgba[b]), u32::from(rgba[b + 4]), u32::from(rgba[b + 8]), u32::from(rgba[b + 12])];
            let g_arr = [u32::from(rgba[b + 1]), u32::from(rgba[b + 5]), u32::from(rgba[b + 9]), u32::from(rgba[b + 13])];
            let b_arr = [u32::from(rgba[b + 2]), u32::from(rgba[b + 6]), u32::from(rgba[b + 10]), u32::from(rgba[b + 14])];
            let r = unsafe { vmulq_f32(vcvtq_f32_u32(vld1q_u32(r_arr.as_ptr())), v_gain) };
            let g = unsafe { vmulq_f32(vcvtq_f32_u32(vld1q_u32(g_arr.as_ptr())), v_gain) };
            let bl = unsafe { vmulq_f32(vcvtq_f32_u32(vld1q_u32(b_arr.as_ptr())), v_gain) };
            let grey = unsafe { vfmaq_f32(vfmaq_f32(vmulq_f32(wr, r), wg, g), wb, bl) };
            let l = unsafe { vmaxq_f32(vmulq_f32(grey, v_inv255), v_zero) };
            let excess = unsafe { vmaxq_f32(vsubq_f32(l, v_knee), v_zero) };
            let roll_hi = unsafe { vdivq_f32(vfmaq_f32(v_knee, v_span, vdivq_f32(excess, vaddq_f32(excess, v_span))), vmaxq_f32(l, v_eps)) };
            let roll = unsafe { vbslq_f32(vcgtq_f32(l, v_knee), roll_hi, v_one) };
            let sr = unsafe { vminq_f32(vmaxq_f32(vmulq_f32(vfmaq_f32(grey, vsubq_f32(r, grey), v_sat), roll), v_zero), v_255) };
            let sg = unsafe { vminq_f32(vmaxq_f32(vmulq_f32(vfmaq_f32(grey, vsubq_f32(g, grey), v_sat), roll), v_zero), v_255) };
            let sb = unsafe { vminq_f32(vmaxq_f32(vmulq_f32(vfmaq_f32(grey, vsubq_f32(bl, grey), v_sat), roll), v_zero), v_255) };
            let or = unsafe { vcvtq_u32_f32(vaddq_f32(vminq_f32(vmaxq_f32(vfmaq_f32(v_bgr, sr, v_inv_floor), v_zero), v_255), v_half)) };
            let og = unsafe { vcvtq_u32_f32(vaddq_f32(vminq_f32(vmaxq_f32(vfmaq_f32(v_bgg, sg, v_inv_floor), v_zero), v_255), v_half)) };
            let ob = unsafe { vcvtq_u32_f32(vaddq_f32(vminq_f32(vmaxq_f32(vfmaq_f32(v_bgb, sb, v_inv_floor), v_zero), v_255), v_half)) };
            let mut rr = [0u32; 4];
            let mut gg = [0u32; 4];
            let mut bb = [0u32; 4];
            unsafe {
                vst1q_u32(rr.as_mut_ptr(), or);
                vst1q_u32(gg.as_mut_ptr(), og);
                vst1q_u32(bb.as_mut_ptr(), ob);
            }
            for k in 0..4 {
                rgba[b + k * 4] = rr[k] as u8;
                rgba[b + k * 4 + 1] = gg[k] as u8;
                rgba[b + k * 4 + 2] = bb[k] as u8;
                rgba[b + k * 4 + 3] = 255;
            }
            j += 4;
        }
        while j < n_px {
            let b = j * 4;
            let (r, g, bl) = (f32::from(rgba[b]) * gain, f32::from(rgba[b + 1]) * gain, f32::from(rgba[b + 2]) * gain);
            let grey = 0.2126 * r + 0.7152 * g + 0.0722 * bl;
            let l = (grey * inv255).max(0.0);
            let roll = if l > KNEE {
                let excess = l - KNEE;
                (KNEE + SPAN * (excess / (excess + SPAN))) / l
            } else {
                1.0
            };
            let sat_rgb =
                [((grey + (r - grey) * sat) * roll).clamp(0.0, 255.0), ((grey + (g - grey) * sat) * roll).clamp(0.0, 255.0), ((grey + (bl - grey) * sat) * roll).clamp(0.0, 255.0)];
            for c in 0..3 {
                let v = bg[c] * floor_mix + sat_rgb[c] * (1.0 - floor_mix);
                rgba[b + c] = v.round().clamp(0.0, 255.0) as u8;
            }
            rgba[b + 3] = 255;
            j += 1;
        }
    }
}

pub(crate) fn soft_stage_rgba(rgba: &mut [u8], canvas: [f32; 3], light: bool) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: the SIMD loop only reads and writes complete RGBA groups inside rgba.
    unsafe {
        soft_stage_sse2(rgba, canvas, light);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: the SIMD loop only reads and writes complete RGBA groups inside rgba.
    unsafe {
        soft_stage_neon(rgba, canvas, light);
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let bg = [canvas[0] * 255.0, canvas[1] * 255.0, canvas[2] * 255.0];
        let mut luma_sum = 0.0f32;
        let mut max_luma = 0.0f32;
        let px_count = (rgba.len() / 4).max(1) as f32;
        for chunk in rgba.as_chunks::<4>().0 {
            let l = (0.2126 * f32::from(chunk[0]) + 0.7152 * f32::from(chunk[1]) + 0.0722 * f32::from(chunk[2])) / 255.0;
            luma_sum += l;
            if l > max_luma {
                max_luma = l;
            }
        }
        let avg_luma = (luma_sum / px_count).clamp(0.02, 1.0);
        if light {
            let alpha = 0.38f32;
            let sat = 1.24f32;
            for chunk in rgba.as_chunks_mut::<4>().0 {
                let (r, g, b) = (f32::from(chunk[0]), f32::from(chunk[1]), f32::from(chunk[2]));
                let grey = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let src = [(grey + (r - grey) * sat).clamp(0.0, 255.0), (grey + (g - grey) * sat).clamp(0.0, 255.0), (grey + (b - grey) * sat).clamp(0.0, 255.0)];
                for c in 0..3 {
                    chunk[c] = (bg[c] * (1.0 - alpha) + src[c] * alpha).round().clamp(0.0, 255.0) as u8;
                }
                chunk[3] = 255;
            }
        } else {
            let target_luma = if avg_luma > 0.55 {
                0.18
            } else if avg_luma < 0.16 {
                0.20
            } else {
                0.22
            };
            let peak_cap = (0.52 / max_luma.max(0.05)).clamp(0.24, 1.65);
            let gain = (target_luma / avg_luma).clamp(0.18, peak_cap);
            let sat = 1.32f32;
            let floor_mix = 0.14f32;
            const KNEE: f32 = 0.26;
            const CEIL: f32 = 0.39;
            for chunk in rgba.as_chunks_mut::<4>().0 {
                let (r, g, b) = (f32::from(chunk[0]) * gain, f32::from(chunk[1]) * gain, f32::from(chunk[2]) * gain);
                let grey = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let l = (grey / 255.0).max(0.0);
                let roll = if l > KNEE {
                    let excess = l - KNEE;
                    let span = CEIL - KNEE;
                    (KNEE + span * (excess / (excess + span))) / l
                } else {
                    1.0
                };
                let sat_rgb = [
                    ((grey + (r - grey) * sat) * roll).clamp(0.0, 255.0),
                    ((grey + (g - grey) * sat) * roll).clamp(0.0, 255.0),
                    ((grey + (b - grey) * sat) * roll).clamp(0.0, 255.0),
                ];
                for c in 0..3 {
                    let v = bg[c] * floor_mix + sat_rgb[c] * (1.0 - floor_mix);
                    chunk[c] = v.round().clamp(0.0, 255.0) as u8;
                }
                chunk[3] = 255;
            }
        }
    }
}

pub(crate) fn pack_f32_to_f16(src: &[f32], dst: &mut [u16]) {
    let n = src.len().min(dst.len());
    if n == 0 {
        return;
    }
    #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
    // SAFETY: n is bounded by both src.len() and dst.len().
    unsafe {
        glint_zero_f32_to_f16(src.as_ptr(), dst.as_mut_ptr(), n);
    }
    #[cfg(not(all(target_arch = "x86_64", any(unix, windows))))]
    for i in 0..n {
        let b = src[i].to_bits();
        let sign = ((b >> 16) & 0x8000) as u16;
        let e = ((b >> 23) & 0xff) as i32 - 112;
        dst[i] = if e <= 0 {
            sign
        } else if e >= 31 {
            sign | 0x7c00
        } else {
            sign | ((e as u16) << 10) | (((b & 0x7f_ffff) >> 13) as u16)
        };
    }
}
