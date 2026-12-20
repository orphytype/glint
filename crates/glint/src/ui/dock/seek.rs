//! Interactive seek bars (dock top-edge progress line and Now Playing scrubber) and time tooltip.

use crate::fx::{self, Slot as _};
use crate::ui::icons;
use crate::ui::kit::BAR_H;
use rune::{Cursor, Drag, El, Phase, TextStyle, Transition, Tx, el, icon, row};

use crate::app::State;
use crate::theme as th;
use crate::ui::kit::{self, Hover as _, label};

pub(super) fn dock_top_seek(s: &State, _t: &ym_api::Track, width: f32, show_a: f32, bar_vis: f32) -> (El, El) {
    // At y=0..2 on a r=22 corner arc, the pill edge begins at x ≈ 12.8px; spanning 10..width-10
    // inside `clip_rounded(22.0)` tucks both ends smoothly into the curved border.
    let inset = 16.0;
    let w = (width - 2.0 * inset).max(60.0);
    let a = show_a.clamp(0.0, 1.0);
    let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let buf_frac = if s.player.loading { 0.0 } else { s.player.buffered_frac.clamp(0.0, 1.0).max(frac) };
    let buf_w = (w * buf_frac).round();
    let hover_w = s.seek_hover.and_then(|(k, _, lx)| (k == "seek").then_some(lx.clamp(0.0, w).round()));
    // Always restore the desktop 2pt seek height (mobile's full-height progress wall shares
    // `seek_h_dock`, so resizing back to desktop would otherwise paint a full-height white block).
    if (s.seek_h_dock.replace(2.0) - 2.0).abs() > 0.1 {
        s.seek_px_dock.set(u32::MAX);
    }
    let (live, thumb_live) = s.update_seek_live(true, w, frac);
    let light = th::light();
    let fill_col = th::text().alpha(a);
    let (glow_blur, glow_col) = if light { (4.0, th::rgba(0x1c1c1b, 0.16 * a)) } else { (8.0, th::rgba(0xffffff, 0.45 * a)) };

    let mut line = el().key("dock-seek-line").absolute(inset, 0.0).w(w).h(2.0).fill(th::veil(if light { 0.11 } else { 0.13 } * a)).transition(Transition::none());
    if buf_w > 1.0 && a > 0.01 {
        line = line.child(el().key("dock-seek-buf").absolute(0.0, 0.0).w(buf_w).h(2.0).fill(th::veil(if light { 0.14 } else { 0.17 } * a)).transition(Transition::none()));
    }
    if let Some(hw) = hover_w
        && hw > 1.0
        && a > 0.01
    {
        line = line.child(el().key("dock-seek-preview").absolute(0.0, 0.0).w(hw).h(2.0).fill(fill_col.alpha(0.34 * a)).transition(Transition::none()));
    }
    if a > 0.01 {
        line = line.child(el().key("dock-seek-fill").fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(live).transition(Transition::none()));
    }
    let clipped_track = el().key("bar-top-seek-clip").absolute(0.0, 0.0).w(width).h(BAR_H).clip_rounded(crate::ui::design::dock_r()).transition(Transition::none()).child(line);

    let drag = move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
        let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
        let up = d.phase == Phase::Up;
        s.scrubbing = !up;
        s.seek_hover = if up { None } else { Some(("seek", f, d.x.clamp(0.0, d.w))) };
        s.player.pos_ms = (f as f64 * s.player.dur_ms as f64) as u64;
        s.sync_lives();
        if up {
            s.seek_frac(f);
        }
    };
    let on_move = move |s: &mut State, p: rune::PointerEvent, _tx: &mut Tx| {
        if kit::is_mobile() {
            return;
        }
        if p.w > 1.0 {
            let f = (p.x / p.w).clamp(0.0, 1.0);
            let lx = p.x.clamp(0.0, p.w);
            let changed = s.seek_hover.is_none_or(|(k, _, px)| k != "seek" || (px - lx).abs() >= 1.0);
            if changed {
                s.seek_hover = Some(("seek", f, lx));
            }
        }
    };
    let on_hover = move |s: &mut State, over: bool, _tx: &mut Tx| {
        if !over && !s.scrubbing && s.seek_hover.is_some_and(|(k, _, _)| k == "seek") {
            s.seek_hover = None;
        }
    };
    let tip = (bar_vis > 0.5).then(|| seek_time_tip(s, "seek", w, -30.0)).flatten();
    let thumb_show = s.scrubbing || hover_w.is_some();
    let hit = el()
        .key("seek")
        .role("slider")
        .absolute(inset, -5.0)
        .w(w)
        .h(14.0)
        .cursor(Cursor::Pointer)
        .transition(Transition::none())
        .on_drag(drag)
        .on_pointer_move_local(on_move)
        .on_hover_change(on_hover)
        .children((a > 0.01 && thumb_show).then(|| {
            el().key("dock-seek-thumb-band")
                .absolute(0.0, 2.0)
                .w(w)
                .h(8.0)
                .transition(Transition::none())
                .child(el().key("dock-seek-thumb").radius(4.0).fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(thumb_live).transition(Transition::none()))
        }))
        .children(tip);
    (clipped_track, hit)
}

