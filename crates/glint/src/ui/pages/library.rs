//! Collection hub ("Коллекция") and sub-views matching Yandex Music: Liked tracks preview and
//! full view with genre/mood filters, top listened artists with hours and rank trend, own/liked
//! playlists, favorite albums, downloaded tracks, and dislikes.

use std::borrow::Cow;
use std::collections::HashMap;

use rune::{Align, Cursor, El, GrowthSpec, TextStyle, Transition, col, el, icon, row, text_input};
use rune_kit::SegmentedControl;
use ym_api::{Album, Artist, Playlist, TopArtist, Track};

use super::detail::{HEAD_COVER_R, HEAD_GAP, HEAD_SIDE, HEAD_SIDE_S, HEAD_STEP_BY};
use super::shared::{
    CARD_GAP, GRID_GAP, Preview, album_card_lazy, artist_card_lazy, card_row_h, column, facts_line, fit, hscroll, hscroll_range, playlist_card_lazy, record_visible_rows, row_arrows, track_list_with_header,
    virtual_grid, visible_row_window,
};
use crate::app::{AlbumSort, ArtistSort, DiscKind, DislikeTab, DownloadState, LibTab, Load, Page, PinnedItem, PlaylistSort, PlaylistTab, Popover, State, Station, TrackSort};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::shapes::Ill;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, ListSrc, label},
};

const COMPACT_ROW_H: f32 = 52.0;
const COMPACT_COVER: f32 = 40.0;

