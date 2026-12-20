//! Classic open-player stage layout (desktop and mobile) for Now Playing.

use crate::fx::Glass;
use rune::{Align, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::icons as np_icons;
use super::layout::{
    CLASSIC_CONTROLS_MAX, MOBILE_UTIL_H, MOBILE_WAVE_BOTTOM_GAP, MOBILE_WAVE_GAP, MOBILE_WAVE_H, StageCtx, bar_accent, classic_has_wave, ease_out, panel_toggle, smooth,
};
use crate::app::{NpTab, State, Station, WaveChoice};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;
use crate::ui::dock;
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};

pub(super) fn classic_stage(ctx: StageCtx<'_>) -> El {
    let StageCtx {
        s, t, full_title, lang, light, tab, mobile, tight_h, h, x, side, cover_h, safe_t, safe_b, seed, come, c_body, front, settled, slide, repeat_icon, vol_icon, ..
    } = ctx;
    // ---- Classic open-player layout (default) ----------------------------------------------
    let ctl = side.clamp(240.0, CLASSIC_CONTROLS_MAX).min(side);
    let cover_r = if mobile { crate::ui::design::cover_r_hero() } else { (cover_h * 0.095).clamp(18.0, 28.0).round() };
    let open_scale = if mobile && !settled && come < 0.999 { 0.90 + 0.10 * ease_out(come) } else { 1.0 };
    let cov_scale = s.cover_scale.t.clamp(0.86, 1.04) * open_scale;
    let cov_swipe_x = if mobile { s.np_swipe.t } else { 0.0 };
    let cover_slot = if front || mobile {
        let mut cov = kit::playing_cover_lg(s, t, cover_h, cover_h, [cover_r; 4], "np-cover-mark", settled, true).key("np-cover");
        if mobile {
            cov = cov.shadow(0.0, 22.0, th::rgba(0x000000, if light { 0.18 } else { 0.44 } * c_body));
        } else if let Some(tpl) = t.cover_template().map(str::to_owned) {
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
    let source_pill = (!mobile)
        .then(|| {
            s.playing_from.as_ref().map(|from| {
                let src_text = from.line_for_track(lang, Some(t));
                let src_style = TextStyle::new(12.5, 560.0).family(th::SANS).lh(16.0);
                let glyph = kit::source_glyph(from, th::fade(th::text2(), c_body), 13.5);
                let mut pill = row()
                    .key("np-source")
                    .h(30.0)
                    .pl(10.0)
                    .pr(12.0)
                    .gap(6.0)
                    .radius(15.0)
                    .items_center()
                    // Slightly narrower than the cover, whatever the text length.
                    .max_w((cover_h - 12.0).max(120.0))
                    .transition(Transition::none())
                    .child(kit::glass_alpha(Glass::Chip, 15.0, c_body))
                    .child(glyph)
                    .child(label(src_text.clone(), src_style, th::text().alpha(0.92 * c_body)).truncate().min_w(0.0));
                if let Some(target) = from.page.clone()
                    && front
                {
                    pill = pill.role("link").label(src_text).cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(15.0).on_press(move |s: &mut State| {
                        s.set_np(false);
                        s.go(target.clone());
                    });
                }
                pill
            })
        })
        .flatten();
    let small_btn = if mobile { 38.0 } else { 36.0 };
    let small_glyph = if mobile { 20.0 } else { 19.0 };
    let info = if mobile {
        let title_style = TextStyle::new(21.5, 720.0).family(th::SANS).tracking(-0.42).lh(26.0);
        let artist_style = TextStyle::new(16.0, 500.0).family(th::SANS).lh(20.5);
        let text_w = (ctl - 90.0).max(120.0);
        let artist_line = kit::artists_row_in_width(s, &t.artists, artist_style, false, "np-art", th::text().alpha(0.70), text_w, true);
        let text_col = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", title_style, text_w)))
            .child(kit::roll("np-artist", &t.artists_line(), artist_line));
        let circle_bg = th::veil(if light { 0.08 } else { 0.12 });
        let like_circle = row().w(36.0).h(36.0).radius(18.0).center().fill(circle_bg).child(kit::np_like_button(s, t, 36.0, 20.0));
        let more_circle = row()
            .key("np-more")
            .role("button")
            .label(S::More.get(lang))
            .help(S::More.get(lang))
            .w(36.0)
            .h(36.0)
            .radius(18.0)
            .center()
            .cursor(Cursor::Pointer)
            .fill(circle_bg)
            .hov(th::glass_hover())
            .glow_press(18.0)
            .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into())))
            .child(icon(&ui_icons::MORE_VERT, 18.5).color(th::text().alpha(0.92)));
        let actions = row().gap(8.0).items_center().child(like_circle).child(more_circle);
        row().key("np-info").w(ctl).gap(10.0).items_center().child(text_col).child(actions)
    } else {
        let mine = row().gap(4.0).items_center().child(kit::np_like_button(s, t, small_btn, small_glyph)).child(
            kit::quiet_btn("np-more", &ui_icons::MORE_VERT, small_glyph, small_btn, th::text3(), S::More.get(lang))
                .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
        );
        let head = row()
            .w(ctl)
            .h(34.0)
            .gap(8.0)
            .items_center()
            .child(col().grow(1.0).min_w(0.0).child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", th::H2, (ctl - 2.0 * small_btn - 12.0).max(80.0)))))
            .child(mine);
        let artist = kit::artist_line_width(s, t, th::BODY, true, "np-art", ctl);
        col().key("np-info").w(ctl).gap(2.0).child(head).child(kit::roll("np-artist", &t.artists_line(), artist))
    };
    let seek_bar = row()
        .w(ctl)
        .mt(if mobile {
            14.0
        } else if tight_h {
            8.0
        } else {
            10.0
        })
        .instant_changes()
        .child(dock::seek_bars_tinted(s, "seek", seed, ctl, 22.0, false, 1.0, Some(bar_accent(s))));
    let times = if mobile {
        let time_style = TextStyle::new(11.5, 520.0).family(th::SANS).tracking(0.15).lh(15.0).features("'tnum' 1");
        row()
            .w(ctl)
            .h(20.0)
            .mt(4.0)
            .items_center()
            .child(label("0:00", time_style, th::text3()).live_text(&s.lives.clock).w(52.0))
            .child(row().grow(1.0).h_full())
            .child(label("-0:00", time_style, th::text3()).live_text(&s.lives.remaining).w(52.0).align(Align::End))
    } else {
        row()
            .w(ctl)
            .h(18.0)
            .items_center()
            .child(label("0:00", th::MONO, th::text3()).live_text(&s.lives.clock).w(52.0))
            .child(row().grow(1.0).h_full())
            .child(label("-0:00", th::MONO, th::text3()).live_text(&s.lives.remaining).w(52.0).align(Align::End))
    };
    let play_btn = if mobile {
        60.0
    } else if tight_h {
        50.0
    } else {
        54.0
    };
    let play_glyph = if mobile || tight_h { 30.0 } else { 32.0 };
    let skip_btn = if mobile { 46.0 } else { 42.0 };
    let skip_glyph = if mobile { 28.0 } else { 24.0 };
    let center_play = if mobile {
        kit::bar_play_btn(s, play_btn, play_glyph).shadow(0.0, 12.0, th::rgba(0x000000, if light { 0.14 } else { 0.34 }))
    } else {
        kit::np_play_btn_quiet(s, play_btn, play_glyph)
    };
    let transport = row()
        .w(ctl)
        .h(play_btn)
        .mt(if mobile {
            20.0
        } else if tight_h {
            10.0
        } else {
            14.0
        })
        .items_center()
        .justify_between()
        .child(kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, small_glyph, small_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
        .child(
            row()
                .items_center()
                .gap(if mobile { 26.0 } else { 18.0 })
                .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
                .child(center_play)
                .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text())),
        )
        .child(kit::quiet_toggle("np-repeat", repeat_icon, small_glyph, small_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()));
    let mut controls = col()
        .key("np-controls")
        .w(ctl)
        .mt(if mobile {
            20.0
        } else if tight_h {
            12.0
        } else {
            16.0
        })
        .items_center()
        .child(info)
        .child(seek_bar)
        .child(times)
        .child(transport);
    if !mobile {
        let lyrics_btn = if s.lyrics_missing() {
            kit::quiet_off("np-lyrics-btn", &np_icons::LYRICS, small_glyph, small_btn, S::NoLyricsShort.get(lang))
        } else {
            panel_toggle(tab, "np-lyrics-btn", &np_icons::LYRICS, small_glyph, small_btn, S::Lyrics.get(lang), NpTab::Lyrics)
        };
        let vol_w = (ctl - 4.0 * small_btn - 18.0).max(80.0);
        let utility = row()
            .w(ctl)
            .h(34.0)
            .mt(if tight_h { 10.0 } else { 14.0 })
            .items_center()
            .child(dock::quality_btn_at(s, "np-quality", small_btn, th::text3()))
            .child(kit::quiet_btn("np-mute", vol_icon, 15.5, small_btn, th::text3(), S::Mute.get(lang)).on_wheel(dock::volume_wheel).on_press(State::toggle_mute))
            .child(row().ml(4.0).mr(12.0).items_center().child(dock::volume_slider(s, "np-vol", vol_w)))
            .child(lyrics_btn)
            .child(panel_toggle(tab, "np-queue-btn", &np_icons::QUEUE, small_glyph, small_btn, S::Queue.get(lang), NpTab::Queue));
        controls = controls.child(utility);
    }
    if classic_has_wave(s, h) {
        let mut choices = vec![WaveChoice { station: Station::Track(t.id.clone()), kind: S::ByTrack.get(lang).to_owned(), name: full_title.clone() }];
        for a in t.artists.iter().take(3) {
            choices.push(WaveChoice { station: Station::Artist(a.id.clone()), kind: S::ByArtist.get(lang).to_owned(), name: a.name.clone() });
        }
        if let Some(al) = t.albums.first() {
            choices.push(WaveChoice { station: Station::Album(al.id.clone()), kind: S::ByRelease.get(lang).to_owned(), name: al.title.clone() });
        }
        let waves = kit::wave_card_alpha(s, "np-wave", S::WaveByTrack.get(lang), &full_title, Station::Track(t.id.clone()), Some(ctl), Some(choices), c_body);
        controls = controls.child(waves.mt(12.0));
    }
    if mobile && !settled && come < 0.999 {
        let m_vis = smooth((come - 0.05) / 0.55);
        controls = controls.offset(0.0, (1.0 - ease_out(come)) * 16.0).opacity(m_vis);
    } else if c_body < 0.999 {
        controls = controls.offset(0.0, (1.0 - c_body) * if front { 20.0 } else { 14.0 }).scale(0.98 + 0.02 * c_body).opacity(c_body);
    }
    if mobile {
        let top_y = safe_t + 8.0;
        let util_h = MOBILE_UTIL_H + safe_b;
        let full_h = (h - top_y - util_h - MOBILE_WAVE_BOTTOM_GAP).max(380.0);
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
                .transition(Transition::none())
                .child(icon(ic, ic_sz).color(th::text().alpha(0.86 * c_body)))
        };
        let mut close_btn = top_icon_btn("np-mobile-close", S::CollapsePlayer.get(lang), &ui_icons::CHEVRON_DOWN, 20.0);
        if front {
            close_btn = close_btn.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(18.0).on_press(|s: &mut State| s.set_np(false));
        }
        let center_source = if let Some(from) = &s.playing_from {
            let kind_lbl = from.kind.get(lang);
            let kind_style = TextStyle::new(9.5, 620.0).family(th::SANS).tracking(0.65).lh(12.0);
            let name_style = TextStyle::new(13.0, 620.0).family(th::SANS).tracking(-0.1).lh(16.0);
            let mut src_el = col().key("np-source").max_w((ctl - 92.0).max(110.0)).px(8.0).py(2.0).radius(10.0).items_center().gap(1.0).transition(Transition::none());
            let acc_label = if let Some(title_txt) = from.title_only(lang, Some(t)) {
                src_el = src_el
                    .child(label(kind_lbl.to_uppercase(), kind_style, th::text2().alpha(0.68 * c_body)).truncate().min_w(0.0))
                    .child(label(title_txt.clone(), name_style, th::text().alpha(0.92 * c_body)).truncate().min_w(0.0));
                title_txt
            } else {
                src_el = src_el.child(label(kind_lbl.to_owned(), name_style, th::text().alpha(0.92 * c_body)).truncate().min_w(0.0));
                kind_lbl.to_owned()
            };
            if let Some(target) = from.page.clone()
                && front
            {
                src_el = src_el.role("link").label(acc_label).cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(10.0).on_press(move |s: &mut State| {
                    s.set_np(false);
                    s.go(target.clone());
                });
            }
            row().grow(1.0).min_w(0.0).h_full().center().child(src_el)
        } else {
            row().grow(1.0).min_w(0.0).h_full()
        };
        let track_link = match t.albums.first() {
            Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, t.id),
            None => format!("https://music.yandex.ru/track/{}", t.id),
        };
        let share_title = format!("{} — {}", t.artists_line(), t.full_title());
        let mut share_btn = top_icon_btn("np-share", S::Share.get(lang), &ui_icons::SHARE, 19.5);
        if front {
            share_btn = share_btn.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(18.0).on_press(move |_s: &mut State, tx: &mut Tx| {
                State::share_link(tx, share_title.clone(), track_link.clone(), "np-share");
            });
        }
        let mut top_bar = row().key("np-mobile-topbar").w(ctl).h(40.0).gap(8.0).items_center().child(close_btn).child(center_source).child(share_btn);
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
            .child(top_bar)
            .child(el().grow(0.45).min_h(10.0))
            .child({
                let has_prev = s.can_prev();
                let has_next = s.can_next();
                let step = (side + 24.0).max(240.0);
                let tap_cover = t.cover_template().map(str::to_owned);
                let tap_title = full_title.clone();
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
            .child(el().grow(0.55).min_h(MOBILE_WAVE_GAP))
            .child(kit::wave_banner_h(s, "np-mobile-wave", S::WaveByTrack.get(lang), &full_title, Station::Track(t.id.clone()), s.palette.wave, MOBILE_WAVE_H, false).w(ctl))
    } else {
        let mut column = col()
            .key("np-left")
            .absolute(x, safe_t)
            .w(side)
            .h((h - safe_t - safe_b).max(320.0))
            .justify_center()
            .items_center()
            .transition(Transition::none())
            .animated_changes()
            .motion(slide);
        if let Some(pill) = source_pill {
            column = column.child(row().w_full().justify_center().mb(if tight_h { 10.0 } else { 12.0 }).child(pill));
        }
        column.child(row().key("np-cover-place").w_full().h(cover_h).justify_center().child(cover_slot)).child(controls)
    }
}
