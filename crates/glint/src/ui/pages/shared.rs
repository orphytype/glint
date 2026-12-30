use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

use glint_core::api::{Album, Artist, Playlist, ShelfItem, Track};
use rune::{Align, Cursor, El, GrowthSpec, TextStyle, Tx, col, el, icon, row};

use crate::app::{CardMenu, Load, Page, Popover, Source, State, Station};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, ListSrc, PAGE_MAX, label};

pub(super) const CARD_GAP: f32 = 14.0;
pub(super) const GRID_GAP: f32 = 14.0;

static HSCROLL_DIRTY: AtomicBool = AtomicBool::new(false);

pub fn take_hscroll_dirty() -> bool {
    HSCROLL_DIRTY.swap(false, Ordering::Relaxed)
}

static ROWS_MAP: LazyLock<Mutex<HashMap<String, [f32; 3]>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static GOING_MAP: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static VROWS_MAP: LazyLock<Mutex<HashMap<String, std::ops::Range<usize>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn rows_map() -> &'static Mutex<HashMap<String, [f32; 3]>> {
    &ROWS_MAP
}

fn going_map() -> &'static Mutex<HashMap<String, f32>> {
    &GOING_MAP
}

fn vrows_map() -> &'static Mutex<HashMap<String, std::ops::Range<usize>>> {
    &VROWS_MAP
}

pub(super) fn visible_row_window(key: &str, pad: usize, fallback_end: usize) -> std::ops::Range<usize> {
    match vrows_map().lock().ok().and_then(|m| m.get(key).cloned()) {
        Some(r) => r.start.saturating_sub(pad)..r.end.saturating_add(pad),
        None => 0..fallback_end,
    }
}

pub fn clear_scroll_caches() {
    if let Ok(mut m) = rows_map().lock() {
        m.clear();
    }
    if let Ok(mut m) = going_map().lock() {
        m.clear();
    }
    if let Ok(mut m) = vrows_map().lock() {
        m.clear();
    }
}

pub(super) fn record_visible_rows(key: &str, range: std::ops::Range<usize>) -> bool {
    if let Ok(mut m) = vrows_map().lock() {
        if m.len() >= 128 && !m.contains_key(key) {
            m.clear();
        }
        m.insert(key.to_owned(), range);
    }
    false
}

fn row_at(key: &str) -> Option<[f32; 3]> {
    let [off, max, view] = rows_map().lock().ok()?.get(key).copied()?;
    let off = going_map().lock().ok().and_then(|m| m.get(key).copied()).unwrap_or(off);
    Some([off, max, view])
}

pub(super) fn column(w: f32) -> f32 {
    ((w - kit::rail_w()).min(PAGE_MAX) - 2.0 * kit::page_pad()).max(260.0)
}

pub(super) fn hscroll_range(key: &str, n: usize, card: f32, w: f32) -> std::ops::Range<usize> {
    let pitch = (card + CARD_GAP).max(1.0);
    let avail = column(w);
    let [off, _, view] = row_at(key).unwrap_or([0.0, 0.0, avail]);
    let view = if view > 1.0 { view } else { avail };
    let pad = if kit::is_mobile() { 3 } else { 6 };
    let first = ((off / pitch).floor() as isize - pad as isize).max(0) as usize;
    let last = (((off + view) / pitch).ceil() as usize + pad).min(n);
    first.min(n)..last.max(first.min(n))
}

