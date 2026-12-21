const WAVE_REF_ASPECT: f32 = 752.0 / 700.0;

fn asym_ridge(val: f32, grad_len: f32, w_core: f32, w_in: f32, w_out: f32) -> vec2<f32> {
    let sd = val / max(grad_len, 0.30);
    let dc = sd / max(w_core, 1e-4);
    let core = 1.0 / (1.0 + dc * dc);
    let wb = select(w_out, w_in, sd < 0.0);
    let db = sd / max(wb, 1e-4);
    let bloom = 1.0 / (1.0 + db * db);
    return vec2<f32>(core, bloom);
}

fn wave_warp(p: vec2<f32>, wrp: vec3<f32>) -> vec2<f32> {
    let s = inverseSqrt(1.0 + 0.80 * dot(p, p));
    let w = vec2<f32>(
        0.13 * sin(p.y * 2.05 + wrp.x) + 0.08 * cos((p.x + p.y) * 1.85 - wrp.y),
        0.13 * cos(p.x * 1.95 - wrp.y) + 0.08 * sin((p.x - p.y) * 1.90 + wrp.z),
    );
    return p + w * s;
}

fn petal_field(
    p: vec2<f32>,
    rot_cs: vec2<f32>,
    r_base: f32,
    amps: vec4<f32>,
    bias: vec2<f32>,
    wrp: vec3<f32>,
) -> f32 {
    let w = wave_warp(p, wrp);
    let r = vec2<f32>(
        rot_cs.x * w.x - rot_cs.y * w.y + bias.x,
        rot_cs.y * w.x + rot_cs.x * w.y + bias.y,
    );
    let rl = sqrt(dot(r, r) + 0.11);
    let u = r / rl;
    let d2 = vec2<f32>(u.x * u.x - u.y * u.y, 2.0 * u.x * u.y);
    let d3 = vec2<f32>(d2.x * u.x - d2.y * u.y, d2.x * u.y + d2.y * u.x);
    let d4 = vec2<f32>(d2.x * d2.x - d2.y * d2.y, 2.0 * d2.x * d2.y);
    let d5 = vec2<f32>(d2.x * d3.x - d2.y * d3.y, d2.x * d3.y + d2.y * d3.x);
    let lobe = amps.x * d2.x + amps.y * d3.y + amps.z * d4.x + amps.w * d5.y;
    return sqrt(dot(r, r) + 0.035) - (r_base + lobe);
}

fn wave_outer_f(p: vec2<f32>, r0: vec2<f32>, m: vec3<f32>, wrp: vec3<f32>) -> f32 {
    return petal_field(
        p,
        r0,
        0.76 + 0.04 * m.x,
        vec4<f32>(0.04 + 0.025 * m.y, 0.095 + 0.035 * m.z, 0.10 + 0.03 * m.x, 0.035 + 0.02 * m.y),
        vec2<f32>(0.025 * m.z, 0.025 * m.x),
        wrp,
    );
}

fn wave_mid_f(p: vec2<f32>, r1: vec2<f32>, m: vec3<f32>, wrp: vec3<f32>) -> f32 {
    return petal_field(
        p,
        r1,
        0.56 + 0.04 * m.y,
        vec4<f32>(0.055 + 0.03 * m.x, 0.105 + 0.03 * m.y, 0.085 + 0.03 * m.z, -0.025 - 0.02 * m.x),
        vec2<f32>(-0.04 * m.x, 0.04 * m.z),
        wrp,
    );
}

fn wave_inner_f(p: vec2<f32>, r2: vec2<f32>, m: vec3<f32>, wrp: vec3<f32>) -> f32 {
    return petal_field(
        p,
        r2,
        0.36 + 0.04 * m.z,
        vec4<f32>(0.065 + 0.03 * m.z, 0.085 + 0.03 * m.x, 0.055 + 0.025 * m.y, 0.015 * m.z),
        vec2<f32>(0.08 * m.y, -0.07 * m.x),
        wrp,
    );
}

