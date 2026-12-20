fn snow_hash(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(
        dot(p, vec2<f32>(127.1, 311.7)),
        dot(p, vec2<f32>(269.5, 183.3)),
    );
    return fract(sin(q) * 43758.5453);
}

fn seg_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

fn snowflake_alpha(q_in: vec2<f32>, h1: vec2<f32>, h2: vec2<f32>, size: f32, t: f32, aa: f32) -> f32 {
    let spin_dir = select(-1.0, 1.0, h2.y > 0.5);
    let rot = h1.x * 6.2831853 + t * (0.28 + 0.52 * h2.x) * spin_dir;
    let c = cos(rot);
    let s = sin(rot);
    let tilt = 0.78 + 0.22 * sin(t * (0.75 + h1.y * 0.9) + h2.x * 6.2831853);
    let q = vec2<f32>(q_in.x * c - q_in.y * s, (q_in.x * s + q_in.y * c) / tilt);

    let r = length(q);
    if (r > size * 1.18) {
        return 0.0;
    }

    let pi3 = 1.04719755;
    let pi6 = 0.52359878;
    let a0 = atan2(q.y, q.x);
    let folded = abs(a0 - pi3 * floor((a0 + pi6) / pi3));
    let wp = vec2<f32>(r * cos(folded), r * sin(folded));

    let thick = size * (0.048 + 0.026 * h1.y);
    var d = seg_dist(wp, vec2<f32>(0.0, 0.0), vec2<f32>(size * 0.96, 0.0)) - thick * (1.0 - 0.35 * clamp(wp.x / size, 0.0, 1.0));

    let dir60 = vec2<f32>(0.5, 0.8660254);

    let b1_x = size * (0.34 + 0.12 * h1.x);
    let b1_len = size * (0.28 + 0.16 * h2.x);
    let d_b1 = seg_dist(wp, vec2<f32>(b1_x, 0.0), vec2<f32>(b1_x, 0.0) + dir60 * b1_len) - thick * 0.78;
    d = min(d, d_b1);

    let b2_x = size * (0.62 + 0.12 * h2.x);
    let b2_len = size * (0.18 + 0.14 * h1.y);
    let d_b2 = seg_dist(wp, vec2<f32>(b2_x, 0.0), vec2<f32>(b2_x, 0.0) + dir60 * b2_len) - thick * 0.68;
    d = min(d, d_b2);

    if (h2.y > 0.42) {
        let b3_x = size * 0.82;
        let b3_len = size * (0.10 + 0.07 * h1.x);
        let d_b3 = seg_dist(wp, vec2<f32>(b3_x, 0.0), vec2<f32>(b3_x, 0.0) + dir60 * b3_len) - thick * 0.56;
        d = min(d, d_b3);
    }

    let core_r = size * (0.15 + 0.19 * fract(h1.x * 3.7 + h2.y * 2.3));
    let hex_d = max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - core_r;
    if (h1.y > 0.38) {
        d = min(d, abs(hex_d) - thick * 0.68);
    } else {
        d = min(d, hex_d);
    }

    if (h1.x > 0.45) {
        let tip = wp - vec2<f32>(size * 0.90, 0.0);
        let diamond = (abs(tip.x) + abs(tip.y) * 1.45) - size * 0.095;
        d = min(d, diamond);
    }

    let crystal = smoothstep(aa, -aa * 0.55, d);
    let glint = 0.76 + 0.24 * sin(t * (2.2 + h2.x * 2.4) + h1.y * 12.0);
    return crystal * glint;
}

fn snow_layer(uv: vec2<f32>, local_y: f32, scale: f32, speed: f32, drift: f32, radius: f32, t: f32, seed: f32, mode: f32, occ: f32) -> f32 {
    let p = vec2<f32>(
        uv.x * scale + sin(t * 0.38 + seed + uv.y * 1.35) * drift,
        uv.y * scale - t * speed,
    );
    let cell = floor(p);
    let f = fract(p) - 0.5;
    let h1 = snow_hash(cell + vec2<f32>(seed * 19.3, seed * 7.1));
    let h2 = snow_hash(cell + vec2<f32>(seed * 41.7 + 3.1, seed * 13.9 + 5.7));

    if (h2.x > occ) {
        return 0.0;
    }

    let jitter = (h1 - 0.5) * 0.54;
    let sway = vec2<f32>(sin(t * (0.85 + h1.x * 1.05) + h1.y * 6.2831) * 0.13, 0.0);
    let q = f - jitter - sway;
    let r = radius * (0.62 + 0.52 * h1.y);
    let bright = 0.50 + 0.50 * h1.x;

    let orb = smoothstep(r, r * 0.18, length(q));

    if (mode > 1.5) {
        return orb * bright;
    }

    let aa = max(0.014, r * 0.14);
    let flake_r = r * 1.48;

    if (mode > 0.5) {
        let morph_f = smoothstep(0.56, 0.78, local_y + (h1.x - 0.5) * 0.08);
        if (morph_f <= 0.001) {
            return orb * bright;
        }
        let grow = mix(0.42, 1.0, morph_f);
        let flake = snowflake_alpha(q, h1, h2, flake_r * grow, t, aa);
        let shimmer = sin(morph_f * 3.14159265) * 0.30 * exp(-length(q) / max(r * 0.85, 0.01));
        return clamp(mix(orb, flake, morph_f) + shimmer, 0.0, 1.0) * bright;
    }

    let flake = snowflake_alpha(q, h1, h2, flake_r, t, aa);
    return flake * bright;
}

