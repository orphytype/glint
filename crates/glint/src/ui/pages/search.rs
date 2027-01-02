use glint_core::api::{SearchResult, ShelfKind};
use rune::{Cursor, El, TextStyle, Transition, Tx, col, el, icon, row, text_input};

use super::home::{mix_browser, shelf};
use super::shared::{
    CARD_GAP, GRID_GAP, album_card_lazy, artist_card_lazy, card_row_h, current_soft_cover, fit, heading_side, hscroll, hscroll_range, page_ambient_wash, playlist_card_lazy,
    row_arrows, track_list, virtual_grid,
};
use crate::app::{Load, Page, SearchIdleTab, SearchTab, State};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::shapes::Ill;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, ListSrc, label},
};

const FIELD: TextStyle = TextStyle::new(14.5, 440.0).family(th::SANS).lh(19.0);
const SEARCH_H: f32 = 40.0;
const TOP_ROWS: usize = 4;
const SEARCH_TABS: [SearchTab; 5] = [SearchTab::All, SearchTab::Tracks, SearchTab::Artists, SearchTab::Albums, SearchTab::Playlists];

fn tab_name(tab: SearchTab, lang: Lang) -> &'static str {
    match tab {
        SearchTab::All => match lang {
            Lang::Ru => "Всё",
            Lang::En => "All",
        },
        SearchTab::Tracks => S::Tracks.get(lang),
        SearchTab::Albums => S::Albums.get(lang),
        SearchTab::Artists => S::Artists.get(lang),
        SearchTab::Playlists => S::Playlists.get(lang),
    }
}

