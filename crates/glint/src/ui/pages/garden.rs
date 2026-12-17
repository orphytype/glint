//! Home's My Wave layout: a fluid procedural wave backdrop behind a centered, responsive
//! two-column composition holding the hero player stage on the left and Yandex Music's
//! infinitely looping personalized wave wheel on the right.

use crate::fx::{self, Glass, Slot as _};
use rune::{Align, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::shared::{start_wave_with, wave_hue, wave_title};
use crate::app::{FromName, Page, PlayingFrom, Session, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::blobs::{self, Fill, Look, Rng};
use crate::ui::{
    dock, icons,
    kit::{self, GlowPress as _, Hover as _, label},
    np_icons as ni,
};

/// Converts an `[r, g, b]` tint into a hue angle in `0..360` for the fluid wave backdrop.
fn rgb_hue([r, g, b]: [u8; 3]) -> f32 {
    let (rf, gf, bf) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    if d < 1e-4 {
        return 222.0;
    }
    let h = if (max - rf).abs() < 1e-5 {
        ((gf - bf) / d).rem_euclid(6.0)
    } else if (max - gf).abs() < 1e-5 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    (h * 60.0).rem_euclid(360.0)
}

/// Layout keys that butterflies perch on or steer around when enabled in Settings.
pub fn bug_spots(_s: &State) -> Vec<(String, bool)> {
    vec![
        ("hm-cover".to_owned(), false),
        ("hm-source".to_owned(), false),
        ("hm-control-bar".to_owned(), false),
        ("hm-track-title".to_owned(), false),
    ]
}

pub(super) fn bug_layer(s: &State) -> El {
    let mut layer = el().key("bug-layer").pin(Some(-24.0), Some(-24.0), Some(-24.0), Some(-24.0)).transition(Transition::none());
    for (i, b) in s.swarm.bugs.iter().enumerate() {
        let side = b.boxed();
        layer = layer.child(
            el().key(format!("bug-{}-{i}", s.swarm.seed))
                .absolute(0.0, 0.0)
                .size(side, side)
                .live_offset(&b.off)
                .live_scale(&b.scale)
                .transition(Transition::none())
                .fx(fx::BUTTERFLY)
                .fx_data([i as f32, b.seed, b.hue, 0.0])
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.swarm.scare(i, s.now);
                    tx.wake_after(std::time::Duration::from_millis(16));
                }),
        );
    }
    layer
}

