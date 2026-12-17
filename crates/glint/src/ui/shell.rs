//! The window. Back to front: the page backdrop, the current page (beside the rail), the frame
//! snapshot (the one copy of the frame that all the blur is made from), the progressive blur at the
//! bottom of the page, the rail, the title bar (the way back), the player bar, the menus
//! and the toasts. The Now Playing page covers the rail and the bar with its own player; while it
//! comes or goes it is drawn over them, on its own spring (`State::np`).

use std::f32::consts::FRAC_PI_2;

use rune::{Cursor, Cx, El, Shape, Transition, canvas, el, icon, row};

use super::icons;
use super::kit::{self, BAR_GAP, BAR_H, GlowPress as _, Hover as _, RAIL_W, TITLE_H, label};
use super::{dock, ds, login, np, pages};
use crate::app::{LibTab, Page, Session, State};
use crate::fx;
use crate::i18n::S;
use crate::theme::{self as th};
use rune::{TextStyle, col};
use rune_kit::{ControlSize, IconButton, IconButtonVariant};

/// Where the backdrop and the page paint among the window's layers: under everything else, by
/// order and not only by place in the tree. A page that is leaving (another tab was opened) keeps
/// fading for a moment, and RUNE moves a leaving element to the end of the tree. Without an order
/// the old page painted over the player bar until it had faded.
const PAINT_PAGE: i16 = -1;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    // The look follows the OS setting via RUNE before anything below reads a colour.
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
    // Until the GPU takes over, the launch screen covers the whole window so the page under
    // it is left out.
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
    let np_full = np_open && np_t >= 0.999;
    let np_moving = (np_t > 0.001 || s.np.v != 0.0 || s.np_dragging) && s.current().is_some();
    // Pause `view_gen` while full-screen Now Playing hides the underlying page so its covers stay
    // cached and never reload or blink when collapsing Now Playing.
    if np_full {
        s.art.clear_watched();
    } else {
        s.art.begin_view();
    }
    // The player bar is shown while something plays, except on Home (which has its own inline player).
    let stage_home = s.page == Page::Home;
    let bar_on = logged_in && s.bar_active() && !stage_home;
    let bar_vis = logged_in && s.bar_visible();
    kit::set_bar_on(bar_on);
    kit::set_ripples(s.now, &s.ripples);
    // What the pointer is on, of the surfaces that float over the page: the page (and, under the
    // volume card, the bar) is built taking no hover while it is on one.
    let on_card = logged_in && !np_open && s.vol_visible() && (s.vol_card_hover || s.vol_bridge_hover);
    let on_surface = s.over_titlebar || (bar_on && !np_open && s.over_bar) || on_card;
    kit::set_under(on_surface);

    // Hover washes and the group styles they drive come up over a moment instead of at once.
    let desktop_chrome = logged_in && !mobile && !np_full;
    let mut app = col()
        .key("app")
        .w_full()
        .h_full()
        .fill(if desktop_chrome { th::chrome_bg() } else { th::bg() })
        .hover_motion_within(rune::Spring::new(0.16, 0.0), rune::Spring::new(0.24, 0.0))
        .child(el().key("fx-pulse").absolute(0.0, 0.0).size(0.0, 0.0).live_offset(&s.fx_pulse).transition(Transition::none()));
    if logged_in {
        if !np_full {
            // Stationary clipped page viewport (`page-stage`) + RUNE-native GPU compositor
            // transitions: zero per-frame Rust view rebuilds during navigation, zero layout shift,
            // crisp directional micro-glide on enter, and fast stationary dissolve on exit.
            let page_tr = if stage_home || np_open || s.headless || s.settings.reduce_motion {
                Transition::none()
            } else {
                let enter = if s.page_dir > 0.1 {
                    Transition::opacity().combined(Transition::offset(if mobile { 20.0 } else { 12.0 }, 0.0))
                } else if s.page_dir < -0.1 {
                    Transition::opacity().combined(Transition::offset(if mobile { -16.0 } else { -10.0 }, 0.0))
                } else {
                    Transition::opacity().combined(Transition::offset(0.0, if mobile { 6.0 } else { 5.0 }))
                };
                // On mobile, unmount outgoing scroll pages immediately so two full-screen
                // virtualized scroll containers never overlap in offscreen transition layers.
                let exit = if mobile { Transition::none() } else { Transition::opacity() };
                let springs = rune::SpringPair::new(
                    rune::Spring::new(if mobile { 0.20 } else { 0.21 }, 0.0),
                    rune::Spring::new(if mobile { 0.09 } else { 0.10 }, 0.0),
                );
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
                if !stage_home {
                    st = st.clip_rounded(0.0);
                }
                st.child(page)
            };
            // Capture the post-page backdrop snapshot only when chrome above the page needs it
            // (veil/dock on non-Home pages, mobile chrome, or active overlays). Desktop Home
            // already carries `hm-snap` for its own glass controls and has flat rail/titlebar.
            let any_overlay = bar_vis
                || s.menu_visible()
                || s.vol_visible()
                || s.track_menu_visible()
                || s.popover_visible()
                || s.sheet_visible()
                || s.settings_visible()
                || s.name_dialog.is_some()
                || s.download_confirm.is_some()
                || s.delete_playlist_confirm.is_some()
                || s.delete_download_confirm.is_some();
            let need_snap = mobile || !stage_home || any_overlay;
            app = app.child(stage);
            if need_snap {
                app = app.child(kit::snapshot());
            }
            if mobile {
                let veil_h = if stage_home {
                    kit::MOBILE_NAV_H + kit::safe_bottom() + 52.0
                } else {
                    kit::foot_room() + 68.0
                };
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
        // Opening (or sliding off when returning to Home, or always on mobile where Now Playing is
        // a full-screen vertical sheet sliding over the bar without reparenting active touch drags).
        if bar_vis && ((mobile && !stage_home) || (!mobile && (np_open || stage_home))) && !np_full {
            kit::set_under(on_card);
            app = app.child(if mobile { dock::mobile_bar(s, w, np_open, np_t) } else { dock::bar(s, w, np_open, np_t) });
            kit::set_under(on_surface);
        }
        // Mount Now Playing on the very same commit `np_open` flips true so `hm-cover`/`bar-cover`
        // leaves and `np-cover` enters together, letting `matched("np-cover")` fly smoothly on open.
        if np_open || np_moving {
            app = app.child(np::page(s, w, h, if np_full { 1.0 } else { np_t }, np_open, np_full));
        }
        // Snapshot the Now Playing layer for desktop frosted glass chrome (`np_close`, desktop popovers).
        // Mobile Now Playing uses opaque sheets and has no glass close button, so skipping this avoids
        // an extra full-screen framebuffer copy and blur pyramid every frame on phones.
        let np_overlay = s.menu_visible() || s.track_menu_visible() || s.popover_visible() || s.sheet_visible();
        if !mobile && ((np_full && np_overlay) || ((np_open || np_moving) && fx::glass_enabled())) {
            app = app.child(kit::snapshot().key("np-top-snap"));
        }
        // Closing (or browsing) on desktop: bar sits above the fading `np` curtain so `bar-cover`
        // flies cleanly back down into the mini-player without being hidden behind `np-canvas`.
        if bar_vis && !mobile && !np_open && !stage_home {
            kit::set_under(on_card);
            app = app.child(dock::bar(s, w, false, np_t));
            kit::set_under(on_surface);
        }
    } else {
        app = app.child(login::page(s));
    }
    kit::set_under(false);
    if desktop_chrome && !np_open {
        let nav_vis = (1.0 - (np_t / 0.48).clamp(0.0, 1.0)).clamp(0.0, 1.0);
        let nav_vis = nav_vis * nav_vis * (3.0 - 2.0 * nav_vis);
        if nav_vis > 0.01 {
            let mut fillet = concave_fillet_tl("ear-fillet-bl", kit::STAGE_R, true, th::chrome_bg())
                .absolute(RAIL_W - 1.0, TITLE_H - 1.0)
                .offset(0.0, -(1.0 - nav_vis) * 6.0);
            if nav_vis < 0.999 {
                fillet = fillet.opacity(nav_vis);
            }
            app = app.child(fillet);
        }
    }
    app = app.child(if mobile {
        mobile_topbar(s, logged_in, np_open, np_t)
    } else {
        titlebar(s, w, ins.leading, ins.trailing, logged_in, np_open, np_t)
    });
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
        if chrome_a > 0.005 && !mobile && !np::compact_close(s, w, h) {
            app = app.child(np_close(s, ins.leading, chrome_a, np_open));
        }
    }
    if logged_in && s.menu_visible() {
        app = app.child(super::menu::profile(s, cx, w, h));
    }
    if logged_in && !np_open && s.vol_visible() {
        app = app.child(super::menu::volume(s, cx, w, h));
    }
    if logged_in && s.track_menu_visible() {
        app = app.child(super::menu::overlay(s, cx, w, h));
    }
    // A menu opened from Settings goes over its dialog; every other one under it.
    let over_settings = matches!(s.popover, Some(crate::app::Popover::EqPreset { .. }));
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
    if logged_in && s.popover_visible() && over_settings {
        app = app.child(super::menu::popover(s, cx, w, h));
    }
    let app = app.child(island(s, w));
    // The launch screen covers everything while the app starts under it.
    match super::splash::view(s) {
        Some(launch) => app.child(launch),
        None => app,
    }
}

