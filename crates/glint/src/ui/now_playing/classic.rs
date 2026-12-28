use rune::{Align, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::icons as np_icons;
use super::layout::{MOBILE_DOCK_GAP, MOBILE_DOCK_H, StageCtx, bar_accent, dock_cell_btn, ease_out, mobile_cover_step, smooth, trigger_wave_action};
use crate::app::{NpTab, Popover, Source, State};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;
use crate::ui::dock;
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};

pub(super) fn classic_stage(ctx: StageCtx<'_>) -> El {
    let StageCtx { s, t, full_title, lang, light, tab, mobile, tight_h, w, h, x, side, cover_h, safe_t, safe_b, seed, come, c_body, front, settled, slide, repeat_icon, vol_icon } =
        ctx;

    let ctl = if mobile { (w - 36.0).clamp(256.0, side).round() } else { cover_h.max(248.0).min(side) };
    let cover_r = (cover_h * 0.062).clamp(18.0, 24.0).round();
    let opening_anim = mobile && !settled && !s.np_dragging && come < 0.999;
    let open_scale = if opening_anim { 0.90 + 0.10 * ease_out(come) } else { 1.0 };
    let cov_scale = s.cover_scale.t.clamp(0.86, 1.04) * open_scale;
    let cov_swipe_x = if mobile { s.np_swipe.t } else { 0.0 };
    let accent = bar_accent(s);

    let cover_slot = if front || mobile {
        let mut cov = kit::playing_cover_lg(s, t, cover_h, cover_h, [cover_r; 4], "np-cover-mark", settled, false).key("np-cover").shadow(
            0.0,
            24.0,
            th::rgba(0x000000, if light { 0.15 } else { 0.46 } * c_body),
        );
        if !mobile && let Some(tpl) = t.cover_template().map(str::to_owned) {
            let title = full_title.clone();
            let sub = t.artists_line();
            cov = cov.cursor(Cursor::Pointer).on_press(move |s: &mut State| {
                s.open_lightbox_one(tpl.clone(), title.clone(), sub.clone(), "np-cover", cover_r);
            });
        }
        if !mobile && (cov_scale - 1.0).abs() > 0.001 {
            cov = cov.scale(cov_scale);
        }
        if mobile {
            cov
        } else if settled {
            cov.animated_changes().motion(slide)
        } else {
            cov.matched("np-cover").matched_in_place().matched_motion(th::FLIGHT)
        }
    } else {
        el().key("np-cover-gap").w(cover_h).h(cover_h)
    };

    let info = {
        let small_btn = if mobile { 38.0 } else { 34.0 };
        let small_glyph = if mobile { 20.0 } else { 18.5 };
        let title_style = TextStyle::new(if mobile { 22.0 } else { 20.5 }, if mobile { 760.0 } else { 720.0 }).family(th::SANS).tracking(-0.4).lh(26.0);
        let artist_style = TextStyle::new(if mobile { 15.0 } else { 14.5 }, 500.0).family(th::SANS).lh(19.5);
        let mine = if mobile {
            kit::quiet_btn("np-more", &ui_icons::MORE, small_glyph, small_btn, th::text().alpha(0.76), S::More.get(lang))
                .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into())))
        } else {
            row().gap(2.0).items_center().child(kit::np_like_button(s, t, small_btn, small_glyph)).child(
                kit::quiet_btn("np-more", &ui_icons::MORE_VERT, small_glyph, small_btn, th::text3(), S::More.get(lang))
                    .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
            )
        };
        let actions_w = if mobile { small_btn } else { 2.0 * small_btn + 2.0 };
        let text_w = (ctl - actions_w - 10.0).max(110.0);
        let source_pill = (mobile && s.playing_from.is_some()).then(|| {
            let from = s.playing_from.as_ref().expect("checked");
            let src_text = from.line_for_track(lang, Some(t));
            let glyph = kit::source_glyph(from, th::text().alpha(0.78), 12.5);
            let mut pill = row()
                .key("np-mobile-src")
                .h(24.0)
                .max_w((ctl - 16.0).max(120.0))
                .px(9.0)
                .gap(5.5)
                .radius(12.0)
                .continuous_corners()
                .items_center()
                .fill(th::veil(if light { 0.08 } else { 0.12 }))
                .child(glyph)
                .child(label(src_text.clone(), TextStyle::new(11.5, 600.0).family(th::SANS).lh(14.5), th::text().alpha(0.88)).truncate().min_w(0.0));
            if let Some(target) = from.page.clone().or_else(|| from.wave.then(|| s.wave_source_page()).flatten())
                && front
            {
                pill = pill.role("link").label(src_text).cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(12.0).on_press(move |s: &mut State| {
                    s.set_np(false);
                    s.go(target.clone());
                });
            }
            row().w(ctl).pb(6.0).child(pill)
        });
        let head = row()
            .w(ctl)
            .h(if mobile { 36.0 } else { 32.0 })
            .gap(10.0)
            .items_center()
            .child(col().grow(1.0).min_w(0.0).child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", title_style, text_w))))
            .child(mine);
        let artist = kit::artist_line_width(s, t, artist_style, true, "np-art", ctl);
        col().key("np-info").w(ctl).gap(2.5).children(source_pill).child(head).child(kit::roll("np-artist", &t.artists_line(), artist))
    };

    let seek_h = if tight_h && !mobile { 22.0 } else { 24.0 };
    let seek_bar = row()
        .w(ctl)
        .mt(if mobile {
            16.0
        } else if tight_h {
            10.0
        } else {
            14.0
        })
        .instant_changes()
        .child(dock::seek_bars_tinted(s, "seek", seed, ctl, seek_h, false, 1.0, Some(accent)));

    let time_style = TextStyle::new(11.5, 520.0).family(th::SANS).tracking(0.15).lh(15.0).features("'tnum' 1");
    let times = row()
        .w(ctl)
        .h(16.0)
        .mt(if tight_h && !mobile { 3.0 } else { 4.0 })
        .items_center()
        .child(label("0:00", time_style, th::text3()).live_text(&s.lives.clock).w(52.0))
        .child(row().grow(1.0).h_full())
        .child(label("-0:00", time_style, th::text3()).live_text(&s.lives.remaining).w(52.0).align(Align::End));

    let play_btn = if mobile {
        64.0
    } else if tight_h {
        46.0
    } else {
        54.0
    };
    let play_glyph = if mobile {
        42.0
    } else if tight_h {
        29.0
    } else {
        33.0
    };
    let skip_btn = if mobile { 50.0 } else { 42.0 };
    let skip_glyph = if mobile { 30.0 } else { 24.0 };
    let side_btn = if mobile { 42.0 } else { 34.0 };
    let side_glyph = if mobile { 21.5 } else { 18.0 };

    let center_play = kit::np_play_btn_quiet(s, play_btn, play_glyph);

    let (left_action, right_action) = if mobile {
        let bad = t.clone();
        let disliked = s.is_disliked(&t.id);
        let dis_col = if disliked { th::rgb(0xef5350) } else { th::text().alpha(0.68) };
        let dislike_btn = kit::quiet_btn("np-dislike", &np_icons::DISLIKE, side_glyph, side_btn, dis_col, S::Dislike.get(lang))
            .checked(disliked)
            .on_press(move |s: &mut State| s.toggle_dislike(&bad));
        let like_btn = kit::np_like_button(s, t, side_btn, side_glyph + 0.5);
        (dislike_btn, like_btn)
    } else {
        (
            kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, side_glyph, side_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()),
            kit::quiet_toggle("np-repeat", repeat_icon, side_glyph, side_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()),
        )
    };

    let transport = row()
        .w(ctl)
        .h(play_btn)
        .mt(if mobile {
            24.0
        } else if tight_h {
            6.0
        } else {
            8.0
        })
        .items_center()
        .justify_between()
        .child(left_action)
        .child(
            row()
                .items_center()
                .gap(if mobile { ((ctl - side_btn * 2.0 - skip_btn * 2.0 - play_btn) * 0.44).clamp(12.0, 26.0) } else { 18.0 })
                .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
                .child(center_play)
                .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text())),
        )
        .child(right_action);

    let ctl_tr = if !mobile && settled && !s.settings.reduce_motion {
        Transition::opacity().combined(Transition::offset(0.0, 12.0)).springs(rune::SpringPair::new(rune::Spring::new(0.26, 0.0), rune::Spring::new(0.18, 0.0)))
    } else {
        Transition::none()
    };
    let mut controls = col()
        .key("np-controls")
        .w(ctl)
        .mt(if mobile {
            22.0
        } else if tight_h {
            14.0
        } else {
            18.0
        })
        .items_center()
        .transition(ctl_tr)
        .child(info)
        .child(seek_bar)
        .child(times)
        .child(transport);

    if !mobile {
        let vol_h = 24.0;
        let vol_btn = 22.0;
        let vol_w = (ctl - 2.0 * vol_btn - 16.0).max(110.0);
        let vol_row = row()
            .key("np-std-vol")
            .w(ctl)
            .h(vol_h)
            .mt(if tight_h { 22.0 } else { 26.0 })
            .gap(8.0)
            .items_center()
            .child(kit::quiet_btn("np-mute", vol_icon, 16.5, vol_btn, th::text3(), S::Mute.get(lang)).on_wheel(dock::volume_wheel).on_press(State::toggle_mute))
            .child(dock::volume_slider(s, "np-vol", vol_w))
            .child(
                kit::quiet_btn("np-vol-hi", &np_icons::VOLUME, 16.5, vol_btn, th::text3(), S::Volume.get(lang))
                    .on_wheel(dock::volume_wheel)
                    .on_press(|s: &mut State| s.set_volume(if s.player.volume < 0.99 { (s.player.volume + 0.15).min(1.0) } else { 1.0 })),
            );

        let util_h = if tight_h { 36.0 } else { 40.0 };
        let util_glyph = if tight_h { 17.5 } else { 18.5 };
        let q_open = s.popover_open && matches!(&s.popover, Some(Popover::Quality { anchor }) if anchor == "np-quality");
        let quality_cell = dock_cell_btn("np-quality", np_icons::quality_icon(s.settings.quality), util_glyph, q_open, false, S::Quality.get(lang))
            .on_press(|s: &mut State| s.open_popover(Popover::Quality { anchor: "np-quality".into() }));

        let wave_active = matches!(s.player.source, Source::Wave { .. }) || (s.popover_open && matches!(s.popover, Some(Popover::Waves { .. })));
        let wave_track = t.clone();
        let wave_title = full_title.clone();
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
                let next = if s.np_panel() == NpTab::Lyrics { NpTab::Closed } else { NpTab::Lyrics };
                s.set_np_tab(next);
            });
        }
        let queue_cell = dock_cell_btn("np-queue-btn", &np_icons::QUEUE, util_glyph, tab == NpTab::Queue, false, S::Queue.get(lang)).on_press(|s: &mut State| {
            let next = if s.np_panel() == NpTab::Queue { NpTab::Closed } else { NpTab::Queue };
            s.set_np_tab(next);
            if next == NpTab::Queue {
                s.queue_placed = None;
                crate::app::clear_scroll("np-queue");
            }
        });
        let util_dock = row()
            .key("np-std-util")
            .w(ctl)
            .h(util_h)
            .mt(if tight_h { 10.0 } else { 14.0 })
            .px(3.0)
            .py(3.0)
            .gap(3.0)
            .radius(14.0)
            .continuous_corners()
            .fill(th::veil(if light { 0.065 } else { 0.085 }))
            .items_center()
            .child(quality_cell)
            .child(wave_cell)
            .child(lyrics_cell)
            .child(queue_cell);

        controls = controls.child(vol_row).child(util_dock);
    }

    if opening_anim {
        let m_vis = smooth((come - 0.05) / 0.55);
        controls = controls.offset(0.0, (1.0 - ease_out(come)) * 16.0).opacity(m_vis);
    } else if c_body < 0.999 {
        controls = controls.offset(0.0, (1.0 - c_body) * if front { 20.0 } else { 14.0 }).scale(0.98 + 0.02 * c_body).opacity(c_body);
    }

    if mobile {
        // Match np-mobile-panel-hdr position and button geometry 1-to-1.
        let top_y = safe_t + 6.0;
        let hdr_w = (w - 32.0).max(240.0);
        let dock_reserve = MOBILE_DOCK_H + MOBILE_DOCK_GAP + safe_b;
        let full_h = (h - top_y - dock_reserve - 6.0).max(380.0);
        let top_icon_btn = |key: &'static str, lbl: &'static str, ic: &'static rune::Icon, ic_sz: f32| {
            row()
                .key(key)
                .role("button")
                .label(lbl)
                .help(lbl)
                .w(36.0)
                .h(36.0)
                .radius(18.0)
                .center()
                .fill(th::veil(if light { 0.08 } else { 0.12 }))
                .transition(Transition::none())
                .child(icon(ic, ic_sz).color(th::text().alpha(0.92)))
        };
        let mut close_btn = top_icon_btn("np-close", S::CollapsePlayer.get(lang), &ui_icons::CHEVRON_DOWN, 19.5);
        if front {
            close_btn = close_btn.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(18.0).on_press(|s: &mut State| {
                crate::haptic::light();
                s.set_np(false);
            });
        }
        let track_link = match t.albums.first() {
            Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, t.id),
            None => format!("https://music.yandex.ru/track/{}", t.id),
        };
        let share_title = format!("{} — {}", t.artists_line(), full_title);
        let mut share_btn = top_icon_btn("np-share", S::Share.get(lang), &ui_icons::SHARE, 18.5);
        if front {
            share_btn = share_btn.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(18.0).on_press(move |_s: &mut State, tx: &mut Tx| {
                State::share_link(tx, share_title.clone(), track_link.clone(), "np-share");
            });
        }
        let mut top_bar = row().key("np-mobile-topbar").w(hdr_w).h(40.0).items_center().justify_between().child(close_btn).child(share_btn);
        if c_body < 0.999 {
            top_bar = top_bar.opacity(c_body);
        }
        let mobile_stage_tr = if settled && !s.settings.reduce_motion {
            let tr = Transition::opacity().combined(Transition::scale(0.95)).combined(Transition::offset(0.0, -14.0));
            tr.springs(rune::SpringPair::new(rune::Spring::new(0.30, 0.0), rune::Spring::new(0.22, 0.0)))
        } else {
            Transition::none()
        };
        let cover_carousel = {
            let has_prev = s.can_prev();
            let has_next = s.can_next();
            let (prev_t, next_t) = s.adjacent_tracks();
            let step = mobile_cover_step(cover_h);
            let center_x = ((w - cover_h) * 0.5).round();
            let frac = (cov_swipe_x / step).clamp(-1.0, 1.0);
            let cur_scale = cov_scale * (1.0 - 0.12 * frac.abs());
            let cur_op = (1.0 - 0.34 * frac.abs()).clamp(0.50, 1.0);
            let side_card = |key: &'static str, tr: &glint_core::api::Track, slot_x: f32, pull: f32| {
                let sc = (0.88 + 0.12 * pull) * open_scale;
                let op = ((0.60 + 0.40 * pull) * c_body).clamp(0.0, 1.0);
                let mut card = el()
                    .key(format!("{key}-{}", tr.id))
                    .absolute(slot_x, 0.0)
                    .w(cover_h)
                    .h(cover_h)
                    .radius(cover_r)
                    .continuous_corners()
                    .shadow(0.0, 18.0, th::rgba(0x000000, if light { 0.10 } else { 0.32 } * op))
                    .transition(Transition::none())
                    .child(kit::cover(s, tr.cover_template(), cover_h, cover_r));
                if (sc - 1.0).abs() > 0.001 {
                    card = card.scale(sc);
                }
                if op < 0.999 {
                    card = card.opacity(op);
                }
                card
            };
            let mut cur_card = el().key("np-cover-cur").absolute(center_x + cov_swipe_x, 0.0).w(cover_h).h(cover_h).transition(Transition::none()).child(cover_slot);
            if (cur_scale - 1.0).abs() > 0.001 {
                cur_card = cur_card.scale(cur_scale);
            }
            if cur_op < 0.999 {
                cur_card = cur_card.opacity(cur_op);
            }
            let tap_cover = t.cover_template().map(str::to_owned);
            let tap_title = full_title;
            let tap_sub = t.artists_line();
            let mut strip = el().key("np-cover-place").w(w).h(cover_h).transition(Transition::none()).on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
                Phase::Down => {
                    d.data = 0.0;
                    s.np_swiping = false;
                }
                Phase::Move => {
                    if d.data == 0.0 && d.dx.abs() > 8.0 && d.dx.abs() >= d.dy.abs() * 0.85 {
                        d.data = 1.0;
                        s.np_swiping = true;
                    }
                    if d.data == 1.0 {
                        let raw = d.dx * 1.1;
                        let blocked = (raw < 0.0 && !has_next) || (raw > 0.0 && !has_prev);
                        s.np_swipe.t = if blocked { raw * 0.25 } else { raw.clamp(-step * 1.05, step * 1.05) };
                        s.np_swipe.v = 0.0;
                    }
                }
                Phase::Up => {
                    let vx = d.velocity()[0] * 1.1;
                    let off = s.np_swipe.t;
                    s.np_swiping = false;
                    if d.cancelled() {
                        s.np_swipe.v = 0.0;
                        return;
                    }
                    if d.data == 1.0 {
                        let go_next = has_next && (off < -step * 0.20 || (vx < -300.0 && off < -16.0));
                        let go_prev = has_prev && (off > step * 0.20 || (vx > 300.0 && off > 16.0));
                        if go_next {
                            s.next();
                            s.np_swipe.t = off + step;
                            s.np_swipe.v = vx.clamp(-2400.0, 2400.0);
                        } else if go_prev {
                            s.prev_track_forced();
                            s.np_swipe.t = off - step;
                            s.np_swipe.v = vx.clamp(-2400.0, 2400.0);
                        } else {
                            s.np_swipe.v = vx.clamp(-1600.0, 1600.0);
                        }
                    } else if d.data == 0.0 && d.dx.abs() < 6.0 && d.dy.abs() < 6.0 {
                        if d.x < center_x - 4.0 && has_prev {
                            s.prev_track_forced();
                            s.np_swipe.t = -step;
                            s.np_swipe.v = 220.0;
                        } else if d.x > center_x + cover_h + 4.0 && has_next {
                            s.next();
                            s.np_swipe.t = step;
                            s.np_swipe.v = -220.0;
                        } else if let Some(tpl) = &tap_cover {
                            s.open_lightbox_one(tpl.clone(), tap_title.clone(), tap_sub.clone(), "np-cover", cover_r);
                        }
                    }
                }
            });
            if let Some(pt) = prev_t {
                strip = strip.child(side_card("np-cov-prev", pt, center_x - step + cov_swipe_x, frac.max(0.0)));
            }
            if let Some(nt) = next_t {
                strip = strip.child(side_card("np-cov-next", nt, center_x + step + cov_swipe_x, (-frac).max(0.0)));
            }
            strip.child(cur_card)
        };
        col()
            .key("np-left")
            .absolute(0.0, top_y)
            .w(w)
            .h(full_h)
            .items_center()
            .transition(mobile_stage_tr)
            .animated_changes()
            .motion(slide)
            .child(top_bar)
            .child(el().grow(0.75).min_h(10.0))
            .child(cover_carousel)
            .child(controls)
            .child(el().grow(0.30).min_h(8.0))
    } else {
        let top_pad = safe_t + TITLE_H + 8.0;
        let col_h = (h - top_pad - safe_b - 18.0).max(320.0);
        col()
            .key("np-left")
            .absolute(x, top_pad)
            .w(side)
            .h(col_h)
            .justify_center()
            .items_center()
            .transition(Transition::none())
            .animated_changes()
            .motion(slide)
            .child(row().key("np-cover-place").w(cover_h).h(cover_h).center().animated_changes().motion(slide).child(cover_slot))
            .child(controls)
    }
}
