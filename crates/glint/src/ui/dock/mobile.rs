use rune::{Cursor, Drag, El, Icon, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use crate::app::{NpTab, Page, State};
use crate::fx::Glass;
use crate::i18n::S;
use crate::theme as th;
use crate::ui::blobs;
use crate::ui::design as ds;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, label};
use crate::ui::np::icons as ni;

pub fn mobile_nav(s: &State, _w: f32, np_t: f32) -> El {
    let items: [(Page, &'static Icon, &'static Icon, S); 4] = [
        (Page::Home, &icons::NAV_HOME, &icons::NAV_HOME_ON, S::Home),
        (Page::Explore, &icons::NAV_EXPLORE, &icons::NAV_EXPLORE_ON, S::Explore),
        (Page::Search, &icons::NAV_SEARCH, &icons::NAV_SEARCH_ON, S::Search),
        (Page::Library, &icons::NAV_LIBRARY, &icons::NAV_LIBRARY_ON, S::Collection),
    ];
    let safe_b = kit::safe_bottom();
    let lift = kit::MOBILE_NAV_LIFT;
    let total_h = kit::MOBILE_NAV_H + safe_b + lift;
    let np_e = np_t.clamp(0.0, 1.0);
    let np_e = 1.0 - (1.0 - np_e).powi(3);
    let dy = (total_h + 12.0) * np_e;
    let here = s.page.rail();

    let mut tabs = row().key("mobile-nav-row").w_full().h(kit::MOBILE_NAV_H).px(10.0).items_center();

    for (page, off, on_icon, name) in items {
        let on = !s.settings_open && here == page;
        let target = page.clone();
        let text_str = name.get(s.lang);
        let col_ink = if on { th::text() } else { th::text().alpha(0.56) };
        let btn = row()
            .key(format!("mnav-{}", page.key()))
            .role("button")
            .label(text_str)
            .checked(on)
            .grow(1.0)
            .h(48.0)
            .radius(13.0)
            .center()
            .cursor(Cursor::Pointer)
            .glow_press(13.0)
            .on_press(move |s: &mut State| {
                crate::haptic::tick();
                glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Select);
                s.close_settings();
                if target == Page::Library {
                    s.open_collection();
                } else {
                    s.go(target.clone());
                }
            })
            .child(icon(if on { on_icon } else { off }, 24.0).color(col_ink));
        tabs = tabs.child(btn);
    }

    col()
        .key("mobile-nav")
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .h(total_h)
        .pb(safe_b + lift)
        .offset(0.0, dy)
        .transition(Transition::none())
        .instant_changes()
        .on_press(|_s: &mut State| {})
        .child(tabs)
}

pub fn mobile_bar(s: &State, w: f32, np_open: bool, np_t: f32) -> El {
    let safe_b = kit::safe_bottom();
    let bottom = kit::MOBILE_NAV_H + safe_b + kit::MOBILE_NAV_LIFT + 8.0;
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let bar_e = if s.headless && s.bar_pop.t == 0.0 && s.page != Page::Home { 1.0 } else { smooth(s.bar_pop.t) };
    let np_out = if np_open { smooth(np_t / 0.55) } else { smooth((np_t - 0.12) / 0.65) };
    let vis = (bar_e * (1.0 - np_out)).clamp(0.0, 1.0);
    let dy = (1.0 - bar_e) * (kit::MOBILE_BAR_H + 20.0) + if np_open { 32.0 * np_out } else { 0.0 };
    mobile_bar_carousel(s, w, vis, bottom, dy, false)
}

pub fn mobile_bar_in_np(s: &State, w: f32, bottom: f32) -> El {
    mobile_bar_carousel(s, w, 1.0, bottom, 0.0, true)
}

