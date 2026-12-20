//! Context menus, popovers, confirmation dialogs, and the dock volume card.
//!
//! Each menu springs out of its anchor (a button rect or click point) driven by one `Pop` spring
//! per surface so reversing mid-flight never jumps.

mod dialogs;
mod panels;
mod popovers;
mod track;

use rune::{Cursor, Cx, El, Icon, PopupAnchor, Transition, col, el, row};

use super::icons;
use super::kit::{self, label, menu_row};
use super::np;
use crate::app::{Popover, State};
use crate::i18n::S;
use crate::theme as th;

pub use dialogs::{delete_download_confirm, delete_playlist_confirm, download_confirm, name_dialog};
pub use panels::{look_changed, lyric_rows, reset_look, set_stage_value, stage_value};
pub use track::{overlay, track_link};

const RADIUS: f32 = 19.0;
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
            Entry::Row(_) => kit::menu_row_h(),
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
    row().w_full().h(DIVIDER).px(10.0).items_center().child(el().w_full().h(1.0).fill(th::block_sep()))
}

pub(super) struct Flow {
    from: [f32; 4],
    pub(super) to: [f32; 4],
    from_radius: f32,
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

fn is_touch_surface() -> bool {
    kit::is_mobile() || (cfg!(any(target_os = "android", target_os = "ios")) && kit::is_tablet())
}

/// Renders entries directly inside the single sheet surface with thin hairline dividers between
/// groups, avoiding nested boxes inside modals and bottom sheets.
fn render_flat_entries(entries: Vec<Entry>) -> Vec<El> {
    let sep_col = th::block_sep();
    let mut out: Vec<El> = Vec::new();
    let mut prev_divider = true;
    for entry in entries {
        match entry {
            Entry::Row(r) => {
                out.push(r);
                prev_divider = false;
            }
            Entry::Divider => {
                if !prev_divider {
                    out.push(row().w_full().h(9.0).px(12.0).items_center().child(el().w_full().h(1.0).fill(sep_col)));
                    prev_divider = true;
                }
            }
            Entry::Head(hd) => {
                out.push(hd);
                prev_divider = false;
            }
            Entry::Block(b, _) => {
                out.push(b);
                prev_divider = false;
            }
        }
    }
    if prev_divider && !out.is_empty() {
        out.pop();
    }
    out
}

/// Frosted dark-glass mobile Bottom Sheet with continuous squircle corners, top drag handle,
/// and swipe-down dismissal.
#[expect(clippy::too_many_arguments, reason = "context menu positioning and sizing parameters")]
pub(super) fn bottom_sheet(
    name: &'static str,
    t: f32,
    open: bool,
    modal_card: bool,
    win_h: f32,
    drag_y: f32,
    header: Option<El>,
    entries: Vec<Entry>,
    close: fn(&mut State),
) -> El {
    let e = t.clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - e).powi(3);
    let light = th::light();
    let has_header = header.is_some();
    let header_est = if has_header { 74.0 } else { 0.0 };
    let max_scroll_h = (win_h * 0.78 - 36.0 - header_est - kit::safe_bottom()).max(180.0);
    let list_h = height(&entries);
    let est_h = (list_h + header_est + 44.0 + kit::safe_bottom()).min(win_h * 0.86);

    let kb = kit::keyboard_inset();
    let mut items =
        col().key(format!("{name}-bs-items")).w_full().px(12.0).pt(4.0).pb(if kb > 0.0 { 14.0 } else { kit::safe_bottom() + 14.0 }).gap(2.0).transition(Transition::none());
    for child in render_flat_entries(entries) {
        items = items.child(child);
    }

    let sheet_drag_handler = move |allow_tap_close: bool| {
        move |s: &mut State, d: &mut rune::Drag, _tx: &mut rune::Tx| match d.phase {
            rune::Phase::Down => {
                d.data = 0.0;
                s.sheet_dragging = false;
            }
            rune::Phase::Move => {
                if d.data == 0.0 && d.dy > 6.0 && d.dy >= d.dx.abs() * 1.1 {
                    d.data = 1.0;
                    s.sheet_dragging = true;
                }
                if d.data == 1.0 {
                    s.sheet_drag.t = d.dy.max(0.0);
                    s.sheet_drag.v = 0.0;
                }
            }
            rune::Phase::Up => {
                let vy = d.velocity()[1];
                let pulled = s.sheet_drag.t;
                s.sheet_dragging = false;
                let swiped = d.data == 1.0 && (pulled > 56.0 || (vy > 320.0 && pulled > 16.0));
                let tapped = allow_tap_close && d.dx.abs() < 8.0 && d.dy.abs() < 8.0;
                if !d.cancelled() && (swiped || tapped) {
                    s.sheet_drag = crate::app::Pop::default();
                    close(s);
                } else {
                    s.sheet_drag.v = vy.clamp(-1400.0, 1400.0);
                }
            }
        }
    };