pub(super) fn hscroll(s: &State, key: String, card: f32, cards: Vec<El>) -> El {
    let watch = key.clone();
    let app = s.app.clone();
    let pitch = (card + CARD_GAP).max(1.0);
    let mobile = kit::is_mobile();
    let mut r = row().key(key).gap(CARD_GAP).py(6.0).scroll_x();
    if mobile {
        let pad = kit::page_pad();
        let full_w = s.win_w.get().max(320.0);
        r = r.w(full_w).ml(-pad).px(pad);
    } else {
        r = r.w_full();
    }
    kit::wheel_to_page(
        r.on_scroll_offset(move |p: rune::ScrollPos| {
            let mut bucket_changed = false;
            if let Ok(mut m) = rows_map().lock() {
                let prev_bucket = m.get(&watch).map_or(0, |old| (old[0] / pitch).floor() as i32);
                let next_bucket = (p.offset[0] / pitch).floor() as i32;
                bucket_changed = prev_bucket != next_bucket;
                if m.len() >= 128 && !m.contains_key(&watch) {
                    m.clear();
                }
                m.insert(watch.clone(), [p.offset[0], p.max[0], p.viewport[0]]);
            }
            if let Ok(mut m) = going_map().lock()
                && m.get(&watch).is_some_and(|to| (to - p.offset[0]).abs() < 1.0)
            {
                m.remove(&watch);
            }
            if bucket_changed {
                HSCROLL_DIRTY.store(true, Ordering::Relaxed);
                if let Some(app) = &app {
                    app.wake();
                }
            }
        })
        .children(cards),
    )
}

pub(super) fn row_arrows(s: &State, key: &str, n: usize, card: f32, w: f32) -> Option<El> {
    if kit::is_mobile() {
        return None;
    }
    let avail = (w - kit::rail_w()).min(PAGE_MAX) - 2.0 * kit::page_pad();
    let content = n as f32 * card + n.saturating_sub(1) as f32 * CARD_GAP;
    if n == 0 || content <= avail + 1.0 {
        return None;
    }
    let k = crate::ui::design::kit(s);
    let [off, max, _] = row_at(key).unwrap_or([0.0, content - avail, avail]);
    let pitch = card + CARD_GAP;
    let arrow = |dir: f32| {
        let on = if dir < 0.0 { off > 1.0 } else { off < max - 1.0 };
        let (ic, name) = if dir < 0.0 { (&icons::CHEVRON_LEFT, S::ScrollPrev) } else { (&icons::CHEVRON_RIGHT, S::ScrollNext) };
        let row_key = key.to_owned();
        let mut b = row()
            .key(format!("{key}-arrow-{}", if dir < 0.0 { "prev" } else { "next" }))
            .role("button")
            .label(name.get(s.lang))
            .help(name.get(s.lang))
            .disabled(!on)
            .w(32.0)
            .h(32.0)
            .radius(16.0)
            .center();
        if on {
            if th::light() {
                b = b.shadow(2.0, 6.0, th::rgba(0x111118, 0.055));
            }
            b = b
                .cursor(Cursor::Pointer)
                .hov_group()
                .glow_press(16.0)
                .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, 16.0, 0.0, false))
                .child(el().absolute(0.0, 0.0).w_full().h_full().radius(16.0).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
                .on_press(move |_s: &mut State, tx: &mut Tx| {
                    let [off, max, view] = row_at(&row_key).unwrap_or([0.0, f32::MAX, pitch]);
                    let k = ((view + CARD_GAP) / pitch).floor().max(1.0);
                    let to = (((off / pitch).round() + dir * k) * pitch).clamp(0.0, max);
                    tx.scroll_to(row_key.clone(), to, 0.0);
                    if let Ok(mut m) = going_map().lock() {
                        if m.len() >= 128 && !m.contains_key(&row_key) {
                            m.clear();
                        }
                        m.insert(row_key.clone(), to);
                    }
                });
        } else {
            b = b.fill(th::veil(0.03)).border(0.5, th::border_subtle());
        }
        b.child(icon(ic, 14.5).color(if on { th::text2() } else { th::fade(th::text3(), 0.45) }).gcol(th::text()))
    };
    let _ = k;
    Some(row().gap(6.0).items_center().child(arrow(-1.0)).child(arrow(1.0)))
}

pub(super) fn heading_side(arrows: Option<El>, more: Option<El>) -> Option<El> {
    match (arrows, more) {
        (None, m) => m,
        (a, None) => a,
        (Some(a), Some(m)) => Some(row().gap(6.0).items_center().child(m).child(a)),
    }
}

