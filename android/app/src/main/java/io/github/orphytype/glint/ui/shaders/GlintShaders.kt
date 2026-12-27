package io.github.orphytype.glint.ui.shaders

import android.graphics.RuntimeShader
import android.os.Build
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.ShaderBrush
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.platform.LocalDensity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import io.github.orphytype.glint.core.DevicePerf
import io.github.orphytype.glint.core.PerfTier
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin
import kotlin.random.Random

private const val FLUTED_WAVE_AGSL = """
uniform float2 u_res;
uniform float u_k;
uniform float4 u_p0;      // t0, t1, t2, bpm_ph
uniform float4 u_p1;      // bass, mids, highs, octave
uniform float4 u_p2;      // tempo_n, energy, seed, active
uniform float4 u_shadow;  // shadow rgb + is_light
uniform float4 u_wash;    // wash rgb + unused
uniform float4 u_hi;      // hi_col rgb + unused
uniform float4 u_deep;    // deep_col rgb + unused

float ign(float2 p) {
    return fract(52.9829189 * fract(dot(p, float2(0.06711056, 0.00583715))));
}

float4 fluted_field(
    float2 p,
    float t0,
    float t1,
    float t2,
    float bpm_ph,
    float seed,
    float bass,
    float mids,
    float octave,
    float active
) {
    float oct_y = (0.48 - octave) * 0.28;
    float bass_inv = 1.0 / (1.0 + 0.18 * bass);
    float2 q = float2(p.x, p.y - oct_y) * bass_inv;
    float r2 = dot(q, q);

    float tilt_a = 0.62 + 0.16 * mids + 0.08 * sin(t1 * 0.42 + seed);
    float curve_a = 0.30 * sin(q.x * 1.45 - t0 * 0.46 + bpm_ph * 0.24 + seed);
    float drift_a = 0.22 * sin(t0 * 0.34 - seed * 0.7);
    float d_a = q.y - q.x * tilt_a + curve_a + drift_a;
    float w_a = 0.25 + 0.12 * bass;
    float beam_a = 1.0 / (1.0 + (d_a * d_a) / (w_a * w_a));

    float tilt_b = -0.52 - 0.14 * mids;
    float curve_b = 0.24 * cos(q.x * 1.25 + t1 * 0.52 - bpm_ph * 0.30 - seed * 1.1);
    float drift_b = 0.24 * cos(t2 * 0.48 + seed * 0.5);
    float d_b = q.y - q.x * tilt_b + curve_b + drift_b;
    float w_b = 0.20 + 0.09 * mids;
    float beam_b = 1.0 / (1.0 + (d_b * d_b) / (w_b * w_b));

    float tide_a = 0.52 + 0.48 * sin(q.x * 1.65 - bpm_ph * 0.46 - t0 * 0.32 + seed);
    float tide_b = 0.48 + 0.52 * cos(q.x * 1.30 + q.y * 0.90 + bpm_ph * 0.34 + t1 * 0.40 - seed * 0.8);

    float2 eq = q * float2(0.88, 1.16);
    float env_wide = exp2(-dot(eq, eq) * 1.52);
    float env_core = exp2(-r2 * (2.20 - 0.48 * bass));

    float a_lit = beam_a * tide_a;
    float b_lit = beam_b * tide_b;
    float cross_glow = a_lit * b_lit;

    float pulse = (0.5 + 0.5 * sin(sqrt(r2 + 0.02) * 2.1 - bpm_ph * 0.48)) * (0.10 + 0.20 * bass) * active;
    float body = (0.10 + 0.68 * a_lit + 0.44 * b_lit + pulse) * env_wide;
    float mid = (a_lit * a_lit * 0.64 + b_lit * b_lit * 0.52) * env_wide;
    float crest = (cross_glow * 0.95 + a_lit * a_lit * 0.30 + env_core * (0.42 + 0.26 * bass)) * env_wide;
    float tone = clamp(0.18 + 0.62 * b_lit + 0.20 * octave - q.y * 0.14, 0.0, 1.0);
    return float4(body, mid, crest, tone);
}

half4 main(float2 fragCoord) {
    float2 size = max(u_res, float2(1.0));
    float2 p_px = fragCoord;
    float k = max(u_k, 1.0);
    bool is_light = u_shadow.w > 0.5;
    float3 canvas = is_light ? float3(0.969, 0.969, 0.961) : float3(0.039, 0.039, 0.039);

    float2 focal = float2(0.5, 0.45) * size;
    float2 dp = (p_px - focal) / max(float2(size.x * 0.62, size.y * 0.44), float2(1.0));
    float d2 = dot(dp, dp);
    if (d2 >= 1.20) {
        return half4(canvas, 1.0);
    }
    float edge_fade = 1.0 - smoothstep(0.22, 1.08, sqrt(min(d2, 2.0)));

    float ref_h = max(min(size.y, max(size.x * 0.85, 420.0)), 1.0);
    float2 ref_size = float2(ref_h * (752.0 / 700.0), ref_h);
    float zoom = 1.22;

    float t0 = u_p0.x;
    float t1 = u_p0.y;
    float t2 = u_p0.z;
    float bpm_ph = u_p0.w;

    float bass = u_p1.x;
    float mids = u_p1.y;
    float highs = u_p1.z;
    float octave = u_p1.w;

    float tempo_n = u_p2.x;
    float energy = clamp(u_p2.y, 0.0, 1.0);
    float seed = u_p2.z;
    float active = u_p2.w;

    float3 shadow = u_shadow.rgb;
    float3 wash = u_wash.rgb;
    float3 hi_col = u_hi.rgb;
    float3 deep_col = u_deep.rgb;

    float2 p_norm = ((p_px - focal) / (ref_size * zoom)) * 2.18;
    float flute_px = 32.0 * k;
    float rel_x = (p_px.x - focal.x) / max(flute_px, 8.0);
    float flute_id = floor(rel_x);
    float f = fract(rel_x) * 2.0 - 1.0;

    float nx = f * 0.86;
    float nz = sqrt(max(1.0 - nx * nx, 0.10));
    float flute_cx = ((flute_id + 0.5) * flute_px / (ref_size.x * zoom)) * 2.18;
    float x_stepped = mix(p_norm.x, flute_cx, 0.38);
    float refr_x = -nx * (0.21 + 0.07 * mids + 0.04 * bass);
    float rib_wave = sin(flute_id * 0.44 - bpm_ph * 0.62 + t0 * 0.45 + seed);
    float rib_step = (nx * nx - 0.35) * 0.13 + sin(flute_id * 1.618 + seed * 2.1) * 0.055;
    float2 p_sample = float2(
        x_stepped + refr_x,
        p_norm.y + rib_step * (0.58 + 0.42 * mids) - rib_wave * (0.03 + 0.04 * bass) * active
    );

    float4 fld = fluted_field(p_sample, t0, t1, t2, bpm_ph, seed, bass, mids, octave, active);
    float dx_norm = (1.0 / max(ref_size.x * zoom, 1.0)) * 2.18;
    float4 fld_dx = fluted_field(p_sample + float2(dx_norm, 0.0), t0, t1, t2, bpm_ph, seed, bass, mids, octave, active);
    float d_body_x = fld_dx.x - fld.x;
    float d_crest_x = fld_dx.z - fld.z;

    float disp_px = (2.2 + 5.5 * highs) * k * nx;
    float disp_b = clamp(d_body_x * disp_px, -0.22, 0.22);
    float disp_c = clamp(d_crest_x * disp_px, -0.26, 0.26);

    float lens_curve = 0.80 + 0.26 * nz;
    float edge_groove = 1.0 - 0.28 * smoothstep(0.70, 1.0, abs(f));
    float lit_side = smoothstep(0.56, 0.93, f) * (1.0 - smoothstep(0.93, 1.0, f));
    float opp_glint = smoothstep(0.70, 0.96, -f) * (1.0 - smoothstep(0.96, 1.0, -f)) * 0.32;
    float rib_shimmer = 0.56 + 0.44 * rib_wave;
    float glass_spec = (lit_side + opp_glint) * (0.32 + 0.78 * highs + 0.14 * tempo_n) * rib_shimmer;

    float lum_base = (fld.x * 0.58 + fld.y * 0.48 + fld.z * 0.62) * lens_curve * edge_groove;
    float lum_r = max(lum_base + (disp_b * 0.58 + disp_c * 0.62) * lens_curve, 0.0);
    float lum_g = max(lum_base, 0.0);
    float lum_b = max(lum_base - (disp_b * 0.58 + disp_c * 0.62) * lens_curve, 0.0);

    float lift = (0.98 + 0.22 * energy) * edge_fade;
    float r_s = (lum_r * lift) / (1.0 + 0.48 * lum_r * lift);
    float g_s = (lum_g * lift) / (1.0 + 0.48 * lum_g * lift);
    float b_s = (lum_b * lift) / (1.0 + 0.48 * lum_b * lift);
    float avg_s = (r_s + g_s + b_s) * (1.0 / 3.0);

    float3 base_col = mix(deep_col, wash, 0.36 + 0.46 * fld.w);
    float3 crest_col = mix(wash, hi_col, 0.48 + 0.42 * fld.w);
    float3 pearl = float3(0.97, 0.98, 1.0);

    float c_r = clamp((fld.z + disp_c) * 1.18, 0.0, 1.0);
    float c_g = clamp(fld.z * 1.18, 0.0, 1.0);
    float c_b = clamp((fld.z - disp_c) * 1.18, 0.0, 1.0);
    float3 refr_rgb = float3(
        mix(base_col.r, crest_col.r, c_r) * r_s,
        mix(base_col.g, crest_col.g, c_g) * g_s,
        mix(base_col.b, crest_col.b, c_b) * b_s
    );
    float spec_amt = glass_spec * smoothstep(0.06, 0.55, avg_s) * edge_fade;

    float3 rgb = mix(shadow, base_col * (is_light ? 0.86 : 0.72), clamp(avg_s * (is_light ? 0.58 : 0.92), 0.0, 1.0));
    if (is_light) {
        rgb = mix(rgb, crest_col, clamp(fld.z * edge_fade * 0.58, 0.0, 1.0));
        rgb = mix(rgb, pearl, spec_amt * 0.55);
    } else {
        rgb = mix(rgb, clamp(refr_rgb * 1.28, float3(0.0), float3(1.0)), clamp(avg_s * 0.94, 0.0, 1.0));
        rgb = mix(rgb, mix(crest_col, pearl, 0.44 + 0.24 * highs), clamp(spec_amt * 0.78, 0.0, 0.72));
    }

    float alpha = smoothstep(0.0, 0.055, avg_s * 0.96 + spec_amt * 0.45);
    float3 final_rgb = mix(canvas, rgb, alpha);
    final_rgb = clamp(final_rgb + (ign(p_px) - 0.5) * (1.0 / 255.0), float3(0.0), float3(1.0));
    return half4(final_rgb, 1.0);
}
"""

