mod dialogs;
mod panels;
mod popovers;
mod track;

use rune::{Cursor, Cx, El, Icon, PopupAnchor, Transition, col, el, row};

use super::icons;
use super::kit::{self, label, menu_row};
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
const DIVIDER: f32 = 8.0;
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
    el().w_full().h(DIVIDER)
}

pub(super) struct Flow {
    from: [f32; 4],
    pub(super) to: [f32; 4],
}

pub(super) fn place_w(cx: &Cx<State>, anchor: &PopupAnchor, card_w: f32, card_h: f32, w: f32, h: f32) -> Flow {
    let clamp_x = |x: f32| x.clamp(EDGE, (w - card_w - EDGE).max(EDGE));
    match anchor {
        PopupAnchor::Point(x, y) => {
            let left = if x + card_w + EDGE > w { x - card_w } else { *x };
            let top = if y + card_h + EDGE <= h { *y } else { y - card_h };
            let (left, top) = (clamp_x(left), top.max(EDGE));
            let (px, py) = (if left >= *x { left } else { left + card_w }, if top >= *y { top } else { top + card_h });
            Flow { from: [px, py, 0.0, 0.0], to: [left, top, card_w, card_h] }
        }
        PopupAnchor::Key(key) => match cx.window_layout(key) {
            Some([bx, by, bw, bh]) if bx + bw <= kit::RAIL_W => {
                let top = if by < h * 0.5 { by } else { by + bh - card_h };
                let top = top.clamp(EDGE, (h - card_h - EDGE).max(EDGE));
                Flow { from: [bx, by, bw, bh], to: [bx + bw + 2.0 * GAP + 8.0, top, card_w, card_h] }
            }
            Some([bx, by, bw, bh]) => {
                let down = by + bh + GAP + card_h + EDGE <= h;
                let in_dock = !kit::is_mobile() && by >= h - kit::BAR_GAP - kit::BAR_H - 4.0;
                let top = if down {
                    by + bh + GAP
                } else if in_dock {
                    let dock_top = h - kit::BAR_GAP - kit::BAR_H;
                    (dock_top - 10.0 - card_h).min(by - GAP - card_h)
                } else {
                    by - GAP - card_h
                };
                Flow { from: [bx, by, bw, bh], to: [clamp_x(bx + bw - card_w), top.max(EDGE), card_w, card_h] }
            }
            None => {
                let (x, y) = (clamp_x((w - card_w) * 0.5), ((h - card_h) * 0.5).max(EDGE));
                Flow { from: [x + card_w * 0.5, y + card_h * 0.5, 0.0, 0.0], to: [x, y, card_w, card_h] }
            }
        },
    }
}

fn is_touch_surface() -> bool {
    kit::is_mobile() || (cfg!(any(target_os = "android", target_os = "ios")) && kit::is_tablet())
}

