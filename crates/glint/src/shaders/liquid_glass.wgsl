fn ice_noise_grad(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let ds = 6.0 * f * (1.0 - f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    let k0 = a;
    let k1 = b - a;
    let k2 = c - a;
    let k3 = a - b - c + d;
    let val = k0 + k1 * s.x + k2 * s.y + k3 * s.x * s.y;
    let grad = ds * vec2<f32>(k1 + k3 * s.y, k2 + k3 * s.x);
    return vec3<f32>(val, grad.x, grad.y);
}

fn ice_fbm2_grad(p: vec2<f32>) -> vec3<f32> {
    let rot = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    let n0 = ice_noise_grad(p);
    let n1 = ice_noise_grad(rot * p * 2.07 + vec2<f32>(17.3, 9.2));
    let g1 = (transpose(rot) * n1.yz) * 2.07;
    return vec3<f32>(n0.x * 0.66 + n1.x * 0.34, n0.y * 0.66 + g1.x * 0.34, n0.z * 0.66 + g1.y * 0.34);
}

fn ice_voronoi(p: vec2<f32>) -> vec3<f32> {
    let n = floor(p);
    let f = fract(p);
    var md1 = 8.0;
    var md2 = 8.0;
    var cid = 0.0;
    for (var j = -1; j <= 1; j = j + 1) {
        for (var i = -1; i <= 1; i = i + 1) {
            let g = vec2<f32>(f32(i), f32(j));
            let cell = n + g;
            let o = vec2<f32>(hash21(cell), hash21(cell + vec2<f32>(19.7, 37.3)));
            let r = g + (0.12 + 0.76 * o) - f;
            let d = dot(r, r);
            if (d < md1) {
                md2 = md1;
                md1 = d;
                cid = o.x;
            } else if (d < md2) {
                md2 = d;
            }
        }
    }
    let f1 = sqrt(md1);
    let f2 = sqrt(md2);
    return vec3<f32>(f1, f2 - f1, cid);
}

fn grade_glass(c: vec3<f32>) -> vec3<f32> {
    let l = luma(c);
    var col = mix(vec3<f32>(l), c, u.p1.y);
    let wp = u.p1.x;
    if (abs(wp) > 1e-4) {
        col = mix(col, select(vec3<f32>(0.0), vec3<f32>(1.0), wp > 0.0), abs(wp));
    }
    if (abs(u.p1.z) > 1e-4) {
        col = clamp((col - 0.5) * (1.0 + u.p1.z) + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return col;
}

@fragment
fn fs_glass(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let half = u.rect.zw * 0.5;
    let q = p - (u.rect.xy + half);
    let sg = sd_box_r_grad(q, half, u.radii);
    let sd = sg.x;
    let clipped = rect_clip(p);
    let cov = clamp(0.5 - sd, 0.0, 1.0) * clipped;
    if (cov <= 0.001) {
        discard;
    }

    let grad = sg.yz;
    let gl = length(grad);
    let n2 = grad / max(gl, 1e-4);
    let dist = max(-sd, 0.0);
    let width = max(u.p0.y, 1.0);

    var disp = vec2<f32>(0.0);
    let bezel_t = clamp(dist / width, 0.0, 1.0);
    if (dist < width && abs(u.p0.x) > 1e-4) {
        let arc = max(1.0 - sqrt((2.0 - bezel_t) * bezel_t), 0.0);
        let mag = arc * min(abs(u.p0.x), min(u.rect.z, u.rect.w) * 0.44) * sign(u.p0.x);
        disp = -n2 * smoother(gl * 2.0) * mag;
    }

    let ice_surf = u.p4.z;
    var ice_nrm = vec2<f32>(0.0);
    var ice_bloom = 0.0;
    var ice_vein = 0.0;
    var ice_glint = 0.0;
    var ice_facet = 0.5;
    if (ice_surf > 0.001) {
        let uv = (q / max(min(half.x, half.y), 1.0)) * 2.4;
        let w1 = vec2<f32>(ice_fbm2_grad(uv + vec2<f32>(1.7, 3.1)).x, ice_fbm2_grad(uv + vec2<f32>(5.2, 1.3)).x);
        let warped = uv + (w1 - 0.5) * 1.15;
        let hg = ice_fbm2_grad(warped);
        let h0 = hg.x;
        ice_nrm = hg.yz * 0.85;
        let v1 = ice_voronoi(warped * 1.9);
        let v2 = ice_voronoi(warped * 4.1 + w1 * 0.8);
        ice_facet = v1.z * 0.65 + v2.z * 0.35;
        ice_bloom = smoothstep(0.24, 0.84, h0 * 0.58 + v1.x * 0.42);
        ice_vein = smoothstep(0.11, 0.0, v1.y) * 0.85 + smoothstep(0.08, 0.0, v2.y) * 0.45;
        let sp = q / k;
        let spark_n = ice_noise_grad(sp * 0.14 + w1 * 3.8).x;
        ice_glint = pow(max(spark_n, 0.0), 14.0) * (0.62 + 0.38 * sin(u.p4.y * 1.9 + sp.x * 0.08 + sp.y * 0.06));
        disp = disp + ice_nrm * (6.0 * k * ice_surf);
    }

    let wp = p + disp + u.misc.xy;
    let corner = abs((q.x * q.y) / max(half.x * half.y, 1.0));
    let ca = disp * u.p0.z * (0.40 + 0.75 * corner);
    let sigma = u.p0.w;

    var col: vec3<f32>;
    if (sigma < 0.0) {
        col = work(u.tint.rgb);
    } else {
        col = soften(bd, pyr, wp, sigma);
        if (u.p0.z > 0.0 && dist < width && dot(ca, ca) > 0.25) {
            col.r = soften_fast(bd, pyr, wp + ca, sigma).r;
            col.b = soften_fast(bd, pyr, wp - ca, sigma).b;
        }
    }

    let is_light = u.view.w > 0.5;
    col = grade_glass(col);
    let tint_rgb = select(work(u.tint.rgb), work(vec3<f32>(0.99, 0.99, 1.0)), is_light);
    let tint_a = select(u.tint.a, clamp(u.tint.a + 0.14, 0.0, 0.94), sigma < 0.0);
    col = mix(col, tint_rgb, tint_a);

    let white = work(vec3<f32>(1.0));
    let ny = clamp(q.y / max(half.y, 1.0), -1.0, 1.0);
    let top_sheen = (1.0 - smoothstep(-1.0, 0.28, ny)) * u.p1.w;
    let bevel = 1.0 - smoother(dist / max(width * 1.15, 1.0));
    let lift = u.p1.w * bevel * bevel;
    if (is_light) {
        col = col + (white - col) * (lift * 0.25 + top_sheen * 0.15);
    } else {
        col = col * (1.0 + lift * 0.58) + white * (lift * 0.055 + top_sheen * 0.065);
    }

    let rim_w = u.p2.w * k;
    if (rim_w > 0.0) {
        let ldir = normalize(vec2<f32>(-0.35, -0.94));
        let align = dot(n2, ldir);
        let key_side = clamp(align, 0.0, 1.0);
        let echo_side = clamp(-align, 0.0, 1.0);
        let directional = pow(key_side, 1.48) + pow(echo_side, 1.85) * 0.42;

        let eff_w = max(rim_w * 1.05, 1.0);
        let edge_line = 1.0 - smoother(dist / eff_w);
        let up = clamp(0.5 - 0.5 * n2.y, 0.0, 1.0);
        let nrm = normalize(vec3<f32>(-n2.x, -n2.y, 1.22));
        let spec_exp = max(u.p2.y, 1.0);
        let spec_hit = pow(max(dot(nrm, normalize(vec3<f32>(-ldir, 0.88))), 0.0), spec_exp)
            + pow(max(dot(nrm, normalize(vec3<f32>(ldir, 0.88))), 0.0), spec_exp) * 0.35;

        if (is_light) {
            let hair = edge_line * (0.095 + 0.045 * (1.0 - up));
            col = mix(col, vec3<f32>(0.0), hair);
            let shine = clamp((directional * 0.38 + spec_hit * u.p2.x) * edge_line, 0.0, 0.26);
            col = mix(col, white, shine);
        } else {
            let base_rim = u.p2.z * edge_line * (0.50 + 0.50 * up);
            let shine = (directional * u.p2.x * 0.78 + spec_hit * u.p2.x * 0.45) * edge_line;
            col = mix(col, white, clamp(base_rim + shine, 0.0, 0.30));
        }
    }

    let snow_cap_px = u.ink.x;
    let elem_seed = u.ink.y;
    let brush_flash = u.ink.z;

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
        let glacier_hi = work(vec3<f32>(0.89, 0.96, 1.0));
        let frost_cover = (0.12 + 0.24 * edge_thick) * (ice_bloom * 0.72 + ice_facet * 0.28) * ice_surf;
        if (is_light) {
            col = mix(col, work(vec3<f32>(0.76, 0.91, 0.99)), clamp(frost_cover * 0.72, 0.0, 0.46));
            col = col + glacier_hi * (ice_vein * (0.12 + 0.14 * edge_thick) + (spec1 * 0.22 + spec2 * 0.14) + ice_glint * 0.35) * ice_surf;
        } else {
            col = mix(col, glacier_deep, clamp((0.20 + 0.16 * edge_thick) * ice_surf, 0.0, 0.38));
            col = mix(col, glacier_mist, clamp(frost_cover * 0.56, 0.0, 0.36));
            col = col + glacier_hi * (ice_vein * (0.10 + 0.13 * edge_thick) + (spec1 * 0.20 + spec2 * 0.12) + ice_glint * 0.42) * ice_surf;
        }
        let bevel_ice = (1.0 - smoother(dist / (18.0 * k))) * (0.26 + 0.22 * ice_bloom) * ice_surf;
        col = mix(col, glacier_hi, clamp(bevel_ice * 0.42, 0.0, 0.32));
    } else if (u.p4.x > 0.001) {
        let frost_amt = u.p4.x;
        let is_sheet = u.ink.w > 0.5;
        let frost_w = select(
            clamp(min(u.rect.z, u.rect.w) * 0.28, 12.0 * k, 36.0 * k),
            clamp(min(u.rect.z, u.rect.w) * 0.14, 10.0 * k, 18.0 * k),
            is_sheet,
        );
        if (dist < frost_w) {
            let edge_t = 1.0 - clamp(dist / frost_w, 0.0, 1.0);
            let gp = q / k + vec2<f32>(elem_seed * 73.1, elem_seed * 41.7);
            let warp = ice_fbm2_grad(gp * 0.045).yz * 0.42;
            let v1 = ice_voronoi(gp * 0.088 + warp);
            let v2 = ice_voronoi(gp * 0.20 - warp * 0.7);
            let edge_noise = ice_fbm2_grad(gp * 0.068 + vec2<f32>(11.3, 5.7)).x;
            let corner_bias = 0.52 + 0.72 * corner;
            let top_bias = clamp(0.68 - 0.34 * ny, 0.30, 1.0);
            let edge_gain = select(1.18, 1.02, is_sheet);
            let creep = smoothstep(0.24, 0.92, edge_t * edge_gain + (edge_noise - 0.45) * 0.72) * corner_bias * top_bias;
            let crack = smoothstep(0.11, 0.0, v1.y) * 0.78 + smoothstep(0.085, 0.0, v2.y) * 0.44;
            let facet = 0.48 + 0.52 * v1.z;
            let rime = clamp(creep * (0.45 + 0.55 * facet) * frost_amt * select(1.0, 0.80, is_sheet), 0.0, 1.0);
            let ice_col = select(work(vec3<f32>(0.78, 0.92, 1.0)), work(vec3<f32>(0.64, 0.84, 0.98)), is_light);
            let ice_hi = work(vec3<f32>(0.93, 0.98, 1.0));
            let sparkle = pow(max(v2.z, 0.0), 16.0) * creep * (0.55 + 0.45 * sin(u.p4.y * 2.2 + v1.z * 21.0)) * frost_amt;
            col = mix(col, ice_col, clamp(rime * select(0.34, 0.40, is_light), 0.0, 0.46));
            col = col + ice_hi * (crack * creep * frost_amt * select(0.20, 0.24, is_light) + sparkle * 0.42);
        }

        if (snow_cap_px > 0.25 * k && q.y < 0.0 && n2.y < -0.22) {
            let x_n = abs(q.x / max(half.x, 1.0));
            let x_taper = smoothstep(0.98, 0.62, x_n);
            if (x_taper > 0.01) {
                let gx = (q.x / k) * 0.08 + elem_seed * 17.3;
                let bumps = 0.72 + 0.18 * sin(gx * 2.1) + 0.10 * cos(gx * 5.3 + elem_seed * 6.2831853);
                let cap_h = snow_cap_px * x_taper * bumps;
                let cap_sd = dist - cap_h;
                if (cap_sd < 3.2 * k) {
                    let ao = smoothstep(3.0 * k, 0.0, cap_sd) * step(0.0, cap_sd) * select(0.24, 0.12, is_light);
                    col = mix(col, work(vec3<f32>(0.05, 0.12, 0.24)), ao);
                    let cap_cov = smoothstep(1.0 * k, -0.65 * k, cap_sd);
                    if (cap_cov > 0.002) {
                        let depth_f = clamp(dist / max(cap_h, 1.0 * k), 0.0, 1.0);
                        let cap_top = work(vec3<f32>(0.98, 0.99, 1.0));
                        let cap_under = select(work(vec3<f32>(0.72, 0.85, 0.96)), work(vec3<f32>(0.68, 0.82, 0.95)), is_light);
                        var s_rgb = mix(cap_top, cap_under, smoothstep(0.25, 1.0, depth_f));
                        let sg = hash21(floor(q / (k * 2.0) + elem_seed * 31.7));
                        let sp = pow(max(sg, 0.0), 16.0) * (0.45 + 0.55 * sin(u.p4.y * 3.4 + sg * 19.0)) * (0.45 + 1.25 * brush_flash);
                        s_rgb = s_rgb + white * (sp * 0.45 + brush_flash * 0.22);
                        col = mix(col, s_rgb, cap_cov * select(0.94, 0.88, is_light));
                    }
                }
            }
        }
    }

    let freeze_flash = u.p4.w;
    if (freeze_flash > 0.001) {
        let gp = q / k;
        let fc = ice_voronoi(gp * 0.055 + vec2<f32>(u.p4.y * 0.2, 0.0)).y;
        let glint = smoothstep(0.18, 0.0, fc);
        col = mix(col, work(vec3<f32>(0.82, 0.94, 1.0)), clamp(freeze_flash * (0.18 + 0.26 * glint), 0.0, 0.44));
    }

    col = col + (ign(p + u.misc.xy) - 0.5) * (1.2 / 255.0);
    return out_px(col, cov * u.p3.y);
}
