mod mobile;
mod seek;

pub use mobile::{mobile_bar, mobile_bar_in_np, mobile_nav};
pub use seek::{seek_bars_tinted, seek_time_tip};

use self::seek::dock_top_seek;
use crate::ui::kit::{GlowPress as _, Hover as _};
use rune::{Align, Cursor, Drag, El, Icon, Phase, Transition, Tx, col, el, icon, row};

use crate::app::{NpTab, Page, Popover, Source, State};
use crate::fx::Glass;
use crate::i18n::S;
use crate::store::{QualityPref, Repeat};
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, BAR_GAP, BAR_H, RAIL_W, TITLE_H, label};
use crate::ui::np::icons as ni;

const NAV_BTN: f32 = 46.0;
const NAV_GAP: f32 = 6.0;
const PINNED_BTN: f32 = 40.0;
const NAV_GLYPH: f32 = 21.5;
const FOOT_BTN: f32 = BAR_H * 0.5;
const BAR_COVER: f32 = 54.0;
fn nav_plate(on: bool) -> El {
    let r = 11.0;
    if on {
        el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().child(crate::ui::design::surface_glass_layer(
            crate::fx::SurfaceGlass::ControlActive,
            r,
            0.0,
            false,
        ))
    } else {
        el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(th::veil(0.055)).gop(0.0, 1.0)
    }
}
pub const CHIP: f32 = kit::CHROME;

pub fn rail(s: &State, w: f32, lead: f32, np_t: f32) -> El {
    let items: [(Page, &'static Icon, &'static Icon, S); 4] = [
        (Page::Search, &icons::NAV_SEARCH, &icons::NAV_SEARCH_ON, S::Search),
        (Page::Home, &icons::NAV_HOME, &icons::NAV_HOME_ON, S::Home),
        (Page::Explore, &icons::NAV_EXPLORE, &icons::NAV_EXPLORE_ON, S::Explore),
        (Page::Library, &icons::NAV_LIBRARY, &icons::NAV_LIBRARY_ON, S::Collection),
    ];
    let here = s.page.rail();
    let dl_active = s.download_activity.is_some_and(|a| a.active > 0);
    let dl_on = s.page == Page::Downloads && !s.settings_open;
    let settings_on = s.settings_open;
    let active_idx = if dl_on || settings_on { None } else { items.iter().position(|(p, _, _, _)| *p == here) };
    let list_h = items.len() as f32 * NAV_BTN + items.len().saturating_sub(1) as f32 * NAV_GAP;
    let mut places_col = col().key("rail-places-list").absolute(0.0, 0.0).w(RAIL_W).h(list_h).gap(NAV_GAP).items_center().transition(Transition::none());
    for (idx, (page, off, on_icon, name)) in items.into_iter().enumerate() {
        let on = active_idx == Some(idx);
        let target = page.clone();
        let mut b = row()
            .key(format!("nav-{}", page.key()))
            .role("button")
            .label(name.get(s.lang))
            .help(name.get(s.lang))
            .checked(on)
            .w(NAV_BTN)
            .h(NAV_BTN)
            .radius(11.0)
            .continuous_corners()
            .center()
            .cursor(Cursor::Pointer)
            .glow_press(11.0)
            .hov_group()
            .transition(Transition::none())
            .on_press(move |s: &mut State| {
                if target == Page::Library {
                    s.open_collection();
                } else {
                    s.go(target.clone());
                }
            });
        if !on {
            b = b.child(nav_plate(false));
        }
        let col_ink = if on { th::text().alpha(0.88) } else { th::text3() };
        places_col = places_col.child(b.child(icon(if on { on_icon } else { off }, NAV_GLYPH).color(col_ink).gcol(th::text().alpha(0.88))));
    }
    let pill_x = ((RAIL_W - NAV_BTN) * 0.5).round();
    let mut places = el().key("rail-places").w(RAIL_W).h(list_h).transition(Transition::none());
    if let Some(idx) = active_idx {
        let pill_y = idx as f32 * (NAV_BTN + NAV_GAP);
        places = places.child(
            el().key("rail-active-pill")
                .absolute(pill_x, pill_y)
                .w(NAV_BTN)
                .h(NAV_BTN)
                .radius(11.0)
                .continuous_corners()
                .animated_changes()
                .motion(rune::Spring::new(0.22, 0.0))
                .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::ControlActive, 11.0, 0.0, false)),
        );
    }
    let places = places.child(places_col);
    let pinned = pinned_strip(s);
    let downloads = row()
        .key("rail-downloads")
        .role("button")
        .label(S::DownloadManager.get(s.lang))
        .help(S::DownloadManager.get(s.lang))
        .checked(dl_on)
        .w(NAV_BTN)
        .h(FOOT_BTN)
        .radius(11.0)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .glow_press(11.0)
        .hov_group()
        .on_press(|s: &mut State| s.open_downloads_manager())
        .child(nav_plate(dl_on))
        .child(if dl_active {
            kit::spin(icon(&icons::SPINNER, 17.0).color(th::rgb(0x3dd27f)))
        } else {
            icon(&icons::DOWNLOAD, 18.0).color(if dl_on { th::text().alpha(0.88) } else { th::text3() }).gcol(th::text().alpha(0.88))
        });
    let settings = row()
        .key("rail-settings")
        .role("button")
        .label(S::Settings.get(s.lang))
        .help(S::Settings.get(s.lang))
        .checked(settings_on)
        .w(NAV_BTN)
        .h(FOOT_BTN)
        .radius(11.0)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .glow_press(11.0)
        .hov_group()
        .on_press(|s: &mut State| s.open_settings())
        .child(nav_plate(settings_on))
        .child(
            icon(if settings_on { &icons::NAV_SETTINGS_ON } else { &icons::NAV_SETTINGS }, NAV_GLYPH)
                .color(if settings_on { th::text().alpha(0.88) } else { th::text3() })
                .gcol(th::text().alpha(0.88)),
        );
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
    let mut col_el = col().key("rail").absolute(0.0, 0.0).w(RAIL_W).h_full().items_center().offset(-16.0 * np_e, 0.0).transition(Transition::none()).instant_changes();
    if mac_chrome {
        col_el = col_el.child(row().key("rail-top").w(RAIL_W).h(TITLE_H).window_drag().transition(Transition::none())).child(profile(s).mt(2.0)).child(places.mt(10.0));
    } else {
        col_el = col_el.child(row().key("rail-top").w(RAIL_W).h(TITLE_H).center().window_drag().transition(Transition::none()).child(profile(s))).child(places.mt(8.0));
    }
    col_el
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

