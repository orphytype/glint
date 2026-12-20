//! Details modal for a track, album, playlist, or artist. Opens as a centered obsidian
//! liquid-glass sheet with pull-down dismissal, credits, artist bio, links, photos, and facts.

mod links;
mod sections;

use std::rc::Rc;
use std::time::Instant;

use rune::{Cursor, Cx, Drag, El, Phase, TextStyle, Transition, Tx, col, el, row};

use super::icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use super::menu::track_link;
use crate::app::{LightboxItem, Page, Sheet, State};
use crate::fx;
use crate::i18n::S;
use crate::theme as th;

const MAX_W: f32 = 540.0;
const MAX_H: f32 = 600.0;
const PAD: f32 = 22.0;
const RADIUS: f32 = 22.0;
const ROUND: f32 = 34.0;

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
    let mut b = row()
        .key(key.to_owned())
        .role("button")
        .label(name)
        .help(name)
        .w(ROUND)
        .h(ROUND)
        .radius(ROUND * 0.5)
        .center()
        .cursor(Cursor::Pointer)
        .hov(th::chip_hover())
        .glow_press(ROUND * 0.5)
        .hov_group();
    if fx::glass_enabled() {
        b = b.child(kit::glass(fx::Glass::Chip, ROUND * 0.5));
    } else {
        b = b.fill(th::chip_fill(1.0)).border(1.0, th::chip_border(1.0));
    }
    b.child(rune::icon(ic, 15.0).color(th::text().alpha(0.86)).gcol(th::text()))
}

struct Head {
    kind: S,
    cover: Option<String>,
    title: String,
    artists: Vec<ym_api::Artist>,
    sub: String,
    explicit: bool,
    link: Option<String>,
    round: bool,
    release: Option<Page>,
}

fn head_of(s: &State, what: &Sheet) -> Head {
    match what {
        Sheet::Track(tr) => {
            let al = tr.albums.first();
            Head {
                kind: S::Track,
                cover: tr.cover_template().map(str::to_owned),
                title: tr.full_title(),
                artists: tr.artists.clone(),
                sub: String::new(),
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
            Head {
                kind,
                cover: d.cover.clone(),
                title: d.title.clone(),
                artists: if d.is_artist { Vec::new() } else { d.artists.clone() },
                sub: if d.is_artist { String::new() } else { d.subtitle.clone() },
                explicit: false,
                link: d.link.clone(),
                round: d.is_artist,
                release: None,
            }
        }
    }
}

/// Compact header strip shared by desktop and mobile details sheets: cover, title (+ explicit
/// badge), artists, and quick actions.
fn sheet_header(s: &State, head: &Head, inner_w: f32, ch: f32, mobile: bool) -> El {
    let lang = s.lang;
    let cover_side = if mobile { 54.0 } else { 60.0 };
    let cover_r = if head.round {
        cover_side * 0.5
    } else if mobile {
        10.0
    } else {
        12.0
    };
    let pic = el().key("sheet-cover").w(cover_side).h(cover_side).radius(cover_r).continuous_corners().transition(Transition::none()).child(kit::cover(
        s,
        head.cover.as_deref(),
        cover_side,
        cover_r,
    ));
    let tap: Tap = match head.cover.clone() {
        Some(tpl) => {
            let title = head.title.clone();
            let subtitle = if !head.artists.is_empty() { head.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ") } else { head.sub.clone() };
            let photos = if head.round { s.detail.photos.clone() } else { Vec::new() };
            Rc::new(move |s: &mut State, _tx: &mut Tx| {
                if photos.len() > 1 {
                    let items = photos
                        .iter()
                        .map(|p| LightboxItem {
                            template: p.clone(),
                            title: title.clone(),
                            subtitle: subtitle.clone(),
                            source_key: "sheet-cover".to_owned(),
                            source_radius: cover_r,
                        })
                        .collect();
                    s.open_lightbox(items, 0);
                } else {
                    s.open_lightbox_one(tpl.clone(), title.clone(), subtitle.clone(), "sheet-cover", cover_r);
                }
            })
        }
        None => match &head.release {
            Some(page) => {
                let page = page.clone();
                Rc::new(move |s: &mut State, _tx: &mut Tx| sections::go_to(s, page.clone()))
            }
            None => Rc::new(|s: &mut State, _tx: &mut Tx| s.sheet_open = false),
        },
    };
    let pic = pull_handle(pic, ch, Some(tap));

    let btn_count = usize::from(head.link.is_some()) * 2 + usize::from(!mobile);
    let btns_w = if btn_count > 0 { btn_count as f32 * ROUND + (btn_count.saturating_sub(1) as f32) * 8.0 + 10.0 } else { 0.0 };
    let text_w = (inner_w - cover_side - 14.0 - btns_w).max(120.0);

    let title_style =
        if mobile { TextStyle::new(17.5, 700.0).family(th::SANS).tracking(-0.25).lh(22.0) } else { TextStyle::new(19.5, 720.0).family(th::SANS).tracking(-0.3).lh(24.0) };

    let title_row = if head.explicit {
        let title_w = (text_w - 24.0).max(80.0);
        row().w(text_w).gap(6.0).items_center().child(label(head.title.clone(), title_style, th::text()).truncate().max_w(title_w).min_w(0.0)).child(kit::explicit_badge(s))
    } else {
        label(head.title.clone(), title_style, th::text()).wrap().max_lines(2).w(text_w)
    };

    let mut meta_col = col().key("sheet-names").grow(1.0).min_w(0.0).gap(3.0).justify_center().child(title_row);
    if !head.artists.is_empty() {
        meta_col = meta_col.child(row().max_w(text_w).child(kit::artists_row_in_width(s, &head.artists, th::BYLINE_M, false, "sheet-art", th::text2(), text_w, true)));
    } else if !head.sub.is_empty() {
        meta_col = meta_col.child(label(head.sub.clone(), th::BYLINE_M, th::text2()).truncate().max_w(text_w));
    }

    let mut actions = row().gap(8.0).items_center();
    if let Some(link) = head.link.clone() {
        let share_url = link.clone();
        let share_title = head.title.clone();
        actions = actions
            .child(round_btn("sheet-share", &icons::SHARE, S::Share.get(lang)).on_press(move |_s: &mut State, tx: &mut Tx| {
                State::share_link(tx, share_title.clone(), share_url.clone(), "sheet-share");
            }))
            .child(round_btn("sheet-link", &icons::EXTERNAL, S::OpenInYandexMusic.get(lang)).on_press(move |_s: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&link);
            }));
    }
    if !mobile {
        actions = actions.child(round_btn("sheet-close", &icons::CLOSE, S::Close.get(lang)).on_press(|s: &mut State| s.sheet_open = false));
    }

    row().key("sheet-header").w(inner_w).gap(14.0).items_center().child(pic).child(meta_col).children((btn_count > 0).then_some(actions))
}

