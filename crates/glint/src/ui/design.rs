use rune::{El, Shadow, TextStyle, Transition, el};
use rune_kit::{
    BadgeMetrics, ButtonMetrics, BySize, CheckboxColors, Elevation, FieldMetrics, FocusRingMetrics, IconButtonMetrics, KeybindMetrics, Kit, Radius, SegmentedLook,
    SegmentedMetrics, StateColors, SwitchLook,
};

use crate::app::State;
use crate::fx::SurfaceGlass;
use crate::theme::{self as th, rgb, rgba};

pub fn kit(s: &State) -> Kit {
    let light = th::light();
    let dark = !light;
    let mut k = Kit::neutral(dark);
    let accent = s.pal().accent;
    let (text, text2, text3) = (th::text(), th::text2(), th::text3());
    let well = th::well_fill();
    let card = th::pop();
    let control = if dark { rgb(0x1b1b20) } else { rgb(0xf7f7fa) };
    let border_subtle = th::border_subtle();
    let border_strong = th::border_strong();
    let solid = th::solid();
    let on_solid = th::on_solid();
    let on_accent = if (0.2126 * accent.r + 0.7152 * accent.g + 0.0722 * accent.b) > 0.48 { rgb(0x0a0a0d) } else { rgb(0xffffff) };
    let success = rgb(if dark { 0x34d399 } else { 0x0f9162 });
    let warning = rgb(if dark { 0xf0a024 } else { 0xbd6e04 });
    let danger = rgb(if dark { 0xf4536a } else { 0xd4314a });

    let c = &mut k.c;
    c.page = th::bg();
    c.bg_base = if dark { rgb(0x0a0a0d) } else { rgb(0xf4f4f8) };
    c.bg_deep = well;
    c.layer_01 = well;
    c.layer_02 = control;
    c.layer_03 = if dark { rgba(0xffffff, 0.085) } else { rgba(0x111118, 0.08) };
    c.layer_04 = if dark { rgba(0xffffff, 0.14) } else { rgba(0x111118, 0.12) };
    c.bg_accent = accent;
    c.bg_inverse = solid;
    c.bg_contrast = solid;
    c.bg_icon_button_contrast = accent;
    c.bg_button_neutral = control;
    c.submit_fg = on_accent;
    c.submit_icon = on_accent;
    c.submit_highlight = rgba(0xffffff, if dark { 0.24 } else { 0.20 });
    c.submit_hover = if dark { rgba(0x000000, 0.10) } else { rgba(0xffffff, 0.10) };

    c.text_base = text;
    c.text_strong = text;
    c.text_muted = text2;
    c.text_weak = text2;
    c.text_faint = text3;
    c.text_inverse = on_solid;
    c.text_contrast = on_solid;
    c.text_accent = accent;
    c.std_text = text;

    c.icon_base = text;
    c.icon_muted = text2;
    c.icon_faint = text3;
    c.icon_weaker = text3;
    c.icon_inverse = on_solid;
    c.icon_contrast = on_solid;
    c.icon_accent = accent;

    c.border_muted = border_subtle;
    c.border_base = if dark { rgba(0xffffff, 0.22) } else { rgba(0x111118, 0.22) };
    c.border_strong = if dark { rgba(0xffffff, 0.26) } else { rgba(0x111118, 0.24) };
    c.border_weak = border_subtle;
    c.border_hover = border_strong;
    c.border_focus = accent.alpha(if dark { 0.72 } else { 0.65 });
    c.std_border = border_subtle;

    c.hover = if dark { rgba(0xffffff, 0.06) } else { rgba(0x111118, 0.045) };
    c.pressed = if dark { rgba(0xffffff, 0.11) } else { rgba(0x111118, 0.085) };
    c.contrast_hover = if dark { rgba(0x000000, 0.10) } else { rgba(0xffffff, 0.10) };
    c.contrast_pressed = if dark { rgba(0x000000, 0.18) } else { rgba(0xffffff, 0.18) };

    c.surface_base = control;
    c.surface_weak = well;
    c.surface_hover = if dark { rgba(0xffffff, 0.045) } else { rgba(0x111118, 0.035) };
    c.surface_raised = if dark { rgba(0xffffff, 0.065) } else { rgba(0x111118, 0.055) };
    c.surface_raised_base = if dark { rgba(0xffffff, 0.065) } else { rgba(0x111118, 0.055) };
    c.surface_raised_hover = if dark { rgba(0xffffff, 0.085) } else { rgba(0x111118, 0.07) };
    c.surface_float = card;
    c.knob = rgb(0xfafafc);
    c.knob_on = rgb(0xffffff);

    c.success = StateColors { bg: success.alpha(if dark { 0.10 } else { 0.09 }), fg: success, border: success.alpha(if dark { 0.22 } else { 0.20 }), icon: success };
    c.warning = StateColors { bg: warning.alpha(if dark { 0.10 } else { 0.09 }), fg: warning, border: warning.alpha(if dark { 0.22 } else { 0.20 }), icon: warning };
    c.danger = StateColors { bg: danger.alpha(if dark { 0.10 } else { 0.09 }), fg: danger, border: danger.alpha(if dark { 0.24 } else { 0.20 }), icon: danger };
    c.info = StateColors { bg: accent.alpha(if dark { 0.11 } else { 0.08 }), fg: accent, border: accent.alpha(if dark { 0.24 } else { 0.20 }), icon: accent };

    let mut e = Elevation::default();
    if dark {
        let top_spec = Shadow { x: 0.0, y: 0.75, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.22), inset: true };
        let bot_spec = Shadow { x: 0.0, y: -0.65, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.12), inset: true };
        let soft_ring = Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0xffffff, 0.055), inset: true };
        let drop_sm = Shadow { x: 0.0, y: 1.5, blur: 5.0, spread: 0.0, color: rgba(0x000000, 0.34), inset: false };
        e.button_neutral = vec![top_spec, bot_spec, soft_ring, drop_sm];
        e.button_contrast = vec![
            Shadow { x: 0.0, y: 0.8, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.34), inset: true },
            Shadow { x: 0.0, y: -0.7, blur: 0.0, spread: 0.0, color: rgba(0x000000, 0.16), inset: true },
            drop_sm,
        ];
        e = e.with_input(vec![
            Shadow { x: 0.0, y: 1.5, blur: 3.0, spread: 0.0, color: rgba(0x000000, 0.38), inset: true },
            Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0xffffff, 0.09), inset: true },
        ]);
        e.raised = vec![top_spec, bot_spec, drop_sm];
        e.switch_off = vec![
            Shadow { x: 0.0, y: 1.0, blur: 2.5, spread: 0.0, color: rgba(0x000000, 0.35), inset: true },
            Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0xffffff, 0.09), inset: true },
        ];
        e.switch_on = vec![
            Shadow { x: 0.0, y: 0.6, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.24), inset: true },
            Shadow { x: 0.0, y: -0.6, blur: 0.0, spread: 0.0, color: rgba(0x000000, 0.14), inset: true },
        ];
        e.knob = vec![
            Shadow { x: 0.0, y: 1.5, blur: 4.0, spread: 0.0, color: rgba(0x000000, 0.42), inset: false },
            Shadow { x: 0.0, y: 0.5, blur: 1.0, spread: 0.0, color: rgba(0x000000, 0.26), inset: false },
        ];
    } else {
        let top_spec = Shadow { x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.92), inset: true };
        let bot_spec = Shadow { x: 0.0, y: -0.6, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.48), inset: true };
        let hair = Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0x111118, 0.11), inset: false };
        let drop_sm = Shadow { x: 0.0, y: 1.5, blur: 5.0, spread: 0.0, color: rgba(0x111118, 0.065), inset: false };
        e.button_neutral = vec![top_spec, bot_spec, hair, drop_sm];
        e.button_contrast = vec![Shadow { x: 0.0, y: 0.8, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.26), inset: true }, drop_sm];
        e = e.with_input(vec![
            Shadow { x: 0.0, y: 1.0, blur: 2.5, spread: 0.0, color: rgba(0x111118, 0.06), inset: true },
            Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0x111118, 0.12), inset: true },
        ]);
        e.raised = vec![top_spec, hair, drop_sm];
        e.switch_off = vec![
            Shadow { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: rgba(0x111118, 0.08), inset: true },
            Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0x111118, 0.11), inset: true },
        ];
        e.switch_on = vec![Shadow { x: 0.0, y: 0.6, blur: 0.0, spread: 0.0, color: rgba(0xffffff, 0.28), inset: true }];
        e.knob = vec![
            Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 0.5, color: rgba(0x111118, 0.10), inset: false },
            Shadow { x: 0.0, y: 2.0, blur: 4.5, spread: 0.0, color: rgba(0x111118, 0.14), inset: false },
        ];
    }
    k.elevation = e;

    k.radius = Radius { xs: 6.0, sm: 9.0, md: 11.0, lg: 16.0, xl: 20.0 };

    let bm = |height, padding_x, radius, icon| ButtonMetrics { height, padding_x, radius, icon };
    k.metrics.button = Some(BySize {
        mini: bm(28.0, 11.0, 9.0, 14.5),
        small: bm(35.0, 13.0, 11.0, 16.0),
        regular: bm(40.0, 16.0, 12.0, 17.0),
        large: bm(44.0, 18.0, 14.0, 18.0),
        extra_large: bm(48.0, 20.0, 15.0, 19.5),
    });
    let ibm = |size, icon| IconButtonMetrics { size, radius: size * 0.5, icon };
    k.metrics.icon_button = Some(BySize { mini: ibm(28.0, 14.5), small: ibm(33.0, 16.5), regular: ibm(38.0, 18.0), large: ibm(42.0, 19.5), extra_large: ibm(46.0, 21.0) });
    k.metrics.segmented = Some(SegmentedMetrics { height: 38.0, padding_x: 15.0, radius: 19.0, inset: 3.0, gap: 2.0 });
    k.metrics.segmented_look = Some(SegmentedLook {
        track_fill: if dark { rgba(0xffffff, 0.068) } else { rgba(0x111118, 0.058) },
        track_border_width: 0.6,
        track_border_color: if dark { rgba(0xffffff, 0.14) } else { rgba(0x111118, 0.10) },
        indicator_fill: if dark { rgba(0xffffff, 0.175) } else { rgb(0xffffff) },
        indicator_border_width: 0.75,
        indicator_border_color: if dark { rgba(0xffffff, 0.30) } else { rgba(0x111118, 0.11) },
        ..SegmentedLook::flat(&k)
    });
    k.metrics.switch_look = Some(SwitchLook::kit(&k));
    k.metrics.field = Some(FieldMetrics { height: input_h(), large_height: 48.0, padding_x: 14.0, radius: 12.0, focus_width: 1.5, focus_offset: -0.5 });
    k.metrics.focus_ring = Some(FocusRingMetrics { width: 2.0, offset: 2.0 });
    k.metrics.badge = Some(BadgeMetrics { height: 24.0, padding_x: 9.0, radius: 8.0, border_width: 0.5 });
    k.metrics.keybind = Some(KeybindMetrics {
        height: 24.0,
        padding_x: 7.5,
        radius: 7.0,
        border_width: 0.5,
        border_color: border_strong,
        fill: Some(control),
        text_color: Some(text2),
        label: th::MONO,
    });
    k.metrics.checkbox = Some(CheckboxColors {
        fill: accent,
        border: accent,
        mark: on_accent,
        unchecked_fill: Some(k.c.bg_base),
        unchecked_border: Some(if dark { rgba(0xffffff, 0.24) } else { rgba(0x111118, 0.24) }),
        size: 19.0,
        radius: 6.0,
        border_width: 1.0,
    });

    let face = |t: TextStyle| t.family(th::SANS);
    let ty = &mut k.ty;
    ty.ui = TextStyle::new(15.0, 520.0).family(th::SANS).lh(20.0);
    ty.ui_medium = TextStyle::new(15.0, 600.0).family(th::SANS).lh(20.0);
    ty.ui_compact = TextStyle::new(13.8, 520.0).family(th::SANS).lh(18.0);
    ty.small = face(ty.small);
    ty.small_medium = face(ty.small_medium);
    ty.body = face(ty.body);
    ty.body_medium = face(ty.body_medium);
    ty.text_small = face(ty.text_small);
    ty.text_small_medium = face(ty.text_small_medium);
    ty.text_xsmall = face(ty.text_xsmall);
    ty.text_xsmall_medium = face(ty.text_xsmall_medium);
    k
}