fn render_flat_entries(entries: Vec<Entry>) -> Vec<El> {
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
                    out.push(row().w_full().h(11.0).px(14.0).items_center().child(el().w_full().h(1.0).fill(th::block_sep())));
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
    let light = th::light();
    let has_header = header.is_some();
    let header_est = if has_header { 74.0 } else { 0.0 };
    let max_scroll_h = (win_h * 0.76 - 28.0 - header_est - kit::safe_bottom()).max(180.0);
    let list_h = height(&entries);
    let est_h = (list_h + header_est + 36.0 + kit::safe_bottom()).min(win_h * 0.86);
    let dismiss_px = (est_h * 0.28).clamp(52.0, 118.0);

    let kb = kit::keyboard_inset();
    let mut items =
        col().key(format!("{name}-bs-items")).w_full().px(14.0).pt(2.0).pb(if kb > 0.0 { 16.0 } else { kit::safe_bottom() + 18.0 }).gap(2.0).transition(Transition::none());
    for child in render_flat_entries(entries) {
        items = items.child(child);
    }

    let attach_sheet_pan = |target: El| -> El {
        target.on_gesture_arena(
            |arena| {
                arena.add(crate::ui::np::DownPanRecognizer::new(4.5));
            },
            move |s: &mut State, out: rune::ArenaOutput, _tx: &mut rune::Tx| {
                if let rune::RecognizerOutput::Pan { phase, dx: vy, total_dy, cancelled, .. } = out.output {
                    match phase {
                        rune::GesturePhase::Began | rune::GesturePhase::Moved => {
                            let was_past = s.sheet_drag.t >= dismiss_px;
                            s.sheet_dragging = true;
                            let dy = total_dy.max(0.0);
                            s.sheet_drag.t = dy;
                            s.sheet_drag.v = 0.0;
                            if !was_past && dy >= dismiss_px {
                                crate::haptic::tick();
                            }
                        }
                        rune::GesturePhase::Ended => {
                            let pulled = s.sheet_drag.t;
                            s.sheet_dragging = false;
                            let swiped = !cancelled && (pulled >= dismiss_px || (vy > 320.0 && pulled > 18.0));
                            if swiped {
                                crate::haptic::light();
                                close(s);
                            } else {
                                s.sheet_drag.v = vy.clamp(-1400.0, 1400.0);
                            }
                        }
                    }
                }
            },
        )
    };

    let handle = row()
        .key(format!("{name}-bs-handle"))
        .w_full()
        .h(24.0)
        .pt(8.0)
        .items_start()
        .justify_center()
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut State| {
            crate::haptic::light();
            close(s);
        })
        .child(el().w(36.0).h(4.0).radius(2.0).fill(th::veil(if light { 0.20 } else { 0.28 })));

    let content_total_h = list_h + kit::safe_bottom() + 24.0;
    let needs_scroll = content_total_h > max_scroll_h - 24.0;
    let body = if needs_scroll {
        col()
            .key(format!("{name}-bs-scroll"))
            .w_full()
            .h(max_scroll_h)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .scroll_edge_fade(18.0)
            .transition(Transition::none())
            .child(items)
    } else {
        col().key(format!("{name}-bs-static")).w_full().transition(Transition::none()).child(items)
    };

    let pulled = drag_y.max(0.0);
    let tablet = cfg!(any(target_os = "android", target_os = "ios")) && kit::is_tablet();
    let sheet_r = crate::ui::design::sheet_r();
    let slide_y = ((1.0 - e) * (est_h + 28.0) + pulled).round();
    let scrim_a = (e * (1.0 - (pulled / (est_h + 64.0)).clamp(0.0, 0.85))).clamp(0.0, 1.0);
    let base_sheet = col()
        .key(format!("{name}-bs-card"))
        .shadow(0.0, 28.0, th::rgba(0x000000, if light { 0.16 } else { 0.56 } * scrim_a))
        .border(1.0, th::sheet_border(e))
        .offset(0.0, slide_y)
        .transition(Transition::none());
    let mut sheet = if tablet {
        crate::ui::design::sheet_surface(base_sheet.w_full().max_w(500.0), crate::ui::design::modal_r(), 1.0)
    } else {
        crate::ui::design::sheet_surface_corners(base_sheet.pin(Some(0.0), None, Some(0.0), Some(kb)), [sheet_r, sheet_r, 0.0, 0.0], 1.0)
    };
    let top_chrome = {
        let mut top = col().w_full().child(handle);
        if let Some(hd) = header {
            top = top.child(col().w_full().px(14.0).pb(8.0).child(hd)).child(row().w_full().h(1.0).px(16.0).mb(2.0).child(el().w_full().h(1.0).fill(th::block_sep())));
        }
        if needs_scroll && open { attach_sheet_pan(top) } else { top }
    };
    sheet = sheet.child(top_chrome).child(body);
    if !needs_scroll && open {
        sheet = attach_sheet_pan(sheet);
    }

    sheet = if modal_card {
        sheet.modal(true, move |s: &mut State| close(s))
    } else if open {
        sheet.on_press(|_s: &mut State| {}).on_secondary_press(|_s: &mut State, _, _| {})
    } else {
        sheet
    };

    let mut layer = el().key(format!("{name}-layer")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    if open || scrim_a > 0.01 {
        let mut scrim = el().key(format!("{name}-scrim")).absolute(0.0, 0.0).w_full().h_full().fill(th::scrim(scrim_a)).transition(Transition::none());
        if open {
            scrim = scrim
                .on_press(move |s: &mut State| {
                    crate::haptic::light();
                    close(s);
                })
                .on_secondary_press(move |s: &mut State, _, _| close(s));
        }
        layer = layer.child(scrim);
    }
    if tablet {
        layer.child(row().key(format!("{name}-bs-tablet-wrap")).pin(Some(24.0), None, Some(24.0), Some(kb + 16.0)).justify_center().transition(Transition::none()).child(sheet))
    } else {
        layer.child(sheet)
    }
}

pub(super) fn menu_level(s: &State) -> u8 {
    if s.settings_open || s.sheet_open || s.download_confirm.is_some() || s.name_dialog.is_some() { 5 } else { 4 }
}