fn firework_burst(uv: vec2<f32>, center: vec2<f32>, phase: f32, rays: f32) -> vec2<f32> {
    let life = fract(phase);
    let d_vec = uv - center;
    let dist = length(d_vec);
    let ang = atan2(d_vec.y, d_vec.x);
    let expand = pow(life, 0.55) * 0.34;
    let ring = exp(-pow((dist - expand) / 0.022, 2.0));
    let spoke = pow(0.5 + 0.5 * cos(ang * rays + life * 0.8), 6.0);
    let fade = smoothstep(0.0, 0.12, life) * (1.0 - smoothstep(0.45, 1.0, life));
    let core = exp(-dist * 16.0) * (1.0 - smoothstep(0.0, 0.35, life)) * 0.7;
    let sparks = ring * (0.28 + 0.72 * spoke) * fade;
    return vec2<f32>(sparks, core * fade);
}

fn blizz_hash1(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453123);
}

fn blizz_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = blizz_hash1(i);
    let b = blizz_hash1(i + vec2<f32>(1.0, 0.0));
    let c = blizz_hash1(i + vec2<f32>(0.0, 1.0));
    let d = blizz_hash1(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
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

fn gale_layer(uv: vec2<f32>, t: f32, scale: f32, speed: f32, seed: f32, stretch: f32) -> f32 {
    let ang = -0.44;
    let ca = cos(ang);
    let sa = sin(ang);
    let ruv = vec2<f32>(uv.x * ca - uv.y * sa, uv.x * sa + uv.y * ca);
    let swirl = sin(ruv.x * 2.4 + t * 5.2 + seed) * 0.14;
    let p = vec2<f32>(ruv.x * scale * 0.42 + t * speed, (ruv.y + swirl) * scale);
    let cell = floor(p);
    let f = fract(p) - 0.5;
    let h1 = snow_hash(cell + vec2<f32>(seed * 23.1, seed * 11.7));
    let h2 = snow_hash(cell + vec2<f32>(seed * 53.3 + 4.1, seed * 17.9 + 2.3));
    if (h2.x > 0.78) {
        return 0.0;
    }
    let q = f - (h1 - 0.5) * 0.48;
    let d_streak = length(vec2<f32>(q.x / stretch, q.y * 2.2));
    let streak = smoothstep(0.24, 0.02, d_streak);
    let spark = smoothstep(0.11, 0.01, length(q * vec2<f32>(1.1, 1.6))) * (0.6 + 0.4 * sin(t * 14.0 + h2.y * 24.0));
    return clamp(streak * 0.75 + spark * 0.65, 0.0, 1.0) * (0.55 + 0.45 * h1.x);
}

@fragment
fn fs_snow(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let clipped = rect_clip(frag.xy);
    if (clipped <= 0.0) { discard; }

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

    let occ1 = clamp(0.60 * density, 0.16, 1.0);
    let occ2 = clamp(0.55 * density, 0.14, 1.0);
    let occ3 = clamp(0.45 * density, 0.10, 0.94);

    let s1 = snow_layer(uv, local.y, 12.2, 0.48, 0.28, 0.068, t, 1.0, mode, occ1) * 0.44;
    let s2 = snow_layer(uv, local.y, 8.4, 0.72, 0.38, 0.080, t, 2.7, mode, occ2) * 0.62;
    let s3 = snow_layer(uv, local.y, 6.8, 0.94, 0.46, 0.076, t, 5.1, mode, occ3) * 0.56;
    var s4 = 0.0;
    if (density > 1.2) {
        let extra = clamp((density - 1.2) * 1.4, 0.0, 1.0);
        s4 = snow_layer(uv, local.y, 10.1, 0.60, 0.34, 0.074, t, 8.3, mode, 0.72 * extra) * 0.52 * extra;
    }
    let bp = u.p1.x;
    let blizz_on = u.p1.y;
    let front = (1.0 - local.x) * 0.65 + local.y * 0.35;
    let sweep = bp * 1.65 - 0.25;
    let calm_reveal = select(1.0, smoothstep(front - 0.20, front + 0.16, sweep), blizz_on > 0.5);
    let snow = clamp(s1 + s2 + s3 + s4, 0.0, 1.0) * strength * calm_reveal;

    let snow_rgb = select(work(vec3<f32>(0.90, 0.96, 1.0)), work(vec3<f32>(0.36, 0.54, 0.76)), is_light);
    var col = snow_rgb * snow;
    var alpha = snow * select(0.66, 0.42, is_light);

    if (blizz_on > 0.5) {
        let env = smoothstep(0.0, 0.10, bp) * (1.0 - smoothstep(0.56, 1.0, bp));
        let wall = exp(-pow((front - sweep) / 0.34, 2.0)) * env;
        let surge = wall * 0.85 + env * 0.35;

        let wind_p = vec2<f32>(uv.x * 2.1 + bp * 5.6, uv.y * 3.4 - bp * 2.2);
        let warp = vec2<f32>(
            blizz_fbm(wind_p + vec2<f32>(1.4, 3.2)),
            blizz_fbm(wind_p * 1.35 + vec2<f32>(5.7, 2.1) + vec2<f32>(bp * 2.4, -bp * 1.2)),
        );
        let mist_n = blizz_fbm(wind_p * 1.45 + (warp - 0.5) * 2.1);
        let ribbon = pow(smoothstep(0.32, 0.88, mist_n), 1.45) * surge;

        let g1 = gale_layer(uv, bp * 2.45, 11.5, 5.2, 1.7, 2.8);
        let g2 = gale_layer(uv, bp * 2.45, 17.0, 7.6, 4.3, 3.4) * 0.85;
        let g3 = gale_layer(uv, bp * 2.45, 7.5, 4.0, 8.9, 2.2) * 0.95;
        let squall = clamp(g1 + g2 + g3, 0.0, 1.35) * (wall * 0.95 + env * 0.45);

        let edge_d = max(abs(local.x - 0.5) * 2.0, abs(local.y - 0.5) * 2.0);
        let frost_rim = pow(smoothstep(0.45, 1.02, edge_d), 2.0) * smoothstep(0.28, 0.85, mist_n) * env * 0.65;

        let shock = exp(-pow((front - sweep) / 0.11, 2.0)) * env;

        let ice_white = work(vec3<f32>(0.93, 0.98, 1.0));
        let ice_cyan = work(vec3<f32>(0.50, 0.85, 1.0));
        let ice_aurora = work(vec3<f32>(0.74, 0.70, 1.0));

        let mist_col = mix(ice_cyan, ice_white, clamp(warp.x * 0.75 + 0.25, 0.0, 1.0));
        let aurora_mix = mix(ice_cyan, ice_aurora, clamp(local.x * 0.6 + warp.y * 0.4, 0.0, 1.0));

        let blizz_col = mist_col * ribbon * 0.78
            + ice_white * squall * 0.96
            + aurora_mix * shock * 0.58
            + ice_cyan * frost_rim * 0.55;
        let blizz_a = clamp(ribbon * 0.54 + squall * 0.72 + shock * 0.36 + frost_rim * 0.42, 0.0, 0.92);

        col = col + blizz_col;
        alpha = clamp(alpha + blizz_a, 0.0, 0.95);
    }

    if (festive > 0.01) {
        let b1 = firework_burst(uv, vec2<f32>(aspect * 0.24, 0.28), t * 0.28 + 0.12, 16.0);
        let b2 = firework_burst(uv, vec2<f32>(aspect * 0.78, 0.24), t * 0.25 + 0.56, 14.0);
        let b3 = firework_burst(uv, vec2<f32>(aspect * 0.52, 0.19), t * 0.22 + 0.84, 18.0);
        let pearl = work(vec3<f32>(0.86, 0.95, 1.0));
        let ice = work(vec3<f32>(0.54, 0.86, 1.0));
        let aurora = work(vec3<f32>(0.72, 0.66, 1.0));
        let fw_col = pearl * (b1.x + b1.y) + ice * (b2.x + b2.y) + aurora * (b3.x + b3.y);
        let fw_a = clamp((b1.x + b1.y + b2.x + b2.y + b3.x + b3.y) * 0.72, 0.0, 0.85) * festive;
        col = col + fw_col * festive * 0.85;
        alpha = clamp(alpha + fw_a, 0.0, 0.92);
    }

    if (alpha <= 0.002) { discard; }
    let a = alpha * clipped;
    return vec4<f32>(max(col, vec3<f32>(0.0)) * a, a);
}
