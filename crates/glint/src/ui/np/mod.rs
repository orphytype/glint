//! Now Playing overlay: floating liquid-glass media card with full-bleed melting cover art,
//! centered typography, cover-tinted progress bar, compact transport, and optional lyrics/queue.

mod count;
mod lyrics;
mod queue;

use crate::fx::{self, Glass, Slot as _};
use rune::{Align, Cursor, El, TextStyle, Transition, col, el, icon, row};

use super::dock;
use super::icons;
use super::kit::{self, GlowPress as _, Hover as _, PAGE_PAD, TITLE_H, label};
use super::np_icons;
use super::shapes::Ill;
use crate::app::{NpTab, Page, State, Station, WaveChoice};
use crate::i18n::S;
use crate::store::{PlayerLayout, Repeat};
use crate::theme::{self as th, Pal};

pub use count::{count_start, counting};
pub use lyrics::wiping;
pub use queue::queue_offset;

const CARD_R: f32 = 36.0;
const CARD_PAD: f32 = 22.0;
const CARD_LOWER: f32 = 222.0;
const CARD_LOWER_TIGHT: f32 = 188.0;
const PLAY_BTN: f32 = 48.0;
const PLAY_GLYPH: f32 = 22.0;
const SKIP_BTN: f32 = 38.0;
const SKIP_GLYPH: f32 = 22.0;
const SIDE_BTN: f32 = 36.0;
const SIDE_GLYPH: f32 = 18.5;
const PILL_BTN: f32 = 32.0;
const PILL_GLYPH: f32 = 16.5;

const CARD_MIN: f32 = 260.0;
const CARD_MAX: f32 = 364.0;
const CLASSIC_CONTROLS_W: f32 = 340.0;
const CLASSIC_CONTROLS_MAX: f32 = 408.0;
const CLASSIC_COVER_MIN: f32 = 148.0;

const QUEUE_MAX: f32 = 760.0;
const LYRICS_MAX: f32 = QUEUE_MAX;

fn classic_has_wave(s: &State, h: f32) -> bool {
    h >= 660.0 && layout(s, h) == Layout::Standard
}

/// Height of the classic controls block below the cover, from the actual elements:
/// top margin, title/artist lines, seek bar, times, transport, utility row, wave card.
fn classic_controls_h(s: &State, h: f32) -> f32 {
    let tight = h < 660.0;
    let mut v = if tight { 14.0 } else { 18.0 }
        + 56.0
        + if tight { 8.0 } else { 12.0 } + 24.0
        + 18.0
        + if tight { 2.0 } else { 4.0 } + if tight { 52.0 } else { 60.0 }
        + if tight { 6.0 } else { 10.0 } + 36.0;
    if classic_has_wave(s, h) {
        v += 16.0 + 58.0;
    }
    v
}

/// Everything below the window top margin besides the cover: the source pill above the
/// cover (when there is one) plus the controls. The column is centered by this total,
/// so leaving the pill out made the bottom margin bigger than the top by its height.
fn classic_rest(s: &State, h: f32) -> f32 {
    let pill = if s.playing_from.is_some() { if h < 660.0 { 36.0 } else { 38.0 } } else { 0.0 };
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
    let pad = if w < 760.0 { 20.0 } else { PAGE_PAD };
    if !s.settings.stage.card {
        let rest = classic_rest(s, h);
        return (h - TITLE_H - 36.0 - rest).clamp(CLASSIC_COVER_MIN, classic_cover_max(shape)).min((w - 2.0 * pad).max(220.0)).round();
    }
    let lower = if h < 660.0 { CARD_LOWER_TIGHT } else { CARD_LOWER };
    let max_h = (h - 72.0 - lower).max(200.0);
    max_h.clamp(CARD_MIN, card_max(shape)).min((w - 2.0 * pad).max(220.0)).round()
}

