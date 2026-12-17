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
    var o: FOut;
    o.pos = vec4<f32>(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
    return o;
}

@fragment
fn fs_down0(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let lim = vec2<f32>(textureDimensions(src, 0));
    let k = lim / max(u.view.xy, vec2<f32>(1.0));
    let at = floor((u.region.xy + floor(frag.xy) * 2.0) * k);
    let inv = 1.0 / lim;
    let lo = 0.5 * inv;
    let hi = (lim - 0.5) * inv;
    let u0 = clamp((at + vec2<f32>(0.25, 0.25)) * inv, lo, hi);
    let u1 = clamp((at + vec2<f32>(1.75, 0.25)) * inv, lo, hi);
    let u2 = clamp((at + vec2<f32>(0.25, 1.75)) * inv, lo, hi);
    let u3 = clamp((at + vec2<f32>(1.75, 1.75)) * inv, lo, hi);
    var c = (
        textureSampleLevel(src, smp, u0, 0.0)
        + textureSampleLevel(src, smp, u1, 0.0)
        + textureSampleLevel(src, smp, u2, 0.0)
        + textureSampleLevel(src, smp, u3, 0.0)
    ) * 0.25;
    c.a = 1.0;
    return c;
}
