use rune::{Align, Cursor, El, TextStyle, Transition, Tx, col, el, row};

use super::icons as np_icons;
use super::layout::{FOCUS_BAR_H, StageCtx, bar_accent, smooth, standard_pill_btn};
use crate::app::{NpTab, State};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;
use crate::ui::dock;
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, TITLE_H, label};

pub(super) fn focus_stage(ctx: StageCtx<'_>) -> (Option<El>, El) {
    let StageCtx { s, t, full_title, lang, light, tab, tight_h, w, h, side, cover_h, safe_t, safe_b, seed, c_body, front, settled, slide, repeat_icon, vol_icon, .. } = ctx;
    let panel_open = tab != NpTab::Closed;

    let hero_col = if !panel_open {
        let cover_r = (cover_h * 0.062).clamp(18.0, 26.0).round();
        let cov_scale = s.cover_scale.t.clamp(0.86, 1.04);
        let cover_slot = if front {
            let mut cov = kit::playing_cover_lg(s, t, cover_h, cover_h, [cover_r; 4], "np-cover-mark", settled, false).key("np-cover").shadow(
                0.0,
                26.0,
                th::rgba(0x000000, if light { 0.16 } else { 0.48 } * c_body),
            );
            if let Some(tpl) = t.cover_template().map(str::to_owned) {
                let title = full_title.clone();
                let sub = t.artists_line();
                cov = cov.cursor(Cursor::Pointer).on_press(move |s: &mut State| {
                    s.open_lightbox_one(tpl.clone(), title.clone(), sub.clone(), "np-cover", cover_r);
                });
            }
            if (cov_scale - 1.0).abs() > 0.001 {
                cov = cov.scale(cov_scale);
            }
            if settled { cov.animated_changes().motion(slide) } else { cov.matched("np-cover").matched_in_place().matched_motion(th::FLIGHT) }
        } else {
            el().key("np-cover-gap").w(cover_h).h(cover_h)
        };
        let stage_top = safe_t + TITLE_H + 14.0;
        let stage_bot = safe_b + FOCUS_BAR_H + 24.0;
        let stage_h = (h - stage_top - stage_bot).max(cover_h);
        let hero_x = ((w - side) * 0.5).round();
        let hero_tr = if settled && !s.settings.reduce_motion {
            let enter = Transition::opacity().combined(Transition::scale(0.95)).combined(Transition::offset(0.0, 12.0));
            let exit = Transition::opacity().combined(Transition::scale(0.95)).combined(Transition::offset(0.0, -10.0));
            Transition::asymmetric(enter, exit).springs(rune::SpringPair::new(rune::Spring::new(0.30, 0.0), rune::Spring::new(0.20, 0.0)))
        } else {
            Transition::none()
        };
        Some(
            col()
                .key("np-left")
                .absolute(hero_x, stage_top)
                .w(side)
                .h(stage_h)
                .center()
                .transition(hero_tr)
                .animated_changes()
                .motion(slide)
                .child(row().key("np-cover-place").w(cover_h).h(cover_h).center().animated_changes().motion(slide).child(cover_slot)),
        )
    } else {
        None
    };

    let bar_w = (w - 48.0).clamp(480.0, 940.0).round();
    let bar_pad_x = 20.0;
    let inner_w = (bar_w - 2.0 * bar_pad_x).max(360.0);
    let time_w = 42.0;
    let seek_w = (inner_w - 2.0 * time_w - 18.0).max(160.0);
    let time_style = TextStyle::new(11.5, 500.0).family(th::SANS).tracking(0.15).lh(15.0).features("'tnum' 1");

    let seek_strip = row()
        .key("np-focus-seek")
        .w(inner_w)
        .h(22.0)
        .gap(9.0)
        .items_center()
        .instant_changes()
        .child(label("0:00", time_style, th::text3()).live_text(&s.lives.clock).w(time_w))
        .child(row().w(seek_w).h(20.0).child(dock::seek_bars_tinted(s, "seek", seed, seek_w, 20.0, false, 1.0, Some(bar_accent(s)))))
        .child(label("-0:00", time_style, th::text3()).live_text(&s.lives.remaining).w(time_w).align(Align::End));

    let show_modes = bar_w >= 640.0;
    let play_btn = if tight_h { 40.0 } else { 44.0 };
    let play_glyph = if tight_h { 26.0 } else { 29.0 };
    let skip_btn = 36.0;
    let skip_glyph = 22.0;
    let small_btn = 32.0;
    let small_glyph = 18.0;
    let center_w = if show_modes { 212.0 } else { 132.0 };
    let side_w = ((inner_w - center_w - 32.0) * 0.5).max(120.0).floor();

    let thumb_p = s.focus_thumb.t.clamp(0.0, 1.0);
    const THUMB_SZ: f32 = 36.0;
    const THUMB_GAP: f32 = 10.0;
    const THUMB_SHIFT: f32 = THUMB_SZ + THUMB_GAP;
    let thumb_y = ((play_btn - THUMB_SZ) * 0.5).round();
    let thumb_slot = (thumb_p > 0.005).then(|| {
        let vis = smooth((thumb_p - 0.04) / 0.86);
        let sc = 0.74 + 0.26 * thumb_p;
        let dx = (thumb_p - 1.0) * 14.0;
        let mut btn = row()
            .key("np-focus-thumb")
            .role("button")
            .label(S::BackToPlayer.get(lang))
            .help(S::BackToPlayer.get(lang))
            .absolute(0.0, thumb_y)
            .w(THUMB_SZ)
            .h(THUMB_SZ)
            .radius(9.0)
            .continuous_corners()
            .cursor(Cursor::Pointer)
            .glow_press(9.0)
            .transition(Transition::none())
            .offset(dx, 0.0)
            .scale(sc)
            .opacity(vis)
            .child(kit::playing_cover(s, t, THUMB_SZ, 9.0, "np-focus-thumb-mark"));
        if panel_open {
            btn = btn.on_press(|s: &mut State| {
                crate::haptic::tick();
                s.set_np_tab(NpTab::Closed);
            });
        }
        btn
    });
    let actions_w = 2.0 * small_btn + 2.0;
    // Keep text width fixed whether the cover thumbnail is shown or hidden so toggling
    // Lyrics/Queue never snaps text width or retriggers marquee while gliding sideways.
    let max_text_w = (side_w - (THUMB_SHIFT + 10.0 + actions_w) - 12.0).max(60.0).floor();
    let title_style = TextStyle::new(15.0, 640.0).family(th::SANS).tracking(-0.2).lh(19.0);
    let artist_style = TextStyle::new(12.5, 450.0).family(th::SANS).lh(16.0);
    let artist_str = t.artists_line();
    let natural_w = kit::measure_w(&full_title, title_style).max(kit::measure_w(&artist_str, artist_style)).ceil() + 2.0;
    let info_text_w = natural_w.min(max_text_w).max(40.0);
    let info_text = col()
        .w(info_text_w)
        .min_w(0.0)
        .gap(1.5)
        .clip_rounded(0.0)
        .child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", title_style, info_text_w)))
        .child(kit::roll("np-artist", &artist_str, kit::artist_line_width(s, t, artist_style, false, "np-art", info_text_w)));
    let info_actions = row().gap(2.0).items_center().child(kit::np_like_button(s, t, small_btn, small_glyph)).child(
        kit::quiet_btn("np-more", &ui_icons::MORE_VERT, small_glyph, small_btn, th::text3(), S::More.get(lang))
            .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
    );
    let info_meta = row()
        .key("np-focus-meta")
        .absolute(0.0, 0.0)
        .offset(thumb_p * THUMB_SHIFT, 0.0)
        .h(play_btn)
        .gap(10.0)
        .items_center()
        .transition(Transition::none())
        .child(info_text)
        .child(info_actions);
    let left_zone = el().key("np-info").w(side_w).h(play_btn).transition(Transition::none()).children(thumb_slot).child(info_meta);

    let core_transport = row()
        .items_center()
        .gap(10.0)
        .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
        .child(kit::np_play_btn_quiet(s, play_btn, play_glyph))
        .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text()));
    let transport = if show_modes {
        row()
            .w(center_w)
            .h(play_btn)
            .items_center()
            .justify_between()
            .child(kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, small_glyph, small_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
            .child(core_transport)
            .child(
                kit::quiet_toggle("np-repeat", repeat_icon, small_glyph, small_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()),
            )
    } else {
        row().w(center_w).h(play_btn).center().child(core_transport)
    };

    let l_missing = s.lyrics_missing();
    let mut lyrics_btn = standard_pill_btn(
        "np-lyrics-btn",
        &np_icons::LYRICS,
        small_glyph,
        36.0,
        small_btn,
        tab == NpTab::Lyrics,
        l_missing,
        if l_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) },
    );
    if !l_missing {
        lyrics_btn = lyrics_btn.on_press(|s: &mut State| {
            let next = if s.np_panel() == NpTab::Lyrics { NpTab::Closed } else { NpTab::Lyrics };
            s.set_np_tab(next);
        });
    }
    let queue_btn = standard_pill_btn("np-queue-btn", &np_icons::QUEUE, small_glyph, 36.0, small_btn, tab == NpTab::Queue, false, S::Queue.get(lang)).on_press(|s: &mut State| {
        let next = if s.np_panel() == NpTab::Queue { NpTab::Closed } else { NpTab::Queue };
        s.set_np_tab(next);
        if next == NpTab::Queue {
            s.queue_placed = None;
            crate::app::clear_scroll("np-queue");
        }
    });

    let inline_vol = s.settings.volume_style == crate::store::VolumeStyle::Inline && side_w >= 196.0;
    let vol_w = (side_w - 2.0 * 36.0 - small_btn - 24.0).clamp(64.0, 108.0);
    let vol_btn = if inline_vol {
        kit::quiet_btn("np-mute", vol_icon, small_glyph, small_btn, th::text2(), S::Mute.get(lang)).on_wheel(dock::volume_wheel).on_press(State::toggle_mute)
    } else {
        let vol_open = s.vol_open;
        kit::quiet_toggle("np-vol-btn", vol_icon, small_glyph, small_btn, vol_open, S::Volume.get(lang))
            .on_wheel(dock::volume_wheel)
            .on_hover_change(|s: &mut State, over: bool, _tx: &mut Tx| {
                s.vol_button_hover = over;
                if over {
                    s.vol_open = true;
                    s.vol_close_at = None;
                } else {
                    s.vol_close_at = Some(s.now + 0.28);
                }
            })
            .on_press(State::toggle_mute)
    };
    let mut right_zone = row().w(side_w).gap(6.0).justify_end().items_center().child(vol_btn);
    if inline_vol {
        right_zone = right_zone.child(row().mr(6.0).items_center().child(dock::volume_slider(s, "np-vol", vol_w)));
    }
    right_zone = right_zone.child(lyrics_btn).child(queue_btn);

    let ctl_row = row().w(inner_w).h(play_btn).gap(16.0).items_center().justify_between().child(left_zone).child(transport).child(right_zone);

    let (sh_y, sh_blur, sh_col) = th::surface_shadow(2, c_body);
    let use_glass = crate::fx::glass_enabled();
    let tint_layer = crate::ui::blobs::cover_tint(s.palette.wave, light, (if light { 0.03 } else { 0.08 }) * c_body)
        .map(|tint| el().key("np-focus-tint").absolute(0.0, 0.0).w_full().h_full().radius(22.0).continuous_corners().fill(tint).transition(Transition::none()));
    let mut bg = el().key("np-focus-bg").absolute(0.0, 0.0).w_full().h_full().radius(22.0).continuous_corners().clip_rounded(22.0).transition(Transition::none());
    bg = if use_glass {
        let glass_bg = if light { th::rgba(0xf7f7fa, 0.26 * c_body) } else { th::rgba(0x0d0e13, 0.30 * c_body) };
        bg.fill(glass_bg).border(1.0, th::sheet_border(c_body)).child(kit::glass_alpha(crate::fx::Glass::Dock, 22.0, c_body))
    } else {
        bg.fill(th::surface_bg(2, 0.94 * c_body))
    };
    let bar = el()
        .key("np-focus-bar")
        .w(bar_w)
        .h(FOCUS_BAR_H)
        .radius(22.0)
        .continuous_corners()
        .shadow(sh_y, sh_blur, sh_col)
        .transition(Transition::none())
        .child(bg.children(tint_layer))
        .child(col().w_full().h_full().px(bar_pad_x).py(12.0).gap(6.0).items_center().justify_center().child(seek_strip).child(ctl_row));

    let bar_tr = if settled && !s.settings.reduce_motion {
        Transition::opacity().combined(Transition::offset(0.0, 14.0)).springs(rune::SpringPair::new(rune::Spring::new(0.26, 0.0), rune::Spring::new(0.18, 0.0)))
    } else {
        Transition::none()
    };
    let mut bar_wrap = row().key("np-focus-bar-wrap").pin(Some(0.0), None, Some(0.0), Some(safe_b + 16.0)).justify_center().transition(bar_tr).child(bar);
    if c_body < 0.999 {
        bar_wrap = bar_wrap.offset(0.0, (1.0 - c_body) * 20.0).opacity(c_body);
    }

    (hero_col, bar_wrap)
}
