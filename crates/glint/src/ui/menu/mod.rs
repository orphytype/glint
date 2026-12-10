//! Context menus, popovers, confirmation dialogs, and the dock volume card.
//!
//! Each menu springs out of its anchor (a button rect or click point) driven by one `Pop` spring
//! per surface so reversing mid-flight never jumps.

mod dialogs;
mod panels;
mod popovers;
mod track;

use rune::{Cx, El, Icon, PopupAnchor, Transition, col, el, row};

use super::icons;
use super::kit::{self, MENU_ROW, label, menu_row};
use super::np;
use crate::app::{Popover, Session, State};
use crate::i18n::S;
use crate::theme as th;

pub use dialogs::{delete_download_confirm, delete_playlist_confirm, download_confirm, name_dialog};
pub use panels::{look_changed, lyric_rows, reset_look, set_stage_value, stage_value};
pub use track::{overlay, track_link};

pub(super) const W: f32 = 262.0;
const RADIUS: f32 = 18.0;
pub(super) const PAD: f32 = 7.0;
pub(super) const EDGE: f32 = 12.0;
const GAP: f32 = 8.0;
const DIVIDER: f32 = 11.0;
pub(super) const HEAD: f32 = 44.0;

pub(super) enum Entry {
    Row(El),
    Divider,
    Head(El),
    Block(El, f32),
}

impl Entry {
    fn height(&self) -> f32 {
        match self {
            Entry::Row(_) => MENU_ROW,
            Entry::Divider => DIVIDER,
            Entry::Head(_) => HEAD,
            Entry::Block(_, h) => *h,
        }
    }
}

pub(super) fn height(entries: &[Entry]) -> f32 {
    2.0 * PAD + entries.iter().map(Entry::height).sum::<f32>()
}

fn divider() -> El {
    row().w_full().h(DIVIDER).px(10.0).items_center().child(el().w_full().h(1.0).fill(th::veil(0.075)))
}

pub(super) struct Flow {
    from: [f32; 4],
    pub(super) to: [f32; 4],
    from_radius: f32,
}

pub(super) fn place(cx: &Cx<State>, anchor: &PopupAnchor, card_h: f32, w: f32, h: f32) -> Flow {
    place_w(cx, anchor, W, card_h, w, h)
}

pub(super) fn place_w(cx: &Cx<State>, anchor: &PopupAnchor, card_w: f32, card_h: f32, w: f32, h: f32) -> Flow {
    let clamp_x = |x: f32| x.clamp(EDGE, (w - card_w - EDGE).max(EDGE));
    match anchor {
        PopupAnchor::Point(x, y) => {
            let left = if x + card_w + EDGE > w { x - card_w } else { *x };
            let top = if y + card_h + EDGE <= h { *y } else { y - card_h };
            let (left, top) = (clamp_x(left), top.max(EDGE));
            let (px, py) = (if left >= *x { left } else { left + card_w }, if top >= *y { top } else { top + card_h });
            Flow { from: [px, py, 0.0, 0.0], to: [left, top, card_w, card_h], from_radius: 0.0 }
        }
        PopupAnchor::Key(key) => match cx.window_layout(key) {
            Some([bx, by, bw, bh]) if bx + bw <= kit::RAIL_W => {
                let top = if by < h * 0.5 { by } else { by + bh - card_h };
                let top = top.clamp(EDGE, (h - card_h - EDGE).max(EDGE));
                Flow { from: [bx, by, bw, bh], to: [bx + bw + 2.0 * GAP + 8.0, top, card_w, card_h], from_radius: bh.min(bw) * 0.5 }
            }
            Some([bx, by, bw, bh]) => {
                let down = by + bh + GAP + card_h + EDGE <= h;
                let top = if down { by + bh + GAP } else { by - GAP - card_h };
                Flow { from: [bx, by, bw, bh], to: [clamp_x(bx + bw - card_w), top.max(EDGE), card_w, card_h], from_radius: bh.min(bw) * 0.5 }
            }
            None => {
                let (x, y) = (clamp_x((w - card_w) * 0.5), ((h - card_h) * 0.5).max(EDGE));
                Flow { from: [x + card_w * 0.5, y + card_h * 0.5, 0.0, 0.0], to: [x, y, card_w, card_h], from_radius: 0.0 }
            }
        },
    }
}

