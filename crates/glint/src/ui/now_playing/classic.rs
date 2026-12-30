use rune::{Align, Color, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::icons as np_icons;
use super::layout::{MOBILE_DOCK_GAP, MOBILE_DOCK_H, StageCtx, bar_accent, ease_out, mobile_cover_step, smooth, trigger_wave_action};
use crate::app::{NpTab, Page, Popover, Source, State};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;
use crate::ui::design as ds;
use crate::ui::dock;
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};

/// Builds the Android-inspired artist chip row (22pt circular avatar + medium artist name)
/// with clean fallback to an initial badge when no artist avatar is available.
fn artist_chips_row(s: &State, t: &glint_core::api::Track, ctl: f32, artist_style: TextStyle, interactive: bool) -> El {
    if t.artists.is_empty() {
        return kit::artist_line_width(s, t, artist_style, true, "np-art", ctl);
    }
    let initial_style = TextStyle::new(10.5, 700.0).family(th::SANS).lh(13.0);
    let mut strip = row().key("np-art-chips").gap(12.0).items_center();
    for (idx, artist) in t.artists.iter().enumerate() {
        let avatar = if let Some(tpl) = artist.cover_template() {
            kit::cover_sm(s, Some(tpl), 22.0, 11.0)
        } else {
            let letter = artist.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            row().w(22.0).h(22.0).radius(11.0).center().fill(th::veil(0.14)).child(label(letter, initial_style, th::text().alpha(0.84)))
        };
        let mut chip = row()
            .key(format!("np-art-chip-{idx}-{}", artist.id))
            .h(26.0)
            .pr(6.0)
            .pl(2.0)
            .gap(7.0)
            .radius(13.0)
            .items_center()
            .child(avatar)
            .child(label(artist.name.clone(), artist_style, th::text().alpha(0.78)).gcol(th::text()));
        if !artist.id.is_empty() && interactive {
            let aid = artist.id.clone();
            chip = chip.role("link").label(artist.name.as_str()).cursor(Cursor::Pointer).hov(th::surface_hover()).hov_group().glow_press(13.0).on_press(move |s: &mut State| {
                crate::haptic::tick();
                s.set_np(false);
                s.go(Page::Artist(aid.clone()));
            });
        }
        strip = strip.child(chip);
    }
    kit::wheel_to_page(row().key("np-art-scroll").w(ctl).h(26.0).min_w(0.0).scroll_x().scroll_edge_fade(16.0).items_center().child(strip))
}

fn arch_circle_btn(key: &'static str, ic: &'static rune::Icon, glyph_sz: f32, active: bool, disabled: bool, show_dot: bool, lbl: &str) -> El {
    let sz = 38.0;
    let r = sz * 0.5;
    if disabled {
        return row().key(key).role("button").label(lbl).help(lbl).disabled(true).w(sz).h(sz).radius(r).center().child(icon(ic, glyph_sz).color(th::veil(0.22)));
    }
    let pill_active = active && !show_dot;
    let mut btn = row()
        .key(key)
        .role("button")
        .label(lbl)
        .help(lbl)
        .checked(active)
        .w(sz)
        .h(sz)
        .radius(r)
        .center()
        .cursor(Cursor::Pointer)
        .hov_group()
        .fill(if pill_active { th::veil(if th::light() { 0.11 } else { 0.15 }) } else { Color::TRANSPARENT })
        .hov(th::veil(if th::light() { 0.08 } else { 0.10 }))
        .press(th::veil(if th::light() { 0.14 } else { 0.18 }))
        .glow_press(r)
        .child(icon(ic, glyph_sz).color(if active { th::text() } else { th::text().alpha(0.68) }).gcol(th::text()));
    if active && show_dot {
        btn = btn.child(el().key(format!("{key}-dot")).absolute((sz - 4.0) * 0.5, sz - 5.5).w(4.0).h(4.0).radius(2.0).fill(th::text().alpha(0.92)));
    }
    btn
}

fn capsule_cell(key: &'static str, active: bool, lbl: &str, glyph: El) -> El {
    row()
        .key(key)
        .role("button")
        .label(lbl)
        .help(lbl)
        .checked(active)
        .w(40.0)
        .h(30.0)
        .radius(15.0)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(if active { th::veil(if th::light() { 0.12 } else { 0.16 }) } else { Color::TRANSPARENT })
        .hov(th::glass_hover())
        .press(th::glass_press())
        .glow_press(15.0)
        .child(glyph)
}

