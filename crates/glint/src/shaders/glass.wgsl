// ---- glass: frost black + liquid glass optics -------------------------------------------------
// Circular-arc bezel refraction, smooth bicubic frost, subtle depth sheen, and a rock-steady
// studio directional rim light with zero hover jitter.

fn ice_hash(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453123);
}

fn ice_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = ice_hash(i);
    let b = ice_hash(i + vec2<f32>(1.0, 0.0));
    let c = ice_hash(i + vec2<f32>(0.0, 1.0));
    let d = ice_hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn ice_fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var pos = p;
    let rot = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    for (var i = 0; i < 4; i = i + 1) {
        v = v + a * ice_noise(pos);
        pos = rot * pos * 2.05 + vec2<f32>(17.3, 9.2);
        a = a * 0.5;
    }
    return v;
}

fn sdq(q: vec2<f32>) -> f32 {
    return sd_rounded(q, u.rect.zw * 0.5, u.radii);
}

fn grade(c: vec3<f32>) -> vec3<f32> {
    var col = c;
    let l = luma(col);
    col = mix(vec3<f32>(l), col, u.p1.y);
    let wp = u.p1.x;
    if (wp != 0.0) {
        col = mix(col, select(vec3<f32>(0.0), vec3<f32>(1.0), wp > 0.0), abs(wp));
    }
    if (u.p1.z != 0.0) {
        col = clamp((col - 0.5) * (1.0 + u.p1.z) + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return col;
}

@fragment
fn fs_glass(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let half = u.rect.zw * 0.5;
    let center = u.rect.xy + half;
    let q = p - center;
    let sd = sdq(q);
    let clipped = rect_clip(p);
    let cov = clamp(0.5 - sd, 0.0, 1.0) * clipped;
    if (cov <= 0.0) { discard; }

    let dist = max(-sd, 0.0);
    let e = 1.0;
    let grad = vec2<f32>(
        sdq(q + vec2<f32>(e, 0.0)) - sdq(q - vec2<f32>(e, 0.0)),
        sdq(q + vec2<f32>(0.0, e)) - sdq(q - vec2<f32>(0.0, e)),
    ) * (0.5 / e);
    let gl = length(grad);
    let n2 = grad / max(gl, 1e-4);

    // Circular-arc bezel refraction: bends smoothly right at the rim and flattens cleanly inside.
    var disp = vec2<f32>(0.0);
    let width = max(u.p0.y, 1.0);
    if (dist < width && u.p0.x != 0.0) {
        let x = clamp(dist / width, 0.0, 1.0);
        let pull = max(1.0 - sqrt((2.0 - x) * x), 0.0);
        let mag = pull * min(abs(u.p0.x), min(u.rect.z, u.rect.w) * 0.45) * sign(u.p0.x);
        disp = -n2 * smoother(gl / 0.5) * mag;
    }
    let ice_surf = u.p4.z;
    var ice_nrm = vec2<f32>(0.0);
    var ice_bloom = 0.0;
    var ice_vein = 0.0;
    var ice_glint = 0.0;
    if (ice_surf > 0.001) {
        let uv = (q / max(min(half.x, half.y), 1.0)) * 2.6;
        let w1 = vec2<f32>(ice_fbm(uv + vec2<f32>(1.7, 3.1)), ice_fbm(uv + vec2<f32>(5.2, 1.3)));
        let warped = uv + (w1 - 0.5) * 1.35;
        let h0 = ice_fbm(warped);
        let hx = ice_fbm(warped + vec2<f32>(0.06, 0.0));
        let hy = ice_fbm(warped + vec2<f32>(0.0, 0.06));
        ice_nrm = vec2<f32>(hx - h0, hy - h0) * 14.0;
        let fine = ice_fbm(warped * 2.4 + w1 * 1.8);
        ice_bloom = smoothstep(0.28, 0.82, h0 * 0.65 + fine * 0.45);
        ice_vein = pow(1.0 - abs(fine * 2.0 - 1.0), 4.0) * smoothstep(0.32, 0.78, h0);
        let sp = q / max(k, 0.5);
        let spark_n = ice_noise(sp * 0.14 + w1 * 4.0);
        ice_glint = pow(max(spark_n, 0.0), 14.0) * (0.6 + 0.4 * sin(u.p4.y * 1.9 + sp.x * 0.08 + sp.y * 0.06));
        disp = disp + ice_nrm * (6.5 * k * ice_surf);
    }
    let rc = p + disp;
    // Convert layer-local coordinates to window coordinates so backdrop sampling stays locked
    // even while the glass element animates inside an isolated layer.
    let wp = rc + u.misc.xy;

    let corner = abs((q.x * q.y) / max(half.x * half.y, 1.0));
    let ca = disp * u.p0.z * (0.45 + 0.75 * corner);
    let sigma = u.p0.w;
    var col: vec3<f32>;
    if (sigma < 0.0) {
        col = work(u.tint.rgb);
    } else {
        col = soften(bd, pyr, wp, sigma);
        if (u.p0.z > 0.0 && dot(ca, ca) > 0.25) {
            col.r = soften(bd, pyr, wp + ca, sigma).r;
            col.b = soften(bd, pyr, wp - ca, sigma).b;
        }
    }

    let is_light = u.view.w > 0.5;
    col = grade(col);
    let tint_rgb = select(work(u.tint.rgb), work(vec3<f32>(0.99, 0.99, 1.0)), is_light);
    col = mix(col, tint_rgb, select(u.tint.a, clamp(u.tint.a + 0.14, 0.0, 0.94), sigma < 0.0));

    // Gentle optical depth: velvety top atmospheric sheen and soft inner bevel lift.
    let white = work(vec3<f32>(1.0));
    let ny = clamp(q.y / max(half.y, 1.0), -1.0, 1.0);
    let top_sheen = (1.0 - smoothstep(-1.0, 0.25, ny)) * u.p1.w;
    let bevel = 1.0 - smoother(dist / max(width * 1.15, 1.0));
    let lift = u.p1.w * bevel * bevel;
    if (is_light) {
        col = col + (white - col) * (lift * 0.26 + top_sheen * 0.16);
    } else {
        col = col * (1.0 + lift * 0.60) + white * (lift * 0.055 + top_sheen * 0.065);
    }

    // Minimalist studio glass rim: smooth luminous top-edge key highlight + gentle wraparound.
    let rim_w = u.p2.w * k;
    if (rim_w > 0.0) {
        let ldir = normalize(vec2<f32>(-0.35, -0.94));
        let align = dot(n2, ldir);
        let key_side = clamp(align, 0.0, 1.0);
        let echo_side = clamp(-align, 0.0, 1.0);
        let directional = pow(key_side, 1.50) + pow(echo_side, 1.85) * 0.42;

        // Smooth antialiased inner falloff at a fixed physical rim thickness (no subpixel crawling).
        let eff_w = max(rim_w * 1.05, 1.0);
        let edge_line = 1.0 - smoother(dist / eff_w);

        let up = clamp(0.5 - 0.5 * n2.y, 0.0, 1.0);
        let nrm = normalize(vec3<f32>(-n2.x, -n2.y, 1.20));
        let spec_hit = pow(max(dot(nrm, normalize(vec3<f32>(-ldir, 0.88))), 0.0), max(u.p2.y, 1.0))
            + pow(max(dot(nrm, normalize(vec3<f32>(ldir, 0.88))), 0.0), max(u.p2.y, 1.0)) * 0.35;

        if (is_light) {
            let hair = edge_line * (0.095 + 0.045 * (1.0 - up));
            col = mix(col, vec3<f32>(0.0), hair);
            let shine = clamp((directional * 0.40 + spec_hit * u.p2.x) * edge_line, 0.0, 0.26);
            col = mix(col, white, shine);
        } else {
            let base_rim = u.p2.z * edge_line * (0.50 + 0.50 * up);
            let shine = (directional * u.p2.x * 0.78 + spec_hit * u.p2.x * 0.45) * edge_line;
            let rim = clamp(base_rim + shine, 0.0, 0.30);
            col = mix(col, white, rim);
        }
    }

    // Full-surface organic frosted glacier ice when requested (e.g. New Year greeting card).
    if (ice_surf > 0.001) {
        let radial = length(q / max(half, vec2<f32>(1.0)));
        let edge_thick = smoothstep(0.22, 1.18, radial);
        let surface_n = normalize(vec3<f32>(-ice_nrm.x, -ice_nrm.y, 1.35));
        let key_l = normalize(vec3<f32>(-0.42, -0.78, 0.92));
        let rim_l = normalize(vec3<f32>(0.55, 0.62, 0.72));
        let spec1 = pow(max(dot(surface_n, key_l), 0.0), 18.0);
        let spec2 = pow(max(dot(surface_n, rim_l), 0.0), 10.0) * 0.45;
        let glacier_deep = work(vec3<f32>(0.09, 0.18, 0.31));
        let glacier_mist = work(vec3<f32>(0.62, 0.85, 0.98));
        let glacier_hi = work(vec3<f32>(0.88, 0.96, 1.0));
        let frost_cover = (0.14 + 0.24 * edge_thick) * ice_bloom * ice_surf;
        if (is_light) {
            col = mix(col, work(vec3<f32>(0.76, 0.91, 0.99)), clamp(frost_cover * 0.72, 0.0, 0.46));
            col = col + glacier_hi * (ice_vein * (0.14 + 0.16 * edge_thick) + (spec1 * 0.22 + spec2 * 0.14) + ice_glint * 0.35) * ice_surf;
        } else {
            col = mix(col, glacier_deep, clamp((0.20 + 0.16 * edge_thick) * ice_surf, 0.0, 0.38));
            col = mix(col, glacier_mist, clamp(frost_cover * 0.56, 0.0, 0.34));
            col = col + glacier_hi * (ice_vein * (0.11 + 0.14 * edge_thick) + (spec1 * 0.20 + spec2 * 0.12) + ice_glint * 0.42) * ice_surf;
        }
        let bevel_ice = (1.0 - smoother(dist / (18.0 * k))) * (0.26 + 0.22 * ice_bloom) * ice_surf;
        col = mix(col, glacier_hi, clamp(bevel_ice * 0.42, 0.0, 0.32));
    } else if (u.p4.x > 0.001) {
        let frost_amt = u.p4.x;
        let frost_w = clamp(min(u.rect.z, u.rect.w) * 0.22, 10.0 * k, 22.0 * k);
        if (dist < frost_w) {
            let edge_t = 1.0 - clamp(dist / frost_w, 0.0, 1.0);
            let gp = q / max(k, 0.5);
            // Two-octave cheap crystalline frost rime (zero texture fetches).
            let c1 = sin(gp.x * 0.43 + gp.y * 0.37) * cos(gp.x * 0.29 - gp.y * 0.47);
            let c2 = sin(gp.x * 1.13 - gp.y * 0.97 + c1 * 2.4);
            let crystal = clamp(0.5 + 0.28 * c1 + 0.26 * c2, 0.0, 1.0);
            let top_bias = clamp(0.62 - 0.38 * ny, 0.24, 1.0);
            let corner_bias = 0.60 + 0.60 * corner;
            let rime = pow(edge_t, 2.2) * smoothstep(0.32, 0.90, crystal + edge_t * 0.36) * top_bias * corner_bias * frost_amt;
            let ice_col = work(vec3<f32>(0.78, 0.92, 1.0));
            let sparkle = pow(max(c2, 0.0), 10.0) * pow(edge_t, 2.2) * (0.65 + 0.35 * sin(u.p4.y * 1.8 + gp.x * 0.11)) * frost_amt;
            if (is_light) {
                col = mix(col, work(vec3<f32>(0.68, 0.86, 0.98)), clamp(rime * 0.44, 0.0, 0.48));
                col = col + white * sparkle * 0.35;
            } else {
                col = mix(col, ice_col, clamp(rime * 0.38, 0.0, 0.44));
                col = col + ice_col * sparkle * 0.42;
            }
        }
    }

    let freeze_flash = u.p4.w;
    if (freeze_flash > 0.001) {
        let gp = q / max(k, 0.5);
        let fc = sin(gp.x * 0.28 + gp.y * 0.22 + u.p4.y * 3.0) * cos(gp.x * 0.19 - gp.y * 0.31);
        let glint = smoothstep(0.15, 0.95, 0.5 + 0.5 * fc);
        let flash_col = work(vec3<f32>(0.76, 0.93, 1.0));
        col = mix(col, flash_col, clamp(freeze_flash * (0.24 + 0.22 * glint), 0.0, 0.48));
    }

    col = col + (ign(p + u.misc.xy) - 0.5) * (1.2 / 255.0);
    let a = cov * u.p3.y;
    return vec4<f32>(max(col, vec3<f32>(0.0)) * a, a);
}