/// Where the bar starts and how wide it is in a window `w` wide.
/// Floating obsidian timestamp pill with a downward pointer droplet shown above a hovered or
/// scrubbed track seek bar.
pub fn seek_time_tip(s: &State, key: &'static str, bar_w: f32, top_y: f32) -> Option<El> {
    if kit::is_mobile() && !s.scrubbing {
        return None;
    }
    let (k, frac, lx) = s.seek_hover?;
    if k != key || s.player.dur_ms == 0 || bar_w <= 1.0 {
        return None;
    }
    let ms = (f64::from(frac.clamp(0.0, 1.0)) * s.player.dur_ms as f64).round() as u64;
    let txt = crate::player::fmt_time(ms);
    let style = TextStyle::new(11.5, 580.0).family(th::SANS).lh(15.0).features("'tnum' 1");
    let tw = kit::measure_w(&txt, style).ceil();
    let pw = (tw + 18.0).clamp(44.0, 82.0);
    let ph = 24.0;
    let cx = lx.clamp(0.0, bar_w);
    let px = (cx - pw * 0.5).clamp(0.0, (bar_w - pw).max(0.0)).round();
    let tip_x = (cx - px - 6.0).clamp(6.0, (pw - 18.0).max(6.0)).round();
    let light = th::light();
    let bg = if light { th::rgba(0xfafafc, 0.96) } else { th::rgba(0x111216, 0.94) };
    let rim = th::glass_border_strong();
    let sh_col = th::rgba(0x000000, if light { 0.14 } else { 0.48 });
    Some(
        el().key(format!("{key}-tip"))
            .absolute(px, top_y)
            .w(pw)
            .h(ph + 7.0)
            .transition(Transition::none())
            .instant_changes()
            .child(row().w(pw).h(ph).radius(12.0).center().fill(bg).border(1.0, rim).shadow(6.0, 16.0, sh_col).child(label(txt, style, th::text())))
            .child(icon(&icons::TOOLTIP_DROPLET, 12.0).color(bg).absolute(tip_x, ph - 2.0)),
    )
}