pub(super) fn classic_stage(ctx: StageCtx<'_>) -> El {
    let StageCtx { s, t, full_title, lang, light, tab, mobile, tight_h, w, h, x, side, cover_h, safe_t, safe_b, seed, come, c_body, front, settled, slide, repeat_icon, vol_icon } =
        ctx;

    let ctl = if mobile { (w - 36.0).clamp(256.0, side).round() } else { cover_h.max(264.0).min(side) };
    let cover_r = (cover_h * 0.064).clamp(18.0, 24.0).round();
    let opening_anim = mobile && !settled && !s.np_dragging && come < 0.999;
    let open_scale = if opening_anim { 0.90 + 0.10 * ease_out(come) } else { 1.0 };
    let cov_scale = s.cover_scale.t.clamp(0.86, 1.04) * open_scale;
    let cov_swipe_x = if mobile { s.np_swipe.t } else { 0.0 };
    let accent = bar_accent(s);

    let cover_slot = if front || mobile {
        let mut cov = kit::playing_cover_lg(s, t, cover_h, cover_h, [cover_r; 4], "np-cover-mark", settled, false)
            .key("np-cover")
            .shadow(0.0, 22.0, th::rgba(0x000000, if light { 0.14 } else { 0.44 } * c_body))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(cover_r).continuous_corners().border(0.5, th::rgba(0xffffff, if light { 0.24 } else { 0.14 })));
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

    // Android-inspired metadata block: bold title + circular More button on row 1,
    // clickable artist avatar chips on row 2.
    let info = {
        let more_sz = 36.0;
        let more_glyph = 19.0;
        let title_style = TextStyle::new(22.5, 760.0).family(th::SANS).tracking(-0.45).lh(27.0);
        let artist_style = TextStyle::new(if mobile { 15.0 } else { 14.5 }, 500.0).family(th::SANS).lh(19.0);
        let more_btn = kit::quiet_btn("np-more", &ui_icons::MORE, more_glyph, more_sz, th::text().alpha(0.78), S::More.get(lang))
            .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into())));
        let text_w = (ctl - more_sz - 10.0).max(120.0);
        let source_pill = (mobile && s.playing_from.is_some()).then(|| {
            let from = s.playing_from.as_ref().expect("checked");
            let src_text = from.line_for_track(lang, Some(t));
            let glyph = kit::source_glyph(from, th::text().alpha(0.80), 12.5);
            let mut pill = row()
                .key("np-mobile-src")
                .h(26.0)
                .max_w((ctl - 16.0).max(120.0))
                .px(10.0)
                .gap(5.5)
                .radius(13.0)
                .continuous_corners()
                .items_center()
                .child(ds::surface_glass_layer(crate::fx::SurfaceGlass::FrostedPill, 13.0, 0.0, false))
                .child(glyph)
                .child(label(src_text.clone(), TextStyle::new(11.5, 600.0).family(th::SANS).lh(14.5), th::text().alpha(0.90)).truncate().min_w(0.0));
            if let Some(target) = from.page.clone().or_else(|| from.wave.then(|| s.wave_source_page()).flatten())
                && front
            {
                pill = pill.role("link").label(src_text).cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(13.0).on_press(move |s: &mut State| {
                    s.set_np(false);
                    s.go(target.clone());
                });
            }
            row().w(ctl).pb(6.0).child(pill)
        });
        let head = row()
            .w(ctl)
            .h(36.0)
            .gap(10.0)
            .items_center()
            .child(col().grow(1.0).min_w(0.0).child(kit::roll("np-title", &full_title, kit::track_title(s, t, "np-title-link", title_style, text_w))))
            .child(more_btn);
        let artists = artist_chips_row(s, t, ctl, artist_style, front);
        col().key("np-info").w(ctl).gap(4.0).children(source_pill).child(head).child(kit::roll("np-artist", &t.artists_line(), artists))
    };

    let seek_h = if tight_h && !mobile { 22.0 } else { 24.0 };
    let seek_bar = row()
        .w(ctl)
        .mt(if mobile {
            16.0
        } else if tight_h {
            12.0
        } else {
            18.0
        })
        .instant_changes()
        .child(dock::seek_bars_tinted(s, "seek", seed, ctl, seek_h, false, 1.0, Some(accent)));

    let time_style = TextStyle::new(11.5, 520.0).family(th::SANS).tracking(0.15).lh(15.0).features("'tnum' 1");
    let times = row()
        .w(ctl)
        .h(16.0)
        .mt(if tight_h && !mobile { 4.0 } else { 6.0 })
        .items_center()
        .child(label("0:00", time_style, th::text().alpha(0.62)).live_text(&s.lives.clock).w(58.0))
        .child(row().grow(1.0).h_full())
        .child(label("-0:00", time_style, th::text().alpha(0.62)).live_text(&s.lives.remaining).w(58.0).align(Align::End));

    // Airy Android-style symmetrical transport row: Dislike — [Prev | Play/Pause | Next] — Like
    let play_btn = if mobile {
        62.0
    } else if tight_h {
        48.0
    } else {
        56.0
    };
    let play_glyph = if mobile {
        36.0
    } else if tight_h {
        29.0
    } else {
        34.0
    };
    let skip_btn = if mobile {
        48.0
    } else if tight_h {
        42.0
    } else {
        46.0
    };
    let skip_glyph = if mobile { 26.0 } else { 25.0 };
    let side_btn = 42.0;
    let side_glyph = 20.5;

    let bad = t.clone();
    let disliked = s.is_disliked(&t.id);
    let dis_col = if disliked { th::rgb(0xef5350) } else { th::text().alpha(0.72) };
    let dislike_btn = kit::quiet_btn("np-dislike", &np_icons::DISLIKE, side_glyph, side_btn, dis_col, S::Dislike.get(lang))
        .checked(disliked)
        .on_press(move |s: &mut State| s.toggle_dislike(&bad));
    let like_btn = kit::np_like_button(s, t, side_btn, side_glyph + 0.5);
    let center_play = kit::np_play_btn_quiet(s, play_btn, play_glyph);

    let center_gap = if mobile {
        ((ctl - side_btn * 2.0 - skip_btn * 2.0 - play_btn) * 0.44).clamp(12.0, 26.0)
    } else {
        ((ctl - side_btn * 2.0 - skip_btn * 2.0 - play_btn) * 0.40).clamp(14.0, 26.0)
    };
    let transport = row()
        .w(ctl)
        .h(play_btn)
        .mt(if mobile {
            22.0
        } else if tight_h {
            14.0
        } else {
            20.0
        })
        .items_center()
        .justify_between()
        .child(dislike_btn)
        .child(
            row()
                .items_center()
                .gap(center_gap)
                .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
                .child(center_play)
                .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text())),
        )
        .child(like_btn);

    let ctl_tr = if !mobile && settled && !s.settings.reduce_motion {
        Transition::opacity().combined(Transition::offset(0.0, 12.0)).springs(rune::SpringPair::new(rune::Spring::new(0.26, 0.0), rune::Spring::new(0.18, 0.0)))
    } else {
        Transition::none()
    };
    let mut controls = col()
        .key("np-controls")
        .w(ctl)
        .mt(if mobile {
            20.0
        } else if tight_h {
            16.0
        } else {
            22.0
        })
        .items_center()
        .transition(ctl_tr)
        .child(info)
        .child(seek_bar)
        .child(times)
        .child(transport);

    // Desktop Android-style Bottom Arch: Queue · Shuffle · [Wave | Quality | Volume] · Repeat · Lyrics
    if !mobile {
        let q_open = s.popover_open && matches!(&s.popover, Some(Popover::Quality { anchor }) if anchor == "np-quality");
        let wave_active = matches!(s.player.source, Source::Wave { .. }) || (s.popover_open && matches!(s.popover, Some(Popover::Waves { .. })));
        let l_missing = s.lyrics_missing();

        let queue_btn = arch_circle_btn("np-queue-btn", &np_icons::QUEUE, 18.0, tab == NpTab::Queue, false, false, S::Queue.get(lang)).on_press(|s: &mut State| {
            let next = if s.np_panel() == NpTab::Queue { NpTab::Closed } else { NpTab::Queue };
            s.set_np_tab(next);
            if next == NpTab::Queue {
                s.queue_placed = None;
                crate::app::clear_scroll("np-queue");
            }
        });
        let shuffle_btn = arch_circle_btn("np-shuffle", &np_icons::SHUFFLE, 17.0, s.player.shuffle, false, true, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle());
        let repeat_btn =
            arch_circle_btn("np-repeat", repeat_icon, 17.0, s.player.repeat != Repeat::Off, false, true, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat());
        let mut lyrics_btn = arch_circle_btn(
            "np-lyrics-btn",
            &np_icons::LYRICS,
            18.0,
            tab == NpTab::Lyrics,
            l_missing,
            false,
            if l_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) },
        );
        if !l_missing {
            lyrics_btn = lyrics_btn.on_press(|s: &mut State| {
                let next = if s.np_panel() == NpTab::Lyrics { NpTab::Closed } else { NpTab::Lyrics };
                s.set_np_tab(next);
            });
        }

        let wave_track = t.clone();
        let wave_title = full_title.clone();
        let wave_glyph = kit::wave_glyph(15.5, if wave_active { th::text() } else { th::text().alpha(0.80) });
        let wave_btn = capsule_cell("np-wave-btn", wave_active, S::WaveByTrack.get(lang), wave_glyph)
            .on_press(move |s: &mut State| trigger_wave_action(s, &wave_track, &wave_title, "np-wave-btn"));

        let q_glyph = icon(np_icons::quality_icon(s.settings.quality), 17.5).color(if q_open { th::text() } else { th::text().alpha(0.84) });
        let quality_btn =
            capsule_cell("np-quality", q_open, S::Quality.get(lang), q_glyph).on_press(|s: &mut State| s.open_popover(Popover::Quality { anchor: "np-quality".into() }));

        let vol_glyph = icon(vol_icon, 15.5).color(if s.vol_open { th::text() } else { th::text().alpha(0.80) });
        let vol_btn = capsule_cell("np-vol-btn", s.vol_open, S::Volume.get(lang), vol_glyph)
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
            .on_press(State::toggle_mute);

        let sep = || el().w(0.5).h(14.0).fill(th::veil(if light { 0.14 } else { 0.16 }));
        let mut center_capsule = row().key("np-std-capsule").h(36.0).px(3.0).gap(2.0).radius(18.0).continuous_corners().items_center();
        if light {
            center_capsule = center_capsule.shadow(2.0, 10.0, th::rgba(0x111118, 0.08));
        }
        let center_capsule = center_capsule
            .child(ds::surface_glass_layer(crate::fx::SurfaceGlass::FrostedPill, 18.0, 0.0, false))
            .child(wave_btn)
            .child(sep())
            .child(quality_btn)
            .child(sep())
            .child(vol_btn);

        let bottom_arch = row()
            .key("np-std-arch")
            .w(ctl)
            .h(42.0)
            .mt(if tight_h { 16.0 } else { 24.0 })
            .items_center()
            .justify_between()
            .child(queue_btn)
            .child(shuffle_btn)
            .child(center_capsule)
            .child(repeat_btn)
            .child(lyrics_btn);

        controls = controls.child(bottom_arch);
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
                .w(38.0)
                .h(38.0)
                .radius(19.0)
                .center()
                .transition(Transition::none())
                .child(ds::surface_glass_layer(crate::fx::SurfaceGlass::FrostedPill, 19.0, 0.0, false))
                .child(el().absolute(0.0, 0.0).w_full().h_full().radius(19.0).fill(Color::TRANSPARENT).hov(th::glass_hover()))
                .child(icon(ic, ic_sz).color(th::text().alpha(0.92)))
        };
        let mut close_btn = top_icon_btn("np-close", S::CollapsePlayer.get(lang), &ui_icons::CHEVRON_DOWN, 18.5);
        if front {
            close_btn = close_btn.cursor(Cursor::Pointer).glow_press(19.0).on_press(|s: &mut State| {
                crate::haptic::light();
                s.set_np(false);
            });
        }
        let track_link = match t.albums.first() {
            Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, t.id),
            None => format!("https://music.yandex.ru/track/{}", t.id),
        };
        let share_title = format!("{} — {}", t.artists_line(), full_title);
        let mut share_btn = top_icon_btn("np-share", S::Share.get(lang), &ui_icons::SHARE, 18.0);
        if front {
            share_btn = share_btn.cursor(Cursor::Pointer).glow_press(19.0).on_press(move |_s: &mut State, tx: &mut Tx| {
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
