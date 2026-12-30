use std::borrow::Cow;

use super::filters::format_listen_hours;
use crate::app::{LibTab, Popover};
use crate::i18n::Lang;
use crate::ui::pages::shared::{Preview, facts_line};
use crate::ui::shapes::Ill;
use glint_core::api::{Album, Artist, Playlist, Track};
use rune::{Align, Cursor, El, GrowthSpec, TextStyle, col, el, icon, row, text_input};
use rune_kit::SegmentedControl;

use super::filters::dl_filter_bar;
use crate::app::{DislikeTab, DownloadState, Load, Page, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::design as ds;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, ListSrc, label};
use crate::ui::pages::shared::{record_visible_rows, track_list_with_header, visible_row_window};

#[expect(clippy::too_many_arguments, reason = "two-option segmented tab switcher parameters")]
pub(super) fn mobile_seg_switch(
    key: &'static str,
    left_k: &'static str,
    left_l: &str,
    right_k: &'static str,
    right_l: &str,
    left_on: bool,
    on_left: fn(&mut State),
    on_right: fn(&mut State),
) -> El {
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
            .child(label(title.to_owned(), TextStyle::new(13.5, if on { 620.0 } else { 500.0 }).family(th::SANS).lh(17.0), if on { th::text() } else { th::text2() }).truncate())
    };
    row().key(key).w_full().padding(4.0).gap(4.0).radius(22.0).fill(th::glass_fill()).child(seg(left_k, left_l, left_on, on_left)).child(seg(right_k, right_l, !left_on, on_right))
}

