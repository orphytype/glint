use rune::{Color, Cursor, Drag, El, MotionBlur, MotionIntent, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use crate::app::{DownloadActivity, State, Toast, ToastAction, ToastKind, ToastSnapshot};
use crate::fx::{self, Glass};
use crate::i18n::Lang;
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, BAR_GAP, BAR_H, GlowPress as _, Hover as _, label};

enum Content {
    Toast(Box<Toast>),
    Downloads(DownloadActivity),
}

fn active_download(s: &State) -> Option<DownloadActivity> {
    s.download_activity.filter(|a| a.active > 0 || s.now - a.changed_at <= 3.8)
}

fn active_mobile_content(s: &State) -> Option<Content> {
    if let Some(t) = s.toasts.iter().rev().find(|t| !t.closing) {
        return Some(Content::Toast(Box::new(t.clone())));
    }
    if let Some(a) = active_download(s) {
        return Some(Content::Downloads(a));
    }
    if s.island_pop.t > 0.002
        && let Some(last) = &s.island_last
    {
        return Some(Content::Toast(Box::new(last.clone())));
    }
    None
}

fn kind_style(kind: ToastKind, light: bool) -> (Color, Color) {
    match kind {
        ToastKind::Error => {
            let tint = th::rgb(0xff6b72);
            (tint, th::fade(tint, 0.16))
        }
        ToastKind::Dislike => {
            let tint = th::rgb(0xff9f5a);
            (tint, th::fade(tint, 0.16))
        }
        ToastKind::Success => {
            let tint = th::rgb(0x4be38a);
            (tint, th::fade(tint, 0.16))
        }
        ToastKind::Loading => {
            let tint = if light { th::text2() } else { th::rgba(0xffffff, 0.88) };
            let bg = if light { th::rgba(0x000000, 0.06) } else { th::rgba(0xffffff, 0.09) };
            (tint, bg)
        }
        ToastKind::Info => {
            let tint = if light { th::text2() } else { th::rgba(0xffffff, 0.84) };
            let bg = if light { th::rgba(0x000000, 0.06) } else { th::rgba(0xffffff, 0.08) };
            (tint, bg)
        }
    }
}

fn kind_icon_el(kind: ToastKind, size: f32, color: Color) -> El {
    match kind {
        ToastKind::Loading => kit::spin(icon(&icons::SPINNER, size).color(color)),
        ToastKind::Error => icon(&icons::ALERT, size).color(color),
        ToastKind::Dislike => icon(&icons::DISLIKE, size).color(color),
        ToastKind::Success => icon(&icons::CHECK, size).color(color),
        ToastKind::Info => icon(&icons::INFO, size).color(color),
    }
}

fn text_color_for(error: bool, light: bool) -> Color {
    if error { if light { th::rgb(0xc62828) } else { th::rgb(0xffb4b8) } } else { th::text() }
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t }
}

fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// Morphing circular icon badge: color-blends the backdrop circle and cross-glides the
/// outgoing and incoming glyphs with subtle optical blur + GPU directional motion blur.
fn morph_badge(pfx: &str, t: &Toast, badge_sz: f32, glyph_sz: f32, light: bool, with_bg: bool) -> El {
    let (next_tint, next_bg) = kind_style(t.kind, light);
    let m = t.morph_t.clamp(0.0, 1.0);
    let morphing = t.prev.is_some() && m < 0.996;
    if !morphing {
        let g = kind_icon_el(t.kind, glyph_sz, next_tint);
        if with_bg {
            return row().key(format!("{pfx}-badge")).w(badge_sz).h(badge_sz).radius(badge_sz * 0.5).center().fill(next_bg).child(g);
        }
        return row().key(format!("{pfx}-badge")).w(badge_sz).h(badge_sz).center().child(g);
    }

    let prev_kind = t.prev.as_ref().map_or(t.kind, |p| p.kind);
    let (prev_tint, prev_bg) = kind_style(prev_kind, light);
    let bg_t = ease_out_cubic(m);
    let pulse = (m * std::f32::consts::PI).sin().clamp(0.0, 1.0);
    let badge_scale = 1.0 + 0.055 * pulse;

    let out_p = (m / 0.48).clamp(0.0, 1.0);
    let out_e = out_p * out_p;
    let out_alpha = (1.0 - out_p).powf(1.35);

    let in_p = ((m - 0.14) / 0.86).clamp(0.0, 1.0);
    let in_e = ease_out_cubic(in_p);
    let in_alpha = ((m - 0.12) / 0.50).clamp(0.0, 1.0);
    let in_rem = 1.0 - in_e;

    let mut host = el()
        .key(format!("{pfx}-badge"))
        .w(badge_sz)
        .h(badge_sz)
        .radius(badge_sz * 0.5)
        .clip_rounded(badge_sz * 0.5)
        .scale(badge_scale)
        .motion_intent(MotionIntent::COMPOSITE)
        .transition(Transition::none());
    if with_bg {
        host = host.fill(lerp_color(prev_bg, next_bg, bg_t));
    }

    if out_alpha > 0.01 {
        let out_mb = MotionBlur::shutter(0.0, -6.5 * out_p).with_smooth_shutter(true).with_max_radius(8.0);
        let out_layer = row()
            .key(format!("{pfx}-bo-{}", t.morph_gen))
            .absolute(0.0, 0.0)
            .w(badge_sz)
            .h(badge_sz)
            .center()
            .offset(0.0, -7.5 * out_e)
            .scale(1.0 - 0.30 * out_e)
            .opacity(out_alpha)
            .blur(2.4 * out_p)
            .motion_blur(out_mb)
            .transition(Transition::none())
            .child(kind_icon_el(prev_kind, glyph_sz, prev_tint));
        host = host.child(out_layer);
    }

    if in_alpha > 0.01 {
        let in_mb = MotionBlur::affine(0.0, -7.0 * in_rem, 0.0, 0.10 * in_rem).with_smooth_shutter(true).with_max_radius(9.0);
        let in_layer = row()
            .key(format!("{pfx}-bi-{}", t.morph_gen))
            .absolute(0.0, 0.0)
            .w(badge_sz)
            .h(badge_sz)
            .center()
            .offset(0.0, 7.5 * in_rem)
            .scale(0.66 + 0.34 * in_e)
            .opacity(in_alpha)
            .blur(2.6 * in_rem)
            .motion_blur(in_mb)
            .transition(Transition::none())
            .child(kind_icon_el(t.kind, glyph_sz, next_tint));
        host = host.child(in_layer);
    }

    host
}

fn action_pill_visual(lbl: &str, h: f32, px: f32, light: bool) -> El {
    let pill_fill = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.14) };
    row().h(h).px(px).radius(h * 0.5).center().fill(pill_fill).child(label(lbl, TextStyle::new(12.0, 600.0).family(th::SANS).lh(14.0), th::text()))
}

#[derive(Clone, Copy)]
struct MorphLayout {
    max_w: f32,
    text_lh: f32,
    gap: f32,
    act_h: f32,
    act_px: f32,
}

fn morph_prev_content(pfx: &str, mgen: u32, prev: &ToastSnapshot, lang: Lang, light: bool, ly: MorphLayout, m: f32) -> Option<El> {
    let out_p = (m / 0.46).clamp(0.0, 1.0);
    let out_alpha = (1.0 - out_p).powf(1.35);
    if out_alpha <= 0.01 {
        return None;
    }
    let out_e = out_p * out_p;
    let txt_col = text_color_for(prev.error, light);
    let mut prev_row = row()
        .key(format!("{pfx}-out-{mgen}"))
        .absolute(0.0, 0.0)
        .w(ly.max_w)
        .h_full()
        .items_center()
        .gap(ly.gap)
        .offset(0.0, -9.5 * out_e)
        .scale(1.0 - 0.035 * out_e)
        .opacity(out_alpha)
        .blur(3.0 * out_p)
        .motion_blur(MotionBlur::shutter(0.0, -8.5 * out_p).with_smooth_shutter(true).with_max_radius(11.0))
        .transition(Transition::none())
        .child(label(prev.text.clone(), TextStyle::new(13.0, 500.0).family(th::SANS).lh(ly.text_lh), txt_col).wrap().max_lines(4).min_w(0.0).max_w(ly.max_w));
    if let Some(act_lbl) = prev.action_label {
        prev_row = prev_row.child(action_pill_visual(act_lbl.get(lang), ly.act_h, ly.act_px, light));
    }
    Some(prev_row)
}

