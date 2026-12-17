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

fn tent(at: vec2<i32>, lim: vec2<i32>) -> vec4<f32> {
    var c = vec4<f32>(0.0);
    for (var j = 0; j < 4; j = j + 1) {
        let wy = select(0.375, 0.125, j == 0 || j == 3);
        for (var i = 0; i < 4; i = i + 1) {
            let wx = select(0.375, 0.125, i == 0 || i == 3);
            let q = clamp(at + vec2<i32>(i - 1, j - 1), vec2<i32>(0), lim - vec2<i32>(1));
            c = c + textureLoad(src, q, 0) * (wx * wy);
        }
    }
    return c;
}

@fragment
fn fs_down(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let lim = vec2<i32>(textureDimensions(src, 0));
    var c = tent(vec2<i32>(floor(frag.xy)) * 2, lim);
    c.a = 1.0;
    return c;
}
