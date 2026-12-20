//! Collection hub bento overview: liked preview, top artists, playlists, albums, and quick nav.

use rune::{Align, Cursor, El, TextStyle, col, el, icon, row};
use ym_api::Artist;
use ym_api::{TopArtist, Track};

use super::filters::format_listen_hours;
use super::liked_playlist_cover;
use crate::app::{DownloadState, LibTab, Load, Page, PlaylistTab, State, Station};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::design as ds;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, ListSrc, label};
use crate::ui::pages::shared::{CARD_GAP, GRID_GAP, album_card_lazy, artist_card_lazy, column, fit, hscroll, hscroll_range, playlist_card_lazy, row_arrows};

const COMPACT_ROW_H: f32 = 52.0;
const COMPACT_COVER: f32 = 40.0;

fn section_chevron(s: &State, key: &'static str) -> El {
    let hovered = !kit::under() && s.lib_head_hover == Some(key);
    icon(&icons::CHEVRON_RIGHT, 17.0)
        .key(format!("{key}-chv"))
        .color(if hovered { th::text() } else { th::text3() })
        .mt(1.0)
        .offset(if hovered { 5.0 } else { 0.0 }, 0.0)
        .animated_changes()
        .motion(rune::Spring::new(0.20, 0.0))
}

fn section_link(s: &State, key: &'static str, title: &str, target: LibTab, extra_right: Option<El>) -> El {
    let btn = row()
        .key(key)
        .role("button")
        .label(title)
        .gap(6.0)
        .px(10.0)
        .py(6.0)
        .ml(-10.0)
        .items_center()
        .radius(12.0)
        .cursor(Cursor::Pointer)
        .on_hover_change(move |s: &mut State, over: bool, _tx: &mut rune::Tx| {
            if over {
                s.lib_head_hover = Some(key);
            } else if s.lib_head_hover == Some(key) {
                s.lib_head_hover = None;
            }
        })
        .on_press(move |s: &mut State| {
            s.lib_head_hover = None;
            s.load_library_tab(target);
        })
        .child(label(title.to_owned(), th::SECTION, th::text()))
        .child(section_chevron(s, key))
        .glow_press(12.0);
    let mut r = row().w_full().h(36.0).items_center().gap(12.0).child(btn).child(el().grow(1.0));
    if let Some(right) = extra_right {
        r = r.child(right);
    }
    r
}

pub(super) fn small_pill(key: &'static str, text: &str, on: bool, on_press: fn(&mut State)) -> El {
    let mut b = row().key(key).role("tab").label(text).checked(on).h(34.0).px(14.0).radius(17.0).center().cursor(Cursor::Pointer).glow_press(17.0).on_press(on_press).child(label(
        text.to_owned(),
        th::BODY_M,
        if on { th::text() } else { th::text2() },
    ));
    b = if on { b.fill(th::veil(if th::light() { 0.11 } else { 0.15 })) } else { b.fill(rune::Color::TRANSPARENT).hov(th::glass_hover()) };
    b
}