fn wave_material(uv: vec2<f32>, p0: vec4<f32>, p1: vec4<f32>, p2: vec4<f32>, ink_v: vec4<f32>) -> vec2<f32> {
    let r0 = p0.xy;
    let r1 = p0.zw;
    let r2_cs = p1.xy;
    let wrp = vec3<f32>(p1.z, p1.w, p2.x);
    let m = p2.yzw;
    let l1 = ink_v.xy;
    let lz = ink_v.z;
    let energy = clamp(ink_v.w, 0.0, 1.0);

    let zoom = 2.48 - 0.08 * energy;
    let p = (uv - vec2<f32>(0.50, 0.48)) * zoom;
    let rad2 = dot(p, p);
    let rad = sqrt(rad2 + 1e-6);
    let dir = p / max(rad, 0.04);
    let ang = atan2(p.y, p.x);

    let eps = 0.008;
    let d1 = wave_outer_f(p, r0, m, wrp);
    let g1_v = vec2<f32>(
        (wave_outer_f(p + vec2<f32>(eps, 0.0), r0, m, wrp) - d1) / eps,
        (wave_outer_f(p + vec2<f32>(0.0, eps), r0, m, wrp) - d1) / eps,
    );
    let g1 = sqrt(dot(g1_v, g1_v) + 1e-6);
    let n1 = g1_v / g1;

    let d2 = wave_mid_f(p, r1, m, wrp);
    let g2_v = vec2<f32>(
        (wave_mid_f(p + vec2<f32>(eps, 0.0), r1, m, wrp) - d2) / eps,
        (wave_mid_f(p + vec2<f32>(0.0, eps), r1, m, wrp) - d2) / eps,
    );
    let g2 = sqrt(dot(g2_v, g2_v) + 1e-6);
    let n2 = g2_v / g2;

    let d3 = wave_inner_f(p, r2_cs, m, wrp);
    let g3_v = vec2<f32>(
        (wave_inner_f(p + vec2<f32>(eps, 0.0), r2_cs, m, wrp) - d3) / eps,
        (wave_inner_f(p + vec2<f32>(0.0, eps), r2_cs, m, wrp) - d3) / eps,
    );
    let g3 = sqrt(dot(g3_v, g3_v) + 1e-6);
    let n3 = g3_v / g3;

    let outer_soft = smoothstep(0.46, -0.18, d1);
    let outer_core = smoothstep(0.18, -0.32, d1);
    let mid_body = smoothstep(0.26, -0.26, d2);
    let inner_body = smoothstep(0.20, -0.24, d3);
    let core_halo = exp(-rad2 * 1.48);

    let l2 = vec2<f32>(-0.5 * l1.x - 0.8660254 * l1.y, 0.8660254 * l1.x - 0.5 * l1.y);
    let l3 = vec2<f32>(-0.5 * l1.x + 0.8660254 * l1.y, -0.8660254 * l1.x - 0.5 * l1.y);

    let vis1 = smoothstep(-0.18, 0.60, dot(n1, l1) + 0.42 * sin(p.x * 2.1 - p.y * 1.7 + wrp.x));
    let vis2 = smoothstep(-0.16, 0.58, dot(n2, l2) + 0.42 * cos(p.x * 2.0 + p.y * 1.9 - wrp.y));
    let vis3 = smoothstep(-0.16, 0.56, dot(n3, l3) + 0.28 * lz + 0.36 * sin(p.y * 2.2 - p.x * 1.6 + wrp.z));

    let rb1 = asym_ridge(d1, g1, 0.020, 0.160, 0.046);
    let rb2 = asym_ridge(d2, g2, 0.019, 0.150, 0.042);
    let rb3 = asym_ridge(d3, g3, 0.018, 0.135, 0.040);

    let ray_src = 0.52 * cos(ang * 4.0 + wrp.x)
        + 0.38 * cos(ang * 7.0 - wrp.y)
        + 0.28 * sin(ang * 11.0 + wrp.z);
    let shaft_sharp = pow(clamp(ray_src * 0.66 + 0.38, 0.0, 1.0), 4.6);
    let shaft_wide = pow(clamp(ray_src * 0.54 + 0.46, 0.0, 1.0), 2.2);

    let lobe_rad = 0.76 + 0.10 * sin(ang * 3.0 + wrp.x) + 0.08 * cos(ang * 4.0 - wrp.y);
    let ray_env = smoothstep(0.20, 0.66, rad) * (1.0 - smoothstep(lobe_rad - 0.10, lobe_rad + 0.58 * shaft_wide + 0.24, rad));
    let ray_side = 0.38 + 0.62 * smoothstep(0.50, -0.75, dir.x);
    let rays = (shaft_sharp * 0.80 + shaft_wide * 0.22) * ray_env * ray_side * (0.34 + 0.66 * outer_soft);

    let lobe_mass = 1.0 - (1.0 - outer_soft * 0.70) * (1.0 - outer_core * 0.86) * (1.0 - mid_body * 0.68) * (1.0 - inner_body * 0.48);
    let body = clamp(max(lobe_mass, core_halo * 0.85) + rays * 0.44, 0.0, 1.0);
    let wash_bg = 0.010 + 0.78 * smoothstep(-0.02, 1.04, uv.x);
    let density = clamp(wash_bg + (1.0 - wash_bg) * body, 0.0, 1.0);

    let inner_glow = (0.34 * outer_core + 0.26 * mid_body + 0.20 * inner_body + 0.32 * core_halo) * (0.55 + 0.45 * outer_soft);
    let inner_mask = smoothstep(0.32, -0.22, d1);
    let creases = rb1.x * vis1 * 0.58 * outer_soft
        + rb2.x * vis2 * 0.76 * (0.20 + 0.80 * inner_mask)
        + rb3.x * vis3 * 0.74 * inner_mask;
    let blooms = rb1.y * vis1 * 0.19 * outer_soft
        + rb2.y * vis2 * 0.21 * (0.25 + 0.75 * inner_mask)
        + rb3.y * vis3 * 0.20 * inner_mask;

    let sheen_raw = (creases + blooms + inner_glow * 0.40 + rays * 0.52) * (0.94 + 0.16 * energy);
    let sheen = clamp((1.0 - exp(-sheen_raw * 1.15)) * 0.90, 0.0, max(density, 0.0));
    return vec2<f32>(density, sheen);
}