fn liked_playlist_cover(s: &State, key: &'static str, side: f32, radius: f32) -> El {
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

fn track_genre_bucket(track: &Track) -> Option<String> {
    let raw = track.albums.iter().find_map(|a| a.genre.as_deref()).filter(|g| !g.trim().is_empty())?;
    let b = crate::genre::bucket(raw);
    (!b.is_empty()).then_some(b)
}

fn track_matches_mood(track: &Track, mood: &str) -> bool {
    if let Some(p) = track.track_parameters {
        let energy = p.energy.unwrap_or(0.5);
        let bpm = p.bpm.unwrap_or(110.0);
        let hue = p.hue.unwrap_or(120.0);
        return match mood {
            "energetic" => energy >= 0.66 || bpm >= 126.0,
            "fun" => energy >= 0.50 && ((30.0..=150.0).contains(&hue) || bpm >= 112.0),
            "sad" => energy <= 0.48 && ((185.0..=295.0).contains(&hue) || bpm <= 98.0),
            "calm" => energy <= 0.42 || bpm <= 90.0,
            _ => true,
        };
    }
    let g = track.albums.iter().find_map(|a| a.genre.as_deref()).unwrap_or("").to_ascii_lowercase();
    match mood {
        "energetic" => matches!(g.as_str(), "dnb" | "dubstep" | "phonk" | "edmgenre" | "dance" | "punk" | "hardcore" | "metal" | "sport" | "techno" | "house"),
        "fun" => matches!(g.as_str(), "pop" | "ruspop" | "foreignpop" | "dance" | "disco" | "funk" | "kpop" | "hyperpop" | "eurodance"),
        "sad" => matches!(g.as_str(), "emo" | "indie" | "local-indie" | "postrock" | "blues" | "romances" | "bard" | "alternative"),
        "calm" => matches!(g.as_str(), "ambient" | "lofi" | "lounge" | "relax" | "classical" | "classicalmusic" | "jazz" | "newage" | "meditation"),
        _ => true,
    }
}

/// Evaluates whether `track` matches the selected Liked filter chip (`""`, `"mood:*"`, or `"genre:*"`).
pub(crate) fn track_matches_filter(track: &Track, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    if let Some(mood) = filter.strip_prefix("mood:") {
        return track_matches_mood(track, mood);
    }
    if let Some(genre) = filter.strip_prefix("genre:") {
        return track_genre_bucket(track).as_deref() == Some(genre);
    }
    true
}

fn liked_filter_chips(tracks: &[Track], lang: Lang) -> Vec<(String, String)> {
    let mut chips: Vec<(String, String)> = vec![(String::new(), S::KindAll.get(lang).to_owned())];
    if tracks.iter().any(|t| track_matches_mood(t, "energetic")) {
        chips.push(("mood:energetic".into(), S::WaveEnergetic.get(lang).to_owned()));
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    for track in tracks {
        if let Some(bucket) = track_genre_bucket(track) {
            *counts.entry(bucket).or_insert(0) += 1;
        }
    }
    let mut genres: Vec<(String, usize)> = counts.into_iter().collect();
    genres.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (g, _) in genres.iter().take(3) {
        chips.push((format!("genre:{g}"), crate::genre::name(g, lang)));
    }
    for (mood, key) in [("fun", S::WaveFun), ("sad", S::WaveSad), ("calm", S::WaveCalm)] {
        if tracks.iter().any(|t| track_matches_mood(t, mood)) {
            chips.push((format!("mood:{mood}"), key.get(lang).to_owned()));
        }
    }
    for (g, _) in genres.iter().skip(3).take(6) {
        chips.push((format!("genre:{g}"), crate::genre::name(g, lang)));
    }
    chips
}

fn filter_bar_with(
    s: &State,
    tracks: &[Track],
    bar_key: &'static str,
    prefix: &'static str,
    active: &str,
    on_pick: fn(&mut State, String),
) -> Option<El> {
    type ChipCache = ((usize, usize, Lang), Vec<(String, String)>);
    static CACHE: std::sync::Mutex<ChipCache> = std::sync::Mutex::new(((0, 0, Lang::Ru), Vec::new()));
    let key = (tracks.as_ptr() as usize, tracks.len(), s.lang);
    let chips = {
        let mut guard = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if guard.0 != key {
            guard.1 = liked_filter_chips(tracks, s.lang);
            guard.0 = key;
        }
        guard.1.clone()
    };
    if chips.len() <= 1 {
        return None;
    }
    let pills: Vec<El> = chips
        .into_iter()
        .map(|(id, text)| {
            let on = active == id;
            let key = if id.is_empty() { format!("{prefix}-all") } else { format!("{prefix}-{id}") };
            let click_id = id;
            let ph = if kit::is_mobile() { 34.0 } else { 36.0 };
            let mut pill = row()
                .key(key)
                .role("radio")
                .label(text.as_str())
                .checked(on)
                .h(ph)
                .px(if kit::is_mobile() { 15.0 } else { 16.0 })
                .radius(ph * 0.5)
                .center()
                .cursor(Cursor::Pointer)
                .glow_press(ph * 0.5)
                .on_press(move |s: &mut State| on_pick(s, click_id.clone()))
                .child(label(text, th::BODY_M, if on { th::text() } else { th::text().alpha(0.88) }));
            if on {
                pill = pill.fill(th::block_raised());
            } else {
                pill = pill.fill(th::glass_fill()).hov(th::glass_hover());
            }
            pill
        })
        .collect();
    let mut bar = row().key(bar_key).gap(8.0).py(2.0).scroll_x();
    if kit::is_mobile() {
        let pad = kit::page_pad();
        bar = bar.w(s.win_w.get().max(320.0)).ml(-pad).px(pad);
    } else {
        bar = bar.w_full().scroll_edge_fade(28.0);
    }
    Some(kit::wheel_to_page(bar.children(pills)))
}

fn filter_bar(s: &State, tracks: &[Track]) -> Option<El> {
    filter_bar_with(s, tracks, "lib-filters", "lib-flt", s.library.track_filter.as_str(), |s, id| {
        if !id.is_empty() && s.library.track_filter == id {
            s.library.track_filter.clear();
        } else {
            s.library.track_filter = id;
        }
        s.reset_scroll_key(LibTab::Tracks.scroll_key());
    })
}

pub(super) fn dl_filter_bar(s: &State, tracks: &[Track]) -> Option<El> {
    filter_bar_with(s, tracks, "dl-filters", "dl-flt", s.library.dl_track_filter.as_str(), |s, id| {
        if !id.is_empty() && s.library.dl_track_filter == id {
            s.library.dl_track_filter.clear();
        } else {
            s.library.dl_track_filter = id;
        }
        s.reset_scroll_key(LibTab::Downloads.scroll_key());
        s.reset_scroll_key("downloads");
    })
}

pub(super) fn format_listen_hours(seconds: u64, lang: Lang) -> String {
    let half_hours = (seconds as f64 / 1800.0).round() as u64;
    if half_hours == 0 {
        let mins = (seconds / 60).max(1);
        return match lang {
            Lang::Ru => format!("{mins} мин"),
            Lang::En => format!("{mins} min"),
        };
    }
    let whole = half_hours / 2;
    if half_hours % 2 == 1 {
        return match lang {
            Lang::Ru => format!("{whole},5 часа"),
            Lang::En => format!("{whole}.5 h"),
        };
    }
    match lang {
        Lang::Ru => {
            let word = match (whole % 10, whole % 100) {
                (1, n) if n != 11 => "час",
                (2..=4, n) if !(12..=14).contains(&n) => "часа",
                _ => "часов",
            };
            format!("{whole} {word}")
        }
        Lang::En => format!("{whole} h"),
    }
}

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

fn small_pill(key: &'static str, text: &str, on: bool, on_press: fn(&mut State)) -> El {
    let mut b = row()
        .key(key)
        .role("tab")
        .label(text)
        .checked(on)
        .h(34.0)
        .px(14.0)
        .radius(17.0)
        .center()
        .cursor(Cursor::Pointer)
        .glow_press(17.0)
        .on_press(on_press)
        .child(label(text.to_owned(), th::BODY_M, if on { th::text() } else { th::text2() }));
    b = if on {
        b.fill(th::veil(if th::light() { 0.11 } else { 0.15 }))
    } else {
        b.fill(rune::Color::TRANSPARENT).hov(th::glass_hover())
    };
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
    let cov_r = crate::ui::ds::cover_r_sm();
    let cover = el()
        .w(COMPACT_COVER)
        .h(COMPACT_COVER)
        .radius(cov_r)
        .continuous_corners()
        .child(kit::cover_sm(s, t.cover_template(), COMPACT_COVER, cov_r))
        .child(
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
    let meta = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(1.0)
        .justify_center()
        .child(title_row)
        .child(label(t.artists_line(), artist_style, th::text2()).truncate().min_w(0.0));

    let dl_mark = dl_done.then(|| {
        row()
            .w(24.0)
            .h(24.0)
            .center()
            .child(icon(&icons::DOWNLOAD, 14.0).color(th::rgb(0x4bd27e)))
    });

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
        .radius(crate::ui::ds::row_r())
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
fn top_artist_card(s: &State, ta: &TopArtist, size: f32, load: bool) -> El {
    let lang = s.lang;
    let id = ta.artist.id.clone();
    let light = th::light();
    let r = size * 0.5;
    let pic = if load {
        kit::cover(s, ta.artist.cover_template(), size, r)
    } else {
        kit::cover_placeholder(size, r)
    };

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
        .child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(r)
                .border(1.0, if light { th::rgba(0x000000, 0.09) } else { th::rgba(0xffffff, 0.11) }),
        )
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

fn new_playlist_card(lang: Lang, size: f32) -> El {
    let title = S::NewPlaylist.get(lang);
    let r = crate::ui::ds::cover_r_card();
    crate::ui::ds::block_surface(
        col()
            .key("lib-new-pl-card")
            .role("button")
            .label(title)
            .w(size)
            .h(size)
            .padding(14.0)
            .gap(10.0)
            .center(),
        r,
    )
    .hov(th::glass_hover())
    .cursor(Cursor::Pointer)
    .on_press(|s: &mut State| s.ask_new_playlist(None))
    .child(
        el().w(42.0)
            .h(42.0)
            .radius(21.0)
            .center()
            .fill(th::glass_fill())
            .child(icon(&icons::PLUS, 20.0).color(th::text())),
    )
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
fn collection_wave_hsl(s: &State) -> [f32; 3] {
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
    if s.palette.wave[1] > 0.14 {
        [s.palette.wave[0], s.palette.wave[1].clamp(0.55, 0.90), s.palette.wave[2].clamp(0.46, 0.62)]
    } else {
        [145.0, 0.78, 0.52]
    }
}

fn overview(s: &State, w: f32) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let cw = column(w);
    let card = if mobile {
        ((cw - CARD_GAP) / 2.28).clamp(132.0, 166.0).floor()
    } else {
        fit(w, 152.0, GRID_GAP, 7).1.min(188.0)
    };
    let ar_card = card.min(if mobile { 126.0 } else { 154.0 });
    let mut body = col().gap(if mobile { 24.0 } else { 28.0 }).mt(if mobile { 6.0 } else { 0.0 });

    // ---- 1. Collection header, liked preview, and category pills ----
    let liked_count = s.library.tracks.get().map(Vec::len);

    let top_hero = if mobile {
        let wave_banner = kit::wave_banner_h(
            s,
            "lib-ov-wave-banner",
            S::WaveByCollection.get(lang),
            S::Collection.get(lang),
            Station::Collection,
            collection_wave_hsl(s),
            64.0,
            true,
        );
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
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(3.0)
                    .child(liked_title)
                    .children(liked_count.map(|n| label(lang.tracks(n), th::SMALL, th::text3()))),
            )
    };

    let dl_total = s
        .download_order
        .iter()
        .filter(|id| matches!(s.downloads.get(*id), Some(DownloadState::Done)) && s.downloaded_tracks.contains_key(*id))
        .count();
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
            .child(if dl_active > 0 {
                kit::spin(icon(&icons::SPINNER, 13.5).color(th::rgb(0x3dd27f)))
            } else {
                icon(&icons::DOWNLOAD, 14.0).color(th::rgb(0x3dd27f))
            })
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
        let extra: Vec<&Artist> = liked_ar
            .map(|all| {
                all.iter()
                    .filter(|a| !list.iter().any(|ta| ta.artist.id == a.id))
                    .take(16)
                    .collect()
            })
            .unwrap_or_default();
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
                    .child(el().w(ar_card).h(ar_card).radius(ar_card * 0.5).fill(kit::bone_fill()))
                    .child(el().w(ar_card * 0.55).h(10.0).radius(5.0).fill(kit::bone_fill())),
            );
        }
        body = body.child(
            col()
                .key("lib-ov-artists")
                .w_full()
                .gap(10.0)
                .child(section_link(s, "lib-ov-artists-h", S::FavoriteArtists.get(lang), LibTab::Artists, None))
                .child(bones),
        );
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
        let empty_title = if dl_active > 0 {
            if lang == Lang::Ru { format!("Скачивается: {dl_active}") } else { format!("Downloading: {dl_active}") }
        } else if lang == Lang::Ru {
            "Нет скачанных треков".to_owned()
        } else {
            "No downloaded tracks".to_owned()
        };
        let empty_sub = if lang == Lang::Ru {
            "Откройте загрузки, чтобы слушать офлайн"
        } else {
            "Open downloads for offline listening"
        };
        let card_r = crate::ui::ds::row_r();
        crate::ui::ds::block_surface(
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
        .child(
            row()
                .w(40.0)
                .h(40.0)
                .radius(12.0)
                .continuous_corners()
                .center()
                .fill(th::rgb(0x3dd27f).alpha(0.14))
                .child(if dl_active > 0 {
                    kit::spin(icon(&icons::SPINNER, 18.0).color(th::rgb(0x3dd27f)))
                } else {
                    icon(&icons::DOWNLOAD, 18.0).color(th::rgb(0x3dd27f))
                }),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(label(empty_title, crate::ui::ds::row_title(), th::text()).truncate())
                .child(label(empty_sub.to_owned(), crate::ui::ds::row_sub(), th::text2()).truncate()),
        )
        .child(icon(&icons::CHEVRON_RIGHT, 17.0).color(th::text3()))
    };
    body = body.child(kit::rise(
        col()
            .key("lib-ov-downloads")
            .w_full()
            .gap(10.0)
            .child(section_link(s, "lib-ov-dl-h", S::DownloadedTracks.get(lang), LibTab::Downloads, None))
            .child(dl_body),
        3,
    ));

    kit::scroll_page_live(LibTab::Overview.scroll_key(), body)
}

#[expect(clippy::too_many_arguments, reason = "two-option segmented tab switcher parameters")]
fn mobile_seg_switch(key: &'static str, left_k: &'static str, left_l: &str, right_k: &'static str, right_l: &str, left_on: bool, on_left: fn(&mut State), on_right: fn(&mut State)) -> El {
    let light = th::light();
    let active_bg = if light { th::rgb(0xffffff) } else { th::rgba(0xffffff, 0.14) };
    let seg = |k: &'static str, title: &str, on: bool, f: fn(&mut State)| {
        row()
            .key(k)
            .role("tab")
            .label(title)
            .checked(on)
            .grow(1.0)
            .min_w(0.0)
            .h(36.0)
            .px(12.0)
            .radius(18.0)
            .center()
            .cursor(Cursor::Pointer)
            .fill(if on { active_bg } else { rune::Color::TRANSPARENT })
            .hov(if on { active_bg } else { th::glass_hover() })
            .glow_press(18.0)
            .on_press(f)
            .child(
                label(
                    title.to_owned(),
                    TextStyle::new(13.5, if on { 620.0 } else { 500.0 }).family(th::SANS).lh(17.0),
                    if on { th::text() } else { th::text2() },
                )
                .truncate(),
            )
    };
    row()
        .key(key)
        .w_full()
        .padding(4.0)
        .gap(4.0)
        .radius(22.0)
        .fill(th::glass_fill())
        .child(seg(left_k, left_l, left_on, on_left))
        .child(seg(right_k, right_l, !left_on, on_right))
}