pub(super) fn search(s: &State, w: f32) -> El {
    let p = s.pal();
    let lang = s.lang;
    let has_text = !s.search.edit.text.is_empty();
    let input = text_input(&s.search.edit, FIELD)
        .key("search-input")
        .single_line()
        .grow(1.0)
        .color(th::text())
        .placeholder(S::SearchHint.get(lang), th::text2().alpha(0.72))
        .caret(s.caret_color(s.search.edit.focused, p.accent), p.accent.alpha(0.30))
        .on_edit(|s: &mut State| &mut s.search.edit)
        .on_submit(|s: &mut State, _tx: &mut Tx| {
            let t = s.search.edit.text.clone();
            s.run_search(t);
            s.remember_search();
        });
    let clear = has_text.then(|| {
        kit::search_clear("search-clear", lang).on_press(|s: &mut State| {
            s.search.edit.clear();
            s.run_search(String::new());
            s.focus_search = true;
        })
    });
    let mobile = kit::is_mobile();
    let field = kit::search_field("search-field", if mobile { 42.0 } else { SEARCH_H }, input, clear);
    let in_mix = !has_text && s.mix_view.is_some();
    let mut body = col().gap(if mobile { 16.0 } else { 20.0 }).mt(if mobile { 2.0 } else { 0.0 });
    if !in_mix {
        body = body.child(page_ambient_wash(w, "sr-ambient", p.accent, current_soft_cover(s), if mobile { 240.0 } else { 320.0 }));
    }
    if !has_text {
        if let Some(browser) = mix_browser(s, w) {
            body = body.child(kit::rise(field.w_full(), 0)).child(browser);
            return kit::scroll_page("mix-browse", body);
        }
        let idle_tabs = [SearchIdleTab::Popular, SearchIdleTab::History];
        let tabs: Vec<(El, f32)> = idle_tabs
            .iter()
            .map(|&t| {
                let name = match t {
                    SearchIdleTab::Popular => S::PopularTab.get(lang),
                    SearchIdleTab::History => S::HistoryTab.get(lang),
                };
                let tw = kit::tab_pill_w(name, None);
                (kit::tab_pill_with_w(format!("sidle-{t:?}"), name, None, s.search.idle_tab == t, tw).on_press(move |s: &mut State| s.search.idle_tab = t), tw)
            })
            .collect();
        let at = usize::from(s.search.idle_tab == SearchIdleTab::History);
        if !mobile && w >= 760.0 {
            let top_bar = row().key("sr-idle-bar").w_full().gap(12.0).items_center().justify_between().child(field.grow(1.0).min_w(240.0).max_w(480.0)).child(kit::tab_track(
                "sidle-tabs",
                tabs,
                at,
            ));
            body = body.child(kit::rise(top_bar, 0));
        } else {
            body = body.child(kit::rise(field.w_full(), 0)).child(kit::rise(kit::tab_strip("sidle-tabs", tabs, at), 1));
        }
        match s.search.idle_tab {
            SearchIdleTab::Popular => {
                if let Some(sugg) = suggestions(s, w) {
                    body = body.child(sugg);
                }
            }
            SearchIdleTab::History => {
                let mut any_hist = false;
                if !s.settings.search_history.is_empty() {
                    body = body.child(kit::rise(history(s), 1));
                    any_hist = true;
                }
                if !s.listening_history.is_empty() {
                    let count = s.listening_history.len().min(12);
                    let list = track_list("sh-listening", count, ListSrc::History);
                    body = body.child(kit::rise(
                        col()
                            .gap(8.0)
                            .child(kit::heading(
                                "sh-listening-h",
                                S::ListeningHistory.get(lang),
                                Some(clear_link("sh-listening-clear", lang, |s: &mut State| s.clear_listening_history())),
                            ))
                            .child(list),
                        2,
                    ));
                    any_hist = true;
                }
                if !any_hist {
                    body = body.child(kit::empty(&p, Ill::Lens, S::HistoryEmpty.get(lang)));
                }
            }
        }
        return kit::scroll_page("search", body);
    }

    let counts = s.search.results.get().map(|r| [None, Some(r.tracks.results.len()), Some(r.artists.results.len()), Some(r.albums.results.len()), Some(r.playlists.results.len())]);
    let tabs = SEARCH_TABS
        .iter()
        .enumerate()
        .map(|(i, &tab)| {
            let n = counts.and_then(|c| c[i]).filter(|n| *n > 0);
            let name = tab_name(tab, lang);
            let tw = kit::tab_pill_w(name, n);
            (kit::tab_pill_with_w(format!("stab-{tab:?}"), name, n, s.search.tab == tab, tw).on_press(move |s: &mut State| s.set_search_tab(tab)), tw)
        })
        .collect();
    let at = SEARCH_TABS.iter().position(|t| *t == s.search.tab).unwrap_or(0);
    let tab_row = kit::tab_strip("stabs", tabs, at);
    let field_el = if mobile { field.w_full() } else { field.w_full().max_w(520.0) };
    body = body.child(kit::rise(field_el, 0)).child(kit::rise(tab_row, 1));

    let (cols, card) = fit(w, 148.0, GRID_GAP, 7);
    let tab = s.search.tab;
    let kind_loading = tab != SearchTab::All && s.search.more.is_loading();
    let content: El = match (&s.search.results, s.search_view()) {
        (Load::Failed(_), None) => kit::list_state(&s.search.results, s).unwrap_or_else(el),
        (Load::Loading, None) => search_skeleton(w),
        (_, Some(r)) => {
            let empty = match tab {
                SearchTab::All => r.is_empty(),
                SearchTab::Tracks => r.tracks.results.is_empty(),
                SearchTab::Albums => r.albums.results.is_empty(),
                SearchTab::Artists => r.artists.results.is_empty(),
                SearchTab::Playlists => r.playlists.results.is_empty(),
            };
            if empty && kind_loading {
                search_skeleton(w)
            } else if empty {
                kit::empty(&p, Ill::Lens, S::NoResults.get(lang))
            } else if let Some(other) = &s.search.relaid {
                col()
                    .w_full()
                    .gap(20.0)
                    .child(label(S::ShowingFor.get(lang).replace("{}", other), th::BODY, th::text2()).key("sr-relaid").truncate())
                    .child(results(s, r, tab, w, cols, card))
            } else {
                results(s, r, tab, w, cols, card)
            }
        }
        _ => el(),
    };
    body = body.child(kit::tab_body(format!("sr-tab-{tab:?}"), content));
    kit::scroll_page("search", body)
}

