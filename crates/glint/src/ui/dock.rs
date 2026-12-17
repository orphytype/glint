//! The two pieces of the window that never move: the rail down the left side (the app's living
//! mark, the four places, settings and the profile) and the player bar along the bottom of the page.
//!
//! The bar is always there, so a page never shifts when music starts or stops: with a track it
//! holds the cover and names, the transport over a seek line that dances to the music, and the like,
//! lyrics, queue and volume buttons; with nothing playing it offers My Wave. The Now Playing page
//! carries its own player and covers both.

use super::kit::{GlowPress as _, Hover as _};
use crate::fx::Slot as _;
use rune::{Align, Cursor, Drag, El, Icon, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::icons;
use super::kit::{self, BAR_GAP, BAR_H, RAIL_W, TITLE_H, label};
use super::np_icons as ni;
use crate::app::{NpTab, Page, Popover, Session, Source, State};
use crate::fx::{self, Glass};
use crate::i18n::S;
use crate::store::{QualityPref, Repeat};
use crate::theme as th;

/// A place on the rail: its hit area and its glyph.
const NAV_BTN: f32 = 40.0;
const PINNED_BTN: f32 = 34.0;
const NAV_GLYPH: f32 = 20.0;
/// The two buttons at the rail's foot (downloads, settings): together as tall as the bar, so
/// they stand level with it.
const FOOT_BTN: f32 = BAR_H * 0.5;
/// The cover in the bar: nearly as tall as the bar, a little room above and below.
const BAR_COVER: f32 = 56.0;
/// The plate under a place on the rail: under the pointer, and (a little stronger) under the one open.
fn nav_plate(on: bool) -> El {
    el().absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(14.0)
        .continuous_corners()
        .fill(if on { th::glass_hover() } else { th::veil(0.06) })
        .gop(if on { 1.0 } else { 0.0 }, 1.0)
}
/// The round buttons of the window's chrome (back, close the player, the profile).
pub const CHIP: f32 = kit::CHROME;

// ---- the rail ----------------------------------------------------------------------------------------

pub fn rail(s: &State, w: f32, lead: f32, np_t: f32) -> El {
    let items: [(Page, &'static Icon, &'static Icon, S); 4] = [
        (Page::Search, &icons::NAV_SEARCH, &icons::NAV_SEARCH_ON, S::Search),
        (Page::Home, &icons::NAV_HOME, &icons::NAV_HOME_ON, S::Home),
        (Page::Explore, &icons::NAV_EXPLORE, &icons::NAV_EXPLORE_ON, S::Explore),
        (Page::Library, &icons::NAV_LIBRARY, &icons::NAV_LIBRARY_ON, S::Collection),
    ];
    let here = s.page.rail();
    let mut places = col().key("rail-places").w_full().gap(4.0).items_center();
    for (page, off, on_icon, name) in items {
        let on = here == page;
        let target = page.clone();
        let mut b = row()
            .key(format!("nav-{}", page.key()))
            .role("button")
            .label(name.get(s.lang))
            .help(name.get(s.lang))
            .checked(on)
            .w(NAV_BTN)
            .h(NAV_BTN)
            .radius(14.0)
            .continuous_corners()
            .center()
            .cursor(Cursor::Pointer)
            .glow_press(14.0)
            .hov_group()
            .on_press(move |s: &mut State| {
                if target == Page::Library {
                    s.open_collection();
                } else {
                    s.go(target.clone());
                }
            });
        if on {
            // Both the indicator bar and active background plate glide smoothly between destinations.
            b = b
                .child(
                    el().key("nav-pill")
                        .matched("nav-pill")
                        .matched_in_place()
                        .animated_changes()
                        .motion(rune::Spring::new(0.24, 0.08))
                        .absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .radius(14.0)
                        .continuous_corners()
                        .fill(th::glass_hover()),
                )
                .child(
                    el().key("nav-mark")
                        .matched("nav-mark")
                        .animated_changes()
                        .motion(rune::Spring::new(0.24, 0.12))
                        .absolute(-(RAIL_W - NAV_BTN) * 0.5 + 1.0, (NAV_BTN - 18.0) * 0.5)
                        .w(3.0)
                        .h(18.0)
                        .radius(1.5)
                        .fill(th::text()),
                );
        } else {
            b = b.child(nav_plate(false));
        }
        places = places.child(b.child(icon(if on { on_icon } else { off }, NAV_GLYPH).color(if on { th::text() } else { th::text3() })));
    }
    let pinned = pinned_strip(s);
    let dl_active = s.download_activity.is_some_and(|a| a.active > 0);
    let dl_on = s.page == Page::Downloads;
    let downloads = row()
        .key("rail-downloads")
        .role("button")
        .label(S::DownloadManager.get(s.lang))
        .help(S::DownloadManager.get(s.lang))
        .checked(dl_on)
        .w(NAV_BTN)
        .h(FOOT_BTN)
        .radius(12.0)
        .center()
        .cursor(Cursor::Pointer)
        .glow_press(12.0)
        .hov_group()
        .on_press(|s: &mut State| s.open_downloads_manager())
        .child(nav_plate(dl_on))
        .child(if dl_active {
            kit::spin(icon(&icons::SPINNER, 17.0).color(th::rgb(0x3dd27f)))
        } else {
            icon(&icons::DOWNLOAD, 18.0).color(if dl_on {
                th::text()
            } else if s.downloads.is_empty() {
                th::text3()
            } else {
                th::text2()
            })
        });
    let settings_on = s.settings_open;
    let settings = row()
        .key("rail-settings")
        .role("button")
        .label(S::Settings.get(s.lang))
        .help(S::Settings.get(s.lang))
        .checked(settings_on)
        .w(NAV_BTN)
        .h(FOOT_BTN)
        .radius(10.0)
        .center()
        .cursor(Cursor::Pointer)
        .glow_press(10.0)
        .hov_group()
        .on_press(|s: &mut State| s.open_settings())
        .child(nav_plate(settings_on))
        .child(icon(if settings_on { &icons::NAV_SETTINGS_ON } else { &icons::NAV_SETTINGS }, NAV_GLYPH).color(if settings_on { th::text() } else { th::text3() }));
    // Low in the rail, so the column's weight sits at its foot: with a bar that leaves the rail's
    // column free (a wide window), the two foot buttons stand level with the bar, top to bottom;
    // with one that runs under the rail, just above it.
    let bar = s.bar_active() && s.page != Page::Home;
    let level = bar && bar_span(w).0 >= RAIL_W - 2.0;
    let foot = if level {
        BAR_GAP
    } else if bar {
        BAR_H + BAR_GAP + 8.0
    } else {
        14.0
    };
    let mac_chrome = cfg!(target_os = "macos") || lead > 0.0;
    let np_e = np_t.clamp(0.0, 1.0);
    let np_e = 1.0 - (1.0 - np_e).powi(3);
    let mut col_el = col()
        .key("rail")
        .absolute(0.0, 0.0)
        .w(RAIL_W)
        .h_full()
        .items_center()
        .offset(-16.0 * np_e, 0.0)
        .transition(Transition::none())
        .instant_changes();
    if mac_chrome {
        // On macOS the window's traffic-light buttons sit in the top-left corner over `rail-top`,
        // so the profile avatar moves right below them instead of overlapping the buttons.
        col_el = col_el
            .child(row().key("rail-top").w(RAIL_W).h(TITLE_H).window_drag().transition(Transition::none()))
            .child(profile(s).mt(2.0))
            .child(places.mt(10.0));
    } else {
        col_el = col_el
            .child(row().key("rail-top").w(RAIL_W).h(TITLE_H).center().window_drag().transition(Transition::none()).child(profile(s)))
            .child(places.mt(8.0));
    }
    col_el
        // The pins take the room between the places and the foot buttons and scroll inside it,
        // so many of them never run under the downloads and settings.
        .child(
            col()
                .key("rail-pins")
                .w(RAIL_W)
                .grow(1.0)
                .min_h(0.0)
                .mt(12.0)
                .mb(8.0)
                .scroll(rune::ScrollSpec { stick_bottom: false })
                .scroll_edge_fade(26.0)
                .child(col().w_full().items_center().py(6.0).child(pinned)),
        )
        .child(downloads)
        .child(settings)
        .child(el().h(foot))
}

/// Cover-art shortcuts for pages the user pinned. Artists use circular frames while releases and
/// playlists keep their square cover shape. Each cover has the same secondary menu as a page
/// header, so opening and removing a pin never depends on the current tab.
fn pinned_strip(s: &State) -> El {
    let mut rail = col().key("pinned-items").gap(8.0).items_center();
    for item in &s.pinned_items {
        let item_key = item.key();
        let page = item.page.clone();
        let menu_item = item.clone();
        let radius = if item.artist { PINNED_BTN * 0.5 } else { 10.0 };
        let mut cover = row()
            .key(format!("pinned-{item_key}"))
            .role("button")
            .label(item.title.as_str())
            .help(item.title.as_str())
            .w(PINNED_BTN)
            .h(PINNED_BTN)
            .radius(radius)
            .cursor(Cursor::Pointer)
            .hov_group()
            .animated_changes()
            .motion(th::SLIDE)
            .transition(kit::pop_in(0.76, 0.0, th::SOFT))
            .on_press(move |s: &mut State| s.go(page.clone()))
            .on_secondary_press(move |s: &mut State, _press, _tx: &mut Tx| {
                s.open_popover(Popover::Pinned { item: menu_item.clone(), anchor: format!("pinned-{item_key}") });
            })
            .child(if item.page == Page::Library && item.cover.is_none() {
                row().w(PINNED_BTN).h(PINNED_BTN).radius(radius).center().fill(th::rgb(0x8e1920)).child(icon(&icons::HEART_FILL, 18.0).color(th::rgb(0xffb4a2)))
            } else {
                kit::cover_sm(s, item.cover.as_deref(), PINNED_BTN, radius)
            });
        cover = cover.child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).fill(th::veil(0.0)).hov(th::veil(0.10))).glow_press(radius);
        rail = rail.child(cover);
    }
    rail
}