fn mobile_artist_row(s: &State, a: &Artist, idx: usize, load_art: bool) -> El {
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let cov = 52.0;
    let text_w = (row_w - 8.0 - 8.0 - cov - 14.0 - 24.0 - 10.0).max(100.0);
    let id = a.id.clone();
    let preview = Preview { title: a.name.clone(), cover: a.cover_template().map(str::to_owned), artists: Vec::new(), year: None };
    let pic = if load_art { kit::cover_sm(s, a.cover_template(), cov, cov * 0.5) } else { kit::cover_placeholder(cov, cov * 0.5) };
    let avatar = el()
        .w(cov)
        .h(cov)
        .radius(cov * 0.5)
        .child(pic)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(cov * 0.5).border(1.0, th::veil(0.10)));
    let name_style = TextStyle::new(16.0, 580.0).family(th::SANS).lh(21.0);
    let sub_style = TextStyle::new(13.0, 430.0).family(th::SANS).lh(17.0);
    let info = col()
        .w(text_w)
        .max_w(text_w)
        .min_w(0.0)
        .gap(2.0)
        .justify_center()
        .child(kit::fade_text(format!("m-ar-n-{idx}-{}", a.id), a.name.clone(), name_style, th::text(), text_w))
        .child(label(S::Artist.get(s.lang), sub_style, th::text3()));
    row()
        .key(format!("m-ar-{idx}-{}", a.id))
        .role("button")
        .label(a.name.as_str())
        .w(row_w)
        .max_w(row_w)
        .h(68.0)
        .px(8.0)
        .gap(14.0)
        .radius(14.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .hov(th::veil(0.05))
        .press(th::veil(0.09))
        .on_press(move |s: &mut State| s.go_preview(Page::Artist(id.clone()), &preview))
        .child(avatar)
        .child(info)
        .child(row().w(24.0).h(24.0).center().child(icon(&icons::CHEVRON_RIGHT, 16.0).color(th::text3())))
}

fn mobile_playlist_row(s: &State, pl: &Playlist, idx: usize, load_art: bool) -> El {
    let lang = s.lang;
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let cov = 56.0;
    let text_w = (row_w - 8.0 - 8.0 - cov - 14.0 - 24.0 - 10.0).max(100.0);
    let (uid, kind) = (pl.owner_uid(), pl.kind);
    let page = Page::Playlist(uid, kind);
    let preview = Preview { title: pl.title.clone(), cover: pl.cover_template().map(str::to_owned), artists: Vec::new(), year: None };
    let pic = if load_art { kit::cover_sm(s, pl.cover_template(), cov, 12.0) } else { kit::cover_placeholder(cov, 12.0) };
    let art = el()
        .w(cov)
        .h(cov)
        .radius(12.0)
        .child(pic)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(12.0).border(1.0, th::veil(0.09)));
    let (owner_label, is_ym) = crate::app::playlist_owner_display(pl.owner.as_ref(), lang);
    let tracks_txt = pl.track_count.map(|n| lang.tracks(n as usize)).unwrap_or_default();
    let sub = if is_ym {
        if owner_label.is_empty() { S::Playlist.get(lang).to_owned() } else { owner_label }
    } else {
        facts_line([tracks_txt, owner_label])
    };
    let name_style = TextStyle::new(16.0, 580.0).family(th::SANS).lh(21.0);
    let sub_style = TextStyle::new(13.5, 430.0).family(th::SANS).lh(18.0);
    let info = col()
        .w(text_w)
        .max_w(text_w)
        .min_w(0.0)
        .gap(2.5)
        .justify_center()
        .child(kit::fade_text(format!("m-pl-n-{idx}-{}", pl.key()), pl.title.clone(), name_style, th::text(), text_w))
        .child(kit::fade_text(format!("m-pl-s-{idx}-{}", pl.key()), if sub.is_empty() { S::Playlist.get(lang).to_owned() } else { sub }, sub_style, th::text2(), text_w));
    row()
        .key(format!("m-pl-{idx}-{}", pl.key()))
        .role("button")
        .label(pl.title.as_str())
        .w(row_w)
        .max_w(row_w)
        .h(72.0)
        .px(8.0)
        .gap(14.0)
        .radius(14.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .hov(th::veil(0.05))
        .press(th::veil(0.09))
        .on_press(move |s: &mut State| s.go_preview(page.clone(), &preview))
        .child(art)
        .child(info)
        .child(row().w(24.0).h(24.0).center().child(icon(&icons::CHEVRON_RIGHT, 16.0).color(th::text3())))
}

