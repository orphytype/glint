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
    return textureSampleLevel(noise_lut, noise_smp, p * (1.0 / 16.0), 0.0).r;
}

fn blizz_fbm(p_in: vec2<f32>) -> f32 {
    let s0 = textureSampleLevel(noise_lut, noise_smp, p_in * (1.0 / 16.0), 0.0);
    let p2 = vec2<f32>(p_in.x * 2.62 - p_in.y * 1.91, p_in.x * 1.91 + p_in.y * 2.62) + vec2<f32>(27.4, 18.4);
    let s1 = textureSampleLevel(noise_lut, noise_smp, p2 * (1.0 / 16.0), 0.0).r;
    return s0.r * 0.52 + s0.a * 0.26 + s1 * 0.13;
}

fn snowflake_crystal(q_in: vec2<f32>, r2: f32, h1: vec2<f32>, h2: vec2<f32>, size: f32, t: f32, aa: f32, softness: f32) -> f32 {
    let max_r = size * 1.24;
    if (r2 > max_r * max_r) {
        return 0.0;
    }
    let spin_dir = select(-1.0, 1.0, h2.y > 0.5);
    let flutter_t = t * (0.68 + 0.54 * h2.x) + h1.y * 6.2831853;
    let cos_fl = abs(cos(flutter_t));
    let rot = h1.x * 6.2831853 + t * (0.18 + 0.36 * h2.x) * spin_dir + sin(flutter_t) * 0.24;
    let c = cos(rot);
    let s = sin(rot);
    let bank = 0.48 + 0.52 * cos_fl;
    let q = vec2<f32>(q_in.x * c - q_in.y * s, (q_in.x * s + q_in.y * c) / bank);

    let r = length(q);
    if (r > size * 1.18) {
        return 0.0;
    }

    var wp = abs(q);
    if (wp.y * 1.7320508 > wp.x) {
        wp = vec2<f32>(0.5 * wp.x + 0.8660254 * wp.y, abs(-0.8660254 * wp.x + 0.5 * wp.y));
    }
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
    let ridge = exp2(-abs(d) / max(thick * 0.59, 0.006)) * 0.25;
    let halo = exp2(-r / max(size * 0.43, 0.01)) * 0.14;
    let bg = max(1.0 - cos_fl, 0.0);
    let bg2 = bg * bg;
    let bg4 = bg2 * bg2;
    let bank_glint = bg4 * bg4 * 0.42;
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

    let r = radius * (0.64 + 0.50 * h1.y);
    let flake_r = r * 1.50;
    let is_tuft = mode > 1.5 || (mode > 0.5 && h2.y > 0.44);
    let bound_r = select(flake_r * 1.24, r * 1.18, is_tuft);
    let q0 = f - (h1 - 0.5) * 0.54;
    if (abs(q0.x) > bound_r + 0.165 || abs(q0.y) > bound_r + 0.03) {
        return 0.0;
    }

    let sway_t = t * (0.72 + h1.x * 0.95) + h1.y * 6.2831853;
    let q = q0 - vec2<f32>(sin(sway_t) * 0.16, cos(sway_t * 2.0) * 0.025);
    let r2 = dot(q, q);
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

fn squall_layer(
    uv: vec2<f32>,
    t: f32,
    scale: f32,
    speed: f32,
    seed: f32,
    occ: f32,
    streak_len: f32,
    width: f32,
    glint_boost: f32,
) -> f32 {
    let ca = 0.9455186;
    let sa = -0.3255682;
    let ruv = vec2<f32>(uv.x * ca - uv.y * sa, uv.x * sa + uv.y * ca);
    let gust_arc = sin(ruv.x * 1.45 - t * 2.1 + seed) * 0.068 + cos(ruv.y * 2.5 + t * 1.5 + seed * 0.7) * 0.032;
    let p = vec2<f32>(ruv.x * scale + t * speed, (ruv.y + gust_arc) * scale * 1.38);
    let base_cell = floor(p);

    var acc = 0.0;
    for (var ox = -1; ox <= 1; ox = ox + 1) {
        let cell = base_cell + vec2<f32>(f32(ox), 0.0);
        let h1 = snow_hash(cell + vec2<f32>(seed * 23.1, seed * 11.7));
        let h2 = snow_hash(cell + vec2<f32>(seed * 53.3 + 4.1, seed * 17.9 + 2.3));
        if (h2.x > occ) {
            continue;
        }
        let head = cell + vec2<f32>(0.5) + (h1 - 0.5) * vec2<f32>(0.70, 0.76);
        let q = p - head;
        let len = streak_len * (0.55 + 0.65 * h2.y);
        if (q.x < -width * 2.2 || q.x > len + width * 1.5 || abs(q.y) > width * 3.2) {
            continue;
        }

        let u_seg = clamp(q.x / max(len, 0.01), 0.0, 1.0);
        let rad_y = width * (1.0 - 0.62 * u_seg);
        let dy = q.y / max(rad_y, 0.002);
        let front_cap = smoothstep(-width * 1.35, width * 0.15, q.x);
        let tail_taper = pow(1.0 - u_seg, 1.55);
        let needle = exp(-dy * dy * 2.9) * front_cap * tail_taper;

        let head_r2 = (q.x * q.x + q.y * q.y * 1.5) / max(width * width * 1.35, 1e-4);
        let core = exp(-head_r2);
        let ts = max(sin(t * (7.5 + 6.0 * h2.y) + h1.y * 19.0), 0.0);
        let ts2 = ts * ts;
        let twinkle = 0.64 + 0.36 * h1.x + glint_boost * (ts2 * ts2 * ts2);
        acc = acc + (needle * 0.80 + core * 0.62) * twinkle;
    }
    return clamp(acc, 0.0, 1.25);
}

fn squall_hero_flakes(uv: vec2<f32>, t: f32, seed: f32) -> f32 {
    let ca = 0.9335804;
    let sa = -0.3583679;
    let ruv = vec2<f32>(uv.x * ca - uv.y * sa, uv.x * sa + uv.y * ca);
    let arc = sin(ruv.x * 1.2 - t * 2.6 + seed) * 0.09;
    let p = vec2<f32>(ruv.x * 5.8 + t * 14.5, (ruv.y + arc) * 6.8);
    let base_cell = floor(p);

    var acc = 0.0;
    for (var ox = -1; ox <= 1; ox = ox + 1) {
        let cell = base_cell + vec2<f32>(f32(ox), 0.0);
        let h1 = snow_hash(cell + vec2<f32>(seed * 31.7, seed * 19.3));
        let h2 = snow_hash(cell + vec2<f32>(seed * 67.1, seed * 13.1));
        if (h2.x > 0.34) {
            continue;
        }
        let pos = cell + vec2<f32>(0.5) + (h1 - 0.5) * vec2<f32>(0.62, 0.66);
        let q = p - pos;
        let sz = 0.058 + 0.048 * h1.y;
        if (q.x < -sz * 2.5 || q.x > sz * 6.5 || abs(q.y) > sz * 2.5) {
            continue;
        }
        let r2 = dot(q, q);
        let body = smoothstep(sz * 1.05, sz * 0.16, sqrt(r2));
        let u_tail = clamp(q.x / (sz * 5.2), 0.0, 1.0);
        let tail_y = q.y / max(sz * (0.72 - 0.48 * u_tail), 0.002);
        let tail = exp(-tail_y * tail_y * 2.6) * smoothstep(-sz * 0.4, sz * 0.4, q.x) * pow(1.0 - u_tail, 1.9) * 0.62;
        let gs = max(sin(t * (9.0 + 5.0 * h2.y) + h1.x * 23.0), 0.0);
        let gs2 = gs * gs;
        let glint = 0.72 + 0.48 * (gs2 * gs2 * gs);
        acc = acc + (body * 0.92 + tail) * glint;
    }
    return clamp(acc, 0.0, 1.2);
}

@fragment
fn fs_snow(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let clipped = rect_clip(frag.xy);
    if (clipped <= 0.001) {
        discard;
    }

    let k = max(u.misc.w, 0.25);
    let res = max(u.rect.zw, vec2<f32>(1.0));
    let aspect = res.x / res.y;
    let local = (frag.xy - u.rect.xy) / res;
    let uv = vec2<f32>(local.x * aspect, local.y);
    let t = u.misc.z;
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

    let calm_reveal = select(1.0, smoothstep(0.18, 0.88, bp), blizz_on > 0.5);
    let snow_weight = strength * calm_reveal;
    if (snow_weight <= 0.001 && active_puffs <= 0 && blizz_on <= 0.5) {
        discard;
    }
    var snow = 0.0;
    if (snow_weight > 0.001) {
        let s1 = snow_layer(snow_uv, 13.5, 0.42, 0.24, 0.058 * r_mul, t, 1.0, 2.0, clamp(0.62 * density, 0.16, 1.0), 0.72) * 0.36;
        let s2 = snow_layer(snow_uv, 9.4, 0.62, 0.34, 0.072 * r_mul, t, 2.7, mode, clamp(0.56 * density, 0.14, 1.0), 0.28) * 0.56;
        let s3 = snow_layer(snow_uv, 6.8, 0.86, 0.44, 0.076 * r_mul, t, 5.1, mode, clamp(0.46 * density, 0.10, 0.94), 0.08) * 0.62;
        let s4 = snow_layer(snow_uv, 4.9, 1.12, 0.56, 0.088 * r_mul, t, 8.3, mode, clamp(0.24 * density, 0.05, 0.58), 0.0) * 0.64;
        snow = clamp(s1 + s2 + s3 + s4, 0.0, 1.0) * snow_weight;
    }

    let snow_rgb = select(work(vec3<f32>(0.93, 0.97, 1.0)), work(vec3<f32>(0.42, 0.58, 0.80)), is_light);
    var alpha = snow * select(0.72, 0.44, is_light);
    var col = snow_rgb * alpha;

    if (active_puffs > 0 && frag.xy.x >= u.p3.x && frag.xy.x <= u.p3.z && frag.xy.y >= u.p3.y && frag.xy.y <= u.p3.w) {
        let cap_n = min(active_puffs, 48);
        var puff_a = 0.0;
        let puff_col = select(work(vec3<f32>(0.96, 0.99, 1.0)), work(vec3<f32>(0.50, 0.66, 0.86)), is_light);
        for (var idx = 0; idx < cap_n; idx = idx + 1) {
            let pt = textureLoad(pyr, vec2<i32>(idx, 0), 0);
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
        let surge_in = smoothstep(0.0, 0.18, bp);
        let decay_out = 1.0 - smoothstep(0.46, 1.0, bp);
        let env = surge_in * decay_out;

        let ca = 0.9455186;
        let sa = -0.3255682;
        let ruv = vec2<f32>(uv.x * ca - uv.y * sa, uv.x * sa + uv.y * ca);
        let drift_p = vec2<f32>(ruv.x * 0.95 + bp * 6.4, ruv.y * 3.4 - bp * 0.9);
        let warp = blizz_fbm(drift_p + vec2<f32>(2.1, 4.7));
        let spindrift_raw = blizz_fbm(vec2<f32>(drift_p.x * 1.15 + warp * 1.35, drift_p.y * 1.55 + (warp - 0.5) * 1.1));

        let front = (1.0 - local.x) * 0.72 + local.y * 0.28 + (spindrift_raw - 0.5) * 0.22;
        let sweep = bp * 1.78 - 0.24;
        let wf = (front - sweep) / 0.36;
        let bank = exp(-wf * wf) * env;
        let gust_strength = clamp(bank * 0.88 + env * 0.42, 0.0, 1.0);

        let f_t = bp * 2.70;
        let far_dust = squall_layer(uv, f_t, 26.0, 9.5, 1.3, 0.72, 0.55, 0.055, 0.12) * 0.36;
        let mid_fine = squall_layer(uv, f_t, 17.5, 12.8, 4.1, 0.68, 0.78, 0.052, 0.22) * 0.62;
        let near_fast = squall_layer(uv, f_t, 11.2, 16.5, 7.9, 0.58, 0.92, 0.048, 0.38) * 0.84;
        let hero_flakes = squall_hero_flakes(uv, f_t, 12.7) * 0.88;
        let driven_snow = clamp(far_dust + mid_fine + near_fast + hero_flakes, 0.0, 1.35) * gust_strength;

        let wisps = pow(smoothstep(0.46, 0.90, spindrift_raw), 1.65) * (bank * 0.28 + env * 0.10);

        let edge_d = length((local - 0.5) * vec2<f32>(1.68, 1.62));
        let rim = pow(smoothstep(0.58, 1.28, edge_d), 2.1) * (0.45 + 0.55 * spindrift_raw) * env * 0.26;

        let ice_white = select(work(vec3<f32>(0.96, 0.99, 1.0)), work(vec3<f32>(0.36, 0.52, 0.76)), is_light);
        let ice_wisp = select(work(vec3<f32>(0.76, 0.89, 1.0)), work(vec3<f32>(0.56, 0.72, 0.90)), is_light);
        let b_snow_a = clamp(driven_snow * select(0.86, 0.62, is_light), 0.0, 0.92);
        let b_wisp_a = clamp(wisps * select(0.75, 0.45, is_light) + rim * select(0.65, 0.35, is_light), 0.0, 0.34);
        let b_alpha = clamp(b_snow_a + b_wisp_a * (1.0 - b_snow_a), 0.0, 0.94);
        let b_col = ice_white * b_snow_a + ice_wisp * (b_wisp_a * (1.0 - b_snow_a * 0.55));
        col = col + b_col;
        alpha = clamp(alpha + b_alpha * (1.0 - alpha * 0.35), 0.0, 0.96);
    }

    let out_a = clamp(alpha * clipped, 0.0, 1.0);
    if (out_a <= 0.002) {
        discard;
    }
    return vec4<f32>(min(max(col, vec3<f32>(0.0)) * clipped, vec3<f32>(out_a)), out_a);
}