fn results(s: &State, r: &SearchResult, tab: SearchTab, w: f32, cols: usize, card: f32) -> El {
    let lang = s.lang;
    let to = |tab: SearchTab| move |s: &mut State| s.set_search_tab(tab);
    let mut tb = col().w_full().gap(24.0);
    match tab {
        SearchTab::All => {
            if let Some(top) = top_row(s, r, w) {
                tb = tb.child(kit::rise(top, 3));
            }
            if !r.artists.results.is_empty() {
                let ar_size = if kit::is_mobile() { (card * 0.86).floor() } else { fit(w, 144.0, CARD_GAP, 8).1 };
                let n = r.artists.results.len().min(14);
                let vis = hscroll_range("sr-artists", n, ar_size, w);
                let cards: Vec<El> = r.artists.results.iter().take(n).enumerate().map(|(idx, a)| artist_card_lazy(s, a, ar_size, vis.contains(&idx))).collect();
                let more = kit::more_link("sr-artists-more", S::ShowAll.get(lang)).on_press(to(SearchTab::Artists));
                let side = heading_side(row_arrows(s, "sr-artists", cards.len(), ar_size, w), Some(more));
                tb = tb.child(kit::rise(col().gap(14.0).child(kit::heading("sr-artists-h", S::Artists.get(lang), side)).child(hscroll(s, "sr-artists".into(), ar_size, cards)), 4));
            }
            if !r.albums.results.is_empty() {
                let n = r.albums.results.len().min(14);
                let vis = hscroll_range("sr-albums", n, card, w);
                let cards: Vec<El> = r.albums.results.iter().take(n).enumerate().map(|(idx, a)| album_card_lazy(s, a, card, vis.contains(&idx))).collect();
                let more = kit::more_link("sr-albums-more", S::ShowAll.get(lang)).on_press(to(SearchTab::Albums));
                let side = heading_side(row_arrows(s, "sr-albums", cards.len(), card, w), Some(more));
                tb = tb.child(kit::rise(col().gap(14.0).child(kit::heading("sr-albums-h", S::Albums.get(lang), side)).child(hscroll(s, "sr-albums".into(), card, cards)), 5));
            }
            if !r.playlists.results.is_empty() {
                let n = r.playlists.results.len().min(14);
                let vis = hscroll_range("sr-playlists", n, card, w);
                let cards: Vec<El> = r.playlists.results.iter().take(n).enumerate().map(|(idx, a)| playlist_card_lazy(s, a, card, vis.contains(&idx))).collect();
                let more = kit::more_link("sr-playlists-more", S::ShowAll.get(lang)).on_press(to(SearchTab::Playlists));
                let side = heading_side(row_arrows(s, "sr-playlists", cards.len(), card, w), Some(more));
                tb = tb
                    .child(kit::rise(col().gap(14.0).child(kit::heading("sr-playlists-h", S::Playlists.get(lang), side)).child(hscroll(s, "sr-playlists".into(), card, cards)), 6));
            }
        }
        SearchTab::Tracks => tb = tb.child(track_list("sr-rows", r.tracks.results.len(), ListSrc::Search)),
        SearchTab::Albums => {
            let n = r.albums.results.len().min(60);
            tb = tb.child(virtual_grid(format!("sr-al-grid-{cols}"), n, cols, card_row_h(card, false), move |s, pos, load_art| {
                s.search_view().and_then(|r| r.albums.results.get(pos)).map_or_else(el, |a| album_card_lazy(s, a, card, load_art))
            }));
        }
        SearchTab::Artists => {
            let n = r.artists.results.len().min(60);
            tb = tb.child(virtual_grid(format!("sr-ar-grid-{cols}"), n, cols, card_row_h(card, true), move |s, pos, load_art| {
                s.search_view().and_then(|r| r.artists.results.get(pos)).map_or_else(el, |a| artist_card_lazy(s, a, card, load_art))
            }));
        }
        SearchTab::Playlists => {
            let n = r.playlists.results.len().min(60);
            tb = tb.child(virtual_grid(format!("sr-pl-grid-{cols}"), n, cols, card_row_h(card, false), move |s, pos, load_art| {
                s.search_view().and_then(|r| r.playlists.results.get(pos)).map_or_else(el, |p| playlist_card_lazy(s, p, card, load_art))
            }));
        }
    }
    tb
}

fn clear_link(key: &str, lang: Lang, on: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key)
        .role("button")
        .label(S::ClearHistory.get(lang))
        .h(26.0)
        .px(10.0)
        .radius(13.0)
        .items_center()
        .cursor(Cursor::Pointer)
        .hov(th::veil(0.07))
        .press(th::veil(0.12))
        .on_press(on)
        .child(label(S::ClearHistory.get(lang).to_owned(), th::SMALL, th::text2()))
}

