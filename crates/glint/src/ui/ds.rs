//! RUNE's own component kit (`rune-kit`: switch, segmented control, select, button), dressed in
//! Glint's colours. Settings is built from it. The look is the quiet one of the rest of the app:
//! the ink of the page, hairline edges, small radii, no shadows.

use rune::{Color, TextStyle};
use rune_kit::{ButtonMetrics, BySize, Elevation, FocusRingMetrics, IconButtonMetrics, Kit, Radius, SegmentedMetrics, SwitchLook};

use crate::app::State;
use crate::theme as th;

/// Component kit dressed in Glint's dark and light color tokens.
pub fn kit(s: &State) -> Kit {
    let light = th::light();
    let mut k = Kit::neutral(!light);
    let accent = s.pal().accent;
    let (text, text2, text3) = (th::text(), th::text2(), th::text3());
    let edge = th::veil(if light { 0.08 } else { 0.11 });
    let faint = th::veil(if light { 0.055 } else { 0.07 });
    let track = th::veil(if light { 0.12 } else { 0.16 });
    let card = th::pop();
    let raised = if light { th::rgb(0xffffff) } else { th::rgb(0x1f2128) };
    let on_solid = th::on_solid();
    let white = Color::WHITE;

    let c = &mut k.c;
    c.page = th::bg();
    c.bg_base = card;
    c.bg_deep = th::chrome_bg();
    c.layer_01 = faint;
    c.layer_02 = th::veil(if light { 0.045 } else { 0.06 });
    c.layer_03 = track;
    c.layer_04 = track;
    c.bg_accent = accent;
    c.bg_inverse = th::solid();
    c.bg_contrast = th::solid();
    c.bg_button_neutral = faint;
    c.text_base = text;
    c.text_strong = text;
    c.text_muted = text2;
    c.text_weak = text2;
    c.text_faint = text3;
    c.text_inverse = on_solid;
    c.text_contrast = on_solid;
    c.text_accent = accent;
    c.icon_base = text;
    c.icon_muted = text2;
    c.icon_faint = text3;
    c.icon_weaker = text3;
    c.icon_inverse = on_solid;
    c.icon_contrast = on_solid;
    c.icon_accent = accent;
    c.border_base = edge;
    c.border_muted = faint;
    c.border_strong = edge;
    c.border_weak = faint;
    c.border_hover = edge;
    c.border_focus = th::veil(0.45);
    c.std_border = edge;
    c.std_text = text;
    c.hover = th::glass_hover();
    c.pressed = th::glass_press();
    c.surface_base = faint;
    c.surface_weak = faint;
    c.surface_hover = th::glass_hover();
    c.surface_raised = raised;
    c.surface_raised_base = raised;
    c.surface_raised_hover = th::glass_hover();
    c.surface_float = card;
    c.knob = white;
    c.knob_on = white;

    // Flat surfaces with subtle contrast on primary buttons and segmented tabs.
    k.elevation = Elevation::default();
    k.elevation.button_neutral.clear();
    k.elevation.button_contrast.clear();
    k.radius = Radius { xs: 8.0, sm: 10.0, md: 14.0, lg: 18.0, xl: 22.0 };

    let bm = |height, padding_x, radius, icon| ButtonMetrics { height, padding_x, radius, icon };
    k.metrics.button = Some(BySize {
        mini: bm(26.0, 10.0, 13.0, 13.0),
        small: bm(32.0, 13.0, 16.0, 14.5),
        regular: bm(36.0, 16.0, 18.0, 15.5),
        large: bm(40.0, 20.0, 20.0, 16.5),
        extra_large: bm(44.0, 22.0, 22.0, 18.0),
    });
    let ibm = |size, radius, icon| IconButtonMetrics { size, radius, icon };
    k.metrics.icon_button = Some(BySize {
        mini: ibm(26.0, 13.0, 13.5),
        small: ibm(30.0, 15.0, 15.0),
        regular: ibm(34.0, 17.0, 16.5),
        large: ibm(38.0, 19.0, 18.0),
        extra_large: ibm(42.0, 21.0, 19.5),
    });
    k.metrics.segmented = Some(SegmentedMetrics { height: input_h(), padding_x: 14.0, radius: input_h() * 0.5, inset: 3.0, gap: 2.0 });
    k.metrics.switch_look = Some(SwitchLook::flat(&k));
    k.metrics.focus_ring = Some(FocusRingMetrics::inset(1.5));

    // The interface face, as everywhere else.
    let face = |t: TextStyle| t.family(th::SANS);
    let ty = &mut k.ty;
    ty.ui = TextStyle::new(13.5, 520.0).family(th::SANS).lh(18.0);
    ty.ui_medium = TextStyle::new(13.5, 600.0).family(th::SANS).lh(18.0);
    ty.ui_compact = TextStyle::new(12.5, 520.0).family(th::SANS).lh(16.0);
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

// ---- Unified Glint Design System tokens (Phone / Tablet / Desktop) ------------------------------

/// Whether the current viewport is a touch form-factor (phone or tablet).
#[inline]
pub fn is_touch() -> bool {
    super::kit::is_mobile() || super::kit::is_tablet()
}

/// Primary control & search input height shared by search bars, sort buttons, and primary buttons.
#[inline]
pub fn input_h() -> f32 {
    if super::kit::is_mobile() {
        44.0
    } else if super::kit::is_tablet() {
        40.0
    } else {
        38.0
    }
}

/// Standard primary button height (matches `input_h` so inline controls always align).
#[inline]
pub fn btn_h() -> f32 {
    input_h()
}

/// Unified secondary/compact button height (Settings actions, danger buttons, inline pills).
#[inline]
pub fn btn_sm_h() -> f32 {
    if super::kit::is_mobile() {
        36.0
    } else if super::kit::is_tablet() {
        34.0
    } else {
        32.0
    }
}

/// Uniform horizontal padding inside grouped Settings cards and list rows.
#[inline]
pub fn row_pad_x() -> f32 {
    16.0
}

/// Minimum height of a standard Settings or option row.
#[inline]
pub fn row_min_h() -> f32 {
    if super::kit::is_mobile() {
        56.0
    } else if super::kit::is_tablet() {
        50.0
    } else {
        46.0
    }
}

/// Card / grouped plate corner radius (continuous squircle).
#[inline]
pub fn card_r() -> f32 {
    if super::kit::is_mobile() { 18.0 } else { 16.0 }
}

/// Bottom sheet / primary overlay corner radius (continuous squircle).
#[inline]
pub fn sheet_r() -> f32 {
    if super::kit::is_mobile() { 28.0 } else { 22.0 }
}

/// Centered modal / dialog corner radius (continuous squircle).
#[inline]
pub fn modal_r() -> f32 {
    if super::kit::is_mobile() { 24.0 } else { 20.0 }
}

/// Floating player dock corner radius (continuous squircle, concentric with dock cover inset).
#[inline]
pub fn dock_r() -> f32 {
    20.0
}

/// Hero artwork corner radius (Now Playing, detail headers).
#[inline]
pub fn cover_r_hero() -> f32 {
    if super::kit::is_mobile() { 18.0 } else { 20.0 }
}

/// Grid / shelf media card artwork corner radius.
#[inline]
pub fn cover_r_card() -> f32 {
    if super::kit::is_mobile() { 14.0 } else { 12.0 }
}

/// Compact cover corner radius (track rows, pins, compact lists).
#[inline]
pub fn cover_r_sm() -> f32 {
    if super::kit::is_mobile() { 10.0 } else { 8.0 }
}

/// Interactive list / menu row highlight corner radius.
#[inline]
pub fn row_r() -> f32 {
    if super::kit::is_mobile() { 14.0 } else { 12.0 }
}

/// Full pill radius for buttons, fields, chips, and segmented controls.
#[inline]
pub fn pill_r(h: f32) -> f32 {
    h * 0.5
}

/// Grouped block fill and squircle corners for Settings sections.
#[inline]
pub fn block_surface(el: rune::El, radius: f32) -> rune::El {
    el.radius(radius).continuous_corners().fill(th::block_fill())
}

/// Applies Glint's dense matte surface recipe for sheets, dialogs, and modals
/// (continuous squircle corners + opaque matte fill + subtle hairline rim, zero GPU blur cost).
#[inline]
pub fn sheet_surface(el: rune::El, radius: f32, alpha: f32) -> rune::El {
    el.radius(radius).continuous_corners().fill(th::sheet_fill(alpha)).border(1.0, th::sheet_border(alpha))
}

/// Applies Glint's dense matte surface recipe with per-corner radii (e.g. bottom sheets pinned to bottom).
#[inline]
pub fn sheet_surface_corners(el: rune::El, corners: [f32; 4], alpha: f32) -> rune::El {
    el.corners(corners).continuous_corners().fill(th::sheet_fill(alpha)).border(1.0, th::sheet_border(alpha))
}

/// Standard typography for every Settings / list row title (eliminates font-size drift).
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

/// Standard typography for secondary row notes and descriptions.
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

/// Section caption above grouped Settings cards.
#[inline]
pub fn section_cap() -> TextStyle {
    if is_touch() { TextStyle::new(13.0, 620.0).family(th::SANS).lh(17.0) } else { th::LABEL }
}

/// Label style for compact/secondary buttons (`btn_small`, `danger_btn`, `btn_select`).
#[inline]
pub fn btn_sm_text() -> TextStyle {
    if is_touch() { TextStyle::new(13.5, 560.0).family(th::SANS).lh(18.0) } else { th::BODY_M }
}

/// Bold header title inside bottom sheets and filter/sort menus.
#[inline]
pub fn sheet_title() -> TextStyle {
    if is_touch() { TextStyle::new(18.0, 740.0).family(th::SANS).lh(23.0) } else { TextStyle::new(15.0, 660.0).family(th::SANS).lh(20.0) }
}

/// Choice row text inside sort/filter bottom sheets and popovers.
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