fn morph_in_layer(pfx: &str, mgen: u32, m: f32, gap: f32, body: El, action_btn: Option<El>) -> El {
    let in_p = ((m - 0.14) / 0.86).clamp(0.0, 1.0);
    let in_e = ease_out_cubic(in_p);
    let in_rem = 1.0 - in_e;
    let in_alpha = ((m - 0.12) / 0.52).clamp(0.0, 1.0);
    let mut layer = row()
        .key(format!("{pfx}-in-{mgen}"))
        .items_center()
        .gap(gap)
        .offset(0.0, 10.0 * in_rem)
        .scale(0.965 + 0.035 * in_e)
        .opacity(in_alpha)
        .blur(3.2 * in_rem)
        .motion_blur(MotionBlur::affine(0.0, -9.5 * in_rem, 0.0, 0.055 * in_rem).with_smooth_shutter(true).with_max_radius(12.0))
        .transition(Transition::none())
        .child(body);
    if let Some(btn) = action_btn {
        layer = layer.child(btn);
    }
    layer
}

fn morph_rim_sweep(key: String, kind: ToastKind, r: f32, m: f32, light: bool) -> Option<El> {
    let pulse = (m * std::f32::consts::PI).sin().clamp(0.0, 1.0);
    if pulse <= 0.015 {
        return None;
    }
    let (tint, _) = kind_style(kind, light);
    let glow = if matches!(kind, ToastKind::Info | ToastKind::Loading) {
        if light { th::rgba(0x000000, 0.04 * pulse) } else { th::rgba(0xffffff, 0.08 * pulse) }
    } else {
        th::fade(tint, 0.15 * pulse)
    };
    let border_col = if matches!(kind, ToastKind::Info | ToastKind::Loading) {
        if light { th::rgba(0x000000, 0.10 * pulse) } else { th::rgba(0xffffff, 0.20 * pulse) }
    } else {
        th::fade(tint, 0.30 * pulse)
    };
    Some(
        el().key(key)
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(r)
            .continuous_corners()
            .linear_gradient(0.0, [(0.0, glow), (0.58, th::fade(glow, glow.a * 0.22)), (1.0, Color::TRANSPARENT)])
            .border(0.75, border_col)
            .transition(Transition::none())
            .motion(rune::Spring::NONE),
    )
}

fn downloads_copy(a: DownloadActivity, lang: Lang) -> (String, Color, Option<f32>) {
    let total = a.total.max(1);
    let done = (a.done + a.failed).min(total);
    let frac = (done as f32 / total as f32).clamp(0.0, 1.0);
    if a.active > 0 {
        let text = match lang {
            Lang::Ru => format!("Загрузка {done}/{total}"),
            Lang::En => format!("Downloading {done}/{total}"),
        };
        (text, th::rgb(0x64b5ff), Some(frac))
    } else if a.failed > 0 && a.done == 0 {
        let text = match lang {
            Lang::Ru => format!("Ошибка загрузки ({})", a.failed),
            Lang::En => format!("Download failed ({})", a.failed),
        };
        (text, th::rgb(0xff6b72), None)
    } else {
        let text = match lang {
            Lang::Ru => format!("Скачано: {}", a.done),
            Lang::En => format!("Downloaded {}", a.done),
        };
        (text, th::rgb(0x4be38a), None)
    }
}

fn shake_offset(s: &State, shake_at: f64) -> f32 {
    if s.settings.reduce_motion || s.headless || shake_at < 0.0 {
        return 0.0;
    }
    let dt = (s.now - shake_at) as f32;
    if !(0.0..0.50).contains(&dt) {
        return 0.0;
    }
    (dt * 38.0).sin() * (-dt * 7.2).exp() * 7.5
}

pub(super) fn island(s: &State, win_w: f32, win_h: f32) -> El {
    if kit::is_mobile() {
        let Some(content) = active_mobile_content(s) else {
            return el().key("notif-host").absolute(0.0, 0.0).size(0.0, 0.0);
        };
        let p = s.island_pop.t;
        let alpha = p.clamp(0.0, 1.0);
        if alpha <= 0.002 {
            return el().key("notif-host").absolute(0.0, 0.0).size(0.0, 0.0);
        }
        mobile_island(s, win_w, p, alpha, content)
    } else {
        desktop_toasts(s, win_w, win_h)
    }
}

