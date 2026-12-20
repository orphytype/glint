//! Sort selector popovers for tracks, library tabs, and artist discography.

use super::{choice_caption, choice_row_icon, choice_sheet_title};
use crate::app::{AlbumSort, ArtistSort, DiscKind, DiscSort, LibTab, Page, PlaylistSort, State, TrackSort};
use crate::i18n::S;
use crate::ui::icons;
use crate::ui::menu::Entry;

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

pub(in crate::ui::menu) fn track_sort_entries(s: &State) -> Vec<Entry> {
    let now = s.detail.sort;
    let mut v = Vec::new();
    if crate::ui::design::is_touch() {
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

pub(in crate::ui::menu) fn lib_sort_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let touch = crate::ui::design::is_touch();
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

pub(in crate::ui::menu) fn disc_sort_entries(s: &State) -> Vec<Entry> {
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