pub(super) fn card_row_h(size: f32, artist: bool) -> f32 {
    if artist {
        size + 34.0 + GRID_GAP
    } else if kit::is_mobile() {
        size + 48.0 + GRID_GAP
    } else {
        size + 52.0 + GRID_GAP
    }
}

pub(super) fn virtual_grid<F>(key: impl Into<String>, n: usize, cols: usize, row_h: f32, build_item: F) -> El
where
    F: Fn(&State, usize, bool) -> El + 'static,
{
    let cols = cols.max(1);
    let rows = n.div_ceil(cols);
    let under = kit::under();
    let key: String = key.into();
    let row_prefix = format!("{key}-c{cols}");
    let range_key = key.clone();
    let watch_key = key.clone();
    col()
        .key(format!("{key}-c{cols}"))
        .w_full()
        .min_w(0.0)
        .no_scroll_anchor()
        .motion(rune::Spring::NONE)
        .growth(GrowthSpec::default())
        .virtual_rows(
            rows,
            row_h,
            move |_s: &State, r: usize| Cow::Owned(format!("{row_prefix}-r{r}")),
            move |s: &State, r: usize| {
                let load_art = visible_row_window(&range_key, 3, 8).contains(&r);
                let start = r * cols;
                let end = (start + cols).min(n);
                kit::built_under(under, || row().w_full().h(row_h).pb(GRID_GAP).gap(GRID_GAP).items_start().children((start..end).map(|i| build_item(s, i, load_art))))
            },
        )
        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(&watch_key, range))
}

pub(super) fn fit(w: f32, min: f32, gap: f32, max_cols: usize) -> (usize, f32) {
    let min = if kit::is_mobile() {
        min.min(130.0)
    } else if kit::is_tablet() {
        min.min(144.0)
    } else {
        min
    };
    let avail = ((w - kit::rail_w()).min(PAGE_MAX) - 2.0 * kit::page_pad()).max(min);
    let cols = (((avail + gap) / (min + gap)).floor() as usize).clamp(1, max_cols);
    let card = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(110.0);
    (cols, card)
}

pub(super) fn page_ambient_wash(w: f32, key: impl Into<String>, tint: rune::Color, soft_cover: Option<rune::Pixels>, height: f32) -> El {
    let key: String = key.into();
    let light = th::light();
    let page_w = (w - kit::rail_w()).max(0.0);
    let left = ((page_w - page_w.min(PAGE_MAX)) * 0.5).max(0.0);
    let top_a = if light { 0.08 } else { 0.11 };
    let mid_a = if light { 0.025 } else { 0.035 };
    let mut layer = el()
        .key(key)
        .absolute(-left, 0.0)
        .w(page_w)
        .h(height)
        .clip_fade(0.0, 0.0, 0.0, height * 0.80)
        .transition(rune::Transition::none())
        .child(el().absolute(0.0, 0.0).w_full().h_full().linear_gradient(std::f32::consts::PI, [(0.0, tint.alpha(top_a)), (0.45, tint.alpha(mid_a)), (1.0, tint.alpha(0.0))]));
    if let Some(px) = soft_cover {
        let strength = if light { 0.14 } else { 0.22 };
        layer = layer.child(el().absolute(0.0, 0.0).w_full().h_full().opacity(strength).pixels_fit(&px, rune::SurfaceFit::Fill).transition(rune::Transition::none()));
    }
    layer
}

pub(super) fn current_soft_cover(s: &State) -> Option<rune::Pixels> {
    let tpl = s.current().and_then(Track::cover_template)?;
    State::cover_key_px(Some(tpl), crate::art::COVER_LG)
        .and_then(|k| s.art.soft(&k))
        .or_else(|| State::cover_key_px(Some(tpl), crate::art::COVER_CARD).and_then(|k| s.art.soft(&k)))
}

#[derive(Default)]
struct CardText {
    artists: Vec<Artist>,
    by: String,
    facts: String,
    explicit: bool,
}

type OnPlay = Option<Box<dyn Fn(&mut State)>>;