/// Renders the details modal as a unified minimalist single-column bottom sheet on both desktop
/// and mobile: compact top header with small artwork, plain inline metadata, and cleanly divided
/// scrollable sections.
pub fn sheet(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(what) = &s.sheet else { return el() };
    let lang = s.lang;
    let light = th::light();
    let mobile = kit::is_mobile() || w < 640.0;
    let p = s.sheet_pop.t;
    let a = p.clamp(0.0, 1.0);
    let ease = smooth(a);
    let drag = s.sheet_drag.t;

    let head = head_of(s, what);
    let pad_x = if mobile { 18.0 } else { PAD };
    let cw = if mobile { w.round() } else { MAX_W.min(w - 48.0).max(400.0).round() };
    let inner_w = (cw - 2.0 * pad_x).max(240.0).round();

    let list = sections::sections(s, what, inner_w);
    let n = list.len();
    let max_h = if mobile { (h - kit::safe_top() - 36.0).max(300.0).round() } else { MAX_H.min((h - kit::TITLE_H - 24.0).max(320.0)).round() };
    let handle_h = if mobile { 30.0 } else { 24.0 };
    let est_h = if mobile {
        let frac = if n <= 1 {
            0.50
        } else if n == 2 {
            0.64
        } else {
            0.78
        };
        (h * frac).clamp(280.0, max_h).round()
    } else {
        let measured_body = cx.layout_size("sheet-sections").map_or(320.0, |[_, bh]| bh);
        (handle_h + measured_body + 24.0).clamp(280.0, max_h).round()
    };
    let ch = est_h;
    let pull = (drag.max(0.0) / (ch * 0.65)).min(1.0);
    let dim_a = a * (1.0 - 0.75 * pull);

    let sep_col = th::block_sep();
    let mut stack =
        col().key("sheet-sections").w(inner_w).gap(16.0).pt(2.0).pb(if mobile { kit::safe_bottom() + 20.0 } else { PAD }).child(sheet_header(s, &head, inner_w, ch, mobile));
    for (i, sec) in list.into_iter().enumerate() {
        stack = stack.child(el().w(inner_w).h(1.0).fill(sep_col)).child(el().key(format!("sheet-sec-{i}-of-{n}")).w(inner_w).transition(Transition::none()).child(sec));
    }

    let grab = pull_handle(
        row().key("sheet-grab").w_full().h(handle_h).center().child(el().w(36.0).h(4.0).radius(2.0).fill(th::veil(if light { 0.20 } else { 0.26 }))),
        ch,
        Some(Rc::new(|s: &mut State, _tx: &mut Tx| s.sheet_open = false)),
    );

    let scroll_key = format!("sheet-scroll-{}", s.sheet_seq);
    let scroll_h = (ch - handle_h).max(140.0);
    let scroll = col().key(scroll_key).w_full().h(scroll_h).scroll(rune::ScrollSpec { stick_bottom: false }).child(col().w_full().px(pad_x).child(stack));

    let sheet_r = if mobile { crate::ui::design::sheet_r() } else { RADIUS };
    let base = if mobile {
        el().key("sheet-panel").role("dialog").label(head.kind.get(lang)).pin(Some(0.0), None, Some(0.0), Some(0.0)).h(ch)
    } else {
        el().key("sheet-panel").role("dialog").label(head.kind.get(lang)).absolute(((w - cw) * 0.5).round(), (h - ch).max(kit::TITLE_H).round()).w(cw).h(ch)
    };
    let mut card = crate::ui::design::sheet_surface_corners(base, [sheet_r, sheet_r, 0.0, 0.0], 1.0)
        .shadow(0.0, 30.0, th::rgba(0x000000, if light { 0.16 } else { 0.56 } * ease))
        .offset(0.0, (1.0 - ease) * (ch + 32.0) + drag)
        .transition(Transition::none())
        .on_press(|_s: &mut State| {})
        .child(col().w_full().h(ch).child(grab).child(scroll));
    if s.sheet_open {
        card = card.modal(true, |s: &mut State| s.sheet_open = false);
    }

    let mut layer = el().key("sheet").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    layer = layer.child(el().key("sheet-dim").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fill(th::scrim(dim_a)));
    if s.sheet_open {
        layer = layer.child(el().key("sheet-scrim").absolute(0.0, 0.0).w_full().h_full().on_press(|s: &mut State| s.sheet_open = false));
    }
    layer.child(card)
}