fn wave_print(print: i32, col: vec3<f32>, p: vec2<f32>, k: f32, size: f32, seed: f32, light: bool) -> vec3<f32> {
    let cell = max(1.0, round(k * clamp(size / k / 150.0, 1.25, 2.2)));
    let lp = p - u.rect.xy;
    if (print == 1) {
        let thr = bayer8(floor(lp / cell));
        return floor(col * 5.0 + vec3<f32>(thr)) * (1.0 / 5.0);
    }
    let tone = clamp(luma(col) * 1.15, 0.0, 1.0);
    let paper = select(col * 0.36, mix(col, vec3<f32>(1.0), 0.72), light);
    let dots = select(min(col * 1.25 + vec3<f32>(0.03), vec3<f32>(1.0)), col * 0.84, light);
    let amount = select(tone, 1.0 - 0.62 * tone, light);
    var m: f32;
    if (print == 2) {
        let pitch = cell * 2.8;
        let gp = sh_rot(lp, 0.52) / pitch;
        let dd = length(fract(gp) - 0.5) * pitch;
        m = clamp(sqrt(amount) * 0.60 * pitch - dd + 0.5, 0.0, 1.0);
    } else {
        let pitch = cell * 2.4;
        let gp = sh_rot(lp, 0.7 + sh_h(seed, 34.0) * 1.2).y / pitch;
        let dd = abs(fract(gp) - 0.5) * pitch;
        m = clamp(amount * 0.52 * pitch - dd + 0.5, 0.0, 1.0);
    }
    return mix(paper, dots, m);
}

@fragment
fn fs_wave_stage(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let p = frag.xy;
    let size = max(u.rect.zw, vec2<f32>(1.0));
    let suv = (p - u.rect.xy) / size;
    let portrait = size.y > size.x;
    if (!portrait && suv.x >= 0.80) {
        discard;
    }

    let appear = clamp(u.p3.w, 0.0, 1.0);
    let clip = rect_clip(p) * appear;
    if (clip <= 0.001) {
        discard;
    }

    let focal = u.rect.xy + u.region.xy * size;
    var edge_fade: f32;
    if (portrait) {
        let dp = (p - focal) / max(vec2<f32>(size.x * 0.56, size.y * 0.38), vec2<f32>(1.0));
        let d2 = dot(dp, dp);
        if (d2 >= 1.12) {
            discard;
        }
        edge_fade = 1.0 - smoothstep(0.30, 1.04, sqrt(d2));
    } else {
        let left_fade = 0.18 + 0.82 * smoothstep(0.0, 0.26, suv.x);
        let right_fade = 1.0 - smoothstep(0.48, 0.80, suv.x);
        edge_fade = left_fade * right_fade;
    }

    let k = max(u.misc.w, 1.0);
    let light = u.view.w > 0.5;
    let ref_h = max(min(size.y, max(size.x * 0.85, 420.0)), 1.0);
    let ref_size = vec2<f32>(ref_h * WAVE_REF_ASPECT, ref_h);
    let zoom = max(u.region.w, 0.35);
    let uv = (p - focal) / (ref_size * zoom) + vec2<f32>(0.50, 0.48);

    let m = wave_material(uv, u.p0, u.p1, u.p2, u.ink) * edge_fade;
    let shadow = u.p3.rgb;
    let wash = u.tint.rgb;
    let crest = u.p4.rgb;
    var rgb = shadow * (1.0 - m.x) + wash * (m.x - m.y) + crest * m.y;

    let print = i32(round(u.tint.w));
    if (print > 0) {
        rgb = wave_print(print, rgb, p, k, min(size.x, size.y), u.p4.w, light);
    } else {
        rgb = clamp(rgb + (ign(p) - 0.5) * (1.0 / 255.0), vec3<f32>(0.0), vec3<f32>(1.0));
    }

    let alpha = clip * smoothstep(0.0, 0.08, m.x + m.y * 0.8);
    if (alpha <= 0.001) {
        discard;
    }
    return out_px(work(rgb), alpha);
}
