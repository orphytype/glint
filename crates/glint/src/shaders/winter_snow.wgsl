fn snow_hash(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn seg_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

fn blizz_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn blizz_fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.52;
    for (var i = 0; i < 3; i = i + 1) {
        v = v + a * blizz_noise(p);
        p = vec2<f32>(p.x * 1.62 - p.y * 1.18, p.x * 1.18 + p.y * 1.62) + vec2<f32>(13.7, 9.2);
        a = a * 0.5;
    }
    return v;
}

fn snowflake_crystal(q_in: vec2<f32>, r2: f32, h1: vec2<f32>, h2: vec2<f32>, size: f32, t: f32, aa: f32, softness: f32) -> f32 {
    let max_r = size * 1.24;
    if (r2 > max_r * max_r) {
        return 0.0;
    }
    let spin_dir = select(-1.0, 1.0, h2.y > 0.5);
    let flutter_t = t * (0.68 + 0.54 * h2.x) + h1.y * 6.2831853;
    let rot = h1.x * 6.2831853 + t * (0.18 + 0.36 * h2.x) * spin_dir + sin(flutter_t) * 0.24;
    let c = cos(rot);
    let s = sin(rot);
    let bank = 0.48 + 0.52 * abs(cos(flutter_t));
    let q = vec2<f32>(q_in.x * c - q_in.y * s, (q_in.x * s + q_in.y * c) / bank);

    let r = length(q);
    if (r > size * 1.18) {
        return 0.0;
    }

    let pi3 = 1.04719755;
    let pi6 = 0.52359878;
    let a0 = atan2(q.y, q.x);
    let folded = abs(a0 - pi3 * floor((a0 + pi6) / pi3));
    let wp = vec2<f32>(r * cos(folded), r * sin(folded));
    let dir60 = vec2<f32>(0.5, 0.8660254);

    let kind = fract(h1.x * 3.17 + h2.y * 5.41);
    let thick = size * (0.044 + 0.022 * h1.y);
    let arm_taper = 1.0 - 0.38 * clamp(wp.x / max(size, 1e-4), 0.0, 1.0);
    var d = seg_dist(wp, vec2<f32>(0.0), vec2<f32>(size * 0.96, 0.0)) - thick * arm_taper;

    if (kind < 0.32) {
        let b1_x = size * (0.32 + 0.10 * h1.x);
        let b1_l = size * (0.30 + 0.14 * h2.x);
        d = min(d, seg_dist(wp, vec2<f32>(b1_x, 0.0), vec2<f32>(b1_x, 0.0) + dir60 * b1_l) - thick * 0.74);
        let b2_x = size * (0.58 + 0.10 * h2.x);
        let b2_l = size * (0.20 + 0.12 * h1.y);
        d = min(d, seg_dist(wp, vec2<f32>(b2_x, 0.0), vec2<f32>(b2_x, 0.0) + dir60 * b2_l) - thick * 0.64);
        let b3_x = size * 0.80;
        let b3_l = size * (0.11 + 0.06 * h1.x);
        d = min(d, seg_dist(wp, vec2<f32>(b3_x, 0.0), vec2<f32>(b3_x, 0.0) + dir60 * b3_l) - thick * 0.52);
    } else if (kind < 0.60) {
        let core_r = size * (0.22 + 0.10 * h2.x);
        let hex_d = max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - core_r;
        d = min(d, abs(hex_d) - thick * 0.72);
        let b1_x = size * 0.44;
        d = min(d, seg_dist(wp, vec2<f32>(b1_x, 0.0), vec2<f32>(b1_x, 0.0) + dir60 * (size * 0.30)) - thick * 0.68);
        let b2_x = size * 0.64;
        d = min(d, seg_dist(wp, vec2<f32>(b2_x, 0.0), vec2<f32>(b2_x, 0.0) + dir60 * (size * 0.22)) - thick * 0.60);
        let b3_x = size * 0.82;
        d = min(d, seg_dist(wp, vec2<f32>(b3_x, 0.0), vec2<f32>(b3_x, 0.0) + dir60 * (size * 0.12)) - thick * 0.50);
    } else if (kind < 0.82) {
        let core_r = size * (0.30 + 0.08 * h1.y);
        let hex_outer = max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - core_r;
        let hex_ring = abs(hex_outer + size * 0.06) - thick * 0.90;
        d = min(d, hex_ring);
        let inner_r = size * 0.16;
        d = min(d, max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - inner_r);
        let tip = wp - vec2<f32>(size * 0.86, 0.0);
        d = min(d, (abs(tip.x) * 0.85 + abs(tip.y) * 1.45) - size * 0.11);
    } else {
        let b1_x = size * 0.48;
        d = min(d, seg_dist(wp, vec2<f32>(b1_x, 0.0), vec2<f32>(b1_x, 0.0) + dir60 * (size * 0.22)) - thick * 0.62);
        let mid_r = size * 0.18;
        d = min(d, max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - mid_r);
        let tip = wp - vec2<f32>(size * 0.90, 0.0);
        d = min(d, (abs(tip.x) + abs(tip.y) * 1.55) - size * 0.10);
    }

    let edge_aa = aa * (1.0 + softness * 1.85);
    let crystal = smoothstep(edge_aa, -aa * 0.5, d);
    let ridge = exp(-abs(d) / max(thick * 0.85, 0.008)) * 0.25;
    let halo = exp(-r / max(size * 0.62, 0.01)) * 0.14;
    let bank_glint = pow(max(1.0 - abs(cos(flutter_t)), 0.0), 8.0) * 0.42;
    let glint = 0.78 + bank_glint + 0.12 * sin(t * (2.6 + h2.x * 2.2) + h1.y * 12.0);
    return clamp((crystal * 0.96 + ridge + halo * (0.45 + 0.55 * softness)) * glint, 0.0, 1.0);
}

