use rune::{Align, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::icons as np_icons;
use super::layout::{MOBILE_DOCK_GAP, MOBILE_DOCK_H, StageCtx, bar_accent, dock_cell_btn, ease_out, smooth, trigger_wave_action};
use crate::app::{NpTab, Popover, Source, State};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;
use crate::ui::dock;
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};

pub(super) fn classic_stage(ctx: StageCtx<'_>) -> El {
    let StageCtx {
        s, t, full_title, lang, light, tab, mobile, tight_h, h, x, side, cover_h, safe_t, safe_b, seed, come, c_body, front, settled, slide, repeat_icon, vol_icon, ..
    } = ctx;

    let ctl = cover_h.max(248.0).min(side);
    let cover_r = (cover_h * 0.062).clamp(18.0, 26.0).round();
    let open_scale = if mobile && !settled && come < 0.999 { 0.90 + 0.10 * ease_out(come) } else { 1.0 };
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
        if (cov_scale - 1.0).abs() > 0.001 {
            cov = cov.scale(cov_scale);
        }
        if cov_swipe_x.abs() > 0.25 {
            cov = cov.offset(cov_swipe_x, 0.0);
        }
        if mobile { cov } else { cov.matched("np-cover").matched_in_place().matched_motion(th::FLIGHT) }
    } else {
        el().key("np-cover-gap").w(cover_h).h(cover_h)
    };

    let info = {
        let small_btn = if mobile { 38.0 } else { 34.0 };
        let small_glyph = if mobile { 19.5 } else { 18.5 };
        let title_style = TextStyle::new(if mobile { 21.0 } else { 20.5 }, 720.0).family(th::SANS).tracking(-0.35).lh(25.0);
        let artist_style = TextStyle::new(14.5, 480.0).family(th::SANS).lh(19.0);
        let mine = row().gap(2.0).items_center().child(kit::np_like_button(s, t, small_btn, small_glyph)).child(
            kit::quiet_btn("np-more", &ui_icons::MORE_VERT, small_glyph, small_btn, th::text3(), S::More.get(lang))
                .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
        );
        let text_w = (ctl - 2.0 * small_btn - 10.0).max(110.0);
        let head = row()
            .w(ctl)
            .h(if mobile { 34.0 } else { 32.0 })
            .gap(8.0)
            .items_center()
            .child(col().grow(1.0).min_w(0.0).child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", title_style, text_w))))
            .child(mine);
        let artist = kit::artist_line_width(s, t, artist_style, true, "np-art", ctl);
        col().key("np-info").w(ctl).gap(3.0).child(head).child(kit::roll("np-artist", &t.artists_line(), artist))
    };

    let seek_h = if tight_h && !mobile { 22.0 } else { 24.0 };
    let seek_bar =
        row().w(ctl).mt(if tight_h && !mobile { 10.0 } else { 14.0 }).instant_changes().child(dock::seek_bars_tinted(s, "seek", seed, ctl, seek_h, false, 1.0, Some(accent)));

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
        58.0
    } else if tight_h {
        46.0
    } else {
        54.0
    };
    let play_glyph = if mobile {
        35.0
    } else if tight_h {
        29.0
    } else {
        33.0
    };
    let skip_btn = if mobile { 46.0 } else { 42.0 };
    let skip_glyph = if mobile { 26.0 } else { 24.0 };
    let side_btn = if mobile { 40.0 } else { 34.0 };
    let side_glyph = if mobile { 19.5 } else { 18.0 };

    let center_play = kit::np_play_btn_quiet(s, play_btn, play_glyph);

    let transport = row()
        .w(ctl)
        .h(play_btn)
        .mt(if mobile {
            22.0
        } else if tight_h {
            6.0
        } else {
            8.0
        })
        .items_center()
        .justify_between()
        .child(kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, side_glyph, side_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
        .child(
            row()
                .items_center()
                .gap(if mobile { ((ctl - side_btn * 2.0 - skip_btn * 2.0 - play_btn) * 0.5).clamp(9.0, 20.0) } else { 18.0 })
                .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
                .child(center_play)
                .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text())),
        )
        .child(kit::quiet_toggle("np-repeat", repeat_icon, side_glyph, side_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()));

    let mut controls = col()
        .key("np-controls")
        .w(ctl)
        .mt(if mobile {
            20.0
        } else if tight_h {
            14.0
        } else {
            18.0
        })
        .items_center()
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
        let queue_cell = dock_cell_btn("np-queue-btn", &np_icons::QUEUE, util_glyph, tab == NpTab::Queue, false, S::Queue.get(lang)).on_press(|s: &mut State, tx: &mut Tx| {
            let next = if s.np_panel() == NpTab::Queue { NpTab::Closed } else { NpTab::Queue };
            s.set_np_tab(next);
            if next == NpTab::Queue && !s.player.queue.is_empty() {
                let cur = s.player.index.unwrap_or(0);
                tx.scroll_to_y("np-queue", super::queue::queue_offset(cur));
                s.queue_placed = Some(cur);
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

    if mobile && !settled && come < 0.999 {
        let m_vis = smooth((come - 0.05) / 0.55);
        controls = controls.offset(0.0, (1.0 - ease_out(come)) * 16.0).opacity(m_vis);
    } else if c_body < 0.999 {
        controls = controls.offset(0.0, (1.0 - c_body) * if front { 20.0 } else { 14.0 }).scale(0.98 + 0.02 * c_body).opacity(c_body);
    }

    if mobile {
        let top_y = safe_t + 6.0;
        let dock_reserve = MOBILE_DOCK_H + MOBILE_DOCK_GAP + safe_b;
        let full_h = (h - top_y - dock_reserve - 8.0).max(380.0);
        let grabber = el().key("np-mobile-grabber").w(36.0).h(4.0).radius(2.0).fill(th::veil(0.24 * c_body));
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
                .fill(th::veil(if light { 0.07 } else { 0.11 }))
                .transition(Transition::none())
                .child(icon(ic, ic_sz).color(th::text().alpha(0.92)))
        };
        let mut close_btn = top_icon_btn("np-close", S::CollapsePlayer.get(lang), &ui_icons::CHEVRON_DOWN, 19.5);
        if front {
            close_btn = close_btn.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(18.0).on_press(|s: &mut State| s.set_np(false));
        }
        let center_source = if let Some(from) = &s.playing_from {
            let src_text = from.line_for_track(lang, Some(t));
            let glyph = kit::source_glyph(from, th::text2(), 13.5);
            let mut pill = row()
                .key("np-mobile-src")
                .h(32.0)
                .max_w((ctl - 88.0).max(110.0))
                .px(12.0)
                .gap(6.0)
                .radius(16.0)
                .continuous_corners()
                .items_center()
                .fill(th::veil(if light { 0.07 } else { 0.10 }))
                .child(glyph)
                .child(label(src_text.clone(), TextStyle::new(12.5, 580.0).family(th::SANS).lh(16.0), th::text().alpha(0.90)).truncate().min_w(0.0));
            if let Some(target) = from.page.clone()
                && front
            {
                pill = pill.role("link").label(src_text).cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(16.0).on_press(move |s: &mut State| {
                    s.set_np(false);
                    s.go(target.clone());
                });
            }
            row().grow(1.0).min_w(0.0).center().child(pill)
        } else {
            el().grow(1.0).min_w(0.0)
        };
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
        let mut top_bar = row().key("np-mobile-topbar").w(ctl).h(40.0).mt(8.0).gap(8.0).items_center().child(close_btn).child(center_source).child(share_btn);
        if c_body < 0.999 {
            top_bar = top_bar.opacity(c_body);
        }
        col()
            .key("np-left")
            .absolute(x, top_y)
            .w(side)
            .h(full_h)
            .items_center()
            .transition(Transition::none())
            .animated_changes()
            .motion(slide)
            .child(grabber)
            .child(top_bar)
            .child(el().grow(1.0).min_h(12.0))
            .child({
                let has_prev = s.can_prev();
                let has_next = s.can_next();
                let step = (side + 24.0).max(240.0);
                let tap_cover = t.cover_template().map(str::to_owned);
                let tap_title = full_title;
                let tap_sub = t.artists_line();
                row()
                    .key("np-cover-place")
                    .w_full()
                    .h(cover_h)
                    .justify_center()
                    .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
                        Phase::Down => {
                            d.data = 0.0;
                            s.np_swiping = false;
                        }
                        Phase::Move => {
                            if d.data == 0.0 {
                                if d.dx.abs() > 8.0 && d.dx.abs() >= d.dy.abs() * 0.85 {
                                    d.data = 1.0;
                                    s.np_swiping = true;
                                } else if d.dy.abs() > 10.0 && d.dy.abs() > d.dx.abs() {
                                    d.data = 2.0;
                                }
                            }
                            if d.data == 1.0 {
                                let raw = d.dx * 1.1;
                                let blocked = (raw < 0.0 && !has_next) || (raw > 0.0 && !has_prev);
                                s.np_swipe.t = if blocked { raw * 0.25 } else { raw.clamp(-step * 0.9, step * 0.9) };
                                s.np_swipe.v = 0.0;
                            }
                        }
                        Phase::Up => {
                            let vx = d.velocity()[0] * 1.1;
                            let off = s.np_swipe.t;
                            s.np_swiping = false;
                            if !d.cancelled() && d.data == 1.0 {
                                let go_next = has_next && (off < -56.0 || (vx < -320.0 && off < -18.0));
                                let go_prev = has_prev && (off > 56.0 || (vx > 320.0 && off > 18.0));
                                if go_next {
                                    s.next();
                                    s.np_swipe.t = off + step * 0.72;
                                    s.np_swipe.v = vx.clamp(-2200.0, 2200.0);
                                } else if go_prev {
                                    s.prev_track_forced();
                                    s.np_swipe.t = off - step * 0.72;
                                    s.np_swipe.v = vx.clamp(-2200.0, 2200.0);
                                } else {
                                    s.np_swipe.v = vx.clamp(-1600.0, 1600.0);
                                }
                            } else if !d.cancelled()
                                && d.data == 0.0
                                && d.dx.abs() < 6.0
                                && d.dy.abs() < 6.0
                                && let Some(tpl) = &tap_cover
                            {
                                s.open_lightbox_one(tpl.clone(), tap_title.clone(), tap_sub.clone(), "np-cover", cover_r);
                            }
                        }
                    })
                    .child(cover_slot)
            })
            .child(controls)
            .child(el().grow(1.0).min_h(12.0))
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
            .child(row().key("np-cover-place").w_full().h(cover_h).justify_center().child(cover_slot))
            .child(controls)
    }
}
