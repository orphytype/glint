//! Track context menu (row right-click / "..." button and player menu) and playlist picker.

use rune::{Cx, El, Icon, PopupAnchor, col, el, icon, row};

use super::{EDGE, Entry, PAD, RADIUS, W, divider, flow_menu, height, place};
use crate::app::{DownloadState, NpTab, Page, Popover, Sheet, Source, State, Station, TrackMenu};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::{
    icons,
    kit::{MENU_ROW, frost, label, menu_row},
    np_icons,
};

/// Yandex Music URL for a track.
pub fn track_link(t: &ym_api::Track) -> String {
    match t.albums.first() {
        Some(a) => format!("https://music.yandex.ru/album/{}/track/{}", a.id, t.id),
        None => format!("https://music.yandex.ru/track/{}", t.id),
    }
}

/// "Artist — Title" string for clipboard copy.
pub fn track_line(t: &ym_api::Track) -> String {
    let who = t.artists_line();
    if who.is_empty() { t.full_title() } else { format!("{who} — {}", t.full_title()) }
}

fn track_entries(s: &State, m: &TrackMenu) -> (Vec<Entry>, Option<usize>) {
    let lang = s.lang;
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

    // 1. Primary actions (Yandex Music order: Like · My Wave by track · Download)
    let liked = s.is_liked(&t.id);
    let tr_like = t.clone();
    out.push(Entry::Row(
        row_of("tm-like", if liked { &icons::HEART_FILL } else { &icons::HEART }, if liked { S::Unlike.get(lang) } else { S::Like.get(lang) }).on_press(
            move |s: &mut State| {
                s.close_track_menu();
                s.toggle_like(&tr_like);
            },
        ),
    ));
    let station = Station::Track(t.id.clone());
    let name = t.full_title();
    out.push(Entry::Row(row_of("tm-wave", &icons::SPARKLE, S::WaveByTrack.get(lang)).on_press(move |s: &mut State| {
        s.close_track_menu();
        s.start_station(&station, &name);
    })));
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

    // 2. Queue actions (for track rows and queued tracks)
    if !m.player {
        let has_queue_actions = (m.queue_index.is_none() && s.current().is_some() && !is_current)
            || m.queue_index.is_some_and(|i| Some(i) > s.player.index);
        if has_queue_actions {
            group(&mut out);
        }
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

    // 3. Feedback, playlists & lyrics (Dislike · Add to playlist · Remove from playlist · Show lyrics)
    group(&mut out);
    let disliked = s.is_disliked(&t.id);
    let tr_bad = t.clone();
    out.push(Entry::Row(
        row_of("tm-dislike", &icons::DISLIKE, if disliked { S::RemoveDislike.get(lang) } else { S::Dislike.get(lang) }).on_press(move |s: &mut State| {
            s.close_track_menu();
            s.toggle_dislike(&tr_bad);
        }),
    ));
    let add_pl_at = Some(out.len());
    out.push(Entry::Row(
        row_of("tm-add-pl", &icons::PLAYLIST_ADD, S::AddToPlaylist.get(lang))
            .child(row().grow(1.0))
            .child(icon(&icons::CHEVRON_RIGHT, 13.0).color(th::text3()))
            .hover_delays(std::time::Duration::ZERO, std::time::Duration::from_millis(300))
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
    let show_lyrics = !(s.np_open && s.np_panel() == NpTab::Lyrics && is_current);
    if show_lyrics {
        let tr_lyr = t.clone();
        let cur = is_current;
        out.push(Entry::Row(row_of("tm-lyrics", &np_icons::LYRICS, S::ShowLyrics.get(lang)).on_press(move |s: &mut State| {
            s.close_track_menu();
            if !cur {
                s.play_queue(vec![tr_lyr.clone()], 0, Source::Manual);
            }
            s.set_np_tab(NpTab::Lyrics);
            s.set_np(true);
        })));
    }

    // 4. Share / copy & navigate (Copy link · Copy title · Go to album · Go to artist)
    group(&mut out);
    let link = track_link(t);
    out.push(Entry::Row(row_of("tm-share", &icons::COPY, S::CopyLink.get(lang)).on_press(move |s: &mut State, tx: &mut rune::Tx| {
        s.close_track_menu();
        tx.copy(link.clone());
        let text = s.tr(S::LinkCopied);
        s.toast(text);
    })));
    let line = track_line(t);
    out.push(Entry::Row(row_of("tm-copy", &icons::COPY, S::CopyTitle.get(lang)).on_press(move |s: &mut State, tx: &mut rune::Tx| {
        s.close_track_menu();
        tx.copy(line.clone());
        let text = s.tr(S::TitleCopied);
        s.toast(text);
    })));

    let here = |p: &Page| s.page == *p && !s.np_open;
    let album = t.albums.first().map(|a| a.id.clone()).filter(|id| !here(&Page::Album(id.clone())));
    let artists: Vec<&ym_api::Artist> = t.artists.iter().filter(|a| !a.id.is_empty() && !here(&Page::Artist(a.id.clone()))).take(3).collect();
    if let Some(id) = album {
        out.push(Entry::Row(row_of("tm-album", &icons::DISC, S::GoToAlbum.get(lang)).on_press(move |s: &mut State| s.go(Page::Album(id.clone())))));
    }
    for (i, a) in artists.into_iter().enumerate() {
        let id = a.id.clone();
        let text = if i == 0 && t.artists.len() == 1 { S::GoToArtist.get(lang) } else { a.name.as_str() };
        out.push(Entry::Row(menu_row(format!("tm-artist-{i}"), &icons::USER, text, false).on_press(move |s: &mut State| s.go(Page::Artist(id.clone())))));
    }

    // 5. Player tools & track info
    group(&mut out);
    if m.player && (s.np_open || s.page == Page::Home) {
        let anchor = match &m.anchor {
            PopupAnchor::Key(key) => key.clone(),
            _ => if s.np_open { "np-more" } else { "hm-more" }.to_owned(),
        };
        let look_anchor = anchor.clone();
        out.push(Entry::Row(row_of("tm-quality", np_icons::quality_icon(s.settings.quality), S::Quality.get(lang)).on_press(move |s: &mut State| {
            s.open_popover(Popover::Quality { anchor: anchor.clone() });
        })));
        if s.np_open {
            out.push(Entry::Row(row_of("tm-look", &np_icons::LOOK, S::StageLook.get(lang)).on_press(move |s: &mut State| {
                s.open_popover(Popover::Stage { anchor: look_anchor.clone() });
            })));
        }
    }
    if m.player {
        out.push(Entry::Row(row_of("tm-mini", &np_icons::MINI, S::MiniPlayer.get(lang)).on_press(|s: &mut State| {
            s.close_track_menu();
            s.toggle_mini_player();
        })));
    }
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
pub fn overlay(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(m) = &s.track_menu else { return el() };
    let (list, add_at) = track_entries(s, m);
    let flow = place(cx, &m.anchor, height(&list), w, h);
    let row_off = add_at.map(|idx| PAD + list[..idx].iter().map(Entry::height).sum::<f32>());
    // The card keeps its dismissal scrim (`open`) but is not modal itself: the modal lives on
    // the root below, which holds the main menu and the submenu together. A modal card plus a
    // modal submenu would each make the other inert, and the row would lose hover in a loop.
    // The scrim matters because the root modal cannot dismiss on an outside click: the root
    // spans the whole window, so no point is ever outside it. The scrim under the cards is
    // what closes the menu when the press lands anywhere else.
    let main = flow_menu("tmenu", s.tmenu.t, s.tmenu_open, false, &flow, list, State::close_track_menu);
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
    let sub = playlist_choices(s, &m.track);
    let sub_h = height(&sub);
    let [tx, ty, tw, _] = flow.to;
    let row_y = ty + row_off;
    let on_right = tx + tw + 8.0 + W + EDGE <= w;
    let sub_x = if on_right { tx + tw + 8.0 } else { (tx - W - 8.0).clamp(EDGE, (w - W - EDGE).max(EDGE)) };
    let sub_y = row_y.clamp(EDGE, (h - sub_h - EDGE).max(EDGE));
    let mut items = col().key("tm-sub-items").w(W).h(sub_h).padding(PAD).transition(rune::Transition::none());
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
        .w(W)
        .h(sub_h)
        .radius(RADIUS)
        .shadow(14.0, 36.0, shadow_col)
        .children(frost(RADIUS, 1.0))
        .transition(rune::Transition::none())
        .hover_delays(std::time::Duration::ZERO, std::time::Duration::from_millis(300))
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
        .absolute(if on_right { tx + tw } else { sub_x + W }, bridge_y)
        .w(8.0)
        .h(bridge_h)
        .transition(rune::Transition::none())
        .hover_delays(std::time::Duration::ZERO, std::time::Duration::from_millis(300))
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
