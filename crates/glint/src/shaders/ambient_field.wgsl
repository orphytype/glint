const LAB_CORAL: vec3<f32> = vec3<f32>(0.666362, 0.172755, 0.092386);
const LAB_INDIGO: vec3<f32> = vec3<f32>(0.570248, 0.013177, -0.218062);
const LAB_ROSE: vec3<f32> = vec3<f32>(0.743890, 0.096832, 0.083676);
const LAB_VIOLET: vec3<f32> = vec3<f32>(0.620620, 0.160190, -0.158835);

@fragment
fn fs_field(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let size = max(u.rect.zw, vec2<f32>(1.0));
    let uv = (p - u.rect.xy) / size;
    let asp = size.x / size.y;
    let canvas = work(u.tint.rgb);
    let ink = work(u.ink.rgb);

    if (u.p1.x > 0.5) {
        let light = u.view.w > 0.5;
        let t = u.misc.z + u.p1.y;
        let q = (uv - vec2<f32>(0.5)) * vec2<f32>(asp, 1.0);

        let w1 = vec2<f32>(
            sin(q.y * 2.1 + t * 0.25) * 0.16 + cos(q.x * 1.35 - t * 0.17) * 0.08,
            cos(q.x * 1.8 - t * 0.21) * 0.15 + sin(q.y * 1.25 + t * 0.14) * 0.07,
        );
        let w2 = vec2<f32>(
            cos((q.x + q.y) * 2.75 - t * 0.18),
            sin((q.x - q.y) * 2.5 + t * 0.22),
        ) * 0.068;
        let qp = q + w1 + w2;

        let p0 = vec2<f32>(-0.34 + 0.24 * sin(t * 0.21), -0.18 + 0.18 * cos(t * 0.17));
        let p1 = vec2<f32>(0.36 + 0.22 * cos(t * 0.19 + 1.4), 0.20 + 0.19 * sin(t * 0.23 + 0.6));
        let p2 = vec2<f32>(0.04 + 0.30 * sin(t * 0.16 + 2.7), -0.04 + 0.24 * cos(t * 0.20 + 2.1));

        let d0 = qp - p0;
        let d1 = qp - p1;
        let d2 = qp - p2;

        let e0 = exp(-dot(d0, d0) * (1.0 / 0.42));
        let e1 = exp(-dot(d1, d1) * (1.0 / 0.48));
        let e2 = exp(-dot(d2, d2) * (1.0 / 0.34));
        let ridge_y = qp.y * 1.35 + 0.27 * sin(qp.x * 2.3 + t * 0.31) - qp.x * 0.22;
        let ridge = exp(-ridge_y * ridge_y * 6.5) * 0.44;

        let w_sum = max(e0 + e1 + e2 + ridge, 1e-4);
        let lab_mix = (
            LAB_CORAL * e0
            + LAB_INDIGO * e1
            + LAB_ROSE * (e2 * 0.72 + ridge * 0.62)
            + LAB_VIOLET * (e2 * 0.28 + ridge * 0.38)
        ) / w_sum;
        let aurora = select(min(oklab_to_lin(lab_mix), vec3<f32>(1.0)), oklab_to_srgb(lab_mix), u.view.z > 0.5);

        let raw_lum = clamp((e0 * 0.72 + e1 * 0.78 + e2 * 0.52 + ridge * 0.58) * 0.86, 0.0, 1.0);
        let cell = floor(p / max(2.2 * k, 1.5));
        let thr = bayer8(cell);
        let dithered = clamp(floor(raw_lum * 6.0 + thr) * (1.0 / 6.0), 0.0, 1.0);
        let dither_mix = 0.28 + 0.24 * (1.0 - smoothstep(0.35, 0.92, raw_lum));
        let lum = mix(raw_lum, dithered, dither_mix);

        let dist = length((uv - vec2<f32>(0.5)) * vec2<f32>(1.15, 1.05));
        let vig = 1.0 - smoothstep(0.38, 1.05, dist) * select(0.50, 0.22, light);
        let base_col = select(work(vec3<f32>(0.032, 0.034, 0.044)), canvas, light);
        let strength = select(0.70, 0.34, light) * clamp(u.p1.w, 0.0, 1.0);
        var col = mix(base_col, aurora, lum * strength * vig);
        col = col + (ign(p) - 0.5) * (1.1 / 255.0);
        return out_px(col, rect_clip(p));
    }

    let t = u.misc.z * u.p0.y;
    let level = u.p0.z;
    let beat = u.p0.w;

    let c0 = vec2<f32>(0.50 + 0.10 * sin(t * 0.05), -0.10);
    let d0 = (uv - c0) * vec2<f32>(asp * 0.62, 1.0);
    let g0 = exp(-dot(d0, d0) * (1.0 / 0.55));

    let c1 = vec2<f32>(0.50 + 0.18 * sin(t * 0.04 + 1.7), 1.12);
    let d1 = (uv - c1) * vec2<f32>(asp * 0.75, 1.0);
    let g1 = exp(-dot(d1, d1) / (0.30 + 0.05 * beat));

    let g = clamp(g0 * 0.55 + g1 * (0.55 + 0.35 * level), 0.0, 1.0);
    let amp = select(u.p0.x * 0.35, u.p0.x, u.view.w > 0.5);
    var col = mix(canvas, ink, g * amp);
    col = col + (ign(p) - 0.5) * (1.0 / 255.0);
    return out_px(col, rect_clip(p));
}
