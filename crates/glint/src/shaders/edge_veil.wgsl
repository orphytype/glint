fn veil_mask(dist: f32, span: f32) -> f32 {
    if (span <= 0.0) {
        return 0.0;
    }
    return smoother(1.0 - dist / span);
}

@fragment
fn fs_veil(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = frag.xy;
    let top = u.p0.x;
    let bottom = u.p0.y;
    var m = max(veil_mask(p.y - u.rect.y, top), veil_mask(u.rect.y + u.rect.w - p.y, bottom));
    if (top < 0.0) {
        m = clamp(-top, 0.0, 1.0);
    }
    let a = m * rect_clip(p);
    if (a <= 0.001) {
        discard;
    }
    let sigma = u.p0.z * m;
    var col = soften_fast(bd, pyr, p, sigma);
    let fade = u.p0.w * m * m * m;
    col = mix(col, work(u.tint.rgb), fade);
    col = col + (ign(p) - 0.5) * (1.1 / 255.0);
    return out_px(col, a);
}
