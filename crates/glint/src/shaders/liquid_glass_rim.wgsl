@fragment
fn fs_liquid_glass(in: VOutInst) -> @location(0) vec4<f32> {
    let iu = inst_u[in.idx];
    let p_px = in.pos.xy;
    let size = max(iu.rect.zw, vec2<f32>(1.0));
    let k = max(iu.misc.w, 1.0);
    let alpha = clamp(iu.p0.w, 0.0, 1.0);
    let clip = clip_alpha(p_px + iu.misc.xy, iu.clip, iu.fade) * alpha;
    if (clip <= 0.001) {
        discard;
    }

    let half_sz = size * 0.5;
    let center = iu.rect.xy + half_sz;
    let lp = p_px - center;
    let sdf = sd_box_r_grad(lp, half_sz, iu.radii);
    let d = sdf.x;

    let rim_w = 1.65 * k;
    let bevel_w = clamp(min(size.x, size.y) * 0.34, 4.0 * k, 18.0 * k);
    if (d > 0.75 * k || d < -bevel_w) {
        discard;
    }

    let aa = clamp(0.5 - d / max(k, 1.0), 0.0, 1.0);
    if (aa <= 0.001) {
        discard;
    }

    let n = sdf.yz;
    let light_mode = iu.view.w > 0.5;
    let kind = i32(round(iu.p0.x));
    let boost = clamp(iu.p0.y, 0.0, 1.0);
    let is_accent = iu.p0.z > 0.5;

    let rim_band = exp(-max(-d, 0.0) / max(rim_w, 0.5));
    let inner_bevel = exp(-max(-d, 0.0) / max(bevel_w * 0.38, 1.0));

    let top_arc = pow(max(-n.y, 0.0), 1.35);
    let top_key = pow(max(dot(n, normalize(vec2<f32>(-0.28, -0.96))), 0.0), 2.2);
    let bot_arc = pow(max(n.y, 0.0), 1.65);
    let bot_key = pow(max(dot(n, normalize(vec2<f32>(0.24, 0.97))), 0.0), 2.6);
    let side_fresnel = pow(abs(n.x), 2.4) * 0.18;

    let is_active = kind == 1 || kind == 3 || is_accent;
    let is_surface = kind == 4 || kind == 5;
    let gain = select(1.0, 1.28, is_active) * select(1.0, 0.88, is_surface) * (1.0 + 0.32 * boost);

    let top_strength = (top_arc * 0.68 + top_key * 0.52) * rim_band * gain;
    let bot_strength = (bot_arc * 0.36 + bot_key * 0.28) * rim_band * gain;
    let bevel_glow = (top_arc * 0.16 + bot_arc * 0.08) * inner_bevel * gain;

    let prism = n.x * rim_band * (0.08 + 0.05 * boost);
    if (light_mode) {
        let dark_ink = mix(vec3<f32>(0.06, 0.08, 0.14), iu.tint.rgb * 0.45, select(0.16, 0.44, is_accent));
        let refr_col = clamp(dark_ink + vec3<f32>(-prism * 0.7, prism * 0.12, prism * 0.7), vec3<f32>(0.0), vec3<f32>(1.0));
        let contour = (rim_band * 0.42 + bot_strength * 0.95 + top_strength * 0.52 + side_fresnel * rim_band * 1.45 + bevel_glow * 0.90) * select(0.42, 0.58, is_active);
        let out_a = clamp(contour, 0.0, 0.74) * aa * clip;
        if (out_a <= 0.001) {
            discard;
        }
        return out_px(work_srgb(refr_col, iu.view.z), out_a);
    }

    let base_tint = vec3<f32>(0.96, 0.98, 1.0);
    let accent_tint = mix(base_tint, iu.tint.rgb, select(0.14, 0.34, is_accent));
    let rim_col = clamp(accent_tint + vec3<f32>(-prism, prism * 0.15, prism), vec3<f32>(0.0), vec3<f32>(1.0));

    let dark_scale = select(0.56, 0.72, is_active);
    let intensity = (top_strength + bot_strength + side_fresnel * rim_band + bevel_glow) * dark_scale;
    let out_a = clamp(intensity, 0.0, 0.92) * aa * clip;
    if (out_a <= 0.001) {
        discard;
    }

    return out_px(work_srgb(rim_col, iu.view.z), out_a);
}