/// Where the butterflies' layer on Home is, and what in it they keep clear of and land on, from the
/// last layout (`bugs::Geom`): all in the layer's points, with the page's scroll at that moment.
fn measure_bugs(s: &State, cx: &mut Cx<State>, h: f32) {
    let Some(layer) = cx.window_layout("bug-layer") else { return };
    let spots = pages::bug_spots(s)
        .into_iter()
        .filter_map(|(key, round)| {
            let r = cx.window_layout(&key)?;
            let id = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |a, b| (a ^ b as u64).wrapping_mul(0x100_0000_01b3));
            Some(crate::bugs::Spot { id, rect: [r[0] - layer[0], r[1] - layer[1], r[2], r[3]], round })
        })
        .collect();
    let scroll = crate::app::page_scroll("home").map_or(0.0, |p| p[0]);
    *s.bug_geom.borrow_mut() = crate::bugs::Geom { layer, scroll, view: [TITLE_H, h - kit::foot_room() + 24.0], spots };
}

/// Contextual place label and breadcrumb rendered inside the desktop header right of the
/// back/forward arrows, removing redundant page-kind pills and extra title rows from page bodies.
fn header_context(s: &State) -> El {
    let lang = s.lang;
    let title_style = TextStyle::new(14.0, 580.0).family(th::SANS).tracking(-0.15).lh(18.0);
    let crumb_style = TextStyle::new(13.5, 500.0).family(th::SANS).lh(18.0);
    let sep = || icon(&icons::CHEVRON_RIGHT, 13.0).color(th::text3());
    let crumb_btn = |key: &'static str, text: String, on_press: fn(&mut State)| {
        row()
            .key(key)
            .role("button")
            .label(text.as_str())
            .h(28.0)
            .px(8.0)
            .radius(14.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .no_window_drag()
            .hov(th::glass_hover())
            .press(th::glass_press())
            .on_press(on_press)
            .child(label(text, crumb_style, th::text2()).truncate())
    };
    let current_text = |text: String| label(text, title_style, th::text()).truncate().min_w(0.0);

    let mut trail = row().key("header-context").min_w(0.0).gap(6.0).items_center();
    match &s.page {
        Page::Home => {
            trail = trail.child(current_text(S::Home.get(lang).to_owned()));
        }
        Page::Explore => {
            trail = trail.child(current_text(S::Explore.get(lang).to_owned()));
        }
        Page::Search => {
            let q = s.search.edit.text.trim();
            if q.is_empty() {
                trail = trail.child(current_text(S::Search.get(lang).to_owned()));
            } else {
                trail = trail
                    .child(crumb_btn("hdr-search-root", S::Search.get(lang).to_owned(), |s: &mut State| {
                        s.search.edit.clear();
                        s.run_search(String::new());
                    }))
                    .child(sep())
                    .child(label(q.to_owned(), title_style, th::text()).truncate().max_w(260.0));
            }
        }
        Page::Library => {
            let sub_name: Option<S> = match s.library.tab {
                LibTab::Overview => None,
                LibTab::Tracks => Some(S::Liked),
                LibTab::Playlists => Some(S::MyPlaylists),
                LibTab::Albums => Some(S::FavoriteAlbums),
                LibTab::Artists => Some(S::FavoriteArtists),
                LibTab::Downloads => Some(S::DownloadedTracks),
                LibTab::Dislikes => Some(S::MyDislikes),
            };
            match sub_name {
                None => trail = trail.child(current_text(S::Collection.get(lang).to_owned())),
                Some(sub) => {
                    trail = trail
                        .child(crumb_btn("hdr-lib-root", S::Collection.get(lang).to_owned(), |s: &mut State| {
                            s.load_library_tab(LibTab::Overview);
                        }))
                        .child(sep())
                        .child(current_text(sub.get(lang).to_owned()));
                }
            }
        }
        Page::Artist(_) => {
            if s.detail.showing_all {
                let artist_name = if s.detail.title.is_empty() {
                    S::Artist.get(lang).to_owned()
                } else {
                    s.detail.title.clone()
                };
                trail = trail
                    .child(crumb_btn("hdr-artist-back", artist_name, |s: &mut State| {
                        s.detail.showing_all = false;
                    }))
                    .child(sep())
                    .child(current_text(S::AllTracks.get(lang).to_owned()));
            } else {
                trail = trail.child(current_text(S::Artist.get(lang).to_owned()));
            }
        }
        Page::Album(_) => {
            let kind = crate::app::release_kind_name(s.detail.release_kind.as_deref());
            trail = trail.child(current_text(kind.get(lang).to_owned()));
        }
        Page::Playlist(..) => {
            trail = trail.child(current_text(S::Playlist.get(lang).to_owned()));
        }
        Page::Downloads => {
            trail = trail.child(current_text(S::DownloadManager.get(lang).to_owned()));
        }
    }
    trail
}

