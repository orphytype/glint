//! Track context menu (row right-click / "..." button and player menu) and playlist picker.

use rune::{Cursor, Cx, El, Icon, PopupAnchor, TextStyle, col, el, icon, row};

use super::{EDGE, Entry, PAD, RADIUS, bottom_sheet, divider, flow_menu, height, place_w};
use crate::app::{DownloadState, Page, Popover, Sheet, State, Station, TrackMenu};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, MENU_ROW, frost, label, menu_row},
    np_icons,
};

/// Yandex Music URL for a track.
pub fn track_link(t: &ym_api::Track) -> String {
    match t.albums.first() {
        Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, t.id),
        None => format!("https://music.yandex.ru/track/{}", t.id),
    }
}

fn track_entries(s: &State, m: &TrackMenu) -> (Vec<Entry>, Option<usize>) {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let t = &m.track;
    let mut out: Vec<Entry> = Vec::new();
    let row_of = |key: &'static str, ic: &'static Icon, text: &str| menu_row(key, ic, text, false);
    let group = |out: &mut Vec<Entry>| {
        if !out.is_empty() && !matches!(out.last(), Some(Entry::Divider)) {
            out.push(Entry::Divider);
        }
    };
    let is_current = match m.queue_index {
        Some(i) => s.player.index == Some(i),
        None => s.current().is_some_and(|c| c.id == t.id),
    };

    // 1. Like (on mobile, where rows don't show a heart button), Queue & Playlists
    if mobile {
        let liked = s.is_liked(&t.id);
        let tr_like = t.clone();
        let like_lbl = if liked { S::Unlike.get(lang) } else { S::Like.get(lang) };
        let like_ic = if liked { &icons::HEART_FILL } else { &icons::HEART };
        let like_r = if liked {
            let row_r = 13.0;
            row()
                .key("tm-like")
                .role("button")
                .label(like_lbl)
                .w_full()
                .h(kit::menu_row_h())
                .px(14.0)
                .gap(14.0)
                .radius(row_r)
                .items_center()
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .glow_press(row_r)
                .on_press(move |s: &mut State| {
                    s.close_track_menu();
                    s.toggle_like(&tr_like);
                })
                .child(icon(like_ic, 20.0).color(th::like_red()))
                .child(label(like_lbl, TextStyle::new(15.5, 500.0).family(th::SANS).lh(21.0), th::text()).grow(1.0).min_w(0.0).truncate())
        } else {
            row_of("tm-like", like_ic, like_lbl).on_press(move |s: &mut State| {
                s.close_track_menu();
                s.toggle_like(&tr_like);
            })
        };
        out.push(Entry::Row(like_r));
    }

    if !m.player {
        if m.queue_index.is_none() && s.current().is_some() && !is_current {
            let tr = t.clone();
            out.push(Entry::Row(row_of("tm-next", &icons::QUEUE_NEXT, S::PlayNext.get(lang)).on_press(move |s: &mut State| {
                s.close_track_menu();
                s.queue_next(tr.clone());
            })));
            let tr = t.clone();
            out.push(Entry::Row(row_of("tm-queue", &icons::QUEUE_ADD, S::AddToQueue.get(lang)).on_press(move |s: &mut State| {
                s.close_track_menu();
                s.queue_last(tr.clone());
            })));
        }
        if let Some(i) = m.queue_index
            && Some(i) > s.player.index
        {
            out.push(Entry::Row(row_of("tm-remove", &icons::CLOSE, S::RemoveFromQueue.get(lang)).on_press(move |s: &mut State| {
                s.close_track_menu();
                s.remove_from_queue(i);
            })));
        }
    }

    let add_pl_at = Some(out.len());
    out.push(Entry::Row(
        kit::menu_row_trailing(
            "tm-add-pl",
            &icons::PLAYLIST_ADD,
            S::AddToPlaylist.get(lang),
            false,
            Some((&icons::CHEVRON_RIGHT, 13.0, th::text3())),
        )
            .hover_delays(std::time::Duration::from_millis(400), std::time::Duration::from_millis(360))
            .on_hover_change(|s: &mut State, over: bool, _tx: &mut rune::Tx| {
                if let Some(m) = &mut s.track_menu {
                    m.pl_hover = over;
                }
                if over {
                    s.want_playlists();
                }
            })
            .on_press(|s: &mut State| {
                s.want_playlists();
                if let Some(m) = &mut s.track_menu {
                    m.pl_pinned = !m.pl_pinned;
                }
            }),
    ));
    if !m.player
        && let Some((uid, kind)) = s.open_own_playlist()
        && s.detail.tracks.iter().any(|x| x.same_track(t))
    {
        let tr = t.clone();
        out.push(Entry::Row(row_of("tm-rm-pl", &icons::TRASH, S::RemoveFromPlaylist.get(lang)).on_press(move |s: &mut State| s.remove_from_playlist(uid, kind, &tr))));
    }

    // 2. Wave, Download & Dislike (consistent full-width rows on both mobile and desktop)
    group(&mut out);
    if !(m.player && s.np_open && !kit::is_mobile() && !s.settings.stage.card) {
        let station = Station::Track(t.id.clone());
        let name = t.full_title();
        out.push(Entry::Row(row_of("tm-wave", &icons::SPARKLE, S::WaveByTrack.get(lang)).on_press(move |s: &mut State| {
            s.close_track_menu();
            s.start_station(&station, &name);
        })));
    }
    if matches!(s.downloads.get(&t.id), Some(DownloadState::Done)) {
        let download = t.clone();
        out.push(Entry::Row(row_of("tm-delete-download", &icons::TRASH, S::DeleteDownload.get(lang)).on_press(move |s: &mut State| {
            s.close_track_menu();
            s.ask_delete_download(download.clone());
        })));
    } else {
        let download = t.clone();
        out.push(Entry::Row(row_of("tm-download", &icons::DOWNLOAD, S::Download.get(lang)).on_press(move |s: &mut State| {
            s.close_track_menu();
            s.ask_download(vec![download.clone()]);
        })));
    }
    let disliked = s.is_disliked(&t.id);
    let tr_bad = t.clone();
    out.push(Entry::Row(
        row_of("tm-dislike", &icons::DISLIKE, if disliked { S::RemoveDislike.get(lang) } else { S::Dislike.get(lang) }).on_press(move |s: &mut State| {
            s.close_track_menu();
            s.toggle_dislike(&tr_bad);
        }),
    ));

    // 3. Navigation (Album · Artist)
    let here = |p: &Page| s.page == *p && !s.np_open;
    let album = t.albums.first().map(|a| a.id.clone()).filter(|id| !here(&Page::Album(id.clone())));
    let artists: Vec<&ym_api::Artist> = t.artists.iter().filter(|a| !a.id.is_empty() && !here(&Page::Artist(a.id.clone()))).take(2).collect();
    if album.is_some() || !artists.is_empty() {
        group(&mut out);
        if let Some(id) = album {
            out.push(Entry::Row(row_of("tm-album", &icons::DISC, S::GoToAlbum.get(lang)).on_press(move |s: &mut State| s.go(Page::Album(id.clone())))));
        }
        for (i, a) in artists.into_iter().enumerate() {
            let id = a.id.clone();
            let text = if i == 0 && t.artists.len() == 1 { S::GoToArtist.get(lang) } else { a.name.as_str() };
            out.push(Entry::Row(menu_row(format!("tm-artist-{i}"), &icons::USER, text, false).on_press(move |s: &mut State| s.go(Page::Artist(id.clone())))));
        }
    }

    // 4. Player extras (Sleep timer · Stage look) & Share / About
    group(&mut out);
    if m.player && (s.np_open || s.page == Page::Home) {
        let anchor = match &m.anchor {
            PopupAnchor::Key(key) => key.clone(),
            _ => if s.np_open { "np-more" } else { "hm-more" }.to_owned(),
        };
        let sleep_anchor = anchor.clone();
        let look_anchor = anchor;
        let sleep_title = if s.sleep_end_of_track {
            format!("{} · {}", S::SleepTimer.get(lang), S::SleepEndOfTrack.get(lang))
        } else if let Some(mins) = s.sleep_remaining_mins() {
            format!("{} · {mins} {}", S::SleepTimer.get(lang), S::SleepMinShort.get(lang))
        } else {
            S::SleepTimer.get(lang).to_owned()
        };
        out.push(Entry::Row(row_of("tm-sleep", &icons::MOON, &sleep_title).on_press(move |s: &mut State| {
            s.open_popover(Popover::SleepTimer { anchor: sleep_anchor.clone() });
        })));
        if s.np_open {
            out.push(Entry::Row(row_of("tm-look", &np_icons::LOOK, S::StageLook.get(lang)).on_press(move |s: &mut State| {
                s.open_popover(Popover::Stage { anchor: look_anchor.clone() });
            })));
        }
    }
    let link = track_link(t);
    out.push(Entry::Row(row_of("tm-share", &icons::COPY, S::CopyLink.get(lang)).on_press(move |s: &mut State, tx: &mut rune::Tx| {
        s.close_track_menu();
        tx.copy(link.clone());
        let text = s.tr(S::LinkCopied);
        s.toast(text);
    })));
    let tr = t.clone();
    out.push(Entry::Row(row_of("tm-details", &icons::INFO, S::AboutTrack.get(lang)).on_press(move |s: &mut State| s.open_sheet(Sheet::Track(Box::new(tr.clone()))))));
    (out, add_pl_at)
}