// ---- the profile -------------------------------------------------------------------------------------

/// The name the account goes by.
pub fn account_name(s: &State) -> String {
    match &s.account {
        Some(a) if !a.display_name.is_empty() => a.display_name.clone(),
        Some(a) => a.login.clone(),
        None => String::new(),
    }
}

fn initial(name: &str) -> String {
    name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()
}

/// Circular button in the title bar when a newer version is available or installing.
/// Pressing it opens the update summary popover.
pub fn update_pill(s: &State) -> Option<El> {
    use crate::update::Ui;
    let lang = s.lang;
    let tip = match &s.update {
        Ui::Available(r) => format!("{} {}", S::UpdateShort.get(lang), r.version.trim_start_matches('v')),
        Ui::Ready(r) => format!("{} {}", S::UpdateReady.get(lang), r.version.trim_start_matches('v')),
        Ui::Downloading { done, total, verifying, .. } => {
            if *verifying {
                S::UpdateVerifying.get(lang).to_owned()
            } else {
                let pct = if *total > 0 { (done * 100 / total).min(100) } else { 0 };
                format!("{} {pct}%", S::UpdateDownloading.get(lang))
            }
        }
        Ui::Installing => S::UpdateInstalling.get(lang).to_owned(),
        _ => return None,
    };
    let open = s.popover_open && matches!(s.popover, Some(Popover::Update { .. }));
    let glyph = if matches!(s.update, Ui::Downloading { .. } | Ui::Installing) {
        kit::spin(icon(&icons::SPINNER, 17.0).color(th::text()))
    } else {
        icon(&icons::UPDATE_RING, 18.0).color(th::text())
    };
    let k = super::ds::kit(s);
    Some(
        rune_kit::IconButton::from_el(glyph)
            .variant(rune_kit::IconButtonVariant::GhostMuted)
            .control_size(rune_kit::ControlSize::Small)
            .side(30.0)
            .label(tip.as_str())
            .help(tip.as_str())
            .expanded(open)
            .on_press(|s: &mut State| s.open_popover(Popover::Update { anchor: "update-pill".into() }))
            .build(&k)
            .key("update-pill")
            .no_window_drag(),
    )
}

/// The account's picture, `size` points across (its initial until the picture is in, or when it
/// has none). Accounts with Yandex Plus get a subtle gradient ring with an inner gap around the avatar.
pub fn account_picture(s: &State, size: f32, initial: &str) -> El {
    let plus = s.account.as_ref().is_some_and(|a| a.has_plus) && s.session == Session::Live;
    let inner_sz = if plus { (size - 8.0).max(18.0) } else { size };
    let base = row().w(inner_sz).h(inner_sz).radius(inner_sz * 0.5).center().fill(th::veil(0.08)).transition(Transition::none());
    let style = if inner_sz >= 36.0 { th::H3 } else { th::BODY_M };
    let base = base.child(label(initial.to_owned(), style, th::text()));
    let pic = match &s.avatar {
        Some(url) => base.child(kit::picture_url(s, url, inner_sz * 0.5)),
        None => base,
    };
    if !plus {
        return pic;
    }
    row()
        .w(size)
        .h(size)
        .radius(size * 0.5)
        .center()
        .transition(Transition::none())
        .child(kit::plus_avatar_ring("plus-ring", size))
        .child(pic)
}

/// The profile at the top of the rail: the account's picture; it opens the menu.
pub(super) fn profile(s: &State) -> El {
    // 38pt on mobile to align flush in height and vertical center with top-right buttons and the
    // Dynamic Island; `CHIP` (36pt) on desktop to match the rail chrome.
    let sz = if kit::is_mobile() { 38.0 } else { CHIP };
    let r = sz * 0.5;
    row()
        .key("profile")
        .role("button")
        .label(S::Profile.get(s.lang))
        .help(S::Profile.get(s.lang))
        .w(sz)
        .h(sz)
        .radius(r)
        .center()
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .checked(s.menu_open)
        .hov_group()
        .on_press(|s: &mut State| {
            s.close_volume();
            s.menu_open = !s.menu_open;
        })
        .child(account_picture(s, sz, &initial(&account_name(s))))
        .child(el().absolute(0.0, 0.0).w(sz).h(sz).radius(r).fill(th::rgba(0xffffff, 0.10)).gop(0.0, 1.0))
        .glow_press(r)
        .child(el().absolute(-3.0, -3.0).w(sz + 6.0).h(sz + 6.0).radius(r + 3.0).border(1.5, th::veil(if s.menu_open { 0.55 } else { 0.0 })))
}

// ---- the player bar ----------------------------------------------------------------------------------

