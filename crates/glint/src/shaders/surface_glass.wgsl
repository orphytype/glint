// Liquid Glass v2 surface shader.
// Uses Rune's Apple continuous-corner SDF (`sd_rounded` -> `sd_continuous`) for G2 squircles
// and renders curved, position-modulated dual top/bottom specular reflections with an inward
// optical bevel bloom and optional frosted backdrop blur.

fn grade_surface(c: vec3<f32>, sat: f32) -> vec3<f32> {
    let l = luma(c);
    return mix(vec3<f32>(l), c, sat);
}

@fragment
fn fs_surface_glass(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let half = u.rect.zw * 0.5;
    let q = p - (u.rect.xy + half);

    let sd = sd_rounded(q, half, u.radii);
    let clipped = rect_clip(p);
    let cov = clamp(0.5 - sd, 0.0, 1.0) * clipped;
    if (cov <= 0.001) {
        discard;
    }

    // Smooth outward unit normal from the continuous squircle SDF.
    let eps = 0.5;
    let gx = sd_rounded(q + vec2<f32>(eps, 0.0), half, u.radii) - sd_rounded(q - vec2<f32>(eps, 0.0), half, u.radii);
    let gy = sd_rounded(q + vec2<f32>(0.0, eps), half, u.radii) - sd_rounded(q - vec2<f32>(0.0, eps), half, u.radii);
    let grad = vec2<f32>(gx, gy);
    let gl = length(grad);
    let n2 = grad / max(gl, 1e-4);
    let dist = max(-sd, 0.0);

    let sigma = u.p0.w;
    let bezel_w = max(u.p0.y, 1.0);
    let is_light = u.view.w > 0.5;
    let tint_rgb = work(u.tint.rgb);
    let rim_tint = work(u.ink.rgb);

    // Body: either real frosted backdrop blur + subtle edge meniscus, or crisp local glass surface.
    var col: vec3<f32>;
    if (sigma >= 0.0) {
        var disp = vec2<f32>(0.0);
        if (dist < bezel_w && abs(u.p0.x) > 1e-4) {
            let bt = clamp(dist / bezel_w, 0.0, 1.0);
            let lens = pow(1.0 - bt, 2.2);
            let max_disp = min(abs(u.p0.x), min(half.x, half.y) * 0.34);
            disp = -n2 * lens * max_disp * sign(u.p0.x);
        }
        let wp = p + disp + u.misc.xy;
        col = soften(bd, pyr, wp, sigma);
        col = grade_surface(col, u.p0.z);
        col = mix(col, tint_rgb, u.tint.a);
    } else {
        col = tint_rgb;
    }

    // Restrained optical vertical body depth (faint top catchlight, clean body, micro lower bounce).
    let nx = clamp(q.x / max(half.x, 1.0), -1.0, 1.0);
    let ny = clamp(q.y / max(half.y, 1.0), -1.0, 1.0);
    let top_sheen = (1.0 - smoothstep(-1.0, 0.08, ny)) * u.p2.x;
    let bot_sheen = smoothstep(0.55, 1.0, ny) * (u.p2.x * 0.28);
    if (is_light) {
        col = mix(col, rim_tint, clamp(top_sheen * 0.65, 0.0, 0.16));
    } else {
        col = col + rim_tint * (top_sheen + bot_sheen);
    }

    // Curved dual opposing top & bottom specular rim reflection.
    // Modulated along the edge by studio light falloff so wide bars taper organically instead of
    // looking like a flat uniform 1px ruler line.
    let rim_w = max(u.p1.x, 1.0);
    let soft_w = rim_w * max(u.p2.z, 3.0);
    if (dist < soft_w) {
        let l_top = normalize(vec2<f32>(u.p4.y, u.p4.z));
        let l_bot = -l_top;
        let align_top = max(dot(n2, l_top), 0.0);
        let align_bot = max(dot(n2, l_bot), 0.0);

        let top_sweep = 0.64 + 0.36 * exp(-pow((nx + 0.34) * 1.15, 2.0));
        let bot_sweep = 0.58 + 0.42 * exp(-pow((nx - 0.34) * 1.15, 2.0));

        let top_lobe = pow(align_top, 2.15) * top_sweep;
        let bot_lobe = pow(align_bot, 2.30) * bot_sweep;
        let corner_boost = 1.0 + u.p4.x * (abs(n2.x * n2.y) * 2.1);

        let core = 1.0 - smoothstep(0.18 * k, rim_w, dist);
        let bevel_t = clamp(dist / soft_w, 0.0, 1.0);
        let inner_soft = pow(1.0 - bevel_t, 2.35) * u.p2.y;
        let directional = (top_lobe * u.p1.y + bot_lobe * u.p1.z) * corner_boost;

        if (is_light) {
            // Gravity-weighted outer hairline (subtle at top, slightly firmer at bottom for occlusion)
            // paired with a crisp bright inset white top/bottom specular bevel.
            let gravity = 0.58 + 0.42 * clamp(0.5 + 0.5 * n2.y, 0.0, 1.0);
            let dark_contour = core * u.ink.a * gravity;
            col = mix(col, vec3<f32>(0.02, 0.03, 0.06), clamp(dark_contour, 0.0, 0.22));
            let inner_band = smoothstep(0.30 * k, 1.05 * k, dist) * (1.0 - smoothstep(1.05 * k, rim_w * 2.4, dist));
            let light_shine = clamp(directional * (core * 0.35 + inner_band * 0.95 + inner_soft * 0.55), 0.0, 0.88);
            col = mix(col, rim_tint, light_shine);
        } else {
            let total_rim = clamp((u.p1.w + directional) * core + directional * inner_soft, 0.0, 0.78);
            col = mix(col, rim_tint, total_rim);
        }
    }

    col = col + (ign(p + u.misc.xy) - 0.5) * (1.0 / 255.0);
    return out_px(col, cov * u.p2.w);
}