fn mobile_bar_skeleton(s: &State, w: f32, vis: f32, bottom: f32, dy: f32) -> El {
    let light = th::light();
    let card_w = (w - 36.0).max(240.0);
    let left_x = ((w - card_w) * 0.5).round();
    let bar_r = ds::dock_r();
    let bar_bg = if light { th::rgba(0xf7f7fa, 0.24 * vis) } else { th::rgba(0x0b0c10, 0.26 * vis) };
    let bar_rim = th::sheet_border(vis);
    let bone = th::veil(0.08 * vis);
    let bone_soft = th::veil(0.055 * vis);
    let wave_title = s
        .wave_label
        .as_ref()
        .map(|(_, name, _)| match name {
            crate::app::FromName::Text(t) => t.clone(),
            crate::app::FromName::Word(w) => w.get(s.lang).to_owned(),
        })
        .unwrap_or_else(|| S::WaveTitle.get(s.lang).to_owned());
    let title_st = TextStyle::new(15.0, 600.0).family(th::SANS).lh(19.0);
    let card = el()
        .key("mbar-skeleton-card")
        .absolute(left_x, 0.0)
        .w(card_w)
        .h(kit::MOBILE_BAR_H)
        .radius(bar_r)
        .continuous_corners()
        .fill(bar_bg)
        .border(1.0, bar_rim)
        .shadow(6.0, 22.0, th::rgba(0x000000, if light { 0.12 } else { 0.44 } * vis))
        .transition(Transition::none())
        .child(kit::glass_alpha(Glass::Dock, bar_r, vis))
        .child(
            row()
                .w_full()
                .h_full()
                .pl(9.0)
                .pr(10.0)
                .gap(12.0)
                .items_center()
                .child(el().w(44.0).h(44.0).radius((bar_r - 8.0).max(8.0)).continuous_corners().fill(bone))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(6.0)
                        .child(label(wave_title, title_st, th::text().alpha(0.86 * vis)).truncate())
                        .child(el().w(104.0).h(9.0).radius(4.5).fill(bone_soft)),
                )
                .child(el().w(20.0).h(20.0).radius(10.0).fill(bone_soft))
                .child(row().w(40.0).h(40.0).radius(20.0).center().fill(th::veil(0.10 * vis)).child(kit::spin(icon(&icons::SPINNER, 18.0).color(th::text().alpha(0.90 * vis))))),
        );
    el().key("bar").pin(Some(0.0), None, Some(0.0), Some(bottom)).h(kit::MOBILE_BAR_H).offset(0.0, dy).transition(Transition::none()).instant_changes().child(card)
}