fn playlist_choices(s: &State, t: &ym_api::Track) -> Vec<Entry> {
    let lang = s.lang;
    let mut out: Vec<Entry> = Vec::new();
    let tr = t.clone();
    out.push(Entry::Row(menu_row("tm-pl-new", &icons::PLUS, S::NewPlaylist.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
        s.ask_new_playlist(Some(tr.clone()));
        tx.focus_when_shown("name-field", false);
    })));
    out.push(Entry::Divider);
    let own = s.own_playlists();
    if own.is_empty() {
        kit::note_menu_w(14.0 + 20.0 + kit::measure_w(S::NoOwnPlaylists.get(lang), th::SMALL).ceil() + 12.0);
        out.push(Entry::Row(row().key("tm-pl-none").w_full().h(MENU_ROW).px(10.0).items_center().child(label(S::NoOwnPlaylists.get(lang), th::SMALL, th::text3()))));
    }
    for p in own.into_iter().take(10) {
        let (uid, kind, title) = (p.owner_uid(), p.kind, p.title.clone());
        let tr = t.clone();
        out.push(Entry::Row(menu_row(format!("tm-pl-{uid}-{kind}"), &icons::NOTE, &p.title, false).on_press(move |s: &mut State| s.add_to_playlist(uid, kind, &title, &tr))));
    }
    out
}