private const val AMBIENT_STAGE_AGSL = """
uniform float2 u_res;
uniform float4 u_deepA;
uniform float4 u_midA;
uniform float4 u_hiA;
uniform float4 u_deepB;
uniform float4 u_midB;
uniform float4 u_hiB;
uniform float u_morph;
uniform float u_isLight;

float ign(float2 p) {
    return fract(52.9829189 * fract(dot(p, float2(0.06711056, 0.00583715))));
}

half4 main(float2 fragCoord) {
    float2 size = max(u_res, float2(1.0));
    bool light = u_isLight > 0.5;
    float t = clamp(abs(u_morph), 0.0, 1.0);
    float mt = t * t * (3.0 - 2.0 * t);

    float3 deep = mix(u_deepA.rgb, u_deepB.rgb, mt);
    float3 mid = mix(u_midA.rgb, u_midB.rgb, mt);
    float3 hi = mix(u_hiA.rgb, u_hiB.rgb, mt);
    float3 canvas = light ? float3(0.969, 0.969, 0.961) : float3(0.039, 0.039, 0.039);

    // Peak aligned to the mobile Now Playing cover center.
    float2 peak = float2(0.50, 0.34) * size;
    float r = length(fragCoord - peak);
    float reach = max(length(size), 1.0);
    float near = 1.0 - smoothstep(0.0, 0.80 * reach, r);

    // Soften overly bright white covers so white lyrics/text remain legible, while keeping warm/rich covers luminous like RUNE.
    float hi_luma = dot(hi, float3(0.2126, 0.7152, 0.0722));
    float dim = 1.0 - smoothstep(0.76, 0.98, hi_luma) * 0.34;
    float3 ground = mix(mix(deep, mid, near * 0.76), hi * dim, near * near * 0.42);

    float3 col;
    if (light) {
        col = mix(canvas, ground, 0.26);
    } else {
        col = mix(canvas, ground * (0.38 + 0.18 * near), 0.94);
    }
    col = clamp(col + (ign(fragCoord) - 0.5) * (1.8 / 255.0), float3(0.0), float3(1.0));
    return half4(col, 1.0);
}
"""

