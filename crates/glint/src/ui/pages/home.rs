//! Home page (full-height fluid Wave stage + infinite arc wheel) and dedicated Explore page
//! (New Releases, Ranked Chart, Personal playlists, My Waves by mood, and Editorial picks).

use rune::{Align, Cursor, El, TextStyle, Transition, col, el, icon, row};
use ym_api::{Shelf, ShelfItem, ShelfKind, Track};

use super::garden::{bug_layer, garden};
use super::shared::{CARD_GAP, CARD_R, GRID_GAP, album_card_lazy, column, fit, hscroll, hscroll_range, playlist_card_lazy, row_arrows, track_card_lazy};
use crate::app::{DownloadState, Load, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};

/// Home screen: full-height 3D-textured fluid Wave stage paired with the infinite My Wave arc wheel.
pub(super) fn home(s: &State, w: f32, h: f32) -> El {
    crate::app::clear_page_key();
    let rail = kit::rail_w();
    let page_w = (w - rail).max(280.0);
    let mut top = el().key("home-top").w(page_w).h(h).transition(Transition::none()).instant_changes().child(garden(s, page_w, h));
    if s.bugs_alive() && s.swarm.seed == s.home_seed && !s.np_open {
        top = top.child(bug_layer(s));
    }
    row().key("home").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).transition(Transition::none()).instant_changes().child(top)
}

/// Dedicated Explore page: New Releases -> Chart -> Personal -> My Waves -> Editorial picks.
pub(super) fn explore(s: &State, w: f32) -> El {
    let cw = column(w);
    let mobile = kit::is_mobile();
    let gap = if mobile {
        16.0
    } else if cw < 840.0 {
        20.0
    } else {
        26.0
    };
    let mut body = col().gap(gap).mt(if mobile { 4.0 } else { 0.0 });
    match &s.home {
        Load::Ready(shelves) => {
            let mut order: Vec<usize> = (0..shelves.len()).collect();
            order.sort_by_key(|&i| match shelves[i].kind {
                ShelfKind::NewReleases => (0, std::cmp::Reverse(shelves[i].items.len())),
                ShelfKind::Chart => (1, std::cmp::Reverse(shelves[i].items.len())),
                ShelfKind::Personal => (2, std::cmp::Reverse(shelves[i].items.len())),
                ShelfKind::Editorial => (4, std::cmp::Reverse(shelves[i].items.len())),
            });
            let mut waves_inserted = false;
            let mut step = 0usize;
            for i in order {
                let sh = &shelves[i];
                if sh.items.is_empty() {
                    continue;
                }
                if sh.kind == ShelfKind::Editorial && !waves_inserted {
                    if let Some(waves) = explore_waves_shelf(s, w, mobile) {
                        body = body.child(kit::rise(waves, step.min(3)));
                        step += 1;
                    }
                    waves_inserted = true;
                }
                if sh.kind == ShelfKind::Chart {
                    body = body.child(kit::rise(ranked_chart(s, "ex-", i, sh, cw, mobile), step.min(3)));
                } else {
                    body = body.child(kit::rise(shelf_inner(s, "ex-", i, sh, w), step.min(3)));
                }
                step += 1;
            }
            if !waves_inserted && let Some(waves) = explore_waves_shelf(s, w, mobile) {
                body = body.child(kit::rise(waves, step.min(3)));
            }
        }
        Load::Failed(_) => {
            if let Some(e) = kit::list_state(&s.home, s) {
                body = body.child(e);
            }
        }
        _ => {
            for i in 0..3 {
                body = body.child(shelf_bones(w, i));
            }
        }
    }
    kit::scroll_page_live("explore", body)
}

