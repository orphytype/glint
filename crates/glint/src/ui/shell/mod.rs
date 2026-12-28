mod chrome;
mod holiday;
mod island;
pub(crate) mod pine;
use holiday as new_year;

use rune::{Cx, El, Transition, col, el};

use self::chrome::{concave_fillet_tl, mobile_topbar, np_close, titlebar};
use self::island::island;
use crate::app::{Page, Session, State};
use crate::fx;
use crate::theme as th;
use crate::ui::kit::{self, BAR_GAP, BAR_H, RAIL_W, TITLE_H};
use crate::ui::{dock, login, np, pages};

const PAINT_PAGE: i16 = -1;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let zoom = s.settings.ui_scale.factor();
    cx.zoom(zoom);
    #[cfg(not(target_os = "android"))]
    cx.titlebar_height(kit::CAPTION_H * zoom.max(1.0));
    s.sys_light.set(!cx.system_dark());
    th::set_light(s.is_light());
    cx.reduced_motion(s.settings.reduce_motion);
    cx.foreground(th::text());
    cx.caption_color(th::text2());
    cx.help_look(kit::help_look(!s.is_light()));
    let measured = cx.layout_size("app");
    let [w, h] = measured.unwrap_or([1280.0, 800.0]);
    if let Some(size) = measured {
        let prev = s.win_size.replace(size);
        if prev != [0.0, 0.0] && ((prev[0] - w).abs() > 0.5 || (prev[1] - h).abs() > 0.5) {
            if !s.is_resizing()
                && let Some(app) = &s.app
            {
                app.wake();
            }
            s.resized_at.set(s.now);
        }
    }
    s.win_w.set(w);
    if !s.headless
        && !fx::gpu_up()
        && let Some(launch) = super::splash::view(s)
    {
        return col().key("app").w_full().h_full().fill(th::bg()).child(launch);
    }
    if s.bugs_alive() {
        measure_bugs(s, cx, h);
    }
    let safe = cx.safe_area();
    let kb = cx.keyboard_inset();
    let ins = cx.chrome_insets();
    let mobile = w < kit::MOBILE_BREAKPOINT;
    let tablet = !mobile && w < kit::TABLET_BREAKPOINT;
    kit::set_layout_env(mobile, tablet, safe, kb, [ins.leading, ins.trailing]);
    let logged_in = s.session != Session::LoggedOut;
    let np_open = s.np_open && s.current().is_some();
    let np_t = s.np.t.clamp(0.0, 1.0);
    let np_full = np_open && !s.np_dragging && np_t >= 0.998;
    let np_moving = (np_t > 0.001 || s.np.v != 0.0 || s.np_dragging) && s.current().is_some();
    if np_full {
        s.art.clear_watched();
    } else {
        s.art.begin_view();
    }
    let stage_home = s.page == Page::Home;
    let bar_on = logged_in && s.bar_active() && !stage_home;
    let bar_vis = logged_in && s.bar_visible();
    kit::set_bar_on(bar_on);
    let on_card = logged_in && !np_open && s.vol_visible() && (s.vol_card_hover || s.vol_bridge_hover);
    let on_surface = s.over_titlebar || (bar_on && !np_open && s.over_bar) || on_card;
    kit::set_under(on_surface);

    let desktop_chrome = logged_in && !mobile && !np_full;
    let mut app = col()
        .key("app")
        .w_full()
        .h_full()
        .fill(if desktop_chrome { th::chrome_bg() } else { th::bg() })
        .hover_motion_within(rune::Spring::new(0.16, 0.0), rune::Spring::new(0.24, 0.0))
        .on_button(|s: &mut State, btn, _tx| match btn {
            rune::PointerButton::Back if s.session != Session::LoggedOut => s.step_back(false),
            rune::PointerButton::Forward if s.session != Session::LoggedOut && s.can_forward() => {
                s.go_forward();
                true
            }
            _ => false,
        })
        .child(el().key("fx-pulse").absolute(0.0, 0.0).size(0.0, 0.0).live_offset(&s.fx_pulse).transition(Transition::none()));
    if s.can_step_back() {
        app = app.on_back_gesture(|s: &mut State, ev, _tx| match ev {
            rune::BackGestureEvent::Committed => s.step_back(false),
            rune::BackGestureEvent::Started { .. } | rune::BackGestureEvent::Progressed { .. } | rune::BackGestureEvent::Cancelled => true,
        });
    }
    if logged_in {
        if !np_full {
            let page_tr = if stage_home || np_open || np_moving || s.headless || s.settings.reduce_motion {
                Transition::none()
            } else {
                let enter = if s.page_dir > 0.1 {
                    Transition::opacity().combined(Transition::offset(if mobile { 20.0 } else { 12.0 }, 0.0))
                } else if s.page_dir < -0.1 {
                    Transition::opacity().combined(Transition::offset(if mobile { -16.0 } else { -10.0 }, 0.0))
                } else {
                    Transition::opacity().combined(Transition::offset(0.0, if mobile { 6.0 } else { 5.0 }))
                };
                let exit = if mobile { Transition::none() } else { Transition::opacity() };
                let springs = rune::SpringPair::new(rune::Spring::new(if mobile { 0.20 } else { 0.21 }, 0.0), rune::Spring::new(if mobile { 0.09 } else { 0.10 }, 0.0));
                Transition::asymmetric(enter, exit).springs(springs)
            };
            let stage_h = h;
            let page = pages::page(s, w, stage_h).transition(page_tr).motion(rune::Spring::NONE);
            let stage = if desktop_chrome {
                let corners = [0.0, 0.0, 0.0, kit::STAGE_R];
                el().key("page-stage")
                    .pin(Some(kit::rail_w()), Some(0.0), Some(0.0), Some(0.0))
                    .fill(th::bg())
                    .corners(corners)
                    .continuous_corners()
                    .clip_corners(corners)
                    .paint_order(PAINT_PAGE)
                    .transition(Transition::none())
                    .motion(rune::Spring::NONE)
                    .child(page)
            } else {
                let mut st = el()
                    .key("page-stage")
                    .pin(Some(kit::rail_w()), Some(0.0), Some(0.0), Some(0.0))
                    .paint_order(PAINT_PAGE)
                    .transition(Transition::none())
                    .motion(rune::Spring::NONE);
                if mobile && (np_open || np_moving) && !np_full && np_t > 0.001 {
                    let bg_r = (20.0 * np_t).round();
                    st = st.scale(1.0 - 0.055 * np_t).radius(bg_r).continuous_corners().clip_rounded(bg_r);
                } else if !stage_home {
                    st = st.clip_rounded(0.0);
                }
                st.child(page)
            };
            let any_glass_overlay = bar_vis || s.lightbox_visible() || !s.toasts.is_empty() || s.island_pop.t > 0.002;
            let need_snap = mobile || !stage_home || any_glass_overlay;
            app = app.child(stage);
            if need_snap {
                app = app.child(kit::snapshot());
            }
            if mobile {
                let veil_h = if stage_home { kit::MOBILE_NAV_H + kit::safe_bottom() + 52.0 } else { kit::foot_room() + 68.0 };
                app = app.child(kit::veil_bottom(veil_h));
            } else if !stage_home {
                let veil_h = if bar_on { BAR_H + BAR_GAP + 28.0 } else { 40.0 };
                app = app.child(kit::veil_bottom(veil_h));
            }
            if mobile {
                app = app.child(dock::mobile_nav(s, w, np_t));
            } else {
                app = app.child(kit::page_scrollbar(h)).child(dock::rail(s, w, ins.leading, np_t));
            }
        }
        if bar_vis && ((mobile && !stage_home) || (!mobile && (np_open || stage_home))) && !np_full {
            kit::set_under(on_card);
            app = app.child(if mobile { dock::mobile_bar(s, w, np_open, np_t) } else { dock::bar(s, w, np_open, np_t) });
            kit::set_under(on_surface);
        }
        if np_open || np_moving {
            if mobile && !np_full && np_t > 0.001 {
                app = app.child(el().key("np-mobile-scrim").absolute(0.0, 0.0).w_full().h_full().fill(th::rgba(0x000000, 0.48 * np_t)).transition(Transition::none()));
            }
            app = app.child(np::page(s, w, h, if np_full { 1.0 } else { np_t }, np_open, np_full));
        }
        if bar_vis && !mobile && !np_open && !stage_home {
            kit::set_under(on_card);
            app = app.child(dock::bar(s, w, false, np_t));
            kit::set_under(on_surface);
        }
        let np_top_overlay = s.lightbox_visible() || !s.toasts.is_empty() || s.island_pop.t > 0.002;
        if (np_open || np_moving) && np_top_overlay && fx::glass_enabled() {
            app = app.child(kit::snapshot().key("np-top-snap"));
        }
    } else {
        app = app.child(login::page(s));
    }
    kit::set_under(false);
    if desktop_chrome && !np_open {
        let nav_vis = (1.0 - (np_t / 0.48).clamp(0.0, 1.0)).clamp(0.0, 1.0);
        let nav_vis = nav_vis * nav_vis * (3.0 - 2.0 * nav_vis);
        if nav_vis > 0.01 {
            let mut fillet = concave_fillet_tl("ear-fillet-bl", kit::STAGE_R, true, th::chrome_bg()).absolute(RAIL_W - 1.0, TITLE_H - 1.0).offset(0.0, -(1.0 - nav_vis) * 6.0);
            if nav_vis < 0.999 {
                fillet = fillet.opacity(nav_vis);
            }
            app = app.child(fillet);
        }
    }
    app = app.child(if mobile { mobile_topbar(s, logged_in, np_open, np_t) } else { titlebar(s, w, ins.leading, ins.trailing, logged_in, np_open, np_t) });
    if logged_in && (np_open || np_moving) {
        let smooth = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let chrome_a = if np_full {
            1.0
        } else if np_open {
            smooth((np_t - 0.14) / 0.62)
        } else {
            smooth((np_t - 0.30) / 0.60)
        };
        if chrome_a > 0.005 && !mobile {
            app = app.child(np_close(s, ins.leading, chrome_a, np_open));
            if let Some(src) = np::source_header_pill(s, ins.leading, chrome_a, np_open, w) {
                app = app.child(src);
            }
            if s.np_settings_visible() {
                app = app.child(np::droplet_menu(s, ins.leading, w, h));
            }
            app = app.child(np::look_button(s, ins.leading, chrome_a, np_open));
        }
    }
    if logged_in && s.menu_visible() {
        app = app.child(super::menu::profile(s, cx, w, h));
    }
    if logged_in && s.vol_visible() {
        app = app.child(super::menu::volume(s, cx, w, h));
    }
    if logged_in && s.track_menu_visible() {
        app = app.child(super::menu::overlay(s, cx, w, h));
    }
    let over_settings = matches!(s.popover, Some(crate::app::Popover::EqPreset { .. } | crate::app::Popover::OutputDevice { .. }));
    if logged_in && s.popover_visible() && !over_settings {
        app = app.child(super::menu::popover(s, cx, w, h));
    }
    if logged_in && s.sheet_visible() {
        app = app.child(super::details::sheet(s, cx, w, h));
    }
    if s.download_confirm.is_some() {
        app = app.child(super::menu::download_confirm(s, w, h));
    }
    if s.delete_download_confirm.is_some() {
        app = app.child(super::menu::delete_download_confirm(s, w, h));
    }
    if logged_in && s.name_dialog.is_some() {
        app = app.child(super::menu::name_dialog(s, w));
    }
    if logged_in && s.delete_playlist_confirm.is_some() {
        app = app.child(super::menu::delete_playlist_confirm(s, w));
    }
    if logged_in && s.settings_visible() {
        app = app.child(super::settings::modal(s, w, h));
    }
    if logged_in && s.whats_new_visible() {
        app = app.child(super::settings::whats_new_modal(s, w, h));
    }
    if logged_in && s.popover_visible() && over_settings {
        app = app.child(super::menu::popover(s, cx, w, h));
    }
    if logged_in && s.lightbox_visible() {
        app = app.child(super::lightbox::view(s, cx, w, h));
    }
    let blizzard = s.blizzard_active();
    if logged_in && s.winter_active() && !s.settings.reduce_motion && !blizzard && !s.new_year_open && s.new_year_pop.t <= 0.002 {
        app = app.child(kit::snow_overlay(s, 0.0, 0.88));
    }
    if s.new_year_open || s.new_year_pop.t > 0.002 {
        app = app.child(new_year::view(s, w, h));
    }
    if logged_in && blizzard {
        app = app.child(kit::snow_overlay(s, 0.0, 1.0));
    }
    let mut app = app.child(island(s, w, h));
    if s.settings.show_fps {
        app = app.child(fps_hud(s, w, mobile));
    }
    match super::splash::view(s) {
        Some(launch) => app.child(launch),
        None => app,
    }
}