fn history(s: &State) -> El {
    let lang = s.lang;
    let clear = clear_link("sh-clear", lang, |s: &mut State| s.clear_search_history());
    let mut pills = row().key("sh-pills").w_full().gap(8.0).flex_wrap();
    for (i, q) in s.settings.search_history.iter().enumerate() {
        let (again, gone) = (q.clone(), q.clone());
        let forget = row()
            .key(format!("sh-x-{i}"))
            .role("button")
            .label(S::Forget.get(lang))
            .help(S::Forget.get(lang))
            .w(22.0)
            .h(22.0)
            .radius(11.0)
            .center()
            .cursor(Cursor::Pointer)
            .hov_group()
            .hov(th::veil(0.10))
            .press(th::veil(0.16))
            .on_press(move |s: &mut State| s.forget_search(&gone))
            .child(icon(&icons::CLOSE, 12.0).color(th::text3()).gcol(th::text()));
        let mut pill = row()
            .key(format!("sh-{q}"))
            .role("button")
            .label(q.as_str())
            .h(34.0)
            .pl(12.0)
            .pr(6.0)
            .gap(7.0)
            .items_center()
            .radius(17.0)
            .continuous_corners()
            .cursor(Cursor::Pointer)
            .glow_press(17.0)
            .hov_group()
            .transition(kit::pop_in(0.92, 0.0, th::SOFT))
            .on_press(move |s: &mut State| s.search_again(&again));
        if th::light() {
            pill = pill.shadow(2.0, 6.0, th::rgba(0x111118, 0.05));
        }
        pills = pills.child(
            pill.child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, 17.0, 0.0, false))
                .child(el().absolute(0.0, 0.0).w_full().h_full().radius(17.0).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()))
                .child(icon(&icons::CLOCK, 14.0).color(th::text3()).gcol(th::text2()))
                .child(label(q.clone(), th::BODY, th::text2()).gcol(th::text()).truncate().max_w(240.0))
                .child(forget),
        );
    }
    let head = row().w_full().h(24.0).items_center().child(kit::caps(S::RecentSearches.get(lang), th::text3())).child(el().grow(1.0)).child(clear);
    col().key("sh").gap(10.0).child(head).child(pills)
}

fn suggestions(s: &State, w: f32) -> Option<El> {
    let Load::Ready(shelves) = &s.home else { return None };
    let mut order: Vec<usize> = (0..shelves.len()).filter(|&i| !shelves[i].items.is_empty() && shelves[i].kind != ShelfKind::Personal).collect();
    order.sort_by_key(|&i| match shelves[i].kind {
        ShelfKind::Mixes => (0, i),
        ShelfKind::Catalog => (1, i),
        ShelfKind::Editorial => (2, i),
        ShelfKind::Chart => (3, i),
        ShelfKind::NewReleases => (4, i),
        ShelfKind::Personal => (5, i),
    });
    let mut out = col().key("sugg").gap(22.0).mt(2.0).transition(Transition::none());
    let mut any = false;
    for (n, i) in order.into_iter().enumerate() {
        out = out.child(kit::rise(shelf(s, "sr-", i, &shelves[i], w), (n + 1).min(4)));
        any = true;
    }
    any.then_some(out)
}

fn top_row(s: &State, r: &SearchResult, _w: f32) -> Option<El> {
    let lang = s.lang;
    let tracks = &r.tracks.results;
    let best = top_card(s, r);
    if best.is_none() && tracks.is_empty() {
        return None;
    }
    let mut out = col().key("sr-top").w_full().gap(28.0);
    if let Some(b) = best {
        out = out.child(col().w_full().gap(14.0).child(kit::heading("sr-best-h", S::TopResult.get(lang), None)).child(b));
    }
    if !tracks.is_empty() {
        let more = (tracks.len() > TOP_ROWS).then(|| kit::more_link("sr-tracks-more", S::ShowAll.get(lang)).on_press(|s: &mut State| s.set_search_tab(SearchTab::Tracks)));
        let rows = tracks.iter().take(TOP_ROWS).enumerate().map(|(i, t)| kit::track_row(s, t, i + 1, ListSrc::Search)).collect::<Vec<_>>();
        out = out.child(
            col().key("sr-top-tracks").w_full().gap(10.0).child(kit::list_heading("sr-tracks-h", S::Tracks.get(lang), more)).child(kit::bleed(col().gap(2.0).children(rows))),
        );
    }
    Some(out)
}

const BEST_COVER: f32 = 88.0;
const BEST_PAD: f32 = 14.0;
const BEST_R: f32 = 18.0;
const BEST_PLAY: f32 = 36.0;