fn mobile_bar_carousel(s: &State, w: f32, vis: f32, bottom: f32, dy: f32, in_np_tab: bool) -> El {
    if !in_np_tab && s.player.wave_fetching && s.wave_label.is_some() {
        return mobile_bar_skeleton(s, w, vis, bottom, dy);
    }
    let Some(t) = s.current() else {
        if !in_np_tab && s.player.wave_fetching {
            return mobile_bar_skeleton(s, w, vis, bottom, dy);
        }
        return el();
    };
    let lang = s.lang;
    let card_w = (w - 28.0).max(240.0);
    let card_gap = 8.0;
    let step = card_w + card_gap;
    let offset_x = s.mbar_swipe.t;
    let (prev_t, next_t) = s.adjacent_tracks();
    let has_prev = s.can_prev();
    let has_next = s.can_next();

    let cov_sz = 44.0;
    let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let title_st = TextStyle::new(14.5, 600.0).family(th::SANS).lh(18.5);
    let artist_st = TextStyle::new(12.5, 440.0).family(th::SANS).lh(16.0);
    let light = th::light();
    let key_pfx = if in_np_tab { "npbar" } else { "mbar" };

    let build_card = |track: &glint_core::api::Track, idx: i32| -> El {
        let is_cur = idx == 0;
        let slot_dx = idx as f32 * step + offset_x;
        let dist = (slot_dx / step).abs().clamp(0.0, 1.0);
        let card_vis = (vis * (1.0 - 0.58 * dist)).clamp(0.0, 1.0);
        let left_x = ((w - card_w) * 0.5 + slot_dx).round();

        let cover_mark = if is_cur { if in_np_tab { "np-mini-cov" } else { "bar-cover-mark" } } else { "mbar-side-cov" };
        let cov_r = (ds::dock_r() - (kit::MOBILE_BAR_H - cov_sz) * 0.5).max(8.0);
        let mut cover = kit::playing_cover(s, track, cov_sz, cov_r, cover_mark);
        if is_cur && !in_np_tab {
            cover = cover.key("bar-cover");
        } else {
            cover = cover.key(format!("{key_pfx}-cov-{idx}-{}", track.id));
        }

        let info = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(1.5)
            .child(label(track.full_title(), title_st, th::text().alpha(card_vis)).truncate().min_w(0.0))
            .child(label(track.artists_line(), artist_st, th::fade(th::text2(), card_vis)).truncate().min_w(0.0));

        let mut track_area = row()
            .key(if is_cur { format!("{key_pfx}-now") } else { format!("{key_pfx}-now-{idx}") })
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .gap(10.0)
            .items_center()
            .child(cover)
            .child(info);

        if is_cur {
            track_area = track_area.role("button").label(if in_np_tab { S::BackToPlayer.get(lang) } else { S::NowPlaying.get(lang) }).cursor(Cursor::Pointer).on_drag(
                move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        d.data = 0.0;
                        s.mbar_swiping = false;
                    }
                    Phase::Move => {
                        if d.data == 0.0 {
                            if d.dx.abs() > 7.0 && d.dx.abs() >= d.dy.abs() * 0.8 {
                                d.data = 1.0;
                                s.mbar_swiping = true;
                            } else if !in_np_tab && d.dy < -8.0 && d.dy.abs() > d.dx.abs() {
                                d.data = 2.0;
                                s.np_dragging = true;
                            }
                        }
                        if d.data == 2.0 {
                            s.np_dragging = true;
                            s.mbar_swiping = false;
                            let h_drag = (s.win_size.get()[1] * 0.72).max(340.0);
                            s.np.t = (-d.dy / h_drag).clamp(0.0, 1.0);
                            s.np.v = 0.0;
                        } else if d.data == 1.0 {
                            let raw = d.dx * 1.25;
                            let blocked = (raw < 0.0 && !has_next) || (raw > 0.0 && !has_prev);
                            let limited = if blocked { raw * 0.28 } else { raw.clamp(-step * 1.15, step * 1.15) };
                            s.mbar_swipe.t = limited;
                            s.mbar_swipe.v = 0.0;
                        }
                    }
                    Phase::Up => {
                        let [raw_vx, vy] = d.velocity();
                        let vx = raw_vx * 1.25;
                        let off = s.mbar_swipe.t;
                        s.mbar_swiping = false;
                        if d.data == 2.0 || (!in_np_tab && s.np_dragging) {
                            let h_drag = (s.win_size.get()[1] * 0.72).max(340.0);
                            s.np_dragging = false;
                            s.np.v = (-vy / h_drag).clamp(-6.0, 6.0);
                            if !d.cancelled() && (s.np.t > 0.16 || vy < -260.0) {
                                crate::haptic::light();
                                s.set_np(true);
                            } else {
                                s.set_np(false);
                            }
                        } else if !d.cancelled() && d.data == 1.0 {
                            let go_next = has_next && (off < -step * 0.22 || (vx < -280.0 && off < -16.0));
                            let go_prev = has_prev && (off > step * 0.22 || (vx > 280.0 && off > 16.0));
                            if go_next {
                                s.next();
                                s.mbar_swipe.t = off + step;
                                s.mbar_swipe.v = vx.clamp(-2400.0, 2400.0);
                            } else if go_prev {
                                s.prev_track_forced();
                                s.mbar_swipe.t = off - step;
                                s.mbar_swipe.v = vx.clamp(-2400.0, 2400.0);
                            } else {
                                s.mbar_swipe.v = vx.clamp(-1800.0, 1800.0);
                            }
                        } else if !d.cancelled() && d.dx.abs() < 12.0 && d.dy.abs() < 12.0 {
                            crate::haptic::light();
                            if in_np_tab {
                                s.set_np_tab(NpTab::Closed);
                            } else {
                                s.set_np(true);
                            }
                        }
                    }
                },
            );
        }

        let mut content = row().key(format!("{key_pfx}-body-{idx}")).w_full().h_full().pl(9.0).pr(10.0).gap(10.0).items_center().child(track_area);

        if is_cur {
            content = content.child(kit::np_like_button(s, track, 42.0, 20.5)).child(kit::bar_play_btn(s, 42.0, 19.0));
        } else {
            let liked = s.is_liked(&track.id);
            content = content
                .child(row().w(42.0).h(42.0).center().child(icon(if liked { &ni::HEART_FILL } else { &ni::HEART }, 20.5).color(if liked {
                    th::like_red().alpha(card_vis)
                } else {
                    th::fade(th::text2(), card_vis)
                })))
                .child(row().w(42.0).h(42.0).radius(21.0).center().fill(th::veil(0.10 * card_vis)).child(icon(&ni::PLAY, 19.0).color(th::text().alpha(card_vis))));
        }

        let bar_r = ds::dock_r();
        let bg_a = if in_np_tab { if light { 0.34 } else { 0.32 } } else { 0.24 };
        let bar_bg = if light { th::rgba(0xf7f7fa, bg_a * card_vis) } else { th::rgba(0x111217, bg_a * card_vis) };
        let bar_tint = blobs::cover_tint(s.palette.wave, light, (if light { 0.07 } else { 0.16 }) * card_vis);
        let bar_rim = th::sheet_border(card_vis);

        let mut inner = el()
            .key(format!("{key_pfx}-clip-{idx}"))
            .w_full()
            .h_full()
            .clip_rounded(bar_r)
            .transition(Transition::none())
            .children(bar_tint.map(|tint| el().key(format!("{key_pfx}-tint-{idx}")).absolute(0.0, 0.0).w_full().h_full().fill(tint).transition(Transition::none())));

        if is_cur {
            let wall_live = s.update_dock_wall_live(card_w, kit::MOBILE_BAR_H, frac);
            let wall_col = if light { th::rgba(0x000000, 0.065 * card_vis) } else { th::rgba(0xffffff, 0.095 * card_vis) };
            inner = inner.child(el().key(format!("{key_pfx}-prog-wall")).fill(wall_col).live_rect(wall_live).transition(Transition::none()));
        }
        inner = inner.child(content);

        let mut card_el = el()
            .key(if is_cur { format!("{key_pfx}-card-cur") } else { format!("{key_pfx}-card-{idx}") })
            .absolute(left_x, 0.0)
            .w(card_w)
            .h(kit::MOBILE_BAR_H)
            .radius(bar_r)
            .continuous_corners()
            .fill(bar_bg)
            .border(1.0, bar_rim)
            .shadow(6.0, 24.0, th::rgba(0x000000, if light { 0.12 } else { 0.44 } * card_vis))
            .transition(Transition::none())
            .instant_changes();
        card_el = card_el.child(kit::glass_alpha(Glass::Dock, bar_r, card_vis));
        card_el.child(inner)
    };

    let bar_tr = if in_np_tab && !s.settings.reduce_motion {
        Transition::opacity().combined(Transition::offset(0.0, 18.0)).springs(rune::SpringPair::new(rune::Spring::new(0.28, 0.0), rune::Spring::new(0.18, 0.0)))
    } else {
        Transition::none()
    };
    let mut strip = el()
        .key(if in_np_tab { "np-mobile-bar" } else { "bar" })
        .pin(Some(0.0), None, Some(0.0), Some(bottom))
        .h(kit::MOBILE_BAR_H)
        .offset(0.0, dy)
        .transition(bar_tr)
        .instant_changes();

    if let Some(pt) = prev_t {
        strip = strip.child(build_card(pt, -1));
    }
    if let Some(nt) = next_t {
        strip = strip.child(build_card(nt, 1));
    }
    strip.child(build_card(t, 0))
}