fn measure_bugs(s: &State, cx: &mut Cx<State>, h: f32) {
    let Some(layer) = cx.window_layout("bug-layer") else { return };
    let spots = pages::bug_spots(s)
        .into_iter()
        .filter_map(|(key, round)| {
            let r = cx.window_layout(&key)?;
            let id = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |a, b| (a ^ b as u64).wrapping_mul(0x100_0000_01b3));
            Some(crate::butterflies::Spot { id, rect: [r[0] - layer[0], r[1] - layer[1], r[2], r[3]], round })
        })
        .collect();
    let scroll = crate::app::page_scroll("home").map_or(0.0, |p| p[0]);
    *s.bug_geom.borrow_mut() = crate::butterflies::Geom { layer, scroll, view: [TITLE_H, h - kit::foot_room() + 24.0], spots };
}

#[track_caller]
pub(in crate::ui) fn chip_surface(_s: &State, radius: f32, alpha: f32) -> El {
    let a = alpha.clamp(0.0, 1.0);
    if fx::glass_enabled() {
        return el()
            .key("chip-bg")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius)
            .continuous_corners()
            .clip_rounded(radius)
            .transition(Transition::none())
            .motion(rune::Spring::NONE)
            .child(kit::glass_alpha(fx::Glass::Chip, radius, a));
    }
    el().key("chip-bg").absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().fill(th::chip_fill(a)).transition(Transition::none()).motion(rune::Spring::NONE)
}

