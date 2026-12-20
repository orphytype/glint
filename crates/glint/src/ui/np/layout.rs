//! Now Playing layout geometry, responsive column sizing, and shared stage context.

use rune::{El, Icon, Spring, Tx, col};

use super::queue::queue_offset;
use crate::app::{NpTab, State};
use crate::i18n::Lang;
use crate::store::PlayerLayout;
use crate::theme::{self as th, Pal};
use crate::ui::kit::{self, PAGE_PAD, TITLE_H};
use crate::ui::shapes::Ill;

pub(super) struct StageCtx<'a> {
    pub(super) s: &'a State,
    pub(super) t: &'a ym_api::Track,
    pub(super) full_title: String,
    pub(super) lang: Lang,
    pub(super) light: bool,
    pub(super) tab: NpTab,
    pub(super) mobile: bool,
    pub(super) tight_h: bool,
    pub(super) tight_w: bool,
    pub(super) h: f32,
    pub(super) x: f32,
    pub(super) side: f32,
    pub(super) cover_h: f32,
    pub(super) top: f32,
    pub(super) safe_t: f32,
    pub(super) safe_b: f32,
    pub(super) seed: f32,
    pub(super) come: f32,
    pub(super) c_body: f32,
    pub(super) front: bool,
    pub(super) settled: bool,
    pub(super) slide: Spring,
    pub(super) repeat_icon: &'static Icon,
    pub(super) vol_icon: &'static Icon,
}

pub(super) fn panel_toggle(tab: NpTab, key: &'static str, ic: &'static Icon, glyph: f32, btn: f32, name: &str, which: NpTab) -> El {
    let on = tab == which;
    kit::quiet_toggle(key, ic, glyph, btn, on, name).on_press(move |s: &mut State, tx: &mut Tx| {
        let next = if s.np_panel() == which { NpTab::Closed } else { which };
        s.set_np_tab(next);
        if next == NpTab::Queue && !s.player.queue.is_empty() {
            let cur = s.player.index.unwrap_or(0);
            tx.scroll_to_y("np-queue", queue_offset(cur));
            s.queue_placed = Some(cur);
        }
    })
}

pub(super) const CARD_R: f32 = 38.0;
pub(super) const CARD_PAD: f32 = 22.0;
pub(super) const CARD_LOWER: f32 = 210.0;
pub(super) const CARD_LOWER_TIGHT: f32 = 178.0;
pub(super) const PLAY_BTN: f32 = 48.0;
pub(super) const PLAY_GLYPH: f32 = 22.0;
pub(super) const SKIP_BTN: f32 = 38.0;
pub(super) const SKIP_GLYPH: f32 = 22.0;
pub(super) const SIDE_BTN: f32 = 36.0;
pub(super) const SIDE_GLYPH: f32 = 18.5;
pub(super) const PILL_BTN: f32 = 32.0;
pub(super) const PILL_GLYPH: f32 = 16.5;

pub(super) const CARD_MIN: f32 = 260.0;
pub(super) const CARD_MAX: f32 = 364.0;
pub(super) const CLASSIC_CONTROLS_W: f32 = 340.0;
pub(super) const CLASSIC_CONTROLS_MAX: f32 = 408.0;
pub(super) const CLASSIC_COVER_MIN: f32 = 148.0;

pub(super) const QUEUE_MAX: f32 = 760.0;
pub(super) const LYRICS_MAX: f32 = QUEUE_MAX;

pub(super) fn classic_has_wave(s: &State, h: f32) -> bool {
    !kit::is_mobile() && h >= 660.0 && layout(s, h) == Layout::Standard
}

pub(super) const MOBILE_UTIL_H: f32 = 52.0;
pub(super) const MOBILE_WAVE_H: f32 = 64.0;
pub(super) const MOBILE_WAVE_GAP: f32 = 22.0;
pub(super) const MOBILE_WAVE_BOTTOM_GAP: f32 = 22.0;