pub fn update_pill(s: &State) -> Option<El> {
    use crate::update::Ui;
    let lang = s.lang;
    let tip = match &s.update {
        Ui::Available(r) => format!("{} {}", S::UpdateShort.get(lang), r.version.trim_start_matches('v')),
        Ui::Ready(r) => {
            let label = if cfg!(target_os = "android") { S::UpdateDownloaded } else { S::UpdateReady };
            format!("{} {}", label.get(lang), r.version.trim_start_matches('v'))
        }
        Ui::NeedsPermission(_) => S::UpdateNeedsPermTitle.get(lang).to_owned(),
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
    let k = crate::ui::design::kit(s);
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

pub fn account_picture(s: &State, size: f32, initial: &str) -> El {
    let r = size * 0.5;
    let glass = crate::fx::glass_enabled();
    let inner_sz = if glass { (size - 6.0).max(20.0) } else { (size - 4.0).max(20.0) };
    let base = row().w(inner_sz).h(inner_sz).radius(inner_sz * 0.5).center().fill(th::veil(0.08)).transition(Transition::none());
    let style = if inner_sz >= 36.0 { th::H3 } else { th::BODY_M };
    let base = base.child(label(initial.to_owned(), style, th::text()));
    let pic = match &s.avatar {
        Some(url) => base.child(kit::picture_url(s, url, inner_sz * 0.5)),
        None => base,
    };
    let mut frame = row().w(size).h(size).radius(r).continuous_corners().clip_rounded(r).center().transition(Transition::none());
    frame = if glass { frame.child(kit::glass_alpha(Glass::Chip, r, 1.0)) } else { frame.fill(th::chip_fill(1.0)).border(1.0, th::sheet_border(1.0)) };
    frame.child(pic)
}

pub(super) fn profile(s: &State) -> El {
    let sz = if kit::is_mobile() { 38.0 } else { CHIP };
    let r = sz * 0.5;
    row()
        .key("profile")
        .role("button")
        .label(S::ProfileMenu.get(s.lang))
        .help(S::ProfileMenu.get(s.lang))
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

pub fn bar(s: &State, w: f32, np_open: bool, np_t: f32) -> El {
    let (left, width) = bar_span(w);
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let bar_e = if s.headless && s.bar_pop.t == 0.0 && s.page != Page::Home && s.current().is_some() { 1.0 } else { smooth(s.bar_pop.t) };
    let np_out = if np_open { smooth(np_t / 0.55) } else { smooth((np_t - 0.12) / 0.65) };
    let vis = (bar_e * (1.0 - np_out)).clamp(0.0, 1.0);
    let dy = (1.0 - bar_e) * (BAR_H + BAR_GAP + 8.0) + if np_open { 38.0 * np_out } else { 0.0 };
    let seek_active = s.settings.dock_seek_always || s.over_bar || s.scrubbing || s.seek_hover.is_some_and(|(k, _, _)| k == "seek");
    let seek_vis = if seek_active { vis } else { 0.0 };
    let dock_seek = s.current().map(|t| dock_top_seek(s, t, width, seek_vis, vis));
    let (seek_track, seek_hit) = match dock_seek {
        Some((tr, hit)) => (Some(tr), Some(hit)),
        None => (None, None),
    };
    let dock_r = crate::ui::design::dock_r();
    let mut dock_bar = row()
        .key("bar")
        .pin(Some(left), None, Some(w - left - width), Some(BAR_GAP))
        .h(BAR_H)
        .radius(dock_r)
        .continuous_corners()
        .offset(0.0, dy)
        .transition(Transition::none())
        .instant_changes()
        .on_press(|_s: &mut State| {})
        .on_hover_change(|s: &mut State, on: bool, _tx: &mut Tx| s.over_bar = on)
        .shadow(10.0, 32.0, th::rgba(0x000000, if th::light() { 0.11 } else { 0.46 } * vis))
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::FrostedDock, dock_r, 0.0, false))
        .children(
            crate::ui::blobs::cover_tint(s.palette.wave, th::light(), (if th::light() { 0.035 } else { 0.065 }) * vis)
                .map(|tint| el().key("bar-cover-tint").absolute(0.0, 0.0).w_full().h_full().radius(dock_r).continuous_corners().fill(tint).transition(Transition::none())),
        )
        .children(seek_track)
        .child(if s.player.wave_fetching && s.wave_label.is_some() { desktop_bar_skeleton(s, width, vis) } else { playing(s, width, vis) })
        .children(seek_hit);
    if vis < 0.999 {
        dock_bar = dock_bar.opacity(vis);
    }
    dock_bar
}

pub fn bar_span(w: f32) -> (f32, f32) {
    let max: f32 = kit::PAGE_MAX - 2.0 * kit::PAGE_PAD + 2.0 * BAR_GAP;
    let centre = RAIL_W + (w - RAIL_W) * 0.5;
    let left = centre - max * 0.5;
    if left < RAIL_W + BAR_GAP {
        return (BAR_GAP, (w - 2.0 * BAR_GAP).max(0.0));
    }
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
        .child(el().w(BAR_COVER).h(BAR_COVER).radius(crate::ui::design::dock_r() - (BAR_H - BAR_COVER) * 0.5).continuous_corners().fill(bone))
        .child(
            col().grow(1.0).min_w(0.0).gap(5.0).child(label(wave_title, th::H3, th::text().alpha(0.84 * vis)).truncate()).child(el().w(92.0).h(9.0).radius(4.5).fill(bone_soft)),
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
        .child(row().w(t_play).h(t_play).radius(t_play * 0.5).center().fill(th::veil(0.11 * vis)).child(kit::spin(icon(&icons::SPINNER, 16.0).color(th::text().alpha(0.88 * vis)))))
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
    let inline_vol = s.settings.volume_style == crate::store::VolumeStyle::Inline && mini_on && take(VOL_SLIDER_W);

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
        right = right.child(row().gap(6.0).items_center().child(dot(rbtn, 16.0)).child(el().w(VOL_SLIDER_W).h(4.0).radius(2.0).fill(bone_soft)));
    } else {
        right = right.child(dot(rbtn, 16.0));
    }
    if mini_on {
        right = right.child(dot(rbtn, 16.0));
    }

    row().key("bar-skeleton").w(width).h(BAR_H).pl((BAR_H - BAR_COVER) * 0.5).pr(12.0).items_center().justify_between().child(left).child(middle).child(right)
}

fn playing(s: &State, width: f32, vis: f32) -> El {
    let Some(t) = s.current() else { return el() };
    let lang = s.lang;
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
        .label(S::ExpandPlayer.get(lang))
        .help(S::ExpandPlayer.get(lang))
        .w(side_w)
        .h(BAR_COVER)
        .gap(12.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut State| s.set_np(true))
        .on_secondary_press(|s: &mut State, press, _tx: &mut Tx| s.open_player_menu(press.into()))
        .child(if s.np_open {
            el().key("bar-cover-gap").w(BAR_COVER).h(BAR_COVER)
        } else {
            let cov_r = (crate::ui::design::dock_r() - (BAR_H - BAR_COVER) * 0.5).max(10.0);
            let cov = kit::playing_cover(s, t, BAR_COVER, cov_r, "bar-cover-mark").key("bar-cover");
            if can_match { cov.matched("np-cover").matched_motion(th::FLIGHT_CLOSE).animated_changes().motion(th::FLIGHT_CLOSE) } else { cov }
        })
        .child(now_text);

    let bad = t.clone();
    let t_btn: f32 = if narrow { 34.0 } else { 36.0 };
    let t_skip: f32 = if narrow { 36.0 } else { 38.0 };
    let t_play: f32 = if narrow { 38.0 } else { 40.0 };
    let t_glyph = if narrow { 17.0 } else { 18.0 };
    let core = row()
        .gap(if narrow { 3.0 } else { 6.0 })
        .items_center()
        .child(shuffle_btn_sized(s, t_btn, t_glyph))
        .child(kit::skip_btn(s, false, "prev", &ni::PREV, t_glyph + 1.5, t_skip, th::text()))
        .child(kit::bar_play_btn(s, t_play, if narrow { 14.5 } else { 15.5 }))
        .child(kit::skip_btn(s, true, "next", &ni::NEXT, t_glyph + 1.5, t_skip, th::text()))
        .child(repeat_btn_sized(s, t_btn, t_glyph));
    let mut transport = row()
        .key("bar-transport")
        .h(t_play)
        .gap(if narrow { 5.0 } else { 8.0 })
        .items_center()
        .justify_center()
        .child(kit::np_like_button(s, t, t_btn, t_glyph))
        .child(core)
        .child({
            let disliked = s.is_disliked(&t.id);
            let col = if disliked { th::rgb(0xef5350) } else { th::text3() };
            kit::quiet_btn("dock-dislike", &ni::DISLIKE, t_glyph, t_btn, col, S::Dislike.get(lang)).checked(disliked).on_press(move |s: &mut State| s.toggle_dislike(&bad))
        });
    let mut middle = row().key("bar-mid").w(mid_w).h_full().gap(14.0).items_center().justify_center().offset(0.0, (1.0 - vis) * 8.0);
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

    let rbtn = RIGHT_BTN;
    let rglyph = 18.0;
    let mut room = side_w - (rbtn + RIGHT_GAP);
    let mut take = |w: f32| {
        let fits = room >= w + RIGHT_GAP;
        if fits {
            room -= w + RIGHT_GAP;
        }
        fits
    };
    let quality_icon = take(44.0);
    let queue_on = take(rbtn);
    let lyrics_on = queue_on && take(rbtn);
    let mini_on = lyrics_on && take(rbtn + 10.0);
    let inline_vol = s.settings.volume_style == crate::store::VolumeStyle::Inline && mini_on && take(VOL_SLIDER_W);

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
    if (lyrics_on || queue_on) && quality_icon {
        right = right.child(el().w(1.0).h(15.0).mx(3.0).fill(th::border_subtle()));
    }
    if quality_icon {
        right = right.child(quality_btn_at(s, "bar-quality", rbtn, th::text2()));
    }
    right = if inline_vol { right.child(volume_inline(s)) } else { right.child(volume_btn(s, rbtn)) };
    if mini_on {
        right = right.child(kit::quiet_toggle("bar-mini", &ni::MINI, rglyph, rbtn, s.mini_open, S::MiniPlayer.get(lang)).on_press(|s: &mut State| s.toggle_mini_player()));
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
        .items_center()
        .justify_between()
        .transition(Transition::none())
        .child(now)
        .child(middle)
        .child(right)
}

pub(super) fn volume_wheel(s: &mut State, e: rune::WheelEvent, _tx: &mut Tx) -> bool {
    if e.dy == 0.0 {
        return false;
    }
    let step = if e.precise { e.dy * 0.004 } else { e.dy.signum() * 0.05 };
    s.set_volume((s.player.volume + step).clamp(0.0, 1.0));
    true
}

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
        let mut t = el().key(format!("{key}-thumb")).absolute(thumb_x, thumb_y).w(thumb_d).h(thumb_d).radius(thumb_d * 0.5).fill(th::text()).animated_changes().motion(vol_spring);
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

fn volume_inline(s: &State) -> El {
    let v = s.player.volume.clamp(0.0, 1.0);
    let ic = if v < 0.01 {
        &ni::VOLUME_MUTE
    } else if v < 0.5 {
        &ni::VOLUME_LOW
    } else {
        &ni::VOLUME
    };
    let speaker = kit::quiet_btn("vol-mute", ic, 19.0, RIGHT_BTN, th::text2(), S::Volume.get(s.lang)).on_wheel(volume_wheel).on_press(State::toggle_mute);
    row().key("vol-inline-row").gap(2.0).pr(4.0).items_center().child(speaker).child(volume_slider(s, "vol-inline", 60.0))
}

const RIGHT_BTN: f32 = 36.0;
const RIGHT_GAP: f32 = 4.0;
const VOL_SLIDER_W: f32 = 60.0 + 2.0 + 4.0;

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
    let b = kit::quiet_btn("vol-btn", ic, 17.0, size, if on { th::text() } else { th::text2() }, S::Volume.get(s.lang)).checked(on);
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

pub(super) fn quality_btn_at(s: &State, key: &'static str, _size: f32, rest: rune::Color) -> El {
    let q = s.settings.quality;
    let tip = quality_tip(s);
    let open = s.popover_open && matches!(&s.popover, Some(Popover::Quality { anchor }) if anchor == key);
    let badge = match q {
        QualityPref::Saver => "LQ",
        QualityPref::Balanced => "SQ",
        QualityPref::Best => {
            if current_track_max_quality(s).is_some_and(|m| m.codec == glint_core::network::AudioCodec::Flac) {
                "FLAC"
            } else {
                "HQ"
            }
        }
    };
    let style = rune::TextStyle::new(10.5, 620.0).family(th::SANS).tracking(0.4).lh(13.0).features("'tnum' 1");
    row()
        .key(key)
        .role("button")
        .label(tip.as_str())
        .help(tip.as_str())
        .checked(open)
        .h(24.0)
        .px(7.5)
        .mx(2.0)
        .radius(7.0)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(if open { th::surface_selected() } else { th::glass_fill() })
        .border(0.5, if open { th::border_strong() } else { th::border_subtle() })
        .hov(th::glass_hover())
        .hov_group()
        .glow_press(7.0)
        .on_press(move |s: &mut State| s.open_popover(Popover::Quality { anchor: key.into() }))
        .child(label(badge, style, if open { th::text() } else { rest }).gcol(th::text()))
}

pub fn wave_playing(s: &State) -> bool {
    s.current().is_some() && matches!(&s.player.source, Source::Wave { preset, .. } if (!preset.contains(':') && preset != "collection") || s.wheel_wave(preset).is_some())
}

pub fn shuffle_btn_sized(s: &State, size: f32, glyph: f32) -> El {
    kit::quiet_toggle("shuffle", &ni::SHUFFLE, glyph, size, s.player.shuffle, S::Shuffle.get(s.lang)).on_press(|s: &mut State| s.toggle_shuffle())
}

pub fn repeat_btn_sized(s: &State, size: f32, glyph: f32) -> El {
    let ic = if s.player.repeat == Repeat::One { &ni::REPEAT_ONE } else { &ni::REPEAT };
    kit::quiet_toggle("repeat", ic, glyph, size, s.player.repeat != Repeat::Off, S::Repeat.get(s.lang)).on_press(|s: &mut State| s.cycle_repeat())
}
