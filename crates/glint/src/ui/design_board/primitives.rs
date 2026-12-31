use rune::{Color, Cursor, El, Icon, TextStyle, Transition, col, el, icon, row, text};
use rune_kit::{Button, ButtonSkin, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, State as KitState};

use super::tokens::{self as tok, PaletteV2};
use crate::fx::SurfaceGlass;
use crate::theme::rgba;

/// GPU-rendered Liquid Glass backdrop layer with iOS 26/27 continuous squircle corners
/// and curved dual top/bottom specular rim reflections.
/// Falls back to a matching tinted surface until the GPU shader pipeline finishes warming so
/// controls never vanish on cold start or first tab open.
pub fn glass_layer(kind: SurfaceGlass, radius: f32, boost: f32, accent: bool, dark_mode: bool) -> El {
    let boost = boost.clamp(0.0, 1.0);
    let base = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().transition(Transition::none());
    let frosted = matches!(kind, SurfaceGlass::FrostedPill | SurfaceGlass::FrostedActive | SurfaceGlass::FrostedDock | SurfaceGlass::FrostedCard);
    let fill = match (kind, dark_mode, accent) {
        (_, true, true) => rgba(0x3f6bf5, 0.96),
        (_, false, true) => rgba(0x2d5cf0, 0.96),
        (SurfaceGlass::ControlActive | SurfaceGlass::FrostedActive, true, false) => rgba(0x3a3a42, 0.78 + 0.10 * boost),
        (SurfaceGlass::ControlActive | SurfaceGlass::FrostedActive, false, false) => rgba(0xffffff, 0.88),
        (SurfaceGlass::FrostedDock | SurfaceGlass::FrostedCard | SurfaceGlass::FrostedPill, true, false) => rgba(0x16171d, 0.68),
        (SurfaceGlass::FrostedDock | SurfaceGlass::FrostedCard | SurfaceGlass::FrostedPill, false, false) => rgba(0xfafafd, 0.74),
        (_, true, false) => rgba(0x1d1d22, 0.96),
        (_, false, false) => rgba(0xfbfbfd, 0.96),
    };
    let border = if dark_mode { rgba(0xffffff, 0.14 + 0.04 * boost) } else { rgba(0x111118, 0.10) };
    let base = if frosted { base.backdrop_blur(rune::BackdropBlur::new(22.0).saturate(if dark_mode { 1.42 } else { 1.24 })) } else { base };
    base.fill(fill).border(0.5, border)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassTone {
    Local,
    Active,
    Frosted,
    FrostedActive,
    Accent,
}

impl GlassTone {
    fn surface(self) -> SurfaceGlass {
        match self {
            GlassTone::Local => SurfaceGlass::Control,
            GlassTone::Active => SurfaceGlass::ControlActive,
            GlassTone::Frosted => SurfaceGlass::FrostedPill,
            GlassTone::FrostedActive => SurfaceGlass::FrostedActive,
            GlassTone::Accent => SurfaceGlass::Accent,
        }
    }

    fn is_active(self) -> bool {
        matches!(self, GlassTone::Active | GlassTone::FrostedActive)
    }

    fn is_frosted(self) -> bool {
        matches!(self, GlassTone::Frosted | GlassTone::FrostedActive)
    }
}

/// Pure circular Liquid Glass icon button (iOS 26/27 tactile circular control).
pub fn circle_glass_btn(key: impl Into<String>, ic: &'static Icon, size: f32, tone: GlassTone, p: PaletteV2, label: &str) -> El {
    let key: String = key.into();
    let r = size * 0.5;
    let glyph = (size * 0.43).round();
    let kind = tone.surface();
    let active = tone.is_active();
    let frosted = tone.is_frosted();
    let ink = if active {
        if p.dark { Color::WHITE } else { p.text }
    } else if frosted && p.dark {
        rgba(0xffffff, 0.90)
    } else {
        p.text2
    };
    let hover_tint = if p.dark { rgba(0xffffff, 0.09) } else { rgba(0x111118, 0.05) };
    let press_tint = if p.dark { rgba(0xffffff, 0.16) } else { rgba(0x111118, 0.10) };
    let mut b = row().key(key).role("button").label(label).help(label).w(size).h(size).radius(r).center().cursor(Cursor::Pointer).hover_group();
    if !p.dark {
        b = b.shadow(2.0, 8.0, rgba(0x111118, 0.07));
    }
    b.child(glass_layer(kind, r, if active { 0.35 } else { 0.0 }, false, p.dark))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(Color::TRANSPARENT).hover(hover_tint).press(press_tint))
        .child(icon(ic, glyph).color(ink).group_color(p.text))
}

