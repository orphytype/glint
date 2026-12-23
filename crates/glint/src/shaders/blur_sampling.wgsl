fn bicubic_level(tex: texture_2d<f32>, dims0: vec2<u32>, ruv: vec2<f32>, mip: u32) -> vec3<f32> {
    let dims = max(vec2<f32>(dims0 >> vec2<u32>(mip)), vec2<f32>(1.0));
    let inv = 1.0 / dims;
    let tc = ruv * dims - 0.5;
    let i = floor(tc);
    let f = tc - i;
    let f2 = f * f;
    let f3 = f2 * f;
    let omf = 1.0 - f;

    let w0 = omf * omf * omf * (1.0 / 6.0);
    let w1 = (3.0 * f3 - 6.0 * f2 + 4.0) * (1.0 / 6.0);
    let w3 = f3 * (1.0 / 6.0);
    let w2 = 1.0 - w0 - w1 - w3;

    let g0 = max(w0 + w1, vec2<f32>(1e-5));
    let g1 = max(w2 + w3, vec2<f32>(1e-5));
    let lo = 0.5 * inv;
    let hi = 1.0 - lo;

    let u0 = clamp((i - 0.5 + w1 / g0) * inv, lo, hi);
    let u1 = clamp((i + 1.5 + w3 / g1) * inv, lo, hi);
    let level = f32(mip);

    let c00 = textureSampleLevel(tex, smp, vec2<f32>(u0.x, u0.y), level).rgb;
    let c10 = textureSampleLevel(tex, smp, vec2<f32>(u1.x, u0.y), level).rgb;
    let c01 = textureSampleLevel(tex, smp, vec2<f32>(u0.x, u1.y), level).rgb;
    let c11 = textureSampleLevel(tex, smp, vec2<f32>(u1.x, u1.y), level).rgb;

    return mix(mix(c00, c10, g1.x), mix(c01, c11, g1.x), g1.y);
}

fn blurred(tex: texture_2d<f32>, p: vec2<f32>, sigma: f32) -> vec3<f32> {
    let span = max(u.region.zw - u.region.xy, vec2<f32>(1.0));
    let ruv = clamp((p - u.region.xy) / span, vec2<f32>(0.0), vec2<f32>(1.0));
    let dims0 = textureDimensions(tex, 0);
    let auto_max = u32(floor(log2(max(f32(min(dims0.x, dims0.y)), 1.0))));
    let max_mip = select(max(u32(u.p3.x), 1u) - 1u, auto_max, u.p3.x < 0.5);
    let base_div = max(u.p3.w, 2.0);
    let l = clamp(log2(max(sigma / (0.79 * base_div), 1.0)), 0.0, f32(max_mip));
    if (base_div >= 3.5 || l <= 1.0) {
        return textureSampleLevel(tex, smp, ruv, l).rgb;
    }
    let lo = u32(floor(l));
    let frac = l - f32(lo);
    if (frac <= 0.15 || lo >= max_mip) {
        return bicubic_level(tex, dims0, ruv, lo);
    }
    if (frac >= 0.85) {
        return bicubic_level(tex, dims0, ruv, lo + 1u);
    }
    let c0 = bicubic_level(tex, dims0, ruv, lo);
    let c1 = textureSampleLevel(tex, smp, ruv, f32(lo + 1u)).rgb;
    return mix(c0, c1, frac);
}

fn blurred_fast(tex: texture_2d<f32>, p: vec2<f32>, sigma: f32) -> vec3<f32> {
    let span = max(u.region.zw - u.region.xy, vec2<f32>(1.0));
    let ruv = clamp((p - u.region.xy) / span, vec2<f32>(0.0), vec2<f32>(1.0));
    let dims0 = textureDimensions(tex, 0);
    let auto_max = u32(floor(log2(max(f32(min(dims0.x, dims0.y)), 1.0))));
    let max_mip = select(max(u32(u.p3.x), 1u) - 1u, auto_max, u.p3.x < 0.5);
    let base_div = max(u.p3.w, 2.0);
    let l = clamp(log2(max(sigma / (0.79 * base_div), 1.0)), 0.0, f32(max_mip));
    return textureSampleLevel(tex, smp, ruv, l).rgb;
}

fn sharp(tex: texture_2d<f32>, p: vec2<f32>) -> vec3<f32> {
    let dims = max(vec2<f32>(textureDimensions(tex, 0)), vec2<f32>(1.0));
    let inv = 1.0 / dims;
    let uv = clamp(p * inv, 0.5 * inv, 1.0 - 0.5 * inv);
    return textureSampleLevel(tex, smp, uv, 0.0).rgb;
}

fn soften(tex: texture_2d<f32>, tp: texture_2d<f32>, p: vec2<f32>, sigma: f32) -> vec3<f32> {
    if (sigma <= 0.001) {
        return sharp(tex, p);
    }
    let b = blurred(tp, p, sigma);
    let thr = 0.79 * max(u.p3.w, 2.0);
    if (sigma >= thr) {
        return b;
    }
    return mix(sharp(tex, p), b, clamp(sigma / thr, 0.0, 1.0));
}

fn soften_fast(tex: texture_2d<f32>, tp: texture_2d<f32>, p: vec2<f32>, sigma: f32) -> vec3<f32> {
    if (sigma <= 0.001) {
        return sharp(tex, p);
    }
    let b = blurred_fast(tp, p, sigma);
    let thr = 0.79 * max(u.p3.w, 2.0);
    if (sigma >= thr) {
        return b;
    }
    return mix(sharp(tex, p), b, clamp(sigma / thr, 0.0, 1.0));
}
