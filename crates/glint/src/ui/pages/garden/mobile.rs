//! Mobile Home layout and source-pill eyebrow bar.

use crate::fx::{self, Glass, Slot as _};
use rune::{Align, Cursor, Drag, El, Phase, TextStyle, Transition, Tx, col, el, icon, row};

use super::{even, finish_wave_arc, recede_el, smooth};
use crate::app::{FromName, Page, PlayingFrom, Session, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::blobs::{self, Fill, Look};
use crate::ui::np::icons as ni;
use crate::ui::pages::shared::{start_wave_with, wave_title};
use crate::ui::{
    dock, icons,
    kit::{self, GlowPress as _, Hover as _, label},
};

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

pub(super) fn stage_eyebrow(s: &State, cur: Option<&ym_api::Track>, wave_on: bool, stage_w: f32, u: f32, stay: f32) -> (El, f32) {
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
            .label(S::ReturnToWave.get(lang))
            .help(S::ReturnToWave.get(lang))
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
            row().w(pw).max_w(max_pill).min_w(0.0).h(pill_h).pl(pl).pr(pr).gap(8.0).items_center().child(label(text, style, fg).truncate().grow(1.0).min_w(0.0)).child(reset_btn),
        )
    };

    let Some(track) = cur else {
        if s.wave_choice == "onyourwave" {
            return (default_wave_pill(S::WaveTitle.get(lang).to_owned()), pill_h);
        }
        let name = s.wave_name.clone().or_else(|| s.wheel_wave(&s.wave_choice).map(|w| w.name.clone())).unwrap_or_else(|| wave_title(&s.wave_choice).get(lang).to_owned());
        return (custom_wave_pill(name), pill_h);
    };
    if wave_on && s.playing_from.as_ref().is_none_or(|f| f.kind == S::WaveTitle) {
        if s.wave_choice == "onyourwave" {
            return (default_wave_pill(S::WaveTitle.get(lang).to_owned()), pill_h);
        }
        let title = s.wave_name.clone().or_else(|| s.wheel_wave(&s.wave_choice).map(|w| w.name.clone())).unwrap_or_else(|| wave_title(&s.wave_choice).get(lang).to_owned());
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
        inner = inner.role("link").label(text).cursor(Cursor::Pointer).hov(th::glass_hover()).glow_press(pill_r).on_press(move |s: &mut State| s.go(p.clone()));
    }
    (glass_pill(pw, inner), pill_h)
}