fn mobile_new_playlist_row(s: &State) -> El {
    let lang = s.lang;
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let cov = 56.0;
    let title = S::NewPlaylist.get(lang);
    let subtitle = if lang == Lang::Ru { "Соберите свою подборку треков" } else { "Create your own mix" };
    let tile = row()
        .w(cov)
        .h(cov)
        .radius(12.0)
        .center()
        .fill(th::veil(0.08))
        .border(1.0, th::veil(0.10))
        .child(icon(&icons::PLUS, 22.0).color(th::text()));
    let info = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .justify_center()
        .child(label(title.to_owned(), TextStyle::new(16.0, 620.0).family(th::SANS).lh(21.0), th::text()))
        .child(label(subtitle.to_owned(), TextStyle::new(13.0, 430.0).family(th::SANS).lh(17.0), th::text2()));
    row()
        .key("lib-m-new-pl")
        .role("button")
        .label(title)
        .w(row_w)
        .max_w(row_w)
        .h(72.0)
        .px(8.0)
        .gap(14.0)
        .radius(14.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .fill(th::veil(0.035))
        .border(1.0, th::veil(0.06))
        .hov(th::veil(0.07))
        .glow_press(14.0)
        .on_press(|s: &mut State| s.ask_new_playlist(None))
        .child(tile)
        .child(info)
        .child(row().w(24.0).h(24.0).center().child(icon(&icons::CHEVRON_RIGHT, 16.0).color(th::text3())))
}

fn mobile_album_tile(s: &State, a: &Album, size: f32, load_art: bool) -> El {
    let id = a.id.clone();
    let real_artists: Vec<Artist> = a.artists.iter().filter(|ar| !ar.is_various()).cloned().collect();
    let preview = Preview { title: a.title.clone(), cover: a.cover_template().map(str::to_owned), artists: real_artists, year: a.year };
    let r = 14.0;
    let pic = if load_art { kit::cover(s, a.cover_template(), size, r) } else { kit::cover_placeholder(size, r) };
    let mut art = el()
        .w(size)
        .h(size)
        .radius(r)
        .child(pic)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).border(1.0, th::veil(0.09)));
    if let Some(y) = a.year {
        art = art.child(
            row()
                .pin(Some(8.0), Some(8.0), None, None)
                .h(20.0)
                .px(7.0)
                .radius(10.0)
                .center()
                .fill(th::rgba(0x0b0c10, 0.72))
                .border(0.8, th::rgba(0xffffff, 0.14))
                .child(label(y.to_string(), TextStyle::new(10.5, 620.0).family(th::SANS).lh(12.0), th::rgb(0xffffff))),
        );
    }
    let title_style = TextStyle::new(14.5, 600.0).family(th::SANS).lh(19.0);
    let sub_style = TextStyle::new(12.5, 430.0).family(th::SANS).lh(16.5);
    let explicit = a.is_explicit();
    let title_max = (size - if explicit { 21.0 } else { 0.0 }).max(60.0);
    let mut title_row = row()
        .w(size)
        .max_w(size)
        .gap(5.0)
        .items_center()
        .child(kit::fade_text(format!("m-al-t-{}", a.id), a.title.clone(), title_style, th::text(), title_max));
    if explicit {
        title_row = title_row.child(kit::explicit_badge(s));
    }
    let by = a.artists_line();
    let sub = if by.is_empty() {
        crate::app::release_kind_name(a.kind.as_deref()).get(s.lang).to_owned()
    } else {
        by
    };
    col()
        .key(format!("m-al-{}", a.id))
        .role("button")
        .label(a.title.as_str())
        .w(size)
        .max_w(size)
        .gap(8.0)
        .cursor(Cursor::Pointer)
        .glow_press(r)
        .on_press(move |s: &mut State| s.go_preview(Page::Album(id.clone()), &preview))
        .child(art)
        .child(
            col()
                .w(size)
                .max_w(size)
                .gap(2.0)
                .child(title_row)
                .child(kit::fade_text(format!("m-al-a-{}", a.id), sub, sub_style, th::text2(), size)),
        )
}