private const val FROST_RIM_AGSL = """
uniform float2 u_res;
uniform float u_k;
uniform float u_radius;
uniform float u_frost;
uniform float u_time;
uniform float u_isLight;
uniform float u_seed;

float hash21(float2 p) {
    float3 p3 = fract(float3(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float smoother(float x) {
    float t = clamp(x, 0.0, 1.0);
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

float ice_noise(float2 p) {
    float2 i = floor(p);
    float2 f = fract(p);
    float2 s = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + float2(1.0, 0.0));
    float c = hash21(i + float2(0.0, 1.0));
    float d = hash21(i + float2(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

float ice_fbm2(float2 p) {
    mat2 rot = mat2(0.80, 0.60, -0.60, 0.80);
    return ice_noise(p) * 0.66 + ice_noise(rot * p * 2.07 + float2(17.3, 9.2)) * 0.34;
}

float3 ice_noise_grad(float2 p) {
    float2 i = floor(p);
    float2 f = fract(p);
    float2 s = f * f * (3.0 - 2.0 * f);
    float2 ds = 6.0 * f * (1.0 - f);
    float a = hash21(i);
    float b = hash21(i + float2(1.0, 0.0));
    float c = hash21(i + float2(0.0, 1.0));
    float d = hash21(i + float2(1.0, 1.0));
    float k0 = a;
    float k1 = b - a;
    float k2 = c - a;
    float k3 = a - b - c + d;
    float val = k0 + k1 * s.x + k2 * s.y + k3 * s.x * s.y;
    float2 grad = ds * float2(k1 + k3 * s.y, k2 + k3 * s.x);
    return float3(val, grad.x, grad.y);
}

float3 ice_fbm2_grad(float2 p) {
    mat2 rot = mat2(0.80, 0.60, -0.60, 0.80);
    mat2 rotT = mat2(0.80, -0.60, 0.60, 0.80);
    float3 n0 = ice_noise_grad(p);
    float3 n1 = ice_noise_grad(rot * p * 2.07 + float2(17.3, 9.2));
    float2 g1 = (rotT * n1.yz) * 2.07;
    return float3(n0.x * 0.66 + n1.x * 0.34, n0.y * 0.66 + g1.x * 0.34, n0.z * 0.66 + g1.y * 0.34);
}

float3 sd_box_r_grad(float2 p, float2 b, float r) {
    float cr = clamp(r, 0.0, min(b.x, b.y));
    float2 s = float2(p.x < 0.0 ? -1.0 : 1.0, p.y < 0.0 ? -1.0 : 1.0);
    float2 q = abs(p) - b + float2(cr);
    float2 outside = max(q, float2(0.0));
    float out_len = length(outside);
    float d = out_len + min(max(q.x, q.y), 0.0) - cr;
    float2 g;
    if (out_len > 1e-4) {
        g = outside / out_len;
    } else if (q.x > q.y) {
        g = float2(1.0, 0.0);
    } else {
        g = float2(0.0, 1.0);
    }
    return float3(d, g.x * s.x, g.y * s.y);
}

half4 main(float2 fragCoord) {
    float k = max(u_k, 1.0);
    float2 half_sz = max(u_res * 0.5, float2(1.0));
    float2 q = fragCoord - half_sz;
    float3 sg = sd_box_r_grad(q, half_sz, u_radius);
    float sd = sg.x;
    float cov = clamp(0.5 - sd, 0.0, 1.0);
    if (cov <= 0.001) {
        return half4(0.0);
    }

    float dist = max(-sd, 0.0);
    float2 n2 = sg.yz / max(length(sg.yz), 1e-4);
    bool is_light = u_isLight > 0.5;
    float ny = clamp(q.y / max(half_sz.y, 1.0), -1.0, 1.0);
    float corner = abs((q.x * q.y) / max(half_sz.x * half_sz.y, 1.0));

    float3 out_col = float3(0.0);
    float out_a = 0.0;

    // 1. Subtle directional glass rim (matches liquid_glass.wgsl rim_w = 1.05 * k).
    float eff_w = max(1.05 * k * 1.05, 1.0);
    if (dist < eff_w) {
        float edge_line = 1.0 - smoother(dist / eff_w);
        float2 ldir = normalize(float2(-0.35, -0.94));
        float align = dot(n2, ldir);
        float key_side = clamp(align, 0.0, 1.0);
        float echo_side = clamp(-align, 0.0, 1.0);
        float directional = pow(key_side, 1.48) + pow(echo_side, 1.85) * 0.42;
        float up = clamp(0.5 - 0.5 * n2.y, 0.0, 1.0);
        float3 nrm = normalize(float3(-n2.x, -n2.y, 1.22));
        float spec_hit = pow(max(dot(nrm, normalize(float3(-ldir, 0.88))), 0.0), 16.0)
            + pow(max(dot(nrm, normalize(float3(ldir, 0.88))), 0.0), 16.0) * 0.35;
        if (is_light) {
            float shine = clamp((directional * 0.38 + spec_hit * 0.14) * edge_line, 0.0, 0.24);
            out_col = float3(1.0);
            out_a = shine;
        } else {
            float base_rim = 0.125 * edge_line * (0.50 + 0.50 * up);
            float shine = (directional * 0.14 * 0.78 + spec_hit * 0.14 * 0.45) * edge_line;
            out_col = float3(1.0);
            out_a = clamp(base_rim + shine, 0.0, 0.28);
        }
    }

    // 2. FBM frost rim (verbatim from liquid_glass.wgsl lines 183-224).
    if (u_frost > 0.001) {
        float frost_amt = u_frost;
        float frost_w = clamp(min(u_res.x, u_res.y) * 0.16, 6.5 * k, 16.5 * k);
        if (dist < frost_w) {
            float edge_t = 1.0 - clamp(dist / frost_w, 0.0, 1.0);
            float2 sp = q / k + float2(u_seed * 73.1, u_seed * 41.7);
            float2 uv = sp * 0.042;
            float2 w1 = float2(ice_fbm2(uv * 0.9 + float2(1.7, 3.1)), ice_fbm2(uv * 0.9 + float2(5.2, 1.3)));
            float2 warped = uv + (w1 - 0.5) * 0.65;
            float3 hg = ice_fbm2_grad(warped * 1.15);
            float fine = ice_fbm2(warped * 3.2 + float2(9.4, 4.1));
            float f_tex = smoothstep(0.20, 0.86, hg.x * 0.65 + fine * 0.35);
            float grain = (ice_noise(sp * 0.28 + w1 * 1.4) - 0.5) * 0.09 + (ice_noise(sp * 0.62) - 0.5) * 0.05;
            float spark_n = ice_noise(sp * 0.16 + w1 * 2.2);
            float glint = pow(max(spark_n, 0.0), 18.0) * (0.58 + 0.42 * sin(u_time * 1.6 + sp.x * 0.07 + sp.y * 0.05));

            float corner_bias = 0.68 + 0.42 * corner;
            float top_bias = clamp(0.84 - 0.22 * ny, 0.52, 1.0);
            float creep = smoothstep(0.18, 0.94, edge_t * 1.04 + (hg.x - 0.50) * 0.44) * corner_bias * top_bias;
            float frost_cover = clamp(creep * (0.34 + 0.66 * f_tex) + grain * creep * 0.65, 0.0, 1.0) * frost_amt;
            float rim_frost = (1.0 - smoother(dist / (4.5 * k))) * (0.24 + 0.36 * f_tex) * frost_amt;

            float2 f_nrm = hg.yz * 0.42;
            float3 surface_n = normalize(float3(-f_nrm.x, -f_nrm.y, 1.65));
            float3 key_l = normalize(float3(-0.38, -0.78, 0.94));
            float spec = pow(max(dot(surface_n, key_l), 0.0), 14.0) * 0.18 * creep * frost_amt;

            float3 glacier_mist = is_light ? float3(0.76, 0.89, 0.98) : float3(0.68, 0.85, 0.97);
            float3 glacier_hi = float3(0.90, 0.96, 1.0);

            float mist_a = clamp(frost_cover * (is_light ? 0.38 : 0.32), 0.0, 0.36);
            float rim_a = clamp(rim_frost * 0.32, 0.0, 0.24);
            float hi_boost = spec + glint * creep * frost_amt * 0.46;

            float3 f_col = mix(glacier_mist, glacier_hi, clamp(rim_a * 2.2 + hi_boost * 2.0, 0.0, 1.0));
            float f_a = clamp(mist_a + rim_a * (1.0 - mist_a) + hi_boost * 0.65, 0.0, 0.58);

            out_col = mix(out_col, f_col, f_a / max(out_a + f_a, 1e-4));
            out_a = clamp(out_a + f_a * (1.0 - out_a), 0.0, 0.68);
        }

        // 3. Subtle snow cap resting along the top rim (verbatim from liquid_glass.wgsl lines 226-254).
        float snow_cap_px = 2.6 * k * frost_amt;
        if (snow_cap_px > 0.25 * k && q.y < 0.0 && n2.y < -0.22) {
            float x_n = abs(q.x / max(half_sz.x, 1.0));
            float x_taper = smoothstep(0.98, 0.62, x_n);
            if (x_taper > 0.01) {
                float gx = (q.x / k) * 0.08 + u_seed * 17.3;
                float bumps = 0.72 + 0.18 * sin(gx * 2.1) + 0.10 * cos(gx * 5.3 + u_seed * 6.2831853);
                float cap_h = snow_cap_px * x_taper * bumps;
                float cap_sd = dist - cap_h;
                if (cap_sd < 3.2 * k) {
                    float cap_cov = smoothstep(1.0 * k, -0.65 * k, cap_sd);
                    if (cap_cov > 0.002) {
                        float depth_f = clamp(dist / max(cap_h, 1.0 * k), 0.0, 1.0);
                        float3 cap_top = float3(0.98, 0.99, 1.0);
                        float3 cap_under = is_light ? float3(0.68, 0.82, 0.95) : float3(0.72, 0.85, 0.96);
                        float3 s_rgb = mix(cap_top, cap_under, smoothstep(0.25, 1.0, depth_f));
                        float s_a = cap_cov * (is_light ? 0.82 : 0.88);
                        out_col = mix(out_col, s_rgb, s_a);
                        out_a = clamp(out_a + s_a * (1.0 - out_a), 0.0, 0.92);
                    }
                }
            }
        }
    }

    float final_a = clamp(out_a * cov, 0.0, 1.0);
    return half4(out_col * final_a, final_a);
}
"""

