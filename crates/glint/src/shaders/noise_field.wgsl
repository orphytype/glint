fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let px = vec4<f32>(i.x, i.x + 1.0, i.x, i.x + 1.0);
    let py = vec4<f32>(i.y, i.y, i.y + 1.0, i.y + 1.0);
    let a = fract(px * 0.1031);
    let b = fract(py * 0.1031);
    let d = a * (b + 33.33) + b * (a + 33.33) + a * (a + 33.33);
    let r = fract(((a + d) + (b + d)) * (a + d));
    return mix(mix(r.x, r.y, w.x), mix(r.z, r.w, w.x), w.y);
}

fn fbm(p: vec2<f32>, octaves: i32) -> f32 {
    let rot = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    var amp = 0.5;
    var sum = 0.0;
    var norm = 0.0;
    var q = p;
    for (var i = 0; i < octaves; i = i + 1) {
        sum = sum + amp * vnoise(q);
        norm = norm + amp;
        q = rot * (q * 2.02) + vec2<f32>(17.13, 9.27);
        amp = amp * 0.5;
    }
    return sum / max(norm, 1e-5);
}
