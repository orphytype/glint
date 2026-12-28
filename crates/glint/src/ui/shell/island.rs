use rune::{Color, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use crate::app::{DownloadActivity, State, Toast, ToastAction, ToastKind};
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

fn kind_glyph(kind: ToastKind) -> (&'static rune::Icon, Color) {
    match kind {
        ToastKind::Error => (&icons::ALERT, th::rgb(0xff6b72)),
        ToastKind::Dislike => (&icons::DISLIKE, th::rgb(0xff9f5a)),
        ToastKind::Success => (&icons::CHECK, th::rgb(0x4be38a)),
        ToastKind::Info => (&icons::INFO, th::rgba(0xffffff, 0.86)),
    }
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
    let top_y = kit::safe_top().max(10.0) + 6.0;
    let drag_y = s.toast_drag_y.t;
    let drag_fade = (1.0 - (-drag_y / 46.0).clamp(0.0, 1.0)).clamp(0.15, 1.0);
    let final_alpha = (alpha * drag_fade).clamp(0.0, 1.0);
    let enter_y = -28.0 * (1.0 - p);
    let scale = (0.76 + 0.24 * p).clamp(0.72, 1.05);
    let max_w = (win_w - 24.0).clamp(200.0, 368.0);
    let r = 21.0;

    let mut shake_x = 0.0f32;
    let morph_spring = rune::Spring::new(0.30, 0.14);
    let mut inner = row().key("notif-m-row").items_center().gap(8.0).px(14.0).py(10.0).max_w(max_w).animated_changes().motion(morph_spring);
    let is_open_updates = matches!(&content, Content::Toast(t) if matches!(t.action, Some(ToastAction::OpenUpdates)));
    match content {
        Content::Toast(t) => {
            shake_x = shake_offset(s, t.shake_at);
            let (glyph, raw_tint) = kind_glyph(t.kind);
            let tint = if t.kind == ToastKind::Info { if light { th::text2() } else { th::rgba(0xffffff, 0.86) } } else { raw_tint };
            let txt_col = if t.error { if light { th::rgb(0xc62828) } else { th::rgb(0xffb4b8) } } else { th::text() };
            inner = inner.child(icon(glyph, 14.0).color(tint)).child(
                label(t.text, TextStyle::new(13.0, 500.0).family(th::SANS).lh(17.0), txt_col).wrap().max_lines(4).min_w(0.0).max_w(if t.action.is_some() {
                    max_w - 134.0
                } else {
                    max_w - 52.0
                }),
            );
            if let Some(act) = t.action {
                let lbl = act.label().get(lang);
                let pill_fill = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.16) };
                let pill_hov = if light { th::rgba(0x000000, 0.14) } else { th::rgba(0xffffff, 0.24) };
                let btn = row()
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
                    .child(label(lbl, TextStyle::new(12.0, 600.0).family(th::SANS).lh(14.0), th::text()));
                inner = inner.child(btn);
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

    let pill = el()
        .key("notif-m-pill")
        .min_h(40.0)
        .radius(r)
        .continuous_corners()
        .clip_rounded(r)
        .shadow(10.0, 26.0, th::rgba(0x000000, if light { 0.16 * final_alpha } else { 0.44 * final_alpha }))
        .offset(shake_x, enter_y + drag_y)
        .scale(scale)
        .opacity(final_alpha)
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
        .child(glass_capsule_bg("notif-m-bg".into(), r, final_alpha, light))
        .child(inner);

    row().key("notif-host").pin(Some(0.0), Some(top_y), Some(0.0), None).justify_center().child(pill)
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
    let morph_spring = rune::Spring::new(0.28, 0.14);

    let mut stack = col().key("notif-d-stack").gap(8.0).items_end().animated_changes().motion(morph_spring);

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
            let scale = (0.86 + 0.14 * p).clamp(0.82, 1.04);
            let card = el()
                .key("notif-d-dl")
                .min_h(44.0)
                .radius(r)
                .continuous_corners()
                .clip_rounded(r)
                .shadow(10.0, 28.0, th::rgba(0x000000, if light { 0.16 * alpha } else { 0.42 * alpha }))
                .offset(0.0, slide_y)
                .scale(scale)
                .opacity(alpha)
                .animated_changes()
                .motion(morph_spring)
                .child(glass_capsule_bg("notif-d-dl-bg".into(), r, alpha, light))
                .child(body);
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
        let shake_x = shake_offset(s, t.shake_at);
        let slide_y = (1.0 - p) * 16.0;
        let scale = (0.84 + 0.16 * p).clamp(0.80, 1.045);

        let (glyph, raw_tint) = kind_glyph(t.kind);
        let tint = if t.kind == ToastKind::Info { if light { th::text2() } else { th::rgba(0xffffff, 0.84) } } else { raw_tint };
        let txt_col = if t.error { if light { th::rgb(0xc62828) } else { th::rgb(0xffb4b8) } } else { th::text() };
        let icon_bg = if t.kind == ToastKind::Info { if light { th::rgba(0x000000, 0.06) } else { th::rgba(0xffffff, 0.08) } } else { th::fade(tint, 0.16) };
        let badge = row().w(26.0).h(26.0).radius(13.0).center().fill(icon_bg).child(icon(glyph, 13.5).color(tint));
        let mut r_row = row().items_center().gap(10.0).px(13.0).py(10.0).max_w(max_w).child(badge).child(
            label(t.text.clone(), TextStyle::new(13.0, 500.0).family(th::SANS).lh(17.5), txt_col).wrap().max_lines(4).min_w(0.0).max_w(if t.action.is_some() {
                max_w - 156.0
            } else {
                max_w - 64.0
            }),
        );
        if let Some(act) = &t.action {
            let lbl = act.label().get(lang);
            let pill_fill = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.14) };
            let pill_hov = if light { th::rgba(0x000000, 0.14) } else { th::rgba(0xffffff, 0.22) };
            let btn = row()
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
                .child(label(lbl, TextStyle::new(12.0, 600.0).family(th::SANS).lh(14.0), th::text()));
            r_row = r_row.child(btn);
        }

        let is_open_updates = matches!(t.action, Some(ToastAction::OpenUpdates));
        let card = el()
            .key(format!("notif-d-{id}"))
            .min_h(44.0)
            .radius(r)
            .continuous_corners()
            .clip_rounded(r)
            .shadow(10.0, 28.0, th::rgba(0x000000, if light { 0.16 * alpha } else { 0.42 * alpha }))
            .offset(shake_x, slide_y)
            .scale(scale)
            .opacity(alpha)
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
            .child(glass_capsule_bg(format!("notif-d-bg-{id}"), r, alpha, light))
            .child(r_row);

        stack = stack.child(card);
    }

    row().key("notif-host").pin(None, None, Some(right), Some(bottom)).child(stack)
}