fn mobile_island(s: &State, win_w: f32, p: f32, alpha: f32, content: Content) -> El {
    let lang = s.lang;
    let light = th::light();
    let top_y = kit::safe_top() + (kit::MOBILE_TOP_H - 38.0) * 0.5;
    let drag_y = s.toast_drag_y.t;
    let drag_fade = (1.0 - (-drag_y / 46.0).clamp(0.0, 1.0)).clamp(0.15, 1.0);
    let final_alpha = (alpha * drag_fade).clamp(0.0, 1.0);
    let enter_y = -28.0 * (1.0 - p);
    let scale = (0.76 + 0.24 * p).clamp(0.72, 1.05);
    let max_w = (win_w - 116.0).clamp(180.0, 320.0);
    let r = 19.0;

    let mut shake_x = 0.0f32;
    let mut sweep_layer: Option<El> = None;
    let morph_spring = rune::Spring::new(0.32, 0.14);
    let mut inner = row().key("notif-m-row").items_center().gap(8.0).px(14.0).py(8.0).max_w(max_w).animated_changes().motion(morph_spring);
    let is_open_updates = matches!(&content, Content::Toast(t) if matches!(t.action, Some(ToastAction::OpenUpdates)));
    match content {
        Content::Toast(t) => {
            shake_x = shake_offset(s, t.shake_at);
            let m = t.morph_t.clamp(0.0, 1.0);
            let morphing = t.prev.is_some() && m < 0.996;
            if morphing {
                sweep_layer = morph_rim_sweep("notif-m-sweep".into(), t.kind, r, m, light);
            }
            let badge = morph_badge("notif-m", &t, 18.0, 14.0, light, false);
            let txt_col = text_color_for(t.error, light);
            let text_max_w = if t.action.is_some() { max_w - 134.0 } else { max_w - 52.0 };
            let text_el = label(t.text.clone(), TextStyle::new(13.0, 500.0).family(th::SANS).lh(17.0), txt_col).wrap().max_lines(4).min_w(0.0).max_w(text_max_w);
            let act_btn = t.action.as_ref().map(|act| {
                let lbl = act.label().get(lang);
                let pill_fill = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.16) };
                let pill_hov = if light { th::rgba(0x000000, 0.14) } else { th::rgba(0xffffff, 0.24) };
                row()
                    .key("notif-m-act")
                    .role("button")
                    .label(lbl)
                    .h(26.0)
                    .px(11.0)
                    .radius(13.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .fill(pill_fill)
                    .hov(pill_hov)
                    .glow_press(13.0)
                    .on_press(|s: &mut State| s.run_toast_action())
                    .child(label(lbl, TextStyle::new(12.0, 600.0).family(th::SANS).lh(14.0), th::text()))
            });

            inner = inner.child(badge);
            if morphing && let Some(prev) = &t.prev {
                let ly = MorphLayout { max_w: if prev.action_label.is_some() { max_w - 134.0 } else { max_w - 52.0 }, text_lh: 17.0, gap: 8.0, act_h: 26.0, act_px: 11.0 };
                let mut slot = el().key("notif-m-slot").min_w(0.0).motion_intent(MotionIntent::COMPOSITE).child(morph_in_layer("notif-m", t.morph_gen, m, 8.0, text_el, act_btn));
                if let Some(prev_el) = morph_prev_content("notif-m", t.morph_gen, prev, lang, light, ly, m) {
                    slot = slot.child(prev_el);
                }
                inner = inner.child(slot);
            } else {
                inner = inner.child(text_el).children(act_btn);
            }
        }
        Content::Downloads(a) => {
            let (text, tint, frac) = downloads_copy(a, lang);
            let badge = if let Some(f) = frac {
                el().w(16.0).h(16.0).child(kit::progress_ring("notif-m-ring", 16.0, f, true))
            } else {
                icon(if a.failed > 0 && a.done == 0 { &icons::ALERT } else { &icons::CHECK }, 14.0).color(tint)
            };
            inner = inner.child(badge).child(label(text, TextStyle::new(13.0, 500.0).family(th::SANS).lh(16.0), th::text()).truncate().min_w(0.0));
        }
    }

    let mut pill = el()
        .key("notif-m-pill")
        .transition(Transition::none())
        .min_h(38.0)
        .radius(r)
        .continuous_corners()
        .clip_rounded(r)
        .shadow(10.0, 26.0, th::rgba(0x000000, if light { 0.16 * final_alpha } else { 0.44 * final_alpha }))
        .offset(shake_x, enter_y + drag_y)
        .animated_changes()
        .motion(morph_spring)
        .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
            Phase::Down => {
                s.toast_dragging = true;
                d.data = s.toast_drag_y.t;
                s.toast_drag_y.v = 0.0;
            }
            Phase::Move => {
                let raw = d.data + d.dy;
                s.toast_drag_y.t = if raw > 0.0 { raw * 0.22 } else { raw.clamp(-72.0, 0.0) };
            }
            Phase::Up => {
                let moved = (s.toast_drag_y.t - d.data).abs();
                s.toast_dragging = false;
                if s.toast_drag_y.t < -18.0 {
                    s.dismiss_toast();
                } else if is_open_updates && moved < 6.0 {
                    s.run_toast_action();
                }
            }
        })
        .child(glass_capsule_bg("notif-m-bg".into(), r, final_alpha, light));
    if let Some(sweep) = sweep_layer {
        pill = pill.child(sweep);
    }
    let _ = scale;
    pill = pill.child(if final_alpha < 0.999 { inner.opacity(final_alpha) } else { inner });

    row().key("notif-host").pin(Some(0.0), Some(top_y), Some(0.0), None).justify_center().transition(Transition::none()).child(pill)
}