private const val WINTER_SNOW_AGSL = """
uniform float2 u_res;
uniform float u_k;
uniform float u_time;
uniform float u_mode;
uniform float u_density;
uniform float u_isLight;

float2 snow_hash(float2 p) {
    float3 p3 = fract(float3(p.x, p.y, p.x) * float3(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

float seg_dist(float2 p, float2 a, float2 b) {
    float2 pa = p - a;
    float2 ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

float snowflake_crystal(float2 q_in, float r2, float2 h1, float2 h2, float size, float t, float aa, float softness) {
    float max_r = size * 1.24;
    if (r2 > max_r * max_r) return 0.0;
    float spin_dir = (h2.y > 0.5) ? 1.0 : -1.0;
    float flutter_t = t * (0.68 + 0.54 * h2.x) + h1.y * 6.2831853;
    float cos_fl = abs(cos(flutter_t));
    float rot = h1.x * 6.2831853 + t * (0.18 + 0.36 * h2.x) * spin_dir + sin(flutter_t) * 0.24;
    float c = cos(rot);
    float s = sin(rot);
    float bank = 0.48 + 0.52 * cos_fl;
    float2 q = float2(q_in.x * c - q_in.y * s, (q_in.x * s + q_in.y * c) / bank);

    float r = length(q);
    if (r > size * 1.18) return 0.0;

    float2 wp = abs(q);
    if (wp.y * 1.7320508 > wp.x) {
        wp = float2(0.5 * wp.x + 0.8660254 * wp.y, abs(-0.8660254 * wp.x + 0.5 * wp.y));
    }
    float2 dir60 = float2(0.5, 0.8660254);

    float kind = fract(h1.x * 3.17 + h2.y * 5.41);
    float thick = size * (0.044 + 0.022 * h1.y);
    float arm_taper = 1.0 - 0.38 * clamp(wp.x / max(size, 1e-4), 0.0, 1.0);
    float d = seg_dist(wp, float2(0.0), float2(size * 0.96, 0.0)) - thick * arm_taper;

    if (kind < 0.32) {
        float b1_x = size * (0.32 + 0.10 * h1.x);
        float b1_l = size * (0.30 + 0.14 * h2.x);
        d = min(d, seg_dist(wp, float2(b1_x, 0.0), float2(b1_x, 0.0) + dir60 * b1_l) - thick * 0.74);
        float b2_x = size * (0.58 + 0.10 * h2.x);
        float b2_l = size * (0.20 + 0.12 * h1.y);
        d = min(d, seg_dist(wp, float2(b2_x, 0.0), float2(b2_x, 0.0) + dir60 * b2_l) - thick * 0.64);
        float b3_x = size * 0.80;
        float b3_l = size * (0.11 + 0.06 * h1.x);
        d = min(d, seg_dist(wp, float2(b3_x, 0.0), float2(b3_x, 0.0) + dir60 * b3_l) - thick * 0.52);
    } else if (kind < 0.60) {
        float core_r = size * (0.22 + 0.10 * h2.x);
        float hex_d = max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - core_r;
        d = min(d, abs(hex_d) - thick * 0.72);
        d = min(d, seg_dist(wp, float2(size * 0.44, 0.0), float2(size * 0.44, 0.0) + dir60 * (size * 0.30)) - thick * 0.68);
        d = min(d, seg_dist(wp, float2(size * 0.64, 0.0), float2(size * 0.64, 0.0) + dir60 * (size * 0.22)) - thick * 0.60);
        d = min(d, seg_dist(wp, float2(size * 0.82, 0.0), float2(size * 0.82, 0.0) + dir60 * (size * 0.12)) - thick * 0.50);
    } else if (kind < 0.82) {
        float core_r = size * (0.30 + 0.08 * h1.y);
        float hex_outer = max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - core_r;
        d = min(d, abs(hex_outer + size * 0.06) - thick * 0.90);
        d = min(d, max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - size * 0.16);
        float2 tip = wp - float2(size * 0.86, 0.0);
        d = min(d, (abs(tip.x) * 0.85 + abs(tip.y) * 1.45) - size * 0.11);
    } else {
        d = min(d, seg_dist(wp, float2(size * 0.48, 0.0), float2(size * 0.48, 0.0) + dir60 * (size * 0.22)) - thick * 0.62);
        d = min(d, max(wp.x * 0.8660254 + wp.y * 0.5, wp.y) - size * 0.18);
        float2 tip = wp - float2(size * 0.90, 0.0);
        d = min(d, (abs(tip.x) + abs(tip.y) * 1.55) - size * 0.10);
    }

    float edge_aa = aa * (1.0 + softness * 1.85);
    float crystal = smoothstep(edge_aa, -aa * 0.5, d);
    float ridge = exp2(-abs(d) / max(thick * 0.59, 0.006)) * 0.25;
    float halo = exp2(-r / max(size * 0.43, 0.01)) * 0.14;
    float bg = max(1.0 - cos_fl, 0.0);
    float bg2 = bg * bg;
    float bg4 = bg2 * bg2;
    float bank_glint = bg4 * bg4 * 0.42;
    float glint = 0.78 + bank_glint + 0.12 * sin(t * (2.6 + h2.x * 2.2) + h1.y * 12.0);
    return clamp((crystal * 0.96 + ridge + halo * (0.45 + 0.55 * softness)) * glint, 0.0, 1.0);
}

float snow_tuft(float2 q, float r2, float r, float2 h1, float t) {
    if (r2 > r * r * 1.35) return 0.0;
    float d = sqrt(r2);
    float core = smoothstep(r * 0.82, r * 0.10, d);
    float halo = exp(-d / max(r * 0.52, 0.005)) * 0.36;
    float twinkle = 0.80 + 0.20 * sin(t * (2.1 + h1.x * 2.4) + h1.y * 15.0);
    return clamp((core * 0.84 + halo) * twinkle, 0.0, 1.0);
}

float snow_layer(float2 snow_uv, float scale, float speed, float drift, float radius, float t, float seed, float mode, float occ, float softness) {
    float breeze = sin(t * 0.24 + seed * 0.9 + snow_uv.y * 0.85) * drift;
    float2 p = float2(snow_uv.x * scale + breeze, snow_uv.y * scale - t * speed);
    float2 cell = floor(p);
    float2 f = fract(p) - 0.5;
    float2 h1 = snow_hash(cell + float2(seed * 19.3, seed * 7.1));
    float2 h2 = snow_hash(cell + float2(seed * 41.7 + 3.1, seed * 13.9 + 5.7));
    if (h2.x > occ) return 0.0;

    float r = radius * (0.64 + 0.50 * h1.y);
    float flake_r = r * 1.50;
    bool is_tuft = (mode > 1.5) || (mode > 0.5 && h2.y > 0.44);
    float bound_r = is_tuft ? (r * 1.18) : (flake_r * 1.24);
    float2 q0 = f - (h1 - 0.5) * 0.54;
    if (abs(q0.x) > bound_r + 0.165 || abs(q0.y) > bound_r + 0.03) return 0.0;

    float sway_t = t * (0.72 + h1.x * 0.95) + h1.y * 6.2831853;
    float2 q = q0 - float2(sin(sway_t) * 0.16, cos(sway_t * 2.0) * 0.025);
    float r2 = dot(q, q);
    if (r2 > bound_r * bound_r) return 0.0;
    float bright = 0.54 + 0.46 * h1.x;
    if (is_tuft) {
        return snow_tuft(q, r2, r, h1, t) * bright;
    }
    float aa = max(0.012, r * 0.13);
    return snowflake_crystal(q, r2, h1, h2, flake_r, t, aa, softness) * bright;
}

half4 main(float2 fragCoord) {
    float k = max(u_k, 1.0);
    float2 snow_uv = (fragCoord / k) / 620.0;
    float r_mul = 0.82;
    float density = max(u_density, 0.10);
    float t = u_time;
    bool is_light = u_isLight > 0.5;

    float s1 = snow_layer(snow_uv, 13.5, 0.42, 0.24, 0.058 * r_mul, t, 1.0, 2.0, clamp(0.62 * density, 0.16, 1.0), 0.72) * 0.36;
    float s2 = snow_layer(snow_uv, 9.4, 0.62, 0.34, 0.072 * r_mul, t, 2.7, u_mode, clamp(0.56 * density, 0.14, 1.0), 0.28) * 0.56;
    float s3 = snow_layer(snow_uv, 6.8, 0.86, 0.44, 0.076 * r_mul, t, 5.1, u_mode, clamp(0.46 * density, 0.10, 0.94), 0.08) * 0.62;
    float s4 = snow_layer(snow_uv, 4.9, 1.12, 0.56, 0.088 * r_mul, t, 8.3, u_mode, clamp(0.24 * density, 0.05, 0.58), 0.0) * 0.64;
    float snow = clamp(s1 + s2 + s3 + s4, 0.0, 1.0);

    float alpha = snow * (is_light ? 0.44 : 0.72);
    if (alpha <= 0.002) return half4(0.0);
    float3 rgb = is_light ? float3(0.42, 0.58, 0.80) : float3(0.93, 0.97, 1.0);
    return half4(rgb * alpha, alpha);
}
"""

