struct VOutMorph {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) idx: u32,
    @location(1) @interpolate(flat) h_frac: vec4<f32>,
};

fn morph_bar_h(t: f32, freq: f32, phase: f32, rest: f32, band: f32, fi: f32, energy: f32, live: f32, run: f32) -> f32 {
    let w1 = 0.5 + 0.5 * sin(t * freq + phase);
    let w2 = 0.5 + 0.5 * sin(t * (freq * 0.57) - phase * 1.4 + fi);
    let motion = w1 * 0.68 + w2 * 0.32;
    let react = mix(0.0, clamp(band * 0.55 + energy * 0.25, 0.0, 0.65), live);
    let active_h = clamp(0.24 + motion * 0.56 + react * (0.45 + 0.55 * w1), 0.22, 1.0);
    return mix(rest, active_h, run);
}

@vertex
fn vs_morph(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOutMorph {
    let iu = inst_u[ii];
    let corner = vec2<f32>(f32(vi & 1u), f32(vi >> 1u));
    let p = mix(iu.bounds.xy, iu.bounds.zw, corner);
    let inv_view = 1.0 / max(iu.view.xy, vec2<f32>(1.0));

    let run = clamp(iu.p0.z, 0.0, 1.0);
    let live = clamp(iu.p0.w, 0.0, 1.0);
    let t = iu.p0.x;
    let lv = iu.p1.xyz;
    let beat = clamp(iu.p1.w, 0.0, 1.0);
    let energy = clamp((lv.x + lv.y + lv.z) * 0.34 + beat * 0.18, 0.0, 1.0);

    var out: VOutMorph;
    out.pos = vec4<f32>(p.x * inv_view.x * 2.0 - 1.0, 1.0 - p.y * inv_view.y * 2.0, 0.0, 1.0);
    out.idx = ii;
    out.h_frac = vec4<f32>(
        morph_bar_h(t, 5.4, 0.2, 0.28, lv.x * 0.85 + beat * 0.25, 0.0, energy, live, run),
        morph_bar_h(t, 7.1, 2.1, 0.54, lv.y * 0.80 + lv.x * 0.20, 1.0, energy, live, run),
        morph_bar_h(t, 6.2, 4.3, 0.38, lv.y * 0.45 + lv.z * 0.55, 2.0, energy, live, run),
        morph_bar_h(t, 8.3, 1.1, 0.24, lv.z * 0.85 + beat * 0.20, 3.0, energy, live, run),
    );
    return out;
}

@fragment
fn fs_morph(in: VOutMorph) -> @location(0) vec4<f32> {
    let iu = inst_u[in.idx];
    let p = in.pos.xy;
    let size = max(min(iu.rect.z, iu.rect.w), 1.0);
    let c = iu.rect.xy + iu.rect.zw * 0.5;
    let run = clamp(iu.p0.z, 0.0, 1.0);

    let bar_w = size * 0.135;
    let half_w = bar_w * 0.5;
    let pitch = size * 0.228;
    let max_h = size * 0.78;
    let base_y = c.y + max_h * 0.5;
    let inv_halo = 1.0 / max(size * 0.12, 1.0);
    let hfs = array<f32, 4>(in.h_frac.x, in.h_frac.y, in.h_frac.z, in.h_frac.w);

    var cov = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        let fi = f32(i);
        let x = c.x + (fi - 1.5) * pitch;
        let h_frac = hfs[i];

        let bar_h = max(bar_w, max_h * h_frac);
        let half_h = bar_h * 0.5;
        let center = vec2<f32>(x, base_y - half_h);

        let d = sd_box_r(p - center, vec2<f32>(half_w, half_h), half_w);
        let shape_a = clamp(0.55 - d, 0.0, 1.0);
        let halo = exp(-max(d, 0.0) * inv_halo) * 0.16 * h_frac * run;
        let alpha = mix(0.72, 0.86 + 0.14 * h_frac, run);
        cov = max(cov, max(shape_a * alpha, halo));
    }

    cov = cov * clip_alpha(p + iu.misc.xy, iu.clip, iu.fade);
    if (cov <= 0.001) {
        discard;
    }
    return out_px(work_srgb(iu.tint.rgb, iu.view.z), cov);
}
