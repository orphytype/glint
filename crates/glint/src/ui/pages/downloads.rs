use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};

use glint_core::api::Track;
use rune::{Cursor, El, GrowthSpec, TextStyle, col, el, icon, row, text_input};

use super::library::{dl_filter_bar, format_listen_hours};
use super::shared::{current_soft_cover, facts_line, page_ambient_wash, record_visible_rows, track_list_with_header, visible_row_window};
use crate::app::{DownloadManagerTab, DownloadState, Page, Popover, Source, State, TrackSort};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::shapes::Ill;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, ListSrc, label},
};

fn tab_label(tab: DownloadManagerTab, lang: Lang) -> &'static str {
    match tab {
        DownloadManagerTab::Tracks => S::Tracks.get(lang),
        DownloadManagerTab::Albums => S::Albums.get(lang),
        DownloadManagerTab::Artists => S::Artists.get(lang),
        DownloadManagerTab::Queue => match lang {
            Lang::Ru => "Очередь",
            Lang::En => "Queue",
        },
    }
}

struct AlbumGroup {
    id: String,
    title: String,
    artist: String,
    year: Option<i32>,
    cover: Option<String>,
    total_secs: u64,
    tracks: Arc<[Track]>,
}

struct ArtistGroup {
    id: String,
    name: String,
    cover: Option<String>,
    total_secs: u64,
    tracks: Arc<[Track]>,
}

struct DownloadedGroups {
    done_tracks: Arc<[Track]>,
    total_secs: u64,
    albums: Arc<[AlbumGroup]>,
    artists: Arc<[ArtistGroup]>,
}

struct AlbumAcc {
    id: String,
    title: String,
    artist: String,
    year: Option<i32>,
    cover: Option<String>,
    seen: HashSet<String>,
    tracks: Vec<Track>,
}

struct ArtistAcc {
    id: String,
    name: String,
    cover: Option<String>,
    seen: HashSet<String>,
    tracks: Vec<Track>,
}

static GROUP_CACHE: Mutex<Option<(u64, Arc<DownloadedGroups>)>> = Mutex::new(None);

pub fn clear_downloads_cache() {
    let mut slot = GROUP_CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *slot = None;
}

fn downloaded_fingerprint(s: &State) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mix = |h: &mut u64, b: u64| {
        *h ^= b;
        *h = h.wrapping_mul(0x100000001b3);
    };
    mix(&mut h, s.download_order.len() as u64);
    mix(&mut h, s.downloaded_tracks.len() as u64);
    for id in &s.download_order {
        if matches!(s.downloads.get(id), Some(DownloadState::Done)) && s.downloaded_tracks.contains_key(id) {
            for &byte in id.as_bytes() {
                mix(&mut h, u64::from(byte));
            }
            mix(&mut h, 0xff);
        }
    }
    h
}

pub(super) fn cached_downloaded_tracks(s: &State) -> (Arc<[Track]>, u64) {
    let g = cached_downloaded_groups(s);
    (Arc::clone(&g.done_tracks), g.total_secs)
}

fn cached_downloaded_groups(s: &State) -> Arc<DownloadedGroups> {
    let fp = downloaded_fingerprint(s);
    let mut slot = GROUP_CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((prev_fp, cached)) = slot.as_ref()
        && *prev_fp == fp
    {
        return Arc::clone(cached);
    }
    let done_tracks = s.downloaded_list();
    let total_secs: u64 = done_tracks.iter().filter_map(|t| t.duration_ms).sum::<u64>() / 1000;
    let (albums, artists) = group_downloaded(&done_tracks);
    let built = Arc::new(DownloadedGroups { done_tracks: done_tracks.into(), total_secs, albums: albums.into(), artists: artists.into() });
    *slot = Some((fp, Arc::clone(&built)));
    built
}