/// Horizontal My Waves shelf (moods / activities / artist styles) placed right after Personal playlists.
fn explore_waves_shelf(s: &State, w: f32, mobile: bool) -> Option<El> {
    let items: Vec<_> = s.wheel_waves.iter().filter(|wv| !wv.control_accent && !wv.name.contains("Встряхнуть")).take(14).collect();
    if items.is_empty() {
        return None;
    }
    let light = th::light();
    let card_w = if mobile {
        126.0
    } else if kit::is_tablet() {
        144.0
    } else {
        156.0
    };
    let card_h = if mobile {
        98.0
    } else if kit::is_tablet() {
        110.0
    } else {
        122.0
    };
    let row_key = "ex-waves-row".to_owned();
    let cards: Vec<El> = items
        .iter()
        .enumerate()
        .map(|(idx, wv)| {
            let tint = match wv.color {
                Some([r, g, b]) => th::srgb([f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0]),
                None => s.pal().accent,
            };
            let bg_top = tint.alpha(if light { 0.16 } else { 0.24 });
            let bg_bot = tint.alpha(if light { 0.05 } else { 0.08 });
            let icon_s = if mobile { 44.0 } else { 48.0 };
            let art = if wv.cover.is_some() {
                let r = if wv.round { icon_s * 0.5 } else { 10.0 };
                kit::wheel_art(s, wv.cover.as_deref(), icon_s, r)
            } else {
                row().w(icon_s).h(icon_s).center().child(kit::wave_glyph(30.0, tint))
            };
            let key_id = wv.key();
            let title_style = TextStyle::new(if mobile { 13.0 } else { 13.5 }, 640.0).family(th::SANS).lh(16.5);
            col()
                .key(format!("ex-wave-{idx}-{key_id}"))
                .role("button")
                .label(wv.name.as_str())
                .w(card_w)
                .h(card_h)
                .padding(12.0)
                .gap(8.0)
                .radius(22.0)
                .continuous_corners()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .linear_gradient(std::f32::consts::PI, [(0.0, bg_top), (1.0, bg_bot)])
                .hov(th::glass_hover())
                .glow_press(22.0)
                .on_press(move |s: &mut State| {
                    s.start_wave(&key_id);
                })
                .child(art)
                .child(label(wv.name.clone(), title_style, th::text()).wrap().max_lines(2).align(Align::Center).w(card_w - 20.0))
        })
        .collect();
    let head = kit::heading("ex-waves-head".to_owned(), S::WaveTitle.get(s.lang), row_arrows(s, &row_key, items.len(), card_w, w));
    Some(col().key("ex-waves").gap(10.0).child(head).child(hscroll(s, row_key, card_w, cards)))
}