/// GPU-rendered Liquid Glass v2 backdrop layer with iOS 26/27 continuous squircle corners
/// and curved dual top/bottom specular rim reflections.
/// Falls back to a matching tinted surface until the GPU pipeline finishes warming.
pub fn surface_glass_layer(kind: SurfaceGlass, radius: f32, boost: f32, accent: bool) -> El {
    surface_glass_corners(kind, [radius; 4], boost, accent, 1.0)
}

pub fn surface_glass_alpha(kind: SurfaceGlass, radius: f32, boost: f32, alpha: f32) -> El {
    surface_glass_corners(kind, [radius; 4], boost, false, alpha)
}

pub fn surface_glass_corners(kind: SurfaceGlass, corners: [f32; 4], boost: f32, accent: bool, alpha: f32) -> El {
    let dark_mode = !th::light();
    let alpha = alpha.clamp(0.0, 1.0);
    let boost = boost.clamp(0.0, 1.0);
    let base = el().absolute(0.0, 0.0).w_full().h_full().corners(corners).continuous_corners().transition(Transition::none());
    let is_accent = accent || kind == SurfaceGlass::Accent;
    let frosted = match kind {
        SurfaceGlass::FrostedDock => Some((24.0f32, 1.46f32)),
        SurfaceGlass::FrostedCard => Some((26.0, 1.46)),
        _ => None,
    };
    let fill = match (kind, dark_mode, is_accent) {
        (_, true, true) => rgba(0x3f6bf5, 0.96 * alpha),
        (_, false, true) => rgba(0x2d5cf0, 0.96 * alpha),
        (SurfaceGlass::FrostedActive, true, false) => rgba(0xffffff, (0.18 + 0.035 * boost) * alpha),
        (SurfaceGlass::FrostedActive | SurfaceGlass::ControlActive, false, false) => rgba(0xffffff, 0.92 * alpha),
        (SurfaceGlass::ControlActive, true, false) => rgba(0xffffff, (0.145 + 0.035 * boost) * alpha),
        (SurfaceGlass::FrostedPill, true, false) => rgba(0x16171d, 0.72 * alpha),
        (SurfaceGlass::FrostedPill, false, false) => rgba(0xf2f4fa, 0.84 * alpha),
        (SurfaceGlass::FrostedDock | SurfaceGlass::FrostedCard, true, false) => rgba(0x16171d, 0.68 * alpha),
        (SurfaceGlass::FrostedDock | SurfaceGlass::FrostedCard, false, false) => rgba(0xf2f4fa, 0.80 * alpha),
        (_, true, false) => rgba(0xffffff, (0.062 + 0.024 * boost) * alpha),
        (_, false, false) => rgba(0x111118, (0.068 + 0.025 * boost) * alpha),
    };
    let border = match (kind, dark_mode, is_accent) {
        (_, true, true) => rgba(0xffffff, 0.22 * alpha),
        (_, false, true) => rgba(0xffffff, 0.24 * alpha),
        (SurfaceGlass::ControlActive | SurfaceGlass::FrostedActive, true, false) => rgba(0xffffff, (0.20 + 0.06 * boost) * alpha),
        (SurfaceGlass::ControlActive | SurfaceGlass::FrostedActive, false, false) => rgba(0x111118, (0.17 + 0.04 * boost) * alpha),
        (_, true, false) => rgba(0xffffff, (0.105 + 0.035 * boost) * alpha),
        (_, false, false) => rgba(0x111118, (0.13 + 0.03 * boost) * alpha),
    };
    let rim = (alpha > 0.001 && crate::fx::surface_glass_ready()).then(|| {
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .corners(corners)
            .continuous_corners()
            .effect(crate::fx::SURFACE_GLASS)
            .effect_data([kind as u32 as f32, boost, if is_accent { 1.0 } else { 0.0 }, alpha])
            .transition(Transition::none())
    });
    let Some((sigma, sat)) = frosted else {
        let styled = base.fill(fill).border(0.5, border);
        return match rim {
            Some(r) => styled.child(r),
            None => styled,
        };
    };
    let top_sheen = if dark_mode { rgba(0xffffff, (0.055 + 0.03 * boost) * alpha) } else { rgba(0xffffff, 0.52 * alpha) };
    let bot_sheen = if dark_mode { rgba(0xffffff, (0.028 + 0.015 * boost) * alpha) } else { rgba(0x111118, 0.06 * alpha) };
    let blur_t = ((alpha - 0.12) / 0.88).clamp(0.0, 1.0);
    let blur_sigma = sigma * blur_t * blur_t;
    let base = if blur_sigma > 0.35 {
        let target_sat = if dark_mode { sat } else { (sat * 0.85).clamp(1.0, 1.38) };
        let sat = 1.0 + (target_sat - 1.0) * blur_t;
        base.backdrop_blur(rune::BackdropBlur::new(blur_sigma).saturate(sat))
    } else {
        base
    };
    let styled = base.fill(fill).border(0.5, border).child(
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .corners(corners)
            .continuous_corners()
            .linear_gradient(std::f32::consts::PI, [(0.0, top_sheen), (0.34, rune::Color::TRANSPARENT), (0.78, rune::Color::TRANSPARENT), (1.0, bot_sheen)])
            .transition(Transition::none()),
    );
    match rim {
        Some(r) => styled.child(r),
        None => styled,
    }
}

