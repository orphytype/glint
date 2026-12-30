use rune::{Color, Shadow, TextStyle};
use rune_kit::{
    BadgeMetrics, ButtonMetrics, BySize, CheckboxColors, Elevation, FieldMetrics, FocusRingMetrics, IconButtonMetrics, KeybindMetrics, Kit, Radius, SegmentedLook,
    SegmentedMetrics, StateColors, SwitchLook,
};

use crate::theme::{self as th, rgb, rgba};

#[derive(Clone, Copy, Debug)]
pub struct AccentPreset {
    pub name: &'static str,
    pub dark_hex: u32,
    pub light_hex: u32,
}

pub const ACCENTS: [AccentPreset; 5] = [
    AccentPreset { name: "Glacial", dark_hex: 0x3f6bf5, light_hex: 0x2b57ec },
    AccentPreset { name: "Mint", dark_hex: 0x2cc78f, light_hex: 0x0f9162 },
    AccentPreset { name: "Amber", dark_hex: 0xe89a20, light_hex: 0xc27406 },
    AccentPreset { name: "Rose", dark_hex: 0xf24e66, light_hex: 0xd4314a },
    AccentPreset { name: "Mono", dark_hex: 0xeaeaef, light_hex: 0x16161b },
];

#[derive(Clone, Copy, Debug)]
pub struct PaletteV2 {
    pub dark: bool,
    pub canvas: Color,
    pub well: Color,
    pub card: Color,
    pub control: Color,
    pub control_hover: Color,
    pub control_active: Color,
    pub border_subtle: Color,
    pub border_strong: Color,
    pub text: Color,
    pub text2: Color,
    pub text3: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub solid: Color,
    pub on_solid: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

impl PaletteV2 {
    pub fn resolve(dark: bool, accent_idx: usize) -> Self {
        let preset = ACCENTS[accent_idx.min(ACCENTS.len() - 1)];
        let accent = rgb(if dark { preset.dark_hex } else { preset.light_hex });
        let is_mono = accent_idx == ACCENTS.len() - 1;
        let on_accent = if is_mono {
            if dark { rgb(0x0a0a0d) } else { rgb(0xffffff) }
        } else if dark && (accent_idx == 1 || accent_idx == 2) {
            rgb(0x090a0c)
        } else {
            rgb(0xffffff)
        };
        if dark {
            Self {
                dark: true,
                canvas: rgb(0x08080a),
                well: rgb(0x0b0b0e),
                card: rgb(0x111114),
                control: rgb(0x1b1b20),
                control_hover: rgb(0x25252b),
                control_active: rgb(0x3a3a43),
                border_subtle: rgba(0xffffff, 0.065),
                border_strong: rgba(0xffffff, 0.135),
                text: rgba(0xf2f2f5, 0.95),
                text2: rgba(0xb4b4c0, 0.76),
                text3: rgba(0x888896, 0.56),
                accent,
                on_accent,
                solid: rgb(0xeaeaef),
                on_solid: rgb(0x0a0a0d),
                success: rgb(0x34d399),
                warning: rgb(0xf0a024),
                danger: rgb(0xf4536a),
            }
        } else {
            Self {
                dark: false,
                canvas: rgb(0xf3f3f6),
                well: rgb(0xe9e9ef),
                card: rgb(0xffffff),
                control: rgb(0xf7f7fa),
                control_hover: rgb(0xededf3),
                control_active: rgb(0xffffff),
                border_subtle: rgba(0x111118, 0.075),
                border_strong: rgba(0x111118, 0.14),
                text: rgb(0x121216),
                text2: rgba(0x3e3e4a, 0.76),
                text3: rgba(0x5e5e6c, 0.60),
                accent,
                on_accent,
                solid: rgb(0x16161b),
                on_solid: rgb(0xffffff),
                success: rgb(0x0f9162),
                warning: rgb(0xbd6e04),
                danger: rgb(0xd4314a),
            }
        }
    }
}

pub fn accent_srgb_for(dark: bool, accent_idx: usize) -> [f32; 3] {
    let preset = ACCENTS[accent_idx.min(ACCENTS.len() - 1)];
    th::hex_to_f3(if dark { preset.dark_hex } else { preset.light_hex })
}

pub const MONO: rune::Family = rune::Family::Named("IBM Plex Mono");

pub fn font_section() -> TextStyle {
    TextStyle::new(16.0, 620.0).family(th::SANS).tracking(-0.28).lh(21.0)
}

pub fn font_label() -> TextStyle {
    TextStyle::new(12.0, 540.0).family(th::SANS).tracking(0.08).lh(16.0)
}

pub fn font_body_m() -> TextStyle {
    TextStyle::new(13.5, 580.0).family(th::SANS).lh(18.0)
}

pub fn font_caption() -> TextStyle {
    TextStyle::new(12.5, 440.0).family(th::SANS).lh(17.0)
}

pub fn font_mono() -> TextStyle {
    TextStyle::new(11.0, 480.0).family(MONO).lh(15.0).features("'tnum' 1")
}

/// Builds a disciplined `rune_kit::Kit` based on OpenCode's semantic token architecture,
/// with recessed inputs, outset focus rings, softened OLED contrast, and tactile control elevation.
pub fn kit(p: PaletteV2) -> Kit {
    let dark = p.dark;
    let mut k = Kit::neutral(dark);

    let c = &mut k.c;
    c.page = p.canvas;
    // Inputs sit one elevation step recessed inside cards so editable wells read immediately.
    c.bg_base = if dark { rgb(0x0a0a0d) } else { rgb(0xf4f4f8) };
    c.bg_deep = p.well;
    c.layer_01 = p.well;
    c.layer_02 = p.control;
    c.layer_03 = if dark { rgba(0xffffff, 0.085) } else { rgba(0x111118, 0.08) };
    c.layer_04 = if dark { rgba(0xffffff, 0.14) } else { rgba(0x111118, 0.12) };
    c.bg_accent = p.accent;
    c.bg_inverse = p.solid;
    c.bg_contrast = p.solid;
    c.bg_icon_button_contrast = p.accent;
    c.bg_button_neutral = p.control;
    c.submit_fg = p.on_accent;
    c.submit_icon = p.on_accent;
    c.submit_highlight = rgba(0xffffff, if dark { 0.24 } else { 0.20 });
    c.submit_hover = if dark { rgba(0x000000, 0.10) } else { rgba(0xffffff, 0.10) };

    c.text_base = p.text;
    c.text_strong = p.text;
    c.text_muted = p.text2;
    c.text_weak = p.text2;
    c.text_faint = p.text3;
    c.text_inverse = p.on_solid;
    c.text_contrast = p.on_solid;
    c.text_accent = p.accent;
    c.std_text = p.text;

    c.icon_base = p.text;
    c.icon_muted = p.text2;
    c.icon_faint = p.text3;
    c.icon_weaker = p.text3;
    c.icon_inverse = p.on_solid;
    c.icon_contrast = p.on_solid;
    c.icon_accent = p.accent;

    c.border_muted = p.border_subtle;
    c.border_base = if dark { rgba(0xffffff, 0.22) } else { rgba(0x111118, 0.22) };
    c.border_strong = if dark { rgba(0xffffff, 0.26) } else { rgba(0x111118, 0.24) };
    c.border_weak = p.border_subtle;
    c.border_hover = p.border_strong;
    c.border_focus = p.accent.alpha(if dark { 0.72 } else { 0.65 });
    c.std_border = p.border_subtle;

    c.hover = if dark { rgba(0xffffff, 0.06) } else { rgba(0x111118, 0.045) };
    c.pressed = if dark { rgba(0xffffff, 0.11) } else { rgba(0x111118, 0.085) };
    c.contrast_hover = if dark { rgba(0x000000, 0.10) } else { rgba(0xffffff, 0.10) };
    c.contrast_pressed = if dark { rgba(0x000000, 0.18) } else { rgba(0xffffff, 0.18) };

    // Calm list selection fill (restrained translucent highlight, never a heavy solid grey block).
    c.surface_base = p.control;
    c.surface_weak = p.well;
    c.surface_hover = if dark { rgba(0xffffff, 0.045) } else { rgba(0x111118, 0.035) };
    c.surface_raised = if dark { rgba(0xffffff, 0.065) } else { rgba(0x111118, 0.055) };
    c.surface_raised_base = if dark { rgba(0xffffff, 0.065) } else { rgba(0x111118, 0.055) };
    c.surface_raised_hover = if dark { rgba(0xffffff, 0.085) } else { rgba(0x111118, 0.07) };
    c.surface_float = p.card;
    c.knob = rgb(0xfafafc);
    c.knob_on = rgb(0xffffff);

    c.success = StateColors { bg: p.success.alpha(if dark { 0.10 } else { 0.09 }), fg: p.success, border: p.success.alpha(if dark { 0.22 } else { 0.20 }), icon: p.success };
    c.warning = StateColors { bg: p.warning.alpha(if dark { 0.10 } else { 0.09 }), fg: p.warning, border: p.warning.alpha(if dark { 0.22 } else { 0.20 }), icon: p.warning };
    c.danger = StateColors { bg: p.danger.alpha(if dark { 0.10 } else { 0.09 }), fg: p.danger, border: p.danger.alpha(if dark { 0.24 } else { 0.20 }), icon: p.danger };
    c.info = StateColors { bg: p.accent.alpha(if dark { 0.11 } else { 0.08 }), fg: p.accent, border: p.accent.alpha(if dark { 0.24 } else { 0.20 }), icon: p.accent };

    // Tactile top/bottom specular bevels for buttons and machined recessed depth for inputs.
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
        mini: bm(26.0, 10.0, 8.0, 13.5),
        small: bm(32.0, 12.0, 10.0, 14.5),
        regular: bm(36.0, 14.0, 11.0, 15.5),
        large: bm(42.0, 16.0, 13.0, 16.5),
        extra_large: bm(46.0, 18.0, 14.0, 18.0),
    });
    let ibm = |size, icon| IconButtonMetrics { size, radius: size * 0.5, icon };
    k.metrics.icon_button = Some(BySize { mini: ibm(26.0, 13.5), small: ibm(32.0, 15.0), regular: ibm(36.0, 16.0), large: ibm(42.0, 18.0), extra_large: ibm(46.0, 19.5) });

    // Concentric segmented geometry: outer h=36, r=12, inset=3 -> inner h=30, r=9.
    k.metrics.segmented = Some(SegmentedMetrics { height: 36.0, padding_x: 14.0, radius: 12.0, inset: 3.0, gap: 2.0 });
    k.metrics.segmented_look = Some(SegmentedLook {
        track_fill: p.well,
        track_border_width: 0.5,
        track_border_color: p.border_subtle,
        indicator_fill: if dark { p.control_hover } else { rgb(0xffffff) },
        indicator_border_width: 0.5,
        indicator_border_color: if dark { rgba(0xffffff, 0.14) } else { rgba(0x111118, 0.10) },
        ..SegmentedLook::flat(&k)
    });
    k.metrics.switch_look = Some(SwitchLook::kit(&k));
    k.metrics.field = Some(FieldMetrics { height: 38.0, large_height: 44.0, padding_x: 12.0, radius: 11.0, focus_width: 1.5, focus_offset: -0.5 });
    // Outset focus ring so keyboard focus never collides with a button's specular rim.
    k.metrics.focus_ring = Some(FocusRingMetrics { width: 2.0, offset: 2.0 });
    k.metrics.badge = Some(BadgeMetrics { height: 22.0, padding_x: 8.0, radius: 7.0, border_width: 0.5 });
    k.metrics.keybind = Some(KeybindMetrics {
        height: 22.0,
        padding_x: 6.5,
        radius: 6.5,
        border_width: 0.5,
        border_color: p.border_strong,
        fill: Some(p.control),
        text_color: Some(p.text2),
        label: TextStyle::new(10.5, 560.0).family(MONO).lh(14.0),
    });
    k.metrics.checkbox = Some(CheckboxColors {
        fill: p.accent,
        border: p.accent,
        mark: p.on_accent,
        unchecked_fill: Some(k.c.bg_base),
        unchecked_border: Some(if dark { rgba(0xffffff, 0.24) } else { rgba(0x111118, 0.24) }),
        size: 17.0,
        radius: 5.5,
        border_width: 1.0,
    });

    let ty = &mut k.ty;
    ty.ui = TextStyle::new(13.5, 520.0).family(th::SANS).lh(18.0);
    ty.ui_medium = TextStyle::new(13.5, 600.0).family(th::SANS).lh(18.0);
    ty.ui_compact = TextStyle::new(12.5, 520.0).family(th::SANS).lh(16.0);
    ty.small = TextStyle::new(12.0, 460.0).family(th::SANS).lh(16.0);
    ty.small_medium = TextStyle::new(12.0, 580.0).family(th::SANS).lh(16.0);
    ty.body = TextStyle::new(13.5, 440.0).family(th::SANS).lh(19.0);
    ty.body_medium = TextStyle::new(13.5, 580.0).family(th::SANS).lh(19.0);
    ty.text_small = TextStyle::new(12.5, 440.0).family(th::SANS).lh(17.5);
    ty.text_small_medium = TextStyle::new(12.5, 580.0).family(th::SANS).lh(17.5);
    ty.text_xsmall = TextStyle::new(11.5, 450.0).family(th::SANS).lh(16.0);
    ty.text_xsmall_medium = TextStyle::new(11.5, 580.0).family(th::SANS).lh(16.0);
    ty.mono = font_mono();
    k
}
