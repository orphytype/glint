const WAVE_REF_ASPECT: f32 = 752.0 / 700.0;

struct WaveVOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) f_a: vec4<f32>,
    @location(1) @interpolate(flat) f_b: vec4<f32>,
    @location(2) @interpolate(flat) c_r01: vec4<f32>,
    @location(3) @interpolate(flat) c_r2z: vec4<f32>,
    @location(4) @interpolate(flat) c_wrp: vec4<f32>,
    @location(5) @interpolate(flat) c_m: vec4<f32>,
    @location(6) @interpolate(flat) c_l12: vec4<f32>,
    @location(7) @interpolate(flat) c_l3: vec4<f32>,
    @location(8) @interpolate(flat) f_glass: vec4<f32>,
    @location(9) @interpolate(flat) f_glass2: vec4<f32>,
};

@vertex
fn vs_wave(@builtin(vertex_index) vi: u32) -> WaveVOut {
    let corner = vec2<f32>(f32(vi & 1u), f32(vi >> 1u));
    let p = mix(u.bounds.xy, u.bounds.zw, corner);
    let inv_view = 1.0 / max(u.view.xy, vec2<f32>(1.0));

    let t0 = u.p0.x;
    let t1 = u.p0.y;
    let t2 = u.p0.z;
    let bpm_ph = u.p0.w;
    let bass = u.p1.x;
    let mids = u.p1.y;
    let highs = u.p1.z;
    let octave = u.p1.w;
    let energy = clamp(u.p2.y, 0.0, 1.0);
    let seed = u.p2.z;

    let oct_y = (0.48 - octave) * 0.28;
    let bass_inv = 1.0 / (1.0 + 0.18 * bass);
    let tilt_a = 0.62 + 0.16 * mids + 0.08 * sin(t1 * 0.42 + seed);
    let drift_a = 0.22 * sin(t0 * 0.34 - seed * 0.7);
    let w_a = 0.25 + 0.12 * bass;
    let tilt_b = -0.52 - 0.14 * mids;
    let drift_b = 0.24 * cos(t2 * 0.48 + seed * 0.5);
    let w_b = 0.20 + 0.09 * mids;
    let env_core_k = 2.20 - 0.48 * bass;

    let a0 = t0 * 0.42 + seed * 1.1;
    let a1 = -t1 * 0.56 + seed * 2.3;
    let a2 = t2 * 0.74 - seed * 1.7;
    let r0 = vec2<f32>(cos(a0), sin(a0));
    let r1 = vec2<f32>(cos(a1), sin(a1));
    let r2_cs = vec2<f32>(cos(a2), sin(a2));

    let wrp = vec3<f32>(
        t0 * 0.65 + bpm_ph * 0.18 + seed,
        t1 * 0.58 - bpm_ph * 0.14 - seed * 0.7,
        t2 * 0.72 + seed * 1.3,
    );
    let m = vec3<f32>(
        sin(t0 * 0.70 + seed) * (0.55 + 0.45 * bass),
        cos(t1 * 0.62 - seed * 0.8) * (0.55 + 0.45 * mids),
        sin(t2 * 0.85 + seed * 1.2) * (0.55 + 0.45 * highs),
    );
    let la = t1 * 0.36 + seed * 0.5;
    let l1 = vec2<f32>(cos(la), sin(la));
    let l2 = vec2<f32>(-0.5 * l1.x - 0.8660254 * l1.y, 0.8660254 * l1.x - 0.5 * l1.y);
    let l3 = vec2<f32>(-0.5 * l1.x + 0.8660254 * l1.y, -0.8660254 * l1.x - 0.5 * l1.y);
    let lz = sin(t2 * 0.44 + seed);
    let zoom = 2.48 - 0.08 * energy;

    let print3_ang = 0.7 + sh_h(u.p4.w, 34.0) * 1.2;

    var out: WaveVOut;
    out.pos = vec4<f32>(p.x * inv_view.x * 2.0 - 1.0, 1.0 - p.y * inv_view.y * 2.0, 0.0, 1.0);
    out.f_a = vec4<f32>(tilt_a, drift_a, 1.0 / (w_a * w_a), oct_y);
    out.f_b = vec4<f32>(tilt_b, drift_b, 1.0 / (w_b * w_b), bass_inv);
    out.c_r01 = vec4<f32>(r0, r1);
    out.c_r2z = vec4<f32>(r2_cs, lz, env_core_k);
    out.c_wrp = vec4<f32>(wrp, zoom);
    out.c_m = vec4<f32>(m, print3_ang);
    out.c_l12 = vec4<f32>(l1, l2);
    let k = max(u.misc.w, 0.25);
    let tempo_n = u.p2.x;
    let is_active = u.p2.w;
    out.c_l3 = vec4<f32>(l3, cos(print3_ang), sin(print3_ang));
    out.f_glass = vec4<f32>(
        -(0.21 + 0.07 * mids + 0.04 * bass),
        0.58 + 0.42 * mids,
        (0.03 + 0.04 * bass) * is_active,
        (2.2 + 5.5 * highs) * k,
    );
    out.f_glass2 = vec4<f32>(
        0.32 + 0.78 * highs + 0.14 * tempo_n,
        0.98 + 0.22 * energy,
        0.44 + 0.24 * highs,
        -bpm_ph * 0.62 + t0 * 0.45 + seed,
    );
    return out;
}

