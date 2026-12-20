//! Desktop titlebar, mobile top bar, header context, and Now Playing close button.

use rune::{Cursor, El, Shape, TextStyle, Transition, canvas, col, el, icon, row};
use rune_kit::{ControlSize, IconButton, IconButtonVariant};
use std::f32::consts::FRAC_PI_2;

use super::chip_surface;
use crate::app::{LibTab, Page, State};
use crate::fx;
use crate::i18n::S;
use crate::theme as th;
use crate::ui::{
    design as ds, dock, icons,
    kit::{self, GlowPress as _, Hover as _, RAIL_W, TITLE_H, label},
    pages,
};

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
                let artist_name = if s.detail.title.is_empty() { S::Artist.get(lang).to_owned() } else { s.detail.title.clone() };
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
pub(super) fn concave_fillet_tl(key: &'static str, r: f32, top_overlap: bool, fill: rune::Color) -> El {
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
    canvas(Shape::new().fill(pts, fill).view_box(w, h)).key(key).w(w).h(h).transition(Transition::none()).motion(rune::Spring::NONE)
}

/// Top desktop chrome: an adaptive black ear on the top-left housing back/forward buttons and the
/// current page place with smooth concave fillets into the rail and top edge, transparent window
/// drag space across the right so the page rises to y = 0 behind the window controls, and optional
/// status pills on the right.
pub(super) fn titlebar(s: &State, w: f32, lead: f32, trail: f32, logged_in: bool, np: bool, np_t: f32) -> El {
    let left = if logged_in && !np { RAIL_W } else { 0.0 };
    let pl = if left > 0.0 { ((lead - left).max(0.0) + 12.0).max(12.0) } else { lead + kit::CHROME_INSET };
    let mut r = row()
        .key("titlebar")
        .pin(Some(left), Some(0.0), Some(0.0), None)
        .h(TITLE_H)
        .pr(14.0 + trail)
        .items_center()
        .window_drag()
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
            r = r.child(pill.child(crate::ui::shapes::ill_unplugged_inline(15.0, th::rgb(0xff6b5e))).child(label(S::OfflineShort.get(s.lang).to_owned(), th::SMALL, th::text())));
        }
        if let Some(pill) = dock::update_pill(s) {
            r = r.child(pill.mr(10.0));
        }
    }
    r
}

/// Compact top bar for phones and narrow viewports: avatar on right on Home, clean bold page
/// title on top-level tabs (Explore/Search/Collection), and back + optional actions on detail pages.
pub(super) fn mobile_topbar(s: &State, logged_in: bool, np: bool, _np_t: f32) -> El {
    let lang = s.lang;
    let safe_t = kit::safe_top();
    let pad_l = 16.0 + kit::chrome_leading();
    let pad_r = 16.0 + kit::chrome_trailing();
    let mut r = row().key("titlebar").pin(Some(0.0), Some(safe_t), Some(0.0), None).h(kit::MOBILE_TOP_H).pl(pad_l).pr(pad_r).items_center().gap(10.0);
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
            let mut b = row().key(key).role("button").label(lbl).w(38.0).h(38.0).radius(19.0).center().cursor(Cursor::Pointer).hov(top_btn_hov).glow_press(19.0);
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

        if !s.network.online && !is_home {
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
                    .child(crate::ui::shapes::ill_unplugged_inline(15.0, th::rgb(0xff6b5e)))
                    .child(label(S::OfflineShort.get(lang).to_owned(), th::SMALL, th::text())),
            );
        }
        if is_home {
            let avail = (s.win_w.get() - pad_l - pad_r - 38.0 - 38.0 - 20.0).max(96.0);
            let center = row().key("mtop-home-center").clip_rounded(0.0).center().children(pages::mobile_source_pill(s, avail));
            let mut stack = col().grow(1.0).min_w(0.0).h_full().items_center().justify_start().pt(9.0).gap(1.0).child(center);
            if !s.network.online {
                stack = stack.child(
                    row()
                        .key("offline-pill")
                        .role("button")
                        .label(S::OfflineShort.get(lang))
                        .h(20.0)
                        .px(8.0)
                        .gap(4.0)
                        .radius(10.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .fill(top_btn_fill)
                        .hov(top_btn_hov)
                        .border(1.0, th::rgba(0xff6b5e, if light { 0.45 } else { 0.42 }))
                        .glow_press(10.0)
                        .on_press(|s: &mut State| {
                            s.go(Page::Library);
                            s.load_library_tab(LibTab::Downloads);
                        })
                        .child(crate::ui::shapes::ill_unplugged_inline(12.0, th::rgb(0xff6b5e)))
                        .child(label(S::OfflineShort.get(lang).to_owned(), th::SMALL, th::text())),
                );
            }
            r = r.child(stack);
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
            let clear = (!s.library.filter.text.trim().is_empty()).then(|| kit::search_clear("lib-top-search-clear", lang).on_press(|s: &mut State| s.library.filter.clear()));
            let mut search_box =
                row().key("lib-top-search").grow(1.0).min_w(0.0).h(38.0).pl(12.0).pr(8.0).gap(8.0).radius(19.0).clip_rounded(19.0).items_center().transition(Transition::none());
            if fx::glass_enabled() {
                search_box = search_box.child(kit::glass(fx::Glass::Chip, 19.0));
            } else {
                search_box = search_box.fill(top_btn_fill).border(1.0, th::chip_border(1.0));
            }
            search_box = search_box.child(icon(&icons::SEARCH, 16.0).color(th::text2())).child(input).children(clear);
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
                top_btn("d-more", S::More.get(lang), &icons::MORE).checked(on).on_press(|s: &mut State| s.open_popover(crate::app::Popover::Actions { anchor: "d-more".into() })),
            );
        } else if is_collection {
            r = r.child(top_btn("mtop-settings", S::Settings.get(lang), &icons::NAV_SETTINGS).on_press(|s: &mut State| s.open_settings()));
        } else if is_home {
            r = r.child(top_btn("mtop-home-settings", S::Settings.get(lang), &icons::NAV_SETTINGS).on_press(|s: &mut State| s.open_settings()));
        }
    }
    r
}

const NP_CLOSE_S: f32 = 36.0;

/// Collapse button aligned with the title bar.
pub(super) fn np_close(s: &State, lead: f32, t: f32, interactive: bool) -> El {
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
