@group(1) @binding(0) var bd: texture_2d<f32>;
@group(1) @binding(1) var pyr: texture_2d<f32>;
@group(1) @binding(2) var smp: sampler;
@group(1) @binding(3) var noise_lut: texture_2d<f32>;
@group(1) @binding(4) var noise_smp: sampler;

fn rect_clip(frag: vec2<f32>) -> f32 {
    return clip_alpha(frag + u.misc.xy, u.clip, u.fade);
}

fn out_px(rgb: vec3<f32>, a: f32) -> vec4<f32> {
    let safe_a = clamp(a, 0.0, 1.0);
    return vec4<f32>(max(rgb, vec3<f32>(0.0)) * safe_a, safe_a);
}