fn fluted_field(
    p: vec2<f32>,
    t0: f32,
    t1: f32,
    bpm_ph: f32,
    seed: f32,
    bass: f32,
    is_active: f32,
    f_a: vec4<f32>,
    f_b: vec4<f32>,
    env_core_k: f32,
) -> vec4<f32> {
    let q = vec2<f32>(p.x, p.y - f_a.w) * f_b.w;
    let r2 = dot(q, q);

    let curve_a = 0.30 * sin(q.x * 1.45 - t0 * 0.46 + bpm_ph * 0.24 + seed);
    let d_a = q.y - q.x * f_a.x + curve_a + f_a.y;
    let beam_a = 1.0 / (1.0 + d_a * d_a * f_a.z);

    let curve_b = 0.24 * cos(q.x * 1.25 + t1 * 0.52 - bpm_ph * 0.30 - seed * 1.1);
    let d_b = q.y - q.x * f_b.x + curve_b + f_b.y;
    let beam_b = 1.0 / (1.0 + d_b * d_b * f_b.z);

    let tide_a = 0.52 + 0.48 * sin(q.x * 1.65 - bpm_ph * 0.46 - t0 * 0.32 + seed);
    let tide_b = 0.48 + 0.52 * cos(q.x * 1.30 + q.y * 0.90 + bpm_ph * 0.34 + t1 * 0.40 - seed * 0.8);

    let eq = q * vec2<f32>(0.88, 1.16);
    let env_wide = exp2(-dot(eq, eq) * 1.52);
    let env_core = exp2(-r2 * env_core_k);

    let a_lit = beam_a * tide_a;
    let b_lit = beam_b * tide_b;
    let cross_glow = a_lit * b_lit;

    var pulse = 0.0;
    if (is_active > 0.001) {
        pulse = (0.5 + 0.5 * sin(sqrt(r2 + 0.02) * 2.1 - bpm_ph * 0.48)) * (0.10 + 0.20 * bass) * is_active;
    }
    let body = (0.10 + 0.68 * a_lit + 0.44 * b_lit + pulse) * env_wide;
    let mid = (a_lit * a_lit * 0.64 + b_lit * b_lit * 0.52) * env_wide;
    let crest = (cross_glow * 0.95 + a_lit * a_lit * 0.30 + env_core * (0.42 + 0.26 * bass)) * env_wide;
    let tone = clamp(0.18 + 0.62 * b_lit + 0.20 * u.p1.w - q.y * 0.14, 0.0, 1.0);
    return vec4<f32>(body, mid, crest, tone);
}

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

fn petal_field_w(
    w: vec2<f32>,
    rot_cs: vec2<f32>,
    r_base: f32,
    amps: vec4<f32>,
    bias: vec2<f32>,
) -> f32 {
    let r = vec2<f32>(
        rot_cs.x * w.x - rot_cs.y * w.y + bias.x,
        rot_cs.y * w.x + rot_cs.x * w.y + bias.y,
    );
    let r2 = dot(r, r);
    let u = r * inverseSqrt(r2 + 0.11);
    let d2 = vec2<f32>(u.x * u.x - u.y * u.y, 2.0 * u.x * u.y);
    let d3 = vec2<f32>(d2.x * u.x - d2.y * u.y, d2.x * u.y + d2.y * u.x);
    let d4 = vec2<f32>(d2.x * d2.x - d2.y * d2.y, 2.0 * d2.x * d2.y);
    let d5 = vec2<f32>(d2.x * d3.x - d2.y * d3.y, d2.x * d3.y + d2.y * d3.x);
    let lobe = amps.x * d2.x + amps.y * d3.y + amps.z * d4.x + amps.w * d5.y;
    return sqrt(r2 + 0.035) - (r_base + lobe);
}

