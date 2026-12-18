//! List popovers: liked/detail actions, pinned items, download manager, waves, sort, quality, and EQ presets.

use rune::{Cursor, Transition, col, el, icon, row};

use super::Entry;
use crate::app::{
    AlbumSort, ArtistSort, CardMenu, DiscKind, DiscSort, DownloadState, LibTab, Page, PinnedItem, PlaylistSort, Sheet, Source, State, Station, TrackSort, WaveChoice,
};
use crate::i18n::S;
use crate::store::QualityPref;
use crate::theme as th;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, ListSrc, label, menu_row},
    np_icons, settings,
};

pub(super) fn liked_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let tracks = s.library.tracks.get().map_or(&[][..], Vec::as_slice);
    let mut out: Vec<Entry> = Vec::new();
    let group = |out: &mut Vec<Entry>| {
        if !out.is_empty() && !matches!(out.last(), Some(Entry::Divider)) {
            out.push(Entry::Divider);
        }
    };
    if !tracks.is_empty() {
        if kit::is_mobile() {
            let sort_lbl = match lang {
                crate::i18n::Lang::Ru => format!("Сортировка: {}", s.library.sort.name().get(lang)),
                crate::i18n::Lang::En => format!("Sort: {}", s.library.sort.name().get(lang)),
            };
            out.push(Entry::Row(menu_row("la-sort", &icons::SORT, &sort_lbl, s.library.sort != TrackSort::Original).on_press(|s: &mut State| {
                s.open_popover(crate::app::Popover::LibSort { anchor: "lib-more".into() });
            })));
            group(&mut out);
        }
        out.push(Entry::Row(menu_row("la-wave", &icons::SPARKLE, S::WaveByCollection.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            let title = S::LikedTracks.get(s.lang).to_owned();
            s.start_station(&Station::Collection, &title);
        })));
        out.push(Entry::Row(menu_row("la-shuffle", &icons::SHUFFLE, S::Shuffle.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            let list = s.list(ListSrc::Liked);
            s.play_all(list, true);
        })));
        let (_, dl_active, _) = s.download_progress_of(tracks);
        let settled = s.downloads_settled(tracks);
        let any_kept = tracks.iter().any(|t| matches!(s.downloads.get(&t.id), Some(DownloadState::Done)));
        if dl_active > 0 {
            let cancel_lbl = match lang {
                crate::i18n::Lang::Ru => "Отменить скачивание",
                crate::i18n::Lang::En => "Cancel download",
            };
            out.push(Entry::Row(menu_row("la-dl-cancel", &icons::CLOSE, cancel_lbl, false).on_press(|s: &mut State| {
                s.close_popover();
                s.cancel_active_downloads();
            })));
        } else if !settled {
            out.push(Entry::Row(menu_row("la-download", &icons::DOWNLOAD, S::DownloadAllLiked.get(lang), false).on_press(|s: &mut State| {
                s.close_popover();
                let list = s.library.tracks.get().cloned().unwrap_or_default();
                s.ask_download(list);
            })));
        }
        if settled || any_kept {
            out.push(Entry::Row(menu_row("la-undownload", &icons::TRASH, S::DeleteDownload.get(lang), false).on_press(|s: &mut State| {
                s.close_popover();
                let list: Vec<_> =
                    s.library.tracks.get().map_or(&[][..], Vec::as_slice).iter().filter(|t| matches!(s.downloads.get(&t.id), Some(DownloadState::Done))).cloned().collect();
                s.ask_delete_downloads(list);
            })));
        }
        group(&mut out);
        out.push(Entry::Row(menu_row("la-next", &icons::QUEUE_NEXT, S::PlayAllNext.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            let list = s.list(ListSrc::Liked);
            s.queue_many(list, true);
        })));
        out.push(Entry::Row(menu_row("la-queue", &icons::QUEUE_ADD, S::AddToQueue.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            let list = s.list(ListSrc::Liked);
            s.queue_many(list, false);
        })));
    }
    group(&mut out);
    let pinned = s.is_page_pinned(&Page::Library);
    let (pin_ic, pin_lbl) = if pinned { (&icons::PIN_OFF, S::Unpin) } else { (&icons::PIN, S::Pin) };
    out.push(Entry::Row(menu_row("la-pin", pin_ic, pin_lbl.get(lang), pinned).on_press(|s: &mut State| {
        s.close_popover();
        let title = S::Liked.get(s.lang).to_owned();
        let cover = s.library.liked_cover.clone();
        s.toggle_pin_item(PinnedItem { page: Page::Library, title, cover, artist: false });
    })));
    if let Some(link) = s.liked_link() {
        out.push(Entry::Row(menu_row("la-share", &icons::COPY, S::CopyLink.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            tx.copy(link.clone());
            let text = s.tr(S::LinkCopied);
            s.toast(text);
        })));
    }
    out
}

