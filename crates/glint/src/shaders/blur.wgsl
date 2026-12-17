// 4-tap GPU cubic B-spline reconstruction over the tent-filtered blur pyramid (Sigg & Hadwiger).
// Smooth, non-negative weights eliminate blocky bilinear diamonds at wide blur sigmas while
// staying cheap (4 taps on integer levels, 8 when interpolating between adjacent mips).

fn bicubic_level(t: texture_2d<f32>, ruv: vec2<f32>, mip: u32) -> vec3<f32> {
    let dims0 = textureDimensions(t, 0);
    let dims = max(vec2<f32>(dims0 >> vec2<u32>(mip)), vec2<f32>(1.0));
    let inv = 1.0 / dims;
    let tc = ruv * dims - 0.5;
    let i = floor(tc);
    let f = tc - i;
    let f2 = f * f;
    let f3 = f2 * f;

    let one_m_f = 1.0 - f;
    let w0 = one_m_f * one_m_f * one_m_f * (1.0 / 6.0);
    let w1 = (3.0 * f3 - 6.0 * f2 + 4.0) * (1.0 / 6.0);
    let w3 = f3 * (1.0 / 6.0);
    let w2 = 1.0 - w0 - w1 - w3;

    let g0 = w0 + w1;
    let g1 = w2 + w3;
    let lo = 0.5 * inv;
    let hi = 1.0 - lo;
    let u0 = clamp((i - 0.5 + w1 / max(g0, vec2<f32>(1e-5))) * inv, lo, hi);
    let u1 = clamp((i + 1.5 + w3 / max(g1, vec2<f32>(1e-5))) * inv, lo, hi);
    let l = f32(mip);

    let c00 = textureSampleLevel(t, smp, vec2<f32>(u0.x, u0.y), l).rgb;
    let c10 = textureSampleLevel(t, smp, vec2<f32>(u1.x, u0.y), l).rgb;
    let c01 = textureSampleLevel(t, smp, vec2<f32>(u0.x, u1.y), l).rgb;
    let c11 = textureSampleLevel(t, smp, vec2<f32>(u1.x, u1.y), l).rgb;

    let top = mix(c00, c10, g1.x);
    let bot = mix(c01, c11, g1.x);
    return mix(top, bot, g1.y);
}

// The backdrop blurred by about `sigma` pixels, at pass position `p`.
fn blurred(t: texture_2d<f32>, p: vec2<f32>, sigma: f32) -> vec3<f32> {
    let ruv = clamp((p - u.region.xy) / max(u.region.zw - u.region.xy, vec2<f32>(1.0)), vec2<f32>(0.0), vec2<f32>(1.0));
    let dims0 = textureDimensions(t, 0);
    let auto_max = u32(floor(log2(max(f32(min(dims0.x, dims0.y)), 1.0))));
    let max_mip = select(max(u32(u.p3.x), 1u) - 1u, auto_max, u.p3.x < 0.5);
    let l = clamp(log2(max(sigma / 1.58, 1.0)), 0.0, f32(max_mip));
    let lo = u32(floor(l));
    let frac = l - f32(lo);
    let c0 = bicubic_level(t, ruv, lo);
    if (frac <= 0.02 || lo >= max_mip) {
        return c0;
    }
    let c1 = bicubic_level(t, ruv, lo + 1u);
    return mix(c0, c1, frac);
}

fn sharp(t: texture_2d<f32>, p: vec2<f32>) -> vec3<f32> {
    let dims = max(vec2<f32>(textureDimensions(t, 0)), vec2<f32>(1.0));
    return textureSampleLevel(t, smp, clamp(p / dims, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb;
}

// `sigma` of 0 is the page as drawn; small values fade from it into level 0.
fn soften(t: texture_2d<f32>, tp: texture_2d<f32>, p: vec2<f32>, sigma: f32) -> vec3<f32> {
    if (sigma <= 0.0) { return sharp(t, p); }
    let b = blurred(tp, p, sigma);
    if (sigma >= 1.58) { return b; }
    return mix(sharp(t, p), b, clamp(sigma / 1.58, 0.0, 1.0));
}