pub(super) fn flow_menu(name: &'static str, t: f32, open: bool, modal_card: bool, flow: &Flow, entries: Vec<Entry>, close: fn(&mut State)) -> El {
    let e = t.max(0.0);
    let lerp = |a: f32, b: f32| a + (b - a) * e;
    let [fx, fy, fw, fh] = flow.from;
    let [tx, ty, tw, th_] = flow.to;
    let (x, y) = (lerp(fx, tx), lerp(fy, ty));
    let (w, h) = (lerp(fw, tw).max(0.0), lerp(fh, th_).max(0.0));
    let radius = lerp(flow.from_radius, RADIUS).min(w.min(h) * 0.5);
    let skin = (t * 6.0).clamp(0.0, 1.0);

    let mut items = col().key(format!("{name}-items")).absolute(tx - x, ty - y).w(tw).h(th_).padding(PAD).transition(Transition::none());
    let count = entries.len();
    // Spread stagger across at most 0.34 of the spring so even long menus (15+ items) reach full
    // opacity cleanly instead of leaving the last item dimmed at `t == 1.0`.
    let step = (0.34 / count.saturating_sub(1).max(1) as f32).min(0.032);
    for (i, entry) in entries.into_iter().enumerate() {
        let a = ((t - 0.12 - step * i as f32) / 0.36).clamp(0.0, 1.0);
        let a = a * a * (3.0 - 2.0 * a);
        let el = match entry {
            Entry::Row(r) => r,
            Entry::Divider => divider(),
            Entry::Head(hd) => hd,
            Entry::Block(b, _) => b,
        };
        items = items.child(if a < 0.999 { el.opacity(a) } else { el });
    }
    let body = if t < 0.995 {
        el().key(format!("{name}-clip")).absolute(0.0, 0.0).w(w).h(h).clip_rounded(radius).transition(Transition::none()).child(items)
    } else {
        items
    };
    // Keep `kit::frost` outside `clip_rounded` so `Glass::Menu` paints live backdrop blur from the
    // very first frame of opening instead of being skipped inside an offscreen clip layer.
    let shadow_col = th::rgba(0x000000, if th::light() { 0.14 } else { 0.46 } * skin);
    let card = el()
        .key(format!("{name}-card"))
        .absolute(x, y)
        .w(w)
        .h(h)
        .radius(radius)
        .shadow(14.0, 36.0, shadow_col)
        .children(kit::frost(radius, skin))
        .transition(Transition::none())
        .child(body);
    // `open` puts the dismissal scrim under the card. `modal_card` makes the card itself the
    // modal surface, which the track menu cannot do: its modal lives on the root holding the
    // submenu too, and a second modal on the card would make the submenu inert. Without the
    // card modal, an empty press on the card is absorbed here so the scrim under it does not
    // close the menu for a click on the card's padding or a divider.
    let card = if modal_card {
        card.modal(true, move |s: &mut State| close(s))
    } else if open {
        card.on_press(|_s: &mut State| {}).on_secondary_press(|_s: &mut State, _, _| {})
    } else {
        card
    };

    let mut layer = el().key(format!("{name}-layer")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    layer = layer.child(kit::snapshot().key(format!("{name}-snap")));
    if open {
        layer = layer.child(
            el().key(format!("{name}-scrim")).absolute(0.0, 0.0).w_full().h_full().on_press(move |s: &mut State| close(s)).on_secondary_press(move |s: &mut State, _, _| close(s)),
        );
    }
    layer.child(card)
}

/// Renders the active popover card, anchored to its triggering control.
pub fn popover(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(p) = &s.popover else { return el() };
    let (list, width) = match p {
        Popover::Actions { .. } => (popovers::action_entries(s), 252.0),
        Popover::Card { item, .. } => (popovers::card_entries(s, item), 248.0),
        Popover::Waves { choices, .. } => (popovers::wave_entries(s, choices), 276.0),
        Popover::Quality { .. } => (popovers::quality_entries(s), 236.0),
        Popover::Stage { .. } => {
            let pw = panels::stage_w(s, w, h);
            (panels::stage_entries(s, pw, h), pw)
        }
        Popover::Pinned { item, .. } => (popovers::pinned_entries(s, item), 236.0),
        Popover::Downloads { .. } => (popovers::download_entries(s), 288.0),
        Popover::Liked { .. } => (popovers::liked_entries(s), 256.0),
        Popover::EqPreset { .. } => (popovers::eq_entries(s), 184.0),
        Popover::TrackSort { .. } => (popovers::track_sort_entries(s), 196.0),
        Popover::LibSort { .. } => (popovers::lib_sort_entries(s), 196.0),
        Popover::DiscSort { .. } => (popovers::disc_sort_entries(s), 196.0),
        Popover::Update { .. } => (popovers::update_entries(s), popovers::UPDATE_W),
    };
    let mut flow = place_w(cx, &PopupAnchor::Key(p.anchor().into()), width, height(&list), w, h);
    if matches!(p, Popover::Stage { .. }) {
        let (cover_x, cover) = np::cover_span(s, w, h);
        flow.to[0] = (cover_x + (cover - width) * 0.5).clamp(EDGE, (w - width - EDGE).max(EDGE));
    }
    flow_menu("popover", s.pop.t, s.popover_open, s.popover_open, &flow, list, State::close_popover)
}

const VOL_W: f32 = 44.0;
const VOL_H: f32 = 154.0;
const VOL_TOP: f32 = 32.0;
const VOL_BOTTOM: f32 = 14.0;

/// Renders the minimalist vertical volume capsule expanding upwards from the active speaker button
/// (Home's inline playback bar or the collapsed player dock).
pub fn volume(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let t = s.vol.t;
    let (from, from_radius, on_home) = match cx.window_layout("hm-vol") {
        Some(r) => (r, r[2].min(r[3]) * 0.5, true),
        None => match cx.window_layout("vol-btn").or_else(|| cx.window_layout("vol-mute")) {
            Some(r) => (r, r[2].min(r[3]) * 0.5, false),
            None => ([w * 0.5, h * 0.5, 0.0, 0.0], 0.0, false),
        },
    };
    let cx_mid = from[0] + from[2] * 0.5;
    let to_y = if on_home {
        (from[1] - GAP - VOL_H).max(EDGE)
    } else {
        let dock_top = h - kit::BAR_GAP - kit::BAR_H;
        (dock_top - 10.0 - VOL_H).min(from[1] - GAP - VOL_H).max(EDGE)
    };
    let to = [(cx_mid - VOL_W * 0.5).clamp(EDGE, (w - VOL_W - EDGE).max(EDGE)), to_y, VOL_W, VOL_H];
    let e = t.max(0.0);
    let lerp = |a: f32, b: f32| a + (b - a) * e;
    let (x, y) = (lerp(from[0], to[0]), lerp(from[1], to[1]));
    let (cw, ch) = (lerp(from[2], to[2]).max(0.0), lerp(from[3], to[3]).max(0.0));
    let radius = lerp(from_radius, VOL_W * 0.5).min(cw.min(ch) * 0.5);
    let skin = (t * 6.0).clamp(0.0, 1.0);

    let v = s.player.volume.clamp(0.0, 1.0);
    let field_h = VOL_H - VOL_TOP - VOL_BOTTOM;
    let track_w = 5.0;
    let track_x = (VOL_W - track_w) * 0.5;
    let fill_h = if v > 0.005 { (field_h * v).max(track_w) } else { 0.0 };
    let fill_y = field_h - fill_h;
    let fade_a = ((t - 0.12) / 0.32).clamp(0.0, 1.0);
    let field = el()
        .key("vol-field")
        .role("slider")
        .label(S::Volume.get(s.lang))
        .absolute(to[0] - x, to[1] - y + VOL_TOP)
        .w(VOL_W)
        .h(field_h)
        .cursor(rune::Cursor::Pointer)
        .transition(Transition::none())
        .on_drag(|s: &mut State, d: &mut rune::Drag, _tx: &mut rune::Tx| {
            let f = if d.h > 0.0 { 1.0 - d.y / d.h } else { 0.0 };
            s.set_volume(f.clamp(0.0, 1.0));
        })
        .child(
            el().absolute(track_x, 0.0)
                .w(track_w)
                .h(field_h)
                .radius(track_w * 0.5)
                .fill(th::veil(0.14 * fade_a))
                .transition(Transition::none()),
        )
        .child(
            el().key("vol-fill")
                .absolute(track_x, fill_y)
                .w(track_w)
                .h(fill_h)
                .radius(track_w * 0.5)
                .fill(th::text().alpha(0.92 * fade_a))
                .transition(Transition::none()),
        );
    let pct = (v * 100.0).round() as i32;
    let number = row()
        .absolute(to[0] - x, to[1] - y + 10.0)
        .w(VOL_W)
        .h(16.0)
        .center()
        .transition(Transition::none())
        .child(label(format!("{pct}"), th::MONO, th::text2()).opacity(fade_a));
    let mut inner = el().key("vol-inner").absolute(0.0, 0.0).w(cw).h(ch).transition(Transition::none()).child(number).child(field);
    if t < 0.995 {
        inner = inner.clip_rounded(radius);
    }
    let card = el()
        .key("vol-card")
        .absolute(x, y)
        .w(cw)
        .h(ch)
        .radius(radius)
        .children(kit::frost(radius, skin))
        .transition(Transition::none())
        .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p))
        .on_press(|_s: &mut State| {})
        .on_wheel(super::dock::volume_wheel)
        .on_hover_change(|s: &mut State, over: bool, _tx: &mut rune::Tx| {
            s.vol_card_hover = over;
            if over {
                if s.vol_open || s.vol.t > 0.72 {
                    s.vol_open = true;
                    s.vol_close_at = None;
                }
            } else {
                s.vol_close_at = Some(s.now + 0.24);
            }
        })
        .child(inner);
    // Invisible hover bridge spanning the gap between the volume card and the speaker button so
    // resting or moving the pointer across the gap keeps the popup steadily open without jitter.
    let bridge_top = to[1] + VOL_H - 6.0;
    let bridge_bot = from[1] + 2.0;
    let bridge = (s.vol_open && bridge_bot > bridge_top).then(|| {
        let bx = to[0].min(from[0]) - 6.0;
        let br = (to[0] + VOL_W).max(from[0] + from[2]) + 6.0;
        el().key("vol-bridge")
            .absolute(bx.max(0.0), bridge_top)
            .w((br - bx.max(0.0)).max(VOL_W))
            .h(bridge_bot - bridge_top)
            .transition(Transition::none())
            .on_wheel(super::dock::volume_wheel)
            .on_hover_change(|s: &mut State, over: bool, _tx: &mut rune::Tx| {
                s.vol_bridge_hover = over;
                if over {
                    s.vol_open = true;
                    s.vol_close_at = None;
                } else {
                    s.vol_close_at = Some(s.now + 0.24);
                }
            })
    });
    el().key("vol-layer").absolute(0.0, 0.0).w(0.0).h(0.0).transition(Transition::none()).child(kit::snapshot().key("vol-snap").w(w).h(h)).children(bridge).child(card)
}