pub(super) fn classic_controls_h(s: &State, h: f32) -> f32 {
    if kit::is_mobile() {
        return 20.0 + 48.0 + 14.0 + 22.0 + 4.0 + 20.0 + 20.0 + 60.0;
    }
    let tight = h < 660.0;
    let mut v = (if tight { 12.0 } else { 16.0 })
        + 56.0
        + if tight { 8.0 } else { 10.0 }
        + 22.0
        + 18.0
        + if tight { 10.0 } else { 14.0 }
        + if tight { 50.0 } else { 54.0 }
        + if tight { 10.0 } else { 14.0 }
        + 34.0;
    if classic_has_wave(s, h) {
        v += 12.0 + 58.0;
    }
    v
}

pub(super) fn classic_rest(s: &State, h: f32) -> f32 {
    if kit::is_mobile() {
        return classic_controls_h(s, h) + MOBILE_WAVE_GAP + MOBILE_WAVE_H + MOBILE_UTIL_H + MOBILE_WAVE_BOTTOM_GAP + 40.0 + 8.0;
    }
    let pill = if s.playing_from.is_some() { if h < 660.0 { 40.0 } else { 42.0 } } else { 0.0 };
    classic_controls_h(s, h) + pill
}

/// Deterministic seek-bar pattern seed from a track id.
pub fn seed_of(id: &str) -> f32 {
    (id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b))) % 997) as f32 + 0.5
}

/// How the open player arranges its cover and controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Standard,
    Compact,
    Cover,
}

pub fn layout(s: &State, h: f32) -> Layout {
    match s.settings.player_layout {
        PlayerLayout::Auto if h < 660.0 => Layout::Compact,
        PlayerLayout::Auto | PlayerLayout::Comfortable => Layout::Standard,
        PlayerLayout::Compact => Layout::Compact,
        PlayerLayout::Cover => Layout::Cover,
    }
}

fn card_max(shape: Layout) -> f32 {
    match shape {
        Layout::Standard => CARD_MAX,
        Layout::Compact => 316.0,
        Layout::Cover => 440.0,
    }
}

fn classic_cover_max(shape: Layout) -> f32 {
    match shape {
        Layout::Standard => 380.0,
        Layout::Compact => 256.0,
        Layout::Cover => 520.0,
    }
}

pub fn cover_side(s: &State, w: f32, h: f32) -> f32 {
    let shape = layout(s, h);
    let safe_v = kit::safe_top() + kit::safe_bottom();
    let pad = if kit::is_mobile() {
        20.0
    } else if w < 760.0 {
        16.0
    } else {
        PAGE_PAD
    };
    let avail_h = (h - safe_v).max(320.0);
    if !s.settings.stage.card {
        let rest = classic_rest(s, avail_h);
        let max_w = if kit::is_mobile() { (w - 48.0).clamp(240.0, 368.0) } else { (w - 2.0 * pad).max(220.0) };
        let top_res = if kit::is_mobile() { 12.0 } else { TITLE_H + 36.0 };
        return (avail_h - top_res - rest).clamp(CLASSIC_COVER_MIN, classic_cover_max(shape)).min(max_w).round();
    }
    let lower = if avail_h < 660.0 { CARD_LOWER_TIGHT } else { CARD_LOWER };
    let max_h = (avail_h - 72.0 - lower).max(200.0);
    let max_w = if kit::is_mobile() { ((w - 2.0 * pad) * 0.88).clamp(210.0, 310.0) } else { (w - 2.0 * pad).max(220.0) };
    max_h.clamp(CARD_MIN, card_max(shape)).min(max_w).round()
}