fn disliked_track_row(s: &State, t: &Track, idx: usize, load_art: bool) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let playing = s.current().is_some_and(|c| c.id == t.id);
    let ink = if playing { s.pal().accent } else { th::text() };
    let dl_done = matches!(s.downloads.get(&t.id), Some(DownloadState::Done));
    let id = t.id.clone();
    let t_rm = t.clone();
    let cov = if mobile { 52.0 } else { kit::ROW_COVER };
    let cover = if load_art {
        kit::cover_sm(s, t.cover_template(), cov, kit::ROW_COVER_R)
    } else {
        kit::cover_placeholder(cov, kit::ROW_COVER_R)
    };
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let rm_sz = if mobile { 36.0 } else { 34.0 };
    let mobile_text_w = (row_w - 2.0 * kit::ROW_PAD - cov - rm_sz - 2.0 * 14.0 - if dl_done { 42.0 } else { 0.0 }).max(100.0);
    let title_style = if mobile { TextStyle::new(16.0, 560.0).family(th::SANS).lh(21.0) } else { th::BODY_M };
    let artist_style = if mobile { TextStyle::new(14.0, 430.0).family(th::SANS).lh(18.0) } else { th::SMALL };
    let mut title_row = if mobile {
        let max_t = (mobile_text_w - if t.is_explicit() { 21.0 } else { 0.0 }).max(60.0);
        row().w(mobile_text_w).max_w(mobile_text_w).gap(6.0).items_center().child(kit::fade_text(format!("dis-t-n-{idx}-{}", t.id), t.full_title(), title_style, ink, max_t))
    } else {
        row().w_full().min_w(0.0).gap(6.0).items_center().child(label(t.full_title(), title_style, ink).truncate().min_w(0.0))
    };
    if t.is_explicit() {
        title_row = title_row.child(kit::explicit_badge(s));
    }
    let meta = if mobile {
        col()
            .w(mobile_text_w)
            .max_w(mobile_text_w)
            .min_w(0.0)
            .gap(2.0)
            .justify_center()
            .child(title_row)
            .child(kit::fade_text(format!("dis-t-a-{idx}-{}", t.id), t.artists_line(), artist_style, th::text2(), mobile_text_w))
    } else {
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .justify_center()
            .child(title_row)
            .child(label(t.artists_line(), artist_style, th::text2()).truncate().min_w(0.0))
    };
    let dl_mark = dl_done.then(|| row().w(28.0).h(28.0).center().child(icon(&icons::DOWNLOAD, 15.0).color(th::rgb(0x4bd27e))));
    let remove = row()
        .key(format!("dis-rm-t-{idx}-{}", t.id))
        .role("button")
        .label(S::RemoveDislike.get(lang))
        .help(S::RemoveDislike.get(lang))
        .w(rm_sz)
        .h(rm_sz)
        .radius(rm_sz * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .fill(if mobile { th::veil(0.06) } else { rune::Color::TRANSPARENT })
        .hov(th::glass_hover())
        .glow_press(rm_sz * 0.5)
        .on_press(move |s: &mut State| s.undislike_track(&t_rm))
        .child(icon(&icons::CLOSE, 15.0).color(th::text2()));
    let mut r = row()
        .key(format!("dis-t-{idx}-{}", t.id))
        .role("button")
        .label(t.full_title())
        .h(kit::row_h())
        .px(kit::ROW_PAD)
        .gap(14.0)
        .radius(12.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .fill(if playing { th::veil(0.07) } else { rune::Color::TRANSPARENT })
        .hov(th::veil(0.06))
        .press(th::veil(0.10))
        .on_press(move |s: &mut State| s.play_from_list(ListSrc::Dislikes, &id))
        .child(cover)
        .child(meta)
        .children(dl_mark)
        .child(remove);
    r = if mobile {
        r.w(row_w).max_w(row_w)
    } else {
        r.w_full().child(label(crate::player::fmt_time(t.duration_ms.unwrap_or(0)), th::TIME, th::text3()).w(44.0).align(Align::End))
    };
    r
}

fn disliked_artist_row(s: &State, a: &Artist, idx: usize, load_art: bool) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let id = a.id.clone();
    let a_rm = a.clone();
    let cov = if mobile { 52.0 } else { kit::ROW_COVER };
    let cover = if load_art {
        kit::cover_sm(s, a.cover_template(), cov, cov * 0.5)
    } else {
        kit::cover_placeholder(cov, cov * 0.5)
    };
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let rm_sz = if mobile { 36.0 } else { 34.0 };
    let mobile_text_w = (row_w - 2.0 * kit::ROW_PAD - cov - rm_sz - 2.0 * 14.0).max(100.0);
    let remove = row()
        .key(format!("dis-rm-a-{idx}-{}", a.id))
        .role("button")
        .label(S::RemoveDislike.get(lang))
        .help(S::RemoveDislike.get(lang))
        .w(rm_sz)
        .h(rm_sz)
        .radius(rm_sz * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .fill(if mobile { th::veil(0.06) } else { rune::Color::TRANSPARENT })
        .hov(th::glass_hover())
        .glow_press(rm_sz * 0.5)
        .on_press(move |s: &mut State| s.undislike_artist(&a_rm))
        .child(icon(&icons::CLOSE, 15.0).color(th::text2()));
    let name_el = if mobile {
        kit::fade_text(format!("dis-a-n-{idx}-{}", a.id), a.name.clone(), TextStyle::new(16.0, 560.0).family(th::SANS).lh(21.0), th::text(), mobile_text_w)
    } else {
        label(a.name.clone(), th::BODY_M, th::text()).grow(1.0).min_w(0.0).truncate()
    };
    let mut r = row()
        .key(format!("dis-a-{idx}-{}", a.id))
        .role("button")
        .label(a.name.as_str())
        .h(kit::row_h())
        .px(kit::ROW_PAD)
        .gap(14.0)
        .radius(12.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .hov(th::veil(0.06))
        .press(th::veil(0.10))
        .on_press(move |s: &mut State| s.go(Page::Artist(id.clone())))
        .child(cover)
        .child(name_el)
        .child(remove);
    if mobile {
        r = r.w(row_w).max_w(row_w);
    } else {
        r = r.w_full();
    }
    r
}

fn dislikes_view(s: &State) -> El {
    let lang = s.lang;
    let p = s.pal();
    let mobile = kit::is_mobile();
    let dtab = s.library.dislike_tab;
    let t_count = s.library.disliked_tracks.get().map(Vec::len);
    let a_count = s.library.disliked_artists.get().map(Vec::len);
    let t_label = match t_count {
        Some(n) => format!("{} · {n}", S::Tracks.get(lang)),
        None => S::Tracks.get(lang).to_owned(),
    };
    let a_label = match a_count {
        Some(n) => format!("{} · {n}", S::Artists.get(lang)),
        None => S::Artists.get(lang).to_owned(),
    };
    let tabs = if mobile {
        let note = if lang == Lang::Ru {
            "Не попадаются в рекомендациях и Моей волне"
        } else {
            "Excluded from recommendations and My Wave"
        };
        col()
            .key("lib-dis-tabs-m")
            .w_full()
            .gap(10.0)
            .child(mobile_seg_switch(
                "lib-dis-seg",
                "lib-dis-tracks",
                &t_label,
                "lib-dis-artists",
                &a_label,
                dtab == DislikeTab::Tracks,
                |s| {
                    s.library.dislike_tab = DislikeTab::Tracks;
                    s.reset_scroll_key(LibTab::Dislikes.scroll_key());
                },
                |s| {
                    s.library.dislike_tab = DislikeTab::Artists;
                    s.reset_scroll_key(LibTab::Dislikes.scroll_key());
                },
            ))
            .child(label(note, th::SMALL, th::text3()))
    } else {
        let k = crate::ui::ds::kit(s);
        let sel = if dtab == DislikeTab::Tracks { 0 } else { 1 };
        row().key("lib-dis-tabs").items_center().child(
            SegmentedControl::new(&[t_label.as_str(), a_label.as_str()], Some(sel))
                .as_tabs()
                .fit()
                .on_pick(|s: &mut State, idx, _tx| {
                    s.library.dislike_tab = if idx == 0 { DislikeTab::Tracks } else { DislikeTab::Artists };
                    s.reset_scroll_key(LibTab::Dislikes.scroll_key());
                })
                .build(&k),
        )
    };
    let content = match dtab {
        DislikeTab::Tracks => match &s.library.disliked_tracks {
            Load::Ready(v) if v.is_empty() => kit::empty(&p, Ill::Shelf, S::Nothing.get(lang)),
            Load::Ready(v) => {
                let n = v.len();
                let key = "lib-dis-t-rows";
                kit::bleed(
                    col()
                        .key(key)
                        .no_scroll_anchor()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            kit::row_h(),
                            move |s: &State, i: usize| {
                                let id = s.library.disliked_tracks.get().and_then(|v| v.get(i)).map_or("", |t| t.id.as_str());
                                Cow::Owned(format!("dis-t-{id}-{i}"))
                            },
                            move |s: &State, i: usize| {
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                match s.library.disliked_tracks.get().and_then(|v| v.get(i)) {
                                    Some(t) => disliked_track_row(s, t, i, load),
                                    None => el().h(kit::row_h()),
                                }
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range)),
                )
            }
            other => kit::list_state(other, s).unwrap_or_else(|| kit::track_bones("lib-dis-bones", 8, true)),
        },
        DislikeTab::Artists => match &s.library.disliked_artists {
            Load::Ready(v) if v.is_empty() => kit::empty(&p, Ill::Shelf, S::Nothing.get(lang)),
            Load::Ready(v) => {
                let n = v.len();
                let key = "lib-dis-a-rows";
                kit::bleed(
                    col()
                        .key(key)
                        .no_scroll_anchor()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            kit::row_h(),
                            move |s: &State, i: usize| {
                                let id = s.library.disliked_artists.get().and_then(|v| v.get(i)).map_or("", |a| a.id.as_str());
                                Cow::Owned(format!("dis-a-{id}-{i}"))
                            },
                            move |s: &State, i: usize| {
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                match s.library.disliked_artists.get().and_then(|v| v.get(i)) {
                                    Some(a) => disliked_artist_row(s, a, i, load),
                                    None => el().h(kit::row_h()),
                                }
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range)),
                )
            }
            other => kit::list_state(other, s).unwrap_or_else(|| kit::track_bones("lib-dis-a-bones", 5, true)),
        },
    };
    let body = col().gap(if mobile { 14.0 } else { 20.0 }).child(kit::rise(tabs, 0)).child(content);
    kit::scroll_page_live(LibTab::Dislikes.scroll_key(), body)
}