#[expect(clippy::too_many_arguments, reason = "context menu positioning and sizing parameters")]
pub(super) fn flow_menu(
    name: &'static str,
    level: u8,
    t: f32,
    open: bool,
    modal_card: bool,
    win_h: f32,
    drag_y: f32,
    flow: &Flow,
    entries: Vec<Entry>,
    close: fn(&mut State),
) -> El {
    if is_touch_surface() {
        return bottom_sheet(name, t, open, modal_card, win_h, drag_y, None, entries, close);
    }
    let e = t.clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - e).powi(3);
    let [fx, fy, fw, fh] = flow.from;
    let [tx, ty, tw, th_] = flow.to;
    let radius = RADIUS.min(tw.min(th_) * 0.5);
    let skin = (e * 1.6).clamp(0.0, 1.0);
    let skin = 1.0 - (1.0 - skin).powi(2);

    // Origin-aware entrance: scale from 0.94 with a short 6 px slide from the trigger edge
    // instead of ballooning from 0x0.
    let anchor_cx = fx + fw * 0.5;
    let anchor_cy = fy + fh * 0.5;
    let ox = ((anchor_cx - tx) / tw.max(1.0)).clamp(0.0, 1.0);
    let oy = ((anchor_cy - ty) / th_.max(1.0)).clamp(0.0, 1.0);
    let dy = if anchor_cy > ty + th_ * 0.5 { 6.0 } else { -6.0 };
    let scale = 0.94 + 0.06 * ease;

    let mut items = col().key(format!("{name}-items")).w(tw).h(th_).padding(PAD).transition(Transition::none());
    for entry in entries {
        let el = match entry {
            Entry::Row(r) => r,
            Entry::Divider => divider(),
            Entry::Head(hd) => hd,
            Entry::Block(b, _) => b,
        };
        items = items.child(el);
    }
    let (sy, sblur, shadow_col) = th::surface_shadow(level, skin);
    let mut card = el()
        .key(format!("{name}-card"))
        .absolute(tx, ty)
        .w(tw)
        .h(th_)
        .radius(radius)
        .continuous_corners()
        .origin(ox, oy)
        .scale(scale)
        .offset(0.0, (1.0 - ease) * dy)
        .shadow(sy, sblur, shadow_col)
        .children(kit::frost_at(level, radius, skin))
        .transition(Transition::none())
        .child(items);
    if ease < 0.999 {
        card = card.opacity(ease);
    }
    let card = if modal_card {
        card.modal(true, move |s: &mut State| close(s))
    } else if open {
        card.on_press(|_s: &mut State| {}).on_secondary_press(|_s: &mut State, _, _| {})
    } else {
        card
    };

    let mut layer = el().key(format!("{name}-layer")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).instant_changes();
    if open {
        layer = layer.child(
            el().key(format!("{name}-scrim")).absolute(0.0, 0.0).w_full().h_full().on_press(move |s: &mut State| close(s)).on_secondary_press(move |s: &mut State, _, _| close(s)),
        );
    }
    layer.child(card)
}

pub fn popover(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(p) = &s.popover else { return el() };
    kit::begin_menu_measure();
    let (list, min_w, max_w, fixed_w) = match p {
        Popover::Actions { .. } => (popovers::action_entries(s), 220.0, 340.0, None),
        Popover::Card { item, .. } => (popovers::card_entries(s, item), 220.0, 340.0, None),
        Popover::Waves { choices, .. } => (popovers::wave_entries(s, choices), 248.0, 360.0, None),
        Popover::Quality { .. } => (popovers::quality_entries(s), 228.0, 340.0, None),
        Popover::Pinned { item, .. } => (popovers::pinned_entries(s, item), 210.0, 320.0, None),
        Popover::Liked { .. } => (popovers::liked_entries(s), 224.0, 340.0, None),
        Popover::EqPreset { .. } => (popovers::eq_entries(s), 176.0, 300.0, None),
        Popover::OutputDevice { .. } => (popovers::output_device_entries(s), 260.0, 320.0, None),
        Popover::TrackSort { .. } => (popovers::track_sort_entries(s), 184.0, 310.0, None),
        Popover::LibSort { .. } => (popovers::lib_sort_entries(s), 184.0, 310.0, None),
        Popover::DiscSort { .. } => (popovers::disc_sort_entries(s), 184.0, 310.0, None),
        Popover::Update { .. } => (popovers::update_entries(s), popovers::UPDATE_W, popovers::UPDATE_W, Some(popovers::UPDATE_W)),
        Popover::SleepTimer { .. } => (popovers::sleep_timer_entries(s), 256.0, 256.0, Some(256.0)),
    };
    let measured = kit::finish_menu_measure();
    let width = fixed_w.unwrap_or_else(|| measured.clamp(min_w, max_w)).min((w - 2.0 * EDGE).max(min_w));
    let flow = place_w(cx, &PopupAnchor::Key(p.anchor().into()), width, height(&list), w, h);
    if is_touch_surface() {
        return bottom_sheet("popover", s.pop.t, s.popover_open, s.popover_open, h, s.sheet_drag.t, None, list, State::close_popover);
    }
    flow_menu("popover", menu_level(s), s.pop.t, s.popover_open, s.popover_open, h, s.sheet_drag.t, &flow, list, State::close_popover)
}