struct CardOverlay {
    page: Page,
    title: String,
    cover: Option<String>,
    like_key: Option<String>,
    link: Option<String>,
    station: Option<Station>,
}

struct CardSpec<'a> {
    key: String,
    tpl: Option<&'a str>,
    title: String,
    text: CardText,
    size: f32,
    round: bool,
    load_art: bool,
    overlay: Option<CardOverlay>,
}

fn media_card(s: &State, spec: CardSpec<'_>, play: OnPlay, on: impl Fn(&mut State) + 'static) -> El {
    let CardSpec { key, tpl, title, text, size, round, load_art, overlay } = spec;
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let reduce = s.settings.reduce_motion;
    let moving = kit::marquee_on(s, &key);

    if round {
        let r = size * 0.5;
        let cover_el = if load_art { kit::cover(s, tpl, size, r) } else { kit::cover_placeholder(size, r) };
        let art = el()
            .w(size)
            .min_w(size)
            .max_w(size)
            .h(size)
            .min_h(size)
            .max_h(size)
            .radius(r)
            .child(cover_el)
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(th::rgba(0x000000, 0.22)).gop(0.0, 1.0))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).border(0.5, th::border_subtle()));
        let name_style = TextStyle::new(if mobile { 13.0 } else { 13.5 }, 600.0).family(th::SANS).lh(18.0);
        let name_w = kit::measure_w(&title, name_style).ceil();
        let name = title.clone();
        let name_el = kit::marquee(format!("{key}-name"), size, name_w, moving, reduce, move || label(name.clone(), name_style, th::text()).align(Align::Center));
        return col()
            .key(key.clone())
            .role("button")
            .label(title)
            .w(size)
            .min_w(size)
            .max_w(size)
            .gap(8.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .hov_group()
            .on_hover_change(kit::marquee_hover(key))
            .on_press(on)
            .child(art)
            .child(row().w(size).center().child(name_el))
            .glow_press(r);
    }

    let art_side = size.max(80.0);
    let art_r = crate::ui::design::cover_r_card();
    let cover_el = if load_art { kit::cover(s, tpl, art_side, art_r) } else { kit::cover_placeholder(art_side, art_r) };
    let light = th::light();

    let mut art = el()
        .w(art_side)
        .min_w(art_side)
        .max_w(art_side)
        .h(art_side)
        .min_h(art_side)
        .max_h(art_side)
        .radius(art_r)
        .continuous_corners()
        .shadow(6.0, 16.0, th::rgba(0x000000, if light { 0.11 } else { 0.30 }))
        .child(cover_el)
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(art_r).continuous_corners().border(0.5, th::border_subtle()));

    let mut ctx_menu: Option<CardMenu> = None;
    if !mobile {
        const PLAY_SZ: f32 = 36.0;
        if let Some(ov) = overlay {
            let own_playing = s.queue_from(&ov.page) && s.player.playing;
            let page_play = ov.page.clone();
            ctx_menu = Some(CardMenu { page: ov.page, title: ov.title, cover: ov.cover, like_key: ov.like_key, link: ov.link, station: ov.station });
            if let Some(play) = play {
                let play_tip = if own_playing { S::Pause.get(lang) } else { S::Play.get(lang) };
                let rest_op = if own_playing { 1.0 } else { 0.0 };
                art = art.child(
                    kit::play_circle_btn(format!("{key}-play"), own_playing, PLAY_SZ, false, play_tip)
                        .pin(None, None, Some(8.0), Some(8.0))
                        .shadow(4.0, 14.0, th::rgba(0x000000, 0.38))
                        .gop(rest_op, 1.0)
                        .on_press(move |s: &mut State| {
                            if s.queue_from(&page_play) {
                                s.toggle_pause();
                            } else {
                                play(s);
                            }
                        }),
                );
            }
        } else if let Some(play) = play {
            art = art.child(
                kit::play_circle_btn(format!("{key}-play"), false, PLAY_SZ, false, S::Play.get(lang))
                    .pin(None, None, Some(8.0), Some(8.0))
                    .shadow(4.0, 14.0, th::rgba(0x000000, 0.38))
                    .gop(0.0, 1.0)
                    .on_press(play),
            );
        }
    }

    let inner_w = art_side;
    let title_style = TextStyle::new(if mobile { 13.5 } else { 14.0 }, 600.0).family(th::SANS).tracking(-0.1).lh(18.0);
    let sub_style = TextStyle::new(if mobile { 12.0 } else { 12.5 }, 400.0).family(th::SANS).lh(16.0);
    let badge_w = if text.explicit { 20.0 } else { 0.0 };
    let title_room = (inner_w - badge_w).max(32.0);
    let name_w = kit::measure_w(&title, title_style).ceil();
    let name = title.clone();
    let title_el = kit::marquee(format!("{key}-name"), title_room, name_w, moving, reduce, move || label(name.clone(), title_style, th::text()));

    let mut lines = col().w(inner_w).gap(3.0);
    if text.explicit {
        lines = lines.child(row().w(inner_w).min_w(0.0).gap(5.0).items_center().child(title_el).child(kit::explicit_badge(s)));
    } else {
        lines = lines.child(title_el);
    }
    if !text.artists.is_empty() {
        lines = lines.child(kit::artists_row_in_width(s, &text.artists, sub_style, false, &format!("{key}-ar"), th::text2(), inner_w, moving));
    } else if !text.by.is_empty() {
        lines = lines.child(label(text.by, sub_style, th::text2()).truncate().max_w(inner_w).min_w(0.0));
    } else if !text.facts.is_empty() {
        lines = lines.child(label(text.facts, sub_style, th::text2()).truncate().max_w(inner_w).min_w(0.0));
    }

    let card_r = art_r;
    let mut card = col()
        .key(key.clone())
        .role("button")
        .label(title)
        .w(size)
        .min_w(size)
        .max_w(size)
        .gap(if mobile { 8.0 } else { 9.0 })
        .radius(card_r)
        .continuous_corners()
        .cursor(Cursor::Pointer)
        .hov_group()
        .on_hover_change(kit::marquee_hover(key.clone()))
        .on_press(on)
        .child(art)
        .child(lines);
    if let Some(menu) = ctx_menu {
        let card_anchor = key;
        card = card.on_secondary_press(move |s: &mut State, _press, _tx: &mut Tx| {
            s.open_popover(Popover::Card { item: menu.clone(), anchor: card_anchor.clone() });
        });
    }
    card.glow_press(card_r)
}