/// Draws a smooth concave inverse-quarter-circle corner fillet matching `STAGE_R` in `fill`.
/// Uses a 1 pt overlap on the left (and optionally top) edge so fractional DPI scaling never
/// reveals a hairline seam against the adjacent solid chrome surface.
fn concave_fillet_tl(key: &'static str, r: f32, top_overlap: bool, fill: rune::Color) -> El {
    let top_pad = if top_overlap { 1.0 } else { 0.0 };
    let w = r + 1.0;
    let h = r + top_pad;
    let steps = 20usize;
    let mut pts = Vec::with_capacity(steps + 5);
    pts.push([0.0, 0.0]);
    pts.push([w, 0.0]);
    if top_overlap {
        pts.push([w, top_pad]);
    }
    let cx = w;
    let cy = h;
    for i in 0..=steps {
        let a = -FRAC_PI_2 - FRAC_PI_2 * (i as f32 / steps as f32);
        pts.push([cx + r * a.cos(), cy + r * a.sin()]);
    }
    pts.push([0.0, h]);
    canvas(Shape::new().fill(pts, fill).view_box(w, h))
        .key(key)
        .w(w)
        .h(h)
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
}

/// Top desktop chrome: an adaptive black ear on the top-left housing back/forward buttons and the
/// current page place with smooth concave fillets into the rail and top edge, transparent window
/// drag space across the right so the page rises to y = 0 behind the window controls, and optional
/// status pills on the right.
fn titlebar(s: &State, w: f32, lead: f32, trail: f32, logged_in: bool, np: bool, np_t: f32) -> El {
    let left = if logged_in && !np { RAIL_W } else { 0.0 };
    let pl = if left > 0.0 {
        ((lead - left).max(0.0) + 12.0).max(12.0)
    } else {
        lead + kit::CHROME_INSET
    };
    let mut r = row()
        .key("titlebar")
        .pin(Some(left), Some(0.0), Some(0.0), None)
        .h(TITLE_H)
        .pr(14.0 + trail)
        .items_center()
        .window_drag()
        .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p))
        // While the pointer is on it, the page scrolled under it takes no hover (`kit::set_under`).
        .on_hover_change(|s: &mut State, on: bool, _tx: &mut rune::Tx| s.over_titlebar = on);
    if logged_in && !np {
        let k = ds::kit(s);
        let nav_vis = (1.0 - (np_t / 0.48).clamp(0.0, 1.0)).clamp(0.0, 1.0);
        let nav_vis = nav_vis * nav_vis * (3.0 - 2.0 * nav_vis);
        let mut back = IconButton::new(&icons::CHEVRON_LEFT)
            .variant(IconButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .side(30.0)
            .label(S::Back.get(s.lang))
            .help(S::Back.get(s.lang))
            .disabled(!s.can_back());
        if s.can_back() {
            back = back.on_press(|s: &mut State| s.back());
        }
        let mut fwd = IconButton::new(&icons::CHEVRON_RIGHT)
            .variant(IconButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .side(30.0)
            .label(S::Forward.get(s.lang))
            .help(S::Forward.get(s.lang))
            .disabled(!s.can_forward());
        if s.can_forward() {
            fwd = fwd.on_press(|s: &mut State| s.go_forward());
        }
        let ear_max_w = (w - RAIL_W - trail - 220.0).max(200.0);
        let ear_body = row()
            .key("titlebar-nav")
            .h(TITLE_H)
            .max_w(ear_max_w)
            .pl(pl)
            .pr(20.0)
            .items_center()
            .gap(4.0)
            .fill(th::chrome_bg())
            .corners([0.0, 0.0, kit::STAGE_R, 0.0])
            .continuous_corners()
            .transition(Transition::none())
            .motion(rune::Spring::NONE)
            .instant_changes()
            .window_drag()
            .child(back.build(&k).key("back").no_window_drag())
            .child(fwd.build(&k).key("forward").no_window_drag())
            .child(el().w(8.0))
            .child(header_context(s));
        let ear_fillet = concave_fillet_tl("ear-fillet-r", kit::STAGE_R, false, th::chrome_bg()).ml(-1.0);
        let mut ear_wrap = row()
            .key("titlebar-ear")
            .h(TITLE_H)
            .items_start()
            .transition(Transition::none())
            .motion(rune::Spring::NONE)
            .instant_changes()
            .offset(0.0, -(1.0 - nav_vis) * 6.0)
            .child(ear_body)
            .child(ear_fillet);
        if nav_vis < 0.999 {
            ear_wrap = ear_wrap.opacity(nav_vis);
        }
        r = r.child(ear_wrap);
    }
    if logged_in && (!s.network.online || dock::update_pill(s).is_some()) {
        r = r.child(el().grow(1.0));
        if !s.network.online {
            let mut pill = row()
                .key("offline-pill")
                .role("button")
                .label(S::OfflineShort.get(s.lang))
                .h(28.0)
                .px(10.0)
                .mr(8.0)
                .gap(6.0)
                .radius(14.0)
                .center()
                .cursor(Cursor::Pointer)
                .no_window_drag()
                .hov(th::chip_hover())
                .glow_press(14.0)
                .on_press(|s: &mut State| {
                    s.go(Page::Library);
                    s.load_library_tab(LibTab::Downloads);
                });
            if fx::glass_enabled() {
                pill = pill.child(kit::glass(fx::Glass::Chip, 14.0));
            } else {
                pill = pill.fill(th::chip_fill(1.0)).border(1.0, th::chip_border(1.0));
            }
            r = r.child(
                pill.child(super::shapes::ill_unplugged_inline(15.0, th::rgb(0xff6b5e)))
                    .child(label(S::OfflineShort.get(s.lang).to_owned(), th::SMALL, th::text())),
            );
        }
        if let Some(pill) = dock::update_pill(s) {
            r = r.child(pill.mr(10.0));
        }
    }
    r
}

/// Compact top bar for phones and narrow viewports: avatar on right on Home, clean bold page
/// title on top-level tabs (Explore/Search/Collection), and back + optional actions on detail pages.
fn mobile_topbar(s: &State, logged_in: bool, np: bool, _np_t: f32) -> El {
    let lang = s.lang;
    let safe_t = kit::safe_top();
    let pad_l = 16.0 + kit::chrome_leading();
    let pad_r = 16.0 + kit::chrome_trailing();
    let mut r = row()
        .key("titlebar")
        .pin(Some(0.0), Some(safe_t), Some(0.0), None)
        .h(kit::MOBILE_TOP_H)
        .pl(pad_l)
        .pr(pad_r)
        .items_center()
        .gap(10.0)
        .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p));
    if logged_in && !np {
        let in_lib_sub = s.page == Page::Library && s.library.tab != LibTab::Overview;
        let is_collection = s.page == Page::Library && s.library.tab == LibTab::Overview;
        let is_liked = s.page == Page::Library && s.library.tab == LibTab::Tracks;
        let is_downloads_page = s.page == Page::Downloads;
        let is_artist_all = matches!(s.page, Page::Artist(_)) && s.detail.showing_all;
        let is_detail = matches!(s.page, Page::Artist(_) | Page::Album(_) | Page::Playlist(_, _)) && !is_artist_all;
        let is_home = s.page == Page::Home;

        let top_title: Option<&str> = match s.page {
            Page::Explore => Some(S::Explore.get(lang)),
            Page::Search => Some(S::Search.get(lang)),
            Page::Downloads => Some(S::DownloadManager.get(lang)),
            Page::Artist(_) if s.detail.showing_all => Some(S::AllTracks.get(lang)),
            Page::Library => match s.library.tab {
                LibTab::Overview => Some(S::Collection.get(lang)),
                LibTab::Tracks => None,
                LibTab::Playlists => Some(S::MyPlaylists.get(lang)),
                LibTab::Albums => Some(S::FavoriteAlbums.get(lang)),
                LibTab::Artists => Some(S::FavoriteArtists.get(lang)),
                LibTab::Downloads => Some(S::DownloadedTracks.get(lang)),
                LibTab::Dislikes => Some(S::MyDislikes.get(lang)),
            },
            _ => None,
        };
        let light = th::light();
        let top_btn_fill = th::chip_fill(1.0);
        let top_btn_hov = th::chip_hover();
        let top_btn = |key: &'static str, lbl: &'static str, ic: &'static rune::Icon| {
            let mut b = row()
                .key(key)
                .role("button")
                .label(lbl)
                .w(38.0)
                .h(38.0)
                .radius(19.0)
                .center()
                .cursor(Cursor::Pointer)
                .hov(top_btn_hov)
                .glow_press(19.0);
            if fx::glass_enabled() {
                b = b.child(kit::glass(fx::Glass::Chip, 19.0));
            } else {
                b = b.fill(top_btn_fill).border(1.0, th::chip_border(1.0));
            }
            b.child(icon(ic, 18.0).color(th::text()))
        };
        if is_home {
            r = r.child(dock::profile(s));
        } else if is_liked {
            let back_btn = top_btn("lib-top-back", S::Back.get(lang), &icons::CHEVRON_LEFT).on_press(|s: &mut State| {
                if s.library.search_open {
                    s.library.search_open = false;
                    s.library.filter.clear();
                    s.library.filter.focused = false;
                } else {
                    s.load_library_tab(LibTab::Overview);
                }
            });
            r = r.child(back_btn);
        } else if is_artist_all {
            let back_btn = top_btn("art-all-back", S::Back.get(lang), &icons::CHEVRON_LEFT).on_press(|s: &mut State| {
                s.detail.showing_all = false;
            });
            r = r.child(back_btn);
            if let Some(title) = top_title {
                let title_style = TextStyle::new(20.0, 740.0).family(th::SANS).tracking(-0.35).lh(26.0);
                r = r.child(label(title.to_owned(), title_style, th::text()).truncate().min_w(0.0));
            }
        } else if is_detail {
            let back_btn = top_btn("detail-top-back", S::Back.get(lang), &icons::CHEVRON_LEFT).on_press(|s: &mut State| {
                if s.can_back() {
                    s.back();
                } else {
                    s.open_collection();
                }
            });
            r = r.child(back_btn);
        } else if is_downloads_page || in_lib_sub {
            let back_btn = top_btn("sub-top-back", S::Back.get(lang), &icons::CHEVRON_LEFT).on_press(move |s: &mut State| {
                if is_downloads_page {
                    if s.can_back() {
                        s.back();
                    } else {
                        s.open_collection();
                    }
                } else {
                    s.load_library_tab(LibTab::Overview);
                }
            });
            r = r.child(back_btn);
            if let Some(title) = top_title {
                let title_style = TextStyle::new(20.0, 740.0).family(th::SANS).tracking(-0.35).lh(26.0);
                r = r.child(label(title.to_owned(), title_style, th::text()).truncate().min_w(0.0));
            }
        } else if let Some(title) = top_title {
            let title_style = TextStyle::new(25.0, 760.0).family(th::SANS).tracking(-0.45).lh(30.0);
            r = r.child(label(title.to_owned(), title_style, th::text()).truncate().min_w(0.0));
        }

        if !s.network.online {
            r = r.child(
                row()
                    .key("offline-pill")
                    .role("button")
                    .label(S::OfflineShort.get(lang))
                    .h(32.0)
                    .px(12.0)
                    .gap(6.0)
                    .radius(16.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .fill(top_btn_fill)
                    .hov(top_btn_hov)
                    .border(1.0, th::rgba(0xff6b5e, if light { 0.45 } else { 0.42 }))
                    .glow_press(16.0)
                    .on_press(|s: &mut State| {
                        s.go(Page::Library);
                        s.load_library_tab(LibTab::Downloads);
                    })
                    .child(super::shapes::ill_unplugged_inline(15.0, th::rgb(0xff6b5e)))
                    .child(label(S::OfflineShort.get(lang).to_owned(), th::SMALL, th::text())),
            );
        }
        if is_home {
            let offline_w = if !s.network.online { 98.0 } else { 0.0 };
            let avail = (s.win_w.get() - pad_l - pad_r - 38.0 - 38.0 - 20.0 - offline_w).max(96.0);
            let center_slot = row()
                .key("mtop-home-center")
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .clip_rounded(0.0)
                .center()
                .children(pages::mobile_source_pill(s, avail));
            r = r.child(center_slot);
        } else if is_liked && s.library.search_open {
            let p = s.pal();
            let input = rune::text_input(&s.library.filter, th::BODY)
                .key("lib-top-search-in")
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .color(th::text())
                .placeholder(S::SearchTrack.get(lang), th::text3())
                .caret(s.caret_color(s.library.filter.focused, p.accent), p.accent.alpha(0.30))
                .on_edit(|s: &mut State| &mut s.library.filter);
            let clear = (!s.library.filter.text.trim().is_empty()).then(|| {
                kit::search_clear("lib-top-search-clear", lang).on_press(|s: &mut State| s.library.filter.clear())
            });
            let mut search_box = row()
                .key("lib-top-search")
                .grow(1.0)
                .min_w(0.0)
                .h(38.0)
                .pl(12.0)
                .pr(8.0)
                .gap(8.0)
                .radius(19.0)
                .clip_rounded(19.0)
                .items_center()
                .transition(Transition::none());
            if fx::glass_enabled() {
                search_box = search_box.child(kit::glass(fx::Glass::Chip, 19.0));
            } else {
                search_box = search_box.fill(top_btn_fill).border(1.0, th::chip_border(1.0));
            }
            search_box = search_box
                .child(icon(&icons::SEARCH, 16.0).color(th::text2()))
                .child(input)
                .children(clear);
            r = r.child(search_box);
        } else {
            let spacer = el().grow(1.0).h_full();
            let spacer = if cfg!(target_os = "android") { spacer } else { spacer.window_drag() };
            r = r.child(spacer);
        }
        if is_liked {
            if !s.library.search_open {
                r = r.child(top_btn("lib-top-find", S::Search.get(lang), &icons::SEARCH).on_press(|s: &mut State| {
                    s.library.search_open = true;
                    s.library.filter.focused = true;
                }));
            }
            let more_on = s.popover_open && matches!(s.popover, Some(crate::app::Popover::Liked { .. }));
            r = r.child(
                top_btn("lib-more", S::More.get(lang), &icons::MORE)
                    .checked(more_on)
                    .on_press(|s: &mut State| s.open_popover(crate::app::Popover::Liked { anchor: "lib-more".into() })),
            );
        } else if matches!(s.page, Page::Artist(_) | Page::Album(_) | Page::Playlist(_, _)) && !is_artist_all {
            let on = s.popover_open && matches!(s.popover, Some(crate::app::Popover::Actions { .. }));
            r = r.child(
                top_btn("d-more", S::More.get(lang), &icons::MORE)
                    .checked(on)
                    .on_press(|s: &mut State| s.open_popover(crate::app::Popover::Actions { anchor: "d-more".into() })),
            );
        } else if is_collection {
            r = r.child(top_btn("mtop-settings", S::Settings.get(lang), &icons::NAV_SETTINGS).on_press(|s: &mut State| s.open_settings()));
        } else if is_home {
            r = r.child(top_btn("mtop-home-settings", S::Settings.get(lang), &icons::NAV_SETTINGS).on_press(|s: &mut State| s.open_settings()));
        }
    }
    r
}

