mod filters;
mod overview;
mod sections;

pub(crate) use filters::track_matches_filter;
pub(in crate::ui::pages) use filters::{dl_filter_bar, format_listen_hours};

use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use rune::{Align, Cursor, El, GrowthSpec, TextStyle, Transition, col, el, icon, row, text_input};

type GridCacheKey = (LibTab, PlaylistTab, usize, usize, String, u8, u8);
static GRID_CACHE: Mutex<Option<(GridCacheKey, Arc<[usize]>)>> = Mutex::new(None);

pub fn clear_library_grid_cache() {
    if let Ok(mut g) = GRID_CACHE.lock() {
        *g = None;
    }
}

fn cached_grid_indices(key: GridCacheKey, build: impl FnOnce() -> Vec<usize>) -> Arc<[usize]> {
    let mut guard = GRID_CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((prev, cached)) = guard.as_ref()
        && *prev == key
    {
        return Arc::clone(cached);
    }
    let built: Arc<[usize]> = build().into();
    *guard = Some((key, Arc::clone(&built)));
    built
}

use self::filters::filter_bar;
use self::overview::{overview, small_pill, top_artist_card};
use self::sections::{dislikes_view, downloads_view, mobile_album_tile, mobile_artist_row, mobile_new_playlist_row, mobile_playlist_row, mobile_seg_switch};
use crate::app::{AlbumSort, ArtistSort, DiscKind, LibTab, Load, Page, PinnedItem, PlaylistSort, PlaylistTab, Popover, State, Station, TrackSort};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::design as ds;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, ListSrc, label};
use crate::ui::pages::detail::{HEAD_COVER_R, HEAD_GAP, HEAD_SIDE, HEAD_SIDE_S, HEAD_STEP_BY};
use crate::ui::pages::shared::{
    CARD_GAP, GRID_GAP, album_card_lazy, artist_card_lazy, card_row_h, column, current_soft_cover, fit, hscroll, hscroll_range, page_ambient_wash, playlist_card_lazy,
    record_visible_rows, row_arrows, track_list_with_header, virtual_grid, visible_row_window,
};
use crate::ui::shapes::Ill;

pub(super) fn liked_playlist_cover(s: &State, key: &'static str, side: f32, radius: f32) -> El {
    if let Some(tpl) = s.library.liked_cover.as_deref() {
        return el().key(key).w(side).h(side).radius(radius).child(kit::cover(s, Some(tpl), side, radius));
    }
    let cell = side * 0.5;
    let mut art = el().key(key).w(side).h(side).radius(radius).fill(th::veil(0.08));
    let mut count = 0;
    if let Some(tracks) = s.library.tracks.get() {
        let tile_corners = [[radius, 0.0, 0.0, 0.0], [0.0, radius, 0.0, 0.0], [0.0, 0.0, 0.0, radius], [0.0, 0.0, radius, 0.0]];
        for (i, track) in tracks.iter().take(4).enumerate() {
            let x = if i % 2 == 0 { 0.0 } else { cell };
            let y = if i < 2 { 0.0 } else { cell };
            let corners = tile_corners[i];
            art = art.child(el().absolute(x, y).w(cell + 1.0).h(cell + 1.0).corners(corners).fill(th::srgb(s.palette.colors[i])).child(kit::cover_tile(
                s,
                track.cover_template(),
                cell + 1.0,
                corners,
            )));
            count += 1;
        }
    }
    if count == 0 {
        art = art
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).fill(s.pal().accent.alpha(0.24)))
            .child(row().absolute(0.0, 0.0).w_full().h_full().center().child(icon(&icons::HEART_FILL, side * 0.34).color(th::text())));
    }
    art.child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).fill(th::rgba(0x000000, 0.10)).border(1.0, kit::cover_border()))
}

