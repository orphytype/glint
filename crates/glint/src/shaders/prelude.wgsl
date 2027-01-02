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
@group(0) @binding(1) var<storage, read> inst_u: array<U>;

fn srgb_to_lin(c: vec3<f32>) -> vec3<f32> {
    let clamped = max(c, vec3<f32>(0.0));
    let lo = clamped * (1.0 / 12.92);
    let hi = pow((clamped + 0.055) * (1.0 / 1.055), vec3<f32>(2.4));
    return select(hi, lo, clamped <= vec3<f32>(0.04045));
}

fn lin_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let clamped = max(c, vec3<f32>(0.0));
    let lo = clamped * 12.92;
    let hi = 1.055 * pow(clamped, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, clamped <= vec3<f32>(0.0031308));
}

fn work_srgb(c: vec3<f32>, srgb_flag: f32) -> vec3<f32> {
    return select(srgb_to_lin(c), max(c, vec3<f32>(0.0)), srgb_flag > 0.5);
}

fn work(c: vec3<f32>) -> vec3<f32> {
    return work_srgb(c, u.view.z);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn srgb_to_oklab(c: vec3<f32>) -> vec3<f32> {
    let lin = srgb_to_lin(c);
    let l = 0.41222147 * lin.r + 0.53633254 * lin.g + 0.05144599 * lin.b;
    let m = 0.21190350 * lin.r + 0.68069955 * lin.g + 0.10739696 * lin.b;
    let s = 0.08830246 * lin.r + 0.28171884 * lin.g + 0.62997870 * lin.b;
    let lc = pow(max(l, 0.0), 1.0 / 3.0);
    let mc = pow(max(m, 0.0), 1.0 / 3.0);
    let sc = pow(max(s, 0.0), 1.0 / 3.0);
    return vec3<f32>(
        0.21045426 * lc + 0.79361779 * mc - 0.00407205 * sc,
        1.97799850 * lc - 2.42859221 * mc + 0.45059371 * sc,
        0.02590404 * lc + 0.78277177 * mc - 0.80867577 * sc,
    );
}

fn oklab_to_lin(lab: vec3<f32>) -> vec3<f32> {
    let l_ = lab.x + 0.39633778 * lab.y + 0.21580376 * lab.z;
    let m_ = lab.x - 0.10556135 * lab.y - 0.06385417 * lab.z;
    let s_ = lab.x - 0.08948418 * lab.y - 1.29148555 * lab.z;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    return max(vec3<f32>(
        4.07674166 * l - 3.30771159 * m + 0.23096993 * s,
        -1.26843800 * l + 2.60975740 * m - 0.34131940 * s,
        -0.00419609 * l - 0.70341861 * m + 1.70761470 * s,
    ), vec3<f32>(0.0));
}

fn oklab_to_srgb(lab: vec3<f32>) -> vec3<f32> {
    return clamp(lin_to_srgb(oklab_to_lin(lab)), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

fn bayer8(c: vec2<f32>) -> f32 {
    let x = u32(c.x) & 7u;
    let y = u32(c.y) & 7u;
    let a = x ^ y;
    let v = ((a & 1u) << 5u)
        | ((y & 1u) << 4u)
        | (((a >> 1u) & 1u) << 3u)
        | (((y >> 1u) & 1u) << 2u)
        | (((a >> 2u) & 1u) << 1u)
        | ((y >> 2u) & 1u);
    return (f32(v) + 0.5) * (1.0 / 64.0);
}

fn smoother(x: f32) -> f32 {
    let t = clamp(x, 0.0, 1.0);
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

struct VOut {
    @builtin(position) pos: vec4<f32>,
};

struct VOutInst {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) idx: u32,
};

@vertex
fn vs(@builtin(vertex_index) vi: u32) -> VOut {
    let corner = vec2<f32>(f32(vi & 1u), f32(vi >> 1u));
    let p = mix(u.bounds.xy, u.bounds.zw, corner);
    let inv_view = 1.0 / max(u.view.xy, vec2<f32>(1.0));
    var out: VOut;
    out.pos = vec4<f32>(p.x * inv_view.x * 2.0 - 1.0, 1.0 - p.y * inv_view.y * 2.0, 0.0, 1.0);
    return out;
}

@vertex
fn vs_inst(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOutInst {
    let iu = inst_u[ii];
    let corner = vec2<f32>(f32(vi & 1u), f32(vi >> 1u));
    let p = mix(iu.bounds.xy, iu.bounds.zw, corner);
    let inv_view = 1.0 / max(iu.view.xy, vec2<f32>(1.0));
    var out: VOutInst;
    out.pos = vec4<f32>(p.x * inv_view.x * 2.0 - 1.0, 1.0 - p.y * inv_view.y * 2.0, 0.0, 1.0);
    out.idx = ii;
    return out;
}