#[inline]
pub fn squircle_r(h: f32) -> f32 {
    (h * 0.30).clamp(8.0, 14.0).round()
}

#[inline]
pub fn is_touch() -> bool {
    super::kit::is_mobile() || super::kit::is_tablet()
}

#[inline]
pub fn input_h() -> f32 {
    if super::kit::is_mobile() { 42.0 } else { 40.0 }
}

#[inline]
pub fn btn_h() -> f32 {
    input_h()
}

#[inline]
pub fn btn_sm_h() -> f32 {
    if super::kit::is_mobile() || super::kit::is_tablet() { 36.0 } else { 35.0 }
}

#[inline]
pub fn row_pad_x() -> f32 {
    16.0
}

#[inline]
pub fn card_r() -> f32 {
    if super::kit::is_mobile() { 18.0 } else { 16.0 }
}

#[inline]
pub fn sheet_r() -> f32 {
    if super::kit::is_mobile() { 28.0 } else { 22.0 }
}

#[inline]
pub fn modal_r() -> f32 {
    if super::kit::is_mobile() { 24.0 } else { 20.0 }
}

#[inline]
pub fn dock_r() -> f32 {
    20.0
}

#[inline]
pub fn cover_r_card() -> f32 {
    if super::kit::is_mobile() { 14.0 } else { 12.0 }
}