fn mobile_liked_hero(s: &State, w: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let hero_h = ((page_w * 1.12).clamp(404.0, 488.0) + kit::safe_top()).round();
    let photo_h = (hero_h - 20.0).max(368.0);
    let bg = th::bg();

    let backdrop = el().key("lib-m-hero-bg").absolute(0.0, 0.0).w(page_w).h(hero_h).linear_gradient(
        std::f32::consts::PI,
        if light {
            [(0.0, th::rgb(0xe89a95).alpha(0.58)), (0.55, th::rgb(0xf2c4c0).alpha(0.30)), (1.0, bg.alpha(0.0))]
        } else {
            [(0.0, th::rgb(0x6e1819).alpha(0.94)), (0.54, th::rgb(0x803734).alpha(0.72)), (1.0, bg.alpha(0.0))]
        },
    );

    let mut photo_layer = el().key("lib-m-hero-art").absolute(0.0, 0.0).w(page_w).h(photo_h).clip_fade(0.0, 0.0, 0.0, 175.0);
    if let Some(tpl) = s.library.liked_cover.as_deref() {
        photo_layer = photo_layer.child(kit::cover_rect_lg(s, Some(tpl), page_w, photo_h));
    } else {
        photo_layer =
            photo_layer.child(row().w(page_w).h(photo_h - 40.0).center().child(icon(&icons::HEART_FILL, 168.0).color(th::rgb(0xdf766d).alpha(if light { 0.36 } else { 0.44 }))));
    }

    let top_scrim = el()
        .key("lib-m-hero-scrim")
        .absolute(0.0, 0.0)
        .w(page_w)
        .h(hero_h)
        .linear_gradient(std::f32::consts::PI, [(0.0, bg.alpha(if light { 0.12 } else { 0.30 })), (0.24, bg.alpha(0.0)), (1.0, bg.alpha(0.0))]);

    let title_style = TextStyle::new(30.0, 820.0).family(th::SANS).tracking(-0.6).lh(34.0);
    let sub_style = TextStyle::new(13.5, 500.0).family(th::SANS).lh(17.0);
    let mut name_block =
        col().key("lib-m-hero-name").w_full().px(16.0).items_center().gap(5.0).child(label(S::Liked.get(lang).to_owned(), title_style, th::text()).align(Align::Center));

    let tracks_slice = s.library.tracks.get().filter(|v| !v.is_empty());
    if let Some(tracks) = tracks_slice {
        let total_secs: u64 = tracks.iter().filter_map(|t| t.duration_ms).sum::<u64>() / 1000;
        let count_str = lang.tracks(tracks.len());
        let summary = if total_secs >= 60 { format!("{count_str} · {}", format_listen_hours(total_secs, lang)) } else { count_str };
        name_block = name_block.child(label(summary, sub_style, th::text().alpha(0.76)).align(Align::Center));
    }

    let cap_style = TextStyle::new(12.0, 500.0).family(th::SANS).lh(15.0);
    let glass_circle_58 = |primary: bool| {
        let kind = if primary { crate::fx::SurfaceGlass::FrostedActive } else { crate::fx::SurfaceGlass::FrostedPill };
        let mut c = el().w(58.0).h(58.0).radius(29.0).continuous_corners().glow_press(29.0);
        if light {
            c = c.shadow(2.0, 10.0, th::rgba(0x111118, if primary { 0.11 } else { 0.07 }));
        }
        c.child(crate::ui::design::surface_glass_layer(kind, 29.0, if primary { 0.28 } else { 0.0 }, false))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(29.0).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
    };
    let action_circle = |key: &'static str, ic: &'static rune::Icon, ic_col: rune::Color, primary: bool, cap: &str| {
        col()
            .key(key)
            .role("button")
            .label(cap)
            .w(88.0)
            .gap(7.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(glass_circle_58(primary).child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(ic, if primary { 24.0 } else { 23.0 }).color(ic_col))))
            .child(label(cap.to_owned(), cap_style, th::text().alpha(0.84)).align(Align::Center).truncate().max_w(88.0))
    };

    let mut actions = row().key("lib-buttons").w_full().justify_center().gap(16.0).items_start();
    if let Some(tracks) = tracks_slice {
        let (dl_done, dl_active, dl_total) = s.download_progress_of(tracks);
        let all_done = dl_total > 0 && dl_done >= dl_total && dl_active == 0;
        let frac = if dl_total > 0 { dl_done as f32 / dl_total as f32 } else { 0.0 };
        let dl_btn = if dl_active > 0 {
            let cap = S::Cancel.get(lang);
            col()
                .key("lib-dl")
                .role("button")
                .label(cap)
                .w(88.0)
                .gap(7.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    glass_circle_58(false)
                        .child(kit::progress_ring("lib-dl-ring", 58.0, frac, true).absolute(0.0, 0.0))
                        .child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::CLOSE, 21.0).color(th::text()))),
                )
                .child(label(cap.to_owned(), cap_style, th::text().alpha(0.84)).align(Align::Center).truncate().max_w(88.0))
                .on_press(|s: &mut State| s.cancel_active_downloads())
        } else if all_done {
            let cap = match lang {
                Lang::Ru => "Скачано",
                Lang::En => "Downloaded",
            };
            col()
                .key("lib-dl")
                .role("button")
                .label(cap)
                .w(88.0)
                .gap(7.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(glass_circle_58(false).child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::CHECK, 23.0).color(th::rgb(0x3dd27f)))))
                .child(label(cap.to_owned(), cap_style, th::text().alpha(0.84)).align(Align::Center).truncate().max_w(88.0))
                .on_press(|s: &mut State| {
                    let list = s.library.tracks.get().cloned().unwrap_or_default();
                    s.ask_delete_downloads(list);
                })
        } else if dl_done > 0 {
            let pct = (frac * 100.0).floor().clamp(1.0, 99.0) as u32;
            let cap = format!("{pct}%");
            col()
                .key("lib-dl")
                .role("button")
                .label(cap.as_str())
                .w(88.0)
                .gap(7.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    glass_circle_58(false)
                        .child(kit::progress_ring("lib-dl-ring", 58.0, frac, false).absolute(0.0, 0.0))
                        .child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::DOWNLOAD, 22.0).color(th::text()))),
                )
                .child(label(cap, cap_style, th::text().alpha(0.84)).align(Align::Center).truncate().max_w(88.0))
                .on_press(|s: &mut State| {
                    let list = s.library.tracks.get().cloned().unwrap_or_default();
                    s.ask_download(list);
                })
        } else {
            let cap = match lang {
                Lang::Ru => "Скачать",
                Lang::En => "Download",
            };
            action_circle("lib-dl", &icons::DOWNLOAD, th::text(), false, cap).on_press(|s: &mut State| {
                let list = s.library.tracks.get().cloned().unwrap_or_default();
                s.ask_download(list);
            })
        };
        actions = actions.child(dl_btn);

        let own = s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked);
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        actions = actions.child(action_circle("lib-play", play_ic, th::text(), true, play_cap).on_press(|s: &mut State| {
            if s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked) {
                s.toggle_pause();
            } else {
                let list = s.list(ListSrc::Liked);
                s.play_all(list, false);
            }
        }));
    }

    let hero_tap = s.library.liked_cover.clone().map(|tpl| {
        let title = S::Liked.get(lang).to_owned();
        el().key("lib-m-hero-tap").absolute(0.0, 0.0).w(page_w).h(hero_h).cursor(Cursor::Pointer).on_press(move |s: &mut State| {
            s.open_lightbox_one(tpl.clone(), title.clone(), String::new(), "lib-m-hero-art", 0.0);
        })
    });

    el().key("lib-head")
        .w(page_w)
        .h(hero_h)
        .ml(-side_bleed)
        .clip_rounded(0.0)
        .transition(Transition::none())
        .child(backdrop)
        .child(photo_layer)
        .child(top_scrim)
        .children(hero_tap)
        .child(col().absolute(0.0, 0.0).w(page_w).h(hero_h).justify_end().pb(4.0).gap(16.0).items_center().child(name_block).child(actions))
}