fn classic_wave_material(
    uv: vec2<f32>,
    dp_inv: vec2<f32>,
    energy: f32,
    c_r01: vec4<f32>,
    c_r2z: vec4<f32>,
    c_wrp: vec4<f32>,
    c_m: vec4<f32>,
    c_l12: vec4<f32>,
    c_l3: vec4<f32>,
) -> vec2<f32> {
    let r0 = c_r01.xy;
    let r1 = c_r01.zw;
    let r2_cs = c_r2z.xy;
    let lz = c_r2z.z;
    let wrp = c_wrp.xyz;
    let zoom = c_wrp.w;
    let m = c_m.xyz;
    let l1 = c_l12.xy;
    let l2 = c_l12.zw;
    let l3 = c_l3.xy;

    let p = (uv - vec2<f32>(0.50, 0.48)) * zoom;
    let rad2 = dot(p, p);
    let rad = sqrt(rad2 + 1e-6);
    let dir = p / max(rad, 0.04);
    let ang = atan2(p.y, p.x);

    let w = wave_warp(p, wrp);
    let inv_scale = dp_inv / zoom;

    let d1 = petal_field_w(
        w,
        r0,
        0.76 + 0.04 * m.x,
        vec4<f32>(0.04 + 0.025 * m.y, 0.095 + 0.035 * m.z, 0.10 + 0.03 * m.x, 0.035 + 0.02 * m.y),
        vec2<f32>(0.025 * m.z, 0.025 * m.x),
    );
    let g1_v = vec2<f32>(dpdx(d1) * inv_scale.x, dpdy(d1) * inv_scale.y);
    let g1 = sqrt(dot(g1_v, g1_v) + 1e-6);
    let n1 = g1_v / g1;

    let d2 = petal_field_w(
        w,
        r1,
        0.56 + 0.04 * m.y,
        vec4<f32>(0.055 + 0.03 * m.x, 0.105 + 0.03 * m.y, 0.085 + 0.03 * m.z, -0.025 - 0.02 * m.x),
        vec2<f32>(-0.04 * m.x, 0.04 * m.z),
    );
    let g2_v = vec2<f32>(dpdx(d2) * inv_scale.x, dpdy(d2) * inv_scale.y);
    let g2 = sqrt(dot(g2_v, g2_v) + 1e-6);
    let n2 = g2_v / g2;

    let d3 = petal_field_w(
        w,
        r2_cs,
        0.36 + 0.04 * m.z,
        vec4<f32>(0.065 + 0.03 * m.z, 0.085 + 0.03 * m.x, 0.055 + 0.025 * m.y, 0.015 * m.z),
        vec2<f32>(0.08 * m.y, -0.07 * m.x),
    );
    let g3_v = vec2<f32>(dpdx(d3) * inv_scale.x, dpdy(d3) * inv_scale.y);
    let g3 = sqrt(dot(g3_v, g3_v) + 1e-6);
    let n3 = g3_v / g3;

    let outer_soft = smoothstep(0.46, -0.18, d1);
    let outer_core = smoothstep(0.18, -0.32, d1);
    let mid_body = smoothstep(0.26, -0.26, d2);
    let inner_body = smoothstep(0.20, -0.24, d3);
    let core_halo = exp2(-rad2 * 2.135);

    let vis1 = smoothstep(-0.18, 0.60, dot(n1, l1) + 0.42 * sin(p.x * 2.1 - p.y * 1.7 + wrp.x));
    let vis2 = smoothstep(-0.16, 0.58, dot(n2, l2) + 0.42 * cos(p.x * 2.0 + p.y * 1.9 - wrp.y));
    let vis3 = smoothstep(-0.16, 0.56, dot(n3, l3) + 0.28 * lz + 0.36 * sin(p.y * 2.2 - p.x * 1.6 + wrp.z));

    let rb1 = asym_ridge(d1, g1, 0.020, 0.160, 0.046);
    let rb2 = asym_ridge(d2, g2, 0.019, 0.150, 0.042);
    let rb3 = asym_ridge(d3, g3, 0.018, 0.135, 0.040);

    let ray_src = 0.52 * cos(ang * 4.0 + wrp.x)
        + 0.38 * cos(ang * 7.0 - wrp.y)
        + 0.28 * sin(ang * 11.0 + wrp.z);
    let s_base = clamp(ray_src * 0.66 + 0.38, 0.0, 1.0);
    let s2 = s_base * s_base;
    let shaft_sharp = s2 * s2 * sqrt(s_base);
    let w_base = clamp(ray_src * 0.54 + 0.46, 0.0, 1.0);
    let shaft_wide = w_base * w_base;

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
    let sheen = clamp((1.0 - exp2(-sheen_raw * 1.66)) * 0.90, 0.0, max(density, 0.0));
    return vec2<f32>(density, sheen);
}

