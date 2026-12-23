@fragment
fn fs_stage(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = frag.xy;
    let come = clamp(u.p0.x, 0.0, 1.0);
    let clip = rect_clip(p) * come;
    if (clip <= 0.001) {
        discard;
    }

    let light = u.view.w > 0.5;
    let size = max(u.rect.zw, vec2<f32>(1.0));
    let peak = u.rect.xy + u.p0.zw * size;
    let r = length(p - peak);
    let reach = max(length(size), 1.0);
    let near = 1.0 - smoothstep(0.0, 0.80 * reach, r);

    let deep = u.region.rgb;
    let mid = u.p4.rgb;
    let hi = u.tint.rgb;
    let ground = mix(mix(deep, mid, near * 0.72), hi, near * near * 0.35);

    var col: vec3<f32>;
    if (light) {
        col = mix(u.ink.rgb, ground, 0.24);
    } else {
        col = mix(u.ink.rgb, ground * (0.30 + 0.12 * near), 0.94);
    }

    let out_col = work(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0))) + (ign(p) - 0.5) * (1.8 / 255.0);
    return out_px(out_col, clip);
}