/// Renders the open or closing track context menu, with the "Add to playlist" submenu
/// popped out beside it while its row (or the panel, or the bridge gap) is hovered.
fn mobile_track_header(s: &State, t: &ym_api::Track) -> El {
    let dur = t.duration_ms.filter(|ms| *ms > 0).map(crate::player::fmt_time).unwrap_or_default();
    let sub = if dur.is_empty() {
        t.artists_line()
    } else if t.artists_line().is_empty() {
        dur
    } else {
        format!("{} · {dur}", t.artists_line())
    };
    let head_title = t.full_title();
    let head_album_id = t.albums.first().map(|a| a.id.clone());
    let mut head_row = row()
        .key("tm-bs-head")
        .w_full()
        .px(4.0)
        .py(4.0)
        .gap(12.0)
        .radius(14.0)
        .items_center()
        .child(kit::cover_sm(s, t.cover_template(), 48.0, 12.0))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(label(head_title.clone(), TextStyle::new(16.0, 660.0).family(th::SANS).lh(20.0), th::text()).truncate().min_w(0.0))
                .child(label(sub, TextStyle::new(13.0, 440.0).family(th::SANS).lh(17.0), th::text2()).truncate().min_w(0.0)),
        );
    if let Some(alb_id) = head_album_id {
        head_row = head_row
            .role("button")
            .label(head_title)
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(14.0)
            .on_press(move |s: &mut State| {
                s.close_track_menu();
                s.go(Page::Album(alb_id.clone()));
            })
            .child(icon(&icons::CHEVRON_RIGHT, 16.0).color(th::text3()));
    }
    head_row
}