pub(super) fn chip_surface(_s: &State, radius: f32, alpha: f32) -> El {
    let a = alpha.clamp(0.0, 1.0);
    if fx::glass_enabled() {
        return kit::glass_alpha(fx::Glass::Chip, radius, a);
    }
    el().key("chip-bg")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(radius)
        .continuous_corners()
        .fill(th::chip_fill(a))
        .border(1.0, th::chip_border(a))
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
}

const NP_CLOSE_S: f32 = 36.0;

/// Collapse button aligned with the title bar.
fn np_close(s: &State, lead: f32, t: f32, interactive: bool) -> El {
    let t = t.clamp(0.0, 1.0);
    let y = (kit::safe_top() + ((TITLE_H - NP_CLOSE_S) * 0.5).max(6.0)).round();
    let mut btn = row()
        .key("np-close")
        .role("button")
        .label(S::TrayHide.get(s.lang))
        .help(S::TrayHide.get(s.lang))
        .absolute(16.0 + lead, y)
        .w(NP_CLOSE_S)
        .h(NP_CLOSE_S)
        .radius(NP_CLOSE_S * 0.5)
        .offset(0.0, -(1.0 - t) * 10.0)
        .center()
        .no_window_drag()
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .child(chip_surface(s, NP_CLOSE_S * 0.5, t))
        .child(icon(&icons::CHEVRON_DOWN, 17.0).color(th::text().alpha(0.94 * t)));
    if interactive {
        btn = btn.cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(NP_CLOSE_S * 0.5).on_press(|s: &mut State| s.set_np(false));
    }
    btn
}