/// Compact 52pt track row used in the 2-column × 4-row Collection previews (Liked & Downloads).
fn compact_track_row(s: &State, t: &Track, src: ListSrc, key_prefix: &str, idx: usize) -> El {
    let lang = s.lang;
    let playing = s.current().is_some_and(|c| c.id == t.id);
    let ink = if playing { s.pal().accent } else { th::text() };
    let liked = s.is_liked(&t.id);
    let dl_done = matches!(s.downloads.get(&t.id), Some(DownloadState::Done));
    let id = t.id.clone();
    let t_like = t.clone();
    let title_style = TextStyle::new(14.5, 520.0).family(th::SANS).lh(19.0);
    let artist_style = TextStyle::new(12.5, 420.0).family(th::SANS).lh(16.0);

    let play_ic = if playing && s.player.playing { &icons::PAUSE } else { &icons::PLAY };
    let cov_r = ds::cover_r_sm();
    let cover = el().w(COMPACT_COVER).h(COMPACT_COVER).radius(cov_r).continuous_corners().child(kit::cover_sm(s, t.cover_template(), COMPACT_COVER, cov_r)).child(
        row()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(cov_r)
            .continuous_corners()
            .center()
            .fill(th::rgba(0x000000, 0.45))
            .gop(if playing { 0.85 } else { 0.0 }, 1.0)
            .child(icon(play_ic, 16.0).color(th::rgb(0xffffff))),
    );

    let mut title_row = row().w_full().min_w(0.0).gap(5.0).items_center().child(label(t.full_title(), title_style, ink).truncate().min_w(0.0));
    if t.is_explicit() {
        title_row = title_row.child(kit::explicit_badge(s));
    }
    let meta = col().grow(1.0).min_w(0.0).gap(1.0).justify_center().child(title_row).child(label(t.artists_line(), artist_style, th::text2()).truncate().min_w(0.0));

    let dl_mark = dl_done.then(|| row().w(24.0).h(24.0).center().child(icon(&icons::DOWNLOAD, 14.0).color(th::rgb(0x4bd27e))));

    let heart_col = if liked { th::like_red() } else { th::text3() };
    let heart = row()
        .key(format!("{key_prefix}-heart-{idx}-{}", t.id))
        .role("button")
        .label(if liked { S::Unlike.get(lang) } else { S::Like.get(lang) })
        .w(30.0)
        .h(30.0)
        .radius(15.0)
        .center()
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .glow_press(15.0)
        .on_press(move |s: &mut State| s.toggle_like(&t_like))
        .child(icon(if liked { &icons::HEART_FILL } else { &icons::HEART }, 15.0).color(heart_col));

    let mobile = kit::is_mobile();
    let t_menu = t.clone();
    let t_ctx = t.clone();
    let more_key = format!("{key_prefix}-more-{idx}-{}", t.id);
    let more_anchor = more_key.clone();
    let tail = (!mobile).then(|| {
        let dur_el = label(crate::player::fmt_time(t.duration_ms.unwrap_or(0)), th::TIME, th::text3()).gop(1.0, 0.0);
        let more_btn = kit::ibtn_gop(more_key, &icons::MORE, 16.0, 28.0, th::text2(), S::More.get(lang))
            .on_press(move |s: &mut State| s.open_track_menu(t_menu.clone(), None, rune::PopupAnchor::Key(more_anchor.clone())));
        el().w(40.0)
            .h(28.0)
            .child(row().absolute(0.0, 0.0).w(40.0).h(28.0).justify_end().items_center().child(dur_el))
            .child(row().absolute(0.0, 0.0).w(40.0).h(28.0).justify_end().items_center().child(more_btn))
    });

    row()
        .key(format!("{key_prefix}-row-{idx}-{}", t.id))
        .role("button")
        .label(t.full_title())
        .w_full()
        .h(COMPACT_ROW_H)
        .px(8.0)
        .gap(10.0)
        .radius(ds::row_r())
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .hov_group()
        .fill(if playing { th::veil(0.07) } else { rune::Color::TRANSPARENT })
        .hov(th::veil(0.06))
        .press(th::veil(0.10))
        .on_press(move |s: &mut State| s.play_from_list(src, &id))
        .on_secondary_press(move |s: &mut State, press, _tx: &mut rune::Tx| s.open_track_menu(t_ctx.clone(), None, press.into()))
        .child(cover)
        .child(meta)
        .children(dl_mark)
        .child(heart)
        .children(tail)
}

fn compact_track_grid(s: &State, tracks: &[Track], src: ListSrc, key_prefix: &str, cw: f32) -> El {
    let take_n = tracks.len().min(8);
    if cw < 660.0 || take_n <= 4 {
        let mut c = col().key(format!("{key_prefix}-grid")).w_full().gap(2.0);
        for (i, t) in tracks.iter().take(take_n).enumerate() {
            c = c.child(compact_track_row(s, t, src, key_prefix, i));
        }
        return c;
    }
    let mut left = col().grow(1.0).min_w(0.0).gap(2.0);
    let mut right = col().grow(1.0).min_w(0.0).gap(2.0);
    for (i, t) in tracks.iter().take(4).enumerate() {
        left = left.child(compact_track_row(s, t, src, key_prefix, i));
    }
    for (i, t) in tracks.iter().skip(4).take(4).enumerate() {
        right = right.child(compact_track_row(s, t, src, key_prefix, i + 4));
    }
    row().key(format!("{key_prefix}-grid")).w_full().gap(24.0).child(left).child(right)
}