fn snow_tuft(q: vec2<f32>, r2: f32, r: f32, h1: vec2<f32>, t: f32) -> f32 {
    if (r2 > r * r * 1.35) {
        return 0.0;
    }
    let d = sqrt(r2);
    let core = smoothstep(r * 0.82, r * 0.10, d);
    let halo = exp(-d / max(r * 0.52, 0.005)) * 0.36;
    let twinkle = 0.80 + 0.20 * sin(t * (2.1 + h1.x * 2.4) + h1.y * 15.0);
    return clamp((core * 0.84 + halo) * twinkle, 0.0, 1.0);
}

fn snow_layer(
    snow_uv: vec2<f32>,
    scale: f32,
    speed: f32,
    drift: f32,
    radius: f32,
    t: f32,
    seed: f32,
    mode: f32,
    occ: f32,
    softness: f32,
) -> f32 {
    let breeze = sin(t * 0.24 + seed * 0.9 + snow_uv.y * 0.85) * drift;
    let p = vec2<f32>(snow_uv.x * scale + breeze, snow_uv.y * scale - t * speed);
    let cell = floor(p);
    let f = fract(p) - 0.5;
    let h1 = snow_hash(cell + vec2<f32>(seed * 19.3, seed * 7.1));
    let h2 = snow_hash(cell + vec2<f32>(seed * 41.7 + 3.1, seed * 13.9 + 5.7));
    if (h2.x > occ) {
        return 0.0;
    }

    let sway_t = t * (0.72 + h1.x * 0.95) + h1.y * 6.2831853;
    let q = f - (h1 - 0.5) * 0.54 - vec2<f32>(sin(sway_t) * 0.16, cos(sway_t * 2.0) * 0.025);
    let r = radius * (0.64 + 0.50 * h1.y);
    let r2 = dot(q, q);
    let flake_r = r * 1.50;
    let is_tuft = mode > 1.5 || (mode > 0.5 && h2.y > 0.44);
    let bound_r = select(flake_r * 1.24, r * 1.18, is_tuft);
    if (r2 > bound_r * bound_r) {
        return 0.0;
    }
    let bright = 0.54 + 0.46 * h1.x;
    if (is_tuft) {
        return snow_tuft(q, r2, r, h1, t) * bright;
    }
    let aa = max(0.012, r * 0.13);
    return snowflake_crystal(q, r2, h1, h2, flake_r, t, aa, softness) * bright;
}