/// Computes `(player_x, player_w, panel_x, panel_w)` for the open player in a `w` x `h` window.
pub fn columns(s: &State, w: f32, h: f32, panel: bool) -> (f32, f32, f32, f32) {
    let pad = if w < 760.0 { 20.0 } else { PAGE_PAD };
    if !s.settings.stage.card {
        let cov = cover_side(s, w, h);
        let min_col = CLASSIC_CONTROLS_W.min((w - 2.0 * pad).max(240.0));
        if !panel {
            let side = cov.max(min_col).min((w - 2.0 * pad).max(240.0)).round();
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

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// Soft pastel accent for the progress bar, blending cover hue toward pure white in dark mode
/// (matching the soft pink/white luminous bar on smartphone media cards).
fn bar_accent(s: &State) -> rune::Color {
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

/// Renders the Now Playing overlay.
pub fn page(s: &State, w: f32, h: f32, come: f32, front: bool, settled: bool) -> El {
    let Some(t) = s.current() else { return el() };
    let p = s.pal();
    let lang = s.lang;
    let light = th::light();
    let tab = s.np_panel();
    let panel = tab != NpTab::Closed;

    let card_style = s.settings.stage.card;
    let (x, side, panel_x, panel_w) = columns(s, w, h, panel);
    let tight_h = h < 660.0;
    let tight_w = side < 292.0;
    let (cover_h, top) = if card_style {
        let inner_close = x < 72.0 || tight_h;
        let lower_h = if tight_h { CARD_LOWER_TIGHT } else { CARD_LOWER };
        let min_top = if inner_close { 18.0 } else { TITLE_H * 0.65 };
        let min_bot = if tight_h { 18.0 } else { 28.0 };
        let max_card_h = (h - min_top - min_bot).max(lower_h + 148.0);
        let ch = (max_card_h - lower_h).clamp(148.0, side).round();
        let card_h = (ch + lower_h).round();
        let t_y = (min_top + ((h - min_top - min_bot - card_h) * 0.5).max(0.0)).round();
        (ch, t_y)
    } else {
        let ch = cover_side(s, w, h).min(side).round();
        let rest = classic_rest(s, h);
        let total_h = ch + rest;
        let t_y = ((h - total_h) * 0.5).max(TITLE_H * 0.65).round();
        (ch, t_y)
    };
    let full_title = t.full_title();
    let seed = seed_of(&t.id);

    let come = come.clamp(0.0, 1.0);
    let curtain = ease_out(come);
    let show_controls = front || come > 0.28;
    let (c_body, p_anim) = if settled {
        (1.0, 1.0)
    } else if front {
        (smooth((come - 0.16) / 0.58), smooth((come - 0.18) / 0.64))
    } else {
        (smooth((come - 0.34) / 0.58), smooth((come - 0.32) / 0.60))
    };

    let mut root = el().key("np").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    let stage_shader = fx::ready() && (s.settings.stage.effects > 0 || s.settings.backdrop.on);
    if stage_shader {
        root = root.child(el().key("np-canvas").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::bg().alpha(curtain)).motion(rune::Spring::NONE));
        // Bridge the first-ever Now Playing open while `stage.wgsl` finishes its one-time background
        // compile so expanding the player never flashes a flat black frame.
        if !fx::stage_ready()
            && let Some(stage_px) = State::cover_key(t.cover_template()).and_then(|k| s.art.soft_stage(&k, th::canvas(), light))
        {
            root = root.child(
                el().key("np-stage-bridge").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(curtain).pixels_fit(&stage_px, rune::SurfaceFit::Fill),
            );
        }
        if curtain > 0.01 {
            let stage = el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fx(fx::STAGE).fx_data([
                curtain,
                seed % 100.0 + 100.0 * side.round(),
                (x + side * 0.5) / w.max(1.0),
                (top + cover_h * 0.5) / h.max(1.0),
            ]);
            root = root.child(stage);
        }
    } else if s.settings.backdrop.on
        && let Some(bd) = &s.backdrop
    {
        let dim = s.settings.backdrop.dim.clamp(0.0, 1.0);
        root = root
            .child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(curtain).pixels_fit(&bd.pixels, rune::SurfaceFit::Fill))
            .child(el().key("np-stage-dim").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::rgba(0x000000, dim * 0.85 * curtain)));
    } else if let Some(stage_px) = State::cover_key(t.cover_template()).and_then(|k| s.art.soft_stage(&k, th::canvas(), light)) {
        // Static pre-blended backdrop quad when background effects are off: zero shader work at rest.
        root = root.child(
            el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(curtain).pixels_fit(&stage_px, rune::SurfaceFit::Fill),
        );
    } else {
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::bg().alpha(curtain)));
    }
    // Keep a live backdrop snapshot only in Card style (Classic has no frosted card backdrop).
    if card_style && fx::glass_enabled() && curtain > 0.01 {
        root = root.child(kit::snapshot().key("np-card-snap"));
    }
    if !show_controls {
        return root;
    }

    let slide = if s.is_resizing() || !settled { rune::Spring::NONE } else { th::SLIDE };
    let repeat_icon = if s.player.repeat == Repeat::One { &np_icons::REPEAT_ONE } else { &np_icons::REPEAT };
    let v = s.player.volume;
    let vol_icon = if v < 0.01 {
        &np_icons::VOLUME_MUTE
    } else if v < 0.5 {
        &np_icons::VOLUME_LOW
    } else {
        &np_icons::VOLUME
    };
    let panel_toggle = |key: &'static str, ic: &'static rune::Icon, glyph: f32, btn: f32, name: &str, which: NpTab| {
        let on = tab == which;
        kit::quiet_toggle(key, ic, glyph, btn, on, name).on_press_tx(move |s: &mut State, tx: &mut rune::Tx| {
            let next = if s.np_panel() == which { NpTab::Closed } else { which };
            s.set_np_tab(next);
            if next == NpTab::Queue && !s.player.queue.is_empty() {
                let cur = s.player.index.unwrap_or(0);
                tx.scroll_to_y("np-queue", queue_offset(cur));
                s.queue_placed = Some(cur);
            }
        })
    };

    let left_col = if !card_style {
        // ---- Classic open-player layout (default) ----------------------------------------------
        let ctl = side.clamp(240.0, CLASSIC_CONTROLS_MAX).min(side);
        let cover_r = (cover_h * 0.075).clamp(14.0, 26.0).round();
        let cover_slot = if front {
            let cov = kit::playing_cover_lg(s, t, cover_h, cover_h, [cover_r; 4], "np-cover-mark", settled, true).key("np-cover");
            if fx::cpu_mode() { cov } else { cov.matched("np-cover").matched_in_place().matched_motion(th::FLIGHT) }
        } else {
            el().key("np-cover-gap").w(cover_h).h(cover_h)
        };
        let source_pill = s.playing_from.as_ref().map(|from| {
            let src_text = from.line_for_track(lang, Some(t));
            let src_style = TextStyle::new(12.5, 560.0).family(th::SANS).lh(16.0);
            let glyph = kit::source_glyph(from, th::text2().alpha(c_body), 13.5);
            let mut pill = row()
                .key("np-source")
                .h(26.0)
                .pl(8.0)
                .pr(10.0)
                .gap(6.0)
                .radius(13.0)
                .items_center()
                // Slightly narrower than the cover, whatever the text length.
                .max_w((cover_h - 12.0).max(120.0))
                .fill(if light { th::rgba(0x14151a, 0.065 * c_body) } else { th::rgba(0xffffff, 0.075 * c_body) })
                .border(1.0, if light { th::rgba(0x1c1c1b, 0.09 * c_body) } else { th::rgba(0xffffff, 0.11 * c_body) })
                .transition(Transition::none())
                .child(glyph)
                .child(label(src_text.clone(), src_style, th::text().alpha(0.88 * c_body)).truncate().min_w(0.0));
            if let Some(target) = from.page.clone()
                && front
            {
                pill = pill
                    .role("link")
                    .label(src_text)
                    .cursor(Cursor::Pointer)
                    .hov(th::glass_hover())
                    .glow_press(13.0)
                    .on_press(move |s: &mut State| {
                        s.set_np(false);
                        s.go(target.clone());
                    });
            }
            pill
        });
        let small_btn = 34.0;
        let small_glyph = 18.0;
        let mine = row()
            .gap(2.0)
            .items_center()
            .child(kit::np_like_button(s, t, small_btn, small_glyph))
            .child(
                kit::quiet_btn("np-more", &np_icons::MORE, small_glyph, small_btn, th::text3(), S::More.get(lang))
                    .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
            );
        let head = row()
            .w(ctl)
            .h(34.0)
            .gap(8.0)
            .items_center()
            .child(col().grow(1.0).min_w(0.0).child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", th::H2, (ctl - 2.0 * small_btn - 10.0).max(80.0)))))
            .child(mine);
        let artist = kit::artist_line_width(s, t, th::BODY, true, "np-art", ctl);
        let info = col().key("np-info").w(ctl).gap(2.0).child(head).child(kit::roll("np-artist", &t.artists_line(), artist));
        let seek_bar = row()
            .w(ctl)
            .mt(if tight_h { 8.0 } else { 12.0 })
            .instant_changes()
            .child(dock::seek_bars_tinted(s, "seek", seed, ctl, 24.0, false, 1.0, None));
        let times = row()
            .w(ctl)
            .h(18.0)
            .items_center()
            .child(label("0:00", th::MONO, th::text3()).live_text(&s.lives.clock).w(52.0))
            .child(row().grow(1.0).h_full())
            .child(label("-0:00", th::MONO, th::text3()).live_text(&s.lives.remaining).w(52.0).align(Align::End));
        let play_btn = if tight_h { 52.0 } else { 60.0 };
        let play_glyph = if tight_h { 32.0 } else { 38.0 };
        let transport = row()
            .w(ctl)
            .h(play_btn)
            .mt(if tight_h { 2.0 } else { 4.0 })
            .items_center()
            .justify_between()
            .child(kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, 18.0, small_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
            .child(
                row()
                    .items_center()
                    .gap(16.0)
                    .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, 24.0, 42.0, th::text()))
                    .child(kit::np_play_btn_quiet(s, play_btn, play_glyph))
                    .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, 24.0, 42.0, th::text())),
            )
            .child(kit::quiet_toggle("np-repeat", repeat_icon, 18.0, small_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()));
        let lyrics_btn = if s.lyrics_missing() {
            kit::quiet_off("np-lyrics-btn", &np_icons::LYRICS, 18.0, small_btn, S::NoLyricsShort.get(lang))
        } else {
            panel_toggle("np-lyrics-btn", &np_icons::LYRICS, 18.0, small_btn, S::Lyrics.get(lang), NpTab::Lyrics)
        };
        let vol_w = (ctl - 4.0 * small_btn - 14.0).max(76.0);
        let utility = row()
            .w(ctl)
            .h(36.0)
            .mt(if tight_h { 6.0 } else { 10.0 })
            .items_center()
            .child(kit::quiet_btn("np-mute", vol_icon, 16.0, small_btn, th::text3(), S::Mute.get(lang)).on_wheel(dock::volume_wheel).on_press(State::toggle_mute))
            .child(row().ml(4.0).mr(8.0).items_center().child(dock::volume_slider(s, "np-vol", vol_w)))
            .child(dock::quality_btn_at(s, "np-quality", small_btn, th::text3()))
            .child(lyrics_btn)
            .child(panel_toggle("np-queue-btn", &np_icons::QUEUE, 18.0, small_btn, S::Queue.get(lang), NpTab::Queue));
        let mut controls = col()
            .key("np-controls")
            .w(ctl)
            .mt(if tight_h { 14.0 } else { 18.0 })
            .items_center()
            .child(info)
            .child(seek_bar)
            .child(times)
            .child(transport)
            .child(utility);
        if classic_has_wave(s, h) {
            let mut choices = vec![WaveChoice { station: Station::Track(t.id.clone()), kind: S::ByTrack.get(lang).to_owned(), name: full_title.clone() }];
            for a in t.artists.iter().take(3) {
                choices.push(WaveChoice { station: Station::Artist(a.id.clone()), kind: S::ByArtist.get(lang).to_owned(), name: a.name.clone() });
            }
            if let Some(al) = t.albums.first() {
                choices.push(WaveChoice { station: Station::Album(al.id.clone()), kind: S::ByRelease.get(lang).to_owned(), name: al.title.clone() });
            }
            let waves = kit::wave_card_alpha(s, "np-wave", S::WaveByTrack.get(lang), &full_title, Station::Track(t.id.clone()), Some(ctl), Some(choices), c_body);
            controls = controls.child(waves.mt(16.0));
        }
        if c_body < 0.999 {
            controls = controls.offset(0.0, (1.0 - c_body) * if front { 20.0 } else { 14.0 }).scale(0.98 + 0.02 * c_body).opacity(c_body);
        }
        let mut column = col()
            .key("np-left")
            .absolute(x, top)
            .w(side)
            .items_center()
            .transition(Transition::none())
            .animated_changes()
            .motion(slide);
        if let Some(pill) = source_pill {
            column = column.child(row().w_full().justify_center().mb(if tight_h { 10.0 } else { 12.0 }).child(pill));
        }
        column.child(row().key("np-cover-place").w_full().h(cover_h).justify_center().child(cover_slot)).child(controls)
    } else {
        // ---- Floating liquid-glass Card layout (optional) --------------------------------------
        let inner_close = x < 72.0 || tight_h;
        let card_pad = if tight_w { 16.0 } else { CARD_PAD };
        let lower_h = if tight_h { CARD_LOWER_TIGHT } else { CARD_LOWER };
        let card_h = (cover_h + lower_h).round();
        let ctl = (side - 2.0 * card_pad).max(196.0);

        let title_style = if tight_h {
            TextStyle::new(19.5, 700.0).family(th::SANS).tracking(-0.3).lh(24.0)
        } else {
            TextStyle::new(21.0, 700.0).family(th::SANS).tracking(-0.35).lh(26.0)
        };
        let art_style = TextStyle::new(13.5, 500.0).family(th::SANS).lh(18.0);
        let album_id = t.albums.first().map(|a| a.id.clone());
        let mut title_btn = row()
            .key("np-title-link")
            .max_w(ctl)
            .px(10.0)
            .py(2.0)
            .radius(10.0)
            .center()
            .transition(Transition::none())
            .child(label(full_title.clone(), title_style, th::text()).truncate().align(Align::Center).max_w(ctl - 20.0));
        if let Some(id) = album_id {
            title_btn = title_btn
                .role("link")
                .label(full_title.as_str())
                .help(S::GoToAlbum.get(lang))
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .on_press(move |s: &mut State| s.go(Page::Album(id.clone())))
                .glow_press(10.0);
        }
        let artist_el = if t.artists.is_empty() {
            el().h(18.0)
        } else {
            let raw_w = kit::measure_w(&t.artists_line(), art_style).ceil() + 4.0;
            let art_w = raw_w.min(ctl);
            row()
                .w(ctl)
                .h(18.0)
                .center()
                .child(kit::artists_row_in_width(s, &t.artists, art_style, false, "np-art", th::text().alpha(0.66), art_w, true))
        };
        let title_h = if tight_h { 28.0 } else { 30.0 };
        let info = col()
            .key("np-info")
            .w(ctl)
            .gap(if tight_h { 2.0 } else { 3.0 })
            .items_center()
            .child(row().w(ctl).h(title_h).center().child(kit::roll("np-title", &full_title, row().w(ctl).center().child(title_btn))))
            .child(row().w(ctl).h(18.0).center().child(kit::roll("np-artist", &t.artists_line(), artist_el)));

        let seek_h = if tight_h { 20.0 } else { 22.0 };
        let seek_bar = row()
            .w(ctl)
            .mt(if tight_h { 6.0 } else { 10.0 })
            .instant_changes()
            .child(dock::seek_bars_tinted(s, "seek", seed, ctl, seek_h, false, 1.0, Some(bar_accent(s))));
        let time_style = TextStyle::new(11.5, 500.0).family(th::SANS).tracking(0.15).lh(15.0).features("'tnum' 1");
        let times = row()
            .w(ctl)
            .h(if tight_h { 15.0 } else { 16.0 })
            .mt(if tight_h { 1.0 } else { 2.0 })
            .items_center()
            .child(label("0:00", time_style, th::text3()).live_text(&s.lives.clock).w(52.0))
            .child(row().grow(1.0).h_full())
            .child(label("-0:00", time_style, th::text3()).live_text(&s.lives.remaining).w(52.0).align(Align::End));

        let play_btn = if tight_h { 44.0 } else { PLAY_BTN };
        let play_glyph = if tight_h { 20.0 } else { PLAY_GLYPH };
        let skip_btn = if tight_h { 36.0 } else { SKIP_BTN };
        let skip_glyph = if tight_h { 20.0 } else { SKIP_GLYPH };
        let side_btn = if tight_h { 34.0 } else { SIDE_BTN };
        let side_glyph = if tight_h { 18.0 } else { SIDE_GLYPH };
        let bad = t.clone();
        let disliked = s.is_disliked(&t.id);
        let dislike_col = if disliked { th::rgb(0xef5350) } else { th::text().alpha(0.90) };
        let mut dislike_btn = kit::quiet_btn("np-dislike", &np_icons::DISLIKE, side_glyph, side_btn, dislike_col, S::Dislike.get(lang))
            .checked(disliked)
            .on_press(move |s: &mut State| s.toggle_dislike(&bad));
        if disliked {
            dislike_btn = dislike_btn.fill(th::rgba(0xef5350, 0.16));
        }
        let transport = row()
            .w(ctl)
            .h(if tight_h { 46.0 } else { 52.0 })
            .mt(if tight_h { 5.0 } else { 8.0 })
            .items_center()
            .justify_between()
            .child(dislike_btn)
            .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
            .child(kit::np_play_btn(s, play_btn, play_glyph))
            .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text()))
            .child(kit::np_like_button(s, t, side_btn, side_glyph));

        let vol_h = if tight_h { 24.0 } else { 26.0 };
        let vol_w = (ctl - 2.0 * vol_h - 14.0).max(96.0);
        let vol_row = row()
            .w(ctl)
            .h(vol_h)
            .mt(if tight_h { 5.0 } else { 8.0 })
            .gap(7.0)
            .items_center()
            .child(kit::quiet_btn("np-mute", vol_icon, 14.5, vol_h, th::text3(), S::Mute.get(lang)).on_wheel(dock::volume_wheel).on_press(State::toggle_mute))
            .child(dock::volume_slider(s, "np-vol", vol_w))
            .child(
                kit::quiet_btn("np-vol-hi", &np_icons::VOLUME, 14.5, vol_h, th::text3(), S::Volume.get(lang))
                    .on_wheel(dock::volume_wheel)
                    .on_press(|s: &mut State| s.set_volume(if s.player.volume < 0.99 { (s.player.volume + 0.15).min(1.0) } else { 1.0 })),
            );

        let pill_btn = if tight_h || tight_w { 30.0 } else { PILL_BTN };
        let pill_glyph = if tight_h || tight_w { 15.5 } else { PILL_GLYPH };
        let pill_h = pill_btn + 6.0;
        let lyrics_btn = if s.lyrics_missing() {
            kit::quiet_off("np-lyrics-btn", &np_icons::LYRICS, pill_glyph, pill_btn, S::NoLyricsShort.get(lang))
        } else {
            panel_toggle("np-lyrics-btn", &np_icons::LYRICS, pill_glyph, pill_btn, S::Lyrics.get(lang), NpTab::Lyrics)
        };
        let pill_fill = if light { th::rgba(0x14151a, 0.065) } else { th::rgba(0xffffff, 0.10) };
        let pill_rim = if light { th::rgba(0x1c1c1b, 0.10) } else { th::rgba(0xffffff, 0.14) };
        let utility_pill = row()
            .key("np-utility-pill")
            .h(pill_h)
            .px(3.0)
            .mt(if tight_h { 8.0 } else { 12.0 })
            .gap(if tight_w { 2.0 } else { 4.0 })
            .radius(pill_h * 0.5)
            .items_center()
            .fill(pill_fill)
            .border(1.0, pill_rim)
            .child(kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, pill_glyph, pill_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
            .child(kit::quiet_toggle("np-repeat", repeat_icon, pill_glyph, pill_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()))
            .child(dock::quality_btn_at(s, "np-quality", pill_btn, th::text2()))
            .child(lyrics_btn)
            .child(panel_toggle("np-queue-btn", &np_icons::QUEUE, pill_glyph, pill_btn, S::Queue.get(lang), NpTab::Queue))
            .child(
                kit::quiet_btn("np-more", &np_icons::MORE, pill_glyph, pill_btn, th::text2(), S::More.get(lang))
                    .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
            );

        let bot_r = (24.0 * (1.0 - c_body)).round();
        let top_r = (24.0 + (CARD_R - 24.0) * c_body).round();
        let cover_corners = [top_r, top_r, bot_r, bot_r];
        let feather = (cover_h * 0.40 * c_body).round();
        let cover_slot = if front {
            let mut cov = kit::playing_cover_lg(s, t, side, cover_h, cover_corners, "np-cover-mark", settled, false).key("np-cover");
            if feather > 1.0 {
                cov = cov.clip_fade(0.0, 0.0, 0.0, feather);
            }
            if fx::cpu_mode() {
                cov
            } else {
                cov.matched("np-cover").matched_in_place().matched_motion(th::FLIGHT)
            }
        } else {
            el().key("np-cover-gap").w(side).h(cover_h)
        };

        let card_shadow_col = th::rgba(0x000000, if light { 0.16 } else { 0.56 } * c_body);
        let card_glass = if fx::glass_enabled() {
            kit::glass_alpha(Glass::Card, CARD_R, c_body)
        } else {
            let fill = if light { th::rgba(0xf9f9fc, 0.90 * c_body) } else { th::rgba(0x0c0c0d, 0.84 * c_body) };
            el().absolute(0.0, 0.0).w_full().h_full().radius(CARD_R).fill(fill).transition(Transition::none())
        };
        let cover_place = row().key("np-cover-place").absolute(0.0, 0.0).w(side).h(cover_h).justify_center().transition(Transition::none()).child(cover_slot);
        let smoke_hex = if light { 0xf5f5fa } else { 0x0c0c0d };
        let veil_y = (cover_h * 0.56).round();
        let veil_h = ((cover_h + 46.0) - veil_y).max(1.0);
        let mut veil = el()
            .key("np-card-veil")
            .absolute(0.0, veil_y)
            .w(side)
            .h(veil_h)
            .linear_gradient(
                std::f32::consts::PI,
                [
                    (0.0, th::rgba(smoke_hex, 0.0)),
                    (0.54, th::rgba(smoke_hex, if light { 0.34 } else { 0.40 })),
                    (0.78, th::rgba(smoke_hex, if light { 0.14 } else { 0.16 })),
                    (1.0, th::rgba(smoke_hex, 0.0)),
                ],
            )
            .transition(Transition::none());
        if c_body < 0.999 {
            veil = veil.opacity(c_body);
        }

        let badge_y = if tight_h { 12.0 } else { 14.0 };
        let mut inner_close_btn = inner_close.then(|| {
            let mut btn = row()
                .key("np-close-card")
                .role("button")
                .label(S::Close.get(lang))
                .help(S::Close.get(lang))
                .absolute(14.0, badge_y)
                .w(28.0)
                .h(28.0)
                .radius(14.0)
                .center()
                .no_window_drag()
                .fill(th::rgba(0x0b0b0d, 0.62 * c_body))
                .border(1.0, th::rgba(0xffffff, 0.16 * c_body))
                .shadow(4.0, 14.0, th::rgba(0x000000, 0.30 * c_body))
                .transition(Transition::none())
                .child(icon(&icons::CHEVRON_DOWN, 15.0).color(th::rgba(0xffffff, 0.94 * c_body)));
            if c_body < 0.999 {
                btn = btn.offset(0.0, -(1.0 - c_body) * 8.0);
            }
            if front {
                btn = btn.cursor(Cursor::Pointer).hov(th::rgba(0xffffff, 0.14)).glow_press(14.0).on_press(|s: &mut State| s.set_np(false));
            }
            btn
        });
        let (top_scrim, source_badge) = if let Some(from) = &s.playing_from {
            let src_text = from.line_for_track(lang, Some(t));
            let src_style = TextStyle::new(12.5, 580.0).family(th::SANS).lh(16.0);
            let max_pw = if inner_close { (side - 104.0).clamp(92.0, 224.0) } else { (side - 36.0).clamp(112.0, 260.0) }.min((side - 12.0).max(80.0));
            let overhead = 9.0 + 14.0 + 6.0 + 12.0;
            let tw = kit::measure_w(&src_text, src_style).ceil().min((max_pw - overhead).max(0.0));
            let pw = (overhead + tw + 4.0).min(max_pw);
            let px = ((side - pw) * 0.5).round();
            let glyph = kit::source_glyph(from, th::rgba(0xffffff, 0.92 * c_body), 13.5);
            let page = from.page.clone();
            let mut pill = row()
                .key("np-source")
                .role(if page.is_some() { "link" } else { "note" })
                .label(src_text.as_str())
                .absolute(px, badge_y)
                .w(pw)
                .max_w(max_pw)
                .h(28.0)
                .pl(9.0)
                .pr(12.0)
                .gap(6.0)
                .radius(14.0)
                .items_center()
                .fill(th::rgba(0x0b0b0d, 0.62 * c_body))
                .border(1.0, th::rgba(0xffffff, 0.16 * c_body))
                .shadow(4.0, 14.0, th::rgba(0x000000, 0.30 * c_body))
                .transition(Transition::none())
                .child(glyph)
                .child(label(src_text, src_style, th::rgba(0xffffff, 0.94 * c_body)).truncate().grow(1.0).min_w(0.0));
            if c_body < 0.999 {
                pill = pill.offset(0.0, -(1.0 - c_body) * 8.0);
            }
            if front
                && let Some(pg) = page
            {
                pill = pill.cursor(Cursor::Pointer).hov(th::rgba(0xffffff, 0.14)).glow_press(14.0).on_press(move |s: &mut State| s.go(pg.clone()));
            }
            let scrim = el()
                .key("np-top-scrim")
                .absolute(0.0, 0.0)
                .w(side)
                .h(58.0)
                .corners([CARD_R, CARD_R, 0.0, 0.0])
                .linear_gradient(std::f32::consts::PI, [(0.0, th::rgba(0x000000, 0.30 * c_body)), (1.0, th::rgba(0x000000, 0.0))])
                .transition(Transition::none());
            (Some(scrim), Some(pill))
        } else if inner_close_btn.is_some() {
            let scrim = el()
                .key("np-top-scrim")
                .absolute(0.0, 0.0)
                .w(side)
                .h(58.0)
                .corners([CARD_R, CARD_R, 0.0, 0.0])
                .linear_gradient(std::f32::consts::PI, [(0.0, th::rgba(0x000000, 0.26 * c_body)), (1.0, th::rgba(0x000000, 0.0))])
                .transition(Transition::none());
            (Some(scrim), None)
        } else {
            (None, None)
        };

        let mut controls = col()
            .key("np-controls")
            .absolute(0.0, cover_h - if tight_h { 44.0 } else { 48.0 })
            .w(side)
            .px(card_pad)
            .items_center()
            .child(info)
            .child(seek_bar)
            .child(times)
            .child(transport)
            .child(vol_row)
            .child(utility_pill);
        if c_body < 0.999 {
            controls = controls.offset(0.0, (1.0 - c_body) * if front { 22.0 } else { 16.0 }).scale(0.975 + 0.025 * c_body).opacity(c_body);
        }
        let card_rim = el()
            .key("np-card-rim")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(CARD_R)
            .border(1.0, if light { th::rgba(0x1c1c1b, 0.10 * c_body) } else { th::rgba(0xffffff, 0.12 * c_body) })
            .transition(Transition::none());
        el().key("np-left")
            .absolute(x, top)
            .w(side)
            .h(card_h)
            .radius(CARD_R)
            .shadow(18.0, 44.0, card_shadow_col)
            .transition(Transition::none())
            .animated_changes()
            .motion(slide)
            .child(card_glass)
            .child(cover_place)
            .children(top_scrim)
            .child(veil)
            .child(controls)
            .children(inner_close_btn.take())
            .children(source_badge)
            .child(card_rim)
    };
    root = root.child(left_col);

    let body_w = panel_w.min(LYRICS_MAX);
    let body = if front || p_anim > 0.02 {
        match tab {
            NpTab::Closed => None,
            NpTab::Lyrics => Some(lyrics::lyrics_view(s, &p, 0.0, body_w, h)),
            NpTab::Queue => Some(queue::queue_view(s, &p, 0.0, body_w, h)),
        }
    } else {
        None
    };
    if let Some(body) = body {
        let switching = s.np_tab_prev != NpTab::Closed && s.np_tab_prev != tab;
        let springs = rune::SpringPair { enter: rune::Spring::new(if switching { 0.26 } else { 0.28 }, 0.0), exit: rune::Spring::new(0.16, 0.0) };
        let enter = if switching { Transition::scale(0.985).combined(Transition::offset(0.0, 12.0)) } else { Transition::opacity().combined(Transition::offset(22.0, 0.0)) };
        let exit = Transition::scale(0.985).combined(Transition::offset(0.0, -6.0));
        let mut pane = el()
            .key(format!("np-body-{tab:?}"))
            .absolute(panel_x, 0.0)
            .w(body_w)
            .h(h)
            .offset((1.0 - p_anim) * if front { 28.0 } else { 20.0 }, 0.0)
            .animated_changes()
            .motion(slide)
            .transition(if settled { Transition::asymmetric(enter, exit).springs(springs) } else { Transition::none() });
        if p_anim < 0.999 {
            pane = pane.opacity(p_anim);
        }
        root = root.child(pane.child(body.instant_changes()));
    }
    root
}

pub(super) fn notice(p: &Pal, x: f32, w: f32, h: f32, art: Ill, msg: &str) -> El {
    col().absolute(x, 0.0).w(w).h(h * 0.78).justify_center().child(kit::empty(p, art, msg))
}