#[inline]
pub fn cover_r_sm() -> f32 {
    if super::kit::is_mobile() { 10.0 } else { 8.0 }
}

#[inline]
pub fn row_r() -> f32 {
    if super::kit::is_mobile() { 14.0 } else { 12.0 }
}

#[inline]
pub fn pill_r(h: f32) -> f32 {
    h * 0.5
}

#[inline]
pub fn block_surface(el: El, radius: f32) -> El {
    let light = th::light();
    let fill = if light { rgba(0xffffff, 0.78) } else { rgba(0xffffff, 0.032) };
    let border = if light { rgba(0x111118, 0.055) } else { rgba(0xffffff, 0.048) };
    let mut card = el.radius(radius).continuous_corners().fill(fill).border(0.5, border);
    if light {
        card = card.shadow(3.0, 14.0, rgba(0x111118, 0.04));
    }
    card
}

#[inline]
pub fn sheet_surface(el: El, radius: f32, alpha: f32) -> El {
    sheet_surface_corners(el, [radius; 4], alpha)
}

#[inline]
pub fn sheet_surface_corners(el: El, corners: [f32; 4], alpha: f32) -> El {
    if crate::fx::glass_enabled() && !super::kit::is_mobile() {
        el.corners(corners).continuous_corners().child(surface_glass_corners(SurfaceGlass::FrostedCard, corners, 0.0, false, alpha))
    } else {
        el.corners(corners).continuous_corners().fill(th::sheet_fill(alpha)).border(0.5, th::sheet_border(alpha))
    }
}