/// Rounds `v` to the nearest even integer within `[lo, hi]` so icon glyphs stay pixel-centered.
fn even(v: f32, lo: f32, hi: f32) -> f32 {
    ((v * 0.5).round() * 2.0).clamp(lo, hi)
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn recede_el(mut e: El, stay: f32, dy: f32) -> El {
    let stay = stay.clamp(0.0, 1.0);
    if stay < 0.999 {
        e = e.offset(0.0, (1.0 - stay) * dy).scale(0.97 + 0.03 * stay).opacity(stay);
    }
    e
}

/// Builds the frosted liquid-glass top eyebrow pill on Home:
/// - Default My Wave (`"onyourwave"`): My Wave glyph + `"Моя волна"`.
/// - Selected My Wave section/preset (or any wave station): just the section name without
///   `"Волна · "` and without a left icon, plus a yellow circular `×` button on the right that
///   resets to regular My Wave and refreshes the wave wheel.
/// - Non-wave playback (Album, Single, Playlist, Artist, Liked, History): clickable source pill.
pub(crate) fn mobile_source_pill(s: &State, max_w: f32) -> Option<El> {
    let cur = s.current()?;
    let wave_on = dock::wave_playing(s);
    Some(stage_eyebrow_bounded(s, Some(cur), wave_on, max_w.clamp(96.0, 260.0), 0.88, 1.0).0)
}

fn stage_eyebrow(s: &State, cur: Option<&ym_api::Track>, wave_on: bool, stage_w: f32, u: f32, stay: f32) -> (El, f32) {
    let max_pill = (stage_w - 32.0).clamp(160.0, 300.0);
    stage_eyebrow_bounded(s, cur, wave_on, max_pill, u, stay)
}

fn stage_eyebrow_bounded(s: &State, cur: Option<&ym_api::Track>, wave_on: bool, max_pill: f32, u: f32, stay: f32) -> (El, f32) {
    let lang = s.lang;
    let eyebrow_col = if th::light() { th::rgb(0x9e6300) } else { th::rgb(0xffdc4e) };
    let close_ink = if th::light() { th::rgb(0xffffff) } else { th::rgb(0x141414) };
    let pill_h = if kit::is_mobile() { 38.0 } else { even(30.0 * u, 26.0, 32.0) };
    let pill_r = pill_h * 0.5;
    let pill_px = (12.0 * u).clamp(10.0, 14.0).round();
    let close_sz = even(18.0 * u, 16.0, 20.0);
    let font_sz = (12.5 * u).clamp(11.0, 13.5);
    let glyph_sz = even(13.5 * u, 12.0, 14.0);

    let glass_pill = |pw: f32, inner: El| {
        el().key("hm-source")
            .w(pw)
            .max_w(max_pill)
            .h(pill_h)
            .radius(pill_r)
            .continuous_corners()
            .clip_rounded(pill_r)
            .offset(0.0, (1.0 - stay) * -12.0)
            .transition(Transition::none())
            .instant_changes()
            .child(kit::glass_alpha(Glass::Chip, pill_r, stay))
            .child(inner)
    };

    let default_wave_pill = |text: String| {
        let fg = eyebrow_col.alpha(stay);
        let style = TextStyle::new(font_sz, 600.0).family(th::SANS).tracking(0.1).lh(pill_h - 8.0);
        let overhead = pill_px * 2.0 + (glyph_sz + 1.0) + 6.0;
        let max_tw = (max_pill - overhead).max(20.0);
        let tw = kit::measure_w(&text, style).ceil().min(max_tw);
        let pw = (overhead + tw + 4.0).min(max_pill);
        glass_pill(
            pw,
            row()
                .w(pw)
                .max_w(max_pill)
                .min_w(0.0)
                .h(pill_h)
                .px(pill_px)
                .gap(6.0)
                .items_center()
                .child(kit::wave_glyph(glyph_sz + 1.0, fg))
                .child(label(text, style, fg).truncate().grow(1.0).min_w(0.0)),
        )
    };

    let custom_wave_pill = |text: String| {
        let fg = eyebrow_col.alpha(stay);
        let style = TextStyle::new(font_sz, 620.0).family(th::SANS).tracking(0.05).lh(pill_h - 8.0);
        let pl = pill_px + 1.0;
        let pr = ((pill_h - close_sz) * 0.5).max(5.0).round();
        let overhead = pl + pr + close_sz + 8.0;
        let max_tw = (max_pill - overhead).max(20.0);
        let tw = kit::measure_w(&text, style).ceil().min(max_tw);
        let pw = (overhead + tw + 4.0).min(max_pill);
        let reset_btn = row()
            .key("hm-source-clear")
            .role("button")
            .label(S::WaveTitle.get(lang))
            .help(S::WaveTitle.get(lang))
            .w(close_sz)
            .h(close_sz)
            .radius(close_sz * 0.5)
            .center()
            .fill(fg)
            .hov(eyebrow_col.alpha(0.86 * stay))
            .cursor(Cursor::Pointer)
            .glow_press_solid(close_sz * 0.5)
            .on_press(|s: &mut State| start_wave_with(s, "onyourwave"))
            .child(icon(&icons::CLOSE, (close_sz * 0.58).round()).color(close_ink.alpha(stay)));
        glass_pill(
            pw,
            row()
                .w(pw)
                .max_w(max_pill)
                .min_w(0.0)
                .h(pill_h)
                .pl(pl)
                .pr(pr)
                .gap(8.0)
                .items_center()
                .child(label(text, style, fg).truncate().grow(1.0).min_w(0.0))
                .child(reset_btn),
        )
    };

    let Some(track) = cur else {
        if s.wave_choice == "onyourwave" {
            return (default_wave_pill(S::WaveTitle.get(lang).to_owned()), pill_h);
        }
        let name = s
            .wave_name
            .clone()
            .or_else(|| s.wheel_wave(&s.wave_choice).map(|w| w.name.clone()))
            .unwrap_or_else(|| wave_title(&s.wave_choice).get(lang).to_owned());
        return (custom_wave_pill(name), pill_h);
    };
    if wave_on && s.playing_from.as_ref().is_none_or(|f| f.kind == S::WaveTitle) {
        if s.wave_choice == "onyourwave" {
            return (default_wave_pill(S::WaveTitle.get(lang).to_owned()), pill_h);
        }
        let title = s
            .wave_name
            .clone()
            .or_else(|| s.wheel_wave(&s.wave_choice).map(|w| w.name.clone()))
            .unwrap_or_else(|| wave_title(&s.wave_choice).get(lang).to_owned());
        return (custom_wave_pill(title), pill_h);
    }
    let fallback = || match track.albums.first() {
        Some(al) => {
            let mut kind = crate::app::album_kind_name(al);
            if kind == S::Album && al.track_count.is_none() && al.title.trim().eq_ignore_ascii_case(track.title.trim()) {
                kind = S::Single;
            }
            PlayingFrom { wave: false, kind, name: FromName::Text(al.title.clone()), page: Some(Page::Album(al.id.clone())) }
        }
        None => PlayingFrom { wave: false, kind: S::Track, name: FromName::Word(S::NowPlaying), page: None },
    };
    let from = s.playing_from.clone().unwrap_or_else(fallback);
    if from.wave {
        return (custom_wave_pill(from.line_for_track(lang, Some(track))), pill_h);
    }
    let text = from.line_for_track(lang, Some(track));
    let ink = th::text().alpha(0.92 * stay);
    let style = TextStyle::new(font_sz, 580.0).family(th::SANS).lh(pill_h - 8.0);
    let overhead = pill_px * 2.0 + glyph_sz + 6.0;
    let max_tw = (max_pill - overhead).max(20.0);
    let tw = kit::measure_w(&text, style).ceil().min(max_tw);
    let pw = (overhead + tw + 4.0).min(max_pill);
    let glyph = kit::source_glyph(&from, th::text().alpha(0.82 * stay), glyph_sz);
    let page = from.page;
    let mut inner = row()
        .key("hm-source-link")
        .w(pw)
        .max_w(max_pill)
        .min_w(0.0)
        .h(pill_h)
        .px(pill_px)
        .gap(6.0)
        .radius(pill_r)
        .items_center()
        .child(glyph)
        .child(label(text.clone(), style, ink).truncate().grow(1.0).min_w(0.0));
    if let Some(p) = page {
        inner = inner
            .role("link")
            .label(text)
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(pill_r)
            .on_press(move |s: &mut State| s.go(p.clone()));
    }
    (glass_pill(pw, inner), pill_h)
}

pub(super) fn garden(s: &State, cw: f32, h: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let seed = s.home_seed;
    let mut rng = Rng::new(seed);
    let page_w = cw.max(320.0);
    let stage_h = h.max(420.0);

    let wave_on = dock::wave_playing(s);
    let cur = s.current();
    let has_track = cur.is_some();
    let playing = has_track && s.player.playing;
    let selected_wheel = s.wheel_wave(&s.wave_choice);
    let mood_name = selected_wheel.map(|w| w.name.clone()).unwrap_or_else(|| wave_title(&s.wave_choice).get(lang).to_owned());

    let hue = if !fx::wave_ready() && has_track && s.palette.wave[1] > 0.12 {
        s.palette.wave[0]
    } else if let Some(rgb) = selected_wheel.and_then(|w| w.color) {
        rgb_hue(rgb)
    } else {
        wave_hue(&s.wave_choice)
    };
    let wave_cover_ready = s.palette_key.is_some() && cur.and_then(|t| t.cover_template()).is_some_and(|tpl| s.palette_tpl.as_deref() == Some(tpl));
    let fill = {
        let mut wc = s.wave_cover.borrow_mut();
        if !has_track {
            *wc = (false, None);
        } else if wave_cover_ready && !wc.0 {
            *wc = (true, s.palette_key.clone());
        }
        match &*wc {
            (true, first) if *first == s.palette_key => Fill::CoverNow(hue),
            (true, _) => Fill::Cover(hue),
            _ => Fill::Hue(hue),
        }
    };
    let wave_seed = rng.seed();
    let look = Look { chosen: has_track, hovered: false, order: 0 };

    let go = move |s: &mut State| {
        if s.current().is_some() {
            s.toggle_pause();
        } else {
            let id = s.wave_choice.clone();
            start_wave_with(s, &id);
        }
    };

    if kit::is_mobile() {
        return mobile_garden(s, page_w, stage_h, wave_on, cur, selected_wheel, mood_name, seed, wave_seed, fill, look);
    }

    // Always side-by-side (left hero player stage + right Cormorant arc wheel), centered cleanly
    // inside a generous max band on ultrawide displays and proportionally scaled down on compact windows.
    let content_w = page_w.min(1560.0);
    let content_x = ((page_w - content_w) * 0.5).max(0.0).round();
    let stage_w = (content_w * 0.62).clamp(280.0, 960.0).round();
    let arc_w = (content_w - stage_w).max(180.0);

    // Continuous proportional scale factors for left stage (`u`) and right arc (`arc_u`).
    let u = (stage_w / 720.0).min(stage_h / 760.0).clamp(0.58, 1.16);
    let arc_u = (arc_w / 420.0).min(stage_h / 760.0).clamp(0.60, 1.15);

    let cell_hov = th::glass_hover();
    let div_col = if light { th::rgba(0x000000, 0.085) } else { th::rgba(0xffffff, 0.11) };

    let np_t = s.np.t.clamp(0.0, 1.0);
    let recede = smooth(np_t / 0.52);
    let page_t = s.page_pop.t.clamp(0.0, 1.0);
    let page_alpha = smooth(page_t / 0.76);
    let stay = ((1.0 - recede) * page_alpha).clamp(0.0, 1.0);

    let (eyebrow, eyebrow_h) = stage_eyebrow(s, cur, wave_on, stage_w, u, stay);

    // Minimalist single-row obsidian pill control bar with recessed top-edge progress line.
    let btn_s = even(32.0 * u, 28.0, 34.0);
    let play_s = even(36.0 * u, 32.0, 38.0);
    let play_ic = even(22.0 * u, 18.0, 24.0);
    let ic_sm = even(17.0 * u, 14.0, 18.0);
    let ic_md = even(18.0 * u, 15.0, 19.0);
    let deck_px = (12.0 * u).clamp(10.0, 14.0).round();
    let div_mx = (6.0 * u).clamp(4.0, 8.0).round();
    let play_mx = (3.0 * u).clamp(2.0, 5.0).round();
    let base_deck_w = (2.0 * deck_px + 6.0 * btn_s + play_s + 2.0 * play_mx + 2.0 * (1.0 + 2.0 * div_mx) + 12.0).clamp(276.0, 344.0).round();
    let deck_h = even(46.0 * u, 42.0, 50.0);
    let deck_r = deck_h * 0.5;

    let cover_mt = (16.0 * u).clamp(10.0, 20.0).round();
    let title_sz = (23.0 * u).clamp(16.0, 27.0).round();
    let title_lh = title_sz + 5.0;
    let title_mt = (16.0 * u).clamp(10.0, 20.0).round();
    let art_sz = (14.5 * u).clamp(12.0, 16.0);
    let art_lh = (art_sz + 5.0).round();
    let art_mt = (3.0 * u).clamp(2.0, 5.0).round();
    let bar_mt = (18.0 * u).clamp(12.0, 22.0).round();
    // Keep the Home cover compact (~1.5x smaller than the bottom control deck) so the wave halo
    // breathes generously around it while the control deck stays wide and comfortable.
    let chrome_h = eyebrow_h + cover_mt + title_mt + (title_lh + 8.0) + art_mt + art_lh + bar_mt + deck_h;
    let deck_w = base_deck_w.min((stage_w - 32.0).max(264.0));
    let max_cover_h = (stage_h - chrome_h - 56.0).clamp(140.0, 232.0);
    let cov_mult = match s.settings.home_look.cover_size {
        0 => 0.72,
        2 => 1.08,
        _ => 0.86,
    };
    let cover_side = even((deck_w / 1.5 * cov_mult).min(max_cover_h * cov_mult.max(1.0)), 104.0, 268.0);
    let cover_r = (cover_side * 0.13).clamp(20.0, 28.0).round();

    // Lock the wave ring dead center onto the album cover (left half of the centered band).
    let stage_cx = content_x + stage_w * 0.5;
    let cover_cy = if has_track {
        let above = eyebrow_h + cover_mt;
        let below = title_mt + title_lh + art_mt + art_lh + bar_mt + deck_h;
        stage_h * 0.5 + (above - below) * 0.5
    } else {
        stage_h * 0.5
    };
    let fx_x = (stage_cx / page_w).clamp(0.20, 0.65);
    let fx_y = (cover_cy / stage_h).clamp(0.28, 0.68);
    let min_w_frac = (stage_w / page_w).clamp(0.42, 0.78);
    fx::set_wave_frame(fx_x, fx_y, min_w_frac, 1.02);

    let aura_sat = if has_track && s.palette_key.is_some() {
        if s.palette.wave[1] <= 0.12 { 0.08 } else { (s.palette.wave[1] * 1.4).clamp(0.25, 1.0) }
    } else {
        1.0
    };
    let aura = blobs::wave_aura(format!("hm-wave-shape-{seed}"), wave_seed, fill, aura_sat, look, s.settings.wave_look, page_w, stage_h, 0.0).absolute(0.0, 0.0);

    let bar_icon = |key: &'static str, ic: &'static rune::Icon, glyph: f32, col: rune::Color, tip: &str| {
        row()
            .key(key)
            .role("button")
            .label(tip)
            .help(tip)
            .w(btn_s)
            .h(btn_s)
            .radius(btn_s * 0.5)
            .center()
            .cursor(Cursor::Pointer)
            .hov(cell_hov)
            .glow_press(btn_s * 0.5)
            .child(icon(ic, glyph).color(col))
    };

    let vol = s.player.volume;
    let vol_ic = if vol < 0.01 {
        &ni::VOLUME_MUTE
    } else if vol < 0.5 {
        &ni::VOLUME_LOW
    } else {
        &ni::VOLUME
    };
    let vol_open = s.vol_open;
    let vol_btn = row()
        .key("hm-vol")
        .role("button")
        .label(S::Volume.get(lang))
        .help(S::Volume.get(lang))
        .checked(vol_open)
        .w(btn_s)
        .h(btn_s)
        .radius(btn_s * 0.5)
        .center()
        .fill(if vol_open { cell_hov } else { rune::Color::TRANSPARENT })
        .cursor(Cursor::Pointer)
        .hov(cell_hov)
        .glow_press(btn_s * 0.5)
        .on_wheel(dock::volume_wheel)
        .on_hover_change(|s: &mut State, over: bool, _tx: &mut Tx| {
            s.vol_button_hover = over;
            if over {
                s.vol_open = true;
                s.vol_close_at = None;
            } else {
                s.vol_close_at = Some(s.now + 0.28);
            }
        })
        .on_press(State::toggle_mute)
        .child(icon(vol_ic, ic_sm).color(th::text().alpha(0.86)));

    let prev_btn = if s.can_prev() {
        bar_icon("hm-prev", &ni::PREV, ic_md, th::text().alpha(0.92), S::Previous.get(lang)).on_press(|s: &mut State| s.prev())
    } else {
        row().key("hm-prev").role("button").label(S::Previous.get(lang)).disabled(true).w(btn_s).h(btn_s).center().child(icon(&ni::PREV, ic_md).color(th::veil(0.22)))
    };
    let next_btn = if s.can_next() {
        bar_icon("hm-next", &ni::NEXT, ic_md, th::text().alpha(0.92), S::Next.get(lang)).on_press(|s: &mut State| s.next())
    } else {
        row().key("hm-next").role("button").label(S::Next.get(lang)).disabled(true).w(btn_s).h(btn_s).center().child(icon(&ni::NEXT, ic_md).color(th::veil(0.22)))
    };

    let play_bg = if light { th::rgb(0x141418).alpha(0.94) } else { th::rgb(0xffffff).alpha(0.96) };
    let play_fg = if light { th::rgb(0xffffff) } else { th::rgb(0x101218) };
    let glyph_ink = if has_track { th::text() } else { play_fg };
    let glyph_sz = if has_track { play_ic } else { ic_md };
    let (play_glyph_raw, play_state) = if has_track && s.player.loading {
        (kit::spin(icon(&icons::SPINNER, glyph_sz).color(glyph_ink)), "load")
    } else if playing {
        (icon(&ni::PAUSE, glyph_sz).color(glyph_ink), "pause")
    } else {
        (icon(&ni::PLAY, glyph_sz).color(glyph_ink), "play")
    };
    let play_glyph = if has_track {
        kit::swap_glyph(format!("hm-play-{}-{play_state}", play_s as u32), play_glyph_raw, play_s, glyph_sz, false)
    } else {
        play_glyph_raw
    };

    let divider = || el().w(1.0).h((16.0 * u).clamp(12.0, 18.0).round()).mx(div_mx).fill(div_col);

    // ---- left hero player stage ----------------------------------------------------------------
    let mut stage_content = col()
        .key("hm-stage-body")
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .transition(Transition::none())
        .child(eyebrow);

    if let Some(t) = cur {
        let cover = if s.np_open {
            el().key("hm-cover-gap").w(cover_side).h(cover_side)
        } else {
            let hint_d = even(44.0 * u, 34.0, 48.0);
            let hint_ic = even(20.0 * u, 16.0, 22.0);
            let expand_hint = row()
                .key("hm-cover-hint")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(cover_r)
                .continuous_corners()
                .center()
                .fill(th::rgba(0x000000, 0.30))
                .gop(0.0, 1.0)
                .child(
                    row()
                        .w(hint_d)
                        .h(hint_d)
                        .radius(hint_d * 0.5)
                        .center()
                        .fill(th::chip_fill(1.0))
                        .border(1.0, th::chip_border(1.0))
                        .child(icon(&ni::EXPAND, hint_ic).color(th::rgb(0xffffff))),
                );
            let cov = el()
                .key("hm-cover")
                .role("button")
                .label(S::NowPlaying.get(lang))
                .help(S::NowPlaying.get(lang))
                .w(cover_side)
                .h(cover_side)
                .radius(cover_r)
                .continuous_corners()
                .cursor(Cursor::Pointer)
                .hov_group()
                .transition(Transition::none())
                .on_press(|s: &mut State| s.set_np(true))
                .child(kit::playing_cover(s, t, cover_side, cover_r, "hm-cover-mark"))
                .child(expand_hint)
                .glow_press(cover_r);
            if kit::is_mobile() {
                cov
            } else {
                cov.matched("np-cover").matched_motion(th::FLIGHT_CLOSE).animated_changes().motion(th::FLIGHT_CLOSE)
            }
        };

        let text_max_w = (stage_w - (48.0 * u).clamp(24.0, 64.0)).clamp(200.0, 460.0);
        let title_style = TextStyle::new(title_sz, 650.0).family(th::SANS).tracking(-0.4).lh(title_lh);
        let album_id = t.albums.first().map(|a| a.id.clone());
        let mut track_title = row()
            .key("hm-track-title")
            .max_w(text_max_w)
            .px(14.0)
            .py(4.0)
            .radius(12.0)
            .center()
            .transition(Transition::none())
            .child(label(t.full_title(), title_style, th::text()).truncate().align(Align::Center).max_w(text_max_w - 28.0));
        if let Some(id) = album_id {
            track_title = track_title
                .role("link")
                .label(t.full_title())
                .help(S::GoToAlbum.get(lang))
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .on_press(move |s: &mut State| s.go(Page::Album(id.clone())))
                .glow_press(12.0);
        }
        let title_slot = row()
            .key("hm-title-slot")
            .w(text_max_w)
            .h(title_lh + 8.0)
            .justify_center()
            .items_center()
            .child(kit::roll("hm-title", &t.full_title(), row().w(text_max_w).justify_center().child(track_title)));

        let art_style = TextStyle::new(art_sz, 450.0).family(th::SANS).lh(art_lh);
        let artists_slot = if t.artists.is_empty() {
            el().h(art_lh)
        } else {
            let raw_w = kit::measure_w(&t.artists_line(), art_style).ceil() + 4.0;
            let art_w = raw_w.min(text_max_w);
            let inner = row()
                .key(format!("hm-artists-{}", t.id))
                .w(text_max_w)
                .h(art_lh)
                .justify_center()
                .items_center()
                .transition(Transition::none())
                .child(kit::artists_row_in_width(s, &t.artists, art_style, false, "hm-art", th::text().alpha(0.76), art_w, true));
            row().key("hm-art-slot").w(text_max_w).h(art_lh).justify_center().child(kit::roll("hm-art", &t.artists_line(), inner))
        };
        let meta_block = recede_el(col().key("hm-meta-slot").w(text_max_w).items_center().child(title_slot).child(artists_slot.mt(art_mt)), stay, 14.0);

        let play_pill = row()
            .key("hero-go")
            .role("button")
            .label(if playing { S::Pause.get(lang) } else { S::Play.get(lang) })
            .help(if playing { S::Pause.get(lang) } else { S::Play.get(lang) })
            .w(play_s)
            .h(play_s)
            .radius(play_s * 0.5)
            .center()
            .hov(cell_hov)
            .cursor(Cursor::Pointer)
            .glow_press(play_s * 0.5)
            .on_press(go)
            .child(play_glyph);

        let bad = t.clone();
        let like_t = t.clone();
        let liked = s.is_liked(&t.id);
        let disliked = s.is_disliked(&t.id);
        let dislike_col = if disliked { th::rgb(0xef5350) } else { th::text().alpha(0.86) };
        let mut dislike_b = bar_icon("hm-dislike", &ni::DISLIKE, ic_sm, dislike_col, S::Dislike.get(lang))
            .checked(disliked)
            .on_press(move |s: &mut State| s.toggle_dislike(&bad));
        if disliked {
            dislike_b = dislike_b.fill(th::rgba(0xef5350, 0.16));
        }
        let like_glyph = kit::swap_glyph(
            format!("hm-like-{}-{liked}", t.id),
            icon(if liked { &ni::HEART_FILL } else { &ni::HEART }, ic_sm).color(if liked { th::like_red() } else { th::text().alpha(0.86) }),
            btn_s,
            ic_sm,
            s.burst_on && s.burst_track == t.id,
        );
        let mut like_b = row()
            .key("hm-like")
            .role("button")
            .label(if liked { S::Unlike.get(lang) } else { S::Like.get(lang) })
            .help(if liked { S::Unlike.get(lang) } else { S::Like.get(lang) })
            .checked(liked)
            .w(btn_s)
            .h(btn_s)
            .radius(btn_s * 0.5)
            .center()
            .cursor(Cursor::Pointer)
            .hov(cell_hov)
            .glow_press(btn_s * 0.5)
            .on_press(move |s: &mut State| {
                let liking = !s.is_liked(&like_t.id);
                s.toggle_like(&like_t);
                if liking {
                    s.like_burst = s.now;
                    s.burst_track = like_t.id.clone();
                    s.burst_on = true;
                }
            })
            .child(like_glyph);
        if s.burst_on && s.burst_track == t.id {
            like_b = like_b.child(
                el().key("hm-burst")
                    .fx(fx::SPARKLES)
                    .fx_data([s.like_burst as f32, 14.0, 6.0, 0.0])
                    .fx_bleed(40.0)
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .radius(btn_s * 0.5),
            );
        }
        let more_b = bar_icon("hm-more", &ni::MORE, ic_sm, th::text().alpha(0.86), S::More.get(lang))
            .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("hm-more".into())));

        // Slim progress line recessed cleanly along the top rounded edge of the minimalist pill.
        let seek_inset = (deck_r * 0.68).round();
        let seek_w = (deck_w - 2.0 * seek_inset).max(110.0).round();
        let frac = if s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
        let prev_h = s.seek_h_home.replace(2.5);
        if (prev_h - 2.5).abs() > 0.1 {
            s.seek_px_home.set(u32::MAX);
        }
        let (fill_live, thumb_live) = s.update_home_seek_live(seek_w, frac);
        let (glow_blur, glow_col) = if light {
            (5.0, th::rgba(0x1c1c1b, 0.14))
        } else {
            (8.0, th::rgba(0xffffff, 0.44))
        };
        let seek_tip = (stay > 0.5).then(|| dock::seek_time_tip(s, "hm-seek", seek_w, -32.0)).flatten();
        let buf_frac = if s.player.loading { 0.0 } else { s.player.buffered_frac.clamp(0.0, 1.0).max(frac) };
        let buf_w = (seek_w * buf_frac).round();
        let hover_w = s.seek_hover.and_then(|(k, _, lx)| (k == "hm-seek").then_some(lx.clamp(0.0, seek_w).round()));
        let mut hm_track = el()
            .key("hm-seek-track")
            .absolute(seek_inset, 0.0)
            .w(seek_w)
            .h(2.5)
            .radius(1.25)
            .fill(th::veil(if light { 0.14 } else { 0.16 }))
            .transition(Transition::none());
        if buf_w > 1.0 {
            hm_track = hm_track.child(
                el().key("hm-seek-buf")
                    .absolute(0.0, 0.0)
                    .w(buf_w)
                    .h(2.5)
                    .radius(1.25)
                    .fill(th::veil(if light { 0.16 } else { 0.18 }))
                    .transition(Transition::none()),
            );
        }
        if let Some(hw) = hover_w
            && hw > 1.0
        {
            hm_track = hm_track.child(
                el().key("hm-seek-preview")
                    .absolute(0.0, 0.0)
                    .w(hw)
                    .h(2.5)
                    .radius(1.25)
                    .fill(th::text().alpha(0.32))
                    .transition(Transition::none()),
            );
        }
        hm_track = hm_track.child(el().key("hm-seek-fill").radius(1.25).fill(th::text().alpha(0.95)).shadow(0.0, glow_blur, glow_col).live_rect(fill_live).transition(Transition::none()));
        let clipped_seek = el()
            .key("hm-seek-clip")
            .absolute(0.0, 0.0)
            .w(deck_w)
            .h(deck_h)
            .clip_rounded(deck_r)
            .transition(Transition::none())
            .child(hm_track);
        let thumb_show = s.scrubbing || hover_w.is_some();
        let seek_hit = el()
            .key("hm-seek")
            .role("slider")
            .absolute(seek_inset, -5.0)
            .w(seek_w)
            .h(14.0)
            .cursor(Cursor::Pointer)
            .transition(Transition::none())
            .on_drag(|s: &mut State, d: &mut Drag, _tx: &mut Tx| {
                let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
                let up = d.phase == Phase::Up;
                s.scrubbing = !up;
                s.seek_hover = if up { None } else { Some(("hm-seek", f, d.x.clamp(0.0, d.w))) };
                s.player.pos_ms = (f as f64 * s.player.dur_ms as f64) as u64;
                s.sync_lives();
                if up {
                    s.seek_frac(f);
                }
            })
            .on_pointer_move_local(|s: &mut State, p: rune::PointerEvent, _tx: &mut Tx| {
                if p.w > 1.0 {
                    let f = (p.x / p.w).clamp(0.0, 1.0);
                    let lx = p.x.clamp(0.0, p.w);
                    let changed = s.seek_hover.is_none_or(|(k, _, px)| k != "hm-seek" || (px - lx).abs() >= 1.0);
                    if changed {
                        s.seek_hover = Some(("hm-seek", f, lx));
                    }
                }
            })
            .on_hover_change(|s: &mut State, over: bool, _tx: &mut Tx| {
                if !over && !s.scrubbing && s.seek_hover.is_some_and(|(k, _, _)| k == "hm-seek") {
                    s.seek_hover = None;
                }
            })
            .children(thumb_show.then(|| {
                el().key("hm-seek-thumb-band")
                    .absolute(0.0, 2.0)
                    .w(seek_w)
                    .h(8.0)
                    .transition(Transition::none())
                    .child(el().key("hm-seek-thumb").radius(4.0).fill(th::text()).shadow(0.0, glow_blur, glow_col).live_rect(thumb_live).transition(Transition::none()))
            }))
            .children(seek_tip);

        let mut transport_row = row()
            .key("hm-transport-row")
            .w_full()
            .h_full()
            .px(deck_px)
            .pt(2.0)
            .gap(2.0)
            .items_center()
            .justify_center()
            .child(vol_btn)
            .child(dislike_b)
            .child(divider())
            .child(prev_btn)
            .child(play_pill.mx(play_mx))
            .child(next_btn)
            .child(divider())
            .child(like_b)
            .child(more_b);
        if stay < 0.999 {
            transport_row = transport_row.opacity(stay);
        }

        let deck = el()
            .key("hm-control-bar")
            .w(deck_w)
            .h(deck_h)
            .radius(deck_r)
            .continuous_corners()
            .offset(0.0, (1.0 - stay) * 20.0)
            .transition(Transition::none())
            .instant_changes()
            .on_any_press(|s: &mut State, btn, p, _| s.absorb_ripple(btn, p))
            .child(kit::glass_alpha(Glass::Dock, deck_r, stay))
            .child(clipped_seek)
            .child(transport_row)
            .child(seek_hit);

        stage_content = stage_content
            .child(cover.mt(cover_mt))
            .child(meta_block.mt(title_mt))
            .child(deck.mt(bar_mt));
    } else {
        let orb_outer = even(104.0 * u, 84.0, 112.0);
        let orb_inner = even(76.0 * u, 62.0, 82.0);
        let orb_ic = even(28.0 * u, 22.0, 32.0);
        let orb_r = orb_outer * 0.5;
        let halo_bg = if light { th::rgba(0x141418, 0.08) } else { th::rgba(0xffffff, 0.10) };
        let halo_rim = if light { th::rgba(0x141418, 0.14) } else { th::rgba(0xffffff, 0.18) };
        let mut orb_btn = row()
            .key("hero-go")
            .role("button")
            .label(S::Listen.get(lang))
            .help(S::Listen.get(lang))
            .w(orb_outer)
            .h(orb_outer)
            .radius(orb_r)
            .center()
            .cursor(Cursor::Pointer)
            .glow_press(orb_r)
            .on_press(go);
        if fx::glass_enabled() {
            orb_btn = orb_btn.child(kit::glass_alpha(Glass::Chip, orb_r, stay));
        } else {
            orb_btn = orb_btn.fill(halo_bg).border(1.0, halo_rim);
        }
        orb_btn = orb_btn.child(
            row()
                .w(orb_inner)
                .h(orb_inner)
                .radius(orb_inner * 0.5)
                .center()
                .fill(play_bg)
                .hov(play_bg.alpha(0.92))
                .shadow(8.0, 26.0, th::rgba(0x000000, if light { 0.18 } else { 0.44 }))
                .child(icon(&ni::PLAY, orb_ic).color(play_fg).pl(3.0)),
        );
        let idle_sz = (34.0 * u).clamp(24.0, 42.0).round();
        let idle_style = TextStyle::new(idle_sz, 780.0).family(th::SANS).tracking(-0.7).lh(idle_sz + 6.0);
        let subtitle = selected_wheel
            .map(|w| w.description.as_str())
            .filter(|d| !d.is_empty())
            .unwrap_or(match lang {
                crate::i18n::Lang::Ru => "Бесконечный поток под ваш вкус",
                crate::i18n::Lang::En => "Endless mix tuned to your taste",
            });
        let sub_style = TextStyle::new((14.0 * u).clamp(12.5, 15.5), 480.0).family(th::SANS).lh(19.0);
        let _ = (vol_btn, prev_btn, next_btn, divider, play_glyph);
        stage_content = stage_content
            .child(recede_el(orb_btn, stay, -8.0).mt((22.0 * u).round()))
            .child(recede_el(label(mood_name, idle_style, th::text()).align(Align::Center).max_lines(2).max_w((stage_w - 40.0).max(200.0)), stay, 6.0).mt((22.0 * u).round()))
            .child(recede_el(label(subtitle.to_owned(), sub_style, th::text2()).align(Align::Center).max_lines(2).max_w((stage_w - 64.0).max(200.0)), stay, 10.0).mt((6.0 * u).round()));
    }

    let stage = el().key("hm-stage").w(stage_w).h(stage_h).transition(Transition::none()).child(stage_content);

    // ---- right infinitely-looping Yandex Music wave wheel --------------------------------------
    let ic_box = even(72.0 * arc_u, 48.0, 78.0);
    let pitch = (stage_h / 7.2).clamp(80.0, 102.0).round();
    let item_h = (ic_box + 8.0).max(60.0);
    let center_y = stage_h * 0.5;
    let half_h = (stage_h * 0.5).max(200.0);
    let arc_pos = s.wave_arc;
    let vis_span = (stage_h / (2.0 * pitch) + 1.35).max(3.5);
    let fade_edge = (stage_h * 0.14).clamp(56.0, 116.0).round();

    let mut arc = el()
        .key("hm-arc")
        .w(arc_w)
        .h(stage_h)
        .offset(26.0 * recede, 0.0)
        .clip_fade(0.0, fade_edge, 0.0, fade_edge)
        .transition(Transition::none())
        .on_wheel(move |s: &mut State, e: rune::WheelEvent, tx: &mut Tx| {
            if e.mods.ctrl || e.mods.cmd || e.dy == 0.0 || e.dx.abs() > e.dy.abs() {
                return false;
            }
            let delta = if e.precise { -e.dy / 64.0 } else { -(e.dy / 40.0).clamp(-1.5, 1.5) * 0.9 };
            s.wave_arc_to += delta;
            if s.settings.reduce_motion {
                s.wave_arc = s.wave_arc_to;
                s.wave_arc_vel = 0.0;
            } else {
                tx.wake_after(std::time::Duration::from_millis(16));
            }
            true
        });

    // Viewport-normalized parabolic arc so top and bottom items curve continuously at every
    // window height (including tall 1080p/1440p/4K screens) instead of flattening vertically.
    let pad_l = (arc_w * 0.045).clamp(8.0, 26.0).round();
    let curve = (arc_w * 0.145).clamp(24.0, 72.0).round();
    let arc_x = |rel: f32| -> (f32, f32) {
        let ny = (rel * pitch) / half_h;
        let bow = 1.0 - ny * ny;
        let x = (pad_l + curve * bow).max(4.0).round();
        let focus = (1.0 - ny.abs().min(1.0)).powf(1.15);
        (x, focus)
    };
    let item_gap = (16.0 * arc_u).clamp(11.0, 20.0).round();
    let accent_yellow = if light { th::rgb(0xc07a00) } else { th::rgb(0xffdc4e) };
    let total_waves = s.wheel_waves.len();
    let show_bones = s.wheel_loading || (total_waves == 0 && s.session == Session::Live);
    if show_bones {
        const NAME_FRACS: [f32; 7] = [0.68, 0.56, 0.74, 0.50, 0.64, 0.72, 0.54];
        const SUB_FRACS: [f32; 7] = [0.0, 0.34, 0.0, 0.38, 0.30, 0.0, 0.36];
        let half_b = (vis_span.ceil() as isize).min(6);
        for offset in -half_b..=half_b {
            let i = offset.rem_euclid(NAME_FRACS.len() as isize) as usize;
            let rel = offset as f32;
            let (x, focus) = arc_x(rel);
            let y = (center_y + rel * pitch - item_h * 0.5).round();
            let edge_op = (1.0 - (rel.abs() / vis_span).powf(2.4)).clamp(0.0, 1.0);
            let ic_side = ((ic_box - 6.0) + 6.0 * focus).round().max(42.0);
            let row_w = (arc_w - x - 10.0).max(120.0);
            let round = i % 3 == 1;
            let icon_bone = el()
                .w(ic_side)
                .h(ic_side)
                .radius(if round { ic_side * 0.5 } else { 12.0 })
                .fill(kit::bone_fill());
            let mut text_bones = col().grow(1.0).min_w(0.0).gap(7.0).justify_center();
            if SUB_FRACS[i] > 0.0 {
                text_bones = text_bones.child(el().w_frac(SUB_FRACS[i]).h(10.0).radius(5.0).fill(kit::bone_fill()));
            }
            text_bones = text_bones.child(el().w_frac(NAME_FRACS[i]).h(14.0).radius(7.0).fill(kit::bone_fill()));
            let bone_row = row()
                .key(format!("hm-arc-bone-{offset}"))
                .absolute(x, y)
                .w(row_w)
                .h(item_h)
                .px(4.0)
                .gap(item_gap)
                .items_center()
                .opacity(edge_op * stay * 0.85)
                .transition(Transition::opacity().springs(th::RISE))
                .child(el().w(ic_box).h(ic_box).center().child(icon_bone))
                .child(text_bones);
            arc = arc.child(bone_row);
        }
    } else if total_waves > 0 {
        let n = total_waves as isize;
        let base_slot = arc_pos.round() as isize;
        let half = vis_span.ceil() as isize;
        for offset in -half..=half {
            let slot = base_slot + offset;
            let rel = slot as f32 - arc_pos;
            if rel.abs() > vis_span {
                continue;
            }
            let idx = slot.rem_euclid(n) as usize;
            let w = &s.wheel_waves[idx];
            let (x, focus) = arc_x(rel);
            let edge_op = (1.0 - (rel.abs() / vis_span).powf(2.4)).clamp(0.0, 1.0);
            let ic_side = ((ic_box - 6.0) + 6.0 * focus).round().max(42.0);
            let fs = (17.0 * arc_u).clamp(13.5, 19.0).round();
            let label_style = TextStyle::new(fs, 680.0).family(th::SANS).tracking(-0.2).lh(fs + 4.0);
            let row_w = (arc_w - x - 10.0).max(120.0);

            let key_id = w.key();
            let chosen = s.wave_choice == key_id && (wave_on || !has_track);
            let is_shake = w.control_accent || w.name.contains("Встряхнуть");
            let icon_el = if w.cover.is_some() {
                let r = if w.round { ic_side * 0.5 } else { 10.0 };
                kit::wheel_art(s, w.cover.as_deref(), ic_side, r)
            } else {
                let tint = if is_shake {
                    accent_yellow
                } else {
                    match w.color {
                        Some([r, g, b]) => th::srgb([f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0]),
                        None => accent_yellow,
                    }
                };
                row().w(ic_side).h(ic_side).center().child(kit::wave_glyph((ic_side * 0.62).round(), tint))
            };

            let label_col = if is_shake {
                accent_yellow
            } else if chosen {
                th::text()
            } else {
                th::text().alpha(0.84 + 0.16 * focus)
            };
            let show_desc = !is_shake
                && !w.description.is_empty()
                && (w.description.contains("артист") || w.description.contains("Артист") || w.description.contains("artist") || w.description.contains("Artist"));
            let text_el = if show_desc {
                let desc_sz = (12.5 * arc_u).clamp(10.5, 13.5);
                let desc_style = TextStyle::new(desc_sz, 520.0).family(th::SANS).lh(desc_sz + 3.0);
                let desc_col = th::text().alpha(0.50);
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .justify_center()
                    .child(label(w.description.clone(), desc_style, desc_col).truncate().min_w(0.0))
                    .child(label(w.name.clone(), label_style, label_col).wrap().max_lines(2).w_full().min_w(0.0))
            } else {
                el().grow(1.0).min_w(0.0).child(label(w.name.clone(), label_style, label_col).wrap().max_lines(2).w_full().min_w(0.0))
            };

            let item_op = (if chosen { edge_op.max(0.65) } else { edge_op }) * stay;
            let click_id = key_id;
            let row_h = item_h + 10.0;
            let row_y = (center_y + rel * pitch - row_h * 0.5).round();
            let item = row()
                .key(format!("hm-arc-{}-{slot}", s.wheel_gen))
                .role("button")
                .label(w.name.as_str())
                .checked(chosen)
                .absolute(x, row_y)
                .w(row_w)
                .h(row_h)
                .px(12.0)
                .gap(item_gap)
                .radius(18.0)
                .items_center()
                .opacity(item_op)
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .transition(Transition::none())
                .instant_changes()
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.wave_arc_to = slot as f32;
                    if s.settings.reduce_motion {
                        s.wave_arc = s.wave_arc_to;
                        s.wave_arc_vel = 0.0;
                    } else {
                        tx.wake_after(std::time::Duration::from_millis(16));
                    }
                    // Clicking the wave that is already playing starts it fresh with a new
                    // queue instead of pausing: the user asked for this wave again.
                    start_wave_with(s, &click_id);
                })
                .child(el().key("arc-ic").w(ic_box).h(ic_box).center().transition(Transition::none()).child(icon_el))
                .child(text_el.key("arc-txt"))
                .glow_press(18.0);

            arc = arc.child(item);
        }
    } else {
        let fs = (17.0 * arc_u).clamp(13.5, 19.0).round();
        let label_style = TextStyle::new(fs, 680.0).family(th::SANS).tracking(-0.2).lh(fs + 4.0);
        let fallback_item = row()
            .key("hm-arc-fallback")
            .role("button")
            .label(S::WaveTitle.get(lang))
            .absolute(pad_l + curve, (center_y - item_h * 0.5).round())
            .w((arc_w - pad_l - curve - 10.0).max(120.0))
            .h(item_h)
            .px(8.0)
            .gap(item_gap)
            .radius(16.0)
            .items_center()
            .opacity(stay)
            .cursor(Cursor::Pointer)
            .glow_press(16.0)
            .on_press(|s: &mut State| start_wave_with(s, "onyourwave"))
            .child(el().w(ic_box).h(ic_box).center().child(kit::wave_glyph((ic_box * 0.56).round(), accent_yellow)))
            .child(label(S::WaveTitle.get(lang), label_style, accent_yellow).truncate().min_w(0.0));
        arc = arc.child(fallback_item);
    }

    let foreground = row()
        .key("hm-band")
        .absolute(content_x, 0.0)
        .w(content_w)
        .h(stage_h)
        .items_center()
        .transition(Transition::none())
        .child(stage)
        .child(arc);

    let mini_color = if s.mini_open { s.pal().accent } else { th::text().alpha(0.82) };
    let mini_icon = icon(&ni::MINI, 17.0).color(mini_color.alpha(mini_color.a * stay));
    let mini_corner = row()
        .key("hm-mini")
        .role("button")
        .label(S::MiniPlayer.get(lang))
        .help(S::MiniPlayer.get(lang))
        .checked(s.mini_open)
        .pin(None, None, Some(20.0), Some(20.0))
        .w(38.0)
        .h(38.0)
        .radius(19.0)
        .offset(0.0, (1.0 - stay) * 14.0)
        .center()
        .cursor(Cursor::Pointer)
        .hov(cell_hov)
        .transition(Transition::none())
        .instant_changes()
        .on_press(|s: &mut State| s.toggle_mini_player())
        .child(kit::glass_alpha(Glass::Chip, 19.0, stay))
        .glow_press(19.0)
        .child(mini_icon);

    let mut root = el().key("garden").w_full().h(stage_h).transition(Transition::none()).child(aura);
    if fx::glass_enabled() {
        root = root.child(kit::snapshot().key("hm-snap"));
    }
    root.child(foreground).child(mini_corner)
}