fn chart_track_row(s: &State, t: &Track, shelf_idx: usize, rank: usize, prefix: &str, mobile: bool) -> El {
    let lang = s.lang;
    let playing = s.current().is_some_and(|c| c.id == t.id);
    let ink = if playing { s.pal().accent } else { th::text() };
    let id = t.id.clone();
    let rank_col = if rank == 1 {
        if th::light() { th::rgb(0xc07a00) } else { th::rgb(0xffdc4e) }
    } else if rank <= 3 {
        th::text()
    } else {
        th::text3()
    };
    let rank_label = label(format!("{rank:02}"), TextStyle::new(12.5, 700.0).family(th::SANS).lh(16.0), rank_col).w(22.0).align(Align::Center);

    let play_ic = if playing && s.player.playing { &icons::PAUSE } else { &icons::PLAY };
    let cov_r = crate::ui::design::cover_r_sm();
    let cover = el().w(40.0).h(40.0).radius(cov_r).continuous_corners().child(kit::cover_sm(s, t.cover_template(), 40.0, cov_r)).child(
        row()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(cov_r)
            .continuous_corners()
            .center()
            .fill(th::rgba(0x000000, 0.45))
            .gop(if playing { 0.85 } else { 0.0 }, 1.0)
            .child(icon(play_ic, 15.0).color(th::rgb(0xffffff))),
    );

    let title_style = TextStyle::new(14.0, 560.0).family(th::SANS).lh(18.0);
    let artist_style = TextStyle::new(12.0, 420.0).family(th::SANS).lh(15.5);
    let mut title_row = row().w_full().min_w(0.0).gap(5.0).items_center().child(label(t.full_title(), title_style, ink).truncate().min_w(0.0));
    if t.is_explicit() {
        title_row = title_row.child(kit::explicit_badge(s));
    }
    let meta = col().grow(1.0).min_w(0.0).gap(1.0).justify_center().child(title_row).child(label(t.artists_line(), artist_style, th::text2()).truncate().min_w(0.0));

    let mut r = row()
        .key(format!("{prefix}ch-row-{rank}-{}", t.id))
        .role("button")
        .label(t.full_title())
        .w_full()
        .h(52.0)
        .px(6.0)
        .gap(9.0)
        .radius(crate::ui::design::row_r())
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .hov_group()
        .fill(if playing { th::veil(0.07) } else { rune::Color::TRANSPARENT })
        .hov(th::veil(0.06))
        .press(th::veil(0.10))
        .on_press(move |s: &mut State| s.play_shelf_track(shelf_idx, &id))
        .child(rank_label)
        .child(cover)
        .child(meta);

    if mobile {
        let dl_done = matches!(s.downloads.get(&t.id), Some(DownloadState::Done));
        if dl_done {
            r = r.child(row().w(24.0).h(28.0).center().child(icon(&icons::DOWNLOAD, 15.0).color(th::rgb(0x3dd27f))));
        }
        let more_key = format!("{prefix}ch-more-{rank}-{}", t.id);
        let mk = more_key.clone();
        let tr_menu = t.clone();
        r = r.child(
            row()
                .key(more_key)
                .role("button")
                .label(S::More.get(lang))
                .w(30.0)
                .h(30.0)
                .radius(15.0)
                .center()
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .glow_press(15.0)
                .on_press(move |s: &mut State| s.open_track_menu(tr_menu.clone(), None, rune::PopupAnchor::Key(mk.clone())))
                .child(icon(&icons::MORE_VERT, 16.0).color(th::text3())),
        );
    } else {
        let liked = s.is_liked(&t.id);
        let t_like = t.clone();
        let heart = row()
            .key(format!("{prefix}ch-heart-{rank}-{}", t.id))
            .role("button")
            .label(if liked { S::Unlike.get(lang) } else { S::Like.get(lang) })
            .w(28.0)
            .h(28.0)
            .radius(14.0)
            .center()
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(14.0)
            .on_press(move |s: &mut State| s.toggle_like(&t_like))
            .child(icon(if liked { &icons::HEART_FILL } else { &icons::HEART }, 14.5).color(if liked { th::like_red() } else { th::text3() }));
        let t_menu = t.clone();
        let t_ctx = t.clone();
        let more_key = format!("{prefix}ch-more-{rank}-{}", t.id);
        let more_anchor = more_key.clone();
        let dur = label(crate::player::fmt_time(t.duration_ms.unwrap_or(0)), th::TIME, th::text3()).w(38.0).mr(6.0).align(Align::End);
        let more_btn = kit::ibtn_gop(more_key, &icons::MORE, 15.5, 28.0, th::text2(), S::More.get(lang))
            .on_press(move |s: &mut State| s.open_track_menu(t_menu.clone(), None, rune::PopupAnchor::Key(more_anchor.clone())));
        r = r.on_secondary_press(move |s: &mut State, press, _tx: &mut rune::Tx| s.open_track_menu(t_ctx.clone(), None, press.into())).child(heart).child(dur).child(more_btn);
    }
    r
}

fn ranked_chart(s: &State, prefix: &str, shelf_idx: usize, sh: &Shelf, cw: f32, mobile: bool) -> El {
    let tracks: Vec<&Track> = sh.items.iter().filter_map(|it| if let ShelfItem::Track(t) = it { Some(t) } else { None }).collect();
    if tracks.is_empty() {
        return shelf(s, prefix, shelf_idx, sh, cw + kit::rail_w() + 2.0 * kit::page_pad());
    }
    let head = kit::heading(format!("{prefix}shelf-head-{shelf_idx}"), S::ShelfChart.get(s.lang), None);
    let two_col = !mobile && cw >= 600.0 && tracks.len() > 4;
    let body = if two_col {
        let mut left = col().grow(1.0).min_w(0.0).gap(2.0);
        let mut right = col().grow(1.0).min_w(0.0).gap(2.0);
        for (idx, t) in tracks.iter().take(4).enumerate() {
            left = left.child(chart_track_row(s, t, shelf_idx, idx + 1, prefix, false));
        }
        for (idx, t) in tracks.iter().skip(4).take(4).enumerate() {
            right = right.child(chart_track_row(s, t, shelf_idx, idx + 5, prefix, false));
        }
        row().w_full().gap(16.0).child(left).child(right)
    } else {
        let mut list = col().w_full().gap(2.0);
        for (idx, t) in tracks.iter().take(if mobile { 6 } else { 8 }).enumerate() {
            list = list.child(chart_track_row(s, t, shelf_idx, idx + 1, prefix, mobile));
        }
        list
    };
    col().key(format!("{prefix}shelf-{shelf_idx}")).w_full().gap(10.0).child(head).child(body)
}