fn downloads_view(s: &State, _w: f32) -> El {
    let lang = s.lang;
    let p = s.pal();
    let mobile = kit::is_mobile();
    let dl_tracks: Vec<Track> = s
        .download_order
        .iter()
        .filter(|id| matches!(s.downloads.get(*id), Some(DownloadState::Done)))
        .filter_map(|id| s.downloaded_tracks.get(id).cloned())
        .collect();
    let total_done = dl_tracks.len();
    let total_secs: u64 = dl_tracks.iter().filter_map(|t| t.duration_ms).sum::<u64>() / 1000;
    let shown_n = s.ensure_downloaded_shown();
    let q = s.library.filter.text.trim().to_owned();
    let input = text_input(&s.library.filter, th::BODY)
        .key("lib-dl-search")
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .color(th::text())
        .placeholder(S::SearchTrack.get(lang), th::text3())
        .caret(s.caret_color(s.library.filter.focused, p.accent), p.accent.alpha(0.30))
        .on_edit(|s: &mut State| &mut s.library.filter);
    let clear = (!q.is_empty()).then(|| kit::search_clear("lib-dl-search-clear", lang).on_press(|s: &mut State| s.library.filter.clear()));
    let field = kit::search_field("lib-dl-search-field", crate::ui::ds::input_h(), input, clear);

    let own = s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::DownloadedTracks);
    let playing = own && s.player.playing;
    let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
    let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };

    let sub_line = if total_done == 0 {
        S::Nothing.get(lang).to_owned()
    } else if total_secs >= 60 {
        format!("{} · {}", lang.tracks(total_done), format_listen_hours(total_secs, lang))
    } else {
        lang.tracks(total_done)
    };

    let play_sz = if mobile { 40.0 } else { 42.0 };
    let ico_sz = if mobile { 38.0 } else { 36.0 };
    let icon_btn = |k: &'static str, ic: &'static rune::Icon, tip: &str| {
        row()
            .key(k)
            .role("button")
            .label(tip)
            .help(tip)
            .w(ico_sz)
            .h(ico_sz)
            .radius(ico_sz * 0.5)
            .center()
            .cursor(Cursor::Pointer)
            .fill(if mobile { th::glass_fill() } else { rune::Color::TRANSPARENT })
            .hov(th::glass_hover())
            .press(th::glass_press())
            .glow_press(ico_sz * 0.5)
            .child(icon(ic, 18.0).color(th::text2()))
    };
    let sort_on = s.popover_open && matches!(s.popover, Some(Popover::LibSort { .. }));
    let actions = (total_done > 0).then(|| {
        let play_circle = row()
            .key("lib-dl-play")
            .role("button")
            .label(play_cap)
            .help(play_cap)
            .w(play_sz)
            .h(play_sz)
            .radius(play_sz * 0.5)
            .center()
            .cursor(Cursor::Pointer)
            .fill(th::solid())
            .hov(th::solid().alpha(0.90))
            .press(th::solid().alpha(0.80))
            .glow_press_solid(play_sz * 0.5)
            .on_press(|s: &mut State| {
                if s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::DownloadedTracks) {
                    s.toggle_pause();
                } else {
                    let list = s.list(ListSrc::Downloads);
                    s.play_all(list, false);
                }
            })
            .child(icon(play_ic, 16.5).color(th::on_solid()));
        let shuf_btn = icon_btn("lib-dl-shuffle", &icons::SHUFFLE, S::Shuffle.get(lang)).on_press(|s: &mut State| {
            let list = s.list(ListSrc::Downloads);
            s.play_all(list, true);
        });
        let sort_btn = icon_btn("lib-dl-sort", &icons::SORT, S::SortBy.get(lang))
            .checked(sort_on)
            .on_press(|s: &mut State| s.open_popover(Popover::LibSort { anchor: "lib-dl-sort".into() }));
        let mgr_btn = icon_btn("lib-dl-mgr", &icons::DOWNLOAD, S::DownloadManager.get(lang))
            .on_press(|s: &mut State| s.open_downloads_manager());
        let del_btn = icon_btn("lib-dl-delete", &icons::TRASH, S::DeleteContent.get(lang)).on_press(|s: &mut State| {
            let list = s.downloaded_list();
            s.ask_delete_downloads(list);
        });
        row()
            .key("lib-dl-buttons")
            .gap(6.0)
            .items_center()
            .child(sort_btn)
            .child(mgr_btn)
            .child(del_btn)
            .child(shuf_btn)
            .child(play_circle)
    });

    let head = row()
        .key("lib-dl-head")
        .w_full()
        .gap(if mobile { 10.0 } else { 12.0 })
        .items_center()
        .child(label(sub_line, if mobile { th::SMALL } else { th::BODY }, th::text2()).grow(1.0).min_w(0.0).truncate())
        .children(actions);

    let bar = (total_done > 0).then(|| {
        if mobile {
            row().key("lib-dl-bar").w_full().items_center().child(field.grow(1.0).min_w(0.0))
        } else {
            row().key("lib-dl-bar").w_full().items_center().child(field.grow(1.0).min_w(0.0).max_w(320.0))
        }
    });
    let filters = (total_done > 0).then(|| dl_filter_bar(s, &dl_tracks)).flatten();

    let content = if total_done == 0 {
        kit::empty(&p, Ill::Shelf, S::Nothing.get(lang))
    } else if shown_n == 0 {
        kit::empty(&p, Ill::Lens, S::Nothing.get(lang))
    } else {
        track_list_with_header("lib-dl-rows", shown_n, ListSrc::Downloads, Some(lang))
    };
    let mut body = col().gap(if mobile { 12.0 } else { 16.0 }).child(head);
    if let Some(bar) = bar {
        body = body.child(bar);
    }
    if let Some(f) = filters {
        body = body.child(f);
    }
    body = body.child(content);
    kit::scroll_page_live(LibTab::Downloads.scroll_key(), body)
}