fn finish_wave_arc(s: &mut State, d: &Drag, pitch: f32, tx: &mut Tx) {
    let vx = -d.velocity()[0] / pitch;
    if cfg!(target_os = "android") && d.touch() {
        // A short flick can tip the nearest card over the midpoint. Longer
        // swipes cross cards by actual finger travel, even on a fast release.
        let travel = -d.dx / pitch;
        let flick = !d.cancelled() && travel.abs() > 0.12 && travel * vx > 0.0 && vx.abs() > 1.0;
        let extra = if flick { (vx * 0.075).clamp(-0.34, 0.34) } else { 0.0 };
        s.wave_arc_to = (s.wave_arc + extra).round();
        let remaining = s.wave_arc_to - s.wave_arc;
        s.wave_arc_vel = if flick && vx * remaining > 0.0 {
            vx.signum() * (vx.abs() * 0.5).min(4.0).min(remaining.abs() * 12.0)
        } else {
            0.0
        };
    } else {
        let throw = (vx * 0.18).clamp(-3.0, 3.0);
        s.wave_arc_to = (s.wave_arc + throw).round();
        s.wave_arc_vel = (vx * 0.65).clamp(-8.0, 8.0);
    }
    tx.wake_after(std::time::Duration::from_millis(8));
}

/// Yandex Music–inspired vertical mobile Home stage: centered bold hero artist, floating cover,
/// frosted play/title/like control triad, and a horizontal row of glowing colored wave cards
/// above the icon-only bottom navigation bar.
#[allow(clippy::too_many_arguments)]
fn mobile_garden(
    s: &State,
    page_w: f32,
    stage_h: f32,
    wave_on: bool,
    cur: Option<&ym_api::Track>,
    selected_wheel: Option<&ym_api::WheelItem>,
    mood_name: String,
    seed: u64,
    wave_seed: f32,
    fill: Fill,
    look: Look,
) -> El {
    let lang = s.lang;
    let light = th::light();
    let has_track = cur.is_some();
    let playing = has_track && s.player.playing;
    let page_t = s.page_pop.t.clamp(0.0, 1.0);
    let page_alpha = smooth(page_t / 0.76);
    let stay = page_alpha.clamp(0.0, 1.0);

    let top_pad = kit::safe_top() + kit::MOBILE_TOP_H + 2.0;
    let bot_pad = kit::MOBILE_NAV_H + kit::safe_bottom() + 12.0;
    let avail_h = (stage_h - top_pad - bot_pad).max(320.0);
    let compact_h = avail_h < 520.0;

    fx::set_wave_frame(0.5, if compact_h { 0.43 } else { 0.45 }, 0.96, 1.22);
    let aura_sat = if cur.is_some() && s.palette_key.is_some() {
        if s.palette.wave[1] <= 0.12 { 0.08 } else { (s.palette.wave[1] * 1.4).clamp(0.25, 1.0) }
    } else {
        1.0
    };
    let aura = blobs::wave_aura(format!("hm-wave-shape-{seed}"), wave_seed, fill, aura_sat, look, s.settings.wave_look, page_w, stage_h, 0.0).absolute(0.0, 0.0);
    let accent_yellow = if light { th::rgb(0xc07a00) } else { th::rgb(0xffdc4e) };
    let cell_hov = th::glass_hover();

    let go = move |s: &mut State| {
        if s.current().is_some() {
            s.toggle_pause();
        } else {
            let id = s.wave_choice.clone();
            start_wave_with(s, &id);
        }
    };

    let mut hero = col()
        .key("hm-mobile-hero")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .items_center()
        .justify_center()
        .transition(Transition::none());

    let hl = s.settings.home_look;
    if let Some(t) = cur {
        let cov_mult = match hl.cover_size {
            0 => 0.68,
            2 => 1.04,
            _ => 0.84,
        };
        let base_cov = if compact_h { avail_h * 0.25 } else { avail_h * 0.27 };
        let cover_side = even(base_cov * cov_mult, 92.0, (page_w - 84.0).clamp(158.0, 214.0));
        let cover_r = (cover_side * 0.13).clamp(14.0, 24.0).round();
        let ctl_h = 46.0;
        let ctl_r = ctl_h * 0.5;
        let gap_top = if compact_h { 12.0 } else { 16.0 };
        let gap_bot = if compact_h { 14.0 } else { 18.0 };
        let base_sz = if compact_h { 26.0 } else { (page_w * 0.082).clamp(28.0, 36.0).round() };
        let artist_h = (base_sz + 5.0) * 2.0 + 4.0;
        let stage_box_h = artist_h + gap_top + cover_side + gap_bot + ctl_h;

        let slot_w = (page_w - 48.0).clamp(240.0, 356.0);
        // Full viewport step so adjacent slides' controls never peek at the screen edges at rest.
        let step = page_w + 18.0;
        let cover_peek_step = (page_w * 0.5 + cover_side * 0.5 - 22.0).max(cover_side + 24.0);
        let cover_inward = if hl.show_peek { (step - cover_peek_step).max(0.0) } else { 0.0 };
        let offset_x = s.home_swipe.t;
        let (prev_t, next_t) = s.adjacent_tracks();
        let has_prev = s.can_prev();
        let has_next = s.can_next();

        let base_left = (page_w - slot_w) * 0.5;
        let build_slide = |track: &ym_api::Track, idx: i32| -> El {
            let is_cur = idx == 0;
            let slot_dx = idx as f32 * step + offset_x;
            let u = (slot_dx / step).clamp(-1.0, 1.0);
            let dist = u.abs();
            // Direct color/alpha attenuation (zero offscreen `.opacity()` FBO passes) for smooth motion.
            let alpha = (1.0 - 0.78 * dist).clamp(0.22, 1.0);
            // Controls fade completely out before reaching the screen edge so side play/heart buttons never peek.
            let ctl_alpha = (1.0 - dist * 1.35).clamp(0.0, 1.0);
            let cover_shift = -u * cover_inward;
            let use_glass = hl.bar_style == 0;
            let glass_a = (stay * ctl_alpha).clamp(0.0, 1.0);
            let (pill_bg, pill_rim) = match hl.bar_style {
                1 => (
                    th::veil((if light { 0.035 } else { 0.045 }) * ctl_alpha * stay),
                    th::veil((if light { 0.05 } else { 0.07 }) * ctl_alpha * stay),
                ),
                2 => (
                    if light { th::rgba(0xf4f4f6, 0.94 * ctl_alpha * stay) } else { th::rgba(0x18191f, 0.94 * ctl_alpha * stay) },
                    if light { th::rgba(0x000000, 0.09 * ctl_alpha * stay) } else { th::rgba(0xffffff, 0.13 * ctl_alpha * stay) },
                ),
                _ => (
                    if light { th::rgba(0x000000, 0.08 * ctl_alpha * stay) } else { th::rgba(0xffffff, 0.11 * ctl_alpha * stay) },
                    if light { th::rgba(0x000000, 0.07 * ctl_alpha * stay) } else { th::rgba(0xffffff, 0.14 * ctl_alpha * stay) },
                ),
            };

            let artist_text = track.artists_line();
            let name_len = artist_text.chars().count();
            let hero_sz = if name_len > 28 {
                (base_sz * 0.68).max(19.0).round()
            } else if name_len > 17 {
                (base_sz * 0.82).max(22.0).round()
            } else {
                base_sz
            };
            let hero_style = TextStyle::new(hero_sz, 780.0).family(th::SANS).tracking(-0.6).lh(hero_sz + 5.0);
            let mut artist_el = row()
                .key(if is_cur { "hm-mobile-artist".to_owned() } else { format!("hm-mobile-artist-s{idx}") })
                .w(slot_w)
                .max_w(slot_w)
                .h(artist_h)
                .px(6.0)
                .radius(12.0)
                .items_end()
                .justify_center()
                .pb(2.0)
                .child(
                    label(artist_text, hero_style, th::text().alpha(alpha))
                        .w(slot_w - 12.0)
                        .max_w(slot_w - 12.0)
                        .wrap()
                        .max_lines(2)
                        .align(Align::Center),
                );
            if is_cur {
                if let Some(aid) = track.artists.first().map(|a| a.id.clone()) {
                    artist_el = artist_el.role("link").cursor(Cursor::Pointer).hov(th::veil(0.06)).on_press(move |s: &mut State| s.go(Page::Artist(aid.clone())));
                }
                artist_el = recede_el(artist_el, stay, -12.0);
            }

            let mut cover = el()
                .key(if is_cur { "hm-cover".to_owned() } else { format!("hm-cover-s{idx}-{}", track.id) })
                .w(cover_side)
                .h(cover_side)
                .radius(cover_r)
                .offset(cover_shift, 0.0)
                .transition(Transition::none())
                .child(kit::playing_cover(s, track, cover_side, cover_r, if is_cur { "hm-cover-mark" } else { "hm-side-mark" }));
            if is_cur {
                // Do not attach `on_press` directly on the cover: it would intercept pointer-down
                // and block horizontal track-switch drags on `hm-mobile-carousel` (which already
                // handles short taps to open Now Playing).
                cover = cover
                    .shadow(10.0, 26.0, th::rgba(0x000000, if light { 0.18 } else { 0.48 }))
                    .cursor(Cursor::Pointer);
            }
            if alpha < 0.99 {
                let dim_col = if light { th::rgba(0xf7f7f5, (1.0 - alpha) * 0.72) } else { th::rgba(0x050505, (1.0 - alpha) * 0.72) };
                cover = cover.child(
                    el().absolute(0.0, 0.0)
                        .w(cover_side)
                        .h(cover_side)
                        .radius(cover_r)
                        .fill(dim_col)
                        .transition(Transition::none()),
                );
            }

            let play_glyph_raw = if is_cur && s.player.loading {
                kit::spin(icon(&icons::SPINNER, 20.0).color(th::text().alpha(ctl_alpha)))
            } else if is_cur && playing {
                icon(&ni::PAUSE, 20.0).color(th::text().alpha(ctl_alpha))
            } else {
                icon(&ni::PLAY, 20.0).color(th::text().alpha(ctl_alpha))
            };
            let mut play_btn = row()
                .key(if is_cur { "hm-play".to_owned() } else { format!("hm-play-s{idx}") })
                .w(ctl_h)
                .h(ctl_h)
                .radius(ctl_r)
                .center();
            play_btn = if use_glass {
                if glass_a > 0.01 { play_btn.child(kit::glass_alpha(Glass::Chip, ctl_r, glass_a)) } else { play_btn }
            } else {
                play_btn.fill(pill_bg).border(1.0, pill_rim)
            };
            play_btn = play_btn.child(play_glyph_raw);
            if is_cur {
                play_btn = play_btn
                    .role("button")
                    .label(if playing { S::Pause.get(lang) } else { S::Play.get(lang) })
                    .cursor(Cursor::Pointer)
                    .hov(cell_hov)
                    .glow_press(ctl_r)
                    .on_press(go);
            }

            let frac = if is_cur && s.player.dur_ms > 0 { (s.player.pos_ms as f32 / s.player.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
            let pill_w = (slot_w - 2.0 * ctl_h - 20.0).max(120.0);
            let mut title_inner = row()
                .w_full()
                .h_full()
                .px(14.0)
                .gap(6.0)
                .center()
                .child(label(track.full_title(), th::BODY_M, th::text().alpha(ctl_alpha)).truncate().min_w(0.0));
            if is_cur && track.is_explicit() {
                title_inner = title_inner.child(kit::explicit_badge(s));
            }
            let mut title_pill = el()
                .key(if is_cur { "hm-track-title".to_owned() } else { format!("hm-track-title-s{idx}") })
                .grow(1.0)
                .min_w(0.0)
                .h(ctl_h)
                .radius(ctl_r);
            title_pill = if use_glass {
                if glass_a > 0.01 { title_pill.child(kit::glass_alpha(Glass::Dock, ctl_r, glass_a)) } else { title_pill }
            } else {
                title_pill.fill(pill_bg).border(1.0, pill_rim)
            };
            if is_cur {
                if hl.show_progress {
                    let wall_live = s.update_home_wall_live(pill_w, ctl_h, frac);
                    let wall_col = if light {
                        th::rgba(0x000000, 0.08 * stay * ctl_alpha)
                    } else {
                        th::rgba(0xffffff, 0.12 * stay * ctl_alpha)
                    };
                    title_pill = title_pill.child(
                        el().key("hm-m-prog-clip")
                            .absolute(0.0, 0.0)
                            .w_full()
                            .h(ctl_h)
                            .clip_rounded(ctl_r)
                            .transition(Transition::none())
                            .child(
                                el().key("hm-m-prog-wall")
                                    .fill(wall_col)
                                    .live_rect(wall_live)
                                    .transition(Transition::none()),
                            ),
                    );
                }
                title_pill = title_pill
                    .role("button")
                    .label(track.full_title())
                    .cursor(Cursor::Pointer)
                    .hov(cell_hov)
                    .glow_press(ctl_r)
                    .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
                        Phase::Down => {
                            d.data = 0.0;
                        }
                        Phase::Move => {
                            if d.data == 0.0 && d.dx.abs() > 5.0 && d.dx.abs() >= d.dy.abs() * 0.8 {
                                d.data = 1.0;
                                crate::haptic::tick();
                            }
                            if d.data == 1.0 && d.w > 0.0 && s.player.dur_ms > 0 {
                                let f = (d.x / d.w).clamp(0.0, 1.0);
                                s.scrubbing = true;
                                s.player.pos_ms = (f as f64 * s.player.dur_ms as f64) as u64;
                                s.sync_lives();
                            }
                        }
                        Phase::Up => {
                            if d.data == 1.0 {
                                s.scrubbing = false;
                                if !d.cancelled() && d.w > 0.0 && s.player.dur_ms > 0 {
                                    let f = (d.x / d.w).clamp(0.0, 1.0);
                                    s.seek_frac(f);
                                    crate::haptic::tick();
                                }
                            } else if !d.cancelled() && d.dx.abs() < 10.0 && d.dy.abs() < 10.0 {
                                s.set_np(true);
                            }
                        }
                    });
            }
            title_pill = title_pill.child(title_inner);

            let liked = s.is_liked(&track.id);
            let like_t = track.clone();
            let mut like_btn = row()
                .key(if is_cur { "hm-like".to_owned() } else { format!("hm-like-s{idx}") })
                .w(ctl_h)
                .h(ctl_h)
                .radius(ctl_r)
                .center();
            like_btn = if use_glass {
                if glass_a > 0.01 { like_btn.child(kit::glass_alpha(Glass::Chip, ctl_r, glass_a)) } else { like_btn }
            } else {
                like_btn.fill(pill_bg).border(1.0, pill_rim)
            };
            like_btn = like_btn.child(
                icon(if liked { &ni::HEART_FILL } else { &ni::HEART }, 19.0)
                    .color(if liked { th::like_red().alpha(ctl_alpha) } else { th::text().alpha(0.90 * ctl_alpha) }),
            );
            if is_cur {
                like_btn = like_btn
                    .role("button")
                    .label(if liked { S::Unlike.get(lang) } else { S::Like.get(lang) })
                    .checked(liked)
                    .cursor(Cursor::Pointer)
                    .hov(cell_hov)
                    .glow_press(ctl_r)
                    .on_press(move |s: &mut State| {
                        let liking = !s.is_liked(&like_t.id);
                        s.toggle_like(&like_t);
                        if liking {
                            s.like_burst = s.now;
                            s.burst_track = like_t.id.clone();
                            s.burst_on = true;
                        }
                    });
                if s.burst_on && s.burst_track == track.id {
                    like_btn = like_btn.child(
                        el().key("hm-burst")
                            .fx(fx::SPARKLES)
                            .fx_data([s.like_burst as f32, 14.0, 6.0, 0.0])
                            .fx_bleed(36.0)
                            .absolute(0.0, 0.0)
                            .w_full()
                            .h_full()
                            .radius(ctl_r),
                    );
                }
            }

            let triad_row = row()
                .key(if is_cur { "hm-control-bar".to_owned() } else { format!("hm-control-bar-s{idx}") })
                .w(slot_w)
                .gap(10.0)
                .items_center()
                .child(play_btn)
                .child(title_pill)
                .child(like_btn);
            let triad = if is_cur && stay < 0.999 {
                triad_row.offset(0.0, (1.0 - stay) * 14.0).scale(0.97 + 0.03 * stay)
            } else {
                triad_row
            };

            col()
                .key(if is_cur { "hm-slide-cur".to_owned() } else { format!("hm-slide-{idx}") })
                .absolute(base_left, 0.0)
                .offset(slot_dx, 0.0)
                .w(slot_w)
                .h(stage_box_h)
                .items_center()
                .transition(Transition::none())
                .child(artist_el)
                .child(cover.mt(gap_top))
                .child(triad.mt(gap_bot))
        };

        let mut carousel = el()
            .key("hm-mobile-carousel")
            .w(page_w)
            .h(stage_box_h)
            .clip_rounded(0.0)
            .transition(Transition::none())
            .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
                Phase::Down => {
                    d.data = 0.0;
                    s.home_swiping = false;
                }
                Phase::Move => {
                    if d.data == 0.0 {
                        if d.dx.abs() > 7.0 && d.dx.abs() >= d.dy.abs() * 0.8 {
                            d.data = 1.0;
                            s.home_swiping = true;
                        } else if d.dy.abs() > 10.0 && d.dy.abs() > d.dx.abs() {
                            d.data = 2.0;
                        }
                    }
                    if d.data == 1.0 {
                        let raw = d.dx * 1.3;
                        let blocked = (raw < 0.0 && !has_next) || (raw > 0.0 && !has_prev);
                        let limited = if blocked { raw * 0.28 } else { raw.clamp(-step * 1.15, step * 1.15) };
                        s.home_swipe.t = limited;
                        s.home_swipe.v = 0.0;
                    }
                }
                Phase::Up => {
                    let vx = d.velocity()[0] * 1.3;
                    let off = s.home_swipe.t;
                    s.home_swiping = false;
                    if !d.cancelled() && d.data == 1.0 {
                        let go_next = has_next && (off < -step * 0.24 || (vx < -320.0 && off < -18.0));
                        let go_prev = has_prev && (off > step * 0.24 || (vx > 320.0 && off > 18.0));
                        if go_next {
                            crate::haptic::medium();
                            s.next();
                            s.home_swipe.t = off + step;
                            s.home_swipe.v = vx.clamp(-2400.0, 2400.0);
                        } else if go_prev {
                            crate::haptic::medium();
                            s.prev_track_forced();
                            s.home_swipe.t = off - step;
                            s.home_swipe.v = vx.clamp(-2400.0, 2400.0);
                        } else {
                            s.home_swipe.v = vx.clamp(-1800.0, 1800.0);
                        }
                    } else if !d.cancelled() && d.dx.abs() < 12.0 && d.dy.abs() < 12.0 {
                        s.set_np(true);
                    }
                }
            });

        if let Some(pt) = prev_t {
            carousel = carousel.child(build_slide(pt, -1));
        }
        if let Some(nt) = next_t {
            carousel = carousel.child(build_slide(nt, 1));
        }
        carousel = carousel.child(build_slide(t, 0));

        hero = hero.child(carousel);
    } else {
        let play_bg = if light { th::rgb(0x141418) } else { th::rgb(0xffffff) };
        let play_fg = if light { th::rgb(0xffffff) } else { th::rgb(0x0d0e12) };
        let halo_bg = if light { th::rgba(0x141418, 0.08) } else { th::rgba(0xffffff, 0.10) };
        let halo_rim = if light { th::rgba(0x141418, 0.14) } else { th::rgba(0xffffff, 0.18) };
        let mut orb_btn = row()
            .key("hero-go")
            .role("button")
            .label(S::Listen.get(lang))
            .w(98.0)
            .h(98.0)
            .radius(49.0)
            .center()
            .cursor(Cursor::Pointer)
            .glow_press(49.0)
            .on_press(go);
        if fx::glass_enabled() {
            orb_btn = orb_btn.child(kit::glass_alpha(Glass::Chip, 49.0, stay));
        } else {
            orb_btn = orb_btn.fill(halo_bg).border(1.0, halo_rim);
        }
        orb_btn = orb_btn.child(
            row()
                .w(74.0)
                .h(74.0)
                .radius(37.0)
                .center()
                .fill(play_bg)
                .hov(play_bg.alpha(0.92))
                .shadow(8.0, 26.0, th::rgba(0x000000, if light { 0.18 } else { 0.44 }))
                .child(icon(&ni::PLAY, 28.0).color(play_fg).pl(3.0)),
        );
        let subtitle = selected_wheel
            .map(|w| w.description.as_str())
            .filter(|d| !d.is_empty())
            .unwrap_or(match lang {
                crate::i18n::Lang::Ru => "Бесконечный поток под ваш вкус",
                crate::i18n::Lang::En => "Endless mix tuned to your taste",
            });
        let title_el = label(mood_name, TextStyle::new(32.0, 780.0).family(th::SANS).tracking(-0.8).lh(38.0), th::text())
            .align(Align::Center)
            .max_lines(2);
        let sub_el = label(subtitle.to_owned(), TextStyle::new(13.5, 480.0).family(th::SANS).lh(18.0), th::text2())
            .align(Align::Center)
            .max_lines(2);
        hero = hero
            .child(recede_el(orb_btn, stay, -8.0))
            .child(recede_el(title_el, stay, 6.0).mt(22.0))
            .child(recede_el(sub_el, stay, 10.0).mt(6.0));
    }

    // ---- bottom curved horizontal My Waves arc with diffused colored dome backdrops ------------
    let arc_h = if compact_h { 164.0 } else { 184.0 };
    let item_w = (page_w * 0.31).clamp(112.0, 132.0).round();
    let pitch = item_w + 4.0;
    let center_x = page_w * 0.5;
    let half_w = (page_w * 0.5).max(150.0);
    let arc_pos = s.wave_arc;
    let vis_span = (page_w / (2.0 * pitch) + 1.35).max(2.4);
    let base_ic = if compact_h { 46.0 } else { 52.0 };
    let desc_style = TextStyle::new(11.5, 500.0).family(th::SANS).lh(14.5);
    let name_style = TextStyle::new(14.0, 680.0).family(th::SANS).lh(17.0);

    let mut wave_arc = el()
        .key("hm-mobile-arc")
        .w(page_w)
        .h(arc_h)
        .clip_fade(26.0, 0.0, 26.0, 0.0)
        .transition(Transition::none())
        .on_wheel(move |s: &mut State, e: rune::WheelEvent, tx: &mut Tx| {
            if e.mods.ctrl || e.mods.cmd {
                return false;
            }
            let raw = if e.dx.abs() >= e.dy.abs() { e.dx } else { e.dy };
            if raw == 0.0 {
                return false;
            }
            let delta = if e.precise { -raw / 72.0 } else { -(raw / 44.0).clamp(-1.5, 1.5) * 0.85 };
            s.wave_arc_to += delta;
            if s.settings.reduce_motion {
                s.wave_arc = s.wave_arc_to;
                s.wave_arc_vel = 0.0;
            } else {
                tx.wake_after(std::time::Duration::from_millis(16));
            }
            true
        })
        .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                d.data = s.wave_arc;
                if cfg!(target_os = "android") && d.touch() {
                    s.wave_arc_to = s.wave_arc;
                }
                s.wave_arc_vel = 0.0;
            }
            Phase::Move => {
                let target = d.data - d.dx / pitch;
                s.wave_arc = target;
                s.wave_arc_to = target;
                s.wave_arc_vel = 0.0;
            }
            Phase::Up => {
                finish_wave_arc(s, d, pitch, tx);
            }
        });

    let total_waves = s.wheel_waves.len();
    let show_bones = s.wheel_loading || (total_waves == 0 && s.session == Session::Live);
    if show_bones {
        for offset in -2..=2_isize {
            let rel = offset as f32;
            let nx = (rel * pitch) / half_w;
            let dy = (46.0 * nx * nx).min(68.0).round();
            let focus = (1.0 - nx.abs().min(1.0)).powf(1.2);
            let edge_op = (1.0 - (rel.abs() / vis_span).powf(2.4)).clamp(0.0, 1.0);
            let ic_s = (base_ic + 6.0 * focus).round();
            let x = (center_x + rel * pitch - item_w * 0.5).round();
            wave_arc = wave_arc.child(
                col()
                    .key(format!("hm-mwave-bone-{offset}"))
                    .absolute(x, dy)
                    .w(item_w)
                    .gap(6.0)
                    .items_center()
                    .opacity(edge_op * stay * 0.75)
                    .child(el().w(ic_s).h(ic_s).radius(ic_s * 0.5).fill(kit::bone_fill()))
                    .child(el().w(88.0).h(12.0).radius(6.0).fill(kit::bone_fill()))
                    .child(el().w(62.0).h(10.0).radius(5.0).fill(kit::bone_fill())),
            );
        }
    } else if total_waves > 0 {
        let n = total_waves as isize;
        let base_slot = arc_pos.round() as isize;
        let half = vis_span.ceil() as isize;
        for offset in -half..=half {
            let slot = base_slot + offset;
            let rel = slot as f32 - arc_pos;
            if rel.abs() > vis_span {
                continue;
            }
            let idx = slot.rem_euclid(n) as usize;
            let w = &s.wheel_waves[idx];
            let nx = (rel * pitch) / half_w;
            let dy = (54.0 * nx * nx).min(78.0).round();
            let focus = (1.0 - nx.abs().min(1.0)).powf(1.30);
            let edge_op = (1.0 - (rel.abs() / vis_span).powf(2.2)).clamp(0.0, 1.0);
            let ic_s = (base_ic + 10.0 * focus).round();
            let x = (center_x + rel * pitch - item_w * 0.5).round();

            let key_id = w.key();
            let chosen = s.wave_choice == key_id && (wave_on || !has_track);
            let is_shake = w.control_accent || w.name.contains("Встряхнуть");
            let tint = if is_shake {
                accent_yellow
            } else {
                match w.color {
                    Some([r, g, b]) => th::srgb([f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0]),
                    None => accent_yellow,
                }
            };
            let icon_el = if w.cover.is_some() {
                let r = if w.round { ic_s * 0.5 } else { 14.0 };
                kit::wheel_art(s, w.cover.as_deref(), ic_s, r)
            } else {
                row().w(ic_s).h(ic_s).center().child(kit::wave_glyph((ic_s * 0.74).round(), tint))
            };
            let icon_slot = row()
                .w(base_ic + 10.0)
                .h(base_ic + 10.0)
                .center()
                .child(icon_el);

            let item_a = (edge_op * (0.55 + 0.45 * focus) * stay).clamp(0.0, 1.0);
            let d_low = w.description.to_lowercase();
            let show_desc = !is_shake && !w.description.is_empty() && (d_low.contains("артист") || d_low.contains("artist"));
            let mut txt = col().w(item_w).px(6.0).gap(2.0).items_center();
            if show_desc {
                txt = txt.child(
                    label(w.description.clone(), desc_style, th::text().alpha(0.66 * item_a))
                        .align(Align::Center)
                        .truncate()
                        .max_w(item_w - 10.0),
                );
            }
            let name_col = if is_shake {
                accent_yellow.alpha(item_a)
            } else {
                th::text().alpha((0.86 + 0.14 * focus) * item_a)
            };
            txt = txt.child(
                label(w.name.clone(), name_style, name_col)
                    .w(item_w - 10.0)
                    .max_w(item_w - 10.0)
                    .wrap()
                    .align(Align::Center)
                    .max_lines(3),
            );

            let _ = tint;

            let click_id = key_id;
            let item = el()
                .key(format!("hm-mwave-{}-{slot}", s.wheel_gen))
                .role("button")
                .label(w.name.as_str())
                .checked(chosen)
                .absolute(x, dy)
                .w(item_w)
                .h(arc_h - 2.0)
                .cursor(Cursor::Pointer)
                .transition(Transition::none())
                .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        d.data = s.wave_arc;
                        if cfg!(target_os = "android") && d.touch() {
                            s.wave_arc_to = s.wave_arc;
                        }
                        s.wave_arc_vel = 0.0;
                    }
                    Phase::Move => {
                        if d.dx.abs() > 4.0 {
                            let target = d.data - d.dx / pitch;
                            s.wave_arc = target;
                            s.wave_arc_to = target;
                            s.wave_arc_vel = 0.0;
                        }
                    }
                    Phase::Up => {
                        if !d.cancelled() && d.dx.abs() <= 8.0 && d.dy.abs() <= 8.0 {
                            if cfg!(target_os = "android") && d.touch() {
                                s.wave_arc_to = s.wave_arc.round();
                            }
                            start_wave_with(s, &click_id);
                        } else {
                            finish_wave_arc(s, d, pitch, tx);
                        }
                    }
                })
                .child(
                    col()
                        .w(item_w)
                        .gap(6.0)
                        .items_center()
                        .child(icon_slot)
                        .child(txt),
                );
            wave_arc = wave_arc.child(item);
        }
    } else {
        wave_arc = wave_arc.child(
            col()
                .key("hm-mwave-fallback")
                .role("button")
                .label(S::WaveTitle.get(lang))
                .absolute((center_x - item_w * 0.5).round(), 8.0)
                .w(item_w)
                .gap(6.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .on_press(|s: &mut State| start_wave_with(s, "onyourwave"))
                .child(kit::wave_glyph(36.0, accent_yellow))
                .child(label(S::WaveTitle.get(lang), name_style, accent_yellow).align(Align::Center)),
        );
    }

    let wave_strip = recede_el(wave_arc, stay, 20.0);

    let mut foreground = col()
        .key("hm-mobile-body")
        .absolute(0.0, 0.0)
        .w(page_w)
        .h(stage_h)
        .pt(top_pad)
        .pb(bot_pad)
        .items_center()
        .transition(Transition::none())
        .child(hero);
    if hl.show_waves {
        foreground = foreground.child(wave_strip);
    }

    let mut root = el().key("garden").w_full().h(stage_h).transition(Transition::none()).child(aura);
    if fx::glass_enabled() {
        root = root.child(kit::snapshot().key("hm-snap"));
    }
    root.child(foreground)
}