private fun hslRgb(hDeg: Float, s: Float, l: Float): FloatArray {
    val h = ((hDeg % 360f) + 360f) % 360f / 60f
    val c = (1f - abs(2f * l - 1f)) * s
    val x = c * (1f - abs(h % 2f - 1f))
    val (r1, g1, b1) = when (h.toInt()) {
        0 -> Triple(c, x, 0f)
        1 -> Triple(x, c, 0f)
        2 -> Triple(0f, c, x)
        3 -> Triple(0f, x, c)
        4 -> Triple(x, 0f, c)
        else -> Triple(c, 0f, x)
    }
    val m = l - c * 0.5f
    return floatArrayOf(
        (r1 + m).coerceIn(0f, 1f),
        (g1 + m).coerceIn(0f, 1f),
        (b1 + m).coerceIn(0f, 1f),
    )
}

private fun normalizeCoverRgb(c: Color, light: Boolean): FloatArray {
    val luma = 0.2126f * c.red + 0.7152f * c.green + 0.0722f * c.blue
    val target = if (light) 0.46f else 0.58f
    val out = if (luma < 0.025f) {
        floatArrayOf(target, target, target)
    } else {
        val gain = (target / luma).coerceIn(0.45f, 3.2f)
        floatArrayOf(
            (c.red * gain).coerceIn(0f, 1f),
            (c.green * gain).coerceIn(0f, 1f),
            (c.blue * gain).coerceIn(0f, 1f),
        )
    }
    val grey = 0.2126f * out[0] + 0.7152f * out[1] + 0.0722f * out[2]
    for (i in 0..2) {
        out[i] = (grey + (out[i] - grey) * 1.16f).coerceIn(0f, 1f)
    }
    return out
}

private fun lerpRgb(a: FloatArray, b: FloatArray, t: Float): FloatArray = floatArrayOf(
    a[0] + (b[0] - a[0]) * t,
    a[1] + (b[1] - a[1]) * t,
    a[2] + (b[2] - a[2]) * t,
)

private data class WaveStops(
    val shadow: FloatArray,
    val wash: FloatArray,
    val crest: FloatArray,
    val deep: FloatArray,
)

private fun computeWaveStops(
    hasCover: Boolean,
    c0: Color,
    c1: Color,
    accent: Color,
    deepSrc: Color,
    presetHue: Float,
    light: Boolean,
): WaveStops {
    val canvas = if (light) floatArrayOf(0.969f, 0.969f, 0.961f) else floatArrayOf(0.039f, 0.039f, 0.039f)
    val rgb = if (!hasCover) {
        hslRgb(presetHue, if (light) 0.70f else 0.74f, 0.50f)
    } else {
        normalizeCoverRgb(
            Color(
                red = (c0.red * 0.48f + accent.red * 0.34f + c1.red * 0.18f).coerceIn(0f, 1f),
                green = (c0.green * 0.48f + accent.green * 0.34f + c1.green * 0.18f).coerceIn(0f, 1f),
                blue = (c0.blue * 0.48f + accent.blue * 0.34f + c1.blue * 0.18f).coerceIn(0f, 1f),
            ),
            light,
        )
    }
    val sec = if (hasCover) normalizeCoverRgb(c1, light) else rgb
    val deep = if (hasCover) normalizeCoverRgb(deepSrc, light) else floatArrayOf(rgb[0] * 0.72f, rgb[1] * 0.72f, rgb[2] * 0.72f)

    return if (light) {
        WaveStops(
            shadow = floatArrayOf(canvas[0] * 0.96f + rgb[0] * 0.04f, canvas[1] * 0.96f + rgb[1] * 0.04f, canvas[2] * 0.96f + rgb[2] * 0.04f),
            wash = floatArrayOf(canvas[0] * 0.42f + rgb[0] * 0.58f, canvas[1] * 0.42f + rgb[1] * 0.58f, canvas[2] * 0.42f + rgb[2] * 0.58f),
            crest = floatArrayOf(sec[0] * 0.85f + 0.15f, sec[1] * 0.85f + 0.15f, sec[2] * 0.85f + 0.15f),
            deep = deep,
        )
    } else {
        WaveStops(
            shadow = floatArrayOf(canvas[0] * 0.97f + rgb[0] * 0.03f, canvas[1] * 0.97f + rgb[1] * 0.03f, canvas[2] * 0.97f + rgb[2] * 0.03f),
            wash = floatArrayOf(rgb[0] * 0.78f, rgb[1] * 0.78f, rgb[2] * 0.78f),
            crest = floatArrayOf(sec[0] * 0.66f + 0.34f, sec[1] * 0.66f + 0.34f, sec[2] * 0.66f + 0.34f),
            deep = deep,
        )
    }
}

private object SharedShaderClock {
    var phaseSec: Float = 0f
        private set
    private var lastFrameNs: Long = 0L

    fun advance(frameNs: Long): Float {
        if (lastFrameNs != 0L) {
            val dt = ((frameNs - lastFrameNs) / 1_000_000_000.0).toFloat()
            if (dt > 0f && dt < 0.12f) {
                phaseSec += dt
            }
        }
        lastFrameNs = frameNs
        return phaseSec
    }

    fun resetFrameAnchor() {
        lastFrameNs = 0L
    }
}

@Composable
fun rememberShaderTimeState(enabled: Boolean = true): State<Float> {
    val time = remember { mutableFloatStateOf(SharedShaderClock.phaseSec) }
    val lifecycleOwner = LocalLifecycleOwner.current
    LaunchedEffect(enabled, lifecycleOwner) {
        if (!enabled) {
            SharedShaderClock.resetFrameAnchor()
            return@LaunchedEffect
        }
        val minStepNs = DevicePerf.shaderFrameIntervalNanos
        lifecycleOwner.lifecycle.repeatOnLifecycle(Lifecycle.State.RESUMED) {
            SharedShaderClock.resetFrameAnchor()
            var lastEmitNs = 0L
            while (true) {
                withFrameNanos { frameNs ->
                    if (lastEmitNs == 0L || frameNs - lastEmitNs >= minStepNs) {
                        time.floatValue = SharedShaderClock.advance(frameNs)
                        lastEmitNs = frameNs
                    }
                }
            }
        }
    }
    return time
}

@Composable
fun rememberShaderTime(enabled: Boolean = true): Float = rememberShaderTimeState(enabled).value