#[inline]
pub fn row_title() -> TextStyle {
    if super::kit::is_mobile() {
        TextStyle::new(15.5, 540.0).family(th::SANS).lh(20.0)
    } else if super::kit::is_tablet() {
        TextStyle::new(14.5, 520.0).family(th::SANS).lh(19.0)
    } else {
        th::BODY
    }
}

#[inline]
pub fn row_sub() -> TextStyle {
    if super::kit::is_mobile() {
        TextStyle::new(13.0, 440.0).family(th::SANS).lh(17.5)
    } else if super::kit::is_tablet() {
        TextStyle::new(12.5, 440.0).family(th::SANS).lh(17.0)
    } else {
        th::SMALL
    }
}

#[inline]
pub fn section_cap() -> TextStyle {
    if is_touch() { TextStyle::new(13.0, 620.0).family(th::SANS).lh(17.0) } else { th::LABEL }
}

#[inline]
pub fn btn_sm_text() -> TextStyle {
    if is_touch() { TextStyle::new(13.5, 560.0).family(th::SANS).lh(18.0) } else { th::BODY_M }
}

#[inline]
pub fn sheet_title() -> TextStyle {
    if is_touch() { TextStyle::new(18.0, 740.0).family(th::SANS).lh(23.0) } else { TextStyle::new(15.0, 660.0).family(th::SANS).lh(20.0) }
}

#[inline]
pub fn choice_text(active: bool) -> TextStyle {
    if is_touch() {
        TextStyle::new(16.0, if active { 620.0 } else { 480.0 }).family(th::SANS).lh(21.0)
    } else if active {
        th::BODY_M
    } else {
        th::BODY
    }
}