fn group_downloaded(tracks: &[Track]) -> (Vec<AlbumGroup>, Vec<ArtistGroup>) {
    let mut by_album: BTreeMap<String, AlbumAcc> = BTreeMap::new();
    let mut by_artist: BTreeMap<String, ArtistAcc> = BTreeMap::new();

    for t in tracks {
        if let Some(a) = t.albums.first() {
            let key = if a.id.is_empty() { format!("{}::{}", a.title.trim().to_lowercase(), t.artists_line().trim().to_lowercase()) } else { a.id.clone() };
            let entry = by_album.entry(key).or_insert_with(|| AlbumAcc {
                id: a.id.clone(),
                title: if a.title.is_empty() { t.full_title() } else { a.title.clone() },
                artist: t.artists_line(),
                year: a.year,
                cover: a.cover_template().or_else(|| t.cover_template()).map(str::to_owned),
                seen: HashSet::new(),
                tracks: Vec::new(),
            });
            if entry.seen.insert(t.id.clone()) {
                entry.tracks.push(t.clone());
            }
        }
        if let Some(ar) = t.artists.first() {
            let key = if ar.id.is_empty() { ar.name.trim().to_lowercase() } else { ar.id.clone() };
            let entry = by_artist.entry(key).or_insert_with(|| ArtistAcc {
                id: ar.id.clone(),
                name: ar.name.clone(),
                cover: ar.cover_template().or_else(|| t.cover_template()).map(str::to_owned),
                seen: HashSet::new(),
                tracks: Vec::new(),
            });
            if entry.seen.insert(t.id.clone()) {
                entry.tracks.push(t.clone());
            }
        }
    }

    let mut albums: Vec<AlbumGroup> = by_album
        .into_values()
        .map(|g| {
            let total_secs: u64 = g.tracks.iter().filter_map(|t| t.duration_ms).sum::<u64>() / 1000;
            AlbumGroup { id: g.id, title: g.title, artist: g.artist, year: g.year, cover: g.cover, total_secs, tracks: g.tracks.into() }
        })
        .collect();
    albums.sort_by(|a, b| b.tracks.len().cmp(&a.tracks.len()).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase())));

    let mut artists: Vec<ArtistGroup> = by_artist
        .into_values()
        .map(|g| {
            let total_secs: u64 = g.tracks.iter().filter_map(|t| t.duration_ms).sum::<u64>() / 1000;
            ArtistGroup { id: g.id, name: g.name, cover: g.cover, total_secs, tracks: g.tracks.into() }
        })
        .collect();
    artists.sort_by(|a, b| b.tracks.len().cmp(&a.tracks.len()).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));

    (albums, artists)
}

fn queue_ids(s: &State) -> (Vec<String>, Vec<String>) {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut active = Vec::new();
    let mut failed = Vec::new();
    for id in s.download_order.iter().chain(s.downloads.keys()) {
        if !seen.insert(id.as_str()) {
            continue;
        }
        match s.downloads.get(id) {
            Some(DownloadState::Downloading) => active.push(id.clone()),
            Some(DownloadState::Failed) => failed.push(id.clone()),
            _ => {}
        }
    }
    (active, failed)
}