pub(super) fn facts_line(parts: impl IntoIterator<Item = String>) -> String {
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ")
}

pub(super) fn playlist_card_lazy(s: &State, pl: &Playlist, size: f32, load_art: bool) -> El {
    let (uid, kind) = (pl.owner_uid(), pl.kind);
    let lang = s.lang;
    let (owner_label, is_ym) = crate::app::playlist_owner_display(pl.owner.as_ref(), lang);
    let by = if owner_label.is_empty() { S::Playlist.get(lang).to_owned() } else { owner_label };
    let facts = if is_ym {
        String::new()
    } else {
        facts_line([
            pl.track_count.map(|n| lang.tracks(n as usize)).unwrap_or_default(),
            pl.duration_ms.filter(|ms| *ms >= 60_000).map(|ms| lang.duration(ms / 1000)).unwrap_or_default(),
        ])
    };
    let name = pl.title.clone();
    let play: OnPlay = Some(Box::new(move |s: &mut State| s.play_playlist(uid, kind, &name)));
    let page = Page::Playlist(uid, kind);
    let own = s.account.as_ref().is_some_and(|a| a.uid == uid);
    let owner_slug = pl.owner.as_ref().map(|o| o.login.as_str()).filter(|l| !l.is_empty()).map_or_else(|| uid.to_string(), str::to_owned);
    let overlay = Some(CardOverlay {
        page: page.clone(),
        title: pl.title.clone(),
        cover: pl.cover_template().map(str::to_owned),
        like_key: (!own).then(|| format!("playlist:{uid}:{kind}")),
        link: Some(format!("https://music.yandex.ru/users/{owner_slug}/playlists/{kind}")),
        station: None,
    });
    let preview = Preview { title: pl.title.clone(), cover: pl.cover_template().map(str::to_owned), artists: Vec::new(), year: None };
    let text = CardText { by, facts, ..CardText::default() };
    media_card(
        s,
        CardSpec { key: format!("pl-{}", pl.key()), tpl: pl.cover_template(), title: pl.title.clone(), text, size, round: false, load_art, overlay },
        play,
        move |s: &mut State| s.go_preview(page.clone(), &preview),
    )
}