fn firework_burst(uv: vec2<f32>, center: vec2<f32>, phase: f32, rays: f32, radius_scale: f32) -> vec2<f32> {
    let life = fract(phase);
    let d_vec = uv - center;
    let dist = length(d_vec);
    let ang = atan2(d_vec.y, d_vec.x);
    let expand = pow(life, 0.55) * 0.34 * radius_scale;
    let band_w = max(0.022 * radius_scale, 0.012);
    let rr = (dist - expand) / band_w;
    let ring = exp(-rr * rr);
    let spoke = pow(0.5 + 0.5 * cos(ang * rays + life * 0.8), 6.0);
    let fade = smoothstep(0.0, 0.12, life) * (1.0 - smoothstep(0.45, 1.0, life));
    let core = exp(-dist * (16.0 / max(radius_scale, 0.45))) * (1.0 - smoothstep(0.0, 0.35, life)) * 0.7;
    return vec2<f32>(ring * (0.28 + 0.72 * spoke) * fade, core * fade);
}

fn flurry_layer(uv: vec2<f32>, t: f32, scale: f32, speed: f32, seed: f32, streak_len: f32, soft: f32) -> f32 {
    let ca = 0.9396926;
    let sa = -0.3420201;
    let ruv = vec2<f32>(uv.x * ca - uv.y * sa, uv.x * sa + uv.y * ca);
    let swirl = sin(ruv.x * 1.9 + t * 4.1 + seed) * 0.12 + cos(ruv.y * 3.1 - t * 2.8) * 0.06;
    let p = vec2<f32>(ruv.x * scale * 0.45 + t * speed, (ruv.y + swirl) * scale);
    let cell = floor(p);
    let f = fract(p) - 0.5;
    let h1 = snow_hash(cell + vec2<f32>(seed * 23.1, seed * 11.7));
    let h2 = snow_hash(cell + vec2<f32>(seed * 53.3 + 4.1, seed * 17.9 + 2.3));
    if (h2.x > 0.76) {
        return 0.0;
    }
    let q = f - (h1 - 0.5) * 0.48;
    let d_s = length(vec2<f32>(q.x / streak_len, q.y * (1.85 - 0.65 * soft)));
    let tail = smoothstep(0.32, 0.02, d_s) * smoothstep(-0.30, 0.12, -q.x / streak_len);
    let head = exp(-dot(q, q) * (42.0 - 18.0 * soft)) * 0.65;
    return clamp((tail * 0.72 + head) * (0.50 + 0.50 * h1.x), 0.0, 1.0);
}