pub(in crate::ui::pages) fn library(s: &State, w: f32) -> El {
    let tab = s.library.tab;
    match tab {
        LibTab::Overview => return overview(s, w),
        LibTab::Dislikes => return dislikes_view(s),
        LibTab::Downloads => return downloads_view(s, w),
        LibTab::Tracks | LibTab::Playlists | LibTab::Albums | LibTab::Artists => {}
    }

    let p = s.pal();
    let lang = s.lang;
    let cw = column(w);
    let q = s.library.filter.text.trim().to_owned();
    let query = crate::fuzzy_match::Query::new(&q);
    let pick = |n: usize, fields: &dyn Fn(usize) -> Vec<String>| -> Vec<usize> {
        match &query {
            None => (0..n).collect(),
            Some(qr) => crate::fuzzy_match::best((0..n).map(|i| {
                let f = fields(i);
                qr.tier(&f.iter().map(String::as_str).collect::<Vec<_>>())
            })),
        }
    };

    let input = text_input(&s.library.filter, th::BODY)
        .key("lib-search")
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .color(th::text())
        .placeholder(if tab == LibTab::Tracks { S::SearchTrack } else { S::SearchCollection }.get(lang), th::text3())
        .caret(s.caret_color(s.library.filter.focused, p.accent), p.accent.alpha(0.30))
        .on_edit(|s: &mut State| &mut s.library.filter);
    let clear = (!q.is_empty()).then(|| kit::search_clear("lib-search-clear", lang).on_press(|s: &mut State| s.library.filter.clear()));
    let field = kit::search_field("lib-search-field", ds::input_h(), input, clear);
    let new_pl = (tab == LibTab::Playlists).then(|| {
        kit::field_icon_btn("lib-new-pl", &icons::PLUS, S::NewPlaylist.get(lang)).on_press(|s: &mut State| {
            s.ask_new_playlist(None);
        })
    });
    let active_playlists = match s.library.playlist_tab {
        PlaylistTab::Own => &s.library.playlists,
        PlaylistTab::Liked => &s.library.liked_playlists,
    };
    let sort_now = match tab {
        LibTab::Tracks => (s.library.tracks.get().is_some_and(|v| v.len() > 1) || s.library.sort != TrackSort::Original)
            .then(|| (s.library.sort != TrackSort::Original).then(|| s.library.sort.name().get(lang))),
        LibTab::Playlists => (active_playlists.get().is_some_and(|v| v.len() > 1) || s.library.playlist_sort != PlaylistSort::Recent)
            .then(|| (s.library.playlist_sort != PlaylistSort::Recent).then(|| s.library.playlist_sort.name().get(lang))),
        LibTab::Albums => (s.library.albums.get().is_some_and(|v| v.len() > 1) || s.library.album_sort != AlbumSort::Recent || s.library.album_kind != DiscKind::All).then(|| {
            if s.library.album_kind != DiscKind::All {
                Some(s.library.album_kind.name().get(lang))
            } else if s.library.album_sort != AlbumSort::Recent {
                Some(s.library.album_sort.name().get(lang))
            } else {
                None
            }
        }),
        LibTab::Artists => (s.library.artists.get().is_some_and(|v| v.len() > 1) || s.library.artist_sort != ArtistSort::Recent)
            .then(|| (s.library.artist_sort != ArtistSort::Recent).then(|| s.library.artist_sort.name().get(lang))),
        LibTab::Overview | LibTab::Downloads | LibTab::Dislikes => None,
    };
    let sort_btn = sort_now.map(|now| {
        let open = s.popover_open && matches!(s.popover, Some(Popover::LibSort { .. }));
        kit::sort_button("lib-sort", s, now, open).on_press(|s: &mut State| s.open_popover(Popover::LibSort { anchor: "lib-sort".into() }))
    });

    let mobile = kit::is_mobile();
    let liked_slice = s.library.tracks.get().filter(|v| !v.is_empty());
    let head = if tab == LibTab::Tracks {
        let lead = liked_slice.map(|v| lang.tracks(v.len()));
        if mobile {
            mobile_liked_hero(s, w)
        } else {
            let side = if cw >= 640.0 { HEAD_SIDE } else { HEAD_SIDE_S };
            let pic = liked_playlist_cover(s, "lib-tracks-pic", side, HEAD_COVER_R).shadow(8.0, 24.0, th::rgba(0x000000, if th::light() { 0.14 } else { 0.40 }));
            let mut meta = col().key("lib-meta").grow(1.0).min_w(0.0).child(label(S::Liked.get(lang).to_owned(), th::RELEASE, th::text()).truncate().min_w(0.0));
            if let Some(lead) = lead {
                meta = meta.child(label(lead, th::BYLINE_M, th::text2()).mt(HEAD_STEP_BY));
            }
            if let Some(tracks) = liked_slice {
                let own = s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked);
                let playing = own && s.player.playing;
                let play_tip = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
                let play_circle = kit::play_circle_btn("lib-play", playing, 36.0, false, play_tip).on_press(|s: &mut State| {
                    if s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked) {
                        s.toggle_pause();
                    } else {
                        let list = s.list(ListSrc::Liked);
                        s.play_all(list, false);
                    }
                });
                let sp_btn = |k: &'static str, ic: &'static rune::Icon, col: rune::Color, tip: &str, active: bool| {
                    let kind = if active { crate::fx::SurfaceGlass::ControlActive } else { crate::fx::SurfaceGlass::Control };
                    let mut b = row().key(k).role("button").label(tip).help(tip).checked(active).w(36.0).h(36.0).radius(18.0).center().cursor(Cursor::Pointer).hov_group();
                    if th::light() {
                        b = b.shadow(2.0, 7.0, th::rgba(0x111118, 0.06));
                    }
                    b.child(ds::surface_glass_layer(kind, 18.0, if active { 0.28 } else { 0.0 }, false))
                        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(18.0).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
                        .glow_press(18.0)
                        .child(icon(ic, 16.0).color(col))
                };
                let shuf_btn = sp_btn("lib-shuffle", &icons::SHUFFLE, th::text2(), S::Shuffle.get(lang), false).on_press(|s: &mut State| {
                    let list = s.list(ListSrc::Liked);
                    s.play_all(list, true);
                });
                let pinned = s.is_page_pinned(&Page::Library);
                let more_on = s.popover_open && matches!(s.popover, Some(Popover::Liked { .. }));
                let downloaded = s.downloads_settled(tracks);
                let dl_btn = sp_btn(
                    "lib-dl",
                    if downloaded { &icons::CHECK } else { &icons::DOWNLOAD },
                    if downloaded { th::rgb(0x3dd27f) } else { th::text2() },
                    if downloaded { S::DownloadDone.get(lang) } else { S::DownloadAllLiked.get(lang) },
                    downloaded,
                )
                .on_press(move |s: &mut State| {
                    let list = s.library.tracks.get().cloned().unwrap_or_default();
                    if downloaded {
                        s.ask_delete_downloads(list);
                    } else {
                        s.ask_download(list);
                    }
                });
                let pin_btn = sp_btn(
                    "lib-pin",
                    if pinned { &icons::PIN_OFF } else { &icons::PIN },
                    if pinned { th::text() } else { th::text2() },
                    if pinned { S::Unpin.get(lang) } else { S::Pin.get(lang) },
                    pinned,
                )
                .on_press(|s: &mut State| {
                    let title = S::Liked.get(s.lang).to_owned();
                    let cover = s.library.liked_cover.clone();
                    s.toggle_pin_item(PinnedItem { page: Page::Library, title, cover, artist: false });
                });
                let more_btn = sp_btn("lib-more", &icons::MORE, if more_on { th::text() } else { th::text2() }, S::More.get(lang), more_on)
                    .on_press(|s: &mut State| s.open_popover(Popover::Liked { anchor: "lib-more".into() }));
                let buttons = row().key("lib-buttons").w_full().mt(14.0).gap(8.0).items_center().child(play_circle).child(shuf_btn).child(dl_btn).child(pin_btn).child(more_btn);
                meta = meta.child(buttons);
            }
            if cw < 640.0 {
                col().key("lib-head").w_full().gap(16.0).child(pic).child(meta.w_full())
            } else {
                row().key("lib-head").w_full().gap(HEAD_GAP).items_center().child(pic).child(meta)
            }
        }
    } else if mobile {
        el().key("lib-sub-head-spacer").h(2.0)
    } else {
        el().key("lib-sub-head-none")
    };

    let bar = if tab == LibTab::Playlists {
        let pl_tab = s.library.playlist_tab;
        if mobile {
            let seg = mobile_seg_switch(
                "lib-pl-seg",
                "lib-sub-pl-own",
                S::PlaylistsCreated.get(lang),
                "lib-sub-pl-liked",
                S::PlaylistsLiked.get(lang),
                pl_tab == PlaylistTab::Own,
                |s| s.library.playlist_tab = PlaylistTab::Own,
                |s| s.library.playlist_tab = PlaylistTab::Liked,
            );
            let m_new_btn = (pl_tab == PlaylistTab::Own).then(|| {
                let sz = ds::input_h();
                let r = sz * 0.5;
                row()
                    .key("lib-m-new-pl-btn")
                    .role("button")
                    .label(S::NewPlaylist.get(lang))
                    .help(S::NewPlaylist.get(lang))
                    .w(sz)
                    .h(sz)
                    .radius(r)
                    .continuous_corners()
                    .center()
                    .cursor(Cursor::Pointer)
                    .hov(th::glass_hover())
                    .glow_press(r)
                    .on_press(|s: &mut State| s.ask_new_playlist(None))
                    .child(ds::surface_glass_layer(crate::fx::SurfaceGlass::Control, r, 0.06, false))
                    .child(icon(&icons::PLUS, 18.0).color(th::text()))
            });
            let search_row = row().w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0)).children(sort_btn).children(m_new_btn);
            col().key("lib-bar").w_full().gap(10.0).child(seg).child(search_row)
        } else {
            let sel = if pl_tab == PlaylistTab::Own { 0 } else { 1 };
            let pills = kit::segmented_glass("lib-pl-tabs", &[S::PlaylistsCreated.get(lang), S::PlaylistsLiked.get(lang)], sel, |s, idx| {
                s.library.playlist_tab = if idx == 0 { PlaylistTab::Own } else { PlaylistTab::Liked };
            });
            let right = row().gap(8.0).items_center().child(field.w(240.0)).children(sort_btn).children(new_pl);
            row().key("lib-bar").w_full().gap(12.0).items_center().justify_between().child(pills).child(right)
        }
    } else if tab == LibTab::Albums && !mobile {
        let sel = DiscKind::ALL.iter().position(|&dk| dk == s.library.album_kind).unwrap_or(0);
        let labels = [DiscKind::All.name().get(lang), DiscKind::Albums.name().get(lang), DiscKind::Singles.name().get(lang), DiscKind::Compilations.name().get(lang)];
        let kinds = kit::segmented_glass("lib-alb-tabs", &labels, sel, |s, idx| {
            s.library.album_kind = DiscKind::ALL.get(idx).copied().unwrap_or(DiscKind::All);
        });
        let right = row().gap(8.0).items_center().child(field.w(240.0)).children(sort_btn);
        row().key("lib-bar").w_full().gap(12.0).items_center().justify_between().child(kinds).child(right)
    } else if mobile {
        row().key("lib-bar").w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0)).children(sort_btn)
    } else {
        row().key("lib-bar").w_full().gap(8.0).items_center().child(field.w(280.0)).children(sort_btn).children(new_pl)
    };

    let chips = if tab == LibTab::Tracks {
        liked_slice.and_then(|v| filter_bar(s, v))
    } else if mobile && tab == LibTab::Albums {
        let cur_kind = s.library.album_kind;
        let pad = kit::page_pad();
        let full_w = s.win_w.get().max(320.0);
        let pills = DiscKind::ALL.into_iter().map(|dk| {
            let on = cur_kind == dk;
            small_pill(
                match dk {
                    DiscKind::All => "lib-al-k-all",
                    DiscKind::Albums => "lib-al-k-alb",
                    DiscKind::Singles => "lib-al-k-sng",
                    DiscKind::Compilations => "lib-al-k-cmp",
                },
                dk.name().get(lang),
                on,
                match dk {
                    DiscKind::All => |s| s.library.album_kind = DiscKind::All,
                    DiscKind::Albums => |s| s.library.album_kind = DiscKind::Albums,
                    DiscKind::Singles => |s| s.library.album_kind = DiscKind::Singles,
                    DiscKind::Compilations => |s| s.library.album_kind = DiscKind::Compilations,
                },
            )
        });
        Some(kit::wheel_to_page(row().key("lib-al-kinds").w(full_w).ml(-pad).px(pad).gap(8.0).py(2.0).scroll_x().children(pills)))
    } else {
        None
    };

    let mobile_liked = mobile && tab == LibTab::Tracks;
    let mut body = col().gap(if mobile_liked {
        14.0
    } else if mobile {
        12.0
    } else {
        20.0
    });
    if !mobile {
        let neutral = if th::light() { th::rgb(0xcfd4e2) } else { th::rgb(0xffffff) };
        let (amb_tint, amb_soft) = match tab {
            LibTab::Tracks => (th::rgb(0xd8556a), None),
            _ => (neutral, current_soft_cover(s)),
        };
        body = body.child(page_ambient_wash(w, format!("lib-sub-amb-{tab:?}"), amb_tint, amb_soft, if tab == LibTab::Tracks { 340.0 } else { 280.0 }));
    }
    if tab == LibTab::Tracks || mobile {
        body = body.child(kit::rise(head, 0));
    }
    if !mobile_liked {
        body = body.child(kit::rise(bar, 1));
    }
    if let Some(chips) = chips {
        body = body.child(kit::rise(chips, if mobile_liked { 1 } else { 2 }));
    }
    if mobile_liked && q.is_empty() && s.library.track_filter.is_empty() && liked_slice.is_some() {
        let wave_cap = match lang {
            Lang::Ru => "Моя волна по плейлисту",
            Lang::En => "My Wave by playlist",
        };
        body = body.child(kit::wave_banner_mobile(s, "lib-m-wave-banner", wave_cap, S::Liked.get(lang), Station::Collection, [6.0, 0.56, 0.50]));
    }

    if tab == LibTab::Albums
        && q.is_empty()
        && let Some(presaves) = s.library.presaves.get().filter(|v| !v.is_empty())
    {
        let p_card = if mobile { 132.0 } else { fit(w, 168.0, CARD_GAP, 7).1 };
        let row_key = "lib-sub-presaves".to_owned();
        let vis = hscroll_range(&row_key, presaves.len(), p_card, w);
        let arrows = row_arrows(s, &row_key, presaves.len(), p_card, w);
        let cards: Vec<El> = presaves.iter().enumerate().map(|(i, a)| album_card_lazy(s, a, p_card, vis.contains(&i))).collect();
        body = body.child(
            col()
                .key("lib-sub-presaves-sec")
                .w_full()
                .gap(if mobile { 8.0 } else { 12.0 })
                .transition(Transition::none())
                .child(kit::heading("lib-sub-presaves-h", S::Presaves.get(lang), arrows))
                .child(hscroll(s, row_key, p_card, cards)),
        );
    }

    if tab == LibTab::Artists
        && q.is_empty()
        && let Some(top) = s.library.top_artists.get().filter(|v| !v.is_empty())
    {
        let ar_card = if mobile { 108.0 } else { fit(w, 144.0, CARD_GAP, 8).1 };
        let row_key = "lib-sub-top-ar".to_owned();
        let vis = hscroll_range(&row_key, top.len(), ar_card, w);
        let arrows = row_arrows(s, &row_key, top.len(), ar_card, w);
        let cards: Vec<El> = top.iter().enumerate().map(|(i, ta)| top_artist_card(s, ta, ar_card, vis.contains(&i))).collect();
        let top_title = if lang == Lang::Ru { "Топ за месяц" } else { "Top this month" };
        body = body.child(
            col()
                .key("lib-sub-top")
                .w_full()
                .gap(if mobile { 8.0 } else { 12.0 })
                .transition(Transition::none())
                .child(if mobile { label(top_title, th::LABEL, th::text3()) } else { kit::heading("lib-sub-top-h", top_title, arrows) })
                .child(hscroll(s, row_key, ar_card, cards)),
        );
    }

    let (cols, card) = fit(w, 148.0, GRID_GAP, 7);
    let nothing = |art: Ill| kit::empty(&p, art, S::Nothing.get(lang));
    let content = match tab {
        LibTab::Tracks => match &s.library.tracks {
            Load::Ready(v) if v.is_empty() => nothing(Ill::Shelf),
            Load::Ready(v) => {
                let sort = s.library.sort;
                let flt = s.library.track_filter.clone();
                let n = if q.is_empty() && flt.is_empty() && sort == TrackSort::Original {
                    v.len()
                } else {
                    let key = (q, flt.clone(), sort, v.as_ptr() as usize, v.len());
                    let mut shown = s.library.shown.borrow_mut();
                    let mut cached_key = s.library.shown_key.borrow_mut();
                    if *cached_key != key {
                        let mut matched = pick(v.len(), &|i| kit::track_fields(&v[i]));
                        if !flt.is_empty() {
                            matched.retain(|&i| track_matches_filter(&v[i], &flt));
                        }
                        sort.sort_indices(v, &mut matched);
                        *shown = matched;
                        *cached_key = key;
                    }
                    shown.len()
                };
                if n == 0 { nothing(Ill::Lens) } else { track_list_with_header("lib-rows", n, ListSrc::Liked, Some(lang), false) }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Playlists => match active_playlists {
            Load::Ready(v) if v.is_empty() => {
                if mobile && s.library.playlist_tab == PlaylistTab::Own && q.is_empty() {
                    col().w_full().gap(14.0).items_center().child(nothing(Ill::Shelf)).child(mobile_new_playlist_row(s))
                } else {
                    nothing(Ill::Shelf)
                }
            }
            Load::Ready(v) => {
                let pl_tab = s.library.playlist_tab;
                let sort = s.library.playlist_sort;
                let shown = cached_grid_indices((LibTab::Playlists, pl_tab, v.as_ptr() as usize, v.len(), q, sort as u8, 0), || {
                    let mut idx = pick(v.len(), &|i| vec![v[i].title.clone()]);
                    sort.sort_indices(v, &mut idx);
                    idx
                });
                if shown.is_empty() {
                    nothing(Ill::Lens)
                } else if mobile {
                    let n = shown.len();
                    let key = "lib-pl-m-rows";
                    col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .motion(rune::Spring::NONE)
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            66.0,
                            move |_s: &State, i: usize| Cow::Owned(format!("m-pl-k-{i}")),
                            move |s: &State, i: usize| {
                                let load = true;
                                let src = match pl_tab {
                                    PlaylistTab::Own => &s.library.playlists,
                                    PlaylistTab::Liked => &s.library.liked_playlists,
                                };
                                match shown.get(i).and_then(|&idx| src.get().and_then(|v| v.get(idx))) {
                                    Some(pl) => mobile_playlist_row(s, pl, i, load),
                                    None => el().h(66.0),
                                }
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range))
                } else {
                    let row_h = card_row_h(card, false);
                    virtual_grid("lib-pl-grid", shown.len(), cols, row_h, move |s, i, load| {
                        let src = match pl_tab {
                            PlaylistTab::Own => &s.library.playlists,
                            PlaylistTab::Liked => &s.library.liked_playlists,
                        };
                        shown.get(i).and_then(|&idx| src.get().and_then(|v| v.get(idx))).map_or_else(el, |pl| playlist_card_lazy(s, pl, card, load))
                    })
                }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Albums => match &s.library.albums {
            Load::Ready(v) if v.is_empty() => nothing(Ill::Shelf),
            Load::Ready(v) => {
                let kind = s.library.album_kind;
                let sort = s.library.album_sort;
                let shown = cached_grid_indices((LibTab::Albums, PlaylistTab::Own, v.as_ptr() as usize, v.len(), q, sort as u8, kind as u8), || {
                    let mut idx: Vec<usize> = pick(v.len(), &|i| vec![v[i].title.clone(), v[i].artists_line()]).into_iter().filter(|&i| kind.holds(v[i].kind.as_deref())).collect();
                    sort.sort_indices(v, &mut idx);
                    idx
                });
                if shown.is_empty() {
                    nothing(Ill::Lens)
                } else if mobile {
                    let m_card = ((cw - GRID_GAP) * 0.5).floor().max(130.0);
                    let m_row_h = m_card + 60.0;
                    virtual_grid("lib-al-m-grid", shown.len(), 2, m_row_h, move |s, i, load| {
                        shown.get(i).and_then(|&idx| s.library.albums.get().and_then(|v| v.get(idx))).map_or_else(el, |a| mobile_album_tile(s, a, m_card, load))
                    })
                } else {
                    let row_h = card_row_h(card, false);
                    virtual_grid("lib-al-grid", shown.len(), cols, row_h, move |s, i, load| {
                        shown.get(i).and_then(|&idx| s.library.albums.get().and_then(|v| v.get(idx))).map_or_else(el, |a| album_card_lazy(s, a, card, load))
                    })
                }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Artists => match &s.library.artists {
            Load::Ready(v) if v.is_empty() => nothing(Ill::Shelf),
            Load::Ready(v) => {
                let sort = s.library.artist_sort;
                let shown = cached_grid_indices((LibTab::Artists, PlaylistTab::Own, v.as_ptr() as usize, v.len(), q, sort as u8, 0), || {
                    let mut idx = pick(v.len(), &|i| vec![v[i].name.clone()]);
                    sort.sort_indices(v, &mut idx);
                    idx
                });
                if shown.is_empty() {
                    nothing(Ill::Lens)
                } else if mobile {
                    let n = shown.len();
                    let key = "lib-ar-m-rows";
                    let header = format!("{} · {n}", if lang == Lang::Ru { "Все исполнители" } else { "All artists" });
                    let rows_el = col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .motion(rune::Spring::NONE)
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            68.0,
                            move |_s: &State, i: usize| Cow::Owned(format!("m-ar-k-{i}")),
                            move |s: &State, i: usize| {
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                match shown.get(i).and_then(|&idx| s.library.artists.get().and_then(|v| v.get(idx))) {
                                    Some(a) => mobile_artist_row(s, a, i, load),
                                    None => el().h(68.0),
                                }
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range));
                    col().w_full().gap(8.0).child(label(header, th::LABEL, th::text3())).child(rows_el)
                } else {
                    let row_h = card_row_h(card, true);
                    virtual_grid("lib-ar-grid", shown.len(), cols, row_h, move |s, i, load| {
                        shown.get(i).and_then(|&idx| s.library.artists.get().and_then(|v| v.get(idx))).map_or_else(el, |a| artist_card_lazy(s, a, card, load))
                    })
                }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Overview | LibTab::Downloads | LibTab::Dislikes => el(),
    };
    if mobile_liked { kit::scroll_page_bleed_top(tab.scroll_key(), body.child(content)) } else { kit::scroll_page_live(tab.scroll_key(), body.child(content)) }
}