pub(super) fn card_entries(s: &State, item: &CardMenu) -> Vec<Entry> {
    let lang = s.lang;
    let mut out: Vec<Entry> = Vec::new();
    let group = |out: &mut Vec<Entry>| {
        if !out.is_empty() && !matches!(out.last(), Some(Entry::Divider)) {
            out.push(Entry::Divider);
        }
    };
    match &item.page {
        Page::Album(id) => {
            let (id, title) = (id.clone(), item.title.clone());
            out.push(Entry::Row(menu_row("card-play", &icons::PLAY, S::Play.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.play_album(&id, &title);
            })));
        }
        Page::Playlist(uid, kind) => {
            let (uid, kind, title) = (*uid, *kind, item.title.clone());
            out.push(Entry::Row(menu_row("card-play", &icons::PLAY, S::Play.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.play_playlist(uid, kind, &title);
            })));
        }
        _ => {}
    }
    if let Some(station) = item.station.clone() {
        let wave_label = match &station {
            Station::Artist(_) => S::WaveByArtist,
            Station::Album(_) => S::WaveByRelease,
            Station::Track(_) => S::WaveByTrack,
            Station::Collection => S::WaveByCollection,
        };
        let name = item.title.clone();
        out.push(Entry::Row(menu_row("card-wave", &icons::SPARKLE, wave_label.get(lang), false).on_press(move |s: &mut State| {
            s.close_popover();
            s.start_station(&station, &name);
        })));
    }
    group(&mut out);
    if let Some(like_key) = item.like_key.clone() {
        let liked = s.is_item_liked(&like_key);
        let (ic, lbl) = if liked { (&icons::HEART_FILL, S::RemoveFromCollection) } else { (&icons::HEART, S::AddToCollection) };
        out.push(Entry::Row(menu_row("card-like", ic, lbl.get(lang), false).on_press(move |s: &mut State| {
            s.close_popover();
            s.toggle_item_like(&like_key);
        })));
    }
    let pinned = s.is_page_pinned(&item.page);
    let pin_item = PinnedItem { page: item.page.clone(), title: item.title.clone(), cover: item.cover.clone(), artist: matches!(item.page, Page::Artist(_)) };
    let (pin_ic, pin_lbl) = if pinned { (&icons::PIN_OFF, S::Unpin) } else { (&icons::PIN, S::Pin) };
    out.push(Entry::Row(menu_row("card-pin", pin_ic, pin_lbl.get(lang), pinned).on_press(move |s: &mut State| {
        s.close_popover();
        s.toggle_pin_item(pin_item.clone());
    })));
    if let Some(link) = item.link.clone() {
        group(&mut out);
        out.push(Entry::Row(menu_row("card-share", &icons::COPY, S::CopyLink.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            tx.copy(link.clone());
            let text = s.tr(S::LinkCopied);
            s.toast(text);
        })));
    }
    out
}

