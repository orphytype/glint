fn sh_h(seed: f32, i: f32) -> f32 {
    return hash21(vec2<f32>(seed * 0.731 + i * 1.37, i * 7.13 + seed * 0.117));
}

fn sh_rot(q: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c * q.x + s * q.y, -s * q.x + c * q.y);
}

fn sh_hsl(h: f32, s: f32, l: f32) -> vec3<f32> {
    let k = (vec3<f32>(0.0, 8.0, 4.0) + fract(h * (1.0 / 360.0)) * 12.0) % vec3<f32>(12.0);
    let a = s * min(l, 1.0 - l);
    return vec3<f32>(l) - a * clamp(min(k - 3.0, 9.0 - k), vec3<f32>(-1.0), vec3<f32>(1.0));
}

fn sh_smin(a: f32, b: f32, k: f32) -> f32 {
    let inv_k = 1.0 / max(k, 1e-5);
    let h = clamp(0.5 + 0.5 * (b - a) * inv_k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

fn sh_ell(p: vec2<f32>, r: vec2<f32>) -> f32 {
    let sr = max(r, vec2<f32>(1e-4));
    return (length(p / sr) - 1.0) * min(sr.x, sr.y);
}

fn sh_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

fn lq_edge(a: f32, seed: f32, t: f32, amp: f32) -> f32 {
    let w = 0.045 * sin(3.0 * a + t * 0.42 + seed)
        + 0.030 * sin(5.0 * a - t * 0.31 + seed * 1.7)
        + 0.018 * sin(7.0 * a + t * 0.55 + seed * 2.3);
    return 1.0 + amp * w;
}

fn sd_box_r(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let cr = clamp(r, 0.0, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(cr);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - cr;
}

fn sd_box_r_grad(p: vec2<f32>, b: vec2<f32>, radii: vec4<f32>) -> vec3<f32> {
    let use_neg = min(min(radii.x, radii.y), min(radii.z, radii.w)) < 0.0;
    if (use_neg) {
        let d = sd_rounded(p, b, radii);
        let e = 1.0;
        let gx = sd_rounded(p + vec2<f32>(e, 0.0), b, radii) - sd_rounded(p - vec2<f32>(e, 0.0), b, radii);
        let gy = sd_rounded(p + vec2<f32>(0.0, e), b, radii) - sd_rounded(p - vec2<f32>(0.0, e), b, radii);
        return vec3<f32>(d, gx * 0.5, gy * 0.5);
    }
    let rx = select(select(radii.z, radii.y, p.y < 0.0), select(radii.w, radii.x, p.y < 0.0), p.x < 0.0);
    let r = clamp(rx, 0.0, min(b.x, b.y));
    let s = vec2<f32>(select(1.0, -1.0, p.x < 0.0), select(1.0, -1.0, p.y < 0.0));
    let q = abs(p) - b + vec2<f32>(r);
    let outside = max(q, vec2<f32>(0.0));
    let out_len = length(outside);
    let d = out_len + min(max(q.x, q.y), 0.0) - r;
    var g = vec2<f32>(0.0);
    if (out_len > 1e-4) {
        g = outside / out_len;
    } else if (q.x > q.y) {
        g = vec2<f32>(1.0, 0.0);
    } else {
        g = vec2<f32>(0.0, 1.0);
    }
    return vec3<f32>(d, g.x * s.x, g.y * s.y);
}
