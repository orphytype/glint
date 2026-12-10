//! Details modal for a track, album, playlist, or artist. Opens as a centered obsidian
//! liquid-glass sheet with pull-down dismissal, credits, artist bio, links, photos, and facts.

mod links;
mod sections;

use std::rc::Rc;
use std::time::Instant;

use rune::{Align, Cursor, Cx, Drag, El, Phase, Transition, Tx, col, el, row};

use super::icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use super::menu::track_link;
use crate::app::{Page, Sheet, State};
use crate::i18n::{Lang, S};
use crate::theme as th;

const MAX_W: f32 = 880.0;
const MAX_H: f32 = 620.0;
const PAD: f32 = 28.0;
const RADIUS: f32 = 24.0;
const COVER_R: f32 = 18.0;
const ROUND: f32 = 34.0;
const SECTION_GAP: f32 = 28.0;

type Tap = Rc<dyn Fn(&mut State, &mut Tx)>;

fn rubber(x: f32, d: f32) -> f32 {
    (1.0 - 1.0 / (0.55 * x / d + 1.0)) * d
}

fn project(v: f32) -> f32 {
    v / 1000.0 * 0.998 / (1.0 - 0.998)
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn pull_handle(e: El, ch: f32, tap: Option<Tap>) -> El {
    let cursor = if tap.is_some() { Cursor::Pointer } else { Cursor::Grab };
    e.cursor(cursor).on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| match d.phase {
        Phase::Down => {
            s.sheet_dragging = true;
            d.data = s.sheet_drag.t;
            s.sheet_drag.v = 0.0;
            s.sheet_drag_vel = 0.0;
            s.sheet_drag_mark = Some((Instant::now(), s.sheet_drag.t));
        }
        Phase::Move => {
            let raw = d.data + d.dy;
            let y = if raw >= 0.0 { raw } else { -rubber(-raw, ch) };
            let now = Instant::now();
            if let Some((t0, y0)) = s.sheet_drag_mark {
                let dt = now.duration_since(t0).as_secs_f32();
                if dt > 0.004 {
                    let v = (y - y0) / dt;
                    s.sheet_drag_vel = 0.6 * v + 0.4 * s.sheet_drag_vel;
                    s.sheet_drag_mark = Some((now, y));
                }
            }
            s.sheet_drag.t = y;
        }
        Phase::Up => {
            s.sheet_dragging = false;
            if !d.cancelled()
                && d.dx.abs() < 4.0
                && d.dy.abs() < 4.0
                && let Some(tap) = &tap
            {
                s.sheet_drag.v = 0.0;
                tap(s, tx);
                return;
            }
            let still = s.sheet_drag_mark.is_some_and(|(t0, _)| t0.elapsed().as_secs_f32() > 0.1);
            let v = if still || d.cancelled() { 0.0 } else { s.sheet_drag_vel };
            let landing = s.sheet_drag.t + project(v);
            if !d.cancelled() && d.dy > 6.0 && landing > ch * 0.24 {
                s.sheet_open = false;
            }
            s.sheet_drag.v = v;
        }
    })
}