/// Liquid Glass capsule filter pill with optical asymmetric horizontal padding.
pub fn filter_pill(key: impl Into<String>, name: &str, dot: Option<Color>, count: Option<u32>, active: bool, frosted: bool, p: PaletteV2) -> El {
    let key: String = key.into();
    let h = 34.0;
    let r = h * 0.5;
    let kind = match (frosted, active) {
        (true, true) => SurfaceGlass::FrostedActive,
        (true, false) => SurfaceGlass::FrostedPill,
        (false, true) => SurfaceGlass::ControlActive,
        (false, false) => SurfaceGlass::Control,
    };
    let fg = if active {
        if p.dark { Color::WHITE } else { p.text }
    } else if frosted && p.dark {
        rgba(0xffffff, 0.80)
    } else {
        p.text2
    };
    let count_fg = if active { fg.alpha(0.72) } else { p.text3 };
    let hover_tint = if p.dark { rgba(0xffffff, 0.07) } else { rgba(0x111118, 0.045) };
    let (pl, pr) = match (dot.is_some(), count.is_some()) {
        (true, true) => (11.0, 13.0),
        (true, false) => (11.0, 14.0),
        (false, _) => (15.0, 15.0),
    };
    let mut inner = row().pl(pl).pr(pr).gap(6.0).h_full().center_y();
    if let Some(dc) = dot {
        inner = inner.child(el().size(6.0, 6.0).radius(3.0).fill(dc));
    }
    inner = inner.child(text(name.to_owned()).font(TextStyle::new(13.0, if active { 600.0 } else { 520.0 }).family(crate::theme::SANS).lh(16.0)).color(fg));
    if let Some(n) = count {
        inner = inner.child(text(n.to_string()).font(TextStyle::new(12.0, 500.0).family(crate::theme::SANS).lh(15.0).features("'tnum' 1")).color(count_fg));
    }
    let mut pill = row().key(key).role("tab").label(name).checked(active).h(h).radius(r).continuous_corners().cursor(Cursor::Pointer);
    if !p.dark {
        pill = pill.shadow(2.0, 7.0, rgba(0x111118, if active { 0.08 } else { 0.05 }));
    }
    pill.child(glass_layer(kind, r, if active { 0.30 } else { 0.0 }, false, p.dark))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(Color::TRANSPARENT).hover(hover_tint))
        .child(inner)
}

/// Squircle Liquid Glass action button with optical asymmetric padding (`pl = pr - 3 pt` on leading icon).
pub fn squircle_glass_btn(key: impl Into<String>, label: &str, ic: Option<&'static Icon>, height: f32, radius: f32, tone: GlassTone, p: PaletteV2) -> El {
    let key: String = key.into();
    let kind = tone.surface();
    let accent = tone == GlassTone::Accent;
    let fg = if accent { p.on_accent } else { p.text };
    let ic_col = if accent { p.on_accent } else { p.text2 };
    let hover_tint = if accent {
        rgba(0xffffff, 0.12)
    } else if p.dark {
        rgba(0xffffff, 0.08)
    } else {
        rgba(0x111118, 0.045)
    };
    let press_tint = if accent {
        rgba(0x000000, 0.14)
    } else if p.dark {
        rgba(0xffffff, 0.14)
    } else {
        rgba(0x111118, 0.09)
    };
    let (pl, pr, gap, glyph, font_size) = if height >= 40.0 {
        if ic.is_some() { (14.0, 17.0, 8.0, 16.5, 14.0) } else { (17.0, 17.0, 0.0, 16.5, 14.0) }
    } else if height <= 32.0 {
        if ic.is_some() { (10.0, 13.0, 6.0, 14.5, 12.5) } else { (13.0, 13.0, 0.0, 14.5, 12.5) }
    } else if ic.is_some() {
        (12.0, 15.0, 7.0, 15.5, 13.5)
    } else {
        (15.0, 15.0, 0.0, 15.5, 13.5)
    };
    let font = TextStyle::new(font_size, 560.0).family(crate::theme::SANS).lh(16.0);
    let mut content = row().h_full().pl(pl).pr(pr).gap(gap).center_y();
    if let Some(g) = ic {
        content = content.child(icon(g, glyph).color(ic_col));
    }
    content = content.child(text(label.to_owned()).font(font).color(fg));

    let mut btn = row().key(key).role("button").label(label).h(height).radius(radius).continuous_corners().cursor(Cursor::Pointer);
    if !p.dark {
        btn = btn.shadow(2.0, 8.0, if accent { rgba(0x111118, 0.14) } else { rgba(0x111118, 0.06) });
    } else if accent {
        btn = btn.shadow(3.0, 10.0, rgba(0x000000, 0.36));
    }
    btn.child(glass_layer(kind, radius, 0.0, accent, p.dark))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().fill(Color::TRANSPARENT).hover(hover_tint).press(press_tint))
        .child(content)
}