@Composable
fun FlutedWaveStageBackground(
    hasCover: Boolean,
    colorA: Color,
    colorB: Color,
    colorC: Color,
    deepA: Color,
    nextA: Color,
    nextB: Color,
    nextC: Color,
    deepB: Color,
    morphProgress: Float,
    bass: Float,
    mids: Float,
    highs: Float,
    energy: Float,
    active: Float,
    presetHue: Float = 216f,
    isLight: Boolean,
    animate: Boolean,
    modifier: Modifier = Modifier,
) {
    val timeState = rememberShaderTimeState(animate)
    val density = LocalDensity.current.density
    val smoothColorA = animateColorAsState(colorA, tween(420), label = "waveColA").value
    val smoothColorB = animateColorAsState(colorB, tween(420), label = "waveColB").value
    val smoothColorC = animateColorAsState(colorC, tween(420), label = "waveColC").value
    val smoothDeepA = animateColorAsState(deepA, tween(420), label = "waveDeepA").value
    val stopsA = remember(hasCover, smoothColorA, smoothColorB, smoothColorC, smoothDeepA, presetHue, isLight) {
        computeWaveStops(hasCover, smoothColorA, smoothColorC, smoothColorB, smoothDeepA, presetHue, isLight)
    }
    val stopsB = remember(hasCover, nextA, nextB, nextC, deepB, presetHue, isLight) {
        computeWaveStops(hasCover, nextA, nextC, nextB, deepB, presetHue, isLight)
    }
    val mt = abs(morphProgress).coerceIn(0f, 1f).let { it * it * (3f - 2f * it) }

    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        val shader = remember { RuntimeShader(FLUTED_WAVE_AGSL) }
        val brush = remember(shader) { ShaderBrush(shader) }
        Box(
            modifier = modifier
                .fillMaxSize()
                .drawBehind {
                    val sh = lerpRgb(stopsA.shadow, stopsB.shadow, mt)
                    val wa = lerpRgb(stopsA.wash, stopsB.wash, mt)
                    val cr = lerpRgb(stopsA.crest, stopsB.crest, mt)
                    val dp = lerpRgb(stopsA.deep, stopsB.deep, mt)
                    val tCont = timeState.value + 11.4f
                    shader.setFloatUniform("u_res", size.width, size.height)
                    shader.setFloatUniform("u_k", density)
                    shader.setFloatUniform("u_p0", tCont * 0.40f, tCont * 0.26f, tCont * 0.17f, tCont * 1.15f)
                    shader.setFloatUniform(
                        "u_p1",
                        bass.coerceIn(0.18f, 1f),
                        mids.coerceIn(0.24f, 1f),
                        highs.coerceIn(0.20f, 1f),
                        0.48f,
                    )
                    shader.setFloatUniform("u_p2", 0.50f, energy.coerceIn(0.22f, 1f), 4.17f, active.coerceIn(0.55f, 1f))
                    shader.setFloatUniform("u_shadow", sh[0], sh[1], sh[2], if (isLight) 1f else 0f)
                    shader.setFloatUniform("u_wash", wa[0], wa[1], wa[2], 0f)
                    shader.setFloatUniform("u_hi", cr[0], cr[1], cr[2], 0f)
                    shader.setFloatUniform("u_deep", dp[0], dp[1], dp[2], 0f)
                    drawRect(brush = brush)
                },
        )
    } else {
        Box(
            modifier = modifier
                .fillMaxSize()
                .drawWithCache {
                    val wa = lerpRgb(stopsA.wash, stopsB.wash, mt)
                    val dp = lerpRgb(stopsA.deep, stopsB.deep, mt)
                    val base = if (isLight) Color(0xFFF7F7F5) else Color(0xFF0A0A0A)
                    val radial = Brush.radialGradient(
                        colors = listOf(
                            Color(wa[0], wa[1], wa[2], 0.85f),
                            Color(dp[0], dp[1], dp[2], 0.36f),
                            base,
                        ),
                        center = Offset(size.width * 0.5f, size.height * 0.45f),
                        radius = size.maxDimension * 0.58f,
                    )
                    val ribW = 32f * density
                    onDrawBehind {
                        drawRect(base)
                        drawRect(radial)

                        var x = 0f
                        while (x < size.width) {
                            drawRect(
                                brush = Brush.horizontalGradient(
                                    0f to Color.Black.copy(alpha = 0.14f),
                                    0.45f to Color.White.copy(alpha = if (isLight) 0.08f else 0.045f),
                                    0.88f to Color.White.copy(alpha = if (isLight) 0.14f else 0.09f),
                                    1f to Color.Black.copy(alpha = 0.16f),
                                    startX = x,
                                    endX = x + ribW,
                                ),
                                topLeft = Offset(x, 0f),
                                size = androidx.compose.ui.geometry.Size(ribW, size.height),
                            )
                            x += ribW
                        }
                    }
                },
        )
    }
}

@Composable
fun AmbientStageBackground(
    deepA: Color,
    midA: Color,
    hiA: Color,
    deepB: Color = deepA,
    midB: Color = midA,
    hiB: Color = hiA,
    morphProgress: Float = 0f,
    isLight: Boolean,
    animate: Boolean = true,
    modifier: Modifier = Modifier,
) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        val shader = remember { RuntimeShader(AMBIENT_STAGE_AGSL) }
        val brush = remember(shader) { ShaderBrush(shader) }
        Box(
            modifier = modifier
                .fillMaxSize()
                .drawBehind {
                    shader.setFloatUniform("u_res", size.width, size.height)
                    shader.setFloatUniform("u_deepA", deepA.red, deepA.green, deepA.blue, 1f)
                    shader.setFloatUniform("u_midA", midA.red, midA.green, midA.blue, 1f)
                    shader.setFloatUniform("u_hiA", hiA.red, hiA.green, hiA.blue, 1f)
                    shader.setFloatUniform("u_deepB", deepB.red, deepB.green, deepB.blue, 1f)
                    shader.setFloatUniform("u_midB", midB.red, midB.green, midB.blue, 1f)
                    shader.setFloatUniform("u_hiB", hiB.red, hiB.green, hiB.blue, 1f)
                    shader.setFloatUniform("u_morph", morphProgress)
                    shader.setFloatUniform("u_isLight", if (isLight) 1f else 0f)
                    drawRect(brush = brush)
                },
        )
    } else {
        val t = abs(morphProgress).coerceIn(0f, 1f)
        fun mixC(a: Color, b: Color) = Color(
            red = a.red + (b.red - a.red) * t,
            green = a.green + (b.green - a.green) * t,
            blue = a.blue + (b.blue - a.blue) * t,
            alpha = 1f,
        )
        Box(
            modifier = modifier
                .fillMaxSize()
                .drawWithCache {
                    val m = mixC(midA, midB)
                    val d = mixC(deepA, deepB)
                    val h = mixC(hiA, hiB)
                    val brush = Brush.radialGradient(
                        colors = listOf(h.copy(alpha = 0.28f), m.copy(alpha = 0.56f), d.copy(alpha = 0.88f), Color(0xFF0A0A0A)),
                        center = Offset(size.width * 0.5f, size.height * 0.34f),
                        radius = size.maxDimension * 0.82f,
                    )
                    onDrawBehind {
                        drawRect(if (isLight) Color(0xFFF7F7F5) else Color(0xFF0A0A0A))
                        drawRect(brush)
                    }
                },
        )
    }
}

fun Modifier.glintFrostRim(
    radiusPx: Float,
    density: Float,
    frostStrength: Float,
    isLight: Boolean,
    seed: Float = 1f,
    time: Float = 0f,
): Modifier = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
    drawWithCache {
        val shader = RuntimeShader(FROST_RIM_AGSL)
        val brush = ShaderBrush(shader)
        onDrawWithContent {
            drawContent()
            shader.setFloatUniform("u_res", size.width, size.height)
            shader.setFloatUniform("u_k", density)
            shader.setFloatUniform("u_radius", radiusPx)
            shader.setFloatUniform("u_frost", frostStrength)
            shader.setFloatUniform("u_time", time)
            shader.setFloatUniform("u_isLight", if (isLight) 1f else 0f)
            shader.setFloatUniform("u_seed", seed)
            drawRect(brush = brush)
        }
    }
} else {
    drawWithCache {
        val rimColor = if (frostStrength > 0.05f) {
            Color(0xFFCDE6FF).copy(alpha = if (isLight) 0.38f else 0.28f)
        } else {
            (if (isLight) Color.Black else Color.White).copy(alpha = 0.14f)
        }
        val strokeW = (1.15f * density).coerceAtLeast(1f)
        val cr = androidx.compose.ui.geometry.CornerRadius(radiusPx, radiusPx)
        onDrawWithContent {
            drawContent()
            drawRoundRect(
                color = rimColor,
                cornerRadius = cr,
                style = androidx.compose.ui.graphics.drawscope.Stroke(width = strokeW),
            )
        }
    }
}

private data class SnowFlake(
    val xFrac: Float,
    val yFrac: Float,
    val radiusDp: Float,
    val speed: Float,
    val driftAmp: Float,
    val driftFreq: Float,
    val phase: Float,
    val crystal: Boolean,
    val alpha: Float,
)