fn shelf_bones(w: f32, i: usize) -> El {
    let mobile = kit::is_mobile();
    let size = if mobile { ((column(w) - CARD_GAP) / 2.28).clamp(132.0, 166.0).floor() } else { fit(w, 148.0, GRID_GAP, 7).1.min(194.0) };
    let n = if mobile { 3 } else { (((column(w) + CARD_GAP) / (size + CARD_GAP)).floor() as usize).max(1) };
    let head = row().key(format!("bone-shelf-head-{i}")).w_full().items_center().child(kit::text_bone(
        format!("bone-shelf-name-{i}"),
        th::SECTION.line_height,
        16.0,
        (170.0 - 20.0 * i as f32).max(110.0),
    ));
    let mut cards = row().key(format!("bone-shelf-row-{i}")).w_full().gap(CARD_GAP).py(4.0);
    for j in 0..n {
        cards = cards.child(
            col().key(format!("bone-card-{i}-{j}")).w(size).gap(8.0).child(el().w(size).h(size).radius(CARD_R).fill(kit::bone_fill())).child(
                col()
                    .w(size)
                    .gap(5.0)
                    .child(el().w((size * 0.78).round()).h(12.0).radius(6.0).fill(kit::bone_fill()))
                    .child(el().w((size * 0.52).round()).h(10.0).radius(5.0).fill(kit::bone_fill())),
            ),
        );
    }
    col().key(format!("bone-shelf-{i}")).w_full().gap(10.0).transition(Transition::opacity().springs(th::RISE)).child(head).child(cards)
}

pub(super) fn shelf(s: &State, p: &str, i: usize, sh: &Shelf, w: f32) -> El {
    if sh.kind == ShelfKind::Chart {
        return ranked_chart(s, p, i, sh, column(w), kit::is_mobile());
    }
    shelf_inner(s, p, i, sh, w)
}

fn shelf_inner(s: &State, p: &str, i: usize, sh: &Shelf, w: f32) -> El {
    let lang = s.lang;
    let title = match sh.kind {
        ShelfKind::Personal => S::ShelfPersonal,
        ShelfKind::Editorial => S::ShelfEditorial,
        ShelfKind::NewReleases => S::ShelfNew,
        ShelfKind::Chart => S::ShelfChart,
    };
    let size = if kit::is_mobile() { ((column(w) - CARD_GAP) / 2.28).clamp(132.0, 166.0).floor() } else { fit(w, 148.0, GRID_GAP, 7).1.min(194.0) };
    let row_key = format!("{p}shelf-row-{i}");
    let items = &sh.items;
    let vis = hscroll_range(&row_key, items.len(), size, w);
    let cards: Vec<El> = items
        .iter()
        .enumerate()
        .map(|(idx, it)| {
            let load = vis.contains(&idx);
            match it {
                ShelfItem::Playlist(pl) => playlist_card_lazy(s, pl, size, load),
                ShelfItem::Album(a) => album_card_lazy(s, a, size, load),
                ShelfItem::Track(t) => track_card_lazy(s, t, size, i, load),
            }
        })
        .collect();
    let head = kit::heading(format!("{p}shelf-head-{i}"), title.get(lang), row_arrows(s, &row_key, items.len(), size, w));
    col().key(format!("{p}shelf-{i}")).gap(10.0).child(head).child(hscroll(s, row_key, size, cards))
}
