fn bar_band(i: i32) -> f32 {
    let j = clamp(i, 0, 11);
    if (j < 4) {
        return u.p0[j];
    }
    if (j < 8) {
        return u.p1[j - 4];
    }
    return u.p2[j - 8];
}

fn bar_noise(x: f32, seed: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let s = f * f * (3.0 - 2.0 * f);
    return mix(hash21(vec2<f32>(i, seed)), hash21(vec2<f32>(i + 1.0, seed)), s);
}

fn wave_sample(row: i32, a: f32, b: f32) -> f32 {
    let i0 = i32(floor(a * 256.0));
    let i1 = max(i32(ceil(b * 256.0)), i0 + 1);
    let span = i1 - i0;
    let stride = max((span + 3) / 4, 1);
    var sum = 0.0;
    var count = 0.0;
    for (var s = 0; s < 4; s = s + 1) {
        let idx = i0 + s * stride;
        if (idx >= i1) {
            break;
        }
        let j = clamp(idx, 0, 255);
        sum = sum + textureLoad(pyr, vec2<i32>(j / 4, row), 0)[j % 4];
        count = count + 1.0;
    }
    return sum / max(count, 1.0);
}

fn wave_height(v: f32) -> f32 {
    return 0.06 + 0.48 * clamp(v, 0.0, 1.0);
}

fn synthetic_wave(idx: f32, seed: f32) -> f32 {
    return 0.15 + 0.32 * (0.72 * bar_noise(idx * 0.18, seed) + 0.28 * hash21(vec2<f32>(idx, seed * 1.7)));
}

@fragment
fn fs_bars(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let k = max(u.misc.w, 0.5);
    let p = frag.xy;
    let local = (p - u.rect.xy) / k;
    let size = max(u.rect.zw / k, vec2<f32>(1.0));
    let pitch = max(u.p3.x, 2.0);
    let n = max(floor(size.x / pitch), 1.0);
    let step_x = size.x / n;
    let idx = floor(local.x / step_x);
    if (idx < 0.0 || idx >= n) {
        discard;
    }
    let cx = (idx + 0.5) * step_x;
    let half_w = max(u.p3.y * 0.5, 0.5);
    let dx = abs(local.x - cx);
    if (dx > half_w + 1.5 / k) {
        discard;
    }

    let from_real = u.p4.w >= 1.5;
    let real = clamp(u.p4.w - select(0.0, 2.0, from_real), 0.0, 1.0);
    var h = 0.0;
    if (real >= 0.999) {
        let wa = idx / n;
        let wb = (idx + 1.0) / n;
        h = wave_height(wave_sample(0, wa, wb));
    } else {
        if (!from_real) {
            let sw = smoothstep(0.0, 1.0, u.p4.y);
            if (sw >= 0.999) {
                h = synthetic_wave(idx, u.region.z);
            } else {
                h = mix(synthetic_wave(idx, u.p4.x), synthetic_wave(idx, u.region.z), sw);
            }
        }
        if (real > 0.0 || from_real) {
            let wa = idx / n;
            let wb = (idx + 1.0) / n;
            let now_h = wave_height(wave_sample(0, wa, wb));
            let prev_h = select(h, wave_height(wave_sample(1, wa, wb)), from_real);
            h = mix(prev_h, now_h, smoothstep(0.0, 1.0, real));
        }
    }

    let live_mix = clamp(u.region.w, 0.0, 1.0);
    if (live_mix > 0.001) {
        let t = u.p3.w;
        let beat = u.p3.z;
        let energy = clamp(u.region.y * 4.0, 0.0, 1.0);
        let r1 = hash21(vec2<f32>(idx, 3.7));
        let r2 = hash21(vec2<f32>(idx, 9.1));
        let j = i32(idx * 7.0 - floor(idx * 7.0 * (1.0 / 12.0)) * 12.0);
        let lift = 1.0 + 2.4 * f32(j) * (1.0 / 11.0);
        let own = 0.5 + 0.5 * sin(t * (3.0 + 5.0 * r2) + 6.2831853 * r1);
        let drive = clamp(lift * (0.62 * bar_band(j) + 0.38 * bar_band(j + 5)), 0.0, 1.0);
        let lively = 0.55 + 0.45 * energy;
        let swell = 0.5 + 0.5 * sin(idx * 0.55 - t * 2.6);

        let dance_made = clamp(h * (0.80 + 0.45 * drive + 0.22 * (own - 0.5) * lively + 0.10 * (swell - 0.5) * lively) + 0.05 * beat * r2, 0.08, 0.60);
        let dance_real = clamp(h * (0.94 + 0.12 * drive + 0.08 * (own - 0.5) * lively + 0.04 * (swell - 0.5) * lively) + 0.02 * beat * r2, 0.06, 0.66);
        h = mix(h, mix(dance_made, dance_real, real), live_mix);
    }

    let max_h = max(size.y - 2.0, half_w * 2.0);
    let half_h = max(0.5 * h * max_h, half_w);
    let q = vec2<f32>(dx, abs(local.y - size.y * 0.5));
    let dd = length(max(q - vec2<f32>(0.0, half_h - half_w), vec2<f32>(0.0))) - half_w;
    let cover = clamp(0.5 - dd * k, 0.0, 1.0);
    if (cover <= 0.001) {
        discard;
    }

    let head = u.region.x * n;
    let played = 1.0 - smoothstep(head - 0.5, head + 0.5, idx + 0.5);
    let col = mix(work(u.ink.rgb), work(u.tint.rgb), played);
    let a = mix(u.ink.a, 1.0, played) * cover * rect_clip(p) * clamp(u.p4.z, 0.0, 1.0);
    return out_px(col, a);
}