/// Computes `(player_x, player_w, panel_x, panel_w)` for the open player in a `w` x `h` window.
pub fn columns(s: &State, w: f32, h: f32, panel: bool) -> (f32, f32, f32, f32) {
    let pad = if w < 760.0 {
        14.0
    } else if kit::is_tablet() {
        kit::TABLET_PAD
    } else {
        PAGE_PAD
    };
    if kit::is_mobile() && panel {
        let panel_w = (w - 2.0 * pad).max(240.0).round();
        let side = cover_side(s, w, h).min(panel_w).round();
        return (((w - side) * 0.5).round(), side, pad, panel_w);
    }
    if !s.settings.stage.card {
        let cov = cover_side(s, w, h);
        let mpad = if kit::is_mobile() { 20.0 } else { pad };
        let full_col = (w - 2.0 * mpad).max(240.0);
        let min_col = CLASSIC_CONTROLS_W.min(full_col);
        if !panel {
            let side = if kit::is_mobile() { full_col.min(CLASSIC_CONTROLS_MAX).round() } else { cov.max(min_col).min(full_col).round() };
            return (((w - side) * 0.5).round(), side, w, 0.0);
        }
        let gap = (w * 0.042).clamp(24.0, 56.0);
        let avail = (w - 2.0 * pad - gap).max(420.0);
        let max_side = (avail * 0.42).clamp(CARD_MIN, classic_cover_max(layout(s, h)).max(CLASSIC_CONTROLS_MAX));
        let side = cov.max(min_col).min(max_side).min((avail - 220.0).max(CARD_MIN)).round();
        let panel_w = (avail - side).clamp(200.0, QUEUE_MAX);
        let total = side + gap + panel_w;
        let x = ((w - total) * 0.5).max(pad).round();
        let panel_x = (x + side + gap).round();
        return (x, side, panel_x, panel_w);
    }
    let side = cover_side(s, w, h).clamp(CARD_MIN, card_max(layout(s, h))).min((w - 2.0 * pad).max(220.0)).round();
    if !panel {
        return (((w - side) * 0.5).round(), side, w, 0.0);
    }
    let gap = (w * 0.042).clamp(20.0, 62.0);
    let avail = (w - 2.0 * pad - gap).max(420.0);
    let max_side = (avail * 0.40).max(CARD_MIN).min((avail - 210.0).max(CARD_MIN));
    let side = side.min(max_side).round();
    let panel_w = (avail - side).clamp(200.0, QUEUE_MAX);
    let total = side + gap + panel_w;
    let x = ((w - total) * 0.5).max(pad).round();
    let panel_x = (x + side + gap).round();
    (x, side, panel_x, panel_w)
}

/// Returns `(cover_x, cover_side)` across a `w` x `h` window.
pub fn cover_span(s: &State, w: f32, h: f32) -> (f32, f32) {
    let (x, side, _, _) = columns(s, w, h, s.np_panel() != NpTab::Closed);
    if !s.settings.stage.card {
        let cover = cover_side(s, w, h).min(side);
        return (x + (side - cover) * 0.5, cover);
    }
    (x, side)
}

/// True on compact/short windows in Card style where the collapse button tucks neatly inside the
/// top-left corner of the player card instead of crowding the outer window corner.
pub fn compact_close(s: &State, w: f32, h: f32) -> bool {
    if !s.settings.stage.card {
        return false;
    }
    let (x, _, _, _) = columns(s, w, h, s.np_panel() != NpTab::Closed);
    x < 72.0 || h < 660.0
}

pub(super) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(super) fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// Soft pastel accent for the progress bar, blending cover hue toward pure white in dark mode
/// (matching the soft pink/white luminous bar on smartphone media cards).
pub(super) fn bar_accent(s: &State) -> rune::Color {
    let light = th::light();
    let sat = s.palette.wave[1].clamp(0.0, 1.0);
    if sat < 0.16 {
        return th::text();
    }
    let a = s.palette.accent;
    if light {
        th::srgb([a[0] * 0.72, a[1] * 0.72, a[2] * 0.72])
    } else {
        let lift = |v: f32| (v * 0.50 + 0.50).clamp(0.0, 1.0);
        th::srgb([lift(a[0]), lift(a[1]), lift(a[2])])
    }
}

pub(super) fn notice(p: &Pal, x: f32, w: f32, h: f32, art: Ill, msg: &str) -> El {
    col().absolute(x, 0.0).w(w).h(h * 0.78).justify_center().child(kit::empty(p, art, msg))
}
