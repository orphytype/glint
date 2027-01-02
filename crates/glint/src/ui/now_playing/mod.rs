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
use rune::{Cursor, El, TextStyle, Transition, Tx, el, icon, row};

use self::classic::classic_stage;
use self::focus::focus_stage;
use self::icons as np_icons;
use self::layout::{FOCUS_BAR_RESERVE, MOBILE_DOCK_GAP, MOBILE_DOCK_H, QUEUE_MAX, StageCtx, active_layout, attach_np_dismiss, ease_out, mobile_cover_step, notice, smooth};
use super::dock;
use super::icons as ui_icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use crate::app::{NpTab, Popover, Source, State, Station, WaveChoice};
use crate::i18n::S;
use crate::store::{PlayerLayout, Repeat};
use crate::theme as th;

pub use count::{count_start, counting};
pub(crate) use layout::DownPanRecognizer;
pub use layout::{columns, cover_side, seed_of};
pub use lyrics::{wiping, wiping_key};
pub use queue::queue_offset;
pub use settings_drop::{droplet_menu, look_button, source_header_pill};

pub fn focus_bar_rect(win_w: f32) -> (f32, f32, f32) {
    let bar_w = (win_w - 48.0).clamp(480.0, 940.0).round();
    let right = ((win_w - bar_w) * 0.5).max(20.0);
    let bottom = kit::safe_bottom() + 16.0 + layout::FOCUS_BAR_H;
    (right, bottom, bar_w)
}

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
    if mobile && !settled && (come < 0.999 || s.np_dragging) {
        let pull = (1.0 - come).clamp(0.0, 1.0);
        let sheet_r = (28.0 * (pull / 0.12).clamp(0.0, 1.0)).round();
        let corners = [sheet_r, sheet_r, 0.0, 0.0];
        root = root.offset(0.0, (pull * h).round()).corners(corners).continuous_corners().clip_corners(corners).shadow(0.0, -10.0, th::rgba(0x000000, 0.42 * come));
    }
    let stage_for = |track: &glint_core::api::Track| {
        State::cover_key_px(track.cover_template(), crate::art::COVER_LG)
            .and_then(|k| s.art.soft_stage(&k, th::canvas(), light))
            .or_else(|| State::cover_key_px(track.cover_template(), crate::art::COVER_CARD).and_then(|k| s.art.soft_stage(&k, th::canvas(), light)))
    };
    let stage_px = stage_for(t);
    if let Some(stage_px) = stage_px {
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(curtain).pixels_fit(&stage_px, rune::SurfaceFit::Fill));
    } else {
        root = root.child(el().key("np-stage").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::bg().alpha(curtain)));
    }
    if mobile {
        let (prev_t, next_t) = s.adjacent_tracks();
        // Pre-warm adjacent stage surfaces so bidirectional swipe morphing starts on frame 1.
        let prev_stage = prev_t.and_then(stage_for);
        let next_stage = next_t.and_then(stage_for);
        let swipe_x = s.np_swipe.t;
        if swipe_x.abs() > 0.5 {
            let step = mobile_cover_step(cover_h).max(1.0);
            let frac = (swipe_x / step).clamp(-1.0, 1.0);
            let blend = smooth(frac.abs()) * curtain;
            let neighbor_px = if frac < 0.0 { next_stage } else { prev_stage };
            if let Some(npx) = neighbor_px
                && blend > 0.005
            {
                root = root
                    .child(el().key("np-stage-morph").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).opacity(blend).pixels_fit(&npx, rune::SurfaceFit::Fill));
            }
        }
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
    let stage_ctx =
        StageCtx { s, t, full_title, lang, light, tab, mobile, tight_h, w, h, x, side, cover_h, safe_t, safe_b, seed, come, c_body, front, settled, slide, repeat_icon, vol_icon };
    let (left_col, focus_bar) = match mode {
        PlayerLayout::Standard => (Some(classic_stage(stage_ctx)), None),
        PlayerLayout::Focus => {
            let (hero, bar) = focus_stage(stage_ctx);
            (hero, Some(bar))
        }
    };
    let mobile_panel = kit::is_mobile() && panel;
    if kit::is_mobile() && front && !mobile_panel {
        root = attach_np_dismiss(root, h);
    }
    if !mobile_panel {
        root = root.children(left_col).children(focus_bar);
        if mobile {
            let dock_w = (w - 40.0).clamp(256.0, side).round();
            let util_glyph = 18.5;
            let q_open = s.popover_open && matches!(&s.popover, Some(Popover::Quality { anchor }) if anchor == "np-quality");
            let l_missing = s.lyrics_missing();

            let side_circle = |key: &'static str, ic: &'static rune::Icon, glyph_sz: f32, active: bool, disabled: bool, show_dot: bool, lbl: &str| {
                let sz = 38.0;
                let r = sz * 0.5;
                if disabled {
                    return row()
                        .key(key)
                        .role("button")
                        .label(lbl)
                        .help(lbl)
                        .disabled(true)
                        .w(sz)
                        .h(sz)
                        .radius(r)
                        .center()
                        .child(icon(ic, glyph_sz).color(th::text().alpha(0.24)));
                }
                let rest_alpha = if show_dot { 0.64 } else { 0.72 };
                let mut btn = row()
                    .key(key)
                    .role("button")
                    .label(lbl)
                    .help(lbl)
                    .checked(active)
                    .w(sz)
                    .h(sz)
                    .radius(r)
                    .continuous_corners()
                    .center()
                    .cursor(Cursor::Pointer)
                    .fill(if active && !show_dot { th::surface_selected() } else { th::rgba(0, 0.0) })
                    .hov(th::surface_hover())
                    .glow_press(r)
                    .child(icon(ic, glyph_sz).color(if active { th::text() } else { th::text().alpha(rest_alpha) }));
                if active && show_dot {
                    btn = btn.child(el().key(format!("{key}-dot")).absolute((sz - 4.0) * 0.5, sz - 5.5).w(4.0).h(4.0).radius(2.0).fill(th::text().alpha(0.92)));
                }
                btn
            };

            let queue_btn = side_circle("np-queue-btn", &np_icons::QUEUE, util_glyph, tab == NpTab::Queue, false, false, S::Queue.get(lang)).on_press(|s: &mut State| {
                crate::haptic::tick();
                s.set_np_tab(NpTab::Queue);
                s.queue_placed = None;
                crate::app::clear_scroll("np-queue");
            });

            let shuffle_btn = side_circle("np-shuffle", &np_icons::SHUFFLE, 17.5, s.player.shuffle, false, true, S::Shuffle.get(lang)).on_press(|s: &mut State| {
                s.toggle_shuffle();
            });

            let repeat_btn = side_circle("np-repeat", repeat_icon, 17.5, s.player.repeat != Repeat::Off, false, true, S::Repeat.get(lang)).on_press(|s: &mut State| {
                s.cycle_repeat();
            });

            let mut lyrics_btn = side_circle(
                "np-lyrics-btn",
                &np_icons::LYRICS,
                util_glyph,
                tab == NpTab::Lyrics,
                l_missing,
                false,
                if l_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) },
            );
            if !l_missing {
                lyrics_btn = lyrics_btn.on_press(|s: &mut State| {
                    crate::haptic::tick();
                    s.set_np_tab(NpTab::Lyrics);
                });
            }

            let is_wave = matches!(s.player.source, Source::Wave { .. });
            let w_open = s.popover_open && matches!(&s.popover, Some(Popover::Waves { anchor, .. }) if anchor == "np-wave");
            let wave_choices = {
                let mut choices = vec![WaveChoice { station: Station::Track(t.id.clone()), kind: S::ByTrack.get(lang).to_owned(), name: t.full_title() }];
                if let Some(a) = t.artists.iter().find(|a| !a.id.is_empty()) {
                    choices.push(WaveChoice { station: Station::Artist(a.id.clone()), kind: S::ByArtist.get(lang).to_owned(), name: a.name.clone() });
                }
                if let Some(al) = t.albums.iter().find(|al| !al.id.is_empty()) {
                    choices.push(WaveChoice { station: Station::Album(al.id.clone()), kind: S::ByRelease.get(lang).to_owned(), name: al.title.clone() });
                }
                choices.push(WaveChoice { station: Station::Collection, kind: S::WaveTitle.get(lang).to_owned(), name: S::Collection.get(lang).to_owned() });
                choices
            };
            let wave_btn = row()
                .key("np-wave")
                .role("button")
                .label(S::WaveTitle.get(lang))
                .help(S::WaveTitle.get(lang))
                .checked(is_wave || w_open)
                .h(38.0)
                .pl(15.0)
                .pr(12.0)
                .radius(19.0)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .press(th::glass_press())
                .glow_press(19.0)
                .on_press(move |s: &mut State| {
                    crate::haptic::light();
                    s.open_popover(Popover::Waves { choices: wave_choices.clone(), anchor: "np-wave".into() });
                })
                .child(icon(&np_icons::WAVE, 17.0).color(if is_wave || w_open { th::text() } else { th::text().alpha(0.78) }));
            let capsule_div = el().w(1.0).h(15.0).fill(th::text().alpha(if light { 0.14 } else { 0.18 }));
            let q_icon_el = icon(np_icons::quality_icon(s.settings.quality), 21.0).color(if q_open { th::text() } else { th::text().alpha(0.88) });
            let quality_btn = row()
                .key("np-quality")
                .role("button")
                .label(S::Quality.get(lang))
                .help(S::Quality.get(lang))
                .checked(q_open)
                .h(38.0)
                .pl(12.0)
                .pr(14.0)
                .radius(19.0)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .press(th::glass_press())
                .glow_press(19.0)
                .on_press(|s: &mut State| {
                    crate::haptic::light();
                    s.open_popover(Popover::Quality { anchor: "np-quality".into() });
                })
                .child(q_icon_el);

            let mut center_capsule = row().key("np-mobile-capsule").h(38.0).radius(19.0).continuous_corners().items_center();
            if light {
                center_capsule = center_capsule.shadow(2.0, 10.0, th::rgba(0x111118, 0.08));
            }
            let center_capsule = center_capsule
                .child(crate::ui::design::surface_glass_layer(fx::SurfaceGlass::FrostedActive, 19.0, 0.25, false))
                .child(
                    el().absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .radius(19.0)
                        .continuous_corners()
                        .fill(if light { th::rgba(0xffffff, 0.36) } else { th::rgba(0xffffff, 0.09) })
                        .transition(Transition::none()),
                )
                .child(wave_btn)
                .child(capsule_div)
                .child(quality_btn);

            let mut dock_row = row()
                .key("np-mobile-arch")
                .w(dock_w)
                .h(MOBILE_DOCK_H)
                .px(2.0)
                .items_center()
                .justify_between()
                .transition(Transition::none())
                .child(queue_btn)
                .child(shuffle_btn)
                .child(center_capsule)
                .child(repeat_btn)
                .child(lyrics_btn);
            if c_body < 0.999 {
                dock_row = dock_row.opacity(c_body);
            }
            let dock_tr = if settled && !s.settings.reduce_motion {
                Transition::opacity().combined(Transition::offset(0.0, 16.0)).springs(rune::SpringPair::new(rune::Spring::new(0.28, 0.0), rune::Spring::new(0.18, 0.0)))
            } else {
                Transition::none()
            };
            let dock_wrap = row().key("np-mobile-dock-wrap").pin(Some(0.0), None, Some(0.0), Some(safe_b + MOBILE_DOCK_GAP)).justify_center().transition(dock_tr).child(dock_row);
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
        let pane_tr = if settled && !s.settings.reduce_motion {
            if mobile {
                if switching {
                    let dir = if tab == NpTab::Lyrics { 1.0 } else { -1.0 };
                    let enter = Transition::opacity().combined(Transition::offset(22.0 * dir, 0.0)).combined(Transition::scale(0.985));
                    let exit = Transition::opacity().combined(Transition::offset(-18.0 * dir, 0.0)).combined(Transition::scale(0.985));
                    Transition::asymmetric(enter, exit).springs(rune::SpringPair::new(rune::Spring::new(0.28, 0.0), rune::Spring::new(0.20, 0.0)))
                } else {
                    let enter = Transition::opacity().combined(Transition::offset(0.0, 26.0)).combined(Transition::scale(0.98));
                    let exit = Transition::opacity().combined(Transition::offset(0.0, 22.0)).combined(Transition::scale(0.98));
                    Transition::asymmetric(enter, exit).springs(rune::SpringPair::new(rune::Spring::new(0.30, 0.0), rune::Spring::new(0.22, 0.0)))
                }
            } else if switching {
                let enter = Transition::opacity().combined(Transition::scale(0.985)).combined(Transition::offset(0.0, 10.0));
                let exit = Transition::opacity().combined(Transition::scale(0.985)).combined(Transition::offset(0.0, -8.0));
                Transition::asymmetric(enter, exit).springs(rune::SpringPair::new(rune::Spring::new(0.26, 0.0), rune::Spring::new(0.18, 0.0)))
            } else {
                let enter = Transition::opacity().combined(Transition::offset(20.0, 0.0)).combined(Transition::scale(0.985));
                let exit = Transition::opacity().combined(Transition::offset(16.0, 0.0)).combined(Transition::scale(0.985));
                Transition::asymmetric(enter, exit).springs(rune::SpringPair::new(rune::Spring::new(0.30, 0.0), rune::Spring::new(0.22, 0.0)))
            }
        } else {
            Transition::none()
        };
        let mut pane = el()
            .key(format!("np-body-{tab:?}"))
            .absolute(pane_x, 0.0)
            .w(pane_w)
            .h(pane_h)
            .offset((1.0 - p_anim) * if front { 12.0 } else { 8.0 }, 0.0)
            .animated_changes()
            .motion(slide)
            .transition(pane_tr);
        if p_anim < 0.999 {
            pane = pane.opacity(p_anim);
        }
        root = root.child(pane.child(body.instant_changes()));
        if mobile_panel {
            let hdr_y = safe_t;
            let hdr_w = (w - 32.0).max(240.0);
            let hdr_x = ((w - hdr_w) * 0.5).round();
            let panel_circle = |key: &'static str, lbl: &'static str, ic: &'static rune::Icon, ic_sz: f32| {
                let mut b = row().key(key).role("button").label(lbl).help(lbl).w(38.0).h(38.0).radius(19.0).center().cursor(Cursor::Pointer).glow_press(19.0);
                if light {
                    b = b.shadow(2.0, 8.0, th::rgba(0x111118, 0.08));
                }
                b.child(crate::ui::design::surface_glass_layer(fx::SurfaceGlass::FrostedPill, 19.0, 0.0, false))
                    .child(el().absolute(0.0, 0.0).w_full().h_full().radius(19.0).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
                    .child(icon(ic, ic_sz).color(th::text().alpha(0.92)))
            };
            let back_btn = panel_circle("np-panel-back", S::BackToPlayer.get(lang), &ui_icons::CHEVRON_DOWN, 19.0).on_press(|s: &mut State| {
                crate::haptic::tick();
                s.set_np_tab(NpTab::Closed);
            });
            let seg_style = TextStyle::new(13.0, 620.0).family(th::SANS).tracking(-0.1).lh(16.0);
            let q_on = tab == NpTab::Queue;
            let l_on = tab == NpTab::Lyrics;
            let l_missing = s.lyrics_missing();
            let mut q_seg = row()
                .key("np-seg-queue")
                .role("button")
                .label(S::Queue.get(lang))
                .checked(q_on)
                .h(32.0)
                .px(14.0)
                .radius(16.0)
                .center()
                .cursor(Cursor::Pointer)
                .glow_press(16.0)
                .on_press(|s: &mut State| {
                    crate::haptic::tick();
                    s.set_np_tab(NpTab::Queue);
                    s.queue_placed = None;
                    crate::app::clear_scroll("np-queue");
                });
            if q_on {
                q_seg = q_seg.child(crate::ui::design::surface_glass_layer(fx::SurfaceGlass::ControlActive, 16.0, 0.25, false));
            }
            q_seg = q_seg.child(el().absolute(0.0, 0.0).w_full().h_full().radius(16.0).fill(rune::Color::TRANSPARENT).hov(th::glass_hover())).child(label(
                S::Queue.get(lang),
                seg_style,
                if q_on { th::text() } else { th::text2() },
            ));
            let mut l_seg = row()
                .key("np-seg-lyrics")
                .role("button")
                .label(if l_missing { S::NoLyricsShort.get(lang) } else { S::Lyrics.get(lang) })
                .checked(l_on)
                .h(32.0)
                .px(14.0)
                .radius(16.0)
                .center();
            if l_on {
                l_seg = l_seg.child(crate::ui::design::surface_glass_layer(fx::SurfaceGlass::ControlActive, 16.0, 0.25, false));
            }
            if !l_missing {
                l_seg = l_seg
                    .cursor(Cursor::Pointer)
                    .glow_press(16.0)
                    .child(el().absolute(0.0, 0.0).w_full().h_full().radius(16.0).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()))
                    .on_press(|s: &mut State| {
                        crate::haptic::tick();
                        s.set_np_tab(NpTab::Lyrics);
                    });
            }
            l_seg = l_seg.child(label(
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
            let mut seg_pill = row().key("np-panel-seg").h(38.0).px(3.0).py(3.0).gap(2.0).radius(19.0).continuous_corners().items_center();
            if light {
                seg_pill = seg_pill.shadow(2.0, 8.0, th::rgba(0x111118, 0.08));
            }
            let seg_pill = seg_pill.child(crate::ui::design::surface_glass_layer(fx::SurfaceGlass::FrostedPill, 19.0, 0.0, false)).child(q_seg).child(l_seg);
            let share_slot = if let Some(track) = s.current() {
                let track_link = match track.albums.first() {
                    Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, track.id),
                    None => format!("https://music.yandex.ru/track/{}", track.id),
                };
                let share_title = format!("{} — {}", track.artists_line(), track.full_title());
                panel_circle("np-panel-share", S::Share.get(lang), &ui_icons::SHARE, 18.5).on_press(move |_s: &mut State, tx: &mut Tx| {
                    State::share_link(tx, share_title.clone(), track_link.clone(), "np-panel-share");
                })
            } else {
                el().w(38.0).h(38.0)
            };
            let hdr_tr = if settled && !s.settings.reduce_motion {
                Transition::opacity().combined(Transition::offset(0.0, -10.0)).springs(rune::SpringPair::new(rune::Spring::new(0.28, 0.0), rune::Spring::new(0.18, 0.0)))
            } else {
                Transition::none()
            };
            let panel_hdr = row()
                .key("np-mobile-panel-hdr")
                .absolute(hdr_x, hdr_y)
                .w(hdr_w)
                .h(kit::MOBILE_TOP_H)
                .items_center()
                .justify_between()
                .transition(hdr_tr)
                .child(back_btn)
                .child(seg_pill)
                .child(share_slot);
            root = root.child(panel_hdr);
            root = root.child(dock::mobile_bar_in_np(s, w, safe_b + 12.0));
        }
    }
    root
}
