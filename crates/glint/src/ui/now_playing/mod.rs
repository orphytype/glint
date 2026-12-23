mod classic;
mod count_in;
use count_in as count;
mod focus;
pub(crate) mod icons;
mod layout;
mod lyrics;
mod queue;
mod settings_drop;

use crate::fx;
use rune::{Cursor, Drag, El, Phase, TextStyle, Transition, Tx, el, icon, row};

use self::classic::classic_stage;
use self::focus::focus_stage;
use self::icons as np_icons;
use self::layout::{FOCUS_BAR_RESERVE, MOBILE_DOCK_GAP, MOBILE_DOCK_H, QUEUE_MAX, StageCtx, active_layout, dock_cell_btn, ease_out, notice, smooth, trigger_wave_action};
use super::dock;
use super::icons as ui_icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use crate::app::{NpTab, Popover, Source, State};
use crate::i18n::S;
use crate::store::{PlayerLayout, Repeat};
use crate::theme as th;

pub use count::{count_start, counting};
pub use layout::{columns, cover_side, seed_of};
pub use lyrics::{wiping, wiping_key};
pub use queue::queue_offset;
pub use settings_drop::{droplet_menu, look_button, source_header_pill};

pub fn page(s: &State, w: f32, h: f32, come: f32, front: bool, settled: bool) -> El {
    let Some(t) = s.current() else { return el() };
    let p = s.pal();
    let lang = s.lang;
    let light = th::light();
    let tab = s.np_panel();
    let panel = tab != NpTab::Closed;

    let mode = active_layout(s);
    let (x, side, panel_x, panel_w) = columns(s, w, h, panel);
    let tight_h = h < 660.0;
    let safe_t = kit::safe_top();
    let safe_b = kit::safe_bottom();
    let cover_h = cover_side(s, w, h).min(side).round();
    let full_title = t.full_title();
    let seed = seed_of(&t.id);

    let come = come.clamp(0.0, 1.0);
    let mobile = kit::is_mobile();
    let curtain = if mobile { 1.0 } else { ease_out((come / 0.90).min(1.0)) };
    let show_controls = mobile || front || come > 0.55;
    let (c_body, p_anim) = if settled || mobile {
        (1.0, 1.0)
    } else if front {
        (smooth((come - 0.16) / 0.54), smooth((come - 0.22) / 0.58))
    } else {
        (smooth((come - 0.55) / 0.45), 0.0)
    };

    let mut root = el().key("np").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    if mobile && !settled && come < 0.999 {
        let sheet_r = (28.0 * (1.0 - come)).round();
        let corners = [sheet_r, sheet_r, 0.0, 0.0];
        root = root.offset(0.0, ((1.0 - come) * h).round()).corners(corners).continuous_corners().clip_corners(corners).shadow(0.0, -10.0, th::rgba(0x000000, 0.42 * come));
    }
    let stage_px = State::cover_key_px(t.cover_template(), crate::art::COVER_LG)
        .and_then(|k| s.art.soft_stage(&k, th::canvas(), light))
        .or_else(|| State::cover_key_px(t.cover_template(), crate::art::COVER_CARD).and_then(|k| s.art.soft_stage(&k, th::canvas(), light)));
    if let Some(stage_px) = stage_px {
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(curtain).pixels_fit(&stage_px, rune::SurfaceFit::Fill));
    } else {
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::bg().alpha(curtain)));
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
        full_title: full_title.clone(),
        lang,
        light,
        tab,
        mobile,
        tight_h,
        w,
        h,
        x,
        side,
        cover_h,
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
    let left_col = match mode {
        PlayerLayout::Standard => classic_stage(stage_ctx),
        PlayerLayout::Focus => focus_stage(stage_ctx),
    };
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
        if mobile {
            let dock_w = cover_h.max(248.0).min(side);
            let util_glyph = 19.5;
            let q_open = s.popover_open && matches!(&s.popover, Some(Popover::Quality { anchor }) if anchor == "np-quality");
            let quality_cell = dock_cell_btn("np-quality", np_icons::quality_icon(s.settings.quality), util_glyph, q_open, false, S::Quality.get(lang))
                .on_press(|s: &mut State| s.open_popover(Popover::Quality { anchor: "np-quality".into() }));

            let wave_active = matches!(s.player.source, Source::Wave { .. }) || (s.popover_open && matches!(s.popover, Some(Popover::Waves { .. })));
            let wave_track = t.clone();
            let wave_title = full_title;
            let wave_cell = dock_cell_btn("np-wave-btn", &ui_icons::SPARKLE, util_glyph, wave_active, false, S::WaveByTrack.get(lang))
                .on_press(move |s: &mut State| trigger_wave_action(s, &wave_track, &wave_title, "np-wave-btn"));

            let l_missing = s.lyrics_missing();
            let mut lyrics_cell = dock_cell_btn(
                "np-lyrics-btn",
                &np_icons::LYRICS,
                util_glyph,
                tab == NpTab::Lyrics,
                l_missing,
                if l_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) },
            );
            if !l_missing {
                lyrics_cell = lyrics_cell.on_press(|s: &mut State| {
                    s.set_np_tab(NpTab::Lyrics);
                });
            }
            let queue_cell = dock_cell_btn("np-queue-btn", &np_icons::QUEUE, util_glyph, tab == NpTab::Queue, false, S::Queue.get(lang)).on_press(|s: &mut State, tx: &mut Tx| {
                s.set_np_tab(NpTab::Queue);
                if !s.player.queue.is_empty() {
                    let cur = s.player.index.unwrap_or(0);
                    tx.scroll_to_y("np-queue", queue_offset(cur));
                    s.queue_placed = Some(cur);
                }
            });

            let mut dock_pill = row()
                .key("np-mobile-arch")
                .w(dock_w)
                .h(MOBILE_DOCK_H)
                .px(3.0)
                .py(3.0)
                .gap(3.0)
                .radius(14.0)
                .continuous_corners()
                .fill(th::veil((if light { 0.065 } else { 0.085 }) * c_body))
                .items_center()
                .transition(Transition::none())
                .child(quality_cell)
                .child(wave_cell)
                .child(lyrics_cell)
                .child(queue_cell);
            if c_body < 0.999 {
                dock_pill = dock_pill.opacity(c_body);
            }
            let dock_wrap =
                row().key("np-mobile-dock-wrap").pin(Some(0.0), None, Some(0.0), Some(safe_b + MOBILE_DOCK_GAP)).justify_center().transition(Transition::none()).child(dock_pill);
            root = root.child(dock_wrap);
        }
    }

    let (pane_x, pane_w) = if !mobile && mode == PlayerLayout::Focus {
        let cap = if tab == NpTab::Lyrics { 760.0 } else { 720.0 };
        let pw = (w - 96.0).clamp(320.0, cap).round();
        (((w - pw) * 0.5).round(), pw)
    } else if !mobile && tab == NpTab::Lyrics {
        let right_edge = (w - x).max(panel_x + 200.0);
        (panel_x, (right_edge - panel_x).max(200.0))
    } else if !mobile && tab == NpTab::Queue {
        let right_edge = (w - x).max(panel_x + 240.0);
        let qw = (right_edge - panel_x).clamp(240.0, QUEUE_MAX);
        (panel_x, qw)
    } else {
        (panel_x, panel_w.min(QUEUE_MAX))
    };
    let pane_h = if mobile {
        h
    } else {
        match mode {
            PlayerLayout::Focus => (h - safe_b - FOCUS_BAR_RESERVE).max(240.0),
            PlayerLayout::Standard => h,
        }
    };
    let body = if front && p_anim > 0.02 {
        match tab {
            NpTab::Closed => None,
            NpTab::Lyrics => Some(lyrics::lyrics_view(s, &p, 0.0, pane_w, pane_h, mode == PlayerLayout::Focus)),
            NpTab::Queue => Some(queue::queue_view(s, &p, 0.0, pane_w, pane_h)),
        }
    } else {
        None
    };
    if let Some(body) = body {
        let switching = s.np_tab_prev != NpTab::Closed && s.np_tab_prev != tab;
        let springs = rune::SpringPair { enter: rune::Spring::new(if switching { 0.24 } else { 0.26 }, 0.0), exit: rune::Spring::new(0.16, 0.0) };
        let enter = if switching { Transition::scale(0.99).combined(Transition::offset(0.0, 8.0)) } else { Transition::opacity().combined(Transition::offset(12.0, 0.0)) };
        let exit = Transition::opacity();
        let mut pane = el()
            .key(format!("np-body-{tab:?}"))
            .absolute(pane_x, 0.0)
            .w(pane_w)
            .h(pane_h)
            .offset((1.0 - p_anim) * if front { 12.0 } else { 8.0 }, 0.0)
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
            let seg_pill =
                row().key("np-panel-seg").h(36.0).px(3.0).py(3.0).gap(2.0).radius(18.0).items_center().fill(th::veil(if light { 0.08 } else { 0.12 })).child(q_seg).child(l_seg);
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