pub(super) fn action_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let d = &s.detail;
    let mut out: Vec<Entry> = Vec::new();
    let group = |out: &mut Vec<Entry>| {
        if !out.is_empty() && !matches!(out.last(), Some(Entry::Divider)) {
            out.push(Entry::Divider);
        }
    };
    if !d.tracks.is_empty() {
        let download_tracks: &[ym_api::Track] = if d.is_artist {
            match &d.all_tracks {
                crate::app::Load::Ready(tracks) => tracks.as_slice(),
                _ => &[],
            }
        } else {
            &d.tracks
        };
        let (_, dl_active, _) = s.download_progress_of(download_tracks);
        let downloaded = s.downloads_settled(download_tracks);
        if dl_active > 0 {
            let cancel_lbl = match lang {
                crate::i18n::Lang::Ru => "Отменить скачивание",
                crate::i18n::Lang::En => "Cancel download",
            };
            out.push(Entry::Row(menu_row("da-dl-cancel", &icons::CLOSE, cancel_lbl, false).on_press(|s: &mut State| {
                s.close_popover();
                s.cancel_active_downloads();
            })));
        } else {
            let (ic, name) = if downloaded { (&icons::TRASH, S::DeleteDownload) } else { (&icons::DOWNLOAD, S::DownloadAll) };
            out.push(Entry::Row(menu_row("da-download", ic, name.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                if downloaded {
                    s.delete_detail_downloads();
                } else {
                    s.download_detail();
                }
            })));
        }
        out.push(Entry::Row(menu_row("da-next", &icons::QUEUE_NEXT, S::PlayAllNext.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            let list = s.detail.tracks.clone();
            s.queue_many(list, true);
        })));
        out.push(Entry::Row(menu_row("da-queue", &icons::QUEUE_ADD, S::AddToQueue.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            let list = s.detail.tracks.clone();
            s.queue_many(list, false);
        })));
    }
    if d.like_key.is_some() || d.page.is_some() {
        group(&mut out);
    }
    if let Some(key) = &d.like_key {
        let liked = s.is_item_liked(key);
        let (ic, name) = if liked { (&icons::HEART_FILL, S::RemoveFromCollection) } else { (&icons::HEART, S::AddToCollection) };
        out.push(Entry::Row(menu_row("da-like", ic, name.get(lang), false).on_press(|s: &mut State| {
            s.close_popover();
            s.toggle_detail_like();
        })));
    }
    if d.page.is_some() {
        let pin_on = s.detail_is_pinned();
        let (ic, name) = if pin_on { (&icons::PIN_OFF, S::Unpin) } else { (&icons::PIN, S::Pin) };
        out.push(Entry::Row(menu_row("da-pin", ic, name.get(lang), pin_on).on_press(|s: &mut State| {
            s.close_popover();
            s.toggle_detail_pin();
        })));
    }
    if d.artist.is_some() || d.link.is_some() {
        group(&mut out);
    }
    if let Some(id) = d.artist.clone() {
        out.push(Entry::Row(menu_row("da-artist", &icons::USER, S::GoToArtist.get(lang), false).on_press(move |s: &mut State| {
            s.close_popover();
            s.go(Page::Artist(id.clone()));
        })));
    }
    if let Some(link) = d.link.clone() {
        out.push(Entry::Row(menu_row("da-share", &icons::COPY, S::CopyLink.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            tx.copy(link.clone());
            let text = s.tr(S::LinkCopied);
            s.toast(text);
        })));
    }
    if let Some((uid, kind)) = s.open_own_playlist() {
        group(&mut out);
        out.push(Entry::Row(menu_row("da-rename", &icons::EDIT, S::Rename.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.ask_rename_playlist(uid, kind);
            tx.focus_when_shown("name-field", false);
        })));
        let private = d.playlist_private;
        let mobile = kit::is_mobile();
        let accent = s.pal().accent;
        let label_text = S::PrivatePlaylist.get(lang);
        let (sw_w, sw_h, knob) = if mobile { (40.0, 24.0, 18.0) } else { (34.0, 20.0, 16.0) };
        let switch_track = row()
            .w(sw_w)
            .h(sw_h)
            .px(if mobile { 3.0 } else { 2.0 })
            .radius(sw_h * 0.5)
            .items_center()
            .fill(if private { accent } else { th::veil(0.20) })
            .child(el().w(knob).h(knob).radius(knob * 0.5).fill(th::rgb(0xffffff)).offset(if private { sw_w - knob - if mobile { 6.0 } else { 4.0 } } else { 0.0 }, 0.0));
        let row_r = if mobile { 13.0 } else { 11.0 };
        let label_style = if mobile { rune::TextStyle::new(15.5, 480.0).family(th::SANS).lh(21.0) } else { th::BODY };
        let toggle_row = row()
            .key("da-private")
            .role("switch")
            .label(label_text)
            .checked(private)
            .w_full()
            .h(kit::menu_row_h())
            .px(if mobile { 14.0 } else { 11.0 })
            .gap(if mobile { 14.0 } else { 10.0 })
            .radius(row_r)
            .items_center()
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(row_r)
            .on_press(move |s: &mut State| s.toggle_playlist_visibility(uid, kind))
            .child(icon(&icons::LOCK, if mobile { 20.0 } else { 16.0 }).color(th::text2()))
            .child(label(label_text, label_style, th::text()).grow(1.0).min_w(0.0).truncate())
            .child(switch_track);
        out.push(Entry::Row(toggle_row));
        out.push(Entry::Row(menu_row("da-delete", &icons::TRASH, S::DeletePlaylist.get(lang), false).on_press(move |s: &mut State| s.ask_delete_playlist(uid, kind))));
    }
    let artist_info = d.is_artist && (!d.links.is_empty() || d.donation.is_some());
    if !d.facts.is_empty() || artist_info {
        group(&mut out);
        let name = match d.page {
            Some(Page::Artist(_)) => S::AboutArtist,
            Some(Page::Album(_)) => S::AboutAlbum,
            Some(Page::Playlist(..)) => S::AboutPlaylist,
            _ => S::Details,
        };
        out.push(Entry::Row(menu_row("da-about", &icons::INFO, name.get(lang), false).on_press(|s: &mut State| s.open_sheet(Sheet::Page))));
    }
    if let Some(url) = d.donation.clone().filter(|_| d.is_artist) {
        out.push(Entry::Row(menu_row("da-donate", &icons::HEART, S::SupportArtist.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            let _ = tx.open_url(&url);
        })));
    }
    out
}