/// Top listened artist card: clean circular portrait with floating rank pill pinned to the
/// bottom edge of the portrait, plus tight centered name and listening hours.
pub(super) fn top_artist_card(s: &State, ta: &TopArtist, size: f32, load: bool) -> El {
    let lang = s.lang;
    let id = ta.artist.id.clone();
    let light = th::light();
    let r = size * 0.5;
    let pic = if load { kit::cover(s, ta.artist.cover_template(), size, r) } else { kit::cover_placeholder(size, r) };

    let trend = if ta.position == 1 {
        icon(&icons::SHELF_CHART, 11.0).color(th::rgb(0xffdc4e))
    } else {
        match ta.progress.as_str() {
            "up" => icon(&icons::TREND_UP, 8.5).color(th::rgb(0x36c770)),
            "down" => icon(&icons::TREND_DOWN, 8.5).color(th::rgb(0xf05252)),
            _ => label("·", th::TIME, th::rgba(0xffffff, 0.55)),
        }
    };
    let rank_pill = row()
        .h(22.0)
        .px(8.0)
        .gap(4.0)
        .radius(11.0)
        .center()
        .fill(th::rgba(0x0b0c10, 0.84))
        .border(1.0, th::rgba(0xffffff, 0.16))
        .child(label(format!("#{}", ta.position), TextStyle::new(10.5, 700.0).family(th::SANS).lh(12.0), th::rgb(0xffffff)))
        .child(trend);

    let art = el()
        .w(size)
        .h(size)
        .radius(r)
        .child(pic)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(th::rgba(0x000000, 0.18)).gop(0.0, 1.0))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).border(1.0, if light { th::rgba(0x000000, 0.09) } else { th::rgba(0xffffff, 0.11) }))
        .child(row().pin(Some(0.0), None, Some(0.0), Some(6.0)).justify_center().child(rank_pill));

    let hours = format_listen_hours(ta.seconds, lang);
    col()
        .key(format!("top-ar-{}", ta.artist.id))
        .role("button")
        .label(ta.artist.name.as_str())
        .w(size)
        .gap(9.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .hov_group()
        .on_press(move |s: &mut State| s.go(Page::Artist(id.clone())))
        .child(art)
        .child(
            col()
                .w(size)
                .gap(1.0)
                .items_center()
                .child(label(ta.artist.name.clone(), TextStyle::new(13.5, 600.0).family(th::SANS).lh(17.5), th::text()).truncate().max_w(size).align(Align::Center))
                .child(label(hours, th::TIME, th::text3()).truncate().max_w(size).align(Align::Center)),
        )
        .glow_press(r)
}

pub(super) fn new_playlist_card(lang: Lang, size: f32) -> El {
    let title = S::NewPlaylist.get(lang);
    let r = ds::cover_r_card();
    ds::block_surface(col().key("lib-new-pl-card").role("button").label(title).w(size).h(size).padding(14.0).gap(10.0).center(), r)
        .hov(th::glass_hover())
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut State| s.ask_new_playlist(None))
        .child(el().w(42.0).h(42.0).radius(21.0).center().fill(th::glass_fill()).child(icon(&icons::PLUS, 20.0).color(th::text())))
        .child(label(title.to_owned(), TextStyle::new(13.0, 580.0).family(th::SANS).lh(17.0), th::text2()).align(Align::Center).max_lines(2).max_w(size - 22.0))
        .glow_press(r)
}

fn bento_nav_pill(key: &'static str, title: &str, count: Option<usize>, target: LibTab) -> El {
    let mut inner = row()
        .key(key)
        .role("button")
        .label(title)
        .h(36.0)
        .px(14.0)
        .gap(6.0)
        .radius(18.0)
        .items_center()
        .fill(th::glass_fill())
        .hov(th::glass_hover())
        .cursor(Cursor::Pointer)
        .glow_press(18.0)
        .on_press(move |s: &mut State| s.load_library_tab(target))
        .child(label(title.to_owned(), TextStyle::new(13.0, 560.0).family(th::SANS).lh(16.0), th::text()));
    if let Some(n) = count.filter(|&n| n > 0) {
        inner = inner.child(label(n.to_string(), TextStyle::new(11.5, 520.0).family(th::SANS).lh(14.0), th::text3()));
    }
    inner
}

