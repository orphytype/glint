//! Now Playing overlay: floating liquid-glass media card with full-bleed melting cover art,
//! centered typography, cover-tinted progress bar, compact transport, and optional lyrics/queue.

mod card;
mod classic;
mod count;
pub(crate) mod icons;
mod layout;
mod lyrics;
mod queue;

use crate::fx::{self, Slot as _};
use rune::{Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use self::card::card_stage;
use self::classic::classic_stage;
use self::icons as np_icons;
use self::layout::{CARD_LOWER, CARD_LOWER_TIGHT, LYRICS_MAX, MOBILE_UTIL_H, StageCtx, classic_rest, ease_out, notice, smooth};
use super::dock;
use super::icons as ui_icons;
use super::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};
use crate::app::{NpTab, State};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;

pub use count::{count_start, counting};
pub use layout::{columns, compact_close, cover_side, cover_span, seed_of};
pub use lyrics::wiping;
pub use queue::queue_offset;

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
    let safe_t = kit::safe_top();
    let safe_b = kit::safe_bottom();
    let (cover_h, top) = if card_style {
        let inner_close = x < 72.0 || tight_h;
        let lower_h = if tight_h { CARD_LOWER_TIGHT } else { CARD_LOWER };
        let min_top = safe_t
            + if kit::is_mobile() {
                22.0
            } else if inner_close {
                18.0
            } else {
                TITLE_H * 0.65
            };
        let min_bot = safe_b + if tight_h { 18.0 } else { 28.0 };
        let max_card_h = (h - min_top - min_bot).max(lower_h + 148.0);
        let ch = (max_card_h - lower_h).clamp(148.0, side).round();
        let card_h = (ch + lower_h).round();
        let bias = if kit::is_mobile() { 0.30 } else { 0.50 };
        let t_y = (min_top + ((h - min_top - min_bot - card_h) * bias).max(0.0)).round();
        (ch, t_y)
    } else {
        let ch = cover_side(s, w, h).min(side).round();
        let rest = classic_rest(s, (h - safe_t - safe_b).max(320.0));
        let total_h = ch + rest;
        let min_top = safe_t + if kit::is_mobile() { 22.0 } else { TITLE_H * 0.65 };
        let bias = if kit::is_mobile() { 0.30 } else { 0.50 };
        let t_y = (safe_t + ((h - safe_t - safe_b - total_h) * bias)).max(min_top).round();
        (ch, t_y)
    };
    let full_title = t.full_title();
    let seed = seed_of(&t.id);

    let come = come.clamp(0.0, 1.0);
    let mobile = kit::is_mobile();
    let curtain = if mobile { 1.0 } else { ease_out(come) };
    let show_controls = mobile || front || come > 0.12;
    let (c_body, p_anim) = if settled || mobile {
        (1.0, 1.0)
    } else if front {
        (smooth((come - 0.16) / 0.58), smooth((come - 0.18) / 0.64))
    } else {
        (smooth((come - 0.34) / 0.58), smooth((come - 0.32) / 0.60))
    };

    let mut root = el().key("np").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    if mobile && !settled && come < 0.999 {
        let sheet_r = (28.0 * (1.0 - come)).round();
        let corners = [sheet_r, sheet_r, 0.0, 0.0];
        root = root.offset(0.0, ((1.0 - come) * h).round()).corners(corners).continuous_corners().clip_corners(corners).shadow(0.0, -10.0, th::rgba(0x000000, 0.42 * come));
    }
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
            let (focus_x, focus_y) = if mobile { (0.5, 0.36) } else { ((x + side * 0.5) / w.max(1.0), (top + cover_h * 0.5) / h.max(1.0)) };
            let stage = el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fx(fx::STAGE).fx_data([
                curtain,
                17.3 + 100.0 * side.round(),
                focus_x,
                focus_y,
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
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(curtain).pixels_fit(&stage_px, rune::SurfaceFit::Fill));
    } else {
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::bg().alpha(curtain)));
    }
    // Keep a live backdrop snapshot only when frosted glass controls sit over the stage
    // (desktop source badge / close button, or optional floating Card style).
    if fx::glass_enabled() && curtain > 0.01 {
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
    let stage_ctx = StageCtx {
        s,
        t,
        full_title,
        lang,
        light,
        tab,
        mobile,
        tight_h,
        tight_w,
        h,
        x,
        side,
        cover_h,
        top,
        safe_t,
        safe_b,
        seed,
        come,
        c_body,
        front,
        settled,
        slide,
        repeat_icon,
        vol_icon,
    };
    let left_col = if !card_style { classic_stage(stage_ctx) } else { card_stage(stage_ctx) };
    let mobile_panel = kit::is_mobile() && panel;
    if kit::is_mobile() && front && !mobile_panel {
        root = root.on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
            if s.scrubbing || s.vol_dragging {
                return;
            }
            match d.phase {
                Phase::Down => {
                    d.data = 0.0;
                }
                Phase::Move => {
                    if d.data == 0.0 && d.dy > 8.0 && d.dy > d.dx.abs() {
                        d.data = 2.0;
                        s.np_dragging = true;
                    }
                    if d.data == 2.0 || s.np_dragging {
                        s.np_dragging = true;
                        let h_drag = (h * 0.72).max(340.0);
                        s.np.t = (1.0 - d.dy / h_drag).clamp(0.0, 1.0);
                        s.np.v = 0.0;
                    }
                }
                Phase::Up => {
                    let vy = d.velocity()[1];
                    if d.data == 2.0 || s.np_dragging {
                        let h_drag = (h * 0.72).max(340.0);
                        s.np_dragging = false;
                        s.np.v = (-vy / h_drag).clamp(-6.0, 6.0);
                        if !d.cancelled() && (s.np.t < 0.82 || vy > 260.0) {
                            s.set_np(false);
                        } else {
                            s.set_np(true);
                        }
                    }
                }
            }
        });
    }
    if !mobile_panel {
        root = root.child(left_col);
        if mobile && !card_style {
            let util_h = MOBILE_UTIL_H + safe_b;
            let tab_style = TextStyle::new(14.5, 620.0).family(th::SANS).tracking(-0.15).lh(19.0);
            let q_len = s.player.queue.len();
            let mut q_tab = row()
                .key("np-arch-queue")
                .role("button")
                .label(S::Queue.get(lang))
                .grow(1.0)
                .h(MOBILE_UTIL_H)
                .gap(7.0)
                .center()
                .cursor(Cursor::Pointer)
                .hov(th::veil(0.06))
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.set_np_tab(NpTab::Queue);
                    if !s.player.queue.is_empty() {
                        let cur = s.player.index.unwrap_or(0);
                        tx.scroll_to_y("np-queue", queue_offset(cur));
                        s.queue_placed = Some(cur);
                    }
                })
                .child(label(S::Queue.get(lang).to_owned(), tab_style, th::text().alpha(0.92 * c_body)));
            if q_len > 0 {
                q_tab = q_tab.child(row().h(20.0).px(7.0).radius(10.0).center().fill(th::veil(if light { 0.09 } else { 0.13 })).child(label(
                    q_len.to_string(),
                    TextStyle::new(11.5, 580.0).family(th::SANS).lh(14.0).features("'tnum' 1"),
                    th::text2().alpha(0.92 * c_body),
                )));
            }

            let lyrics_missing = s.lyrics_missing();
            let mut l_tab = row()
                .key("np-arch-lyrics")
                .role("button")
                .label(if lyrics_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) })
                .grow(1.0)
                .h(MOBILE_UTIL_H)
                .center()
                .child(label(S::Lyrics.get(lang).to_owned(), tab_style, if lyrics_missing { th::fade(th::text3(), 0.45 * c_body) } else { th::text().alpha(0.92 * c_body) }));
            if !lyrics_missing {
                l_tab = l_tab.cursor(Cursor::Pointer).hov(th::veil(0.06)).on_press(|s: &mut State| {
                    s.set_np_tab(NpTab::Lyrics);
                });
            }

            let arch_r = [24.0, 24.0, 0.0, 0.0];
            let arch_bg = th::veil((if light { 0.07 } else { 0.11 }) * c_body);
            let util_bar = col()
                .key("np-mobile-arch")
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(util_h)
                .pb(safe_b)
                .corners(arch_r)
                .continuous_corners()
                .clip_corners(arch_r)
                .fill(arch_bg)
                .items_center()
                .transition(Transition::none())
                .child(row().key("np-mobile-util").w_full().h(MOBILE_UTIL_H).items_center().child(q_tab).child(l_tab));
            root = root.child(util_bar);
        }
    }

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
        if mobile_panel {
            let hdr_y = safe_t + 6.0;
            let hdr_w = (w - 32.0).max(240.0);
            let hdr_x = ((w - hdr_w) * 0.5).round();
            let back_btn = row()
                .key("np-panel-back")
                .role("button")
                .label(S::BackToPlayer.get(lang))
                .help(S::BackToPlayer.get(lang))
                .w(36.0)
                .h(36.0)
                .radius(18.0)
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::veil(if light { 0.08 } else { 0.12 }))
                .hov(th::glass_hover())
                .glow_press(18.0)
                .on_press(|s: &mut State| s.set_np_tab(NpTab::Closed))
                .child(icon(&ui_icons::CHEVRON_DOWN, 19.5).color(th::text().alpha(0.92)));
            let seg_style = TextStyle::new(13.0, 620.0).family(th::SANS).tracking(-0.1).lh(16.0);
            let q_on = tab == NpTab::Queue;
            let l_on = tab == NpTab::Lyrics;
            let l_missing = s.lyrics_missing();
            let q_seg = row()
                .key("np-seg-queue")
                .role("button")
                .label(S::Queue.get(lang))
                .checked(q_on)
                .h(30.0)
                .px(14.0)
                .radius(15.0)
                .center()
                .cursor(Cursor::Pointer)
                .fill(if q_on { th::veil(if light { 0.14 } else { 0.18 }) } else { th::rgba(0, 0.0) })
                .hov(th::glass_hover())
                .glow_press(15.0)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.set_np_tab(NpTab::Queue);
                    if !s.player.queue.is_empty() {
                        let cur = s.player.index.unwrap_or(0);
                        tx.scroll_to_y("np-queue", queue_offset(cur));
                        s.queue_placed = Some(cur);
                    }
                })
                .child(label(S::Queue.get(lang), seg_style, if q_on { th::text() } else { th::text2() }));
            let mut l_seg = row()
                .key("np-seg-lyrics")
                .role("button")
                .label(if l_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) })
                .checked(l_on)
                .h(30.0)
                .px(14.0)
                .radius(15.0)
                .center()
                .fill(if l_on { th::veil(if light { 0.14 } else { 0.18 }) } else { th::rgba(0, 0.0) })
                .child(label(
                    S::Lyrics.get(lang),
                    seg_style,
                    if l_missing {
                        th::fade(th::text3(), 0.45)
                    } else if l_on {
                        th::text()
                    } else {
                        th::text2()
                    },
                ));
            if !l_missing {
                l_seg = l_seg.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(15.0).on_press(|s: &mut State| {
                    s.set_np_tab(NpTab::Lyrics);
                });
            }
            let seg_pill = row()
                .key("np-panel-seg")
                .h(36.0)
                .px(3.0)
                .py(3.0)
                .gap(2.0)
                .radius(18.0)
                .items_center()
                .fill(th::veil(if light { 0.08 } else { 0.12 }))
                .border(1.0, th::veil(if light { 0.08 } else { 0.12 }))
                .child(q_seg)
                .child(l_seg);
            let share_slot = if let Some(track) = s.current() {
                let track_link = match track.albums.first() {
                    Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, track.id),
                    None => format!("https://music.yandex.ru/track/{}", track.id),
                };
                let share_title = format!("{} — {}", track.artists_line(), track.full_title());
                row()
                    .key("np-panel-share")
                    .role("button")
                    .label(S::Share.get(lang))
                    .help(S::Share.get(lang))
                    .w(36.0)
                    .h(36.0)
                    .radius(18.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .fill(th::veil(if light { 0.08 } else { 0.12 }))
                    .hov(th::glass_hover())
                    .glow_press(18.0)
                    .on_press(move |_s: &mut State, tx: &mut Tx| {
                        State::share_link(tx, share_title.clone(), track_link.clone(), "np-panel-share");
                    })
                    .child(icon(&ui_icons::SHARE, 18.5).color(th::text().alpha(0.92)))
            } else {
                el().w(36.0).h(36.0)
            };
            let panel_hdr = row()
                .key("np-mobile-panel-hdr")
                .absolute(hdr_x, hdr_y)
                .w(hdr_w)
                .h(40.0)
                .items_center()
                .justify_between()
                .transition(Transition::none())
                .child(back_btn)
                .child(seg_pill)
                .child(share_slot);
            root = root.child(panel_hdr);
            if fx::glass_enabled() {
                root = root.child(kit::snapshot().key("np-mobile-bar-snap"));
            }
            root = root.child(dock::mobile_bar_in_np(s, w, safe_b + 12.0));
        }
    }
    root
}
