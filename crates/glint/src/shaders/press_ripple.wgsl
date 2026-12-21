@fragment
fn fs_ripple(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let half = u.rect.zw * 0.5;
    let q = p - (u.rect.xy + half);
    let sd = sd_rounded(q, half, u.radii);
    let cov = clamp(0.5 - sd, 0.0, 1.0) * rect_clip(p);
    if (cov <= 0.001) {
        discard;
    }

    let age = max(u.p0.z, 0.0);
    let dur = max(u.p0.w, 0.05);
    let prog = clamp(age / dur, 0.0, 1.0);
    if (prog >= 1.0) {
        discard;
    }

    let origin = u.rect.xy + u.p0.xy;
    let d_px = length(p - origin);
    let min_side = max(min(u.rect.z, u.rect.w), 8.0 * k);
    let diag = max(length(u.rect.zw), min_side);

    let spread = 1.0 - exp(-age * 7.2);
    let sigma = mix(min_side * 0.24, diag * 1.08, spread);
    let env = smoothstep(0.0, 0.05, age) * exp(-max(age - 0.04, 0.0) * 5.0) * (1.0 - smoothstep(0.70, 1.0, prog));

    let n = d_px / max(sigma, 1.0);
    let n2 = n * n;
    let core = exp(-n2 * 1.45);
    let tail = exp(-n2 * 0.38) * 0.34;
    let wash = spread * 0.22;
    let rim = (1.0 - smoothstep(0.0, 1.6 * k, max(-sd, 0.0))) * (0.25 + 0.75 * core) * 0.55;

    let intensity = clamp((core * 0.85 + tail + wash + rim) * env * u.tint.a, 0.0, 0.65);
    return out_px(work(u.tint.rgb), cov * intensity);
}