/// Renders the profile menu anchored to the rail avatar button.
pub fn profile(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let lang = s.lang;
    let name = super::dock::account_name(s);
    let sub = s.account.as_ref().map(|a| a.login.clone()).unwrap_or_default();
    let plus = s.account.as_ref().is_some_and(|a| a.has_plus) && s.session == Session::Live;
    let initial = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let head = row().w_full().h(HEAD).px(10.0).gap(10.0).items_center().child(super::dock::account_picture(s, 28.0, &initial)).child(
        col()
            .grow(1.0)
            .min_w(0.0)
            .child(row().gap(6.0).items_center().min_w(0.0).child(label(name, th::BODY_M, th::text()).truncate().min_w(0.0)).children(plus.then(|| kit::plus_badge(lang))))
            .child(label(sub, th::SMALL, th::text3()).truncate().min_w(0.0)),
    );
    let entry = |key: &'static str, ic: &'static Icon, text: &str, on: bool| menu_row(key, ic, text, on);
    let list = vec![
        Entry::Head(head),
        Entry::Divider,
        Entry::Row(entry("menu-account", &icons::USER, S::Account.get(lang), s.settings_open && s.settings_tab == super::settings::SetTab::General).on_press(|s: &mut State| {
            s.settings_tab = super::settings::SetTab::General;
            s.open_settings();
        })),
        Entry::Divider,
        Entry::Row(entry("menu-out", &icons::SIGN_OUT, S::SignOut.get(lang), false).on_press(|s: &mut State| s.sign_out())),
    ];
    let card_h = height(&list);
    let flow = match cx.window_layout("profile") {
        Some([bx, by, bw, bh]) => {
            let left = bx.clamp(EDGE, (w - W - EDGE).max(EDGE));
            let top = (by + bh + 8.0).clamp(EDGE, (h - card_h - EDGE).max(EDGE));
            Flow { from: [bx, by, bw, bh], to: [left, top, W, card_h], from_radius: bh.min(bw) * 0.5 }
        }
        None => place(cx, &PopupAnchor::Key("profile".into()), card_h, w, h),
    };
    flow_menu("menu", s.menu.t, s.menu_open, s.menu_open, &flow, list, |s| s.menu_open = false)
}