pub(super) fn mobile_artist_row(s: &State, a: &Artist, idx: usize, load_art: bool) -> El {
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let cov = 52.0;
    let text_w = (row_w - 8.0 - 8.0 - cov - 14.0 - 24.0 - 10.0).max(100.0);
    let id = a.id.clone();
    let preview = Preview { title: a.name.clone(), cover: a.cover_template().map(str::to_owned), artists: Vec::new(), year: None };
    let pic = if load_art { kit::cover_sm(s, a.cover_template(), cov, cov * 0.5) } else { kit::cover_placeholder(cov, cov * 0.5) };
    let avatar = el().w(cov).h(cov).radius(cov * 0.5).child(pic).child(el().absolute(0.0, 0.0).w_full().h_full().radius(cov * 0.5).border(1.0, th::veil(0.10)));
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

pub(super) fn mobile_playlist_row(s: &State, pl: &Playlist, idx: usize, load_art: bool) -> El {
    let lang = s.lang;
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let cov = 56.0;
    let text_w = (row_w - 8.0 - 8.0 - cov - 14.0 - 24.0 - 10.0).max(100.0);
    let (uid, kind) = (pl.owner_uid(), pl.kind);
    let page = Page::Playlist(uid, kind);
    let preview = Preview { title: pl.title.clone(), cover: pl.cover_template().map(str::to_owned), artists: Vec::new(), year: None };
    let pic = if load_art { kit::cover_sm(s, pl.cover_template(), cov, 12.0) } else { kit::cover_placeholder(cov, 12.0) };
    let art = el().w(cov).h(cov).radius(12.0).child(pic).child(el().absolute(0.0, 0.0).w_full().h_full().radius(12.0).border(1.0, th::veil(0.09)));
    let (owner_label, is_ym) = crate::app::playlist_owner_display(pl.owner.as_ref(), lang);
    let tracks_txt = pl.track_count.map(|n| lang.tracks(n as usize)).unwrap_or_default();
    let sub = if is_ym { if owner_label.is_empty() { S::Playlist.get(lang).to_owned() } else { owner_label } } else { facts_line([tracks_txt, owner_label]) };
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

pub(super) fn mobile_new_playlist_row(s: &State) -> El {
    let lang = s.lang;
    let row_w = (s.win_w.get() - 2.0 * kit::page_pad()).max(260.0);
    let cov = 56.0;
    let title = S::NewPlaylist.get(lang);
    let subtitle = if lang == Lang::Ru { "Соберите свою подборку треков" } else { "Create your own mix" };
    let tile = row().w(cov).h(cov).radius(12.0).center().fill(th::veil(0.08)).border(1.0, th::veil(0.10)).child(icon(&icons::PLUS, 22.0).color(th::text()));
    let info = col().grow(1.0).min_w(0.0).gap(2.0).justify_center().child(label(title.to_owned(), TextStyle::new(16.0, 620.0).family(th::SANS).lh(21.0), th::text())).child(label(
        subtitle.to_owned(),
        TextStyle::new(13.0, 430.0).family(th::SANS).lh(17.0),
        th::text2(),
    ));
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

pub(super) fn mobile_album_tile(s: &State, a: &Album, size: f32, load_art: bool) -> El {
    let id = a.id.clone();
    let real_artists: Vec<Artist> = a.artists.iter().filter(|ar| !ar.is_various()).cloned().collect();
    let preview = Preview { title: a.title.clone(), cover: a.cover_template().map(str::to_owned), artists: real_artists, year: a.year };
    let r = 14.0;
    let pic = if load_art { kit::cover(s, a.cover_template(), size, r) } else { kit::cover_placeholder(size, r) };
    let mut art = el().w(size).h(size).radius(r).child(pic).child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).border(1.0, th::veil(0.09)));
    if let Some(y) = a.year {
        art = art.child(
            row().pin(Some(8.0), Some(8.0), None, None).h(20.0).px(7.0).radius(10.0).center().fill(th::rgba(0x0b0c10, 0.72)).border(0.8, th::rgba(0xffffff, 0.14)).child(label(
                y.to_string(),
                TextStyle::new(10.5, 620.0).family(th::SANS).lh(12.0),
                th::rgb(0xffffff),
            )),
        );
    }
    let title_style = TextStyle::new(14.5, 600.0).family(th::SANS).lh(19.0);
    let sub_style = TextStyle::new(12.5, 430.0).family(th::SANS).lh(16.5);
    let explicit = a.is_explicit();
    let title_max = (size - if explicit { 21.0 } else { 0.0 }).max(60.0);
    let mut title_row = row().w(size).max_w(size).gap(5.0).items_center().child(kit::fade_text(format!("m-al-t-{}", a.id), a.title.clone(), title_style, th::text(), title_max));
    if explicit {
        title_row = title_row.child(kit::explicit_badge(s));
    }
    let by = a.artists_line();
    let sub = if by.is_empty() { crate::app::release_kind_name(a.kind.as_deref()).get(s.lang).to_owned() } else { by };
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
        .child(col().w(size).max_w(size).gap(2.0).child(title_row).child(kit::fade_text(format!("m-al-a-{}", a.id), sub, sub_style, th::text2(), size)))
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
    let cover = if load_art { kit::cover_sm(s, t.cover_template(), cov, kit::ROW_COVER_R) } else { kit::cover_placeholder(cov, kit::ROW_COVER_R) };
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
        col().w(mobile_text_w).max_w(mobile_text_w).min_w(0.0).gap(2.0).justify_center().child(title_row).child(kit::fade_text(
            format!("dis-t-a-{idx}-{}", t.id),
            t.artists_line(),
            artist_style,
            th::text2(),
            mobile_text_w,
        ))
    } else {
        col().grow(1.0).min_w(0.0).gap(2.0).justify_center().child(title_row).child(label(t.artists_line(), artist_style, th::text2()).truncate().min_w(0.0))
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
    let cover = if load_art { kit::cover_sm(s, a.cover_template(), cov, cov * 0.5) } else { kit::cover_placeholder(cov, cov * 0.5) };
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

pub(super) fn dislikes_view(s: &State) -> El {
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
        let note = if lang == Lang::Ru { "Не попадаются в рекомендациях и Моей волне" } else { "Excluded from recommendations and My Wave" };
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
        let k = ds::kit(s);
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

pub(super) fn downloads_view(s: &State, _w: f32) -> El {
    let lang = s.lang;
    let p = s.pal();
    let mobile = kit::is_mobile();
    let (dl_tracks, total_secs) = super::super::downloads::cached_downloaded_tracks(s);
    let total_done = dl_tracks.len();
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
    let field = kit::search_field("lib-dl-search-field", ds::input_h(), input, clear);

    let own = s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::DownloadedTracks);
    let playing = own && s.player.playing;
    let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };

    let sub_line = if total_done == 0 {
        S::Nothing.get(lang).to_owned()
    } else if total_secs >= 60 {
        format!("{} · {}", lang.tracks(total_done), format_listen_hours(total_secs, lang))
    } else {
        lang.tracks(total_done)
    };

    let ico_sz = 36.0;
    let icon_btn = |k: &'static str, ic: &'static rune::Icon, tip: &str, active: bool| {
        let kind = if active { crate::fx::SurfaceGlass::ControlActive } else { crate::fx::SurfaceGlass::Control };
        let mut b = row().key(k).role("button").label(tip).help(tip).checked(active).w(ico_sz).h(ico_sz).radius(18.0).center().cursor(Cursor::Pointer).hov_group();
        if th::light() {
            b = b.shadow(2.0, 7.0, th::rgba(0x111118, 0.06));
        }
        b.child(ds::surface_glass_layer(kind, 18.0, if active { 0.28 } else { 0.0 }, false))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(18.0).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
            .glow_press(18.0)
            .child(icon(ic, 16.0).color(if active { th::text() } else { th::text2() }).gcol(th::text()))
    };
    let sort_on = s.popover_open && matches!(s.popover, Some(Popover::LibSort { .. }));
    let sort_now = (s.library.sort != crate::app::TrackSort::Original).then(|| s.library.sort.name().get(lang));
    let sort_btn = (total_done > 1 || sort_now.is_some())
        .then(|| kit::sort_button("lib-dl-sort", s, sort_now, sort_on).on_press(|s: &mut State| s.open_popover(Popover::LibSort { anchor: "lib-dl-sort".into() })));
    let actions = (total_done > 0).then(|| {
        let play_circle = kit::play_circle_btn("lib-dl-play", playing, ico_sz, false, play_cap).on_press(|s: &mut State| {
            if s.queue_from(&Page::Library) && s.playing_from.as_ref().is_some_and(|f| f.kind == S::DownloadedTracks) {
                s.toggle_pause();
            } else {
                let list = s.list(ListSrc::Downloads);
                s.play_all(list, false);
            }
        });
        let shuf_btn = icon_btn("lib-dl-shuffle", &icons::SHUFFLE, S::Shuffle.get(lang), false).on_press(|s: &mut State| {
            let list = s.list(ListSrc::Downloads);
            s.play_all(list, true);
        });
        let mgr_btn = icon_btn("lib-dl-mgr", &icons::DOWNLOAD, S::DownloadManager.get(lang), false).on_press(|s: &mut State| s.open_downloads_manager());
        let del_btn = icon_btn("lib-dl-delete", &icons::TRASH, S::DeleteContent.get(lang), false).on_press(|s: &mut State| {
            let list = s.downloaded_list();
            s.ask_delete_downloads(list);
        });
        row().key("lib-dl-buttons").gap(8.0).items_center().child(play_circle).child(shuf_btn).child(mgr_btn).child(del_btn)
    });

    let head = if mobile {
        row().key("lib-dl-head").w_full().gap(10.0).items_center().child(label(sub_line, th::SMALL, th::text2()).grow(1.0).min_w(0.0).truncate()).children(actions)
    } else {
        row()
            .key("lib-dl-head")
            .w_full()
            .gap(16.0)
            .items_center()
            .justify_between()
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(3.0)
                    .child(label(S::DownloadedTracks.get(lang).to_owned(), th::RELEASE, th::text()).truncate())
                    .child(label(sub_line, th::SMALL, th::text2()).truncate()),
            )
            .children(actions)
    };

    let bar = (total_done > 0).then(|| {
        if mobile {
            row().key("lib-dl-bar").w_full().gap(8.0).items_center().child(field.grow(1.0).min_w(0.0)).children(sort_btn)
        } else {
            row().key("lib-dl-bar").w_full().gap(8.0).items_center().child(field.w(280.0)).children(sort_btn)
        }
    });
    let filters = (total_done > 0).then(|| dl_filter_bar(s, &dl_tracks)).flatten();

    let content = if total_done == 0 {
        kit::empty(&p, Ill::Shelf, S::Nothing.get(lang))
    } else if shown_n == 0 {
        kit::empty(&p, Ill::Lens, S::Nothing.get(lang))
    } else {
        track_list_with_header("lib-dl-rows", shown_n, ListSrc::Downloads, Some(lang), false)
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