// ---- the island ----------------------------------------------------------------------------------

/// What the Dynamic Island displays right now: newest toast, download activity, or cached closing toast.
struct IslandSay {
    glyph: El,
    tint: rune::Color,
    text: String,
    toast: Option<u64>,
    is_download: bool,
}

fn island_say(s: &State) -> Option<IslandSay> {
    let ok = th::rgb(0x3dd27f);
    let bad = th::rgb(0xff6b5e);
    let neutral = th::rgba(0xffffff, 0.14);
    if let Some(t) = s.toasts.last() {
        let (glyph, tint) = if t.error {
            (icon(&icons::ALERT, 13.5).color(bad), bad.alpha(0.18))
        } else {
            (icon(&icons::CHECK, 13.5).color(ok), ok.alpha(0.18))
        };
        return Some(IslandSay { glyph, tint, text: t.text.clone(), toast: Some(t.id), is_download: false });
    }
    if !(s.page == Page::Downloads && !s.np_open)
        && let Some(activity) = s.download_activity
        && (activity.active > 0 || s.now - activity.changed_at <= 3.8)
    {
        let lang = s.lang;
        return Some(if activity.active > 0 {
            IslandSay {
                glyph: kit::spin(icon(&icons::SPINNER, 13.5).color(th::rgb(0xffffff))),
                tint: neutral,
                text: format!("{}: {}", S::DownloadInProgress.get(lang), activity.active),
                toast: None,
                is_download: true,
            }
        } else if activity.failed > 0 {
            IslandSay {
                glyph: icon(&icons::ALERT, 13.5).color(bad),
                tint: bad.alpha(0.18),
                text: format!("{}: {}", S::DownloadFailed.get(lang), activity.failed),
                toast: None,
                is_download: true,
            }
        } else {
            IslandSay {
                glyph: icon(&icons::DOWNLOAD, 13.5).color(ok),
                tint: ok.alpha(0.18),
                text: format!("{}: {}", S::DownloadDone.get(lang), activity.done),
                toast: None,
                is_download: true,
            }
        });
    }
    // Keep the last toast visible while the Dynamic Island smoothly morphs back into the droplet.
    if s.island_pop.t > 0.002
        && let Some((text, is_err)) = &s.island_last
    {
        let (glyph, tint) = if *is_err {
            (icon(&icons::ALERT, 13.5).color(bad), bad.alpha(0.18))
        } else {
            (icon(&icons::CHECK, 13.5).color(ok), ok.alpha(0.18))
        };
        return Some(IslandSay { glyph, tint, text: text.clone(), toast: None, is_download: false });
    }
    None
}

