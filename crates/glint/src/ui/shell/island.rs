//! Floating status island pill (downloads, offline, buffering, and toast messages).

use rune::{Cursor, El, TextStyle, Transition, el, icon, row};

use crate::app::{LibTab, Page, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, TITLE_H, label};

struct IslandSay {
    glyph: El,
    tint: rune::Color,
    text: String,
    toast: Option<u64>,
    is_download: bool,
}

fn island_say(s: &State) -> Option<IslandSay> {
    let ok = th::rgb(0x3dd27f);
    let bad = th::rgb(0xff6b5e);
    let neutral = th::rgba(0xffffff, 0.14);
    if let Some(t) = s.toasts.last() {
        let (glyph, tint) = if t.error { (icon(&icons::ALERT, 13.5).color(bad), bad.alpha(0.18)) } else { (icon(&icons::CHECK, 13.5).color(ok), ok.alpha(0.18)) };
        return Some(IslandSay { glyph, tint, text: t.text.clone(), toast: Some(t.id), is_download: false });
    }
    if !(s.page == Page::Downloads && !s.np_open)
        && let Some(activity) = s.download_activity
        && (activity.active > 0 || s.now - activity.changed_at <= 3.8)
    {
        let lang = s.lang;
        return Some(if activity.active > 0 {
            IslandSay {
                glyph: kit::spin(icon(&icons::SPINNER, 13.5).color(th::rgb(0xffffff))),
                tint: neutral,
                text: format!("{}: {}", S::DownloadInProgress.get(lang), activity.active),
                toast: None,
                is_download: true,
            }
        } else if activity.failed > 0 {
            IslandSay {
                glyph: icon(&icons::ALERT, 13.5).color(bad),
                tint: bad.alpha(0.18),
                text: format!("{}: {}", S::DownloadFailed.get(lang), activity.failed),
                toast: None,
                is_download: true,
            }
        } else {
            IslandSay {
                glyph: icon(&icons::DOWNLOAD, 13.5).color(ok),
                tint: ok.alpha(0.18),
                text: format!("{}: {}", S::DownloadDone.get(lang), activity.done),
                toast: None,
                is_download: true,
            }
        });
    }
    // Keep the last toast visible while the Dynamic Island smoothly morphs back into the droplet.
    if s.island_pop.t > 0.002
        && let Some((text, is_err)) = &s.island_last
    {
        let (glyph, tint) = if *is_err { (icon(&icons::ALERT, 13.5).color(bad), bad.alpha(0.18)) } else { (icon(&icons::CHECK, 13.5).color(ok), ok.alpha(0.18)) };
        return Some(IslandSay { glyph, tint, text: text.clone(), toast: None, is_download: false });
    }
    None
}

/// Apple Dynamic Island-style top notification: morphs fluidly with spring physics from a tiny
/// pure-black droplet at the camera cutout into a compact, unobtrusive black capsule.
pub(super) fn island(s: &State, w: f32) -> El {
    let p = s.island_pop.t;
    let Some(say) = island_say(s) else { return el().key("island-none") };
    if p <= 0.002 {
        return el().key("island-none");
    }
    let mobile = kit::is_mobile();
    let morph = p.clamp(0.0, 1.06);
    let fade = (p * 5.0).clamp(0.0, 1.0);
    let content_a = ((p - 0.32) / 0.46).clamp(0.0, 1.0);
    let content_scale = 0.90 + 0.10 * content_a;

    let style = if mobile { TextStyle::new(13.0, 580.0).family(th::SANS).lh(17.0) } else { th::BODY_M };
    let badge_sz = if mobile { 22.0 } else { 20.0 };
    let pad_l = if mobile { 9.0 } else { 10.0 };
    let pad_r = 14.0;
    let gap = 8.0;
    let max_pill_w = if mobile { (w - 64.0).clamp(180.0, 312.0) } else { (w * 0.48).clamp(200.0, 420.0) };
    let max_text_w = (max_pill_w - pad_l - badge_sz - gap - pad_r).max(100.0);
    let raw_tw = rune::text::measure(&say.text, &[], style, None).0.ceil();
    let wraps = mobile && raw_tw > max_text_w;
    let target_w = if wraps { max_pill_w } else { (pad_l + badge_sz + gap + raw_tw + pad_r).clamp(if mobile { 146.0 } else { 138.0 }, max_pill_w) };
    let target_h = if wraps {
        46.0
    } else if mobile {
        38.0
    } else {
        34.0
    };

    // Droplet origin right at the top camera cutout / center notch.
    let drop_w = if mobile { 30.0 } else { 28.0 };
    let drop_h = if mobile { 20.0 } else { 18.0 };
    let cur_w = (drop_w + (target_w - drop_w) * morph).clamp(drop_w, w - 16.0).round();
    let cur_h = (drop_h + (target_h - drop_h) * morph).clamp(drop_h, 54.0).round();
    let cur_r = (cur_h * 0.5).min(20.0);

    let top_y = if mobile {
        let y_start = (kit::safe_top() * 0.25).clamp(4.0, 10.0);
        let top_search_active = mobile && s.page == Page::Library && s.library.tab == LibTab::Tracks && s.library.search_open;
        let y_end = if top_search_active { (kit::safe_top() + kit::MOBILE_TOP_H + 8.0).round() } else { (kit::safe_top() + (kit::MOBILE_TOP_H - cur_h) * 0.5).round() };
        (y_start + (y_end - y_start) * p.clamp(0.0, 1.04)).round()
    } else {
        let y_start = (kit::safe_top() + 4.0).round();
        let y_end = (kit::safe_top() + (TITLE_H - cur_h) * 0.5).round();
        (y_start + (y_end - y_start) * p.clamp(0.0, 1.04)).round()
    };

    let badge = el().w(badge_sz).h(badge_sz).radius(badge_sz * 0.5).fill(say.tint).center().child(say.glyph);

    let text_el =
        if wraps { label(say.text, style, th::rgb(0xf5f5f7)).wrap().max_lines(2).w(max_text_w) } else { label(say.text, style, th::rgb(0xf5f5f7)).truncate().max_w(max_text_w) };

    let inner = row()
        .key("island-content")
        .w(target_w)
        .h(cur_h)
        .pl(pad_l)
        .pr(pad_r)
        .gap(gap)
        .items_center()
        .justify_center()
        .scale(content_scale)
        .opacity(content_a)
        .transition(Transition::none())
        .child(badge)
        .child(text_el);

    let mut pill = el()
        .key("island-pill")
        .role("status")
        .w(cur_w)
        .h(cur_h)
        .radius(cur_r)
        .clip_rounded(cur_r)
        .fill(th::rgba(0x000000, 0.96 * fade))
        .border(1.0, th::rgba(0xffffff, 0.13 * fade))
        .shadow(0.0, 14.0, th::rgba(0x000000, 0.65 * fade))
        .no_window_drag()
        .transition(Transition::none())
        .child(row().absolute(0.0, 0.0).w(cur_w).h(cur_h).center().child(inner));

    if let Some(id) = say.toast {
        pill = pill.cursor(Cursor::Pointer).glow_press(cur_r).on_press(move |s: &mut State| s.toasts.retain(|t| t.id != id));
    } else if say.is_download {
        pill = pill.cursor(Cursor::Pointer).glow_press(cur_r).on_press(|s: &mut State| {
            s.set_np(false);
            s.open_downloads_manager();
        });
    }

    row().key("island").absolute(0.0, top_y).w_full().h(cur_h).justify_center().transition(Transition::none()).child(pill)
}
