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
fn fs_down0(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = max(vec2<f32>(textureDimensions(src, 0)), vec2<f32>(1.0));
    let scale = dims / max(u.view.xy, vec2<f32>(1.0));
    let step = max(u.p3.w, 2.0);
    let base = (u.region.xy + floor(frag.xy) * step) * scale;
    let inv = 1.0 / dims;
    let lo = 0.5 * inv;
    let hi = 1.0 - lo;
    if (step <= 2.01 && abs(scale.x - 1.0) < 0.01 && abs(scale.y - 1.0) < 0.01) {
        let col = textureSampleLevel(src, smp, clamp((base + vec2<f32>(1.0, 1.0)) * inv, lo, hi), 0.0).rgb;
        return vec4<f32>(col, 1.0);
    }
    let o0 = step * 0.25 * scale;
    let o1 = step * 0.75 * scale;

    let c0 = textureSampleLevel(src, smp, clamp((base + vec2<f32>(o0.x, o0.y)) * inv, lo, hi), 0.0).rgb;
    let c1 = textureSampleLevel(src, smp, clamp((base + vec2<f32>(o1.x, o0.y)) * inv, lo, hi), 0.0).rgb;
    let c2 = textureSampleLevel(src, smp, clamp((base + vec2<f32>(o0.x, o1.y)) * inv, lo, hi), 0.0).rgb;
    let c3 = textureSampleLevel(src, smp, clamp((base + vec2<f32>(o1.x, o1.y)) * inv, lo, hi), 0.0).rgb;
    let col = (c0 + c1 + c2 + c3) * 0.25;
    return vec4<f32>(col, 1.0);
}