pub(super) fn pinned_entries(s: &State, item: &PinnedItem) -> Vec<Entry> {
    let lang = s.lang;
    let key = item.key();
    let title = item.title.clone();
    let mut out: Vec<Entry> = Vec::new();
    match &item.page {
        Page::Album(id) => {
            let id_play = id.clone();
            let t_play = title.clone();
            out.push(Entry::Row(menu_row("pinned-play", &icons::PLAY, S::Play.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.play_album(&id_play, &t_play);
            })));
            let station = Station::Album(id.clone());
            let t_wave = title;
            out.push(Entry::Row(menu_row("pinned-wave", &icons::SPARKLE, S::WaveByRelease.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.start_station(&station, &t_wave);
            })));
            let link = format!("https://music.yandex.ru/album/{id}");
            out.push(Entry::Row(menu_row("pinned-share", &icons::COPY, S::CopyLink.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.close_popover();
                tx.copy(link.clone());
                let text = s.tr(S::LinkCopied);
                s.toast(text);
            })));
        }
        Page::Artist(id) => {
            let station = Station::Artist(id.clone());
            let t_wave = title;
            out.push(Entry::Row(menu_row("pinned-wave", &icons::SPARKLE, S::WaveByArtist.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.start_station(&station, &t_wave);
            })));
            let link = format!("https://music.yandex.ru/artist/{id}");
            out.push(Entry::Row(menu_row("pinned-share", &icons::COPY, S::CopyLink.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.close_popover();
                tx.copy(link.clone());
                let text = s.tr(S::LinkCopied);
                s.toast(text);
            })));
        }
        Page::Playlist(uid, kind) => {
            let (uid, kind, t_play) = (*uid, *kind, title);
            out.push(Entry::Row(menu_row("pinned-play", &icons::PLAY, S::Play.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.play_playlist(uid, kind, &t_play);
            })));
        }
        Page::Library => {
            out.push(Entry::Row(menu_row("pinned-wave", &icons::SPARKLE, S::WaveByCollection.get(lang), false).on_press(|s: &mut State| {
                s.close_popover();
                let title = S::LikedTracks.get(s.lang).to_owned();
                s.start_station(&Station::Collection, &title);
            })));
        }
        _ => {}
    }
    if !out.is_empty() {
        out.push(Entry::Divider);
    }
    out.push(Entry::Row(menu_row("pinned-remove", &icons::PIN_OFF, S::Unpin.get(lang), false).on_press(move |s: &mut State| s.remove_pinned(&key))));
    out
}

const SLEEP_STOPS: &[u32] = &[5, 10, 15, 20, 30, 45, 60, 90, 120];

pub(super) fn sleep_timer_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let touch = crate::ui::ds::is_touch();
    let active = s.sleep_timer_active();
    let eot = s.sleep_end_of_track;
    let rem = s.sleep_remaining_mins();
    let accent = s.pal().accent;
    let unit = S::SleepMinShort.get(lang);

    let mut out: Vec<Entry> = Vec::new();
    let mut head = row()
        .key("sl-head")
        .w_full()
        .h(if touch { 40.0 } else { 34.0 })
        .px(12.0)
        .gap(8.0)
        .items_center()
        .child(icon(&icons::MOON, 15.5).color(if active { accent } else { th::text2() }))
        .child(label(S::SleepTimer.get(lang), rune::TextStyle::new(15.0, 680.0).family(th::SANS).lh(19.0), th::text()))
        .child(el().grow(1.0));
    if active {
        let badge_txt = if eot {
            S::SleepEndOfTrack.get(lang).to_owned()
        } else if let Some(m) = rem {
            format!("{m} {unit}")
        } else {
            String::new()
        };
        if !badge_txt.is_empty() {
            head = head.child(label(badge_txt, rune::TextStyle::new(12.0, 620.0).family(th::SANS).lh(15.0), accent));
        }
    }
    out.push(Entry::Head(head));
    out.push(Entry::Divider);

    let row_h = if touch { 46.0 } else { kit::MENU_ROW };
    let row_r = if touch { 12.0 } else { 10.0 };
    let row_px = 12.0;

    if active {
        let off_txt = match lang {
            crate::i18n::Lang::Ru => "Выключить таймер",
            crate::i18n::Lang::En => "Turn off timer",
        };
        let off_col = th::rgb(0xff6b5e);
        out.push(Entry::Row(
            row()
                .key("sl-off")
                .role("button")
                .label(off_txt)
                .w_full()
                .h(row_h)
                .px(row_px)
                .gap(10.0)
                .radius(row_r)
                .items_center()
                .cursor(Cursor::Pointer)
                .hov(off_col.alpha(0.12))
                .glow_press(row_r)
                .on_press(|s: &mut State| {
                    s.close_popover();
                    s.clear_sleep_timer();
                })
                .child(icon(&icons::CLOSE, 16.0).color(off_col))
                .child(label(off_txt, th::BODY_M, off_col).grow(1.0).min_w(0.0).truncate()),
        ));
    }

    out.push(Entry::Row(
        row()
            .key("sl-eot")
            .role("radio")
            .label(S::SleepEndOfTrack.get(lang))
            .checked(eot)
            .w_full()
            .h(row_h)
            .px(row_px)
            .gap(10.0)
            .radius(row_r)
            .items_center()
            .cursor(Cursor::Pointer)
            .fill(if eot { th::veil(0.085) } else { rune::Color::TRANSPARENT })
            .hov(th::glass_hover())
            .glow_press(row_r)
            .on_press(|s: &mut State| {
                s.close_popover();
                s.set_sleep_end_of_track();
            })
            .child(icon(&icons::NOTE, 16.0).color(if eot { accent } else { th::text2() }))
            .child(label(S::SleepEndOfTrack.get(lang), crate::ui::ds::choice_text(eot), if eot { th::text() } else { th::text2() }).grow(1.0).min_w(0.0).truncate())
            .children(eot.then(|| icon(&icons::CHECK, 15.0).color(th::text()))),
    ));

    out.push(Entry::Divider);

    let mut list = col().key("sl-presets").w_full().gap(2.0);
    for &mins in SLEEP_STOPS {
        let on = !eot && rem == Some(mins);
        let text = format!("{mins} {unit}");
        list = list.child(
            row()
                .key(format!("sl-opt-{mins}"))
                .role("radio")
                .label(text.as_str())
                .checked(on)
                .w_full()
                .h(row_h)
                .px(row_px)
                .gap(10.0)
                .radius(row_r)
                .items_center()
                .cursor(Cursor::Pointer)
                .fill(if on { th::veil(0.085) } else { rune::Color::TRANSPARENT })
                .hov(th::glass_hover())
                .glow_press(row_r)
                .on_press(move |s: &mut State| {
                    crate::haptic::tick();
                    s.close_popover();
                    s.set_sleep_minutes(mins);
                })
                .child(label(text, crate::ui::ds::choice_text(on), if on { th::text() } else { th::text2() }).grow(1.0).min_w(0.0))
                .children(on.then(|| icon(&icons::CHECK, 15.0).color(th::text()))),
        );
    }

    let list_h = if touch { 244.0 } else { 216.0 };
    let scroll = col().key("sl-scroll").w_full().h(list_h).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(18.0).child(list);
    out.push(Entry::Block(scroll, list_h));
    out
}