@fragment
fn fs_snow(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let clipped = rect_clip(frag.xy);
    if (clipped <= 0.001) {
        discard;
    }

    let k = max(u.misc.w, 0.5);
    let res = max(u.rect.zw, vec2<f32>(1.0));
    let aspect = res.x / res.y;
    let local = (frag.xy - u.rect.xy) / res;
    let uv = vec2<f32>(local.x * aspect, local.y);
    let t = u.misc.z;
    let festive = u.p0.x;
    let strength = u.p0.y;
    let mode = u.p0.z;
    let density = select(1.0, u.p0.w, u.p0.w > 0.05);
    let is_light = u.view.w > 0.5;

    let res_pt = res / k;
    let is_mobile = res_pt.x < 640.0;
    let snow_unit = select(760.0, 620.0, is_mobile);
    let snow_uv = ((frag.xy - u.rect.xy) / k) / snow_unit;
    let r_mul = select(1.0, 0.82, is_mobile);

    let bp = u.p1.x;
    let blizz_on = u.p1.y;
    let active_puffs = i32(round(u.p2.w));
    let show_drift = u.p3.y > 0.5;

    let s1 = snow_layer(snow_uv, 13.5, 0.42, 0.24, 0.058 * r_mul, t, 1.0, mode, clamp(0.62 * density, 0.16, 1.0), 0.72) * 0.36;
    let s2 = snow_layer(snow_uv, 9.4, 0.62, 0.34, 0.072 * r_mul, t, 2.7, mode, clamp(0.56 * density, 0.14, 1.0), 0.28) * 0.56;
    let s3 = snow_layer(snow_uv, 6.8, 0.86, 0.44, 0.076 * r_mul, t, 5.1, mode, clamp(0.46 * density, 0.10, 0.94), 0.08) * 0.62;
    let s4 = snow_layer(snow_uv, 4.9, 1.12, 0.56, 0.088 * r_mul, t, 8.3, mode, clamp(0.24 * density, 0.05, 0.58), 0.0) * 0.64;

    let calm_reveal = select(1.0, smoothstep(0.18, 0.88, bp), blizz_on > 0.5);
    let snow = clamp(s1 + s2 + s3 + s4, 0.0, 1.0) * strength * calm_reveal;

    let snow_rgb = select(work(vec3<f32>(0.93, 0.97, 1.0)), work(vec3<f32>(0.42, 0.58, 0.80)), is_light);
    var alpha = snow * select(0.72, 0.44, is_light);
    var col = snow_rgb * alpha;

    if (show_drift) {
        let y_from_bottom = res.y - (frag.xy.y - u.rect.y);
        if (y_from_bottom < 42.0 * k) {
            let dt_s = textureSampleLevel(pyr, smp, vec2<f32>(clamp(local.x, 0.0, 1.0), 0.25), 0.0);
            let h_base = dt_s.x;
            let disturb = clamp(dt_s.y, 0.0, 1.0);
            if (h_base > 0.12 * k) {
                let lx = (frag.xy.x - u.rect.x) / k;
                let ripple = sin(lx * 0.055 + 0.8) * 0.85 + cos(lx * 0.14 - 1.3) * 0.48 + sin(lx * 0.29 + 2.1) * 0.22;
                let h_px = max(0.0, h_base + ripple * k * clamp(h_base / (6.0 * k), 0.0, 1.0));
                let sd = y_from_bottom - h_px;
                let drift_cov = smoothstep(1.35 * k, -0.85 * k, sd);
                if (drift_cov > 0.002) {
                    let depth_f = clamp(-sd / max(h_px, 2.0 * k), 0.0, 1.0);
                    let crest_band = exp(-depth_f * depth_f * 9.0);
                    let grain = blizz_noise(vec2<f32>(lx * 0.42, y_from_bottom / k * 0.52));
                    let glint_cell = hash21(floor(vec2<f32>(lx * 0.26, y_from_bottom / k * 0.26)));
                    let sparkle = pow(max(glint_cell, 0.0), 18.0) * (0.35 + 0.65 * sin(t * 3.8 + glint_cell * 24.0)) * (0.45 + 1.15 * disturb);
                    let crest_col = work(vec3<f32>(0.98, 0.99, 1.0));
                    let body_col = select(work(vec3<f32>(0.76, 0.86, 0.96)), work(vec3<f32>(0.72, 0.84, 0.95)), is_light);
                    let belly_col = select(work(vec3<f32>(0.54, 0.69, 0.86)), work(vec3<f32>(0.58, 0.74, 0.90)), is_light);
                    var d_rgb = mix(body_col, belly_col, smoothstep(0.32, 1.0, depth_f));
                    d_rgb = mix(d_rgb, crest_col, clamp(crest_band * 0.88 + grain * 0.14 + disturb * 0.25, 0.0, 1.0));
                    d_rgb = d_rgb + crest_col * sparkle * 0.55;
                    let d_a = drift_cov * select(0.95, 0.88, is_light);
                    col = d_rgb * d_a + col * (1.0 - d_a);
                    alpha = d_a + alpha * (1.0 - d_a);
                }
                let ao = smoothstep(5.5 * k, 0.0, sd) * step(0.0, sd) * select(0.22, 0.10, is_light);
                if (ao > 0.002) {
                    let ao_col = select(work(vec3<f32>(0.02, 0.06, 0.14)), work(vec3<f32>(0.24, 0.38, 0.56)), is_light);
                    col = col * (1.0 - ao) + ao_col * ao;
                    alpha = alpha + ao * (1.0 - alpha);
                }
            }
        }
    }

    if (active_puffs > 0) {
        let cap_n = min(active_puffs, 48);
        var puff_a = 0.0;
        let puff_col = select(work(vec3<f32>(0.96, 0.99, 1.0)), work(vec3<f32>(0.50, 0.66, 0.86)), is_light);
        for (var idx = 0; idx < cap_n; idx = idx + 1) {
            let pt = textureLoad(pyr, vec2<i32>(idx, 1), 0);
            if (pt.w > 0.004 && pt.z > 0.15) {
                let d_vec = frag.xy - (u.rect.xy + pt.xy * res);
                let rr2 = dot(d_vec, d_vec);
                let rad = max(pt.z * 1.15, 0.9 * k);
                let halo_r = rad * 1.6;
                if (rr2 < halo_r * halo_r) {
                    let d = sqrt(rr2);
                    let core = smoothstep(rad, rad * 0.18, d);
                    let glint_halo = exp(-d / max(rad * 0.55, 0.5)) * 0.28;
                    let shimmer = 0.78 + 0.22 * sin(t * 9.0 + f32(idx) * 3.7);
                    puff_a = puff_a + (core * 0.88 + glint_halo) * pt.w * shimmer;
                }
            }
        }
        let pa = clamp(puff_a, 0.0, 0.90);
        col = mix(col, puff_col, pa * 0.92) + puff_col * (pa * 0.12);
        alpha = clamp(alpha + pa * (1.0 - alpha), 0.0, 0.95);
    }

    if (blizz_on > 0.5) {
        let surge_in = smoothstep(0.0, 0.26, bp);
        let decay_out = 1.0 - smoothstep(0.42, 1.0, bp);
        let env = surge_in * decay_out;
        let wind_p = vec2<f32>(uv.x * 2.0 + bp * 6.8, uv.y * 2.9 - bp * 2.1);
        let warp = vec2<f32>(
            blizz_fbm(wind_p + vec2<f32>(1.4, 3.2)),
            blizz_fbm(wind_p * 1.32 + vec2<f32>(5.7 + bp * 2.8, 2.1 - bp * 1.3)),
        );
        let mist = blizz_fbm(wind_p * 1.48 + (warp - 0.5) * 2.4);
        let front = (1.0 - local.x) * 0.65 + local.y * 0.35 + (mist - 0.5) * 0.52;
        let sweep = bp * 1.72 - 0.28;
        let wf = (front - sweep) / 0.42;
        let bank = exp(-wf * wf) * env;
        let cloud = pow(smoothstep(0.28, 0.88, mist), 1.4) * (bank * 0.78 + env * 0.36);

        let f_t = bp * 3.4;
        let flurries = clamp(
            flurry_layer(uv, f_t, 14.0, 5.4, 1.7, 2.8, 0.65) * 0.55
                + flurry_layer(uv, f_t, 10.5, 4.3, 4.3, 2.4, 0.30) * 0.80
                + flurry_layer(uv, f_t, 7.2, 3.2, 8.9, 1.9, 0.12) * 0.85,
            0.0,
            1.35,
        ) * (bank * 0.85 + env * 0.55);

        let edge_d = length((local - 0.5) * vec2<f32>(1.6, 1.55));
        let breath = pow(smoothstep(0.45, 1.25, edge_d), 1.8) * smoothstep(0.25, 0.85, mist) * env * 0.52;

        let ice_white = work(vec3<f32>(0.95, 0.98, 1.0));
        let ice_mist = work(vec3<f32>(0.68, 0.84, 0.96));
        let b_alpha = clamp(cloud * 0.58 + flurries * 0.68 + breath * 0.38, 0.0, 0.92);
        let b_col = mix(ice_mist, ice_white, clamp(warp.x * 0.65 + 0.30, 0.0, 1.0)) * (cloud * 0.58)
            + ice_white * (flurries * 0.68)
            + ice_mist * (breath * 0.38);
        col = col + b_col;
        alpha = clamp(alpha + b_alpha, 0.0, 0.96);
    }

    if (festive > 0.01) {
        let fw_scale = clamp(aspect, 0.45, 1.0);
        let b1 = firework_burst(uv, vec2<f32>(aspect * 0.24, 0.28), t * 0.28 + 0.12, 16.0, fw_scale);
        let b2 = firework_burst(uv, vec2<f32>(aspect * 0.78, 0.24), t * 0.25 + 0.56, 14.0, fw_scale);
        let b3 = firework_burst(uv, vec2<f32>(aspect * 0.52, 0.19), t * 0.22 + 0.84, 18.0, fw_scale);
        let f_alpha = clamp((b1.x + b1.y + b2.x + b2.y + b3.x + b3.y) * 0.72, 0.0, 0.85) * festive;
        let f_col = (
            work(vec3<f32>(0.86, 0.95, 1.0)) * (b1.x + b1.y)
                + work(vec3<f32>(0.54, 0.86, 1.0)) * (b2.x + b2.y)
                + work(vec3<f32>(0.72, 0.66, 1.0)) * (b3.x + b3.y)
        ) * (festive * 0.72);
        col = col + f_col;
        alpha = clamp(alpha + f_alpha, 0.0, 0.92);
    }

    let out_a = clamp(alpha * clipped, 0.0, 1.0);
    if (out_a <= 0.002) {
        discard;
    }
    return vec4<f32>(min(max(col, vec3<f32>(0.0)) * clipped, vec3<f32>(out_a)), out_a);
}