/// The bar along the bottom of the page, `w` being the window's width. It is there only while a
/// track is loaded: it rises from below the window when one starts and sinks away when the queue
/// is done. (Only an offset, no fade: the glass in it cannot take a group fade.)
///
/// In a window wider than the page's column ever gets (`kit::PAGE_MAX`), the bar stops growing
/// too: as wide as the column plus a little, centred over it.
pub fn bar(s: &State, w: f32, np_open: bool, np_t: f32) -> El {
    let (left, width) = bar_span(w);
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let bar_e = if s.headless && s.bar_pop.t == 0.0 && s.page != Page::Home && s.current().is_some() { 1.0 } else { smooth(s.bar_pop.t) };
    let np_out = if np_open { smooth(np_t / 0.55) } else { smooth((np_t - 0.12) / 0.65) };
    let vis = (bar_e * (1.0 - np_out)).clamp(0.0, 1.0);
    // Slide down when opening Now Playing or leaving to Home; keep y=0 while closing Now Playing
    // so `matched("np-cover")` lands pixel-dead-center on `bar-cover` with zero micro-snap.
    let dy = (1.0 - bar_e) * (BAR_H + BAR_GAP + 8.0) + if np_open { 38.0 * np_out } else { 0.0 };
    // Ultra-slim 2pt progress bar tucked flush into the curved top corners of the dock pill,
    // hidden at rest and revealed smoothly when hovering the dock or scrubbing.
    let seek_active = s.over_bar || s.scrubbing || s.seek_hover.is_some_and(|(k, _, _)| k == "seek");
    let seek_vis = if seek_active { vis } else { 0.0 };
    let dock_seek = s.current().map(|t| dock_top_seek(s, t, width, seek_vis, vis));
    let (seek_track, seek_hit) = match dock_seek {
        Some((tr, hit)) => (Some(tr), Some(hit)),
        None => (None, None),
    };
    let dock_r = super::ds::dock_r();
    row()
        .key("bar")
        .pin(Some(left), None, Some(w - left - width), Some(BAR_GAP))
        .h(BAR_H)
        .offset(0.0, dy)
        // Keep the glass slot outside a transition layer. RUNE skips backdrop effects inside a
        // moving layer, which made the dock blur disappear for one or more frames whenever a tab
        // remounted the page below it.
        .transition(Transition::none())
        .instant_changes()
        // The bar is a surface of its own: a press or the pointer over it never reaches the page
        // underneath, and while the pointer is on it the page takes no hover (`kit::set_under`).
        .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p))
        .on_press(|_s: &mut State| {})
        .on_hover_change(|s: &mut State, on: bool, _tx: &mut Tx| s.over_bar = on)
        .child(kit::glass_alpha(Glass::Dock, dock_r, vis))
        .shadow(10.0, 34.0, th::rgba(0x000000, if th::light() { 0.14 } else { 0.54 } * vis))
        .child(
            el().key("bar-dark-base")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(dock_r)
                .continuous_corners()
                .fill(if th::light() { th::rgba(0xf7f7fa, 0.24 * vis) } else { th::rgba(0x0b0c10, 0.28 * vis) })
                .border(1.0, th::sheet_border(vis))
                .transition(Transition::none()),
        )
        .children(
            super::blobs::cover_tint(s.palette.wave, th::light(), (if th::light() { 0.06 } else { 0.14 }) * vis).map(|tint| {
                el().key("bar-cover-tint")
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .radius(dock_r)
                    .continuous_corners()
                    .fill(tint)
                    .transition(Transition::none())
            }),
        )
        .children(seek_track)
        .child(if s.player.wave_fetching && s.wave_label.is_some() { desktop_bar_skeleton(s, width, vis) } else { playing(s, width, vis) })
        .children(seek_hit)
}

/// Recessed 2pt progress line tucked flush into the top rounded corners of the dock pill
/// (`clip_rounded(22.0)` clips both ends into the corner arcs) paired with an unclipped hit area
/// and floating droplet timestamp tooltip.
fn dock_top_seek(s: &State, _t: &ym_api::Track, width: f32, show_a: f32, bar_vis: f32) -> (El, El) {
    // At y=0..2 on a r=22 corner arc, the pill edge begins at x ≈ 12.8px; spanning 10..width-10
    // inside `clip_rounded(22.0)` tucks both ends smoothly into the curved border.
    let inset = 16.0;
    let w = (width - 2.0 * inset).max(60.0);
    let a = show_a.clamp(0.0, 1.0);
    let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let buf_frac = if s.player.loading { 0.0 } else { s.player.buffered_frac.clamp(0.0, 1.0).max(frac) };
    let buf_w = (w * buf_frac).round();
    let hover_w = s.seek_hover.and_then(|(k, _, lx)| (k == "seek").then_some(lx.clamp(0.0, w).round()));
    // Always restore the desktop 2pt seek height (mobile's full-height progress wall shares
    // `seek_h_dock`, so resizing back to desktop would otherwise paint a full-height white block).
    if (s.seek_h_dock.replace(2.0) - 2.0).abs() > 0.1 {
        s.seek_px_dock.set(u32::MAX);
    }
    let (live, thumb_live) = s.update_seek_live(true, w, frac);
    let light = th::light();
    let fill_col = th::text().alpha(a);
    let (glow_blur, glow_col) = if light { (4.0, th::rgba(0x1c1c1b, 0.16 * a)) } else { (8.0, th::rgba(0xffffff, 0.45 * a)) };

    let mut line = el()
        .key("dock-seek-line")
        .absolute(inset, 0.0)
        .w(w)
        .h(2.0)
        .fill(th::veil(if light { 0.11 } else { 0.13 } * a))
        .transition(Transition::none());
    if buf_w > 1.0 && a > 0.01 {
        line = line.child(el().key("dock-seek-buf").absolute(0.0, 0.0).w(buf_w).h(2.0).fill(th::veil(if light { 0.14 } else { 0.17 } * a)).transition(Transition::none()));
    }
    if let Some(hw) = hover_w
        && hw > 1.0
        && a > 0.01
    {
        line = line.child(el().key("dock-seek-preview").absolute(0.0, 0.0).w(hw).h(2.0).fill(fill_col.alpha(0.34 * a)).transition(Transition::none()));
    }
    if a > 0.01 {
        line = line.child(el().key("dock-seek-fill").fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(live).transition(Transition::none()));
    }
    let clipped_track = el()
        .key("bar-top-seek-clip")
        .absolute(0.0, 0.0)
        .w(width)
        .h(BAR_H)
        .clip_rounded(super::ds::dock_r())
        .transition(Transition::none())
        .child(line);

    let drag = move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
        let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
        let up = d.phase == Phase::Up;
        s.scrubbing = !up;
        s.seek_hover = if up { None } else { Some(("seek", f, d.x.clamp(0.0, d.w))) };
        s.player.pos_ms = (f as f64 * s.player.dur_ms as f64) as u64;
        s.sync_lives();
        if up {
            s.seek_frac(f);
        }
    };
    let on_move = move |s: &mut State, p: rune::PointerEvent, _tx: &mut Tx| {
        if kit::is_mobile() {
            return;
        }
        if p.w > 1.0 {
            let f = (p.x / p.w).clamp(0.0, 1.0);
            let lx = p.x.clamp(0.0, p.w);
            let changed = s.seek_hover.is_none_or(|(k, _, px)| k != "seek" || (px - lx).abs() >= 1.0);
            if changed {
                s.seek_hover = Some(("seek", f, lx));
            }
        }
    };
    let on_hover = move |s: &mut State, over: bool, _tx: &mut Tx| {
        if !over && !s.scrubbing && s.seek_hover.is_some_and(|(k, _, _)| k == "seek") {
            s.seek_hover = None;
        }
    };
    let tip = (bar_vis > 0.5).then(|| seek_time_tip(s, "seek", w, -30.0)).flatten();
    let thumb_show = s.scrubbing || hover_w.is_some();
    let hit = el()
        .key("seek")
        .role("slider")
        .absolute(inset, -5.0)
        .w(w)
        .h(14.0)
        .cursor(Cursor::Pointer)
        .transition(Transition::none())
        .on_drag(drag)
        .on_pointer_move_local(on_move)
        .on_hover_change(on_hover)
        .children(
            (a > 0.01 && thumb_show).then(|| {
                el().key("dock-seek-thumb-band")
                    .absolute(0.0, 2.0)
                    .w(w)
                    .h(8.0)
                    .transition(Transition::none())
                    .child(el().key("dock-seek-thumb").radius(4.0).fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(thumb_live).transition(Transition::none()))
            }),
        )
        .children(tip);
    (clipped_track, hit)
}