pub(super) fn wave_entries(s: &State, choices: &[WaveChoice]) -> Vec<Entry> {
    choices
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let station = c.station.clone();
            let wname = c.name.clone();
            let on = matches!(&s.player.source, Source::Wave { preset, .. } if station.is(preset)) && s.current().is_some();
            let ic = match station {
                Station::Track(_) => &icons::NOTE,
                Station::Artist(_) => &icons::USER,
                Station::Album(_) => &icons::DISC,
                Station::Collection => &icons::HEART,
            };
            kit::note_menu_w(14.0 + 20.0 + 18.0 + 10.0 + kit::measure_w(&c.kind, th::BODY).ceil() + 14.0 + kit::measure_w(&c.name, th::SMALL).min(150.0).ceil() + 12.0);
            Entry::Row(
                row()
                    .key(format!("pw-{i}"))
                    .role("button")
                    .label(c.kind.as_str())
                    .checked(on)
                    .w_full()
                    .h(kit::MENU_ROW)
                    .px(10.0)
                    .gap(10.0)
                    .items_center()
                    .radius(8.0)
                    .cursor(Cursor::Pointer)
                    .transition(Transition::none())
                    .fill(if on { th::veil(0.08) } else { rune::Color::TRANSPARENT })
                    .hov(th::veil(0.06))
                    .press(th::veil(0.10))
                    .on_press(move |s: &mut State| {
                        s.close_popover();
                        s.start_station(&station, &wname);
                    })
                    .child(icon(ic, 18.0).color(if on { th::text() } else { th::text2() }))
                    .child(label(c.kind.clone(), th::BODY, th::text()))
                    .child(el().grow(1.0))
                    .child(label(c.name.clone(), th::SMALL, th::text2()).truncate().max_w(150.0)),
            )
        })
        .collect()
}

pub(super) fn eq_entries(s: &State) -> Vec<Entry> {
    let current = s.player.eq.preset_name();
    ym_audio::PRESETS
        .iter()
        .map(|&(name, gains)| {
            let text = settings::preset_label(name, s.lang);
            choice_row(format!("eq-preset-{name}"), &text, current == Some(name), move |s: &mut State| {
                s.player.eq.gains_db = gains;
                s.apply_eq();
            })
        })
        .collect()
}

fn choice_row_opt(key: String, lead: Option<&'static rune::Icon>, text: &str, on: bool, pick: impl Fn(&mut State) + 'static) -> Entry {
    let touch = crate::ui::ds::is_touch();
    let row_h = if touch { 52.0 } else { kit::MENU_ROW };
    let px = if touch { 14.0 } else { 11.0 };
    let r = if touch { 13.0 } else { 11.0 };
    let ico_s = if touch { 18.0 } else { 15.0 };
    let check_s = if touch { 17.0 } else { 15.0 };
    if !touch {
        let lead_w = if lead.is_some() { ico_s + 10.0 } else { 0.0 };
        kit::note_menu_w(14.0 + px + 9.0 + lead_w + kit::measure_w(text, crate::ui::ds::choice_text(true)).ceil() + 10.0 + check_s + 14.0);
    }
    let el_row = row()
        .key(key)
        .role("radio")
        .label(text)
        .checked(on)
        .w_full()
        .h(row_h)
        .pl(px)
        .pr(if touch { 14.0 } else { 9.0 })
        .gap(if touch { 12.0 } else { 10.0 })
        .items_center()
        .radius(r)
        .cursor(Cursor::Pointer)
        .fill(if on { th::veil(if touch { 0.095 } else { 0.08 }) } else { rune::Color::TRANSPARENT })
        .hov(th::glass_hover())
        .glow_press(r)
        .on_press(move |s: &mut State| {
            pick(s);
            s.close_popover();
        })
        .children(lead.map(|ic| icon(ic, ico_s).color(if on { th::text() } else { th::text3() })))
        .child(label(text.to_owned(), crate::ui::ds::choice_text(on), if on { th::text() } else { th::text2() }).grow(1.0).min_w(0.0).truncate())
        .children(on.then(|| icon(&icons::CHECK, check_s).color(th::text())));
    Entry::Block(el_row, row_h)
}