pub(super) fn album_card_lazy(s: &State, a: &Album, size: f32, load_art: bool) -> El {
    let (id, play_id, name) = (a.id.clone(), a.id.clone(), a.title.clone());
    let had_various = a.artists.iter().any(Artist::is_various);
    let real_artists: Vec<Artist> = a.artists.iter().filter(|ar| !ar.is_various()).cloned().collect();
    let effective_kind = a.kind.as_deref().or(had_various.then_some("compilation"));
    let kind = crate::app::release_kind_name(effective_kind).get(s.lang).to_owned();
    let upcoming = !crate::core::calendar::is_album_released(a) && (a.upcoming || s.is_presaved(&a.id));
    let date_or_year = if upcoming {
        a.release_date.as_deref().filter(|d| !d.is_empty()).map(|d| crate::i18n::release_date(d, s.lang)).unwrap_or_else(|| S::Upcoming.get(s.lang).to_owned())
    } else {
        a.year.map(|y| y.to_string()).unwrap_or_default()
    };
    let facts = facts_line([date_or_year, kind]);
    let play: OnPlay = Some(Box::new(move |s: &mut State| s.play_album(&play_id, &name)));
    let page = Page::Album(id.clone());
    let overlay = Some(CardOverlay {
        page: page.clone(),
        title: a.title.clone(),
        cover: a.cover_template().map(str::to_owned),
        like_key: Some(format!("album:{id}")),
        link: Some(format!("https://music.yandex.ru/album/{id}")),
        station: Some(Station::Album(id)),
    });
    let preview = Preview { title: a.title.clone(), cover: a.cover_template().map(str::to_owned), artists: real_artists.clone(), year: a.year };
    let text = CardText { artists: real_artists, facts, explicit: a.is_explicit(), ..CardText::default() };
    media_card(
        s,
        CardSpec { key: format!("al-{}", a.id), tpl: a.cover_template(), title: a.title.clone(), text, size, round: false, load_art, overlay },
        play,
        move |s: &mut State| s.go_preview(page.clone(), &preview),
    )
}

pub(super) fn artist_card_lazy(s: &State, a: &Artist, size: f32, load_art: bool) -> El {
    let id = a.id.clone();
    let preview = Preview { title: a.name.clone(), cover: a.cover_template().map(str::to_owned), artists: Vec::new(), year: None };
    let text = CardText { by: S::Artist.get(s.lang).to_owned(), ..CardText::default() };
    media_card(
        s,
        CardSpec { key: format!("ar-{}", a.id), tpl: a.cover_template(), title: a.name.clone(), text, size, round: true, load_art, overlay: None },
        None,
        move |s: &mut State| s.go_preview(Page::Artist(id.clone()), &preview),
    )
}

pub(super) fn track_card_lazy(s: &State, t: &Track, size: f32, shelf: usize, load_art: bool) -> El {
    let (id, play_id) = (t.id.clone(), t.id.clone());
    let album = t.albums.first().cloned();
    let play: OnPlay = Some(Box::new(move |s: &mut State| s.play_shelf_track(shelf, &play_id)));
    let year = album.as_ref().and_then(|a| a.year).map(|y| y.to_string()).unwrap_or_default();
    let length = t.duration_ms.filter(|ms| *ms > 0).map(crate::player::fmt_time).unwrap_or_default();
    let text = CardText { artists: t.artists.clone(), facts: facts_line([year, length]), explicit: t.is_explicit(), ..CardText::default() };
    media_card(
        s,
        CardSpec { key: format!("tr-{shelf}-{}", t.id), tpl: t.cover_template(), title: t.full_title(), text, size, round: false, load_art, overlay: None },
        play,
        move |s: &mut State| match &album {
            Some(al) => {
                let preview = Preview { title: al.title.clone(), cover: al.cover_template().map(str::to_owned), artists: al.artists.clone(), year: al.year };
                s.go_preview(Page::Album(al.id.clone()), &preview)
            }
            None => s.play_shelf_track(shelf, &id),
        },
    )
}