fn mobile_playlist_picker(s: &State, t: &ym_api::Track) -> (El, Vec<Entry>) {
    let lang = s.lang;
    let header = row()
        .w_full()
        .px(2.0)
        .py(4.0)
        .gap(12.0)
        .items_center()
        .child(
            row()
                .key("tm-pl-back")
                .role("button")
                .label(S::Back.get(lang))
                .w(36.0)
                .h(36.0)
                .radius(18.0)
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::veil(0.08))
                .hov(th::glass_hover())
                .glow_press(18.0)
                .on_press(|s: &mut State| {
                    if let Some(m) = &mut s.track_menu {
                        m.pl_pinned = false;
                    }
                })
                .child(icon(&icons::CHEVRON_LEFT, 17.0).color(th::text())),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(label(S::AddToPlaylist.get(lang), TextStyle::new(16.5, 680.0).family(th::SANS).lh(21.0), th::text()).truncate().min_w(0.0))
                .child(label(t.full_title(), TextStyle::new(12.5, 450.0).family(th::SANS).lh(16.0), th::text2()).truncate().min_w(0.0)),
        );

    let mut entries: Vec<Entry> = Vec::new();
    let tr_new = t.clone();
    entries.push(Entry::Row(
        row()
            .key("tm-pl-new")
            .role("button")
            .label(S::NewPlaylist.get(lang))
            .w_full()
            .h(58.0)
            .px(10.0)
            .gap(12.0)
            .radius(13.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(13.0)
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.ask_new_playlist(Some(tr_new.clone()));
                tx.focus_when_shown("name-field", false);
            })
            .child(
                row()
                    .w(44.0)
                    .h(44.0)
                    .radius(10.0)
                    .center()
                    .fill(th::veil(0.08))
                    .child(icon(&icons::PLUS, 19.0).color(th::text())),
            )
            .child(label(S::NewPlaylist.get(lang), TextStyle::new(15.0, 580.0).family(th::SANS).lh(19.0), th::text()).truncate().min_w(0.0)),
    ));

    let own = s.own_playlists();
    if own.is_empty() {
        entries.push(Entry::Divider);
        entries.push(Entry::Row(
            row()
                .key("tm-pl-none")
                .w_full()
                .h(MENU_ROW)
                .px(12.0)
                .items_center()
                .child(label(S::NoOwnPlaylists.get(lang), th::SMALL, th::text3())),
        ));
    } else {
        entries.push(Entry::Divider);
        for p in own.into_iter().take(30) {
            let (uid, kind, title) = (p.owner_uid(), p.kind, p.title.clone());
            let tr = t.clone();
            let count_sub = p.track_count.map(|n| lang.tracks(n as usize));
            let mut info = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(label(p.title.clone(), TextStyle::new(15.0, 580.0).family(th::SANS).lh(19.0), th::text()).truncate().min_w(0.0));
            if let Some(sub) = count_sub {
                info = info.child(label(sub, TextStyle::new(12.0, 440.0).family(th::SANS).lh(15.0), th::text2()).truncate().min_w(0.0));
            }
            entries.push(Entry::Row(
                row()
                    .key(format!("tm-pl-{uid}-{kind}"))
                    .role("button")
                    .label(p.title.as_str())
                    .w_full()
                    .h(58.0)
                    .px(10.0)
                    .gap(12.0)
                    .radius(13.0)
                    .items_center()
                    .cursor(Cursor::Pointer)
                    .hov(th::glass_hover())
                    .glow_press(13.0)
                    .on_press(move |s: &mut State| s.add_to_playlist(uid, kind, &title, &tr))
                    .child(kit::cover_sm(s, p.cover_template(), 44.0, 10.0))
                    .child(info)
                    .child(icon(&icons::PLUS, 16.0).color(th::text3())),
            ));
        }
    }
    (header, entries)
}