    let handle = row()
        .key(format!("{name}-bs-handle"))
        .w_full()
        .h(32.0)
        .center()
        .cursor(Cursor::Pointer)
        .on_drag(sheet_drag_handler(true))
        .child(el().w(36.0).h(4.0).radius(2.0).fill(th::veil(if light { 0.20 } else { 0.26 })));

    let content_total_h = list_h + kit::safe_bottom() + 24.0;
    let needs_scroll = content_total_h > max_scroll_h - 24.0;
    let body = if needs_scroll {
        col().key(format!("{name}-bs-scroll")).w_full().h(max_scroll_h).scroll(rune::ScrollSpec { stick_bottom: false }).transition(Transition::none()).child(items)
    } else {
        col().key(format!("{name}-bs-static")).w_full().transition(Transition::none()).on_drag(sheet_drag_handler(false)).child(items)
    };

    let drag_y = if open { drag_y.max(0.0) } else { 0.0 };
    let tablet = cfg!(any(target_os = "android", target_os = "ios")) && kit::is_tablet();
    let sheet_r = crate::ui::design::sheet_r();
    let base_sheet = col()
        .key(format!("{name}-bs-card"))
        .shadow(0.0, 30.0, th::rgba(0x000000, if light { 0.16 } else { 0.54 } * ease))
        .offset(0.0, (1.0 - ease) * (est_h + 36.0) + drag_y)
        .transition(Transition::none())
        .child(handle);
    let mut sheet = if tablet {
        crate::ui::design::sheet_surface(base_sheet.w_full().max_w(520.0), crate::ui::design::modal_r(), 1.0)
    } else {
        crate::ui::design::sheet_surface_corners(base_sheet.pin(Some(0.0), None, Some(0.0), Some(kb)), [sheet_r, sheet_r, 0.0, 0.0], 1.0)
    };
    if let Some(hd) = header {
        sheet = sheet
            .child(col().w_full().px(14.0).pb(6.0).on_drag(sheet_drag_handler(false)).child(hd))
            .child(row().w_full().h(1.0).px(16.0).mb(2.0).child(el().w_full().h(1.0).fill(th::block_sep())));
    }
    sheet = sheet.child(body);

    sheet = if modal_card {
        sheet.modal(true, move |s: &mut State| close(s))
    } else if open {
        sheet.on_press(|_s: &mut State| {}).on_secondary_press(|_s: &mut State, _, _| {})
    } else {
        sheet
    };

    let mut layer = el().key(format!("{name}-layer")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    if open || ease > 0.01 {
        let mut scrim = el().key(format!("{name}-scrim")).absolute(0.0, 0.0).w_full().h_full().fill(th::scrim(ease)).transition(Transition::none());
        if open {
            scrim = scrim.on_press(move |s: &mut State| close(s)).on_secondary_press(move |s: &mut State, _, _| close(s));
        }
        layer = layer.child(scrim);
    }
    if tablet {
        layer.child(row().key(format!("{name}-bs-tablet-wrap")).pin(Some(24.0), None, Some(24.0), Some(kb + 16.0)).justify_center().transition(Transition::none()).child(sheet))
    } else {
        layer.child(sheet)
    }
}

/// Centered opaque matte continuous squircle modal for action menus & quick pickers on mobile/tablet.
#[expect(clippy::too_many_arguments, reason = "context menu positioning and sizing parameters")]
pub(super) fn center_modal(name: &'static str, t: f32, open: bool, modal_card: bool, win_h: f32, header: Option<El>, entries: Vec<Entry>, close: fn(&mut State)) -> El {
    let light = th::light();
    let e = t.clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - e).powi(3);
    let header_est = if header.is_some() { 68.0 } else { 0.0 };
    let list_h = height(&entries);
    let max_scroll_h = (win_h * 0.72 - header_est - 24.0).max(160.0);

    let mut items = col().key(format!("{name}-cm-items")).w_full().px(10.0).py(8.0).gap(2.0).transition(Transition::none());
    for child in render_flat_entries(entries) {
        items = items.child(child);
    }
    let body = if list_h + 16.0 > max_scroll_h {
        col().key(format!("{name}-cm-scroll")).w_full().h(max_scroll_h).scroll(rune::ScrollSpec { stick_bottom: false }).transition(Transition::none()).child(items)
    } else {
        items
    };