fn choice_row(key: String, text: &str, on: bool, pick: impl Fn(&mut State) + 'static) -> Entry {
    choice_row_opt(key, None, text, on, pick)
}

fn choice_row_icon(key: String, lead: &'static rune::Icon, text: &str, on: bool, pick: impl Fn(&mut State) + 'static) -> Entry {
    choice_row_opt(key, Some(lead), text, on, pick)
}

fn choice_sheet_title(key: &str, text: &str) -> Entry {
    if crate::ui::ds::is_touch() {
        Entry::Block(row().key(key.to_owned()).w_full().h(42.0).px(14.0).pb(6.0).items_end().child(label(text.to_owned(), crate::ui::ds::sheet_title(), th::text())), 42.0)
    } else {
        choice_caption(key, text)
    }
}

fn choice_caption(key: &str, text: &str) -> Entry {
    let touch = crate::ui::ds::is_touch();
    let h = if touch { 30.0 } else { 24.0 };
    Entry::Block(row().key(key.to_owned()).w_full().h(h).px(if touch { 14.0 } else { 10.0 }).items_end().pb(4.0).child(kit::caps(text, th::text3())), h)
}

fn track_sort_icon(o: TrackSort) -> &'static rune::Icon {
    match o {
        TrackSort::Title => &icons::SORT,
        TrackSort::Artist => &icons::USER,
        TrackSort::Album => &icons::DISC,
        TrackSort::Original | TrackSort::Longest | TrackSort::Shortest => &icons::CLOCK,
    }
}

fn playlist_sort_icon(o: PlaylistSort) -> &'static rune::Icon {
    match o {
        PlaylistSort::Title => &icons::SORT,
        PlaylistSort::MostTracks => &icons::NOTE,
        PlaylistSort::Recent | PlaylistSort::Longest => &icons::CLOCK,
    }
}

fn album_sort_icon(o: AlbumSort) -> &'static rune::Icon {
    match o {
        AlbumSort::Recent | AlbumSort::Newest | AlbumSort::Oldest => &icons::CLOCK,
        AlbumSort::Title => &icons::SORT,
        AlbumSort::Artist => &icons::USER,
    }
}

fn artist_sort_icon(o: ArtistSort) -> &'static rune::Icon {
    match o {
        ArtistSort::Recent => &icons::CLOCK,
        ArtistSort::Name | ArtistSort::NameDesc => &icons::SORT,
    }
}

fn disc_sort_icon(o: DiscSort) -> &'static rune::Icon {
    match o {
        DiscSort::Newest | DiscSort::Oldest => &icons::CLOCK,
        DiscSort::Title => &icons::SORT,
    }
}

pub(super) fn track_sort_entries(s: &State) -> Vec<Entry> {
    let now = s.detail.sort;
    let mut v = Vec::new();
    if crate::ui::ds::is_touch() {
        v.push(choice_sheet_title("tsort-title", S::SortBy.get(s.lang)));
    }
    v.extend(
        TrackSort::ALL
            .into_iter()
            .filter(|o| *o != TrackSort::Album || !matches!(s.detail.page, Some(Page::Album(_))))
            .map(|o| choice_row_icon(format!("sort-{o:?}"), track_sort_icon(o), o.name().get(s.lang), o == now, move |s: &mut State| s.set_track_sort(o))),
    );
    v
}

