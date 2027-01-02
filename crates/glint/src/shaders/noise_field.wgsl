fn vnoise(p: vec2<f32>) -> f32 {
    return textureSampleLevel(noise_lut, noise_smp, p * (1.0 / 16.0), 0.0).r;
}

fn fbm(p: vec2<f32>, octaves: i32) -> f32 {
    let s0 = textureSampleLevel(noise_lut, noise_smp, p * (1.0 / 16.0), 0.0);
    if (octaves <= 1) {
        return s0.r;
    }
    if (octaves == 2) {
        return (s0.r * 0.5 + s0.a * 0.25) * (1.0 / 0.75);
    }
    let rot = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    let q2 = rot * (p * 4.08) + vec2<f32>(17.13, 9.27);
    let s1 = textureSampleLevel(noise_lut, noise_smp, q2 * (1.0 / 16.0), 0.0);
    if (octaves == 3) {
        return (s0.r * 0.5 + s0.a * 0.25 + s1.r * 0.125) * (1.0 / 0.875);
    }
    var sum = s0.r * 0.5 + s0.a * 0.25 + s1.r * 0.125 + s1.a * 0.0625;
    var norm = 0.9375;
    var amp = 0.03125;
    var q = rot * (q2 * 2.02) + vec2<f32>(17.13, 9.27);
    for (var i = 4; i < octaves; i = i + 1) {
        sum = sum + amp * vnoise(q);
        norm = norm + amp;
        q = rot * (q * 2.02) + vec2<f32>(17.13, 9.27);
        amp = amp * 0.5;
    }
    return sum / max(norm, 1e-5);
}
