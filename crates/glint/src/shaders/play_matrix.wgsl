@fragment
fn fs_morph(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = frag.xy;
    let size = max(min(u.rect.z, u.rect.w), 1.0);
    let c = u.rect.xy + u.rect.zw * 0.5;
    let run = clamp(u.p0.z, 0.0, 1.0);
    let live = clamp(u.p0.w, 0.0, 1.0);
    let t = u.p0.x;
    let lv = u.p1.xyz;
    let beat = clamp(u.p1.w, 0.0, 1.0);
    let energy = clamp((lv.x + lv.y + lv.z) * 0.34 + beat * 0.18, 0.0, 1.0);

    let bar_w = size * 0.135;
    let half_w = bar_w * 0.5;
    let pitch = size * 0.228;
    let max_h = size * 0.78;
    let base_y = c.y + max_h * 0.5;

    let freqs = array<f32, 4>(5.4, 7.1, 6.2, 8.3);
    let phases = array<f32, 4>(0.2, 2.1, 4.3, 1.1);
    let rests = array<f32, 4>(0.28, 0.54, 0.38, 0.24);
    let bands = array<f32, 4>(
        lv.x * 0.85 + beat * 0.25,
        lv.y * 0.80 + lv.x * 0.20,
        lv.y * 0.45 + lv.z * 0.55,
        lv.z * 0.85 + beat * 0.20,
    );

    var cov = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let fi = f32(i);
        let x = c.x + (fi - 1.5) * pitch;

        let w1 = 0.5 + 0.5 * sin(t * freqs[i] + phases[i]);
        let w2 = 0.5 + 0.5 * sin(t * (freqs[i] * 0.57) - phases[i] * 1.4 + fi);
        let motion = w1 * 0.68 + w2 * 0.32;
        let react = mix(0.0, clamp(bands[i] * 0.55 + energy * 0.25, 0.0, 0.65), live);
        let active_h = clamp(0.24 + motion * 0.56 + react * (0.45 + 0.55 * w1), 0.22, 1.0);
        let h_frac = mix(rests[i], active_h, run);

        let bar_h = max(bar_w, max_h * h_frac);
        let half_h = bar_h * 0.5;
        let center = vec2<f32>(x, base_y - half_h);

        let d = sd_box_r(p - center, vec2<f32>(half_w, half_h), half_w);
        let shape_a = clamp(0.55 - d, 0.0, 1.0);
        let halo = exp(-max(d, 0.0) / max(size * 0.12, 1.0)) * 0.16 * h_frac * run;
        let alpha = mix(0.72, 0.86 + 0.14 * h_frac, run);
        cov = max(cov, max(shape_a * alpha, halo));
    }

    cov = cov * rect_clip(p);
    if (cov <= 0.001) {
        discard;
    }
    return out_px(work(u.tint.rgb), cov);
}