#[derive(Clone)]
pub(super) struct Preview {
    pub title: String,
    pub cover: Option<String>,
    pub artists: Vec<Artist>,
    pub year: Option<i32>,
}

impl State {
    pub(super) fn go_preview(&mut self, page: Page, p: &Preview) {
        self.go(page.clone());
        let d = &mut self.detail;
        if d.page.as_ref() == Some(&page) && !matches!(d.state, Load::Ready(_)) {
            if d.title.is_empty() {
                d.title.clone_from(&p.title);
            }
            if d.cover.is_none() {
                d.cover.clone_from(&p.cover);
            }
            if d.artists.is_empty() {
                d.artists.clone_from(&p.artists);
            }
            if d.year.is_none() {
                d.year = p.year;
            }
        }
    }

    pub(super) fn play_shelf_track(&mut self, shelf: usize, id: &str) {
        let from_mix = self.mix_view.as_ref().and_then(|mv| mv.shelves.get()).and_then(|v| v.get(shelf));
        let from_home = self.home.get().and_then(|v| v.get(shelf));
        let Some(sh) = from_mix.or(from_home) else { return };
        let tracks: Vec<Track> = sh.items.iter().filter_map(|i| if let ShelfItem::Track(t) = i { Some(t.clone()) } else { None }).collect();
        if let Some(i) = tracks.iter().position(|t| t.id == id) {
            self.play_queue(tracks, i, Source::Manual);
        }
    }

    pub(crate) fn play_all(&mut self, tracks: Vec<Track>, shuffle: bool) {
        if tracks.is_empty() {
            return;
        }
        if shuffle != self.player.shuffle {
            self.player.shuffle = shuffle;
            self.mark_settings_dirty();
        }
        let artist_extend = if matches!(self.page, Page::Artist(_)) && !self.detail.showing_all {
            match &self.detail.page {
                Some(Page::Artist(aid)) => Some(aid.clone()),
                _ => None,
            }
        } else {
            None
        };
        let tracks = if artist_extend.is_some()
            && let Load::Ready(all) = &self.detail.all_tracks
            && !all.is_empty()
        {
            all.clone()
        } else {
            tracks
        };
        let start = if shuffle {
            let good: Vec<usize> = tracks.iter().enumerate().filter(|(_, t)| !self.is_disliked(&t.id)).map(|(i, _)| i).collect();
            if !good.is_empty() { good[(self.now.to_bits() as usize) % good.len()] } else { (self.now.to_bits() as usize) % tracks.len() }
        } else {
            0
        };
        self.play_queue_skip_disliked(tracks, start, Source::Manual);
        let src = if self.page == Page::Library {
            match self.library.tab {
                crate::app::LibTab::Downloads => ListSrc::Downloads,
                crate::app::LibTab::Dislikes => ListSrc::Dislikes,
                _ => ListSrc::Liked,
            }
        } else {
            ListSrc::Detail
        };
        self.playing_from = self.list_from(src);
        if let Some(aid) = artist_extend
            && !matches!(self.detail.all_tracks, Load::Ready(_))
        {
            self.extend_artist_queue_with_all(aid);
        }
    }

    pub(super) fn queue_from(&self, page: &Page) -> bool {
        self.current().is_some() && self.playing_from.as_ref().is_some_and(|f| !f.wave && f.page.as_ref() == Some(page))
    }