/// Seek line for Now Playing (`fx::BARS` when waveform is enabled, or native progress bar with
/// buffered indicator, full-height hover wash, and optional pastel cover accent tint).
#[expect(clippy::too_many_arguments, reason = "seek bar geometry, mode, alpha, and optional accent tint")]
pub fn seek_bars_tinted(s: &State, key: &'static str, seed: f32, width: f32, h: f32, dock: bool, alpha: f32, tint: Option<rune::Color>) -> El {
    let a = alpha.clamp(0.0, 1.0);
    let drag = move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
        let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
        let up = d.phase == Phase::Up;
        s.scrubbing = !up;
        s.seek_hover = if up { None } else { Some((key, f, d.x.clamp(0.0, d.w))) };
        s.player.pos_ms = (f as f64 * s.player.dur_ms as f64) as u64;
        s.sync_lives();
        if up {
            s.seek_frac(f);
        }
    };
    let on_move = move |s: &mut State, p: rune::PointerEvent, _tx: &mut Tx| {
        if kit::is_mobile() {
            return;
        }
        if p.w > 1.0 {
            let f = (p.x / p.w).clamp(0.0, 1.0);
            let lx = p.x.clamp(0.0, p.w);
            let changed = s.seek_hover.is_none_or(|(k, _, px)| k != key || (px - lx).abs() >= 1.0);
            if changed {
                s.seek_hover = Some((key, f, lx));
            }
        }
    };
    let on_hover = move |s: &mut State, over: bool, _tx: &mut Tx| {
        if !over && !s.scrubbing && s.seek_hover.is_some_and(|(k, _, _)| k == key) {
            s.seek_hover = None;
        }
    };
    let w = width.max(40.0);
    let tip = (a > 0.5).then(|| seek_time_tip(s, key, w, if h < 24.0 { -30.0 } else { -26.0 })).flatten();
    let slot =
        el().key(key).role("slider").w_full().h(h).cursor(Cursor::Pointer).transition(Transition::none()).on_drag(drag).on_pointer_move_local(on_move).on_hover_change(on_hover);
    if !dock && s.settings.stage.waveform && fx::bars_ready() {
        let (pitch, bar) = if h < 24.0 { (5.0, 2.5) } else { (6.0, 3.0) };
        return slot
            .child(el().key(format!("{key}-bars")).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fx(fx::BARS).fx_data([seed, pitch, bar, 1.0 - a]))
            .children(tip);
    }
    let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let buf_frac = if s.player.loading { 0.0 } else { s.player.buffered_frac.clamp(0.0, 1.0).max(frac) };
    let buf_w = (w * buf_frac).round();
    let hover_w = if kit::is_mobile() && !s.scrubbing { None } else { s.seek_hover.and_then(|(k, _, lx)| (k == key).then_some(lx.clamp(0.0, w).round())) };
    let mobile = kit::is_mobile();
    let band_h: f32 = if dock { 10.0 } else { 12.0 };
    let line_h: f32 = if dock {
        3.5
    } else if mobile {
        if s.scrubbing { 9.0 } else { 7.0 }
    } else {
        4.0
    };
    if !dock {
        let prev_h = s.seek_h_np.replace(line_h);
        if (prev_h - line_h).abs() > 0.1 {
            s.seek_px_np.set(u32::MAX);
        }
    } else {
        let prev_h = s.seek_h_dock.replace(line_h);
        if (prev_h - line_h).abs() > 0.1 {
            s.seek_px_dock.set(u32::MAX);
        }
    }
    let (live, thumb_live) = s.update_seek_live(dock, w, frac);
    let line_r = line_h * 0.5;
    let line_y = ((band_h - line_h) * 0.5).round();
    let band_top = ((h - band_h) * 0.5).max(0.0);
    let show_thumb = s.scrubbing || !mobile;
    let light = th::light();
    let fill_col = tint.unwrap_or_else(th::text).alpha(a);
    let (glow_blur, glow_col) =
        if light { (6.0, tint.unwrap_or_else(|| th::rgb(0x1c1c1b)).alpha(0.22 * a)) } else { (11.0, tint.unwrap_or_else(|| th::rgb(0xffffff)).alpha(0.55 * a)) };
    let mut track = el()
        .key(format!("{key}-track"))
        .absolute(0.0, line_y)
        .w(w)
        .h(line_h)
        .radius(line_r)
        .fill(th::veil(if light { 0.12 } else { 0.13 } * a))
        .transition(Transition::none())
        // Full-hit-box hover wash driven by `slot.hov_group()` so hovering anywhere inside the
        // tall slider zone lights up the line, matching the tooltip's hit area.
        .child(
            el().key(format!("{key}-hov"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(line_r)
                .fill(th::veil(if light { 0.09 } else { 0.11 } * a))
                .gop(0.0, 1.0)
                .transition(Transition::none()),
        );
    if buf_w > 1.0 {
        track = track.child(
            el().key(format!("{key}-buf")).absolute(0.0, 0.0).w(buf_w).h(line_h).radius(line_r).fill(th::veil(if light { 0.14 } else { 0.17 } * a)).transition(Transition::none()),
        );
    }
    if let Some(hw) = hover_w
        && hw > 1.0
    {
        track = track.child(el().key(format!("{key}-preview")).absolute(0.0, 0.0).w(hw).h(line_h).radius(line_r).fill(fill_col.alpha(0.32 * a)).transition(Transition::none()));
    }
    track = track.child(el().key(format!("{key}-fill")).radius(line_r).fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(live).transition(Transition::none()));
    slot.hov_group()
        .child(el().key(format!("{key}-band")).absolute(0.0, band_top).w(w).h(band_h).transition(Transition::none()).child(track).children(show_thumb.then(|| {
            let th_el = el().key(format!("{key}-thumb")).radius(band_h * 0.5).fill(fill_col).shadow(0.0, glow_blur, glow_col).live_rect(thumb_live).transition(Transition::none());
            if s.scrubbing { th_el } else { th_el.gop(0.0, 1.0) }
        })))
        .children(tip)
}