/// Apple Dynamic Island-style top notification: morphs fluidly with spring physics from a tiny
/// pure-black droplet at the camera cutout into a compact, unobtrusive black capsule.
fn island(s: &State, w: f32) -> El {
    let p = s.island_pop.t;
    let Some(say) = island_say(s) else { return el().key("island-none") };
    if p <= 0.002 {
        return el().key("island-none");
    }
    let mobile = kit::is_mobile();
    let morph = p.clamp(0.0, 1.06);
    let fade = (p * 5.0).clamp(0.0, 1.0);
    let content_a = ((p - 0.32) / 0.46).clamp(0.0, 1.0);
    let content_scale = 0.90 + 0.10 * content_a;

    let style = if mobile {
        TextStyle::new(13.0, 580.0).family(th::SANS).lh(17.0)
    } else {
        th::BODY_M
    };
    let badge_sz = if mobile { 22.0 } else { 20.0 };
    let pad_l = if mobile { 9.0 } else { 10.0 };
    let pad_r = 14.0;
    let gap = 8.0;
    let max_pill_w = if mobile {
        (w - 64.0).clamp(180.0, 312.0)
    } else {
        (w * 0.48).clamp(200.0, 420.0)
    };
    let max_text_w = (max_pill_w - pad_l - badge_sz - gap - pad_r).max(100.0);
    let raw_tw = rune::text::measure(&say.text, &[], style, None).0.ceil();
    let wraps = mobile && raw_tw > max_text_w;
    let target_w = if wraps {
        max_pill_w
    } else {
        (pad_l + badge_sz + gap + raw_tw + pad_r).clamp(if mobile { 146.0 } else { 138.0 }, max_pill_w)
    };
    let target_h = if wraps { 46.0 } else if mobile { 38.0 } else { 34.0 };

    // Droplet origin right at the top camera cutout / center notch.
    let drop_w = if mobile { 30.0 } else { 28.0 };
    let drop_h = if mobile { 20.0 } else { 18.0 };
    let cur_w = (drop_w + (target_w - drop_w) * morph).clamp(drop_w, w - 16.0).round();
    let cur_h = (drop_h + (target_h - drop_h) * morph).clamp(drop_h, 54.0).round();
    let cur_r = (cur_h * 0.5).min(20.0);

    let top_y = if mobile {
        let y_start = (kit::safe_top() * 0.25).clamp(4.0, 10.0);
        let top_search_active = mobile && s.page == Page::Library && s.library.tab == LibTab::Tracks && s.library.search_open;
        let y_end = if top_search_active {
            (kit::safe_top() + kit::MOBILE_TOP_H + 8.0).round()
        } else {
            (kit::safe_top() + (kit::MOBILE_TOP_H - cur_h) * 0.5).round()
        };
        (y_start + (y_end - y_start) * p.clamp(0.0, 1.04)).round()
    } else {
        let y_start = (kit::safe_top() + 4.0).round();
        let y_end = (kit::safe_top() + (TITLE_H - cur_h) * 0.5).round();
        (y_start + (y_end - y_start) * p.clamp(0.0, 1.04)).round()
    };

    let badge = el()
        .w(badge_sz)
        .h(badge_sz)
        .radius(badge_sz * 0.5)
        .fill(say.tint)
        .center()
        .child(say.glyph);

    let text_el = if wraps {
        label(say.text, style, th::rgb(0xf5f5f7)).wrap().max_lines(2).w(max_text_w)
    } else {
        label(say.text, style, th::rgb(0xf5f5f7)).truncate().max_w(max_text_w)
    };

    let inner = row()
        .key("island-content")
        .w(target_w)
        .h(cur_h)
        .pl(pad_l)
        .pr(pad_r)
        .gap(gap)
        .items_center()
        .justify_center()
        .scale(content_scale)
        .opacity(content_a)
        .transition(Transition::none())
        .child(badge)
        .child(text_el);

    let mut pill = el()
        .key("island-pill")
        .role("status")
        .w(cur_w)
        .h(cur_h)
        .radius(cur_r)
        .clip_rounded(cur_r)
        .fill(th::rgba(0x000000, 0.96 * fade))
        .border(1.0, th::rgba(0xffffff, 0.13 * fade))
        .shadow(0.0, 14.0, th::rgba(0x000000, 0.65 * fade))
        .no_window_drag()
        .transition(Transition::none())
        .child(row().absolute(0.0, 0.0).w(cur_w).h(cur_h).center().child(inner));

    if let Some(id) = say.toast {
        pill = pill
            .cursor(Cursor::Pointer)
            .glow_press(cur_r)
            .on_press(move |s: &mut State| s.toasts.retain(|t| t.id != id));
    } else if say.is_download {
        pill = pill.cursor(Cursor::Pointer).glow_press(cur_r).on_press(|s: &mut State| {
            s.set_np(false);
            s.open_downloads_manager();
        });
    }

    row()
        .key("island")
        .absolute(0.0, top_y)
        .w_full()
        .h(cur_h)
        .justify_center()
        .transition(Transition::none())
        .child(pill)
}
