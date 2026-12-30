use glint_core::api::{MixCard, Shelf, ShelfItem, ShelfKind, Track};
use rune::{Align, Cursor, El, TextStyle, Transition, col, el, icon, row};

use super::garden::{bug_layer, garden};
use super::shared::{
    CARD_GAP, album_card_lazy, artist_card_lazy, column, current_soft_cover, fit, heading_side, hscroll, hscroll_range, page_ambient_wash, playlist_card_lazy, row_arrows,
    track_card_lazy,
};
use crate::app::{DownloadState, Load, Page, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::design as ds;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};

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
    if let Some(browser) = mix_browser(s, w) {
        return kit::scroll_page_live("mix-browse", browser.mt(if mobile { 4.0 } else { 0.0 }));
    }
    let mut body =
        col().gap(gap).mt(if mobile { 4.0 } else { 0.0 }).child(page_ambient_wash(w, "ex-ambient", s.pal().accent, current_soft_cover(s), if mobile { 260.0 } else { 380.0 }));
    match &s.home {
        Load::Ready(shelves) => {
            let mut order: Vec<usize> = (0..shelves.len()).collect();
            order.sort_by_key(|&i| match shelves[i].kind {
                ShelfKind::Mixes => (0, i),
                ShelfKind::NewReleases => (1, i),
                ShelfKind::Chart => (2, i),
                ShelfKind::Personal => (3, i),
                ShelfKind::Editorial => (4, i),
                ShelfKind::Catalog => (5, i),
            });
            let mut waves_inserted = false;
            let mut step = 0usize;
            for i in order {
                let sh = &shelves[i];
                if sh.items.is_empty() {
                    continue;
                }
                if matches!(sh.kind, ShelfKind::Chart | ShelfKind::Personal | ShelfKind::Editorial | ShelfKind::Catalog) && !waves_inserted {
                    if let Some(waves) = explore_waves_shelf(s, w, mobile) {
                        body = body.child(kit::rise(waves, step.min(3)));
                        step += 1;
                    }
                    waves_inserted = true;
                }
                body = body.child(kit::rise(shelf(s, "ex-", i, sh, w), step.min(3)));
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

pub(super) fn mix_browser(s: &State, w: f32) -> Option<El> {
    let mv = s.mix_view.as_ref()?;
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let tint = parse_hex_tint(mv.color.as_deref(), s.pal().accent);
    let soft_cover = mv.cover.as_deref().and_then(|tpl| State::cover_key_px(Some(tpl), crate::art::COVER_CARD)).and_then(|k| s.art.soft(&k)).or_else(|| current_soft_cover(s));
    let back = row()
        .key("mix-back")
        .role("button")
        .label(S::Back.get(lang))
        .h(36.0)
        .pl(10.0)
        .pr(14.0)
        .gap(5.0)
        .radius(18.0)
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .glow_press(18.0)
        .on_press(|s: &mut State| s.close_mix())
        .child(ds::surface_glass_layer(crate::fx::SurfaceGlass::Control, 18.0, 0.0, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(18.0).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()))
        .child(icon(&icons::CHEVRON_LEFT, 15.0).color(th::text()))
        .child(label(S::Back.get(lang).to_owned(), th::BODY_M, th::text()));
    let head = row()
        .key("mix-head")
        .w_full()
        .gap(14.0)
        .items_center()
        .child(back)
        .child(label(mv.title.clone(), if mobile { th::H2 } else { th::RELEASE_S }, th::text()).truncate().grow(1.0).min_w(0.0));
    let mut body = col()
        .key("mix-body")
        .w_full()
        .gap(if mobile { 16.0 } else { 24.0 })
        .child(page_ambient_wash(w, format!("mix-ambient-{}", mv.target), tint, soft_cover, if mobile { 240.0 } else { 360.0 }))
        .child(head);
    match &mv.shelves {
        Load::Ready(shelves) if shelves.is_empty() => {
            body = body.child(kit::empty(&s.pal(), crate::ui::shapes::Ill::Lens, S::NoResults.get(lang)));
        }
        Load::Ready(shelves) => {
            for (idx, sh) in shelves.iter().enumerate() {
                if sh.items.is_empty() {
                    continue;
                }
                body = body.child(kit::rise(shelf(s, "mix-", idx, sh, w), idx.min(3)));
            }
        }
        Load::Failed(_) => {
            if let Some(e) = kit::list_state(&mv.shelves, s) {
                body = body.child(e);
            }
        }
        _ => {
            for i in 0..3 {
                body = body.child(shelf_bones(w, i));
            }
        }
    }
    Some(body)
}

fn explore_waves_shelf(s: &State, w: f32, mobile: bool) -> Option<El> {
    let items: Vec<_> = s.wheel_waves.iter().filter(|wv| !wv.control_accent && !wv.name.contains("Встряхнуть")).take(14).collect();
    if items.is_empty() {
        return None;
    }
    let light = th::light();
    let card_w = if mobile { 130.0 } else { fit(w, 152.0, CARD_GAP, 8).1 };
    let card_h = if mobile { 98.0 } else { 116.0 };
    let row_key = "ex-waves-row".to_owned();
    let cards: Vec<El> = items
        .iter()
        .enumerate()
        .map(|(idx, wv)| {
            let tint = match wv.color {
                Some([r, g, b]) => th::srgb([f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0]),
                None => s.pal().accent,
            };
            let bg_top = tint.alpha(if light { 0.13 } else { 0.17 });
            let bg_bot = tint.alpha(if light { 0.04 } else { 0.05 });
            let rim = th::border_subtle();
            let icon_s = if mobile { 44.0 } else { 48.0 };
            let art = if wv.cover.is_some() {
                let r = if wv.round { icon_s * 0.5 } else { 11.0 };
                kit::wheel_art(s, wv.cover.as_deref(), icon_s, r)
            } else {
                row().w(icon_s).h(icon_s).center().child(kit::wave_glyph(28.0, tint))
            };
            let key_id = wv.key();
            let title_style = TextStyle::new(if mobile { 13.0 } else { 13.5 }, 620.0).family(th::SANS).lh(16.5);
            col()
                .key(format!("ex-wave-{idx}-{key_id}"))
                .role("button")
                .label(wv.name.as_str())
                .w(card_w)
                .min_w(card_w)
                .max_w(card_w)
                .h(card_h)
                .padding(12.0)
                .gap(8.0)
                .radius(18.0)
                .continuous_corners()
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .linear_gradient(std::f32::consts::PI, [(0.0, bg_top), (1.0, bg_bot)])
                .border(0.75, rim)
                .hov(th::glass_hover())
                .glow_press(18.0)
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

fn chart_track_row(s: &State, t: &Track, shelf_idx: usize, rank: usize, show_rank: bool, prefix: &str, mobile: bool) -> El {
    let lang = s.lang;
    let playing = s.current().is_some_and(|c| c.id == t.id);
    let ink = if playing { s.pal().accent } else { th::text() };
    let id = t.id.clone();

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
        .px(8.0)
        .gap(10.0)
        .radius(crate::ui::design::row_r())
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .hov_group()
        .fill(if playing { th::veil(0.07) } else { rune::Color::TRANSPARENT })
        .hov(th::veil(0.06))
        .press(th::veil(0.10))
        .on_press(move |s: &mut State| s.play_shelf_track(shelf_idx, &id));
    if show_rank {
        let rank_col = if rank <= 3 { s.pal().accent } else { th::text3() };
        r = r.child(
            label(rank.to_string(), TextStyle::new(12.5, if rank <= 3 { 700.0 } else { 520.0 }).family(th::SANS).lh(16.0).features("'tnum' 1"), rank_col)
                .w(20.0)
                .align(Align::Center),
        );
    }
    r = r.child(cover).child(meta);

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
        return shelf_inner(s, prefix, shelf_idx, sh, cw + kit::rail_w() + 2.0 * kit::page_pad());
    }
    let title = sh.title.as_deref().filter(|t| !t.is_empty()).unwrap_or_else(|| S::ShelfChart.get(s.lang));
    let more = sh.playlist_link.map(|(uid, kind)| {
        kit::more_link(format!("{prefix}shelf-more-{shelf_idx}"), S::ShowAll.get(s.lang)).on_press(move |s: &mut State| {
            s.go(Page::Playlist(uid, kind));
        })
    });
    let head = kit::heading(format!("{prefix}shelf-head-{shelf_idx}"), title, more);
    let show_rank = sh.kind == ShelfKind::Chart;
    let two_col = !mobile && cw >= 600.0 && tracks.len() > 4;
    let body = if two_col {
        let mut left = col().grow(1.0).min_w(0.0).gap(2.0);
        let mut right = col().grow(1.0).min_w(0.0).gap(2.0);
        for (idx, t) in tracks.iter().take(4).enumerate() {
            left = left.child(chart_track_row(s, t, shelf_idx, idx + 1, show_rank, prefix, false));
        }
        for (idx, t) in tracks.iter().skip(4).take(4).enumerate() {
            right = right.child(chart_track_row(s, t, shelf_idx, idx + 5, show_rank, prefix, false));
        }
        row().w_full().gap(16.0).child(left).child(right)
    } else {
        let mut list = col().w_full().gap(2.0);
        for (idx, t) in tracks.iter().take(if mobile { 6 } else { 8 }).enumerate() {
            list = list.child(chart_track_row(s, t, shelf_idx, idx + 1, show_rank, prefix, mobile));
        }
        list
    };
    let body_el = if mobile { body } else { kit::bleed(body) };
    col().key(format!("{prefix}shelf-{shelf_idx}")).w_full().gap(10.0).child(head).child(body_el)
}

fn shelf_bones(w: f32, i: usize) -> El {
    let mobile = kit::is_mobile();
    let (n, size) = if mobile { (3usize, ((column(w) - CARD_GAP) / 2.28).clamp(132.0, 166.0).floor()) } else { fit(w, 168.0, CARD_GAP, 7) };
    let art_r = ds::cover_r_card();
    let head = row().key(format!("bone-shelf-head-{i}")).w_full().items_center().child(kit::text_bone(
        format!("bone-shelf-name-{i}"),
        th::SECTION.line_height,
        15.0,
        (176.0 - 20.0 * i as f32).max(116.0),
    ));
    let mut cards = row().key(format!("bone-shelf-row-{i}")).w_full().gap(CARD_GAP).py(6.0);
    for j in 0..n {
        let phase = 0.08 * (i * 2 + j) as f64;
        cards = cards.child(
            col().key(format!("bone-card-{i}-{j}")).w(size).gap(if mobile { 8.0 } else { 9.0 }).child(kit::bone_box_phase(size, size, art_r, phase)).child(
                col()
                    .w(size)
                    .gap(3.0)
                    .child(row().w(size).h(18.0).items_center().child(kit::bone_box_phase((size * 0.78).round(), 12.0, 6.0, phase + 0.05)))
                    .child(row().w(size).h(16.0).items_center().child(kit::bone_box_phase((size * 0.52).round(), 10.0, 5.0, phase + 0.09))),
            ),
        );
    }
    col().key(format!("bone-shelf-{i}")).w_full().gap(10.0).transition(kit::skeleton_transition()).child(head).child(cards)
}

fn parse_hex_tint(hex: Option<&str>, fallback: rune::Color) -> rune::Color {
    let Some(h) = hex.map(str::trim).map(|s| s.trim_start_matches('#')).filter(|s| s.len() == 6 && s.is_ascii()) else {
        return fallback;
    };
    let (Ok(r), Ok(g), Ok(b)) = (u8::from_str_radix(&h[0..2], 16), u8::from_str_radix(&h[2..4], 16), u8::from_str_radix(&h[4..6], 16)) else {
        return fallback;
    };
    th::srgb([f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0])
}

fn mix_card(s: &State, m: &MixCard, w: f32, h: f32, load_art: bool) -> El {
    let tint = parse_hex_tint(m.color.as_deref(), s.pal().accent);
    let title = m.title.clone();
    let target = m.target.clone();
    let cover_tpl = m.cover.clone();
    let color_hex = m.color.clone();
    let light = th::light();
    let art = if load_art { kit::cover_rect_card(s, m.cover.as_deref(), w, h) } else { el().w(w).h(h).fill(tint.alpha(0.28)) };
    let scrim = el()
        .absolute(0.0, 0.0)
        .w(w)
        .h(h)
        .linear_gradient(std::f32::consts::PI, [(0.0, th::rgba(0x000000, 0.0)), (0.56, th::rgba(0x000000, 0.14)), (1.0, th::rgba(0x000000, 0.72))]);
    let r = 18.0;
    el().key(format!("mix-card-{}", m.id))
        .role("button")
        .label(m.title.as_str())
        .w(w)
        .min_w(w)
        .max_w(w)
        .h(h)
        .min_h(h)
        .max_h(h)
        .radius(r)
        .continuous_corners()
        .clip_rounded(r)
        .shadow(6.0, 18.0, th::rgba(0x000000, if light { 0.12 } else { 0.34 }))
        .cursor(Cursor::Pointer)
        .fill(tint.alpha(0.30))
        .hov(th::glass_hover())
        .glow_press(r)
        .on_press(move |s: &mut State| s.open_mix(title.clone(), target.clone(), cover_tpl.clone(), color_hex.clone()))
        .child(art)
        .child(scrim)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().border(0.5, th::rgba(0xffffff, if light { 0.24 } else { 0.14 })))
        .child(
            col()
                .absolute(0.0, 0.0)
                .w(w)
                .h(h)
                .justify_end()
                .px(13.0)
                .pb(12.0)
                .child(label(m.title.clone(), TextStyle::new(15.0, 720.0).family(th::SANS).tracking(-0.15).lh(18.5), th::rgb(0xffffff)).truncate().max_w(w - 26.0)),
        )
}

fn mix_cards_shelf(s: &State, p: &str, i: usize, sh: &Shelf, w: f32) -> El {
    let mobile = kit::is_mobile();
    let card_w = if mobile { 142.0 } else { fit(w, 168.0, CARD_GAP, 7).1 };
    let card_h = card_w;
    let row_key = format!("{p}mix-row-{i}");
    let mixes: Vec<&MixCard> = sh.items.iter().filter_map(|it| if let ShelfItem::Mix(m) = it { Some(m) } else { None }).collect();
    let vis = hscroll_range(&row_key, mixes.len(), card_w, w);
    let cards: Vec<El> = mixes.iter().enumerate().map(|(idx, m)| mix_card(s, m, card_w, card_h, vis.contains(&idx))).collect();
    let title = sh.title.as_deref().filter(|t| !t.is_empty()).unwrap_or_else(|| S::MusicSelections.get(s.lang));
    let head = kit::heading(format!("{p}shelf-head-{i}"), title, row_arrows(s, &row_key, mixes.len(), card_w, w));
    col().key(format!("{p}shelf-{i}")).gap(10.0).child(head).child(hscroll(s, row_key, card_w, cards))
}

pub(super) fn shelf(s: &State, p: &str, i: usize, sh: &Shelf, w: f32) -> El {
    if sh.kind == ShelfKind::Mixes {
        return mix_cards_shelf(s, p, i, sh, w);
    }
    let all_tracks = !sh.items.is_empty() && sh.items.iter().all(|it| matches!(it, ShelfItem::Track(_)));
    if sh.kind == ShelfKind::Chart || all_tracks {
        return ranked_chart(s, p, i, sh, column(w), kit::is_mobile());
    }
    shelf_inner(s, p, i, sh, w)
}

fn shelf_inner(s: &State, p: &str, i: usize, sh: &Shelf, w: f32) -> El {
    let lang = s.lang;
    let fallback_title = match sh.kind {
        ShelfKind::Personal => S::ShelfPersonal,
        ShelfKind::Editorial | ShelfKind::Catalog => S::ShelfEditorial,
        ShelfKind::NewReleases => S::ShelfNew,
        ShelfKind::Chart => S::ShelfChart,
        ShelfKind::Mixes => S::MusicSelections,
    };
    let title = sh.title.as_deref().filter(|t| !t.is_empty()).unwrap_or_else(|| fallback_title.get(lang));
    let size = if kit::is_mobile() { ((column(w) - CARD_GAP) / 2.28).clamp(132.0, 166.0).floor() } else { fit(w, 168.0, CARD_GAP, 7).1 };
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
                ShelfItem::Artist(ar) => artist_card_lazy(s, ar, size, load),
                ShelfItem::Mix(m) => mix_card(s, m, size, size, load),
            }
        })
        .collect();
    let more = sh.playlist_link.map(|(uid, kind)| {
        kit::more_link(format!("{p}shelf-more-{i}"), S::ShowAll.get(lang)).on_press(move |s: &mut State| {
            s.go(Page::Playlist(uid, kind));
        })
    });
    let side = heading_side(row_arrows(s, &row_key, items.len(), size, w), more);
    let head = kit::heading(format!("{p}shelf-head-{i}"), title, side);
    col().key(format!("{p}shelf-{i}")).gap(10.0).child(head).child(hscroll(s, row_key, size, cards))
}