/// Yandex Music–inspired vertical mobile Home stage: centered bold hero artist, floating cover,
/// frosted play/title/like control triad, and a horizontal row of glowing colored wave cards
/// above the icon-only bottom navigation bar.
#[expect(clippy::too_many_arguments, reason = "mobile home garden layout and wave aura parameters")]
pub(super) fn mobile_garden(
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
    let aura_sat = if cur.is_some() && s.palette_key.is_some() { if s.palette.wave[1] <= 0.12 { 0.08 } else { (s.palette.wave[1] * 1.4).clamp(0.25, 1.0) } } else { 1.0 };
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

    let mut hero = col().key("hm-mobile-hero").w_full().grow(1.0).min_h(0.0).items_center().justify_center().transition(Transition::none());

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
                1 => (th::veil((if light { 0.035 } else { 0.045 }) * ctl_alpha * stay), th::veil((if light { 0.05 } else { 0.07 }) * ctl_alpha * stay)),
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
                .child(label(artist_text, hero_style, th::text().alpha(alpha)).w(slot_w - 12.0).max_w(slot_w - 12.0).wrap().max_lines(2).align(Align::Center));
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
                cover = cover.shadow(10.0, 26.0, th::rgba(0x000000, if light { 0.18 } else { 0.48 })).cursor(Cursor::Pointer);
            }
            if alpha < 0.99 {
                let dim_col = if light { th::rgba(0xf7f7f5, (1.0 - alpha) * 0.72) } else { th::rgba(0x050505, (1.0 - alpha) * 0.72) };
                cover = cover.child(el().absolute(0.0, 0.0).w(cover_side).h(cover_side).radius(cover_r).fill(dim_col).transition(Transition::none()));
            }

            let play_glyph_raw = if is_cur && s.player.loading {
                kit::spin(icon(&icons::SPINNER, 20.0).color(th::text().alpha(ctl_alpha)))
            } else if is_cur && playing {
                icon(&ni::PAUSE, 20.0).color(th::text().alpha(ctl_alpha))
            } else {
                icon(&ni::PLAY, 20.0).color(th::text().alpha(ctl_alpha))
            };
            let mut play_btn = row().key(if is_cur { "hm-play".to_owned() } else { format!("hm-play-s{idx}") }).w(ctl_h).h(ctl_h).radius(ctl_r).center();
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
            let mut title_inner =
                row().w_full().h_full().px(14.0).gap(6.0).center().child(label(track.full_title(), th::BODY_M, th::text().alpha(ctl_alpha)).truncate().min_w(0.0));
            if is_cur && track.is_explicit() {
                title_inner = title_inner.child(kit::explicit_badge(s));
            }
            let mut title_pill = el().key(if is_cur { "hm-track-title".to_owned() } else { format!("hm-track-title-s{idx}") }).grow(1.0).min_w(0.0).h(ctl_h).radius(ctl_r);
            title_pill = if use_glass {
                if glass_a > 0.01 { title_pill.child(kit::glass_alpha(Glass::Dock, ctl_r, glass_a)) } else { title_pill }
            } else {
                title_pill.fill(pill_bg).border(1.0, pill_rim)
            };
            if is_cur {
                if hl.show_progress {
                    let wall_live = s.update_home_wall_live(pill_w, ctl_h, frac);
                    let wall_col = if light { th::rgba(0x000000, 0.08 * stay * ctl_alpha) } else { th::rgba(0xffffff, 0.12 * stay * ctl_alpha) };
                    title_pill = title_pill.child(
                        el().key("hm-m-prog-clip")
                            .absolute(0.0, 0.0)
                            .w_full()
                            .h(ctl_h)
                            .clip_rounded(ctl_r)
                            .transition(Transition::none())
                            .child(el().key("hm-m-prog-wall").fill(wall_col).live_rect(wall_live).transition(Transition::none())),
                    );
                }
                title_pill = title_pill.role("button").label(track.full_title()).cursor(Cursor::Pointer).hov(cell_hov).glow_press(ctl_r).on_drag(
                    move |s: &mut State, d: &mut Drag, _tx: &mut Tx| match d.phase {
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
                    },
                );
            }
            title_pill = title_pill.child(title_inner);

            let liked = s.is_liked(&track.id);
            let like_t = track.clone();
            let mut like_btn = row().key(if is_cur { "hm-like".to_owned() } else { format!("hm-like-s{idx}") }).w(ctl_h).h(ctl_h).radius(ctl_r).center();
            like_btn = if use_glass {
                if glass_a > 0.01 { like_btn.child(kit::glass_alpha(Glass::Chip, ctl_r, glass_a)) } else { like_btn }
            } else {
                like_btn.fill(pill_bg).border(1.0, pill_rim)
            };
            like_btn = like_btn.child(icon(if liked { &ni::HEART_FILL } else { &ni::HEART }, 19.0).color(if liked {
                th::like_red().alpha(ctl_alpha)
            } else {
                th::text().alpha(0.90 * ctl_alpha)
            }));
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
                        el().key("hm-burst").fx(fx::SPARKLES).fx_data([s.like_burst as f32, 14.0, 6.0, 0.0]).fx_bleed(36.0).absolute(0.0, 0.0).w_full().h_full().radius(ctl_r),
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
            let triad = if is_cur && stay < 0.999 { triad_row.offset(0.0, (1.0 - stay) * 14.0).scale(0.97 + 0.03 * stay) } else { triad_row };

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

        let mut carousel =
            el().key("hm-mobile-carousel").w(page_w).h(stage_box_h).clip_rounded(0.0).transition(Transition::none()).on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
                match d.phase {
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
        let mut orb_btn =
            row().key("hero-go").role("button").label(S::Listen.get(lang)).w(98.0).h(98.0).radius(49.0).center().cursor(Cursor::Pointer).glow_press(49.0).on_press(go);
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
        let subtitle = selected_wheel.map(|w| w.description.as_str()).filter(|d| !d.is_empty()).unwrap_or(match lang {
            crate::i18n::Lang::Ru => "Бесконечный поток под ваш вкус",
            crate::i18n::Lang::En => "Endless mix tuned to your taste",
        });
        let title_el = label(mood_name, TextStyle::new(32.0, 780.0).family(th::SANS).tracking(-0.8).lh(38.0), th::text()).align(Align::Center).max_lines(2);
        let sub_el = label(subtitle.to_owned(), TextStyle::new(13.5, 480.0).family(th::SANS).lh(18.0), th::text2()).align(Align::Center).max_lines(2);
        hero = hero.child(recede_el(orb_btn, stay, -8.0)).child(recede_el(title_el, stay, 6.0).mt(22.0)).child(recede_el(sub_el, stay, 10.0).mt(6.0));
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
            let icon_slot = row().w(base_ic + 10.0).h(base_ic + 10.0).center().child(icon_el);

            let item_a = (edge_op * (0.55 + 0.45 * focus) * stay).clamp(0.0, 1.0);
            let d_low = w.description.to_lowercase();
            let show_desc = !is_shake && !w.description.is_empty() && (d_low.contains("артист") || d_low.contains("artist"));
            let mut txt = col().w(item_w).px(6.0).gap(2.0).items_center();
            if show_desc {
                txt = txt.child(label(w.description.clone(), desc_style, th::text().alpha(0.66 * item_a)).align(Align::Center).truncate().max_w(item_w - 10.0));
            }
            let name_col = if is_shake { accent_yellow.alpha(item_a) } else { th::text().alpha((0.86 + 0.14 * focus) * item_a) };
            txt = txt.child(label(w.name.clone(), name_style, name_col).w(item_w - 10.0).max_w(item_w - 10.0).wrap().align(Align::Center).max_lines(3));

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
                .child(col().w(item_w).gap(6.0).items_center().child(icon_slot).child(txt));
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

    let mut foreground = col().key("hm-mobile-body").absolute(0.0, 0.0).w(page_w).h(stage_h).pt(top_pad).pb(bot_pad).items_center().transition(Transition::none()).child(hero);
    if hl.show_waves {
        foreground = foreground.child(wave_strip);
    }

    let mut root = el().key("garden").w_full().h(stage_h).transition(Transition::none()).child(aura);
    if fx::glass_enabled() {
        root = root.child(kit::snapshot().key("hm-snap"));
    }
    root.child(foreground)
}
