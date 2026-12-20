use rune::{Align, Color, Cursor, Cx, Drag, El, Phase, SurfaceFit, TextStyle, Transition, Tx, col, el, icon, row};

use super::icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use crate::app::{LightboxItem, Pop, State};
use crate::art::{COVER_CARD, COVER_FULL, COVER_LG};
use crate::fx;
use crate::i18n::S;
use crate::theme as th;

const BTN_SIZE: f32 = 38.0;
const NAV_SIZE: f32 = 42.0;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn rubber(x: f32, limit: f32) -> f32 {
    let sign = x.signum();
    let ax = x.abs();
    sign * (1.0 - 1.0 / (0.55 * ax / limit + 1.0)) * limit
}

fn project(v: f32) -> f32 {
    v / 1000.0 * 0.996 / (1.0 - 0.996)
}

fn glass_circle(key: &'static str, size: f32, ic: &'static rune::Icon, glyph: f32, name: &str, alpha: f32) -> El {
    let r = size * 0.5;
    let a = alpha.clamp(0.0, 1.0);
    let mut b = row()
        .key(key)
        .role("button")
        .label(name)
        .help(name)
        .w(size)
        .h(size)
        .radius(r)
        .center()
        .cursor(Cursor::Pointer)
        .no_window_drag()
        .hov(th::rgba(0xffffff, 0.14 * a))
        .glow_press(r)
        .transition(Transition::none())
        .motion(rune::Spring::NONE);
    if fx::glass_enabled() {
        b = b.child(kit::glass_alpha(fx::Glass::Chip, r, a));
    } else {
        b = b.fill(th::rgba(0x18181c, 0.72 * a)).border(1.0, th::rgba(0xffffff, 0.16 * a));
    }
    b.child(icon(ic, glyph).color(th::rgba(0xffffff, 0.94 * a)))
}

fn artwork(s: &State, item: &LightboxItem, radius: f32) -> El {
    let corners = [radius; 4];
    let tpl = Some(item.template.as_str());
    let key_full = State::cover_key_px(tpl, COVER_FULL);
    let full_ready = key_full.as_deref().is_some_and(|k| s.art.ready(k));
    if let Some(k) = key_full.as_deref()
        && !full_ready
    {
        let _ = s.art.pixels(k);
        s.art.watch(k);
    }
    let active_key = if full_ready {
        key_full
    } else {
        let key_lg = State::cover_key_px(tpl, COVER_LG);
        if key_lg.as_deref().is_some_and(|k| s.art.ready(k)) { key_lg } else { State::cover_key_px(tpl, COVER_CARD).or(key_full) }
    };
    let base = el().w_full().h_full().radius(radius).continuous_corners().fill(th::rgba(0x141418, 0.85)).transition(Transition::none());
    match active_key {
        Some(key) => {
            let px = s.art.pixels(&key);
            base.child(
                el().key(format!("lb-img-{key}"))
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .corners(corners)
                    .continuous_corners()
                    .pixels_fit(&px, SurfaceFit::Fill)
                    .transition(Transition::none()),
            )
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().border(1.0, th::rgba(0xffffff, 0.12)).transition(Transition::none()))
        }
        None => base,
    }
}