fn wave_print(print: i32, col: vec3<f32>, p: vec2<f32>, k: f32, size: f32, p3_cs: vec2<f32>, light: bool) -> vec3<f32> {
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
        let gp_y = (p3_cs.y * lp.x + p3_cs.x * lp.y) / pitch;
        let dd = abs(fract(gp_y) - 0.5) * pitch;
        m = clamp(amount * 0.52 * pitch - dd + 0.5, 0.0, 1.0);
    }
    return mix(paper, dots, m);
}

@fragment
fn fs_wave_stage(in: WaveVOut) -> @location(0) vec4<f32> {
    let p_px = in.pos.xy;
    let size = max(u.rect.zw, vec2<f32>(1.0));
    let suv = (p_px - u.rect.xy) / size;
    let portrait = size.y > size.x;

    let appear = clamp(u.p3.w, 0.0, 1.0);
    let clip = rect_clip(p_px) * appear;
    let focal = u.rect.xy + u.region.xy * size;

    var edge_fade: f32;
    var outside = clip <= 0.001 || (!portrait && suv.x >= 0.84);
    if (portrait) {
        let dp = (p_px - focal) / max(vec2<f32>(size.x * 0.62, size.y * 0.44), vec2<f32>(1.0));
        let d2 = dot(dp, dp);
        outside = outside || d2 >= 1.20;
        edge_fade = 1.0 - smoothstep(0.22, 1.08, sqrt(min(d2, 2.0)));
    } else {
        let left_fade = 0.24 + 0.76 * smoothstep(0.0, 0.22, suv.x);
        let right_fade = 1.0 - smoothstep(0.46, 0.84, suv.x);
        let vert_fade = 1.0 - 0.18 * smoothstep(0.36, 0.52, abs(suv.y - 0.5));
        edge_fade = left_fade * right_fade * vert_fade;
    }

    let k = max(u.misc.w, 0.25);
    let light = u.view.w > 0.5;
    let ref_h = max(min(size.y, max(size.x * 0.85, 420.0 * min(k, 1.0))), 1.0);
    let ref_size = vec2<f32>(ref_h * WAVE_REF_ASPECT, ref_h);
    let zoom = max(u.region.w, 0.35);
    let uv = (p_px - focal) / (ref_size * zoom) + vec2<f32>(0.50, 0.48);

    let t0 = u.p0.x;
    let t1 = u.p0.y;
    let bpm_ph = u.p0.w;

    let bass = u.p1.x;
    let mids = u.p1.y;
    let highs = u.p1.z;

    let tempo_n = u.p2.x;
    let energy = clamp(u.p2.y, 0.0, 1.0);
    let seed = u.p2.z;
    let is_active = u.p2.w;

    let shadow = u.p3.rgb;
    let wash = u.tint.rgb;
    let hi_col = u.p4.rgb;
    let deep_col = u.ink.rgb;

    let packed_mode = i32(round(u.tint.w));
    let wave_form = packed_mode / 8;
    let print = packed_mode % 8;

    var rgb: vec3<f32>;
    var alpha: f32;

    if (wave_form == 1) {
        let m = classic_wave_material(uv, ref_size * zoom, energy, in.c_r01, in.c_r2z, in.c_wrp, in.c_m, in.c_l12, in.c_l3) * edge_fade;
        if (outside) {
            discard;
        }
        rgb = shadow * (1.0 - m.x) + wash * (m.x - m.y) + hi_col * m.y;
        alpha = clip * smoothstep(0.0, 0.08, m.x + m.y * 0.8);
    } else {
        let p_norm = ((p_px - focal) / (ref_size * zoom)) * 2.18;
        let flute_px = 32.0 * k;
        let rel_x = p_px.x / max(flute_px, 8.0);
        let flute_id = floor(rel_x);
        let f = fract(rel_x) * 2.0 - 1.0;

        let nx = f * 0.86;
        let nz = sqrt(max(1.0 - nx * nx, 0.10));
        let flute_cx = (((flute_id + 0.5) * flute_px - focal.x) / (ref_size.x * zoom)) * 2.18;
        let x_stepped = mix(p_norm.x, flute_cx, 0.38);
        let refr_x = nx * in.f_glass.x;
        let rib_wave = sin(flute_id * 0.44 + in.f_glass2.w);
        let rib_step = (nx * nx - 0.35) * 0.13 + sin(flute_id * 1.618 + seed * 2.1) * 0.055;
        let p_sample = vec2<f32>(
            x_stepped + refr_x,
            p_norm.y + rib_step * in.f_glass.y - rib_wave * in.f_glass.z,
        );

        let fld = fluted_field(p_sample, t0, t1, bpm_ph, seed, bass, is_active, in.f_a, in.f_b, in.c_r2z.w);
        let d_body_x = dpdx(fld.x);
        let d_crest_x = dpdx(fld.z);
        if (outside) {
            discard;
        }

        let disp_px = in.f_glass.w * nx;
        let disp_b = clamp(d_body_x * disp_px, -0.22, 0.22);
        let disp_c = clamp(d_crest_x * disp_px, -0.26, 0.26);

        let lens_curve = 0.80 + 0.26 * nz;
        let edge_groove = 1.0 - 0.28 * smoothstep(0.70, 1.0, abs(f));
        let lit_side = smoothstep(0.56, 0.93, f) * (1.0 - smoothstep(0.93, 1.0, f));
        let opp_glint = smoothstep(0.70, 0.96, -f) * (1.0 - smoothstep(0.96, 1.0, -f)) * 0.32;
        let rib_shimmer = 0.56 + 0.44 * rib_wave;
        let glass_spec = (lit_side + opp_glint) * in.f_glass2.x * rib_shimmer;

        let lum_base = (fld.x * 0.58 + fld.y * 0.48 + fld.z * 0.62) * lens_curve * edge_groove;
        let disp_l = (disp_b * 0.58 + disp_c * 0.62) * lens_curve;
        let lum_rgb = max(vec3<f32>(lum_base) + vec3<f32>(disp_l, 0.0, -disp_l), vec3<f32>(0.0));

        let lift = in.f_glass2.y * edge_fade;
        let lum_lifted = lum_rgb * lift;
        let rgb_s = lum_lifted / (vec3<f32>(1.0) + 0.48 * lum_lifted);
        let avg_s = dot(rgb_s, vec3<f32>(1.0 / 3.0));

        let base_col = mix(deep_col, wash, 0.36 + 0.46 * fld.w);
        let crest_col = mix(wash, hi_col, 0.48 + 0.42 * fld.w);
        let pearl = vec3<f32>(0.97, 0.98, 1.0);

        let c_rgb = clamp((vec3<f32>(fld.z) + vec3<f32>(disp_c, 0.0, -disp_c)) * 1.18, vec3<f32>(0.0), vec3<f32>(1.0));
        let refr_rgb = mix(base_col, crest_col, c_rgb) * rgb_s;
        let spec_amt = glass_spec * smoothstep(0.06, 0.55, avg_s) * edge_fade;

        rgb = mix(shadow, base_col * select(0.72, 0.86, light), clamp(avg_s * select(0.92, 0.58, light), 0.0, 1.0));
        if (light) {
            rgb = mix(rgb, crest_col, clamp(fld.z * edge_fade * 0.58, 0.0, 1.0));
            rgb = mix(rgb, pearl, spec_amt * 0.55);
        } else {
            rgb = mix(rgb, clamp(refr_rgb * 1.28, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(avg_s * 0.94, 0.0, 1.0));
            rgb = mix(rgb, mix(crest_col, pearl, in.f_glass2.z), clamp(spec_amt * 0.78, 0.0, 0.72));
        }
        alpha = clip * smoothstep(0.0, 0.055, avg_s * 0.96 + spec_amt * 0.45);
    }

    if (alpha <= 0.001) {
        discard;
    }

    if (print > 0) {
        rgb = wave_print(print, rgb, p_px, k, min(size.x, size.y), in.c_l3.zw, light);
    } else {
        rgb = clamp(rgb + (ign(p_px) - 0.5) * (1.0 / 255.0), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return out_px(work(rgb), alpha);
}
