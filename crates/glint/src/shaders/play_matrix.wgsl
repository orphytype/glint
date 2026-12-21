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
    let energy = clamp((lv.x + lv.y + lv.z) * 0.34 + beat * 0.16, 0.0, 1.0);
    let band = vec4<f32>(lv.x, lv.y, lv.z, (lv.x + lv.z) * 0.5);

    let pitch = size * 0.35;
    let offs = array<vec2<f32>, 4>(
        vec2<f32>(-0.5, -0.5),
        vec2<f32>(0.5, -0.5),
        vec2<f32>(0.5, 0.5),
        vec2<f32>(-0.5, 0.5),
    );

    var cov = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let fi = f32(i);
        let phase = fract(t * 0.56 - fi * 0.25);
        let wave = pow(0.5 + 0.5 * cos(phase * 6.2831853), 1.65);
        let lift = mix(0.0, (0.16 * energy + 0.14 * band[i]) * (0.45 + 0.55 * wave), live);
        let level = clamp(wave * (0.82 + 0.18 * energy) + lift, 0.0, 1.0);

        let half_s = mix(size * 0.108, mix(size * 0.104, size * 0.126, level), run);
        let d = sd_box_r(p - (c + offs[i] * pitch), vec2<f32>(half_s), half_s * 0.48);
        let shape_a = clamp(0.55 - d, 0.0, 1.0);
        let halo = exp(-max(d, 0.0) / max(size * 0.11, 1.0)) * 0.24 * level * run;
        let dot_a = mix(0.68, mix(0.24, 1.0, level), run);
        cov = max(cov, max(shape_a * dot_a, halo));
    }

    cov = cov * rect_clip(p);
    if (cov <= 0.001) {
        discard;
    }
    return out_px(work(u.tint.rgb), cov);
}