fn search_skeleton(_w: f32) -> El {
    let mobile = kit::is_mobile();
    let tracks = kit::bleed(kit::track_bones("sr-bone-tracks", if mobile { 6 } else { 4 }, true));
    if mobile {
        let top = row().key("sr-bone-card").w_full().py(6.0).gap(14.0).items_center().child(kit::bone_box_phase(68.0, 68.0, 14.0, 0.0)).child(
            col().grow(1.0).gap(7.0).child(kit::text_bone("sr-bone-s", 12.0, 9.0, 74.0)).child(kit::text_bone("sr-bone-h", 20.0, 15.0, 180.0)).child(kit::text_bone(
                "sr-bone-a",
                14.0,
                10.0,
                120.0,
            )),
        );
        return el().key("sr-loading").w_full().child(col().w_full().gap(18.0).child(top).child(tracks));
    }
    let card = crate::ui::design::block_surface(row().key("sr-bone-card").w_full().padding(BEST_PAD).gap(16.0).items_center(), BEST_R)
        .child(kit::bone_box_phase(BEST_COVER, BEST_COVER, 12.0, 0.0))
        .child(
            col().grow(1.0).min_w(0.0).gap(6.0).child(kit::text_bone("sr-bone-s", 14.0, 10.0, 80.0)).child(kit::text_bone("sr-bone-h", 22.0, 16.0, 220.0)).child(kit::text_bone(
                "sr-bone-a",
                14.0,
                10.0,
                140.0,
            )),
        )
        .child(kit::bone_box_phase(BEST_PLAY, BEST_PLAY, BEST_PLAY * 0.5, 0.16));
    el().key("sr-loading").w_full().child(col().w_full().gap(24.0).child(card).child(tracks))
}

fn top_card(s: &State, r: &SearchResult) -> Option<El> {
    let lang = s.lang;
    let q = crate::fuzzy_match::Query::new(s.search.relaid.as_deref().unwrap_or(&s.search.query));
    let artist = r.artists.results.first().filter(|a| q.as_ref().is_some_and(|q| q.matches(&[&a.name])));
    let base = |key: String, name: &str| {
        crate::ui::design::block_surface(row().key(key).role("button").label(name).w_full().padding(BEST_PAD).gap(16.0).items_center(), BEST_R)
            .cursor(Cursor::Pointer)
            .hov(th::surface_hover())
            .press(th::glass_press())
            .hov_group()
    };
    let says = |kind: &str, title: String, sub: String| {
        let mut c = col().grow(1.0).min_w(0.0).gap(3.0).child(label(kind.to_owned(), th::LABEL, th::text3())).child(label(title, th::H1, th::text()).truncate().min_w(0.0));
        if !sub.is_empty() {
            c = c.child(label(sub, th::BODY, th::text2()).truncate().min_w(0.0));
        }
        c
    };
    if let Some(a) = artist {
        let id = a.id.clone();
        let card = base(format!("sr-best-ar-{}", a.id), &a.name)
            .on_press(move |s: &mut State| s.go(Page::Artist(id.clone())))
            .child(kit::cover(s, a.cover_template(), BEST_COVER, BEST_COVER * 0.5))
            .child(says(S::Artist.get(lang), a.name.clone(), String::new()))
            .child(icon(&icons::CHEVRON_RIGHT, 18.0).color(th::text3()).gcol(th::text()).mr(6.0));
        return Some(card);
    }
    let t = r.tracks.results.first()?;
    let (id, id2) = (t.id.clone(), t.id.clone());
    let title = t.full_title();
    let playing = s.current().is_some_and(|c| c.id == t.id) && s.player.playing;
    let play =
        kit::play_circle_btn("sr-best-play", playing, BEST_PLAY, false, if playing { S::Pause.get(lang) } else { S::Play.get(lang) }).mr(6.0).on_press(move |s: &mut State| {
            if s.current().is_some_and(|c| c.id == id2) {
                s.toggle_pause();
            } else {
                s.play_from_list(ListSrc::Search, &id2);
            }
        });
    let card = base(format!("sr-best-tr-{}", t.id), &title)
        .on_press(move |s: &mut State| s.play_from_list(ListSrc::Search, &id))
        .child(kit::cover(s, t.cover_template(), BEST_COVER, 12.0))
        .child(says(S::Track.get(lang), title.clone(), t.artists_line()))
        .child(play);
    Some(card)
}