@Composable
fun WinterSnowOverlay(
    enabled: Boolean,
    style: String,
    density: String,
    isLight: Boolean,
    modifier: Modifier = Modifier,
) {
    if (!enabled) return
    val timeState = rememberShaderTimeState(enabled = true)
    val screenDensity = LocalDensity.current.density
    val densityMul = when (density.lowercase()) {
        "low", "light", "sparse" -> 0.55f
        "high", "heavy", "dense" -> 1.55f
        else -> density.toFloatOrNull() ?: 1.0f
    }

    if (DevicePerf.useGpuSnowShader && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        val shader = remember { RuntimeShader(WINTER_SNOW_AGSL) }
        val brush = remember(shader) { ShaderBrush(shader) }
        val mode = when (style.lowercase()) {
            "flakes" -> 0f
            "tufts", "snow" -> 2f
            else -> 1f
        }
        Box(
            modifier = modifier
                .fillMaxSize()
                .drawBehind {
                    shader.setFloatUniform("u_res", size.width, size.height)
                    shader.setFloatUniform("u_k", screenDensity)
                    shader.setFloatUniform("u_time", timeState.value)
                    shader.setFloatUniform("u_mode", mode)
                    shader.setFloatUniform("u_density", densityMul.coerceIn(0.25f, 2.0f))
                    shader.setFloatUniform("u_isLight", if (isLight) 1f else 0f)
                    drawRect(brush = brush)
                },
        )
    } else {
        val maxFlakes = if (DevicePerf.tier == PerfTier.LOW) 28 else 72
        val count = (40 * densityMul).toInt().coerceIn(14, maxFlakes)
        val flakes = remember(count, style) {
            val rng = Random(202612)
            List(count) {
                val crystal = when (style.lowercase()) {
                    "flakes" -> true
                    "tufts", "snow" -> false
                    else -> rng.nextFloat() < 0.40f
                }
                SnowFlake(
                    xFrac = rng.nextFloat(),
                    yFrac = rng.nextFloat(),
                    radiusDp = if (crystal) 2.2f + rng.nextFloat() * 3.0f else 1.1f + rng.nextFloat() * 2.2f,
                    speed = 0.030f + rng.nextFloat() * 0.065f,
                    driftAmp = 0.012f + rng.nextFloat() * 0.028f,
                    driftFreq = 0.35f + rng.nextFloat() * 0.65f,
                    phase = rng.nextFloat() * 6.28318f,
                    crystal = crystal,
                    alpha = 0.24f + rng.nextFloat() * 0.42f,
                )
            }
        }
        val baseColor = if (isLight) Color(0xFF6B94CC) else Color(0xFFEDF7FF)
        Canvas(modifier = modifier.fillMaxSize()) {
            val t = timeState.value
            val w = size.width
            val h = size.height
            flakes.forEach { f ->
                val y = ((f.yFrac + t * f.speed) % 1.08f - 0.04f) * h
                val x = ((f.xFrac + sin(t * f.driftFreq + f.phase) * f.driftAmp + 1f) % 1f) * w
                val rPx = f.radiusDp * this.density
                val col = baseColor.copy(alpha = f.alpha)
                if (f.crystal) {
                    val rot = (t * 16f + f.phase * 57f) % 360f
                    rotate(degrees = rot, pivot = Offset(x, y)) {
                        for (arm in 0 until 3) {
                            val ang = (arm * PI / 3.0).toFloat()
                            val dx = cos(ang) * rPx
                            val dy = sin(ang) * rPx
                            drawLine(
                                color = col,
                                start = Offset(x - dx, y - dy),
                                end = Offset(x + dx, y + dy),
                                strokeWidth = (rPx * 0.16f).coerceAtLeast(0.8f),
                                cap = StrokeCap.Round,
                            )
                        }
                    }
                } else {
                    drawCircle(color = col, radius = rPx * 0.68f, center = Offset(x, y))
                }
            }
        }
    }
}

private data class Butterfly(
    var x: Float,
    var y: Float,
    var vx: Float,
    var vy: Float,
    val wingHueShift: Float,
    val sizeDp: Float,
    val flapSpeed: Float,
    val phase: Float,
)

@Composable
fun ButterflyOverlay(
    enabled: Boolean,
    count: Int,
    accent: Color,
    pointer: Offset? = null,
    modifier: Modifier = Modifier,
) {
    if (!enabled || count <= 0) return
    val timeState = rememberShaderTimeState(enabled = true)
    val bugs = remember(count) {
        val rng = Random(7711)
        List(count.coerceIn(1, 20)) {
            Butterfly(
                x = 0.15f + rng.nextFloat() * 0.7f,
                y = 0.15f + rng.nextFloat() * 0.7f,
                vx = (rng.nextFloat() - 0.5f) * 0.08f,
                vy = (rng.nextFloat() - 0.5f) * 0.08f,
                wingHueShift = rng.nextFloat() * 0.25f,
                sizeDp = 12f + rng.nextFloat() * 9f,
                flapSpeed = 7f + rng.nextFloat() * 4.5f,
                phase = rng.nextFloat() * 6.28318f,
            )
        }
    }
    val leftWing = remember { Path() }
    val rightWing = remember { Path() }

    Canvas(modifier = modifier.fillMaxSize()) {
        val time = timeState.value
        val w = size.width
        val h = size.height
        val dt = 0.016f
        bugs.forEachIndexed { idx, b ->
            val wanderX = cos(time * (0.45f + idx * 0.07f) + b.phase) * 0.045f
            val wanderY = sin(time * (0.38f + idx * 0.09f) + b.phase * 1.3f) * 0.045f
            b.vx = (b.vx + wanderX * dt).coerceIn(-0.14f, 0.14f)
            b.vy = (b.vy + wanderY * dt).coerceIn(-0.14f, 0.14f)
            if (pointer != null && w > 1f && h > 1f) {
                val px = pointer.x / w
                val py = pointer.y / h
                val dx = px - b.x
                val dy = py - b.y
                val dist = hypot(dx, dy).coerceAtLeast(0.02f)
                if (dist < 0.35f) {
                    b.vx += (dx / dist) * 0.18f * dt
                    b.vy += (dy / dist) * 0.18f * dt
                }
            }
            b.x = (b.x + b.vx * dt).let { if (it < 0.04f) 0.96f else if (it > 0.96f) 0.04f else it }
            b.y = (b.y + b.vy * dt).let { if (it < 0.06f) 0.94f else if (it > 0.94f) 0.06f else it }

            val cx = b.x * w
            val cy = b.y * h
            val headingDeg = (atan2(b.vy, b.vx) * 180.0 / PI).toFloat() + 90f
            val flap = 0.25f + 0.75f * abs(sin(time * b.flapSpeed + b.phase))
            val r = b.sizeDp * this.density
            val wingColor = Color(
                red = (accent.red + b.wingHueShift).coerceIn(0f, 1f),
                green = (accent.green + 0.12f).coerceIn(0f, 1f),
                blue = (accent.blue + 0.15f).coerceIn(0f, 1f),
                alpha = 0.82f,
            )

            withTransform({
                translate(cx, cy)
                rotate(headingDeg)
            }) {
                leftWing.reset()
                leftWing.moveTo(0f, 0f)
                leftWing.cubicTo(-r * 0.95f * flap, -r * 0.85f, -r * 1.1f * flap, r * 0.25f, 0f, r * 0.35f)
                leftWing.close()

                rightWing.reset()
                rightWing.moveTo(0f, 0f)
                rightWing.cubicTo(r * 0.95f * flap, -r * 0.85f, r * 1.1f * flap, r * 0.25f, 0f, r * 0.35f)
                rightWing.close()

                drawPath(leftWing, color = wingColor)
                drawPath(rightWing, color = wingColor)
                drawLine(
                    color = Color.White.copy(alpha = 0.7f),
                    start = Offset(0f, -r * 0.35f),
                    end = Offset(0f, r * 0.4f),
                    strokeWidth = 1.5f,
                    cap = StrokeCap.Round,
                )
            }
        }
    }
}