/// Computes an averaged HSL wave tint from the covers of the user's Liked tracks
/// (circular mean for hue, arithmetic mean for saturation/lightness).
pub(super) fn collection_wave_hsl(s: &State) -> [f32; 3] {
    let mut sin_sum = 0.0f32;
    let mut cos_sum = 0.0f32;
    let mut sat_sum = 0.0f32;
    let mut lit_sum = 0.0f32;
    let mut count = 0u32;
    if let Some(tracks) = s.library.tracks.get() {
        for track in tracks.iter().take(20) {
            let Some(tpl) = track.cover_template() else { continue };
            let pal = State::cover_key_px(Some(tpl), crate::art::COVER_SM)
                .and_then(|k| s.art.palette(&k))
                .or_else(|| State::cover_key_px(Some(tpl), crate::art::COVER_CARD).and_then(|k| s.art.palette(&k)));
            if let Some(p) = pal
                && p.wave[1] > 0.10
            {
                let rad = p.wave[0].to_radians();
                sin_sum += rad.sin() * p.wave[1];
                cos_sum += rad.cos() * p.wave[1];
                sat_sum += p.wave[1];
                lit_sum += p.wave[2];
                count += 1;
            }
        }
    }
    if count > 0 {
        let hue = sin_sum.atan2(cos_sum).to_degrees().rem_euclid(360.0);
        let sat = (sat_sum / count as f32).clamp(0.55, 0.90);
        let lit = (lit_sum / count as f32).clamp(0.46, 0.62);
        return [hue, sat, lit];
    }
    if s.palette.wave[1] > 0.14 { [s.palette.wave[0], s.palette.wave[1].clamp(0.55, 0.90), s.palette.wave[2].clamp(0.46, 0.62)] } else { [145.0, 0.78, 0.52] }
}