fn fps_hud(s: &State, w: f32, mobile: bool) -> El {
    let light = s.is_light();
    let bg = if light { th::rgba(0xffffff, 0.78) } else { th::rgba(0x0b0b0e, 0.64) };
    let fg = if light { th::rgba(0x18181b, 0.80) } else { th::rgba(0xf4f4f5, 0.80) };
    let st = rune::TextStyle::new(if mobile { 10.0 } else { 10.5 }, 540.0).family(th::SANS).tracking(0.2).lh(13.0).features("'tnum' 1");
    let label_w = if mobile { 106.0 } else { 118.0 };
    let pill_w = label_w + if mobile { 14.0 } else { 16.0 };
    let pill = rune::row()
        .key("fps-hud")
        .w(pill_w)
        .h(if mobile { 18.0 } else { 21.0 })
        .px(if mobile { 7.0 } else { 8.0 })
        .radius(10.5)
        .continuous_corners()
        .center()
        .fill(bg)
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .child(kit::label("— FPS", st, fg).w(label_w).align(rune::Align::Center).live_text(&s.lives.fps_hud));
    if mobile {
        let x = ((w - pill_w) * 0.5).max(8.0).round();
        pill.absolute(x, kit::safe_top() + 2.0)
    } else if cfg!(target_os = "macos") {
        pill.pin(None, Some(8.0), Some(14.0), None)
    } else {
        pill.pin(None, Some(8.0), Some(152.0), None)
    }
}