/// Where the bar starts and how wide it is in a window `w` wide.
pub fn bar_span(w: f32) -> (f32, f32) {
    let max: f32 = (kit::PAGE_MAX - 2.0 * kit::PAGE_PAD + 2.0 * BAR_GAP + 32.0).min(1020.0);
    if w - 2.0 * BAR_GAP <= max {
        return (BAR_GAP, w - 2.0 * BAR_GAP);
    }
    // Centred on the page's column (right of the rail) and clamped smoothly within window margins.
    let centre = RAIL_W + (w - RAIL_W) * 0.5;
    let left = (centre - max * 0.5).clamp(BAR_GAP, (w - BAR_GAP - max).max(BAR_GAP));
    (left, max)
}

fn desktop_bar_skeleton(s: &State, width: f32, vis: f32) -> El {
    let wave_title = s
        .wave_label
        .as_ref()
        .map(|(_, name, _)| match name {
            crate::app::FromName::Text(t) => t.clone(),
            crate::app::FromName::Word(w) => w.get(s.lang).to_owned(),
        })
        .unwrap_or_else(|| S::WaveTitle.get(s.lang).to_owned());
    let narrow = width < 920.0;
    let show_times = width >= 980.0;
    let time_w = 38.0;
    let mid_w = if show_times {
        (width * 0.42).clamp(368.0, 440.0)
    } else if narrow {
        (width * 0.36).clamp(264.0, 310.0)
    } else {
        (width * 0.36).clamp(296.0, 360.0)
    };
    let side_w = ((width - mid_w) * 0.5 - 14.0).max(120.0);
    let bone = th::veil(0.075 * vis);
    let bone_soft = th::veil(0.055 * vis);

    let left = row()
        .w(side_w)
        .h(BAR_COVER)
        .gap(10.0)
        .items_center()
        .child(el().w(BAR_COVER).h(BAR_COVER).radius(super::ds::dock_r() - (BAR_H - BAR_COVER) * 0.5).continuous_corners().fill(bone))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(5.0)
                .child(label(wave_title, th::H3, th::text().alpha(0.84 * vis)).truncate())
                .child(el().w(92.0).h(9.0).radius(4.5).fill(bone_soft)),
        );

    let t_btn: f32 = if narrow { 34.0 } else { 36.0 };
    let t_skip: f32 = if narrow { 36.0 } else { 38.0 };
    let t_play: f32 = if narrow { 34.0 } else { 36.0 };
    let dot = |sz: f32, d: f32| row().w(sz).h(sz).center().child(el().w(d).h(d).radius(d * 0.5).fill(bone_soft));
    let transport = row()
        .h(t_btn.max(t_play))
        .gap(if narrow { 3.0 } else { 6.0 })
        .items_center()
        .justify_center()
        .child(dot(t_btn, 16.0))
        .child(dot(t_btn, 16.0))
        .child(dot(t_skip, 18.0))
        .child(
            row()
                .w(t_play)
                .h(t_play)
                .radius(t_play * 0.5)
                .center()
                .fill(th::veil(0.11 * vis))
                .child(kit::spin(icon(&icons::SPINNER, 16.0).color(th::text().alpha(0.88 * vis)))),
        )
        .child(dot(t_skip, 18.0))
        .child(dot(t_btn, 16.0))
        .child(dot(t_btn, 16.0));
    let mut middle = row().w(mid_w).h_full().gap(10.0).items_center().justify_center();
    if show_times {
        middle = middle
            .child(row().w(time_w).justify_end().child(el().w(28.0).h(9.0).radius(4.5).fill(bone_soft)))
            .child(transport)
            .child(row().w(time_w).child(el().w(30.0).h(9.0).radius(4.5).fill(bone_soft)));
    } else {
        middle = middle.child(transport);
    }

    let rbtn = RIGHT_BTN;
    let mut room = side_w - (rbtn + RIGHT_GAP);
    let mut take = |w: f32| {
        let fits = room >= w + RIGHT_GAP;
        if fits {
            room -= w + RIGHT_GAP;
        }
        fits
    };
    let quality_icon = take(rbtn);
    let queue_on = take(rbtn);
    let lyrics_on = queue_on && take(rbtn);
    let mini_on = lyrics_on && take(rbtn);
    let inline_vol = mini_on && take(VOL_SLIDER_W);

    let mut right = row().w(side_w).h_full().gap(RIGHT_GAP).justify_end().items_center();
    if lyrics_on {
        right = right.child(dot(rbtn, 16.0));
    }
    if queue_on {
        right = right.child(dot(rbtn, 16.0));
    }
    if quality_icon {
        right = right.child(dot(rbtn, 16.0));
    }
    if inline_vol {
        right = right.child(
            row()
                .gap(6.0)
                .items_center()
                .child(dot(rbtn, 16.0))
                .child(el().w(VOL_SLIDER_W).h(4.0).radius(2.0).fill(bone_soft)),
        );
    } else {
        right = right.child(dot(rbtn, 16.0));
    }
    if mini_on {
        right = right.child(dot(rbtn, 16.0));
    }

    row()
        .key("bar-skeleton")
        .w(width)
        .h(BAR_H)
        .pl((BAR_H - BAR_COVER) * 0.5)
        .pr(12.0)
        .items_center()
        .justify_between()
        .child(left)
        .child(middle)
        .child(right)
}