private const val STATION_RIBBON_AGSL = """
uniform float2 u_res;
uniform float u_k;
uniform float u_time;
uniform float u_seed;
uniform float3 u_hsl;
uniform float u_active;
uniform float u_music;
uniform float u_is_light;

float3 sh_hsl(float h, float s, float l) {
    float3 k = mod(float3(0.0, 8.0, 4.0) + fract(h / 360.0) * 12.0, 12.0);
    float a = s * min(l, 1.0 - l);
    return float3(l) - a * clamp(min(k - 3.0, 9.0 - k), float3(-1.0), float3(1.0));
}

float hash21(float2 p) {
    float3 p3 = fract(float3(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float bayer2(float2 p) {
    float2 q = floor(mod(p, 2.0));
    return mod(2.0 * q.x + 3.0 * q.y, 4.0) * 0.25;
}

float bayer8(float2 p) {
    return bayer2(p) + bayer2(floor(p * 0.5)) * 0.25 + bayer2(floor(p * 0.25)) * 0.0625 + 0.0078125;
}

half4 main(float2 fragCoord) {
    float2 size = max(u_res, float2(1.0));
    float k = max(u_k, 1.0);
    float2 uv = fragCoord / size;
    float aspect = size.x / size.y;
    float x = uv.x * aspect;
    float t = u_time * 0.48 + u_seed * 3.1;
    bool light = u_is_light > 0.5;

    float hue = u_hsl.x;
    float csat = u_hsl.y;
    float clight = u_hsl.z;

    float3 ground = sh_hsl(hue - 14.0 + 22.0 * uv.x, 0.52 * csat, 0.065 + 0.045 * clight + 0.05 * uv.x * uv.x);
    if (light) {
        ground = sh_hsl(hue - 14.0 + 22.0 * uv.x, 0.36 * csat, 0.93 - 0.05 * uv.x);
    }

    float rsat = 0.92 * csat;
    float rl = mix(0.38, 0.62, clight);
    float on = clamp(u_active, 0.0, 1.0);
    float music = clamp(u_music, 0.0, 1.0);
    float swell = 1.0 + 0.65 * music * on + 0.14 * on;

    float3 glow = float3(0.0);
    for (int i = 0; i < 4; i++) {
        float fi = float(i);
        float freq = 0.80 + 0.38 * fi;
        float y0 = 0.5 + (fi - 1.5) * 0.12
            + 0.16 * swell * sin(x * freq + t * (0.68 + 0.14 * fi) + fi * 1.7)
            + 0.045 * sin(x * freq * 1.7 + t * 0.48 + fi * 4.0);
        float dy = (uv.y - y0) * size.y / k;
        float thick = 1.9 + 1.2 * fi + 0.9 * music * on;
        float core = exp(-dy * dy / (thick * thick));
        float halo = exp(-abs(dy) / (11.5 + 5.0 * fi)) * 0.40;
        float3 rc = sh_hsl(hue + (fi - 1.5) * 10.0 + 18.0 * (uv.x - 0.5), rsat, rl + 0.05 * fi + 0.07 * uv.x);
        glow = glow + rc * (core * 0.94 + halo) * (0.54 + 0.13 * fi);
    }

    float sweep = fract(u_time * 0.065 + u_seed * 0.13) * 2.8 - 0.9;
    float sd = (uv.x + (uv.y - 0.5) * 0.4 / aspect - sweep) * aspect * 2.2;
    float sheen = exp(-sd * sd) * (0.06 + 0.10 * on);
    float quiet = mix(0.28, 0.95, smoothstep(0.14, 0.72, uv.x)) * (1.0 - 0.40 * smoothstep(0.84, 0.99, uv.x));
    float raw_a = max(glow.r, max(glow.g, glow.b));
    float a = raw_a * quiet;

    float3 col = ground + glow * quiet + float3(sheen);
    if (light) {
        col = mix(ground, glow / max(raw_a, 0.001) * 0.84, clamp(a * 0.72, 0.0, 0.76)) - float3(sheen * 0.35);
    }

    float under_text = (1.0 - smoothstep(0.08, 0.68, uv.x)) * smoothstep(1.6, 2.4, aspect);
    if (light) {
        col = mix(col, ground, 0.42 * under_text);
    } else {
        col = col * (1.0 - 0.34 * under_text) * 0.92;
    }

    float cell = max(1.0, floor(k * 1.5 + 0.5));
    float2 cp = floor(fragCoord / cell);
    float grain = hash21(cp + float2(u_seed * 7.1, u_seed * 3.3)) - 0.5;
    col = clamp(col + grain * 0.02, float3(0.0), float3(1.0));
    float steps = mix(20.0, 6.0, clamp(a * 1.4, 0.0, 1.0));
    float thr = bayer8(cp);
    float3 q = col * steps;
    col = (floor(q) + step(float3(thr), fract(q))) / steps;
    return half4(col, 1.0);
}
"""

@Composable
fun StationRibbonBackground(
    hueDeg: Float,
    sat: Float,
    lightness: Float,
    active: Boolean,
    musicEnergy: Float,
    isLight: Boolean,
    animate: Boolean,
    seed: Float = 17.41f,
    modifier: Modifier = Modifier,
) {
    val timeState = rememberShaderTimeState(enabled = animate)
    val density = LocalDensity.current.density

    val runtimeShader = remember {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            runCatching { RuntimeShader(STATION_RIBBON_AGSL) }.getOrNull()
        } else {
            null
        }
    }

    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && runtimeShader != null) {
        Box(
            modifier = modifier
                .fillMaxSize()
                .drawBehind {
                    val t = timeState.value
                    runtimeShader.setFloatUniform("u_res", size.width.coerceAtLeast(1f), size.height.coerceAtLeast(1f))
                    runtimeShader.setFloatUniform("u_k", density.coerceAtLeast(1f))
                    runtimeShader.setFloatUniform("u_time", t)
                    runtimeShader.setFloatUniform("u_seed", seed)
                    runtimeShader.setFloatUniform("u_hsl", hueDeg, sat.coerceIn(0.2f, 1f), lightness.coerceIn(0.25f, 0.75f))
                    runtimeShader.setFloatUniform("u_active", if (active) 1f else 0.35f)
                    runtimeShader.setFloatUniform("u_music", if (active) musicEnergy.coerceIn(0f, 1f) else 0.25f)
                    runtimeShader.setFloatUniform("u_is_light", if (isLight) 1f else 0f)
                    drawRect(brush = ShaderBrush(runtimeShader))
                },
        )
    } else {

        Canvas(modifier = modifier.fillMaxSize()) {
            val t = timeState.value * 0.52f + seed * 3.1f
            val baseColor = Color.hsl(hueDeg, (sat * 0.55f).coerceIn(0.15f, 0.85f), if (isLight) 0.90f else 0.09f)
            val endColor = Color.hsl((hueDeg + 20f) % 360f, (sat * 0.62f).coerceIn(0.2f, 0.9f), if (isLight) 0.85f else 0.14f)
            drawRect(Brush.horizontalGradient(listOf(baseColor, endColor)))
            val swell = if (active) 1.25f + musicEnergy * 0.45f else 1.0f
            val steps = 28
            for (i in 0 until 4) {
                val fi = i.toFloat()
                val freq = 0.80f + 0.38f * fi
                val path = Path()
                for (s in 0..steps) {
                    val u = s / steps.toFloat()
                    val x = u * size.width
                    val aspect = (size.width / size.height.coerceAtLeast(1f))
                    val y0 = 0.5f + (fi - 1.5f) * 0.12f +
                        0.16f * swell * sin(u * aspect * freq + t * (0.68f + 0.14f * fi) + fi * 1.7f) +
                        0.045f * sin(u * aspect * freq * 1.7f + t * 0.48f + fi * 4f)
                    val y = y0 * size.height
                    if (s == 0) path.moveTo(x, y) else path.lineTo(x, y)
                }
                val rc = Color.hsl(((hueDeg + (fi - 1.5f) * 12f) % 360f + 360f) % 360f, (sat * 0.9f).coerceIn(0.4f, 0.95f), (lightness + 0.05f * fi).coerceIn(0.35f, 0.72f))
                drawPath(path, color = rc.copy(alpha = 0.24f), style = androidx.compose.ui.graphics.drawscope.Stroke(width = (14f + 4f * fi) * density, cap = StrokeCap.Round))
                drawPath(path, color = rc.copy(alpha = 0.62f), style = androidx.compose.ui.graphics.drawscope.Stroke(width = (3.2f + 1.0f * fi) * density, cap = StrokeCap.Round))
            }
            if (!isLight) {
                drawRect(Brush.horizontalGradient(listOf(Color.Black.copy(alpha = 0.32f), Color.Transparent)))
            }
        }
    }
}