    fn with_list_track<R>(&self, src: ListSrc, i: usize, f: impl FnOnce(&Track) -> R) -> Option<R> {
        match src {
            ListSrc::Liked => {
                let v = self.library.tracks.get()?;
                if self.library.filter.text.trim().is_empty() && self.library.track_filter.is_empty() && self.library.sort == crate::app::TrackSort::Original {
                    v.get(i).map(f)
                } else {
                    self.library.shown.borrow().get(i).and_then(|&j| v.get(j)).map(f)
                }
            }
            ListSrc::Downloads => {
                self.ensure_downloaded_shown();
                self.library.downloaded_shown.borrow().get(i).map(f)
            }
            ListSrc::Dislikes => self.library.disliked_tracks.get()?.get(i).map(f),
            ListSrc::Detail => match self.detail_shown() {
                None => self.detail.tracks.get(i).map(f),
                Some(shown) => shown.get(i).and_then(|&j| self.detail.tracks.get(j)).map(f),
            },
            ListSrc::Search => self.search_view().and_then(|r| r.tracks.results.get(i)).map(f),
            ListSrc::Queue => self.player.queue.get(i).map(f),
            ListSrc::History => self.listening_history.get(i).map(f),
        }
    }

    fn list_id(&self, src: ListSrc, i: usize) -> String {
        self.with_list_track(src, i, |t| format!("{src:?}-{}-{i}", t.id)).unwrap_or_else(|| format!("{src:?}-{i}"))
    }
}

pub(super) fn track_list(key: &'static str, n: usize, src: ListSrc) -> El {
    track_list_with_header(key, n, src, None, false)
}

pub(super) fn track_list_with_header(key: &'static str, n: usize, src: ListSrc, lang: Option<crate::i18n::Lang>, numbered: bool) -> El {
    let under = kit::under();
    let vlist = col()
        .key(key)
        .no_scroll_anchor()
        .motion(rune::Spring::NONE)
        .growth(GrowthSpec::default())
        .virtual_rows(
            n,
            kit::row_h(),
            move |s: &State, i: usize| Cow::Owned(s.list_id(src, i)),
            move |s: &State, i: usize| {
                s.with_list_track(src, i, |t| kit::built_under(under, || kit::track_row_lazy(s, t, i + 1, src, true))).unwrap_or_else(|| el().h(kit::row_h()))
            },
        )
        .on_visible_rows(move |_s: &mut State, range: std::ops::Range<usize>| record_visible_rows(key, range));
    let body =
        if let Some(l) = lang.filter(|_| !kit::is_mobile() && src != ListSrc::Queue) { col().w_full().child(kit::track_list_header(l, numbered)).child(vlist) } else { vlist };
    kit::bleed(body)
}

pub fn wave_title(id: &str) -> S {
    match id {
        "favorite" => S::WaveFavorite,
        "discover" => S::WaveDiscover,
        "popular" => S::WavePopular,
        "energetic" => S::WaveEnergetic,
        "calm" => S::WaveCalm,
        "fun" => S::WaveFun,
        "sad" => S::WaveSad,
        "workbackground" => S::WaveWork,
        "without-words" => S::WaveNoWords,
        "russian" => S::WaveRussian,
        "not-russian" => S::WaveForeign,
        _ => S::WaveOnYour,
    }
}

pub(super) fn start_wave_with(s: &mut State, id: &str) {
    s.wave_choice = id.to_owned();
    s.mark_settings_dirty();
    s.start_wave(id);
}

pub(super) fn wave_hue(id: &str) -> f32 {
    match id {
        "onyourwave" => 222.0,
        "favorite" => 348.0,
        "discover" => 204.0,
        "popular" => 40.0,
        "energetic" => 18.0,
        "calm" => 182.0,
        "fun" => 162.0,
        "sad" => 232.0,
        "workbackground" => 216.0,
        "without-words" => 276.0,
        "russian" => 346.0,
        "not-russian" => 152.0,
        _ => (id.bytes().fold(11u32, |a, b| a.wrapping_mul(37).wrapping_add(u32::from(b))) % 360) as f32,
    }
}