fn playing(s: &State, width: f32, vis: f32) -> El {
    let Some(t) = s.current() else { return el() };
    let lang = s.lang;
    // Three columns: track info on the left, vertically centered transport in the middle,
    // utilities on the right. Progress runs along the top edge of the dock pill.
    let narrow = width < 920.0;
    let show_times = width >= 980.0;
    let time_w = if s.player.dur_ms >= 3_600_000 { 52.0 } else { 38.0 };
    let mid_w = if show_times {
        (width * 0.42).clamp(368.0, 440.0)
    } else if narrow {
        (width * 0.36).clamp(264.0, 310.0)
    } else {
        (width * 0.36).clamp(296.0, 360.0)
    };
    let side_w = ((width - mid_w) * 0.5 - 14.0).max(120.0);
    let can_match = s.page != Page::Home;

    let mut now_text = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .offset(0.0, (1.0 - vis) * 8.0)
        .child(kit::roll("bar-title", &t.full_title(), kit::track_title(s, t, "bar-title-link", th::H3, (side_w - BAR_COVER - 16.0).max(40.0))))
        .child(kit::roll("bar-artist", &t.artists_line(), kit::artist_line_width(s, t, th::SMALL, false, "bar-art", (side_w - BAR_COVER - 16.0).max(72.0))));
    if vis < 0.999 {
        now_text = now_text.opacity(vis);
    }

    let now = row()
        .key("bar-now")
        .role("button")
        .label(S::NowPlaying.get(lang))
        .w(side_w)
        .h(BAR_COVER)
        .gap(10.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut State| s.set_np(true))
        .on_secondary_press(|s: &mut State, press, _tx: &mut Tx| s.open_player_menu(press.into()))
        // While the player is open (or coming over) the cover is up there, so it is not here: the
        // two share one id and the cover flies between them. (Two keys: the cover has to leave
        // the tree for the flight to start, not just lose its id.)
        .child(if s.np_open {
            el().key("bar-cover-gap").w(BAR_COVER).h(BAR_COVER)
        } else {
            let cov_r = (super::ds::dock_r() - (BAR_H - BAR_COVER) * 0.5).max(8.0);
            let cov = kit::playing_cover(s, t, BAR_COVER, cov_r, "bar-cover-mark").key("bar-cover");
            if can_match { cov.matched("np-cover").matched_motion(th::FLIGHT_CLOSE).animated_changes().motion(th::FLIGHT_CLOSE) } else { cov }
        })
        .child(now_text);

    // Centered, slightly larger transport controls with uniform circular hover halos.
    let bad = t.clone();
    let t_btn: f32 = if narrow { 34.0 } else { 36.0 };
    let t_skip: f32 = if narrow { 36.0 } else { 38.0 };
    let t_play: f32 = if narrow { 34.0 } else { 36.0 };
    let t_glyph = if narrow { 18.0 } else { 19.0 };
    let mut transport = row()
        .key("bar-transport")
        .h(t_btn.max(t_play))
        .gap(if narrow { 3.0 } else { 6.0 })
        .items_center()
        .justify_center()
        .child(kit::np_like_button(s, t, t_btn, t_glyph))
        .child(shuffle_btn_sized(s, t_btn, t_glyph))
        .child(kit::skip_btn(s, false, "prev", &ni::PREV, t_glyph + 1.0, t_skip, th::text()))
        .child(kit::bar_play_btn(s, t_play, if narrow { 16.0 } else { 17.5 }))
        .child(kit::skip_btn(s, true, "next", &ni::NEXT, t_glyph + 1.0, t_skip, th::text()))
        .child(repeat_btn_sized(s, t_btn, t_glyph))
        .child({
            let disliked = s.is_disliked(&t.id);
            let col = if disliked { th::rgb(0xef5350) } else { th::text3() };
            kit::quiet_btn("dock-dislike", &ni::DISLIKE, t_glyph, t_btn, col, S::Dislike.get(lang))
                .checked(disliked)
                .on_press(move |s: &mut State| s.toggle_dislike(&bad))
        });
    let mut middle = row().key("bar-mid").w(mid_w).h_full().gap(10.0).items_center().justify_center().offset(0.0, (1.0 - vis) * 8.0);
    if show_times {
        middle = middle
            .child(label("0:00", th::MONO, th::fade(th::text3(), vis)).live_text(&s.lives.clock).w(time_w).align(Align::End))
            .child(transport)
            .child(label("-0:00", th::MONO, th::fade(th::text3(), vis)).live_text(&s.lives.remaining).w(time_w));
    } else {
        if vis < 0.999 {
            transport = transport.opacity(vis);
        }
        middle = middle.child(transport);
    }
    if show_times && vis < 0.999 {
        middle = middle.opacity(vis);
    }

    // The right side takes what fits, most needed first: volume always, then quality icon,
    // queue, lyrics, mini player, and last the inline volume slider beside the speaker.
    let rbtn = RIGHT_BTN;
    let rglyph = 19.0;
    let mut room = side_w - (rbtn + RIGHT_GAP);
    let mut take = |w: f32| {
        let fits = room >= w + RIGHT_GAP;
        if fits {
            room -= w + RIGHT_GAP;
        }
        fits
    };
    let quality_icon = take(rbtn);
    let queue_on = take(rbtn);
    let lyrics_on = queue_on && take(rbtn);
    let mini_on = lyrics_on && take(rbtn);
    let inline_vol = mini_on && take(VOL_SLIDER_W);

    let mut right = row().key("bar-right").w(side_w).h_full().gap(RIGHT_GAP).justify_end().items_center();
    if lyrics_on {
        right = right.child(if s.lyrics_missing() {
            kit::quiet_off("bar-lyrics", &ni::LYRICS, rglyph, rbtn, S::NoLyricsShort.get(lang))
        } else {
            kit::quiet_btn("bar-lyrics", &ni::LYRICS, rglyph, rbtn, th::text2(), S::Lyrics.get(lang)).on_press(|s: &mut State| {
                s.set_np_tab(NpTab::Lyrics);
                s.set_np(true);
            })
        });
    }
    if queue_on {
        right = right.child(kit::quiet_btn("bar-queue", &ni::QUEUE, rglyph, rbtn, th::text2(), S::Queue.get(lang)).on_press(|s: &mut State| {
            s.set_np_tab(NpTab::Queue);
            s.set_np(true);
        }));
    }
    if quality_icon {
        right = right.child(quality_btn_at(s, "bar-quality", rbtn, th::text2()));
    }
    // With room, a slider beside the speaker (which mutes); without, the speaker opens the volume
    // card on hover and mutes on click.
    right = if inline_vol { right.child(volume_inline(s)) } else { right.child(volume_btn(s, rbtn)) };
    if mini_on {
        right = right.child(
            kit::quiet_toggle("bar-mini", &ni::MINI, rglyph, rbtn, s.mini_open, S::MiniPlayer.get(lang)).on_press(|s: &mut State| s.toggle_mini_player()),
        );
    }
    right = right.offset(0.0, (1.0 - vis) * 8.0);
    if vis < 0.999 {
        right = right.opacity(vis);
    }

    row()
        .key("bar-playing")
        .w_full()
        .h_full()
        .pl((BAR_H - BAR_COVER) * 0.5)
        .pr(12.0)
        .pt(2.0)
        .items_center()
        .justify_between()
        .transition(Transition::none())
        .child(now)
        .child(middle)
        .child(right)
}

/// Nudges volume from a mouse wheel or trackpad event.
pub(super) fn volume_wheel(s: &mut State, e: rune::WheelEvent, _tx: &mut Tx) -> bool {
    if e.dy == 0.0 {
        return false;
    }
    let step = if e.precise { -e.dy * 0.004 } else { -e.dy.signum() * 0.05 };
    s.set_volume((s.player.volume + step).clamp(0.0, 1.0));
    true
}

/// Minimalist horizontal volume slider shared by the dock bar and Now Playing.
pub(super) fn volume_slider(s: &State, key: &'static str, w: f32) -> El {
    let v = s.player.volume.clamp(0.0, 1.0);
    let dragging = s.vol_dragging;
    let mobile = kit::is_mobile();
    let track_h: f32 = if mobile {
        if dragging { 5.5 } else { 3.5 }
    } else if dragging {
        3.5
    } else {
        2.5
    };
    let track_y = ((26.0 - track_h) * 0.5).round();
    let fill_w = if v > 0.005 { (w * v).max(track_h) } else { 0.0 };
    let thumb_d = if dragging { 11.0 } else { 8.5 };
    let thumb_x = (w * v - thumb_d * 0.5).clamp(0.0, (w - thumb_d).max(0.0));
    let thumb_y = (26.0 - thumb_d) * 0.5;
    let vol_spring = if dragging { rune::Spring::NONE } else { rune::Spring::new(0.11, 0.0) };
    let mut fill_el = el()
        .key(format!("{key}-fill"))
        .absolute(0.0, track_y)
        .w(fill_w)
        .h(track_h)
        .radius(track_h * 0.5)
        .fill(if dragging { th::text() } else { th::text().alpha(0.66) })
        .animated_changes()
        .motion(vol_spring);
    if !dragging {
        fill_el = fill_el.gcol(th::text());
    }
    let thumb_el = (!mobile || dragging).then(|| {
        let mut t = el()
            .key(format!("{key}-thumb"))
            .absolute(thumb_x, thumb_y)
            .w(thumb_d)
            .h(thumb_d)
            .radius(thumb_d * 0.5)
            .fill(th::text())
            .animated_changes()
            .motion(vol_spring);
        if !dragging {
            t = t.gop(0.0, 1.0);
        }
        t
    });
    el().key(key)
        .role("slider")
        .label(S::Volume.get(s.lang))
        .w(w)
        .h(26.0)
        .cursor(Cursor::Pointer)
        .hov_group()
        .on_wheel(volume_wheel)
        .on_drag(|s: &mut State, d: &mut Drag, _tx: &mut Tx| {
            let up = d.phase == Phase::Up;
            s.vol_dragging = !up;
            let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
            s.set_volume(f);
        })
        .child(el().absolute(0.0, track_y).w(w).h(track_h).radius(track_h * 0.5).fill(th::veil(0.12)))
        .child(fill_el)
        .children(thumb_el)
}