pub(super) fn overview(s: &State, w: f32) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let cw = column(w);
    let card = if mobile { ((cw - CARD_GAP) / 2.28).clamp(132.0, 166.0).floor() } else { fit(w, 152.0, GRID_GAP, 7).1.min(188.0) };
    let ar_card = card.min(if mobile { 126.0 } else { 154.0 });
    let mut body = col().gap(if mobile { 24.0 } else { 28.0 }).mt(if mobile { 6.0 } else { 0.0 });

    // ---- 1. Collection header, liked preview, and category pills ----
    let liked_count = s.library.tracks.get().map(Vec::len);

    let top_hero = if mobile {
        let wave_banner =
            kit::wave_banner_h(s, "lib-ov-wave-banner", S::WaveByCollection.get(lang), S::Collection.get(lang), Station::Collection, collection_wave_hsl(s), 64.0, true);
        let liked_head = row()
            .key("lib-ov-liked-h")
            .role("button")
            .label(S::Liked.get(lang))
            .w_full()
            .py(6.0)
            .gap(12.0)
            .items_center()
            .radius(14.0)
            .cursor(Cursor::Pointer)
            .hov(th::veil(0.05))
            .glow_press(14.0)
            .on_press(|s: &mut State| s.load_library_tab(LibTab::Tracks))
            .child(liked_playlist_cover(s, "lib-ov-pic", 50.0, 12.0))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .child(label(S::Liked.get(lang).to_owned(), TextStyle::new(20.0, 760.0).family(th::SANS).tracking(-0.4).lh(24.0), th::text()).truncate())
                    .children(liked_count.map(|n| label(lang.tracks(n), th::SMALL, th::text3()))),
            )
            .child(icon(&icons::CHEVRON_RIGHT, 20.0).color(th::text3()));
        col().w_full().gap(14.0).child(wave_banner.mt(4.0).mb(2.0)).child(liked_head)
    } else {
        let liked_title = row()
            .gap(6.0)
            .items_center()
            .child(label(S::Liked.get(lang).to_owned(), TextStyle::new(25.0, 780.0).family(th::SANS).tracking(-0.5).lh(30.0), th::text()).truncate())
            .child(icon(&icons::CHEVRON_RIGHT, 20.0).color(th::text3()).mt(2.0));
        row()
            .key("lib-ov-liked-h")
            .role("button")
            .label(S::Liked.get(lang))
            .w_full()
            .py(4.0)
            .gap(16.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut State| s.load_library_tab(LibTab::Tracks))
            .child(liked_playlist_cover(s, "lib-ov-pic", 56.0, 12.0))
            .child(col().grow(1.0).min_w(0.0).gap(3.0).child(liked_title).children(liked_count.map(|n| label(lang.tracks(n), th::SMALL, th::text3()))))
    };

    let dl_total = s.download_order.iter().filter(|id| matches!(s.downloads.get(*id), Some(DownloadState::Done)) && s.downloaded_tracks.contains_key(*id)).count();
    let dl_active = s.download_activity.map_or(0, |a| a.active);
    let pl_count = s.library.playlists.get().map(Vec::len);
    let al_count = s.library.albums.get().map(Vec::len);
    let ar_count = s.library.artists.get().map(Vec::len);
    let quick_nav = if mobile {
        let pad = kit::page_pad();
        let mut dl_mgr_pill = row()
            .key("lib-pill-dl-mgr")
            .role("button")
            .label(S::DownloadManager.get(lang))
            .h(36.0)
            .px(14.0)
            .gap(6.0)
            .radius(18.0)
            .items_center()
            .fill(if dl_active > 0 { th::rgb(0x3dd27f).alpha(0.16) } else { th::glass_fill() })
            .hov(th::glass_hover())
            .cursor(Cursor::Pointer)
            .glow_press(18.0)
            .on_press(|s: &mut State| s.open_downloads_manager())
            .child(if dl_active > 0 { kit::spin(icon(&icons::SPINNER, 13.5).color(th::rgb(0x3dd27f))) } else { icon(&icons::DOWNLOAD, 14.0).color(th::rgb(0x3dd27f)) })
            .child(label(S::DownloadManager.get(lang).to_owned(), TextStyle::new(13.0, 560.0).family(th::SANS).lh(16.0), th::text()));
        if dl_active > 0 {
            dl_mgr_pill = dl_mgr_pill.child(label(dl_active.to_string(), TextStyle::new(11.5, 600.0).family(th::SANS).lh(14.0), th::rgb(0x3dd27f)));
        } else if dl_total > 0 {
            dl_mgr_pill = dl_mgr_pill.child(label(dl_total.to_string(), TextStyle::new(11.5, 520.0).family(th::SANS).lh(14.0), th::text3()));
        }
        let quick_row = row()
            .key("lib-bento-pills")
            .gap(8.0)
            .py(2.0)
            .scroll_x()
            .w(s.win_w.get().max(320.0))
            .ml(-pad)
            .px(pad)
            .child(dl_mgr_pill)
            .child(bento_nav_pill("lib-pill-pl", S::Playlists.get(lang), pl_count, LibTab::Playlists))
            .child(bento_nav_pill("lib-pill-al", S::Albums.get(lang), al_count, LibTab::Albums))
            .child(bento_nav_pill("lib-pill-ar", S::Artists.get(lang), ar_count, LibTab::Artists))
            .child(bento_nav_pill("lib-pill-dl", S::DownloadedTracks.get(lang), (dl_total > 0).then_some(dl_total), LibTab::Downloads))
            .child(bento_nav_pill("lib-pill-dis", S::MyDislikes.get(lang), None, LibTab::Dislikes));
        kit::wheel_to_page(quick_row)
    } else {
        let mut tiles = row()
            .key("lib-bento-tiles")
            .w_full()
            .gap(8.0)
            .flex_wrap()
            .child(bento_nav_pill("lib-pill-pl", S::Playlists.get(lang), pl_count, LibTab::Playlists))
            .child(bento_nav_pill("lib-pill-al", S::Albums.get(lang), al_count, LibTab::Albums))
            .child(bento_nav_pill("lib-pill-ar", S::Artists.get(lang), ar_count, LibTab::Artists));
        if dl_total > 0 {
            tiles = tiles.child(bento_nav_pill("lib-pill-dl", S::DownloadedTracks.get(lang), Some(dl_total), LibTab::Downloads));
        }
        tiles.child(bento_nav_pill("lib-pill-dis", S::MyDislikes.get(lang), None, LibTab::Dislikes))
    };

    let mut liked_sec = col().key("lib-ov-liked").w_full().gap(14.0).child(top_hero);
    match &s.library.tracks {
        Load::Ready(v) if !v.is_empty() => {
            let preview_slice = if mobile { &v[..v.len().min(4)] } else { v.as_slice() };
            let grid = compact_track_grid(s, preview_slice, ListSrc::Liked, "ov-liked", cw);
            liked_sec = liked_sec.child(grid);
        }
        Load::Loading => {
            liked_sec = liked_sec.child(kit::track_bones("ov-liked-bones", 4, true));
        }
        _ => {}
    }
    liked_sec = liked_sec.child(quick_nav);
    body = body.child(kit::rise(liked_sec, 0));

    // ---- 2. Favorite artists (monthly top with rank badge, extended with liked artists so the row stays full) -
    let top = s.library.top_artists.get().filter(|v| !v.is_empty());
    let liked_ar = s.library.artists.get().filter(|v| !v.is_empty());
    if let Some(list) = top {
        let extra: Vec<&Artist> = liked_ar.map(|all| all.iter().filter(|a| !list.iter().any(|ta| ta.artist.id == a.id)).take(16).collect()).unwrap_or_default();
        let total = list.len() + extra.len();
        let row_key = "lib-ov-top-ar".to_owned();
        let vis = hscroll_range(&row_key, total, ar_card, w);
        let arrows = row_arrows(s, &row_key, total, ar_card, w);
        let mut cards: Vec<El> = list.iter().enumerate().map(|(i, ta)| top_artist_card(s, ta, ar_card, vis.contains(&i))).collect();
        for (j, a) in extra.into_iter().enumerate() {
            cards.push(artist_card_lazy(s, a, ar_card, vis.contains(&(list.len() + j))));
        }
        body = body.child(kit::rise(
            col()
                .key("lib-ov-artists")
                .w_full()
                .gap(10.0)
                .child(section_link(s, "lib-ov-artists-h", S::FavoriteArtists.get(lang), LibTab::Artists, arrows))
                .child(hscroll(s, row_key, ar_card, cards)),
            1,
        ));
    } else if let Some(list) = liked_ar {
        let row_key = "lib-ov-liked-ar".to_owned();
        let vis = hscroll_range(&row_key, list.len(), ar_card, w);
        let arrows = row_arrows(s, &row_key, list.len(), ar_card, w);
        let cards: Vec<El> = list.iter().enumerate().map(|(i, a)| artist_card_lazy(s, a, ar_card, vis.contains(&i))).collect();
        body = body.child(kit::rise(
            col()
                .key("lib-ov-artists")
                .w_full()
                .gap(10.0)
                .child(section_link(s, "lib-ov-artists-h", S::FavoriteArtists.get(lang), LibTab::Artists, arrows))
                .child(hscroll(s, row_key, ar_card, cards)),
            1,
        ));
    } else if s.library.top_artists.is_loading() || s.library.artists.is_loading() {
        let mut bones = row().w_full().gap(CARD_GAP);
        for i in 0..5 {
            bones = bones.child(
                col()
                    .key(format!("ov-ar-bone-{i}"))
                    .w(ar_card)
                    .gap(8.0)
                    .items_center()
                    .transition(kit::skeleton_transition())
                    .child(kit::bone_box(ar_card, ar_card, ar_card * 0.5))
                    .child(kit::bone_box(ar_card * 0.55, 10.0, 5.0)),
            );
        }
        body =
            body.child(col().key("lib-ov-artists").w_full().gap(10.0).child(section_link(s, "lib-ov-artists-h", S::FavoriteArtists.get(lang), LibTab::Artists, None)).child(bones));
    }

    // ---- 3. My playlists (Created by you / You liked) ------------------------------------------
    let pl_tab = s.library.playlist_tab;
    let pl_pills = row()
        .key("lib-ov-pl-tabs")
        .gap(8.0)
        .items_center()
        .child(small_pill("lib-pl-own", S::PlaylistsCreated.get(lang), pl_tab == PlaylistTab::Own, |s| {
            s.library.playlist_tab = PlaylistTab::Own;
        }))
        .child(small_pill("lib-pl-liked", S::PlaylistsLiked.get(lang), pl_tab == PlaylistTab::Liked, |s| {
            s.library.playlist_tab = PlaylistTab::Liked;
        }));
    let pl_list = match pl_tab {
        PlaylistTab::Own => s.library.playlists.get().map(Vec::as_slice).unwrap_or(&[]),
        PlaylistTab::Liked => s.library.liked_playlists.get().map(Vec::as_slice).unwrap_or(&[]),
    };
    let pl_row_key = match pl_tab {
        PlaylistTab::Own => "lib-ov-pl-own".to_owned(),
        PlaylistTab::Liked => "lib-ov-pl-liked".to_owned(),
    };
    let extra_new = usize::from(pl_tab == PlaylistTab::Own);
    let total_pl_cards = pl_list.len() + extra_new;
    let pl_vis = hscroll_range(&pl_row_key, total_pl_cards, card, w);
    let pl_arrows = row_arrows(s, &pl_row_key, total_pl_cards, card, w);
    let mut pl_cards: Vec<El> = Vec::with_capacity(total_pl_cards);
    if pl_tab == PlaylistTab::Own {
        pl_cards.push(new_playlist_card(lang, card));
    }
    for (i, pl) in pl_list.iter().enumerate() {
        pl_cards.push(playlist_card_lazy(s, pl, card, pl_vis.contains(&(i + extra_new))));
    }
    let pl_body = if pl_cards.is_empty() {
        row().h(72.0).items_center().child(label(S::Nothing.get(lang).to_owned(), th::BODY, th::text3()))
    } else {
        hscroll(s, pl_row_key, card, pl_cards)
    };
    body = body.child(kit::rise(
        col()
            .key("lib-ov-playlists")
            .w_full()
            .gap(10.0)
            .child(section_link(s, "lib-ov-pl-h", S::MyPlaylists.get(lang), LibTab::Playlists, pl_arrows))
            .child(pl_pills)
            .child(pl_body),
        2,
    ));

    // ---- 4. Favorite albums --------------------------------------------------------------------
    if let Some(albums) = s.library.albums.get().filter(|v| !v.is_empty()) {
        let row_key = "lib-ov-albums".to_owned();
        let vis = hscroll_range(&row_key, albums.len(), card, w);
        let arrows = row_arrows(s, &row_key, albums.len(), card, w);
        let cards: Vec<El> = albums.iter().enumerate().map(|(i, a)| album_card_lazy(s, a, card, vis.contains(&i))).collect();
        body = body.child(kit::rise(
            col()
                .key("lib-ov-al")
                .w_full()
                .gap(10.0)
                .child(section_link(s, "lib-ov-al-h", S::FavoriteAlbums.get(lang), LibTab::Albums, arrows))
                .child(hscroll(s, row_key, card, cards)),
            2,
        ));
    }

    // ---- 5. Downloaded tracks ------------------------------------------------------------------
    let dl_body = if dl_total > 0 {
        let dl_preview: Vec<Track> = s
            .download_order
            .iter()
            .filter(|id| matches!(s.downloads.get(*id), Some(DownloadState::Done)))
            .filter_map(|id| s.downloaded_tracks.get(id))
            .take(if mobile { 4 } else { 8 })
            .cloned()
            .collect();
        compact_track_grid(s, &dl_preview, ListSrc::Downloads, "ov-dl", cw)
    } else {
        let (empty_title, empty_sub) = if dl_active > 0 {
            if lang == Lang::Ru {
                (format!("Скачивается: {dl_active}"), "Нажмите, чтобы посмотреть прогресс")
            } else {
                (format!("Downloading: {dl_active}"), "Tap to view progress")
            }
        } else if lang == Lang::Ru {
            ("Нет скачанных треков".to_owned(), "Скачивайте треки и альбомы, чтобы слушать без интернета")
        } else {
            ("No downloaded tracks".to_owned(), "Download tracks and albums to listen offline")
        };
        let card_r = ds::row_r();
        ds::block_surface(
            row()
                .key("lib-ov-dl-empty")
                .role("button")
                .label(S::DownloadedTracks.get(lang))
                .w_full()
                .px(14.0)
                .py(12.0)
                .gap(12.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .glow_press(card_r)
                .on_press(|s: &mut State| s.load_library_tab(LibTab::Downloads)),
            card_r,
        )
        .child(row().w(40.0).h(40.0).radius(12.0).continuous_corners().center().fill(th::rgb(0x3dd27f).alpha(0.14)).child(if dl_active > 0 {
            kit::spin(icon(&icons::SPINNER, 18.0).color(th::rgb(0x3dd27f)))
        } else {
            icon(&icons::DOWNLOAD, 18.0).color(th::rgb(0x3dd27f))
        }))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(label(empty_title, ds::row_title(), th::text()).truncate())
                .child(label(empty_sub.to_owned(), ds::row_sub(), th::text2()).wrap().align(Align::Start)),
        )
        .child(icon(&icons::CHEVRON_RIGHT, 17.0).color(th::text3()))
    };
    body = body.child(kit::rise(
        col().key("lib-ov-downloads").w_full().gap(10.0).child(section_link(s, "lib-ov-dl-h", S::DownloadedTracks.get(lang), LibTab::Downloads, None)).child(dl_body),
        3,
    ));

    kit::scroll_page_live(LibTab::Overview.scroll_key(), body)
}