pub(super) fn lib_sort_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let touch = crate::ui::ds::is_touch();
    if s.page == Page::Downloads || s.library.tab == LibTab::Downloads {
        let now = s.library.dl_sort;
        let mut v = Vec::new();
        if touch {
            v.push(choice_sheet_title("dlsort-title", S::SortBy.get(lang)));
        }
        v.extend(TrackSort::ALL.into_iter().map(|o| {
            let text = if o == TrackSort::Original { S::SortRecent } else { o.name() }.get(lang);
            choice_row_icon(format!("dlsort-{o:?}"), track_sort_icon(o), text, o == now, move |s: &mut State| {
                s.library.dl_sort = o;
                s.reset_scroll_key(LibTab::Downloads.scroll_key());
                s.reset_scroll_key("downloads");
            })
        }));
        return v;
    }
    match s.library.tab {
        LibTab::Tracks => {
            let now = s.library.sort;
            let mut v = Vec::new();
            if touch {
                v.push(choice_sheet_title("lsort-title", S::SortBy.get(lang)));
            }
            v.extend(TrackSort::ALL.into_iter().map(|o| {
                let text = if o == TrackSort::Original { S::SortRecent } else { o.name() }.get(lang);
                choice_row_icon(format!("lsort-{o:?}"), track_sort_icon(o), text, o == now, move |s: &mut State| s.set_library_sort(o))
            }));
            v
        }
        LibTab::Playlists => {
            let now = s.library.playlist_sort;
            let mut v = Vec::new();
            if touch {
                v.push(choice_sheet_title("lplsort-title", S::SortBy.get(lang)));
            }
            v.extend(
                PlaylistSort::ALL
                    .into_iter()
                    .map(|o| choice_row_icon(format!("lplsort-{o:?}"), playlist_sort_icon(o), o.name().get(lang), o == now, move |s: &mut State| s.library.playlist_sort = o)),
            );
            v
        }
        LibTab::Albums => {
            let (now, kind) = (s.library.album_sort, s.library.album_kind);
            let mut v = vec![choice_sheet_title("lib-al-sort-cap", S::SortBy.get(lang))];
            v.extend(
                AlbumSort::ALL
                    .into_iter()
                    .map(|o| choice_row_icon(format!("lalsort-{o:?}"), album_sort_icon(o), o.name().get(lang), o == now, move |s: &mut State| s.library.album_sort = o)),
            );
            let albums = s.library.albums.get().map_or(&[][..], Vec::as_slice);
            let kinds: Vec<DiscKind> = DiscKind::ALL.into_iter().filter(|k| *k == DiscKind::All || *k == kind || albums.iter().any(|a| k.holds(a.kind.as_deref()))).collect();
            if kinds.len() > 2 {
                v.push(Entry::Divider);
                v.push(choice_caption("lib-al-kind-cap", S::ShowKinds.get(lang)));
                v.extend(
                    kinds
                        .into_iter()
                        .map(|k| choice_row_icon(format!("lalkind-{k:?}"), &icons::DISC, k.name().get(lang), k == kind, move |s: &mut State| s.library.album_kind = k)),
                );
            }
            v
        }
        LibTab::Artists => {
            let now = s.library.artist_sort;
            let mut v = Vec::new();
            if touch {
                v.push(choice_sheet_title("larsort-title", S::SortBy.get(lang)));
            }
            v.extend(
                ArtistSort::ALL
                    .into_iter()
                    .map(|o| choice_row_icon(format!("larsort-{o:?}"), artist_sort_icon(o), o.name().get(lang), o == now, move |s: &mut State| s.library.artist_sort = o)),
            );
            v
        }
        LibTab::Overview | LibTab::Downloads | LibTab::Dislikes => Vec::new(),
    }
}

pub(super) fn disc_sort_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let (now, kind) = (s.detail.disc_sort, s.detail.disc_kind);
    let mut v = vec![choice_sheet_title("disc-sort-cap", S::SortBy.get(lang))];
    v.extend(
        DiscSort::ALL.into_iter().map(|o| choice_row_icon(format!("disc-{o:?}"), disc_sort_icon(o), o.name().get(lang), o == now, move |s: &mut State| s.detail.disc_sort = o)),
    );
    v.push(Entry::Divider);
    v.push(choice_caption("disc-kind-cap", S::ShowKinds.get(lang)));
    let albums = &s.detail.albums;
    v.extend(
        DiscKind::ALL
            .into_iter()
            .filter(|k| *k == DiscKind::All || *k == kind || albums.iter().any(|a| k.holds(a.kind.as_deref())))
            .map(|k| choice_row_icon(format!("disc-kind-{k:?}"), &icons::DISC, k.name().get(lang), k == kind, move |s: &mut State| s.detail.disc_kind = k)),
    );
    v
}

