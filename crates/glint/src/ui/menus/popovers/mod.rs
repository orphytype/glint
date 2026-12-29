mod playback;
mod sort;

pub(super) use playback::{UPDATE_W, eq_entries, output_device_entries, quality_entries, sleep_timer_entries, update_entries, wave_entries};
pub(super) use sort::{disc_sort_entries, lib_sort_entries, track_sort_entries};

use rune::{Cursor, el, icon, row};

use super::Entry;
use crate::app::{CardMenu, DownloadState, Page, PinnedItem, Sheet, State, Station, TrackSort};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, ListSrc, label, menu_row},
};

pub(in crate::ui::menus) fn liked_entries(s: &State) -> Vec<Entry> {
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
        let share_title = S::LikedTracks.get(lang).to_owned();
        out.push(Entry::Row(menu_row("la-share", &icons::SHARE, S::Share.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            State::share_link(tx, share_title.clone(), link.clone(), "la-share");
        })));
    }
    out
}

pub(in crate::ui::menus) fn card_entries(s: &State, item: &CardMenu) -> Vec<Entry> {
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
    if let Page::Playlist(uid, kind) = item.page
        && s.owns(uid)
        && kind != 3
    {
        group(&mut out);
        let title_del = item.title.clone();
        out.push(Entry::Row(menu_row("card-edit", &icons::EDIT, S::EditPlaylist.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.ask_edit_playlist(uid, kind);
            tx.focus_when_shown("name-field", false);
        })));
        out.push(Entry::Row(menu_row("card-delete", &icons::TRASH, S::DeletePlaylist.get(lang), false).on_press(move |s: &mut State| {
            s.ask_delete_playlist(uid, kind, title_del.clone());
        })));
    }
    if let Some(link) = item.link.clone() {
        group(&mut out);
        let share_title = item.title.clone();
        out.push(Entry::Row(menu_row("card-share", &icons::SHARE, S::Share.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            State::share_link(tx, share_title.clone(), link.clone(), "card-share");
        })));
    }
    out
}

pub(in crate::ui::menus) fn action_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let d = &s.detail;
    let mut out: Vec<Entry> = Vec::new();
    let group = |out: &mut Vec<Entry>| {
        if !out.is_empty() && !matches!(out.last(), Some(Entry::Divider)) {
            out.push(Entry::Divider);
        }
    };
    if !d.tracks.is_empty() {
        let download_tracks: &[glint_core::api::Track] = if d.is_artist {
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
    if let Some(Page::Artist(id)) = &d.page {
        let disliked = s.is_artist_disliked(id);
        let lbl = if disliked {
            match lang {
                crate::i18n::Lang::Ru => "Убрать из «Не нравится»",
                crate::i18n::Lang::En => "Remove from dislikes",
            }
        } else {
            S::Dislike.get(lang)
        };
        out.push(Entry::Row(menu_row("da-dislike", &icons::DISLIKE, lbl, disliked).on_press(|s: &mut State| {
            s.close_popover();
            s.toggle_detail_dislike_artist();
        })));
    }
    if let Some(link) = d.link.clone() {
        let share_title = d.title.clone();
        out.push(Entry::Row(menu_row("da-share", &icons::SHARE, S::Share.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            State::share_link(tx, share_title.clone(), link.clone(), "da-share");
        })));
    }
    if let Some((uid, kind)) = s.open_own_playlist() {
        group(&mut out);
        out.push(Entry::Row(menu_row("da-rename", &icons::EDIT, S::EditPlaylist.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.ask_edit_playlist(uid, kind);
            tx.focus_when_shown("name-field", false);
        })));
        let has_custom_cover = d.playlist_cover_custom;
        let cover_lbl = if has_custom_cover { S::ChangeCover } else { S::ChooseCover }.get(lang);
        out.push(Entry::Row(menu_row("da-cover", &icons::IMAGE, cover_lbl, false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            let opts = rune::FileDialogOptions { title: cover_lbl.to_owned(), ..Default::default() }.filter(S::ImageFiles.get(lang), &["png", "jpg", "jpeg", "webp"]);
            tx.pick_file(opts, move |s: &mut State, res, _tx: &mut rune::Tx| {
                if let Ok(Some(handle)) = res {
                    s.set_playlist_cover_handle(uid, kind, handle);
                }
            });
        })));
        if has_custom_cover {
            out.push(Entry::Row(menu_row("da-cover-clear", &icons::CLOSE, S::RemoveCover.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.clear_playlist_cover(uid, kind);
            })));
        }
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
        let del_title = d.title.clone();
        out.push(Entry::Row(
            menu_row("da-delete", &icons::TRASH, S::DeletePlaylist.get(lang), false).on_press(move |s: &mut State| s.ask_delete_playlist(uid, kind, del_title.clone())),
        ));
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