/// The speaker and a slider beside it: pressing the speaker mutes (and brings the volume back),
/// dragging or pressing the slider sets it, the wheel over either nudges it.
fn volume_inline(s: &State) -> El {
    let v = s.player.volume.clamp(0.0, 1.0);
    let ic = if v < 0.01 {
        &ni::VOLUME_MUTE
    } else if v < 0.5 {
        &ni::VOLUME_LOW
    } else {
        &ni::VOLUME
    };
    let speaker = kit::quiet_btn("vol-mute", ic, 18.0, RIGHT_BTN, th::text2(), S::Volume.get(s.lang)).on_wheel(volume_wheel).on_press(State::toggle_mute);
    row().key("vol-inline-row").gap(2.0).pr(4.0).items_center().child(speaker).child(volume_slider(s, "vol-inline", 60.0))
}

/// The bar's buttons on the right, and the room between them.
const RIGHT_BTN: f32 = 36.0;
const RIGHT_GAP: f32 = 3.0;
/// What the inline volume adds to the speaker: the slider and its padding.
const VOL_SLIDER_W: f32 = 60.0 + 2.0 + 4.0;

/// The speaker opens the volume card on hover, adjusts volume on wheel, and mutes on click.
/// Uses the same circular `quiet_btn` hover halo as every other control in the dock.
fn volume_btn(s: &State, size: f32) -> El {
    let v = s.player.volume;
    let ic = if v < 0.01 {
        &ni::VOLUME_MUTE
    } else if v < 0.5 {
        &ni::VOLUME_LOW
    } else {
        &ni::VOLUME
    };
    let on = s.vol_open;
    let b = kit::quiet_btn("vol-btn", ic, 19.0, size, if on { th::text() } else { th::text2() }, S::Volume.get(s.lang)).checked(on);
    (if on { b.fill(th::glass_hover()) } else { b })
        .on_wheel(volume_wheel)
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
}

/// Cached maximum audio quality offered by Yandex for the currently playing track.
/// Prefers the higher of the probed maximum and the live playing stream so lossless streams
/// never display a stale lower rate.
pub(super) fn current_track_max_quality(s: &State) -> Option<crate::net::StreamQuality> {
    let probed = s.current().and_then(|t| s.track_max_quality.get(&t.id).copied());
    let live = s.player.current_audio;
    match (probed, live) {
        (Some(p), Some(l)) if l.is_higher_than(p) => Some(l),
        (Some(p), _) => Some(p),
        (None, Some(l)) if s.settings.quality == QualityPref::Best => Some(l),
        _ => None,
    }
}

fn quality_tip(s: &State) -> String {
    let lang = s.lang;
    let label = ni::quality_label(s.settings.quality).get(lang);
    let rate = quality_rate_text(s.settings.quality, current_track_max_quality(s), lang, true);
    format!("{} · {label} ({rate})", S::Quality.get(lang))
}

/// What the quality menu and the bar plate show for a tier: its bitrate, capped by the track.
pub(crate) fn quality_rate_text(quality: QualityPref, max: Option<crate::net::StreamQuality>, lang: crate::i18n::Lang, compact: bool) -> String {
    let kbps = S::Kbps.get(lang);
    match quality {
        QualityPref::Saver => {
            let rate = max.map(|m| m.bitrate_kbps).filter(|&b| b > 0 && b < 64).unwrap_or(64);
            format!("{rate} {kbps}")
        }
        QualityPref::Balanced => {
            let rate = max.map(|m| m.bitrate_kbps).filter(|&b| b > 0 && b < 192).unwrap_or(192);
            format!("{rate} {kbps}")
        }
        QualityPref::Best => {
            let text = if compact { max.map(|m| m.format_compact(lang)) } else { max.map(|m| m.format_full(lang)) };
            text.filter(|t| !t.is_empty()).unwrap_or_else(|| S::QualityMax.get(lang).to_owned())
        }
    }
}

pub(super) fn quality_btn_at(s: &State, key: &'static str, size: f32, rest: rune::Color) -> El {
    let q = s.settings.quality;
    let tip = quality_tip(s);
    let open = s.popover_open && matches!(&s.popover, Some(Popover::Quality { anchor }) if anchor == key);
    let ic = ni::quality_icon(q);
    let b = if open { kit::quiet_toggle(key, ic, 18.0, size, true, &tip) } else { kit::quiet_btn(key, ic, 18.0, size, rest, &tip) };
    b.on_press(move |s: &mut State| s.open_popover(Popover::Quality { anchor: key.into() }))
}

/// Whether My Wave (one of the Home arc wheel waves, not a standalone artist/track/collection wave) is playing.
pub fn wave_playing(s: &State) -> bool {
    s.current().is_some()
        && matches!(&s.player.source, Source::Wave { preset, .. } if (!preset.contains(':') && preset != "collection") || s.wheel_wave(preset).is_some())
}

// ---- shared with the player page ----------------------------------------------------------------------

pub fn shuffle_btn_sized(s: &State, size: f32, glyph: f32) -> El {
    kit::quiet_toggle("shuffle", &ni::SHUFFLE, glyph, size, s.player.shuffle, S::Shuffle.get(s.lang)).on_press(|s: &mut State| s.toggle_shuffle())
}

pub fn repeat_btn_sized(s: &State, size: f32, glyph: f32) -> El {
    let ic = if s.player.repeat == Repeat::One { &ni::REPEAT_ONE } else { &ni::REPEAT };
    kit::quiet_toggle("repeat", ic, glyph, size, s.player.repeat != Repeat::Off, S::Repeat.get(s.lang)).on_press(|s: &mut State| s.cycle_repeat())
}

/// Floating obsidian timestamp pill with a downward pointer droplet shown above a hovered or
/// scrubbed track seek bar.
pub fn seek_time_tip(s: &State, key: &'static str, bar_w: f32, top_y: f32) -> Option<El> {
    if kit::is_mobile() && !s.scrubbing {
        return None;
    }
    let (k, frac, lx) = s.seek_hover?;
    if k != key || s.player.dur_ms == 0 || bar_w <= 1.0 {
        return None;
    }
    let ms = (f64::from(frac.clamp(0.0, 1.0)) * s.player.dur_ms as f64).round() as u64;
    let txt = crate::player::fmt_time(ms);
    let style = TextStyle::new(11.5, 580.0).family(th::SANS).lh(15.0).features("'tnum' 1");
    let tw = kit::measure_w(&txt, style).ceil();
    let pw = (tw + 18.0).clamp(44.0, 82.0);
    let ph = 24.0;
    let cx = lx.clamp(0.0, bar_w);
    let px = (cx - pw * 0.5).clamp(0.0, (bar_w - pw).max(0.0)).round();
    let tip_x = (cx - px - 6.0).clamp(6.0, (pw - 18.0).max(6.0)).round();
    let light = th::light();
    let bg = if light { th::rgba(0xfafafc, 0.96) } else { th::rgba(0x111216, 0.94) };
    let rim = th::glass_border_strong();
    let sh_col = th::rgba(0x000000, if light { 0.14 } else { 0.48 });
    Some(
        el().key(format!("{key}-tip"))
            .absolute(px, top_y)
            .w(pw)
            .h(ph + 7.0)
            .transition(Transition::none())
            .instant_changes()
            .child(
                row()
                    .w(pw)
                    .h(ph)
                    .radius(12.0)
                    .center()
                    .fill(bg)
                    .border(1.0, rim)
                    .shadow(6.0, 16.0, sh_col)
                    .child(label(txt, style, th::text())),
            )
            .child(icon(&icons::TOOLTIP_DROPLET, 12.0).color(bg).absolute(tip_x, ph - 2.0)),
    )
}