/// Yandex Music-inspired edge-to-edge mobile hero for Liked ("Мне нравится"):
/// warm crimson-terracotta atmospheric backdrop, large melting heart artwork,
/// centered title & track/duration summary, and circular Download + Play actions.
fn mobile_liked_hero(s: &State, w: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let hero_h = (376.0 + kit::safe_top()).round();
    let photo_h = (hero_h - 36.0).max(300.0);
    let bg = th::bg();

    let backdrop = el()
        .key("lib-m-hero-bg")
        .absolute(0.0, 0.0)
        .w(page_w)
        .h(hero_h)
        .linear_gradient(
            std::f32::consts::PI,
            if light {
                [
                    (0.0, th::rgb(0xe89a95).alpha(0.58)),
                    (0.55, th::rgb(0xf2c4c0).alpha(0.30)),
                    (1.0, bg.alpha(0.0)),
                ]
            } else {
                [
                    (0.0, th::rgb(0x6e1819).alpha(0.94)),
                    (0.54, th::rgb(0x803734).alpha(0.72)),
                    (1.0, bg.alpha(0.0)),
                ]
            },
        );

    let mut photo_layer = el()
        .key("lib-m-hero-art")
        .absolute(0.0, 0.0)
        .w(page_w)
        .h(photo_h)
        .clip_fade(0.0, 0.0, 0.0, 175.0);
    if let Some(tpl) = s.library.liked_cover.as_deref() {
        photo_layer = photo_layer.child(kit::cover_rect_lg(s, Some(tpl), page_w, photo_h));
    } else {
        photo_layer = photo_layer.child(
            row()
                .w(page_w)
                .h(photo_h - 40.0)
                .center()
                .child(icon(&icons::HEART_FILL, 168.0).color(th::rgb(0xdf766d).alpha(if light { 0.36 } else { 0.44 }))),
        );
    }

    let top_scrim = el()
        .key("lib-m-hero-scrim")
        .absolute(0.0, 0.0)
        .w(page_w)
        .h(hero_h)
        .linear_gradient(
            std::f32::consts::PI,
            [
                (0.0, bg.alpha(if light { 0.12 } else { 0.30 })),
                (0.24, bg.alpha(0.0)),
                (1.0, bg.alpha(0.0)),
            ],
        );

    let title_style = TextStyle::new(30.0, 820.0).family(th::SANS).tracking(-0.6).lh(34.0);
    let sub_style = TextStyle::new(13.5, 500.0).family(th::SANS).lh(17.0);
    let mut name_block = col()
        .key("lib-m-hero-name")
        .w_full()
        .px(16.0)
        .items_center()
        .gap(5.0)
        .child(label(S::Liked.get(lang).to_owned(), title_style, th::text()).align(Align::Center));

    let tracks_slice = s.library.tracks.get().filter(|v| !v.is_empty());
    if let Some(tracks) = tracks_slice {
        let total_secs: u64 = tracks.iter().filter_map(|t| t.duration_ms).sum::<u64>() / 1000;
        let count_str = lang.tracks(tracks.len());
        let summary = if total_secs >= 60 {
            format!("{count_str} · {}", format_listen_hours(total_secs, lang))
        } else {
            count_str
        };
        name_block = name_block.child(label(summary, sub_style, th::text().alpha(0.76)).align(Align::Center));
    }

    let circle_bg = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.16) };
    let cap_style = TextStyle::new(12.0, 500.0).family(th::SANS).lh(15.0);
    let action_circle = |key: &'static str, ic: &'static rune::Icon, ic_col: rune::Color, bg_col: rune::Color, cap: &str| {
        col()
            .key(key)
            .role("button")
            .label(cap)
            .w(88.0)
            .gap(7.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(
                row()
                    .w(58.0)
                    .h(58.0)
                    .radius(29.0)
                    .center()
                    .fill(bg_col)
                    .glow_press(29.0)
                    .child(icon(ic, 23.0).color(ic_col)),
            )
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
                    el().w(58.0)
                        .h(58.0)
                        .radius(29.0)
                        .fill(circle_bg)
                        .glow_press(29.0)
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
                .child(
                    el().w(58.0)
                        .h(58.0)
                        .radius(29.0)
                        .fill(circle_bg)
                        .glow_press(29.0)
                        .child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::CHECK, 23.0).color(th::rgb(0x3dd27f)))),
                )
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
                    el().w(58.0)
                        .h(58.0)
                        .radius(29.0)
                        .fill(circle_bg)
                        .glow_press(29.0)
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
            action_circle("lib-dl", &icons::DOWNLOAD, th::text(), circle_bg, cap).on_press(|s: &mut State| {
                let list = s.library.tracks.get().cloned().unwrap_or_default();
                s.ask_download(list);
            })
        };
        actions = actions.child(dl_btn);

        let own = s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked);
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        actions = actions.child(
            action_circle("lib-play", play_ic, th::on_solid(), th::solid(), play_cap).on_press(|s: &mut State| {
                if s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked) {
                    s.toggle_pause();
                } else {
                    let list = s.list(ListSrc::Liked);
                    s.play_all(list, false);
                }
            }),
        );
    }

    el().key("lib-head")
        .w(page_w)
        .h(hero_h)
        .ml(-side_bleed)
        .clip_rounded(0.0)
        .transition(Transition::none())
        .child(backdrop)
        .child(photo_layer)
        .child(top_scrim)
        .child(
            col()
                .absolute(0.0, 0.0)
                .w(page_w)
                .h(hero_h)
                .justify_end()
                .pb(4.0)
                .gap(16.0)
                .items_center()
                .child(name_block)
                .child(actions),
        )
}