pub(super) fn quality_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let touch = crate::ui::ds::is_touch();
    let row_h = if touch { 50.0 } else { kit::MENU_ROW };
    let row_r = if touch { 13.0 } else { 10.0 };
    let max = crate::ui::dock::current_track_max_quality(s);
    [QualityPref::Saver, QualityPref::Balanced, QualityPref::Best]
        .into_iter()
        .map(|quality| {
            let text = np_icons::quality_label(quality).get(lang);
            let selected = s.settings.quality == quality;
            let ink = if selected { th::text() } else { th::text2() };
            let detail = crate::ui::dock::quality_rate_text(quality, max, lang, true);
            kit::note_menu_w(14.0 + 24.0 + kit::measure_w(text, th::BODY_M).ceil() + 14.0 + kit::measure_w(&detail, th::MONO).ceil() + 10.0 + 16.0 + 12.0);
            let check = row().w(16.0).h_full().center().children(selected.then(|| icon(&icons::CHECK, 15.0).color(th::text())));
            Entry::Row(
                row()
                    .key(format!("quality-{quality:?}"))
                    .role("radio")
                    .label(text)
                    .checked(selected)
                    .w_full()
                    .h(row_h)
                    .pl(12.0)
                    .pr(10.0)
                    .gap(10.0)
                    .items_center()
                    .radius(row_r)
                    .cursor(Cursor::Pointer)
                    .fill(if selected { th::veil(0.085) } else { rune::Color::TRANSPARENT })
                    .hov(th::glass_hover())
                    .glow_press(row_r)
                    .on_press(move |s: &mut State| {
                        s.set_quality(quality);
                        s.close_popover();
                    })
                    .child(label(text, crate::ui::ds::choice_text(selected), ink).grow(1.0).min_w(0.0).truncate())
                    .child(label(detail, th::MONO, if selected { th::text2() } else { th::text3() }))
                    .child(check),
            )
        })
        .collect()
}

pub(super) const UPDATE_W: f32 = 312.0;

pub(super) fn update_entries(s: &State) -> Vec<Entry> {
    use crate::update::Ui;
    let lang = s.lang;
    let (release, status, progress): (Option<&glint_update::ReleaseInfo>, String, Option<f32>) = match &s.update {
        Ui::Available(r) => (Some(r), S::UpdateMenuSub.get(lang).to_owned(), None),
        Ui::Ready(r) => (Some(r), S::UpdateReadySub.get(lang).to_owned(), None),
        Ui::Downloading { release, done, total, verifying } => {
            if *verifying {
                (Some(release), S::UpdateVerifying.get(lang).to_owned(), Some(1.0))
            } else {
                let frac = if *total > 0 { (*done as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
                let pct = (frac * 100.0).round() as u32;
                (Some(release), format!("{} · {pct}%", S::UpdateDownloading.get(lang)), Some(frac))
            }
        }
        Ui::Installing => (None, S::UpdateInstalling.get(lang).to_owned(), Some(1.0)),
        _ => return Vec::new(),
    };
    let ver = release.map_or_else(|| env!("CARGO_PKG_VERSION").to_owned(), |r| r.version.trim_start_matches('v').to_owned());
    let head_h = 56.0;
    let head =
        row().key("upd-head").w_full().h(head_h).px(10.0).gap(12.0).items_center().child(settings::app_mark(38.0)).child(
            col().grow(1.0).min_w(0.0).gap(2.0).child(label(format!("Glint {ver}"), th::BODY_M, th::text()).truncate()).child(label(status, th::SMALL, th::text2()).truncate()),
        );
    let mut out = vec![Entry::Block(head, head_h)];
    if let Some(r) = release
        && !r.notes.is_empty()
    {
        let text_w = UPDATE_W - 2.0 * super::PAD - 20.0;
        let max_h = th::SMALL.line_height * 5.0;
        let measured = rune::text::measure(&r.notes, &[], th::SMALL, Some(text_w)).1.ceil().min(max_h);
        let block_h = measured + 10.0;
        let notes =
            col().key("upd-notes").w_full().h(block_h).px(10.0).pb(10.0).child(label(r.notes.clone(), th::SMALL, th::text2()).wrap().max_lines(5).align(rune::Align::Start));
        out.push(Entry::Block(notes, block_h));
    }
    if let Some(frac) = progress {
        let bar_h = 14.0;
        let track_w = UPDATE_W - 2.0 * super::PAD - 20.0;
        let fill_w = (track_w * frac).max(if frac > 0.0 { 4.0 } else { 0.0 });
        let bar = row()
            .key("upd-progress")
            .w_full()
            .h(bar_h)
            .px(10.0)
            .pb(8.0)
            .items_center()
            .child(el().w_full().h(4.0).radius(2.0).fill(th::veil(0.12)).child(el().w(fill_w).h(4.0).radius(2.0).fill(s.pal().accent)));
        out.push(Entry::Block(bar, bar_h));
    }
    if let Some(r) = release {
        let ready = matches!(s.update, Ui::Ready(_));
        let android_install = cfg!(target_os = "android") && matches!(s.update, Ui::Available(_)) && s.update_method.can_install();
        out.push(Entry::Divider);
        if ready || android_install {
            let lbl = if ready { S::UpdateRestart } else { S::UpdateDownload };
            let ic = if ready { &icons::UPDATE_RING } else { &icons::DOWNLOAD };
            let install_url = r.page_url.clone();
            out.push(Entry::Row(menu_row("upd-install", ic, lbl.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.close_popover();
                if ready {
                    s.install_update();
                } else {
                    let _ = tx.open_url(&install_url);
                }
            })));
        }
        let url = r.page_url.clone();
        out.push(Entry::Row(menu_row("upd-page", &icons::EXTERNAL, S::UpdateReleasePage.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            let _ = tx.open_url(&url);
        })));
    }
    out
}