fn round_btn(key: &str, ic: &'static rune::Icon, name: &str) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(name)
        .help(name)
        .w(ROUND)
        .h(ROUND)
        .radius(ROUND * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .fill(th::glass_fill())
        .border(1.0, th::glass_border())
        .hov(th::glass_hover())
        .glow_press(ROUND * 0.5)
        .hov_group()
        .child(rune::icon(ic, 15.0).color(th::text2()).gcol(th::text()))
}

struct Head {
    kind: S,
    cover: Option<String>,
    title: String,
    artists: Vec<ym_api::Artist>,
    sub: String,
    chips: Vec<String>,
    explicit: bool,
    link: Option<String>,
    round: bool,
    release: Option<Page>,
}

fn head_of(s: &State, what: &Sheet) -> Head {
    let lang = s.lang;
    match what {
        Sheet::Track(tr) => {
            let mut chips = Vec::new();
            let al = tr.albums.first();
            if let Some(y) = al.and_then(|a| a.year) {
                chips.push(y.to_string());
            }
            if let Some(g) = al.and_then(|a| a.genre.as_deref()).filter(|g| !g.is_empty()) {
                chips.push(crate::genre::name(g, lang));
            }
            if let Some(ms) = tr.duration_ms {
                chips.push(crate::player::fmt_time(ms));
            }
            Head {
                kind: S::Track,
                cover: tr.cover_template().map(str::to_owned),
                title: tr.full_title(),
                artists: tr.artists.clone(),
                sub: String::new(),
                chips,
                explicit: tr.is_explicit(),
                link: Some(track_link(tr)),
                round: false,
                release: al.map(|a| Page::Album(a.id.clone())),
            }
        }
        Sheet::Page => {
            let d = &s.detail;
            let kind = match d.page {
                Some(Page::Album(_)) => crate::app::release_kind_name(d.release_kind.as_deref()),
                Some(Page::Playlist(..)) => S::Playlist,
                _ => S::Artist,
            };
            let mut chips = Vec::new();
            if let Some(y) = d.year {
                chips.push(y.to_string());
            }
            for (name, value) in &d.facts {
                match name {
                    S::Genre if !value.trim().is_empty() => chips.push(value.trim().to_owned()),
                    S::Genres => chips.extend(value.split(',').map(str::trim).filter(|g| !g.is_empty()).map(str::to_owned)),
                    _ => {}
                }
            }
            Head {
                kind,
                cover: d.cover.clone(),
                title: d.title.clone(),
                artists: if d.is_artist { Vec::new() } else { d.artists.clone() },
                sub: if d.is_artist { String::new() } else { d.subtitle.clone() },
                chips,
                explicit: false,
                link: d.link.clone(),
                round: d.is_artist,
                release: None,
            }
        }
    }
}

fn chips(lang: Lang, mut items: Vec<String>, explicit: bool) -> Option<El> {
    if items.is_empty() && !explicit {
        return None;
    }
    if explicit {
        items.push(S::Explicit.get(lang).to_owned());
    }
    let pill = |text: String| row().h(24.0).px(10.0).radius(12.0).items_center().fill(th::veil(0.07)).child(label(text, th::SMALL, th::text2()));
    Some(row().key("sheet-chips").gap(6.0).flex_wrap().justify_center().mt(12.0).children(items.into_iter().map(pill)))
}

/// Renders the details modal as a smooth centered obsidian liquid-glass sheet.
pub fn sheet(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(what) = &s.sheet else { return el() };
    let lang = s.lang;
    let light = th::light();
    let p = s.sheet_pop.t;
    let a = p.clamp(0.0, 1.0);
    let drag = s.sheet_drag.t;
    let cw = MAX_W.min(w - 64.0).max(360.0).round();
    let max_h = MAX_H.min(h - 2.0 * kit::TITLE_H).max(340.0).round();
    let head = head_of(s, what);

    let left_w = (cw * 0.38).clamp(250.0, 320.0).round();
    let inner = left_w - 2.0 * PAD;
    let cover_side = inner.min(max_h - 250.0).max(120.0).round();
    let names_top = PAD + 6.0 + cover_side + 20.0;
    let right_x = left_w + 4.0;
    let right_w = cw - right_x - PAD;
    let right_top = PAD + ROUND + 6.0;
    // Use a tight first-frame estimate (`names_top + 116 + PAD`) instead of `max_h` so the sheet
    // never jumps vertically once `layout_size` arrives on frame 2.
    let est_left = names_top + 116.0 + PAD;
    let left_h = cx.layout_size("sheet-names").map_or(est_left, |[_, nh]| names_top + nh + PAD);
    let right_h = cx.layout_size("sheet-sections").map_or(est_left, |[_, bh]| right_top + bh + PAD);
    let ch = left_h.max(right_h).clamp(380.0, max_h).round();
    let dst = [((w - cw) * 0.5).round(), ((h - ch) * 0.5).round(), cw, ch];
    let pull = (drag.max(0.0) / (ch * 0.7)).min(1.0);

    let dim_a = a * (1.0 - 0.75 * pull);
    let mut layer = el().key("sheet").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    layer = layer
        .child(kit::snapshot().key("sheet-snap"))
        .child(
            el().key("sheet-dim")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .transition(Transition::none())
                .fill(th::rgba(0x000000, (if light { 0.20 } else { 0.48 }) * dim_a)),
        );
    if s.sheet_open {
        layer = layer.child(el().key("sheet-scrim").absolute(0.0, 0.0).w_full().h_full().on_press(|s: &mut State| s.sheet_open = false));
    }

    let cover_r = if head.round { cover_side * 0.5 } else { COVER_R };
    let cover_x = ((left_w - cover_side) * 0.5).round();
    let cover_y = (PAD + 6.0).round();

    let mut names = col()
        .key("sheet-names")
        .absolute(PAD, names_top)
        .w(inner)
        .gap(4.0)
        .items_center()
        .transition(Transition::none())
        .child(kit::caps(head.kind.get(lang), th::text3()).mb(2.0))
        .child(label(head.title, th::SHEET_TITLE, th::text()).wrap().max_lines(3).align(Align::Center).w(inner));
    if !head.artists.is_empty() {
        names = names.child(row().max_w(inner).justify_center().child(kit::artists_row_in_width(s, &head.artists, th::BYLINE_M, false, "sheet-art", th::text2(), inner, true)));
    } else if !head.sub.is_empty() {
        names = names.child(label(head.sub, th::BYLINE_M, th::text2()).truncate().max_w(inner));
    }
    names = names.children(chips(lang, head.chips, head.explicit));

    let list = sections::sections(s, what, right_w);
    let n = list.len();
    let mut stack = col().key("sheet-sections").w(right_w).gap(SECTION_GAP).pb(4.0);
    for (i, sec) in list.into_iter().enumerate() {
        stack = stack.child(el().key(format!("sheet-sec-{i}-of-{n}")).w(right_w).transition(Transition::none()).child(sec));
    }
    let scroll_key = format!("sheet-scroll-{}", s.sheet_seq);
    let scroll_h = (ch - right_top).max(80.0);
    let scroll = col()
        .key(scroll_key)
        .absolute(right_x, right_top)
        .w(right_w + PAD)
        .h(scroll_h)
        .scroll(rune::ScrollSpec { stick_bottom: false })
        .child(col().w(right_w).pt(2.0).pb(PAD).child(stack));

    let close = round_btn("sheet-close", &icons::CLOSE, S::Close.get(lang)).absolute(cw - 18.0 - ROUND, 18.0).on_press(|s: &mut State| s.sheet_open = false);
    let open_yandex = head.link.map(|link| {
        round_btn("sheet-link", &icons::EXTERNAL, S::OpenInYandexMusic.get(lang)).absolute(cw - 18.0 - 2.0 * ROUND - 8.0, 18.0).on_press(
            move |_s: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&link);
            },
        )
    });
    let grab = pull_handle(
        el().key("sheet-grab").absolute(cw * 0.5 - 60.0, 0.0).w(120.0).h(20.0).center().child(el().w(36.0).h(4.0).radius(2.0).fill(th::veil(0.2))),
        ch,
        None,
    );

    let pic = el().key("sheet-cover").absolute(cover_x, cover_y).w(cover_side).h(cover_side).radius(cover_r).transition(Transition::none()).child(kit::cover(
        s,
        head.cover.as_deref(),
        cover_side,
        cover_r,
    ));
    let tap: Tap = match head.release {
        Some(page) => Rc::new(move |s: &mut State, _tx: &mut Tx| sections::go_to(s, page.clone())),
        None => Rc::new(|s: &mut State, _tx: &mut Tx| s.sheet_open = false),
    };
    let pic = pull_handle(pic.help(S::GoToAlbum.get(lang)), ch, Some(tap));

    let content = el()
        .key("sheet-content")
        .absolute(0.0, 0.0)
        .w(cw)
        .h(ch)
        .transition(Transition::none())
        .child(grab)
        .child(pic)
        .child(names)
        .child(scroll)
        .children(open_yandex)
        .child(close);

    let ease = smooth(a);
    let enter_scale = (0.95 + 0.05 * ease) * (1.0 - 0.1 * pull);
    let enter_y = (1.0 - ease) * 18.0 + drag;
    let shadow_col = th::rgba(0x000000, if light { 0.16 } else { 0.56 } * ease);
    let mut card = el()
        .key("sheet-panel")
        .role("dialog")
        .label(head.kind.get(lang))
        .absolute(dst[0], dst[1])
        .w(cw)
        .h(ch)
        .radius(RADIUS)
        .offset(0.0, enter_y)
        .scale(enter_scale)
        .shadow(24.0, 56.0, shadow_col)
        .children(kit::frost(RADIUS, ease))
        .transition(Transition::none())
        .on_press(|_s: &mut State| {})
        .child(if ease < 0.999 { content.opacity(ease) } else { content });
    if s.sheet_open {
        card = card.modal(true, |s: &mut State| s.sheet_open = false);
    }
    layer.child(card)
}