pub(super) fn library(s: &State, w: f32) -> El {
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
    let query = crate::find::Query::new(&q);
    let pick = |n: usize, fields: &dyn Fn(usize) -> Vec<String>| -> Vec<usize> {
        match &query {
            None => (0..n).collect(),
            Some(qr) => crate::find::best((0..n).map(|i| {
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
    let field = kit::search_field("lib-search-field", crate::ui::ds::input_h(), input, clear);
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
            let pic = liked_playlist_cover(s, "lib-tracks-pic", side, HEAD_COVER_R)
                .shadow(8.0, 24.0, th::rgba(0x000000, if th::light() { 0.14 } else { 0.40 }));
            let mut meta = col()
                .key("lib-meta")
                .grow(1.0)
                .min_w(0.0)
                .child(label(S::Liked.get(lang).to_owned(), th::RELEASE, th::text()).truncate().min_w(0.0));
            if let Some(lead) = lead {
                meta = meta.child(label(lead, th::BYLINE_M, th::text2()).mt(HEAD_STEP_BY));
            }
            if let Some(tracks) = liked_slice {
                let own = s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked);
                let playing = own && s.player.playing;
                let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
                let play_tip = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
                let play_circle = row()
                    .key("lib-play")
                    .role("button")
                    .label(play_tip)
                    .help(play_tip)
                    .w(42.0)
                    .h(42.0)
                    .mr(4.0)
                    .radius(21.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .fill(th::solid())
                    .hov(th::solid().alpha(0.90))
                    .press(th::solid().alpha(0.80))
                    .shadow(4.0, 14.0, th::rgba(0x000000, 0.28))
                    .glow_press_solid(21.0)
                    .on_press(|s: &mut State| {
                        if s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::Liked) {
                            s.toggle_pause();
                        } else {
                            let list = s.list(ListSrc::Liked);
                            s.play_all(list, false);
                        }
                    })
                    .child(icon(play_ic, 17.5).color(th::on_solid()));
                let sp_btn = |k: &'static str, ic: &'static rune::Icon, col: rune::Color, tip: &str, active: bool| {
                    row()
                        .key(k)
                        .role("button")
                        .label(tip)
                        .help(tip)
                        .checked(active)
                        .w(36.0)
                        .h(36.0)
                        .radius(18.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hov(th::veil(0.08))
                        .press(th::veil(0.14))
                        .glow_press(18.0)
                        .child(icon(ic, 19.0).color(col))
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
                let mut more_btn = sp_btn("lib-more", &icons::MORE, if more_on { th::text() } else { th::text2() }, S::More.get(lang), more_on)
                    .on_press(|s: &mut State| s.open_popover(Popover::Liked { anchor: "lib-more".into() }));
                if more_on {
                    more_btn = more_btn.fill(th::veil(0.11));
                }
                let buttons = row()
                    .key("lib-buttons")
                    .w_full()
                    .mt(14.0)
                    .gap(6.0)
                    .items_center()
                    .child(play_circle)
                    .child(shuf_btn)
                    .child(dl_btn)
                    .child(pin_btn)
                    .child(more_btn);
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
            let search_row = row().w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0)).children(sort_btn);
            col().key("lib-bar").w_full().gap(10.0).child(seg).child(search_row)
        } else {
            let k = crate::ui::ds::kit(s);
            let sel = if pl_tab == PlaylistTab::Own { 0 } else { 1 };
            let pills = SegmentedControl::new(&[S::PlaylistsCreated.get(lang), S::PlaylistsLiked.get(lang)], Some(sel))
                .as_tabs()
                .fit()
                .on_pick(|s: &mut State, idx, _tx| {
                    s.library.playlist_tab = if idx == 0 { PlaylistTab::Own } else { PlaylistTab::Liked };
                })
                .build(&k);
            let right = row().gap(8.0).items_center().children(sort_btn).children(new_pl).child(field.w(240.0));
            row().key("lib-bar").w_full().gap(12.0).items_center().justify_between().child(pills).child(right)
        }
    } else if mobile {
        row().key("lib-bar").w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0)).children(sort_btn)
    } else {
        row().key("lib-bar").w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0).max_w(320.0)).child(el().grow(1.0)).children(sort_btn).children(new_pl)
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
    let mut body = col().gap(if mobile_liked { 14.0 } else if mobile { 12.0 } else { 20.0 });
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
        body = body.child(kit::wave_banner_mobile(
            s,
            "lib-m-wave-banner",
            wave_cap,
            S::Liked.get(lang),
            Station::Collection,
            [6.0, 0.56, 0.50],
        ));
    }

    // On the Favorite Artists sub-view, show the monthly top-hours strip above all liked artists.
    if tab == LibTab::Artists
        && q.is_empty()
        && let Some(top) = s.library.top_artists.get().filter(|v| !v.is_empty())
    {
        let ar_card = if mobile {
            108.0
        } else {
            fit(w, 152.0, GRID_GAP, 6).1.min(184.0)
        };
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
                .child(if mobile {
                    label(top_title, th::LABEL, th::text3())
                } else {
                    kit::heading("lib-sub-top-h", top_title, arrows)
                })
                .child(hscroll(s, row_key, ar_card, cards)),
        );
    }

    let (cols, card) = fit(w, 144.0, GRID_GAP, 8);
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
                if n == 0 { nothing(Ill::Lens) } else { track_list_with_header("lib-rows", n, ListSrc::Liked, Some(lang)) }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Playlists => match active_playlists {
            Load::Ready(v) if v.is_empty() => {
                if mobile && s.library.playlist_tab == PlaylistTab::Own && q.is_empty() {
                    col().w_full().gap(16.0).child(mobile_new_playlist_row(s)).child(nothing(Ill::Shelf))
                } else {
                    nothing(Ill::Shelf)
                }
            }
            Load::Ready(v) => {
                let mut shown = pick(v.len(), &|i| vec![v[i].title.clone()]);
                s.library.playlist_sort.sort_indices(v, &mut shown);
                if shown.is_empty() {
                    nothing(Ill::Lens)
                } else if mobile {
                    let list = v.clone();
                    let n = shown.len();
                    let key = "lib-pl-m-rows";
                    let rows_el = col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .motion(rune::Spring::NONE)
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            72.0,
                            move |_s: &State, i: usize| Cow::Owned(format!("m-pl-k-{i}")),
                            move |s: &State, i: usize| {
                                let load = true;
                                match shown.get(i).and_then(|&idx| list.get(idx)) {
                                    Some(pl) => mobile_playlist_row(s, pl, i, load),
                                    None => el().h(72.0),
                                }
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range));
                    if s.library.playlist_tab == PlaylistTab::Own && q.is_empty() {
                        col().w_full().gap(8.0).child(mobile_new_playlist_row(s)).child(rows_el)
                    } else {
                        rows_el
                    }
                } else {
                    let row_h = card_row_h(card, false);
                    let list = v.clone();
                    virtual_grid("lib-pl-grid", shown.len(), cols, row_h, move |s, i, load| playlist_card_lazy(s, &list[shown[i]], card, load))
                }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Albums => match &s.library.albums {
            Load::Ready(v) if v.is_empty() => nothing(Ill::Shelf),
            Load::Ready(v) => {
                let kind = s.library.album_kind;
                let mut shown: Vec<usize> = pick(v.len(), &|i| vec![v[i].title.clone(), v[i].artists_line()])
                    .into_iter()
                    .filter(|&i| kind.holds(v[i].kind.as_deref()))
                    .collect();
                s.library.album_sort.sort_indices(v, &mut shown);
                if shown.is_empty() {
                    nothing(Ill::Lens)
                } else if mobile {
                    let m_card = ((cw - GRID_GAP) * 0.5).floor().max(130.0);
                    let m_row_h = m_card + 60.0;
                    let list = v.clone();
                    virtual_grid("lib-al-m-grid", shown.len(), 2, m_row_h, move |s, i, load| mobile_album_tile(s, &list[shown[i]], m_card, load))
                } else {
                    let row_h = card_row_h(card, false);
                    let list = v.clone();
                    virtual_grid("lib-al-grid", shown.len(), cols, row_h, move |s, i, load| album_card_lazy(s, &list[shown[i]], card, load))
                }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Artists => match &s.library.artists {
            Load::Ready(v) if v.is_empty() => nothing(Ill::Shelf),
            Load::Ready(v) => {
                let mut shown = pick(v.len(), &|i| vec![v[i].name.clone()]);
                s.library.artist_sort.sort_indices(v, &mut shown);
                if shown.is_empty() {
                    nothing(Ill::Lens)
                } else if mobile {
                    let list = v.clone();
                    let n = shown.len();
                    let key = "lib-ar-m-rows";
                    let header = format!(
                        "{} · {n}",
                        if lang == Lang::Ru { "Все исполнители" } else { "All artists" }
                    );
                    let rows_el = col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            68.0,
                            move |_s: &State, i: usize| Cow::Owned(format!("m-ar-k-{i}")),
                            move |s: &State, i: usize| {
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                match shown.get(i).and_then(|&idx| list.get(idx)) {
                                    Some(a) => mobile_artist_row(s, a, i, load),
                                    None => el().h(68.0),
                                }
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range));
                    col().w_full().gap(8.0).child(label(header, th::LABEL, th::text3())).child(rows_el)
                } else {
                    let row_h = card_row_h(card, true);
                    let list = v.clone();
                    virtual_grid("lib-ar-grid", shown.len(), cols, row_h, move |s, i, load| artist_card_lazy(s, &list[shown[i]], card, load))
                }
            }
            other => kit::list_state(other, s).unwrap_or_else(el),
        },
        LibTab::Overview | LibTab::Downloads | LibTab::Dislikes => el(),
    };
    if mobile_liked {
        kit::scroll_page_bleed_top(tab.scroll_key(), body.child(content))
    } else {
        kit::scroll_page_live(tab.scroll_key(), body.child(content))
    }
}
