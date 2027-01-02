@fragment
fn fs_blit(in: VOut) -> @location(0) vec4<f32> {
    let p = in.pos.xy;
    let clip = rect_clip(p);
    if (clip <= 0.001) {
        discard;
    }
    let uv = p / max(u.view.xy, vec2<f32>(1.0));
    let c = textureSampleLevel(pyr, smp, uv, 0.0);
    if (c.a <= 0.001) {
        discard;
    }
    return c * clip;
}