    let mut card = crate::ui::design::sheet_surface(
        col().key(format!("{name}-cm-card")).w_full().max_w(364.0).pt(if header.is_some() { 14.0 } else { 2.0 }).pb(2.0).offset(0.0, (1.0 - ease) * 14.0),
        crate::ui::design::modal_r(),
        1.0,
    )
    .shadow(0.0, 28.0, th::rgba(0x000000, if light { 0.16 } else { 0.56 } * ease))
    .transition(Transition::none());
    if let Some(hd) = header {
        card = card.child(col().w_full().px(14.0).child(hd));
    }
    card = card.child(body);
    if ease < 0.999 {
        card = card.scale(0.96 + 0.04 * ease).opacity(ease);
    }
    card = if modal_card {
        card.modal(true, move |s: &mut State| close(s))
    } else if open {
        card.on_press(|_s: &mut State| {}).on_secondary_press(|_s: &mut State, _, _| {})
    } else {
        card
    };

    let mut layer = el().key(format!("{name}-layer")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    if open || ease > 0.01 {
        let mut scrim = el().key(format!("{name}-scrim")).absolute(0.0, 0.0).w_full().h_full().px(20.0).center().fill(th::scrim(ease)).transition(Transition::none()).child(card);
        if open {
            scrim = scrim.on_press(move |s: &mut State| close(s)).on_secondary_press(move |s: &mut State, _, _| close(s));
        }
        layer = layer.child(scrim);
    }
    layer
}

#[expect(clippy::too_many_arguments, reason = "context menu positioning and sizing parameters")]
pub(super) fn flow_menu(name: &'static str, t: f32, open: bool, modal_card: bool, win_h: f32, _drag_y: f32, flow: &Flow, entries: Vec<Entry>, close: fn(&mut State)) -> El {
    if is_touch_surface() {
        return center_modal(name, t, open, modal_card, win_h, None, entries, close);
    }
    let e = t.max(0.0);
    let lerp = |a: f32, b: f32| a + (b - a) * e;
    let [fx, fy, fw, fh] = flow.from;
    let [tx, ty, tw, th_] = flow.to;
    let (x, y) = (lerp(fx, tx), lerp(fy, ty));
    let (w, h) = (lerp(fw, tw).max(0.0), lerp(fh, th_).max(0.0));
    let radius = lerp(flow.from_radius, RADIUS).min(w.min(h) * 0.5);
    let skin = (t * 2.4).clamp(0.0, 1.0);
    let skin = skin * skin * (3.0 - 2.0 * skin);

    let mut items = col().key(format!("{name}-items")).absolute(tx - x, ty - y).w(tw).h(th_).padding(PAD).transition(Transition::none());
    let count = entries.len();
    // Spread stagger tightly so items appear and vanish in sync with the frosted glass card.
    let step = (0.24 / count.saturating_sub(1).max(1) as f32).min(0.024);
    for (i, entry) in entries.into_iter().enumerate() {
        let a = ((t - 0.04 - step * i as f32) / 0.28).clamp(0.0, 1.0);
        let a = a * a * (3.0 - 2.0 * a);
        let el = match entry {
            Entry::Row(r) => r,
            Entry::Divider => divider(),
            Entry::Head(hd) => hd,
            Entry::Block(b, _) => b,
        };
        items = items.child(if a < 0.999 { el.opacity(a) } else { el });
    }
    let body = if t < 0.995 { el().key(format!("{name}-clip")).absolute(0.0, 0.0).w(w).h(h).clip_rounded(radius).transition(Transition::none()).child(items) } else { items };
    // Keep `kit::frost` outside `clip_rounded` so `Glass::Menu` paints live backdrop blur from the
    // very first frame of opening instead of being skipped inside an offscreen clip layer.
    let shadow_col = th::rgba(0x000000, if th::light() { 0.14 } else { 0.46 } * skin);
    let card = el()
        .key(format!("{name}-card"))
        .absolute(x, y)
        .w(w)
        .h(h)
        .radius(radius)
        .continuous_corners()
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
    kit::begin_menu_measure();
    let (list, min_w, max_w, fixed_w) = match p {
        Popover::Actions { .. } => (popovers::action_entries(s), 220.0, 340.0, None),
        Popover::Card { item, .. } => (popovers::card_entries(s, item), 220.0, 340.0, None),
        Popover::Waves { choices, .. } => (popovers::wave_entries(s, choices), 248.0, 360.0, None),
        Popover::Quality { .. } => (popovers::quality_entries(s), 228.0, 340.0, None),
        Popover::Stage { .. } => {
            let pw = panels::stage_w(s, w, h);
            (panels::stage_entries(s, pw, h), pw, pw, Some(pw))
        }
        Popover::Pinned { item, .. } => (popovers::pinned_entries(s, item), 210.0, 320.0, None),
        Popover::Liked { .. } => (popovers::liked_entries(s), 224.0, 340.0, None),
        Popover::EqPreset { .. } => (popovers::eq_entries(s), 176.0, 300.0, None),
        Popover::TrackSort { .. } => (popovers::track_sort_entries(s), 184.0, 310.0, None),
        Popover::LibSort { .. } => (popovers::lib_sort_entries(s), 184.0, 310.0, None),
        Popover::DiscSort { .. } => (popovers::disc_sort_entries(s), 184.0, 310.0, None),
        Popover::Update { .. } => (popovers::update_entries(s), popovers::UPDATE_W, popovers::UPDATE_W, Some(popovers::UPDATE_W)),
        Popover::SleepTimer { .. } => (popovers::sleep_timer_entries(s), 256.0, 256.0, Some(256.0)),
    };
    let measured = kit::finish_menu_measure();
    let width = fixed_w.unwrap_or_else(|| measured.clamp(min_w, max_w)).min((w - 2.0 * EDGE).max(min_w));
    let mut flow = place_w(cx, &PopupAnchor::Key(p.anchor().into()), width, height(&list), w, h);
    if matches!(p, Popover::Stage { .. }) {
        let (cover_x, cover) = np::cover_span(s, w, h);
        flow.to[0] = (cover_x + (cover - width) * 0.5).clamp(EDGE, (w - width - EDGE).max(EDGE));
    }
    let is_info_sheet = matches!(p, Popover::Stage { .. } | Popover::Update { .. } | Popover::Actions { .. } | Popover::Liked { .. } | Popover::Card { .. });
    if is_touch_surface() && is_info_sheet {
        return bottom_sheet("popover", s.pop.t, s.popover_open, s.popover_open, h, s.sheet_drag.t, None, list, State::close_popover);
    }
    flow_menu("popover", s.pop.t, s.popover_open, s.popover_open, h, s.sheet_drag.t, &flow, list, State::close_popover)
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
        .cursor(Cursor::Pointer)
        .transition(Transition::none())
        .on_drag(|s: &mut State, d: &mut rune::Drag, _tx: &mut rune::Tx| {
            let f = if d.h > 0.0 { 1.0 - d.y / d.h } else { 0.0 };
            s.set_volume(f.clamp(0.0, 1.0));
        })
        .child(el().absolute(track_x, 0.0).w(track_w).h(field_h).radius(track_w * 0.5).fill(th::veil(0.14 * fade_a)).transition(Transition::none()))
        .child(el().key("vol-fill").absolute(track_x, fill_y).w(track_w).h(fill_h).radius(track_w * 0.5).fill(th::text().alpha(0.92 * fade_a)).transition(Transition::none()));
    let pct = (v * 100.0).round() as i32;
    let number =
        row().absolute(to[0] - x, to[1] - y + 10.0).w(VOL_W).h(16.0).center().transition(Transition::none()).child(label(format!("{pct}"), th::MONO, th::text2()).opacity(fade_a));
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
        .continuous_corners()
        .children(kit::frost(radius, skin))
        .transition(Transition::none())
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
    let initial = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    kit::begin_menu_measure();
    let head_w = 14.0 + 20.0 + 34.0 + 10.0 + kit::measure_w(&name, th::BODY_M).max(kit::measure_w(&sub, th::SMALL)).ceil() + 14.0;
    kit::note_menu_w(head_w);
    let head = row().w_full().h(HEAD + 4.0).px(10.0).gap(10.0).items_center().child(super::dock::account_picture(s, 34.0, &initial)).child(
        col().grow(1.0).min_w(0.0).gap(1.0).child(label(name, th::BODY_M, th::text()).truncate().min_w(0.0)).child(label(sub, th::SMALL, th::text3()).truncate().min_w(0.0)),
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
    let card_w = kit::finish_menu_measure().clamp(210.0, 320.0).min((w - 2.0 * EDGE).max(210.0));
    let card_h = height(&list);
    let flow = match cx.window_layout("profile") {
        Some([bx, by, bw, bh]) => {
            let left = bx.clamp(EDGE, (w - card_w - EDGE).max(EDGE));
            let top = (by + bh + 8.0).clamp(EDGE, (h - card_h - EDGE).max(EDGE));
            Flow { from: [bx, by, bw, bh], to: [left, top, card_w, card_h], from_radius: bh.min(bw) * 0.5 }
        }
        None => place_w(cx, &PopupAnchor::Key("profile".into()), card_w, card_h, w, h),
    };
    flow_menu("menu", s.menu.t, s.menu_open, s.menu_open, h, s.sheet_drag.t, &flow, list, |s| s.menu_open = false)
}