pub(in crate::ui::menus) fn pinned_entries(s: &State, item: &PinnedItem) -> Vec<Entry> {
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
            let share_title = item.title.clone();
            out.push(Entry::Row(menu_row("pinned-share", &icons::SHARE, S::Share.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.close_popover();
                State::share_link(tx, share_title.clone(), link.clone(), "pinned-share");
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
            let share_title = item.title.clone();
            out.push(Entry::Row(menu_row("pinned-share", &icons::SHARE, S::Share.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.close_popover();
                State::share_link(tx, share_title.clone(), link.clone(), "pinned-share");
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

pub(super) fn choice_row_opt(key: String, lead: Option<&'static rune::Icon>, text: &str, on: bool, pick: impl Fn(&mut State) + 'static) -> Entry {
    let touch = crate::ui::design::is_touch();
    let row_h = if touch { 52.0 } else { kit::MENU_ROW };
    let px = if touch { 14.0 } else { 11.0 };
    let r = if touch { 13.0 } else { 11.0 };
    let ico_s = if touch { 18.0 } else { 15.0 };
    let check_s = if touch { 17.0 } else { 15.0 };
    if !touch {
        let lead_w = if lead.is_some() { ico_s + 10.0 } else { 0.0 };
        kit::note_menu_w(14.0 + px + 9.0 + lead_w + kit::measure_w(text, crate::ui::design::choice_text(true)).ceil() + 10.0 + check_s + 14.0);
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
            crate::haptic::tick();
            pick(s);
            s.close_popover();
        })
        .children(lead.map(|ic| icon(ic, ico_s).color(if on { th::text() } else { th::text3() })))
        .child(label(text.to_owned(), crate::ui::design::choice_text(on), if on { th::text() } else { th::text2() }).grow(1.0).min_w(0.0).truncate())
        .children(on.then(|| icon(&icons::CHECK, check_s).color(th::text())));
    Entry::Block(el_row, row_h)
}

pub(super) fn choice_row(key: String, text: &str, on: bool, pick: impl Fn(&mut State) + 'static) -> Entry {
    choice_row_opt(key, None, text, on, pick)
}

pub(super) fn choice_row_icon(key: String, lead: &'static rune::Icon, text: &str, on: bool, pick: impl Fn(&mut State) + 'static) -> Entry {
    choice_row_opt(key, Some(lead), text, on, pick)
}

pub(super) fn choice_sheet_title(key: &str, text: &str) -> Entry {
    if crate::ui::design::is_touch() {
        Entry::Block(row().key(key.to_owned()).w_full().h(42.0).px(14.0).pb(6.0).items_end().child(label(text.to_owned(), crate::ui::design::sheet_title(), th::text())), 42.0)
    } else {
        choice_caption(key, text)
    }
}

pub(super) fn choice_caption(key: &str, text: &str) -> Entry {
    let touch = crate::ui::design::is_touch();
    let h = if touch { 30.0 } else { 24.0 };
    Entry::Block(row().key(key.to_owned()).w_full().h(h).px(if touch { 14.0 } else { 10.0 }).items_end().pb(4.0).child(kit::caps(text, th::text3())), h)
}