fn action_icon_btn(key: &'static str, ic: &'static rune::Icon, col: rune::Color, tip: &str) -> El {
    let sz = if kit::is_mobile() { 38.0 } else { 36.0 };
    let r = sz * 0.5;
    row()
        .key(key)
        .role("button")
        .label(tip)
        .help(tip)
        .w(sz)
        .h(sz)
        .radius(r)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .child(crate::ui::design::surface_glass_layer(crate::graphics::SurfaceGlass::Control, r, 0.0, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r)
        .child(icon(ic, 16.5).color(col))
}

fn pill_btn(key: &'static str, ic: &'static rune::Icon, text: &str, primary: bool, expand: bool) -> El {
    let h = if kit::is_mobile() { 38.0 } else { 36.0 };
    let r = h * 0.5;
    let kind = if primary { crate::graphics::SurfaceGlass::ControlActive } else { crate::graphics::SurfaceGlass::Control };
    let fg = th::text();
    let mut b = row()
        .key(key)
        .role("button")
        .label(text)
        .h(h)
        .px(16.0)
        .gap(7.0)
        .radius(r)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .child(crate::ui::design::surface_glass_layer(kind, r, if primary { 0.22 } else { 0.0 }, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .glow_press(r)
        .child(icon(ic, 15.0).color(fg))
        .child(label(text, TextStyle::new(13.5, 600.0).family(th::SANS).lh(17.0), fg));
    if expand {
        b = b.grow(1.0).min_w(0.0);
    }
    b
}

#[expect(clippy::too_many_arguments, reason = "shared builder for downloaded album/artist rows")]
fn group_row(s: &State, key: String, title: String, subtitle: String, cover: Option<&str>, round: bool, page: Option<Page>, tracks: Arc<[Track]>, load_art: bool) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let cov = if mobile { 52.0 } else { 46.0 };
    let cov_r = if round { cov * 0.5 } else { crate::ui::design::cover_r_sm() };
    let h = if mobile { 68.0 } else { 60.0 };
    let btn_sz = if mobile { 36.0 } else { 34.0 };
    let play_tracks = Arc::clone(&tracks);
    let del_tracks = tracks;

    let play_btn = row()
        .key(format!("{key}-play"))
        .role("button")
        .label(S::Play.get(lang))
        .help(S::Play.get(lang))
        .w(btn_sz)
        .h(btn_sz)
        .radius(btn_sz * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .glow_press(btn_sz * 0.5)
        .on_press(move |s: &mut State| {
            s.play_queue(play_tracks.to_vec(), 0, Source::Manual);
        })
        .child(icon(&icons::PLAY, 15.5).color(th::text2()));

    let del_btn = row()
        .key(format!("{key}-del"))
        .role("button")
        .label(S::DeleteDownload.get(lang))
        .help(S::DeleteDownload.get(lang))
        .w(btn_sz)
        .h(btn_sz)
        .radius(btn_sz * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .hov(th::rgba(0xf05252, 0.14))
        .glow_press(btn_sz * 0.5)
        .on_press(move |s: &mut State| {
            s.ask_delete_downloads(del_tracks.to_vec());
        })
        .child(icon(&icons::TRASH, 16.0).color(th::text3()));

    let title_style = if mobile { TextStyle::new(15.5, 580.0).family(th::SANS).lh(20.0) } else { th::BODY_M };
    let sub_style = if mobile { TextStyle::new(13.0, 430.0).family(th::SANS).lh(17.0) } else { th::SMALL };
    let art = if load_art { kit::cover_sm(s, cover, cov, cov_r) } else { kit::cover_placeholder(cov, cov_r) };

    let mut r = row()
        .key(key)
        .role("button")
        .label(title.as_str())
        .w_full()
        .h(h)
        .px(if mobile { 0.0 } else { kit::ROW_PAD })
        .gap(if mobile { 12.0 } else { 14.0 })
        .radius(crate::ui::design::row_r())
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .press(th::glass_press())
        .child(art)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .justify_center()
                .child(label(title, title_style, th::text()).truncate().min_w(0.0))
                .child(label(subtitle, sub_style, th::text2()).truncate().min_w(0.0)),
        )
        .child(play_btn)
        .child(del_btn);

    if let Some(target) = page {
        r = r.on_press(move |s: &mut State| s.go(target.clone()));
    }
    r
}

fn queue_item_row(s: &State, id: &str, active: bool, load_art: bool) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let track = s.downloaded_tracks.get(id).cloned();
    let title = track
        .as_ref()
        .map(Track::full_title)
        .or_else(|| s.download_titles.get(id).cloned())
        .unwrap_or_else(|| if lang == Lang::Ru { format!("Трек #{id}") } else { format!("Track #{id}") });
    let artist = track.as_ref().map(Track::artists_line).unwrap_or_default();
    let why = (!active).then(|| s.download_why(id)).flatten();
    let status = if active {
        S::DownloadInProgress.get(lang).to_owned()
    } else if let Some(w) = why {
        format!("{} · {w}", S::DownloadFailed.get(lang))
    } else {
        S::DownloadFailed.get(lang).to_owned()
    };
    let sub = if artist.is_empty() { status } else { format!("{artist} · {status}") };
    let h = if mobile { 62.0 } else { 56.0 };
    let cov = if mobile { 46.0 } else { 42.0 };
    let cov_r = crate::ui::design::cover_r_sm();

    let status_el = if active {
        row().w(34.0).h(34.0).center().child(kit::spin(icon(&icons::SPINNER, 16.0).color(th::rgb(0x3dd27f))))
    } else if let Some(tr) = track.clone() {
        let retry_lbl = S::Retry.get(lang);
        row()
            .key(format!("dlq-retry-{id}"))
            .role("button")
            .label(retry_lbl)
            .help(retry_lbl)
            .w(34.0)
            .h(34.0)
            .radius(17.0)
            .center()
            .cursor(Cursor::Pointer)
            .fill(th::rgba(0x3dd27f, 0.14))
            .hov(th::rgba(0x3dd27f, 0.24))
            .glow_press(17.0)
            .on_press(move |s: &mut State| s.ask_download(vec![tr.clone()]))
            .child(icon(&icons::DOWNLOAD, 15.5).color(th::rgb(0x3dd27f)))
    } else {
        row().w(34.0).h(34.0).center().child(icon(&icons::ALERT, 16.0).color(th::rgb(0xf07c7c)))
    };

    let cancel_id = id.to_owned();
    let cancel_lbl = S::Cancel.get(lang);
    let cancel_btn = row()
        .key(format!("dlq-cancel-{id}"))
        .role("button")
        .label(cancel_lbl)
        .help(cancel_lbl)
        .w(32.0)
        .h(32.0)
        .radius(16.0)
        .center()
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .glow_press(16.0)
        .on_press(move |s: &mut State| s.cancel_single_download(&cancel_id))
        .child(icon(&icons::CLOSE, 15.0).color(th::text3()));

    let art = if load_art { kit::cover_sm(s, track.as_ref().and_then(Track::cover_template), cov, cov_r) } else { kit::cover_placeholder(cov, cov_r) };

    row()
        .key(format!("dlq-{id}"))
        .w_full()
        .h(h)
        .px(if mobile { 0.0 } else { kit::ROW_PAD })
        .gap(10.0)
        .radius(crate::ui::design::row_r())
        .continuous_corners()
        .items_center()
        .child(art)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .justify_center()
                .child(label(title, if mobile { TextStyle::new(15.0, 540.0).family(th::SANS).lh(19.0) } else { th::BODY_M }, th::text()).truncate().min_w(0.0))
                .child(label(sub, th::SMALL, if active { th::text2() } else { th::rgb(0xf07c7c) }).truncate().min_w(0.0)),
        )
        .child(status_el)
        .child(cancel_btn)
}

pub(super) fn downloads(s: &State, w: f32) -> El {
    let lang = s.lang;
    let p = s.pal();
    let mobile = kit::is_mobile();
    let groups = cached_downloaded_groups(s);
    let total_done = groups.done_tracks.len();
    let total_secs = groups.total_secs;
    let (active_ids, failed_ids) = queue_ids(s);
    let queue_count = active_ids.len() + failed_ids.len();
    let tab = if s.library.dl_manager_tab == DownloadManagerTab::Queue && queue_count == 0 { DownloadManagerTab::Tracks } else { s.library.dl_manager_tab };

    let summary_text = if !active_ids.is_empty() {
        if total_done > 0 {
            format!("{}: {} · {}", S::DownloadInProgress.get(lang), active_ids.len(), lang.tracks(total_done))
        } else {
            format!("{}: {}", S::DownloadInProgress.get(lang), active_ids.len())
        }
    } else if total_done == 0 {
        if lang == Lang::Ru {
            "Треки, сохранённые для прослушивания офлайн".to_owned()
        } else {
            "Tracks saved for offline listening".to_owned()
        }
    } else if total_secs >= 60 {
        format!("{} · {}", lang.tracks(total_done), format_listen_hours(total_secs, lang))
    } else {
        lang.tracks(total_done)
    };

    let mut right_actions = row().gap(8.0).items_center();
    if total_done > 0 && !mobile {
        let play_tracks = Arc::clone(&groups.done_tracks);
        let shuf_tracks = Arc::clone(&groups.done_tracks);
        right_actions = right_actions
            .child(kit::play_circle_btn("dlm-play-all", false, 36.0, false, S::Play.get(lang)).on_press(move |s: &mut State| {
                let pool = if s.library.dl_manager_tab == DownloadManagerTab::Tracks && !s.library.downloaded_shown.borrow().is_empty() {
                    s.library.downloaded_shown.borrow().clone()
                } else {
                    play_tracks.to_vec()
                };
                s.play_all(pool, false);
            }))
            .child(action_icon_btn("dlm-shuffle-all", &icons::SHUFFLE, th::text2(), S::Shuffle.get(lang)).on_press(move |s: &mut State| {
                let pool = if s.library.dl_manager_tab == DownloadManagerTab::Tracks && !s.library.downloaded_shown.borrow().is_empty() {
                    s.library.downloaded_shown.borrow().clone()
                } else {
                    shuf_tracks.to_vec()
                };
                s.play_all(pool, true);
            }));
    }
    if !active_ids.is_empty() {
        right_actions =
            right_actions.child(action_icon_btn("dlm-cancel", &icons::CLOSE, th::rgb(0xff6b5e), S::Cancel.get(lang)).on_press(|s: &mut State| s.cancel_active_downloads()));
    }
    if !mobile && !cfg!(target_os = "android") {
        right_actions = right_actions
            .child(action_icon_btn("dlm-folder", &icons::FOLDER, th::text2(), S::OpenDownloads.get(lang)).on_press(|s: &mut State, tx: &mut rune::Tx| s.open_download_folder(tx)));
    }
    if total_done > 0 || !failed_ids.is_empty() {
        right_actions = right_actions.child(action_icon_btn("dlm-clear", &icons::TRASH, th::text2(), S::ClearDownloadHistory.get(lang)).on_press(|s: &mut State| {
            if !s.downloaded_tracks.is_empty() {
                let list = s.downloaded_list();
                if !list.is_empty() {
                    s.ask_delete_downloads(list);
                } else {
                    s.clear_download_history();
                }
            } else {
                s.clear_download_history();
            }
        }));
    }

    let mut visible_tabs: Vec<(DownloadManagerTab, usize)> =
        vec![(DownloadManagerTab::Tracks, total_done), (DownloadManagerTab::Albums, groups.albums.len()), (DownloadManagerTab::Artists, groups.artists.len())];
    if queue_count > 0 {
        visible_tabs.push((DownloadManagerTab::Queue, queue_count));
    }

    let tabs: Vec<(El, f32)> = visible_tabs
        .iter()
        .map(|&(t, count)| {
            let name = tab_label(t, lang);
            let n = (count > 0).then_some(count);
            let tw = kit::tab_pill_w(name, n);
            let btn = kit::tab_pill_with_w(format!("dlm-tab-{t:?}"), name, n, tab == t, tw).on_press(move |s: &mut State| {
                s.library.dl_manager_tab = t;
                s.reset_scroll_key("downloads");
            });
            (btn, tw)
        })
        .collect();
    let active_idx = visible_tabs.iter().position(|&(t, _)| t == tab).unwrap_or(0);
    let grp_h = if mobile { 68.0 } else { 60.0 };

    let active_banner = (queue_count > 0 && tab != DownloadManagerTab::Queue).then(|| {
        let act = s.download_activity;
        let done = act.map_or(0, |a| a.done);
        let total = act.map_or(queue_count, |a| (a.done + a.active + a.failed).max(1));
        let frac = if !active_ids.is_empty() { (done as f32 / total as f32).clamp(0.04, 1.0) } else { 1.0 };
        let title_str = if !active_ids.is_empty() {
            if lang == Lang::Ru { format!("Скачивается {done} из {total}") } else { format!("Downloading {done} of {total}") }
        } else if lang == Lang::Ru {
            format!("Ошибки загрузки: {}", failed_ids.len())
        } else {
            format!("Failed downloads: {}", failed_ids.len())
        };
        let sub_str = if !failed_ids.is_empty() && !active_ids.is_empty() {
            if lang == Lang::Ru { format!("Ошибок: {} · Открыть очередь", failed_ids.len()) } else { format!("Failed: {} · Open queue", failed_ids.len()) }
        } else if lang == Lang::Ru {
            "Нажмите, чтобы управлять очередью".to_owned()
        } else {
            "Click to manage queue".to_owned()
        };
        let lead = if !active_ids.is_empty() { kit::spin(icon(&icons::SPINNER, 17.0).color(th::rgb(0x3dd27f))) } else { icon(&icons::ALERT, 17.0).color(th::rgb(0xf07c7c)) };
        let mut head_row = row().w_full().gap(10.0).items_center().child(lead).child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.5)
                .child(label(title_str, th::BODY_M, th::text()).truncate().min_w(0.0))
                .child(label(sub_str, th::SMALL, th::text3()).truncate().min_w(0.0)),
        );
        if !failed_ids.is_empty() {
            let retry_lbl = S::Retry.get(lang);
            head_row = head_row.child(
                row()
                    .key("dlm-banner-retry")
                    .role("button")
                    .label(retry_lbl)
                    .h(30.0)
                    .px(12.0)
                    .radius(15.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .fill(th::rgba(0x3dd27f, 0.16))
                    .hov(th::rgba(0x3dd27f, 0.26))
                    .glow_press(15.0)
                    .on_press(|s: &mut State| s.retry_failed_downloads())
                    .child(label(retry_lbl, TextStyle::new(12.5, 600.0).family(th::SANS).lh(15.0), th::rgb(0x3dd27f))),
            );
        }
        let mut banner = col()
            .key("dlm-active-banner")
            .w_full()
            .px(14.0)
            .py(12.0)
            .gap(8.0)
            .radius(16.0)
            .continuous_corners()
            .fill(th::glass_fill())
            .hov(th::glass_hover())
            .cursor(Cursor::Pointer)
            .on_press(|s: &mut State| {
                s.library.dl_manager_tab = DownloadManagerTab::Queue;
                s.reset_scroll_key("downloads");
            })
            .child(head_row);
        if !active_ids.is_empty() {
            banner = banner.child(el().w_full().h(3.5).radius(2.0).fill(th::veil(0.10)).child(el().w_frac(frac).h(3.5).radius(2.0).fill(th::rgb(0x3dd27f))));
        }
        banner
    });

    let top_block = if mobile {
        let tab_strip = kit::tab_strip("dlm-tabs", tabs, active_idx);
        let mut head_col = col().key("dlm-top-m").w_full().gap(12.0).child(
            row().key("dlm-head-m").w_full().gap(12.0).items_center().child(label(summary_text, th::BODY, th::text2()).grow(1.0).min_w(0.0).truncate()).child(right_actions),
        );
        if total_done > 0 {
            let play_tracks = Arc::clone(&groups.done_tracks);
            let shuf_tracks = Arc::clone(&groups.done_tracks);
            head_col = head_col.child(
                row()
                    .key("dlm-play-row-m")
                    .w_full()
                    .gap(10.0)
                    .child(pill_btn("dlm-play-m", &icons::PLAY, S::Play.get(lang), true, true).on_press(move |s: &mut State| {
                        let pool = if s.library.dl_manager_tab == DownloadManagerTab::Tracks && !s.library.downloaded_shown.borrow().is_empty() {
                            s.library.downloaded_shown.borrow().clone()
                        } else {
                            play_tracks.to_vec()
                        };
                        s.play_all(pool, false);
                    }))
                    .child(pill_btn("dlm-shuf-m", &icons::SHUFFLE, S::Shuffle.get(lang), false, true).on_press(move |s: &mut State| {
                        let pool = if s.library.dl_manager_tab == DownloadManagerTab::Tracks && !s.library.downloaded_shown.borrow().is_empty() {
                            s.library.downloaded_shown.borrow().clone()
                        } else {
                            shuf_tracks.to_vec()
                        };
                        s.play_all(pool, true);
                    })),
            );
        }
        head_col.children(active_banner).child(tab_strip)
    } else {
        let tab_track = kit::tab_track("dlm-tabs", tabs, active_idx);
        let compact_head = w < 1140.0 || (queue_count > 0 && w < 1240.0);
        let head = if compact_head {
            col()
                .key("dlm-head")
                .w_full()
                .gap(12.0)
                .child(row().w_full().gap(12.0).items_center().child(label(summary_text, th::BODY, th::text2()).grow(1.0).min_w(0.0).truncate()).child(right_actions))
                .child(tab_track)
        } else {
            row()
                .key("dlm-head")
                .w_full()
                .gap(16.0)
                .items_center()
                .child(tab_track)
                .child(label(summary_text, th::SMALL, th::text2()).grow(1.0).min_w(0.0).truncate())
                .child(right_actions)
        };
        col().key("dlm-top-d").w_full().gap(12.0).child(head).children(active_banner)
    };

    let content = match tab {
        DownloadManagerTab::Tracks => {
            if total_done == 0 {
                kit::empty(&p, Ill::Shelf, S::Nothing.get(lang))
            } else {
                let shown_n = s.ensure_downloaded_shown();
                let q = s.library.filter.text.trim().to_owned();
                let input = text_input(&s.library.filter, th::BODY)
                    .key("dlm-search")
                    .single_line()
                    .grow(1.0)
                    .min_w(0.0)
                    .color(th::text())
                    .placeholder(S::SearchTrack.get(lang), th::text3())
                    .caret(s.caret_color(s.library.filter.focused, p.accent), p.accent.alpha(0.30))
                    .on_edit(|s: &mut State| &mut s.library.filter);
                let clear = (!q.is_empty()).then(|| kit::search_clear("dlm-search-clear", lang).on_press(|s: &mut State| s.library.filter.clear()));
                let field = kit::search_field("dlm-search-field", crate::ui::design::input_h(), input, clear);
                let sort_open = s.popover_open && matches!(s.popover, Some(Popover::LibSort { .. }));
                let sort_now = (s.library.dl_sort != TrackSort::Original).then(|| s.library.dl_sort.name().get(lang));
                let sort_btn = kit::sort_button("dlm-sort", s, sort_now, sort_open).on_press(|s: &mut State| {
                    s.open_popover(Popover::LibSort { anchor: "dlm-sort".into() });
                });
                let search_row = if mobile {
                    row().key("dlm-tr-bar").w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0)).child(sort_btn)
                } else {
                    row().key("dlm-tr-bar").w_full().gap(8.0).items_center().child(field.w(280.0)).child(sort_btn)
                };
                let mut tr_col = col().w_full().gap(12.0).child(search_row);
                if let Some(chips) = dl_filter_bar(s, &groups.done_tracks) {
                    tr_col = tr_col.child(chips);
                }
                let list = if shown_n == 0 {
                    kit::empty(&p, Ill::Lens, S::NoResults.get(lang))
                } else {
                    track_list_with_header("dlm-tracks-rows", shown_n, ListSrc::Downloads, Some(lang), false)
                };
                tr_col.child(list)
            }
        }
        DownloadManagerTab::Albums => {
            if groups.albums.is_empty() {
                kit::empty(&p, Ill::Shelf, S::Nothing.get(lang))
            } else {
                let key = "dlm-albums-list";
                let n = groups.albums.len();
                let items = Arc::clone(&groups.albums);
                let key_items = Arc::clone(&items);
                kit::bleed(
                    col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            grp_h,
                            move |_s: &State, i: usize| Cow::Owned(format!("dlm-alb-{}-{i}", key_items[i].id)),
                            move |s: &State, i: usize| {
                                let g = &items[i];
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                let mut parts = vec![g.artist.clone(), lang.tracks(g.tracks.len())];
                                if g.total_secs >= 60 {
                                    parts.push(format_listen_hours(g.total_secs, lang));
                                } else if let Some(y) = g.year {
                                    parts.push(y.to_string());
                                }
                                let sub = facts_line(parts);
                                let page = (!g.id.is_empty()).then_some(Page::Album(g.id.clone()));
                                group_row(s, format!("dlm-alb-{}-{i}", g.id), g.title.clone(), sub, g.cover.as_deref(), false, page, Arc::clone(&g.tracks), load)
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range)),
                )
            }
        }
        DownloadManagerTab::Artists => {
            if groups.artists.is_empty() {
                kit::empty(&p, Ill::Shelf, S::Nothing.get(lang))
            } else {
                let key = "dlm-artists-list";
                let n = groups.artists.len();
                let items = Arc::clone(&groups.artists);
                let key_items = Arc::clone(&items);
                kit::bleed(
                    col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            grp_h,
                            move |_s: &State, i: usize| {
                                let g = &key_items[i];
                                Cow::Owned(format!("dlm-art-{}", if g.id.is_empty() { g.name.as_str() } else { g.id.as_str() }))
                            },
                            move |s: &State, i: usize| {
                                let g = &items[i];
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                let mut parts = vec![lang.tracks(g.tracks.len())];
                                if g.total_secs >= 60 {
                                    parts.push(format_listen_hours(g.total_secs, lang));
                                }
                                let sub = facts_line(parts);
                                let rkey = format!("dlm-art-{}", if g.id.is_empty() { g.name.as_str() } else { g.id.as_str() });
                                let page = (!g.id.is_empty()).then_some(Page::Artist(g.id.clone()));
                                group_row(s, rkey, g.name.clone(), sub, g.cover.as_deref(), true, page, Arc::clone(&g.tracks), load)
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range)),
                )
            }
        }
        DownloadManagerTab::Queue => {
            if active_ids.is_empty() && failed_ids.is_empty() {
                let empty_msg = match lang {
                    Lang::Ru => "Активных загрузок нет",
                    Lang::En => "No active downloads",
                };
                kit::empty(&p, Ill::Shelf, empty_msg)
            } else {
                let mut wrap = col().w_full().gap(10.0);
                if let Some(act) = s.download_activity
                    && act.active > 0
                {
                    let total = (act.done + act.active + act.failed).max(1);
                    let frac = (act.done as f32 / total as f32).clamp(0.02, 1.0);
                    let prog_label = format!("{} / {}", act.done, total);
                    wrap = wrap.child(
                        col()
                            .key("dlm-prog-strip")
                            .w_full()
                            .gap(6.0)
                            .child(row().w_full().items_center().child(label(S::DownloadInProgress.get(lang), th::SMALL, th::text2()).grow(1.0)).child(label(
                                prog_label,
                                th::TIME,
                                th::text3(),
                            )))
                            .child(el().w_full().h(4.0).radius(2.0).fill(th::veil(0.10)).child(el().w_frac(frac).h(4.0).radius(2.0).fill(th::rgb(0x3dd27f)))),
                    );
                }
                if !failed_ids.is_empty() {
                    let retry_txt =
                        if lang == Lang::Ru { format!("Повторить ошибки ({})", failed_ids.len()) } else { format!("Retry failed ({})", failed_ids.len()) };
                    wrap = wrap.child(
                        row().key("dlm-q-actions").w_full().gap(8.0).child(
                            row()
                                .key("dlm-retry-all")
                                .role("button")
                                .label(retry_txt.as_str())
                                .h(36.0)
                                .px(14.0)
                                .gap(7.0)
                                .radius(18.0)
                                .center()
                                .cursor(Cursor::Pointer)
                                .fill(th::rgba(0x3dd27f, 0.16))
                                .hov(th::rgba(0x3dd27f, 0.25))
                                .glow_press(18.0)
                                .on_press(|s: &mut State| s.retry_failed_downloads())
                                .child(icon(&icons::DOWNLOAD, 15.0).color(th::rgb(0x3dd27f)))
                                .child(label(retry_txt, TextStyle::new(13.0, 600.0).family(th::SANS).lh(16.0), th::rgb(0x3dd27f))),
                        ),
                    );
                }
                let q_h = if mobile { 62.0 } else { 56.0 };
                let q_items: Arc<[(String, bool)]> = active_ids.into_iter().map(|id| (id, true)).chain(failed_ids.into_iter().map(|id| (id, false))).collect();
                let key = "dlm-queue-list";
                let n = q_items.len();
                let key_items = Arc::clone(&q_items);
                let vlist = kit::bleed(
                    col()
                        .key(key)
                        .w_full()
                        .no_scroll_anchor()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            n,
                            q_h,
                            move |_s: &State, i: usize| Cow::Owned(format!("dlq-{}", key_items[i].0)),
                            move |s: &State, i: usize| {
                                let (ref id, active) = q_items[i];
                                let load = visible_row_window(key, 4, 16).contains(&i);
                                queue_item_row(s, id, active, load)
                            },
                        )
                        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range)),
                );
                wrap.child(vlist)
            }
        }
    };

    let amb_tint = if th::light() { th::rgb(0xcfd4e2) } else { th::rgb(0xffffff) };
    let body = col()
        .gap(if mobile { 14.0 } else { 18.0 })
        .mt(if mobile { 2.0 } else { 0.0 })
        .child(page_ambient_wash(w, "dlm-ambient", amb_tint, current_soft_cover(s), if mobile { 200.0 } else { 300.0 }))
        .child(top_block)
        .child(kit::tab_body(format!("dlm-body-{tab:?}"), content));
    kit::scroll_page_live("downloads", body)
}