pub fn overlay(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(m) = &s.track_menu else { return el() };
    kit::begin_menu_measure();
    let (list, add_at) = track_entries(s, m);
    let menu_w = kit::finish_menu_measure().clamp(216.0, 340.0).min((w - 2.0 * EDGE).max(216.0));
    if kit::is_mobile() {
        if m.pl_pinned {
            let (pl_header, pl_entries) = mobile_playlist_picker(s, &m.track);
            return bottom_sheet("tmenu", s.tmenu.t, s.tmenu_open, s.tmenu_open, h, s.sheet_drag.t, Some(pl_header), pl_entries, State::close_track_menu);
        }
        let header = mobile_track_header(s, &m.track);
        return bottom_sheet("tmenu", s.tmenu.t, s.tmenu_open, s.tmenu_open, h, s.sheet_drag.t, Some(header), list, State::close_track_menu);
    }
    let flow = place_w(cx, &m.anchor, menu_w, height(&list), w, h);
    let row_off = add_at.map(|idx| PAD + list[..idx].iter().map(Entry::height).sum::<f32>());
    // The card keeps its dismissal scrim (`open`) but is not modal itself: the modal lives on
    // the root below, which holds the main menu and the submenu together. A modal card plus a
    // modal submenu would each make the other inert, and the row would lose hover in a loop.
    // The scrim matters because the root modal cannot dismiss on an outside click: the root
    // spans the whole window, so no point is ever outside it. The scrim under the cards is
    // what closes the menu when the press lands anywhere else.
    let main = flow_menu("tmenu", s.tmenu.t, s.tmenu_open, false, h, s.sheet_drag.t, &flow, list, State::close_track_menu);
    let show_sub = (m.pl_hover || m.pl_panel_hover || m.pl_bridge_hover || m.pl_pinned) && s.tmenu_open;
    // The root wraps the main menu whether or not the submenu is shown. Reparenting the main
    // menu when the submenu appears would drop the row's hover and reopen it in a loop.
    let mut root = el()
        .key("tmenu-root")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .transition(rune::Transition::none())
        .instant_changes()
        .child(main);
    if s.tmenu_open {
        root = root.modal(true, State::close_track_menu);
    }
    let Some(row_off) = row_off.filter(|_| show_sub) else { return root };
    kit::begin_menu_measure();
    let sub = playlist_choices(s, &m.track);
    let sub_w = kit::finish_menu_measure().clamp(204.0, 320.0).min((w - 2.0 * EDGE).max(204.0));
    let sub_h = height(&sub);
    let [tx, ty, tw, _] = flow.to;
    let row_y = ty + row_off;
    let on_right = tx + tw + 8.0 + sub_w + EDGE <= w;
    let sub_x = if on_right { tx + tw + 8.0 } else { (tx - sub_w - 8.0).clamp(EDGE, (w - sub_w - EDGE).max(EDGE)) };
    let sub_y = row_y.clamp(EDGE, (h - sub_h - EDGE).max(EDGE));
    let mut items = col().key("tm-sub-items").w(sub_w).h(sub_h).padding(PAD).transition(rune::Transition::none());
    for entry in sub {
        items = items.child(match entry {
            Entry::Row(r) => r,
            Entry::Divider => divider(),
            Entry::Head(hd) => hd,
            Entry::Block(b, _) => b,
        });
    }
    let shadow_col = th::rgba(0x000000, if th::light() { 0.14 } else { 0.46 });
    let panel = el()
        .key("tm-sub-card")
        .absolute(sub_x, sub_y)
        .w(sub_w)
        .h(sub_h)
        .radius(RADIUS)
        .continuous_corners()
        .shadow(14.0, 36.0, shadow_col)
        .children(frost(RADIUS, 1.0))
        .transition(rune::Transition::none())
        .hover_delays(std::time::Duration::ZERO, std::time::Duration::from_millis(360))
        .on_hover_change(|s: &mut State, over: bool, _tx: &mut rune::Tx| {
            if let Some(m) = &mut s.track_menu {
                m.pl_panel_hover = over;
            }
        })
        // Absorb presses on the panel's empty ground (padding between rows) so they do not
        // fall through to the dismissal scrim under the cards and close the menu.
        .on_press(|_s: &mut State| {})
        .on_secondary_press(|_s: &mut State, _, _| {})
        .child(items);
    // Safe zone across the gap: it spans both panels' heights, so a diagonal move from the
    // row to any submenu item crosses hovered ground instead of the gap between the panels.
    // The leave delays on the row, bridge and panel cover the part of the path that runs
    // over the main menu's other rows on the way to the gap.
    let bridge_y = row_y.min(sub_y);
    let bridge_h = (row_y + MENU_ROW).max(sub_y + sub_h) - bridge_y;
    let bridge = el()
        .key("tm-sub-bridge")
        .absolute(if on_right { tx + tw } else { sub_x + sub_w }, bridge_y)
        .w(8.0)
        .h(bridge_h)
        .transition(rune::Transition::none())
        .hover_delays(std::time::Duration::ZERO, std::time::Duration::from_millis(360))
        .on_hover_change(|s: &mut State, over: bool, _tx: &mut rune::Tx| {
            if let Some(m) = &mut s.track_menu {
                m.pl_bridge_hover = over;
            }
        })
        // A click in the gap lands here, not on the scrim below: the menu stays open.
        .on_press(|_s: &mut State| {})
        .on_secondary_press(|_s: &mut State, _, _| {});
    root.child(bridge).child(panel)
}