/// Seek line for Now Playing (`fx::BARS` when waveform is enabled, or native progress bar with
/// buffered indicator, full-height hover wash, and optional pastel cover accent tint).
#[expect(clippy::too_many_arguments, reason = "seek bar geometry, mode, alpha, and optional accent tint")]
pub fn seek_bars_tinted(s: &State, key: &'static str, seed: f32, width: f32, h: f32, dock: bool, alpha: f32, tint: Option<rune::Color>) -> El {
    let a = alpha.clamp(0.0, 1.0);
    let drag = move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
        let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
        let up = d.phase == Phase::Up;
        s.scrubbing = !up;
        s.seek_hover = if up { None } else { Some((key, f, d.x.clamp(0.0, d.w))) };
        s.player.pos_ms = (f as f64 * s.player.dur_ms as f64) as u64;
        s.sync_lives();
        if up {
            s.seek_frac(f);
        }
    };
    let on_move = move |s: &mut State, p: rune::PointerEvent, _tx: &mut Tx| {
        if kit::is_mobile() {
            return;
        }
        if p.w > 1.0 {
            let f = (p.x / p.w).clamp(0.0, 1.0);
            let lx = p.x.clamp(0.0, p.w);
            let changed = s.seek_hover.is_none_or(|(k, _, px)| k != key || (px - lx).abs() >= 1.0);
            if changed {
                s.seek_hover = Some((key, f, lx));
            }
        }
    };
    let on_hover = move |s: &mut State, over: bool, _tx: &mut Tx| {
        if !over && !s.scrubbing && s.seek_hover.is_some_and(|(k, _, _)| k == key) {
            s.seek_hover = None;
        }
    };
    let w = width.max(40.0);
    let tip = (a > 0.5).then(|| seek_time_tip(s, key, w, if h < 24.0 { -30.0 } else { -26.0 })).flatten();
    let slot = el()
        .key(key)
        .role("slider")
        .w_full()
        .h(h)
        .cursor(Cursor::Pointer)
        .transition(Transition::none())
        .on_drag(drag)
        .on_pointer_move_local(on_move)
        .on_hover_change(on_hover);
    if !dock && s.settings.stage.waveform && fx::bars_ready() {
        let (pitch, bar) = if h < 24.0 { (5.0, 2.5) } else { (6.0, 3.0) };
        return slot
            .child(el().key(format!("{key}-bars")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fx(fx::BARS).fx_data([seed, pitch, bar, 1.0 - a]))
            .children(tip);
    }
    let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let buf_frac = if s.player.loading { 0.0 } else { s.player.buffered_frac.clamp(0.0, 1.0).max(frac) };
    let buf_w = (w * buf_frac).round();
    let hover_w = if kit::is_mobile() && !s.scrubbing {
        None
    } else {
        s.seek_hover.and_then(|(k, _, lx)| (k == key).then_some(lx.clamp(0.0, w).round()))
    };
    let mobile = kit::is_mobile();
    let band_h: f32 = if dock { 10.0 } else { 12.0 };
    let line_h: f32 = if dock {
        3.5
    } else if mobile {
        if s.scrubbing { 9.0 } else { 7.0 }
    } else {
        4.0
    };
    if !dock {
        let prev_h = s.seek_h_np.replace(line_h);
        if (prev_h - line_h).abs() > 0.1 {
            s.seek_px_np.set(u32::MAX);
        }
    } else {
        let prev_h = s.seek_h_dock.replace(line_h);
        if (prev_h - line_h).abs() > 0.1 {
            s.seek_px_dock.set(u32::MAX);
        }
    }
    let (live, thumb_live) = s.update_seek_live(dock, w, frac);
    let line_r = line_h * 0.5;
    let line_y = ((band_h - line_h) * 0.5).round();
    let band_top = ((h - band_h) * 0.5).max(0.0);
    let show_thumb = s.scrubbing || !mobile;
    let light = th::light();
    let fill_col = tint.unwrap_or_else(th::text).alpha(a);
    let (glow_blur, glow_col) = if light {
        (6.0, tint.unwrap_or_else(|| th::rgb(0x1c1c1b)).alpha(0.22 * a))
    } else {
        (11.0, tint.unwrap_or_else(|| th::rgb(0xffffff)).alpha(0.55 * a))
    };
    let mut track = el()
        .key(format!("{key}-track"))
        .absolute(0.0, line_y)
        .w(w)
        .h(line_h)
        .radius(line_r)
        .fill(th::veil(if light { 0.12 } else { 0.13 } * a))
        .transition(Transition::none())
        // Full-hit-box hover wash driven by `slot.hov_group()` so hovering anywhere inside the
        // tall slider zone lights up the line, matching the tooltip's hit area.
        .child(el().key(format!("{key}-hov")).absolute(0.0, 0.0).w_full().h_full().radius(line_r).fill(th::veil(if light { 0.09 } else { 0.11 } * a)).gop(0.0, 1.0).transition(Transition::none()));
    if buf_w > 1.0 {
        track = track.child(
            el().key(format!("{key}-buf"))
                .absolute(0.0, 0.0)
                .w(buf_w)
                .h(line_h)
                .radius(line_r)
                .fill(th::veil(if light { 0.14 } else { 0.17 } * a))
                .transition(Transition::none()),
        );
    }
    if let Some(hw) = hover_w
        && hw > 1.0
    {
        track = track.child(
            el().key(format!("{key}-preview"))
                .absolute(0.0, 0.0)
                .w(hw)
                .h(line_h)
                .radius(line_r)
                .fill(fill_col.alpha(0.32 * a))
                .transition(Transition::none()),
        );
    }
    track = track.child(el().key(format!("{key}-fill")).radius(line_r).fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(live).transition(Transition::none()));
    slot.hov_group()
        .child(
            el().key(format!("{key}-band"))
                .absolute(0.0, band_top)
                .w(w)
                .h(band_h)
                .transition(Transition::none())
                .child(track)
                .children(show_thumb.then(|| {
                    let th_el = el()
                        .key(format!("{key}-thumb"))
                        .radius(band_h * 0.5)
                        .fill(fill_col)
                        .shadow(0.0, glow_blur, glow_col)
                        .live_rect(thumb_live)
                        .transition(Transition::none());
                    if s.scrubbing { th_el } else { th_el.gop(0.0, 1.0) }
                })),
        )
        .children(tip)
}


// ---- mobile navigation & floating mini-player bar ---------------------------------------------

/// Borderless icon-only bottom navigation bar for phones and narrow viewports.
pub fn mobile_nav(s: &State, _w: f32, np_t: f32) -> El {
    let items: [(Page, &'static Icon, &'static Icon, S); 4] = [
        (Page::Home, &icons::NAV_HOME, &icons::NAV_HOME_ON, S::Home),
        (Page::Explore, &icons::NAV_EXPLORE, &icons::NAV_EXPLORE_ON, S::Explore),
        (Page::Search, &icons::NAV_SEARCH, &icons::NAV_SEARCH_ON, S::Search),
        (Page::Library, &icons::NAV_LIBRARY, &icons::NAV_LIBRARY_ON, S::Collection),
    ];
    let safe_b = kit::safe_bottom();
    let total_h = kit::MOBILE_NAV_H + safe_b;
    let np_e = np_t.clamp(0.0, 1.0);
    let np_e = 1.0 - (1.0 - np_e).powi(3);
    let dy = (total_h + 12.0) * np_e;
    let here = s.page.rail();

    let mut tabs = row()
        .key("mobile-nav-row")
        .w_full()
        .h(kit::MOBILE_NAV_H)
        .px(10.0)
        .items_center();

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
            .h(52.0)
            .radius(14.0)
            .center()
            .cursor(Cursor::Pointer)
            .glow_press(14.0)
            .on_press(move |s: &mut State| {
                s.close_settings();
                if target == Page::Library {
                    s.open_collection();
                } else {
                    s.go(target.clone());
                }
            })
            .child(icon(if on { on_icon } else { off }, 26.0).color(col_ink));
        tabs = tabs.child(btn);
    }

    col()
        .key("mobile-nav")
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .h(total_h)
        .pb(safe_b)
        .offset(0.0, dy)
        .transition(Transition::none())
        .instant_changes()
        .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p))
        .on_press(|_s: &mut State| {})
        .child(tabs)
}