fn glass_capsule_bg(key: String, r: f32, alpha: f32, light: bool) -> El {
    if fx::glass_enabled() {
        kit::glass_alpha(Glass::Menu, r, alpha)
    } else {
        el().key(key)
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(r)
            .continuous_corners()
            .fill(if light { th::rgba(0xffffff, 0.94) } else { th::rgba(0x16161b, 0.94) })
            .border(1.0, if light { th::rgba(0x000000, 0.10) } else { th::rgba(0xffffff, 0.12) })
            .transition(Transition::none())
            .motion(rune::Spring::NONE)
    }
}

fn desktop_toasts(s: &State, win_w: f32, _win_h: f32) -> El {
    let dl = active_download(s);
    if s.toasts.is_empty() && dl.is_none() {
        return el().key("notif-host").absolute(0.0, 0.0).size(0.0, 0.0);
    }

    let lang = s.lang;
    let light = th::light();
    let np_open = s.np_open && s.current().is_some();
    let stage_home = s.page == crate::app::Page::Home && !np_open && !s.settings_open && s.session != crate::app::Session::LoggedOut;
    let focus_dock = np_open && s.settings.player_layout == crate::store::PlayerLayout::Focus;
    let bar_shown = kit::bar_on() && !np_open && !stage_home;
    let (right, bottom, max_w) = if focus_dock {
        let (bar_right, bar_top, bar_w) = crate::ui::now_playing::focus_bar_rect(win_w);
        (bar_right, bar_top + 12.0, (bar_w - 24.0).clamp(240.0, 420.0))
    } else if bar_shown {
        let (bar_left, bar_w) = crate::ui::dock::bar_span(win_w);
        ((win_w - bar_left - bar_w).max(BAR_GAP), BAR_H + BAR_GAP + 12.0, (bar_w - 24.0).clamp(240.0, 420.0))
    } else {
        let bot = if stage_home { 66.0 } else { 20.0 };
        (20.0, bot, (win_w - 40.0).clamp(240.0, 420.0))
    };
    let r = 18.0;
    let morph_spring = rune::Spring::new(0.32, 0.14);

    let mut stack = col().key("notif-d-stack").gap(8.0).items_end().transition(Transition::none()).animated_changes().motion(morph_spring);

    if let Some(a) = dl {
        let p = s.island_pop.t;
        let alpha = p.clamp(0.0, 1.0);
        if alpha > 0.002 {
            let (text, tint, frac) = downloads_copy(a, lang);
            let badge = if let Some(f) = frac {
                row().w(26.0).h(26.0).center().child(el().w(20.0).h(20.0).child(kit::progress_ring("notif-d-ring", 20.0, f, true)))
            } else {
                row()
                    .w(26.0)
                    .h(26.0)
                    .radius(13.0)
                    .center()
                    .fill(th::fade(tint, 0.16))
                    .child(icon(if a.failed > 0 && a.done == 0 { &icons::ALERT } else { &icons::CHECK }, 13.5).color(tint))
            };
            let body = row()
                .items_center()
                .gap(10.0)
                .px(13.0)
                .py(10.0)
                .max_w(max_w)
                .child(badge)
                .child(label(text, TextStyle::new(13.0, 500.0).family(th::SANS).lh(17.0), th::text()).truncate().min_w(0.0));
            let slide_y = (1.0 - p) * 14.0;
            let card = el()
                .key("notif-d-dl")
                .transition(Transition::none())
                .min_h(44.0)
                .radius(r)
                .continuous_corners()
                .clip_rounded(r)
                .shadow(10.0, 28.0, th::rgba(0x000000, if light { 0.16 * alpha } else { 0.42 * alpha }))
                .offset(0.0, slide_y)
                .animated_changes()
                .motion(morph_spring)
                .child(glass_capsule_bg("notif-d-dl-bg".into(), r, alpha, light))
                .child(if alpha < 0.999 { body.opacity(alpha) } else { body });
            stack = stack.child(card);
        }
    }

    for t in &s.toasts {
        let p = t.pop_t;
        let alpha = p.clamp(0.0, 1.0);
        if alpha <= 0.002 {
            continue;
        }
        let id = t.id;
        let pfx = format!("notif-d-{id}");
        let shake_x = shake_offset(s, t.shake_at);
        let slide_y = (1.0 - p) * 16.0;
        let m = t.morph_t.clamp(0.0, 1.0);
        let morphing = t.prev.is_some() && m < 0.996;

        let badge = morph_badge(&pfx, t, 26.0, 13.5, light, true);
        let txt_col = text_color_for(t.error, light);
        let text_max_w = if t.action.is_some() { max_w - 156.0 } else { max_w - 64.0 };
        let text_el = label(t.text.clone(), TextStyle::new(13.0, 500.0).family(th::SANS).lh(17.5), txt_col).wrap().max_lines(4).min_w(0.0).max_w(text_max_w);
        let act_btn = t.action.as_ref().map(|act| {
            let lbl = act.label().get(lang);
            let pill_fill = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.14) };
            let pill_hov = if light { th::rgba(0x000000, 0.14) } else { th::rgba(0xffffff, 0.22) };
            row()
                .key(format!("notif-d-act-{id}"))
                .role("button")
                .label(lbl)
                .h(28.0)
                .px(12.0)
                .radius(14.0)
                .center()
                .cursor(Cursor::Pointer)
                .fill(pill_fill)
                .hov(pill_hov)
                .glow_press(14.0)
                .on_press(move |s: &mut State| s.run_toast_action_by_id(id))
                .child(label(lbl, TextStyle::new(12.0, 600.0).family(th::SANS).lh(14.0), th::text()))
        });

        let mut r_row = row().items_center().gap(10.0).px(13.0).py(10.0).max_w(max_w).child(badge);
        if morphing && let Some(prev) = &t.prev {
            let ly = MorphLayout { max_w: if prev.action_label.is_some() { max_w - 156.0 } else { max_w - 64.0 }, text_lh: 17.5, gap: 10.0, act_h: 28.0, act_px: 12.0 };
            let mut slot = el().key(format!("{pfx}-slot")).min_w(0.0).motion_intent(MotionIntent::COMPOSITE).child(morph_in_layer(&pfx, t.morph_gen, m, 10.0, text_el, act_btn));
            if let Some(prev_el) = morph_prev_content(&pfx, t.morph_gen, prev, lang, light, ly, m) {
                slot = slot.child(prev_el);
            }
            r_row = r_row.child(slot);
        } else {
            r_row = r_row.child(text_el).children(act_btn);
            if !s.settings.reduce_motion && t.pop_v.abs() > 0.25 {
                let pop_mb = MotionBlur::velocity(0.0, -t.pop_v * 16.0).with_shutter_angle(150.0).with_smooth_shutter(true).with_max_radius(10.0);
                r_row = r_row.motion_blur(pop_mb);
            }
        }

        let is_open_updates = matches!(t.action, Some(ToastAction::OpenUpdates));
        let mut card = el()
            .key(format!("notif-d-{id}"))
            .transition(Transition::none())
            .min_h(44.0)
            .radius(r)
            .continuous_corners()
            .clip_rounded(r)
            .shadow(10.0, 28.0, th::rgba(0x000000, if light { 0.16 * alpha } else { 0.42 * alpha }))
            .offset(shake_x, slide_y)
            .cursor(Cursor::Pointer)
            .animated_changes()
            .motion(morph_spring)
            .on_hover_change(|s: &mut State, on: bool, _tx: &mut Tx| {
                s.toast_hover = on;
            })
            .on_press(move |s: &mut State| {
                if is_open_updates {
                    s.run_toast_action_by_id(id);
                } else {
                    s.dismiss_toast_by_id(id);
                }
            })
            .child(glass_capsule_bg(format!("notif-d-bg-{id}"), r, alpha, light));
        if morphing && let Some(sweep) = morph_rim_sweep(format!("notif-d-sweep-{id}"), t.kind, r, m, light) {
            card = card.child(sweep);
        }
        card = card.child(if alpha < 0.999 { r_row.opacity(alpha) } else { r_row });

        stack = stack.child(card);
    }

    row().key("notif-host").pin(None, None, Some(right), Some(bottom)).transition(Transition::none()).child(stack)
}
