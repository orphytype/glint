#[cfg(all(target_arch = "x86_64", any(unix, windows)))]
include!(concat!(env!("OUT_DIR"), "/zerolang_core_asm.rs"));

#[cfg(all(target_arch = "x86_64", any(unix, windows)))]
unsafe extern "C" {
    fn glint_zero_kmeans_assign_sse2(points: *const [f32; 4], n: usize, centres: *const [f32; 4], k: usize, out_idx: *mut u32);
    fn glint_zero_eq_biquad_stereo_sse2(lr: *mut [f64; 2], preamp: *const f64, coefs: *const [f64; 5], state: *mut [f64; 4], active: usize);
    fn glint_zero_stereo_sum_sq_f32_sse2(src: *const f32, frames: usize, out_sum: *mut f64);
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn kmeans_assign_neon(points: &[[f32; 4]], centres: &[[f32; 4]], out_idx: &mut [u32]) {
    use core::arch::aarch64::{vaddvq_f32, vld1q_f32, vmulq_f32, vsubq_f32};
    for (i, p) in points.iter().enumerate() {
        let vp = unsafe { vld1q_f32(p.as_ptr()) };
        let d0 = unsafe { vsubq_f32(vld1q_f32(centres[0].as_ptr()), vp) };
        let mut best_d = unsafe { vaddvq_f32(vmulq_f32(d0, d0)) };
        let mut best_j = 0u32;
        for (j, c) in centres.iter().enumerate().skip(1) {
            let dc = unsafe { vsubq_f32(vld1q_f32(c.as_ptr()), vp) };
            let dist = unsafe { vaddvq_f32(vmulq_f32(dc, dc)) };
            if dist < best_d {
                best_d = dist;
                best_j = j as u32;
            }
        }
        out_idx[i] = best_j;
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn eq_biquad_stereo_neon(lr: &mut [f64; 2], preamp: f64, coefs: &[[f64; 5]], state: &mut [[f64; 4]]) {
    use core::arch::aarch64::{vaddq_f64, vdupq_n_f64, vld1q_f64, vmulq_f64, vst1q_f64, vsubq_f64};
    let mut y = unsafe { vmulq_f64(vld1q_f64(lr.as_ptr()), vdupq_n_f64(preamp)) };
    for (c, z) in coefs.iter().zip(state.iter_mut()) {
        let z0 = unsafe { vld1q_f64(z.as_ptr()) };
        let z1 = unsafe { vld1q_f64(z.as_ptr().add(2)) };
        let out = unsafe { vaddq_f64(vmulq_f64(vdupq_n_f64(c[0]), y), z0) };
        let nz0 = unsafe { vaddq_f64(vsubq_f64(vmulq_f64(vdupq_n_f64(c[1]), y), vmulq_f64(vdupq_n_f64(c[3]), out)), z1) };
        let nz1 = unsafe { vsubq_f64(vmulq_f64(vdupq_n_f64(c[2]), y), vmulq_f64(vdupq_n_f64(c[4]), out)) };
        unsafe {
            vst1q_f64(z.as_mut_ptr(), nz0);
            vst1q_f64(z.as_mut_ptr().add(2), nz1);
        }
        y = out;
    }
    unsafe { vst1q_f64(lr.as_mut_ptr(), y) };
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn stereo_sum_sq_f32_neon(src: &[f32], frames: usize) -> f64 {
    use core::arch::aarch64::{vaddq_f32, vaddq_f64, vaddvq_f64, vcvt_f64_f32, vdupq_n_f32, vdupq_n_f64, vget_high_f32, vget_low_f32, vld2q_f32, vmulq_f32};
    let half = unsafe { vdupq_n_f32(0.5) };
    let mut acc = unsafe { vdupq_n_f64(0.0) };
    let mut i = 0usize;
    while i + 4 <= frames {
        let pair = unsafe { vld2q_f32(src.as_ptr().add(i * 2)) };
        let m = unsafe { vmulq_f32(vaddq_f32(pair.0, pair.1), half) };
        let sq = unsafe { vmulq_f32(m, m) };
        acc = unsafe { vaddq_f64(acc, vcvt_f64_f32(vget_low_f32(sq))) };
        acc = unsafe { vaddq_f64(acc, vcvt_f64_f32(vget_high_f32(sq))) };
        i += 4;
    }
    let mut sum = unsafe { vaddvq_f64(acc) };
    while i < frames {
        let m = (src[i * 2] + src[i * 2 + 1]) * 0.5;
        sum += f64::from(m * m);
        i += 1;
    }
    sum
}

pub(crate) fn kmeans_assign(points: &[[f32; 4]], centres: &[[f32; 4]], out_idx: &mut [u32]) {
    let n = points.len().min(out_idx.len());
    let k = centres.len();
    if n == 0 || k == 0 {
        return;
    }
    if k == 1 {
        out_idx[..n].fill(0);
        return;
    }
    #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
    // SAFETY: points has at least n entries, out_idx has at least n entries, and centres has k entries.
    unsafe {
        glint_zero_kmeans_assign_sse2(points.as_ptr(), n, centres.as_ptr(), k, out_idx.as_mut_ptr());
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: points and out_idx have at least n entries and centres has k entries.
    unsafe {
        kmeans_assign_neon(&points[..n], centres, &mut out_idx[..n]);
    }
    #[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
    for (i, p) in points[..n].iter().enumerate() {
        let mut best_j = 0u32;
        let d0 = p[0] - centres[0][0];
        let d1 = p[1] - centres[0][1];
        let d2 = p[2] - centres[0][2];
        let mut best_d = d0 * d0 + d1 * d1 + d2 * d2;
        for (j, c) in centres.iter().enumerate().skip(1) {
            let e0 = p[0] - c[0];
            let e1 = p[1] - c[1];
            let e2 = p[2] - c[2];
            let d = e0 * e0 + e1 * e1 + e2 * e2;
            if d < best_d {
                best_d = d;
                best_j = j as u32;
            }
        }
        out_idx[i] = best_j;
    }
}

#[inline]
pub(crate) fn eq_biquad_stereo(lr: &mut [f64; 2], preamp: f64, coefs: &[[f64; 5]], state: &mut [[f64; 4]], active: usize) {
    let n = active.min(coefs.len()).min(state.len());
    if n == 0 {
        lr[0] *= preamp;
        lr[1] *= preamp;
        return;
    }
    #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
    // SAFETY: lr is two f64 values, coefs and state have at least n entries, and preamp is a valid reference.
    unsafe {
        glint_zero_eq_biquad_stereo_sse2(lr as *mut [f64; 2], &preamp as *const f64, coefs.as_ptr(), state.as_mut_ptr(), n);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: lr is two f64 values and coefs and state have at least n entries.
    unsafe {
        eq_biquad_stereo_neon(lr, preamp, &coefs[..n], &mut state[..n]);
    }
    #[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
    {
        let mut y0 = lr[0] * preamp;
        let mut y1 = lr[1] * preamp;
        for (c, z) in coefs[..n].iter().zip(state[..n].iter_mut()) {
            let o0 = c[0] * y0 + z[0];
            let o1 = c[0] * y1 + z[1];
            z[0] = c[1] * y0 - c[3] * o0 + z[2];
            z[1] = c[1] * y1 - c[3] * o1 + z[3];
            z[2] = c[2] * y0 - c[4] * o0;
            z[3] = c[2] * y1 - c[4] * o1;
            y0 = o0;
            y1 = o1;
        }
        lr[0] = y0;
        lr[1] = y1;
    }
}

#[inline]
pub(crate) fn stereo_sum_sq_f32(src: &[f32], frames: usize) -> f64 {
    let n = frames.min(src.len() / 2);
    if n == 0 {
        return 0.0;
    }
    #[cfg(all(target_arch = "x86_64", any(unix, windows)))]
    {
        let mut sum = 0.0f64;
        // SAFETY: n is bounded by src.len() / 2 and sum is a valid out-pointer.
        unsafe {
            glint_zero_stereo_sum_sq_f32_sse2(src.as_ptr(), n, &mut sum as *mut f64);
        }
        sum
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: n is bounded by src.len() / 2.
    unsafe {
        stereo_sum_sq_f32_neon(src, n)
    }
    #[cfg(not(any(all(target_arch = "x86_64", any(unix, windows)), target_arch = "aarch64")))]
    {
        let mut sum = 0.0f64;
        for pair in src[..n * 2].chunks_exact(2) {
            let m = (pair[0] + pair[1]) * 0.5;
            sum += f64::from(m * m);
        }
        sum
    }
}