/// Compact floating player pill sitting above `mobile_nav` on phones and narrow viewports.
pub fn mobile_bar(s: &State, w: f32, np_open: bool, np_t: f32) -> El {
    let safe_b = kit::safe_bottom();
    let bottom = kit::MOBILE_NAV_H + safe_b + 8.0;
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

/// Same unified floating mini-player carousel used inside Lyrics and Queue tabs on mobile.
pub fn mobile_bar_in_np(s: &State, w: f32, bottom: f32) -> El {
    mobile_bar_carousel(s, w, 1.0, bottom, 0.0, true)
}

fn mobile_bar_skeleton(s: &State, w: f32, vis: f32, bottom: f32, dy: f32) -> El {
    let light = th::light();
    let card_w = (w - 36.0).max(240.0);
    let left_x = ((w - card_w) * 0.5).round();
    let bar_r = super::ds::dock_r();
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
                .child(el().w(48.0).h(48.0).radius((bar_r - 9.0).max(8.0)).continuous_corners().fill(bone))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(6.0)
                        .child(label(wave_title, title_st, th::text().alpha(0.86 * vis)).truncate())
                        .child(el().w(104.0).h(9.0).radius(4.5).fill(bone_soft)),
                )
                .child(el().w(20.0).h(20.0).radius(10.0).fill(bone_soft))
                .child(
                    row()
                        .w(40.0)
                        .h(40.0)
                        .radius(20.0)
                        .center()
                        .fill(th::veil(0.10 * vis))
                        .child(kit::spin(icon(&icons::SPINNER, 18.0).color(th::text().alpha(0.90 * vis)))),
                ),
        );
    el().key("bar")
        .pin(Some(0.0), None, Some(0.0), Some(bottom))
        .h(kit::MOBILE_BAR_H)
        .offset(0.0, dy)
        .transition(Transition::none())
        .instant_changes()
        .child(card)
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
    let card_w = (w - 36.0).max(240.0);
    let card_gap = 8.0;
    let step = card_w + card_gap;
    let offset_x = s.mbar_swipe.t;
    let (prev_t, next_t) = s.adjacent_tracks();
    let has_prev = s.can_prev();
    let has_next = s.can_next();

    let cov_sz = 48.0;
    let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let title_st = TextStyle::new(15.5, 600.0).family(th::SANS).lh(20.0);
    let artist_st = TextStyle::new(13.5, 440.0).family(th::SANS).lh(17.0);
    let light = th::light();
    let key_pfx = if in_np_tab { "npbar" } else { "mbar" };

    let build_card = |track: &ym_api::Track, idx: i32| -> El {
        let is_cur = idx == 0;
        let slot_dx = idx as f32 * step + offset_x;
        let dist = (slot_dx / step).abs().clamp(0.0, 1.0);
        let card_vis = (vis * (1.0 - 0.58 * dist)).clamp(0.0, 1.0);
        let left_x = ((w - card_w) * 0.5 + slot_dx).round();

        let cover_mark = if is_cur {
            if in_np_tab { "np-mini-cov" } else { "bar-cover-mark" }
        } else {
            "mbar-side-cov"
        };
        let cov_r = (super::ds::dock_r() - (kit::MOBILE_BAR_H - cov_sz) * 0.5).max(8.0);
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
            track_area = track_area
                .role("button")
                .label(if in_np_tab { S::BackToPlayer.get(lang) } else { S::NowPlaying.get(lang) })
                .cursor(Cursor::Pointer)
                .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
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
                            s.np_dragging = false;
                            if !d.cancelled() && (s.np.t > 0.20 || vy < -320.0) {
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
                            if in_np_tab {
                                s.set_np_tab(NpTab::Closed);
                            } else {
                                s.set_np(true);
                            }
                        }
                    }
                });
        }

        let mut content = row()
            .key(format!("{key_pfx}-body-{idx}"))
            .w_full()
            .h_full()
            .pl(9.0)
            .pr(10.0)
            .gap(10.0)
            .items_center()
            .child(track_area);

        if is_cur {
            content = content
                .child(kit::np_like_button(s, track, 42.0, 20.5))
                .child(kit::bar_play_btn(s, 42.0, 19.0));
        } else {
            let liked = s.is_liked(&track.id);
            content = content
                .child(
                    row()
                        .w(42.0)
                        .h(42.0)
                        .center()
                        .child(icon(if liked { &ni::HEART_FILL } else { &ni::HEART }, 20.5).color(if liked { th::like_red().alpha(card_vis) } else { th::fade(th::text2(), card_vis) })),
                )
                .child(
                    row()
                        .w(42.0)
                        .h(42.0)
                        .radius(21.0)
                        .center()
                        .fill(th::veil(0.10 * card_vis))
                        .child(icon(&ni::PLAY, 19.0).color(th::text().alpha(card_vis))),
                );
        }

        let bar_r = super::ds::dock_r();
        let bg_a = if in_np_tab { 0.36 } else { 0.24 };
        let bar_bg = if light { th::rgba(0xf7f7fa, bg_a * card_vis) } else { th::rgba(0x0b0c10, bg_a * card_vis) };
        let bar_tint = super::blobs::cover_tint(s.palette.wave, light, (if light { 0.07 } else { 0.16 }) * card_vis);
        let bar_rim = th::sheet_border(card_vis);

        let mut inner = el()
            .key(format!("{key_pfx}-clip-{idx}"))
            .w_full()
            .h_full()
            .clip_rounded(bar_r)
            .transition(Transition::none())
            .children(bar_tint.map(|tint| {
                el().key(format!("{key_pfx}-tint-{idx}"))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .fill(tint)
                    .transition(Transition::none())
            }));

        if is_cur {
            let wall_live = s.update_dock_wall_live(card_w, kit::MOBILE_BAR_H, frac);
            let wall_col = if light {
                th::rgba(0x000000, 0.065 * card_vis)
            } else {
                th::rgba(0xffffff, 0.095 * card_vis)
            };
            inner = inner.child(
                el().key(format!("{key_pfx}-prog-wall"))
                    .fill(wall_col)
                    .live_rect(wall_live)
                    .transition(Transition::none()),
            );
        }
        inner = inner.child(content);

        el().key(if is_cur { format!("{key_pfx}-card-cur") } else { format!("{key_pfx}-card-{idx}") })
            .absolute(left_x, 0.0)
            .w(card_w)
            .h(kit::MOBILE_BAR_H)
            .radius(bar_r)
            .continuous_corners()
            .fill(bar_bg)
            .border(1.0, bar_rim)
            .shadow(6.0, 24.0, th::rgba(0x000000, if light { 0.12 } else { 0.44 } * card_vis))
            .transition(Transition::none())
            .child(kit::glass_alpha(Glass::Dock, bar_r, card_vis))
            .child(inner)
    };

    let mut strip = el()
        .key(if in_np_tab { "np-mobile-bar" } else { "bar" })
        .pin(Some(0.0), None, Some(0.0), Some(bottom))
        .h(kit::MOBILE_BAR_H)
        .offset(0.0, dy)
        .transition(Transition::none())
        .instant_changes()
        .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p));

    if let Some(pt) = prev_t {
        strip = strip.child(build_card(pt, -1));
    }
    if let Some(nt) = next_t {
        strip = strip.child(build_card(nt, 1));
    }
    strip.child(build_card(t, 0))
}
