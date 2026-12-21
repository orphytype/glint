struct U {
    rect: vec4<f32>,
    bounds: vec4<f32>,
    clip: vec4<f32>,
    fade: vec4<u32>,
    radii: vec4<f32>,
    region: vec4<f32>,
    view: vec4<f32>,
    misc: vec4<f32>,
    p0: vec4<f32>,
    p1: vec4<f32>,
    p2: vec4<f32>,
    p3: vec4<f32>,
    tint: vec4<f32>,
    ink: vec4<f32>,
    p4: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: U;
@group(1) @binding(0) var src: texture_2d<f32>;
@group(1) @binding(1) var smp: sampler;

struct FOut {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> FOut {
    let c = vec2<f32>(f32(vi & 1u), f32(vi >> 1u));
    var out: FOut;
    out.pos = vec4<f32>(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
    return out;
}

@fragment
fn fs_down(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = max(vec2<f32>(textureDimensions(src, 0)), vec2<f32>(1.0));
    let inv = 1.0 / dims;
    let lo = 0.5 * inv;
    let hi = 1.0 - lo;
    let uv = clamp(frag.xy * 2.0 * inv, lo, hi);
    let hp = 1.5 * inv;

    let c = textureSampleLevel(src, smp, uv, 0.0).rgb * 0.5
        + textureSampleLevel(src, smp, clamp(uv + vec2<f32>(-hp.x, -hp.y), lo, hi), 0.0).rgb * 0.125
        + textureSampleLevel(src, smp, clamp(uv + vec2<f32>(hp.x, -hp.y), lo, hi), 0.0).rgb * 0.125
        + textureSampleLevel(src, smp, clamp(uv + vec2<f32>(-hp.x, hp.y), lo, hi), 0.0).rgb * 0.125
        + textureSampleLevel(src, smp, clamp(uv + vec2<f32>(hp.x, hp.y), lo, hi), 0.0).rgb * 0.125;
    return vec4<f32>(c, 1.0);
}