/// Quiet monochrome technical pill (e.g. FLAC / 24-bit).
pub fn tech_tag(label: &str, p: PaletteV2) -> El {
    let fill = if p.dark { rgba(0xffffff, 0.06) } else { rgba(0x111118, 0.05) };
    let border = if p.dark { rgba(0xffffff, 0.095) } else { rgba(0x111118, 0.085) };
    row()
        .h(22.0)
        .px(7.5)
        .radius(6.5)
        .continuous_corners()
        .center()
        .fill(fill)
        .border(0.5, border)
        .child(text(label.to_owned()).font(TextStyle::new(10.5, 560.0).family(tok::MONO).tracking(0.35).lh(13.0).features("'tnum' 1")).color(p.text2))
}

/// Quiet hoverable circular icon action used inside player chrome and track rows.
pub fn quiet_icon_btn(key: impl Into<String>, ic: &'static Icon, box_size: f32, glyph: f32, color: Color, p: PaletteV2, label: &str) -> El {
    let key: String = key.into();
    let r = box_size * 0.5;
    let hov = if p.dark { rgba(0xffffff, 0.085) } else { rgba(0x111118, 0.055) };
    let press = if p.dark { rgba(0xffffff, 0.14) } else { rgba(0x111118, 0.095) };
    row()
        .key(key)
        .role("button")
        .label(label)
        .help(label)
        .size(box_size, box_size)
        .radius(r)
        .center()
        .cursor(Cursor::Pointer)
        .hover(hov)
        .press(press)
        .hover_group()
        .child(icon(ic, glyph).color(color).group_color(p.text))
}

/// Adapts a real `rune_kit::Button` with iOS continuous squircle corners.
/// For `Disabled`, dims the button's fill, border, shadows, text, and icon inline instead of
/// allocating an offscreen `layer_opacity` render target that can transiently drop out of Rune's
/// layer cache during rapid interactive clicks.
pub fn kit_btn(label: &str, variant: ButtonVariant, size: ControlSize, state: KitState, leading: Option<&'static Icon>, k: &Kit, p: PaletteV2) -> El {
    let mut b = Button::new(label).variant(variant).control_size(size).state(state);
    if let Some(ic) = leading {
        b = b.icon(ic);
    }
    if variant == ButtonVariant::Submit || state == KitState::Disabled {
        let mut skin = ButtonSkin::for_variant(k, variant);
        if variant == ButtonVariant::Submit {
            skin = skin.fill(p.accent).ink(p.on_accent).icon(p.on_accent);
        }
        if state == KitState::Disabled {
            let dim = 0.48;
            skin.fill = skin.fill.alpha(skin.fill.a * dim);
            skin.ink = skin.ink.alpha(skin.ink.a * dim);
            skin.icon = skin.icon.alpha(skin.icon.a * dim);
            if let Some([a, c]) = skin.sheen {
                skin.sheen = Some([a.alpha(a.a * dim), c.alpha(c.a * dim)]);
            }
            if let Some((w, c)) = skin.ring {
                skin.ring = Some((w, c.alpha(c.a * dim)));
            }
            for sh in &mut skin.shadows {
                sh.color = sh.color.alpha(sh.color.a * dim);
            }
            skin.disabled_opacity = 1.0;
        }
        b = b.skin(skin);
    }
    b.build(k).continuous_corners()
}

/// Adapts a real `rune_kit::IconButton` with pure circular geometry.
pub fn kit_icon_btn(ic: &'static Icon, variant: IconButtonVariant, size: ControlSize, state: KitState, label: &str, k: &Kit) -> El {
    IconButton::new(ic).variant(variant).control_size(size).state(state).help(label).build(k)
}

/// Calm architectural container card following Apple's Layer Rule:
/// static structural cards stay matte with a razor hairline so tactile Liquid Glass controls
/// inside them hold clear figure-ground hierarchy.
pub fn surface_card(key: impl Into<String>, p: PaletteV2, body: El) -> El {
    let key: String = key.into();
    let r = 18.0;
    let mut card = el().key(key).w_full().radius(r).continuous_corners().fill(p.card).border(0.5, p.border_subtle);
    if !p.dark {
        card = card.shadow(4.0, 18.0, rgba(0x111118, 0.045));
    }
    card.child(body.w_full().padding(20.0))
}

/// Calm recessed squircle well container.
pub fn surface_well(key: impl Into<String>, radius: f32, p: PaletteV2, body: El) -> El {
    let key: String = key.into();
    el().key(key).w_full().radius(radius).continuous_corners().fill(p.well).border(0.5, p.border_subtle).child(body.w_full())
}

/// Clean editorial section heading without noisy developer badges.
pub fn section_head(title: &str, subtitle: Option<&str>, p: PaletteV2) -> El {
    let mut c = col().w_full().gap(3.0).child(text(title.to_owned()).font(tok::font_section()).color(p.text));
    if let Some(sub) = subtitle {
        c = c.child(text(sub.to_owned()).font(tok::font_caption()).color(p.text2));
    }
    c
}

/// Quiet metadata label used inside cards.
pub fn sub_label(label: &str, p: PaletteV2) -> El {
    text(label.to_owned()).font(tok::font_label()).color(p.text3)
}