pub fn view(s: &State, cx: &Cx<State>, w: f32, h: f32) -> El {
    let Some(lb) = &s.lightbox else { return el() };
    let Some(item) = lb.items.get(lb.index) else { return el() };

    let lang = s.lang;
    let light = th::light();
    let mobile = kit::is_mobile() || w < 640.0;
    let safe_t = kit::safe_top();
    let safe_b = kit::safe_bottom();
    let count = lb.items.len();
    let idx = lb.index;
    let has_prev = idx > 0;
    let has_next = idx + 1 < count;

    if let Some(rect) = cx.window_layout(&item.source_key)
        && rect[2] > 1.0
        && rect[3] > 1.0
    {
        s.lightbox_origin.set(Some(rect));
    }
    let origin = s.lightbox_origin.get();

    let p = s.lightbox_pop.t;
    let a = p.clamp(0.0, 1.0);
    let dy = s.lightbox_drag_y.t;
    let dx = s.lightbox_drag_x.t;
    let pull = (dy.abs() / (h * 0.34).max(160.0)).clamp(0.0, 1.0);
    let scrim_a = smooth(a) * (1.0 - 0.78 * pull);
    let chrome_a = smooth((a - 0.22) / 0.78) * (1.0 - (pull * 1.4).clamp(0.0, 1.0));

    let pad_x = if mobile { 20.0 } else { 88.0 };
    let top_room = if mobile { safe_t + 64.0 } else { kit::TITLE_H.max(44.0) + 28.0 };
    let bot_room = if mobile { safe_b + 96.0 } else { 96.0 };
    let target_side = (w - pad_x * 2.0).min(h - top_room - bot_room).clamp(200.0, if mobile { 520.0 } else { 680.0 }).round();
    let target_x = ((w - target_side) * 0.5).round();
    let target_y = (top_room + ((h - top_room - bot_room - target_side).max(0.0) * 0.5)).round();
    let target_r = if mobile { 18.0 } else { 20.0 };

    let (base_x, base_y, base_w, base_h, base_r, img_opacity) = match origin {
        Some([ox, oy, ow, oh]) => {
            let fx = ox + (target_x - ox) * p;
            let fy = oy + (target_y - oy) * p;
            let fw = (ow + (target_side - ow) * p).max(1.0);
            let fh = (oh + (target_side - oh) * p).max(1.0);
            let fr = (item.source_radius + (target_r - item.source_radius) * p).clamp(0.0, fw.min(fh) * 0.5);
            let op = smooth((a / 0.14).min(1.0));
            (fx, fy, fw, fh, fr, op)
        }
        None => {
            let sc = 0.86 + 0.14 * p;
            let fw = (target_side * sc).max(1.0);
            let fh = fw;
            let fx = ((w - fw) * 0.5).round();
            let fy = (target_y + (target_side - fh) * 0.5).round();
            (fx, fy, fw, fh, target_r, smooth(a))
        }
    };

    let drag_k = if s.lightbox_open { 1.0 } else { smooth(a) };
    let drag_scale = 1.0 - 0.14 * pull * drag_k;
    let draw_w = (base_w * drag_scale).max(1.0);
    let draw_h = (base_h * drag_scale).max(1.0);
    let draw_x = base_x + (base_w - draw_w) * 0.5 + dx * drag_k;
    let draw_y = base_y + (base_h - draw_h) * 0.5 + dy * drag_k;
    let draw_r = (base_r * drag_scale).clamp(0.0, draw_w.min(draw_h) * 0.5);

    let shadow_a = if light { 0.34 } else { 0.62 } * scrim_a;
    let mut frame = el()
        .key("lightbox-frame")
        .absolute(draw_x, draw_y)
        .w(draw_w)
        .h(draw_h)
        .radius(draw_r)
        .continuous_corners()
        .shadow(0.0, 32.0, th::rgba(0x000000, shadow_a))
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .child(artwork(s, item, draw_r));

    if img_opacity < 0.999 {
        frame = frame.opacity(img_opacity);
    }

    if s.lightbox_open {
        let multi = count > 1;
        let step_w = (target_side * 0.45).max(140.0);
        frame = frame.cursor(Cursor::Grab).on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
            Phase::Down => {
                s.lightbox_dragging = true;
                s.lightbox_drag_axis = 0;
                s.lightbox_drag_y.v = 0.0;
                s.lightbox_drag_x.v = 0.0;
                d.data = 0.0;
            }
            Phase::Move => {
                if s.lightbox_drag_axis == 0 {
                    if multi && d.dx.abs() > 8.0 && d.dx.abs() > d.dy.abs() * 1.15 {
                        s.lightbox_drag_axis = 2;
                    } else if d.dy.abs() > 6.0 || (!multi && d.dx.abs() > 8.0) {
                        s.lightbox_drag_axis = 1;
                    }
                }
                match s.lightbox_drag_axis {
                    1 => {
                        s.lightbox_drag_y.t = d.dy;
                        s.lightbox_drag_x.t = d.dx * 0.22;
                    }
                    2 => {
                        let blocked = (d.dx < 0.0 && !has_next) || (d.dx > 0.0 && !has_prev);
                        s.lightbox_drag_x.t = if blocked { rubber(d.dx, 72.0) } else { d.dx.clamp(-step_w, step_w) };
                        s.lightbox_drag_y.t = 0.0;
                    }
                    _ => {}
                }
            }
            Phase::Up => {
                let [vx, vy] = d.velocity();
                let axis = s.lightbox_drag_axis;
                s.lightbox_dragging = false;
                s.lightbox_drag_axis = 0;
                if d.cancelled() {
                    return;
                }
                if axis == 1 {
                    let y = s.lightbox_drag_y.t;
                    let projected = y + project(vy);
                    if y.abs() > 96.0 || (projected.abs() > 150.0 && y.signum() == vy.signum()) {
                        s.close_lightbox();
                    } else {
                        s.lightbox_drag_y.v = vy.clamp(-2400.0, 2400.0);
                        s.lightbox_drag_x.v = (vx * 0.22).clamp(-1200.0, 1200.0);
                    }
                } else if axis == 2 && multi {
                    let x = s.lightbox_drag_x.t;
                    let go_next = has_next && (x < -54.0 || (vx < -340.0 && x < -16.0));
                    let go_prev = has_prev && (x > 54.0 || (vx > 340.0 && x > 16.0));
                    if go_next {
                        s.lightbox_step(1);
                        s.lightbox_drag_x = Pop { t: 48.0, v: vx.clamp(-1400.0, 0.0) * 0.35 };
                    } else if go_prev {
                        s.lightbox_step(-1);
                        s.lightbox_drag_x = Pop { t: -48.0, v: vx.clamp(0.0, 1400.0) * 0.35 };
                    } else {
                        s.lightbox_drag_x.v = vx.clamp(-1800.0, 1800.0);
                    }
                }
            }
        });
    }

    let scrim_col: Color = if light { th::rgba(0x0a0a0e, 0.78 * scrim_a) } else { th::rgba(0x040406, 0.88 * scrim_a) };
    let mut layer = el()
        .key("lightbox")
        .role("dialog")
        .label(item.title.as_str())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .transition(Transition::none())
        .instant_changes()
        .child(el().key("lightbox-dim").absolute(0.0, 0.0).w_full().h_full().fill(scrim_col).transition(Transition::none()));

    if s.lightbox_open {
        layer = layer
            .modal(true, |s: &mut State| s.close_lightbox())
            .child(el().key("lightbox-scrim").absolute(0.0, 0.0).w_full().h_full().cursor(Cursor::Pointer).on_press(|s: &mut State| s.close_lightbox()));
    }

    layer = layer.child(frame);

    if chrome_a > 0.01 {
        let close_y = if mobile { (safe_t + 12.0).round() } else { (safe_t + ((kit::TITLE_H - BTN_SIZE) * 0.5).max(12.0)).round() };
        let close_x = (w - BTN_SIZE - 16.0 - kit::chrome_trailing()).max(16.0).round();
        let close_btn = glass_circle("lightbox-close", BTN_SIZE, &icons::CLOSE, 17.0, S::Close.get(lang), chrome_a)
            .absolute(close_x, close_y)
            .offset(0.0, -(1.0 - chrome_a) * 8.0)
            .on_press(|s: &mut State| s.close_lightbox());
        layer = layer.child(close_btn);

        if count > 1 && !mobile {
            let nav_y = (target_y + (target_side - NAV_SIZE) * 0.5).round();
            if has_prev {
                let prev_x = (target_x - NAV_SIZE - 22.0).max(16.0).round();
                layer = layer.child(
                    glass_circle("lightbox-prev", NAV_SIZE, &icons::CHEVRON_LEFT, 19.0, S::Back.get(lang), chrome_a)
                        .absolute(prev_x, nav_y)
                        .offset(-(1.0 - chrome_a) * 10.0, 0.0)
                        .on_press(|s: &mut State| s.lightbox_step(-1)),
                );
            }
            if has_next {
                let next_x = (target_x + target_side + 22.0).min(w - NAV_SIZE - 16.0).round();
                layer = layer.child(
                    glass_circle("lightbox-next", NAV_SIZE, &icons::CHEVRON_RIGHT, 19.0, S::Forward.get(lang), chrome_a)
                        .absolute(next_x, nav_y)
                        .offset((1.0 - chrome_a) * 10.0, 0.0)
                        .on_press(|s: &mut State| s.lightbox_step(1)),
                );
            }
        }

        let cap_w = (target_side + 40.0).min(w - 32.0).max(180.0).round();
        let cap_x = ((w - cap_w) * 0.5).round();
        let cap_y = (target_y + target_side + 16.0).min(h - safe_b - 62.0).round();
        let title_style = TextStyle::new(if mobile { 15.5 } else { 16.0 }, 640.0).family(th::SANS).tracking(-0.2).lh(20.0);
        let sub_style = TextStyle::new(13.0, 500.0).family(th::SANS).lh(17.0);

        let mut caption = col()
            .key("lightbox-caption")
            .absolute(cap_x, cap_y)
            .w(cap_w)
            .items_center()
            .gap(3.0)
            .offset(0.0, (1.0 - chrome_a) * 10.0)
            .transition(Transition::none())
            .motion(rune::Spring::NONE);

        if !item.title.is_empty() {
            caption = caption.child(label(item.title.clone(), title_style, th::rgba(0xffffff, 0.94 * chrome_a)).truncate().max_w(cap_w).align(Align::Center));
        }
        if !item.subtitle.is_empty() {
            caption = caption.child(label(item.subtitle.clone(), sub_style, th::rgba(0xffffff, 0.64 * chrome_a)).truncate().max_w(cap_w).align(Align::Center));
        }
        if count > 1 {
            let counter_style = TextStyle::new(12.0, 600.0).family(th::SANS).lh(15.0);
            let mut nav_row = row().mt(6.0).gap(12.0).items_center().justify_center();
            if mobile {
                if has_prev {
                    nav_row =
                        nav_row.child(glass_circle("lightbox-m-prev", 32.0, &icons::CHEVRON_LEFT, 16.0, S::Back.get(lang), chrome_a).on_press(|s: &mut State| s.lightbox_step(-1)));
                } else {
                    nav_row = nav_row.child(el().w(32.0).h(32.0));
                }
            }
            let pill = row().h(24.0).px(10.0).radius(12.0).center().fill(th::rgba(0xffffff, 0.12 * chrome_a)).border(1.0, th::rgba(0xffffff, 0.14 * chrome_a)).child(label(
                format!("{} / {}", idx + 1, count),
                counter_style,
                th::rgba(0xffffff, 0.88 * chrome_a),
            ));
            nav_row = nav_row.child(pill);
            if mobile {
                if has_next {
                    nav_row = nav_row
                        .child(glass_circle("lightbox-m-next", 32.0, &icons::CHEVRON_RIGHT, 16.0, S::Forward.get(lang), chrome_a).on_press(|s: &mut State| s.lightbox_step(1)));
                } else {
                    nav_row = nav_row.child(el().w(32.0).h(32.0));
                }
            }
            caption = caption.child(nav_row);
        }
        layer = layer.child(caption);
    }

    layer
}