const VOL_W: f32 = 44.0;
const VOL_H: f32 = 154.0;
const VOL_TOP: f32 = 32.0;
const VOL_BOTTOM: f32 = 14.0;

pub fn volume(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let t = s.vol.t;
    let anchor = if s.np_open {
        cx.window_layout("np-vol-btn").map(|r| (r, true))
    } else {
        cx.window_layout("hm-vol").map(|r| (r, true)).or_else(|| cx.window_layout("vol-btn").or_else(|| cx.window_layout("vol-mute")).map(|r| (r, false)))
    };
    let (from, from_radius, free_pos) = match anchor {
        Some((r, free)) => (r, r[2].min(r[3]) * 0.5, free),
        None => ([w * 0.5, h * 0.5, 0.0, 0.0], 0.0, false),
    };
    let cx_mid = from[0] + from[2] * 0.5;
    let to_y = if free_pos {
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
    let (sy, sblur, shadow_col) = th::surface_shadow(4, skin);
    let card = el()
        .key("vol-card")
        .absolute(x, y)
        .w(cw)
        .h(ch)
        .radius(radius)
        .continuous_corners()
        .shadow(sy, sblur, shadow_col)
        .children(kit::frost_at(4, radius, skin))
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
    el().key("vol-layer").absolute(0.0, 0.0).w(0.0).h(0.0).transition(Transition::none()).children(bridge).child(card)
}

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
    let mut list = vec![Entry::Head(head), Entry::Divider];
    if !kit::is_mobile() {
        let mini_lbl = if s.mini_open { S::CloseMiniPlayer } else { S::OpenMiniPlayer }.get(lang);
        list.push(Entry::Row(entry("menu-mini", &crate::ui::np::icons::MINI, mini_lbl, s.mini_open).on_press(|s: &mut State| {
            s.menu_open = false;
            s.toggle_mini_player();
        })));
    }
    let update_lbl = match &s.update {
        crate::update::Ui::Checking => S::UpdateChecking.get(lang).to_owned(),
        crate::update::Ui::Available(r) => format!("{} v{}", S::UpdateShort.get(lang), r.version.trim_start_matches(['v', 'V'])),
        crate::update::Ui::Ready(r) => format!("{} v{}", S::UpdateReady.get(lang), r.version.trim_start_matches(['v', 'V'])),
        crate::update::Ui::Downloading { done, total, verifying, .. } => {
            if *verifying {
                S::UpdateVerifying.get(lang).to_owned()
            } else {
                let pct = if *total > 0 { (done * 100 / total).min(100) } else { 0 };
                format!("{} {pct}%", S::UpdateDownloading.get(lang))
            }
        }
        crate::update::Ui::Installing => S::UpdateInstalling.get(lang).to_owned(),
        _ => S::TrayCheckUpdates.get(lang).to_owned(),
    };
    let update_ready = matches!(s.update, crate::update::Ui::Available(_) | crate::update::Ui::Ready(_) | crate::update::Ui::Downloading { .. });
    list.push(Entry::Row(entry("menu-updates", &icons::UPDATE_RING, &update_lbl, update_ready).on_press(move |s: &mut State| {
        s.menu_open = false;
        if update_ready {
            s.open_settings_updates();
        } else {
            s.check_updates(true);
        }
    })));
    list.push(Entry::Row(entry("menu-whats-new", &icons::SPARKLE, S::WhatsNew.get(lang), s.whats_new_open).on_press(|s: &mut State| {
        s.menu_open = false;
        s.open_whats_new();
    })));
    list.push(Entry::Row(entry("menu-settings", &icons::NAV_SETTINGS, S::Settings.get(lang), s.settings_open).on_press(|s: &mut State| {
        s.menu_open = false;
        s.open_settings();
    })));
    list.push(Entry::Divider);
    list.push(Entry::Row(entry("menu-out", &icons::SIGN_OUT, S::SignOutAccount.get(lang), false).on_press(|s: &mut State| s.sign_out())));
    let card_w = kit::finish_menu_measure().clamp(220.0, 320.0).min((w - 2.0 * EDGE).max(220.0));
    let card_h = height(&list);
    let flow = match cx.window_layout("profile") {
        Some([bx, by, bw, bh]) => {
            let left = bx.clamp(EDGE, (w - card_w - EDGE).max(EDGE));
            let top = (by + bh + 8.0).clamp(EDGE, (h - card_h - EDGE).max(EDGE));
            Flow { from: [bx, by, bw, bh], to: [left, top, card_w, card_h] }
        }
        None => place_w(cx, &PopupAnchor::Key("profile".into()), card_w, card_h, w, h),
    };
    flow_menu("menu", menu_level(s), s.menu.t, s.menu_open, s.menu_open, h, s.sheet_drag.t, &flow, list, |s| s.menu_open = false)
}
