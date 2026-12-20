// ---- field: the page's backdrop + animated Bayer-dithered aurora on the sign-in screen ---------

@fragment
fn fs_field(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let uv = (p - u.rect.xy) / max(u.rect.zw, vec2<f32>(1.0));
    let asp = u.rect.z / max(u.rect.w, 1.0);
    let canvas = work(u.tint.rgb);
    let ink = work(u.ink.rgb);

    // Sign-in backdrop: flowing domain-warped aurora mesh gradient blended with an 8x8 ordered
    // Bayer dither matrix so light dissolves into crisp stippled bands in the shadows.
    if u.p1.x > 0.5 {
        let light = u.view.w > 0.5;
        let t = u.misc.z + u.p1.y;
        let q = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(asp, 1.0);

        // Slow organic silk domain warp.
        let w1 = vec2<f32>(
            sin(q.y * 2.15 + t * 0.26) * 0.17 + cos(q.x * 1.4 - t * 0.18) * 0.08,
            cos(q.x * 1.85 - t * 0.22) * 0.16 + sin(q.y * 1.3 + t * 0.15) * 0.07,
        );
        let w2 = vec2<f32>(
            cos((q.x + q.y) * 2.9 - t * 0.19),
            sin((q.x - q.y) * 2.6 + t * 0.23),
        ) * 0.075;
        let qp = q + w1 + w2;

        // Three harmonised light pools orbiting around the frame.
        let p_coral = vec2<f32>(-0.34 + 0.24 * sin(t * 0.21), -0.18 + 0.18 * cos(t * 0.17));
        let p_indigo = vec2<f32>(0.36 + 0.22 * cos(t * 0.19 + 1.4), 0.20 + 0.19 * sin(t * 0.23 + 0.6));
        let p_rose = vec2<f32>(0.04 + 0.30 * sin(t * 0.16 + 2.7), -0.04 + 0.24 * cos(t * 0.20 + 2.1));

        let d1 = qp - p_coral;
        let d2 = qp - p_indigo;
        let d3 = qp - p_rose;

        let e1 = exp(-dot(d1, d1) / 0.42);
        let e2 = exp(-dot(d2, d2) / 0.48);
        let e3 = exp(-dot(d3, d3) / 0.34);

        // Luminous diagonal silk wave tying the pools together.
        let ridge = exp(-pow(qp.y * 1.35 + 0.28 * sin(qp.x * 2.3 + t * 0.32) - qp.x * 0.22, 2.0) * 6.5) * 0.44;

        let c_coral = work(vec3<f32>(0.96, 0.34, 0.29));
        let c_indigo = work(vec3<f32>(0.33, 0.38, 0.96));
        let c_rose = work(vec3<f32>(0.94, 0.56, 0.42));
        let c_violet = work(vec3<f32>(0.72, 0.30, 0.88));

        let w_sum = e1 + e2 + e3 + ridge + 0.001;
        let aurora = (c_coral * e1 + c_indigo * e2 + c_rose * (e3 * 0.75 + ridge * 0.65) + c_violet * (e3 * 0.25 + ridge * 0.35)) / w_sum;

        let raw_lum = clamp((e1 * 0.72 + e2 * 0.78 + e3 * 0.52 + ridge * 0.58) * 0.86, 0.0, 1.0);

        // Ordered 8x8 Bayer halftone dither on a 2.2 pt pixel grid: subtle architectural texture
        // where the light fades into the obsidian background.
        let cell = floor(p / max(2.2 * k, 1.5));
        let thr = bayer8(cell);
        let levels = 6.0;
        let dithered = clamp(floor(raw_lum * levels + thr) / levels, 0.0, 1.0);
        // Stronger Bayer grain in the mid-to-shadow falloff, velvety smooth in bright peaks.
        let dither_mix = (0.30 + 0.24 * (1.0 - smoothstep(0.35, 0.92, raw_lum)));
        let lum = mix(raw_lum, dithered, dither_mix);

        // Soft edge vignette keeps the centered glass card crisp and legible.
        let dist = length((uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(1.15, 1.05));
        let vig = 1.0 - smoothstep(0.38, 1.05, dist) * select(0.52, 0.22, light);

        let base_col = select(work(vec3<f32>(0.032, 0.034, 0.044)), canvas, light);
        let strength = select(0.68, 0.34, light) * clamp(u.p1.w, 0.0, 1.0);
        var col = mix(base_col, aurora, lum * strength * vig);
        col = col + (ign(p) - 0.5) * (1.2 / 255.0);
        return out_px(col, rect_clip(p));
    }

    let t = u.misc.z * u.p0.y;
    let level = u.p0.z;
    let beat = u.p0.w;

    // Two slow pools of light, one high and one low behind the dock, in the page's own grey.
    let c1 = vec2<f32>(0.50 + 0.10 * sin(t * 0.05), -0.10);
    let d1 = (uv - c1) * vec2<f32>(asp * 0.62, 1.0);
    let g1 = exp(-dot(d1, d1) / 0.55);
    let c2 = vec2<f32>(0.5 + 0.18 * sin(t * 0.04 + 1.7), 1.12);
    let d2 = (uv - c2) * vec2<f32>(asp * 0.75, 1.0);
    let g2 = exp(-dot(d2, d2) / (0.30 + 0.05 * beat));
    let g = clamp(g1 * 0.55 + g2 * (0.55 + 0.35 * level), 0.0, 1.0);

    let amp = select(u.p0.x * 0.35, u.p0.x, u.view.w > 0.5);
    var col = mix(canvas, ink, g * amp);
    col = col + (ign(p) - 0.5) * (1.0 / 255.0);
    return out_px(col, rect_clip(p));
}
