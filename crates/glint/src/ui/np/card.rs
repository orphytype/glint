//! Floating liquid-glass card stage layout for Now Playing.

use crate::fx::{self, Glass};
use rune::{Align, Cursor, El, TextStyle, Transition, col, el, icon, row};

use super::icons as np_icons;
use super::layout::{
    CARD_LOWER, CARD_LOWER_TIGHT, CARD_PAD, CARD_R, PILL_BTN, PILL_GLYPH, PLAY_BTN, PLAY_GLYPH, SIDE_BTN, SIDE_GLYPH, SKIP_BTN, SKIP_GLYPH, StageCtx, bar_accent, ease_out,
    panel_toggle,
};
use crate::app::{NpTab, Page, State};
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme as th;
use crate::ui::dock;
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};

pub(super) fn card_stage(ctx: StageCtx<'_>) -> El {
    let StageCtx { s, t, full_title, lang, light, tab, mobile, tight_h, tight_w, x, side, cover_h, top, seed, come, c_body, front, settled, slide, repeat_icon, vol_icon, .. } =
        ctx;
    // ---- Floating liquid-glass Card layout (optional) --------------------------------------
    let inner_close = x < 72.0 || tight_h;
    let card_pad = if tight_w { 16.0 } else { CARD_PAD };
    let lower_h = if tight_h { CARD_LOWER_TIGHT } else { CARD_LOWER };
    let card_h = (cover_h + lower_h).round();
    let ctl = (side - 2.0 * card_pad).max(196.0);

    let title_style =
        if tight_h { TextStyle::new(19.5, 700.0).family(th::SANS).tracking(-0.3).lh(24.0) } else { TextStyle::new(21.0, 700.0).family(th::SANS).tracking(-0.35).lh(26.0) };
    let art_style = TextStyle::new(13.5, 500.0).family(th::SANS).lh(18.0);
    let album_id = t.albums.first().map(|a| a.id.clone());
    let mut title_btn = row()
        .key("np-title-link")
        .max_w(ctl)
        .px(10.0)
        .py(2.0)
        .radius(10.0)
        .center()
        .transition(Transition::none())
        .child(label(full_title.clone(), title_style, th::text()).truncate().align(Align::Center).max_w(ctl - 20.0));
    if let Some(id) = album_id {
        title_btn = title_btn
            .role("link")
            .label(full_title.as_str())
            .help(S::GoToAlbum.get(lang))
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .on_press(move |s: &mut State| s.go(Page::Album(id.clone())))
            .glow_press(10.0);
    }
    let artist_el = if t.artists.is_empty() {
        el().h(18.0)
    } else {
        let raw_w = kit::measure_w(&t.artists_line(), art_style).ceil() + 4.0;
        let art_w = raw_w.min(ctl);
        row().w(ctl).h(18.0).center().child(kit::artists_row_in_width(s, &t.artists, art_style, false, "np-art", th::text().alpha(0.66), art_w, true))
    };
    let title_h = if tight_h { 28.0 } else { 30.0 };
    let info = col()
        .key("np-info")
        .w(ctl)
        .gap(if tight_h { 2.0 } else { 3.0 })
        .items_center()
        .child(row().w(ctl).h(title_h).center().child(kit::roll("np-title", &full_title, row().w(ctl).center().child(title_btn))))
        .child(row().w(ctl).h(18.0).center().child(kit::roll("np-artist", &t.artists_line(), artist_el)));

    let seek_h = if tight_h { 20.0 } else { 22.0 };
    let seek_bar = row().w(ctl).mt(if tight_h { 6.0 } else { 10.0 }).instant_changes().child(dock::seek_bars_tinted(s, "seek", seed, ctl, seek_h, false, 1.0, Some(bar_accent(s))));
    let time_style = TextStyle::new(11.5, 500.0).family(th::SANS).tracking(0.15).lh(15.0).features("'tnum' 1");
    let times = row()
        .w(ctl)
        .h(if tight_h { 15.0 } else { 16.0 })
        .mt(if tight_h { 1.0 } else { 2.0 })
        .items_center()
        .child(label("0:00", time_style, th::text3()).live_text(&s.lives.clock).w(52.0))
        .child(row().grow(1.0).h_full())
        .child(label("-0:00", time_style, th::text3()).live_text(&s.lives.remaining).w(52.0).align(Align::End));

    let play_btn = if tight_h {
        48.0
    } else if mobile {
        56.0
    } else {
        PLAY_BTN + 2.0
    };
    let play_glyph = if tight_h {
        22.0
    } else if mobile {
        26.0
    } else {
        PLAY_GLYPH + 2.0
    };
    let skip_btn = if tight_h {
        38.0
    } else if mobile {
        44.0
    } else {
        SKIP_BTN + 2.0
    };
    let skip_glyph = if tight_h {
        22.0
    } else if mobile {
        25.0
    } else {
        SKIP_GLYPH + 2.0
    };
    let side_btn = if tight_h {
        36.0
    } else if mobile {
        40.0
    } else {
        SIDE_BTN + 2.0
    };
    let side_glyph = if tight_h {
        19.0
    } else if mobile {
        21.0
    } else {
        SIDE_GLYPH + 1.5
    };
    let bad = t.clone();
    let disliked = s.is_disliked(&t.id);
    let dislike_col = if disliked { th::rgb(0xef5350) } else { th::text().alpha(0.90) };
    let dislike_btn = kit::quiet_btn("np-dislike", &np_icons::DISLIKE, side_glyph, side_btn, dislike_col, S::Dislike.get(lang))
        .checked(disliked)
        .on_press(move |s: &mut State| s.toggle_dislike(&bad));
    let transport = row()
        .w(ctl)
        .h(if tight_h { 46.0 } else { 52.0 })
        .mt(if tight_h { 6.0 } else { 9.0 })
        .items_center()
        .justify_between()
        .child(dislike_btn)
        .child(kit::skip_btn(s, false, "np-prev", &np_icons::PREV, skip_glyph, skip_btn, th::text()))
        .child(kit::np_play_btn(s, play_btn, play_glyph))
        .child(kit::skip_btn(s, true, "np-next", &np_icons::NEXT, skip_glyph, skip_btn, th::text()))
        .child(kit::np_like_button(s, t, side_btn, side_glyph));

    let vol_h = if tight_h { 24.0 } else { 26.0 };
    let vol_w = (ctl - 2.0 * vol_h - 14.0).max(96.0);
    let vol_row = row()
        .w(ctl)
        .h(vol_h)
        .mt(if tight_h { 6.0 } else { 9.0 })
        .gap(7.0)
        .items_center()
        .child(kit::quiet_btn("np-mute", vol_icon, 14.5, vol_h, th::text3(), S::Mute.get(lang)).on_wheel(dock::volume_wheel).on_press(State::toggle_mute))
        .child(dock::volume_slider(s, "np-vol", vol_w))
        .child(
            kit::quiet_btn("np-vol-hi", &np_icons::VOLUME, 14.5, vol_h, th::text3(), S::Volume.get(lang))
                .on_wheel(dock::volume_wheel)
                .on_press(|s: &mut State| s.set_volume(if s.player.volume < 0.99 { (s.player.volume + 0.15).min(1.0) } else { 1.0 })),
        );

    let pill_btn = if tight_h || tight_w {
        32.0
    } else if mobile {
        36.0
    } else {
        PILL_BTN + 2.0
    };
    let pill_glyph = if tight_h || tight_w {
        16.5
    } else if mobile {
        18.5
    } else {
        PILL_GLYPH + 1.5
    };
    let pill_h = pill_btn + 6.0;
    let lyrics_btn = if s.lyrics_missing() {
        kit::quiet_off("np-lyrics-btn", &np_icons::LYRICS, pill_glyph, pill_btn, S::NoLyricsShort.get(lang))
    } else {
        panel_toggle(tab, "np-lyrics-btn", &np_icons::LYRICS, pill_glyph, pill_btn, S::Lyrics.get(lang), NpTab::Lyrics)
    };
    let pill_fill = th::glass_fill();
    let pill_rim = th::glass_border();
    let utility_pill = row()
        .key("np-utility-pill")
        .h(pill_h)
        .px(3.0)
        .mt(if tight_h { 6.0 } else { 9.0 })
        .gap(if tight_w { 2.0 } else { 4.0 })
        .radius(pill_h * 0.5)
        .items_center()
        .fill(pill_fill)
        .border(1.0, pill_rim)
        .child(kit::quiet_toggle("np-shuffle", &np_icons::SHUFFLE, pill_glyph, pill_btn, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
        .child(kit::quiet_toggle("np-repeat", repeat_icon, pill_glyph, pill_btn, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()))
        .children((!mobile).then(|| dock::quality_btn_at(s, "np-quality", pill_btn, th::text2())))
        .child(lyrics_btn)
        .child(panel_toggle(tab, "np-queue-btn", &np_icons::QUEUE, pill_glyph, pill_btn, S::Queue.get(lang), NpTab::Queue))
        .child(
            kit::quiet_btn("np-more", &ui_icons::MORE_VERT, pill_glyph, pill_btn, th::text2(), S::More.get(lang))
                .on_press(|s: &mut State| s.open_player_menu(rune::PopupAnchor::Key("np-more".into()))),
        );

    let bot_r = (24.0 * (1.0 - c_body)).round();
    let top_r = (24.0 + (CARD_R - 24.0) * c_body).round();
    let cover_corners = [top_r, top_r, bot_r, bot_r];
    let feather = (cover_h * 0.40 * c_body).round();
    let open_scale = if mobile && !settled && come < 0.999 { 0.92 + 0.08 * ease_out(come) } else { 1.0 };
    let cov_scale = s.cover_scale.t.clamp(0.86, 1.04) * open_scale;
    let cover_slot = if front || mobile {
        let mut cov = kit::playing_cover_lg(s, t, side, cover_h, cover_corners, "np-cover-mark", settled, false).key("np-cover");
        if let Some(tpl) = t.cover_template().map(str::to_owned) {
            let title = full_title;
            let sub = t.artists_line();
            cov = cov.cursor(Cursor::Pointer).on_press(move |s: &mut State| {
                s.open_lightbox_one(tpl.clone(), title.clone(), sub.clone(), "np-cover", top_r);
            });
        }
        if feather > 1.0 {
            cov = cov.clip_fade(0.0, 0.0, 0.0, feather);
        }
        if (cov_scale - 1.0).abs() > 0.001 {
            cov = cov.scale(cov_scale);
        }
        if mobile { cov } else { cov.matched("np-cover").matched_in_place().matched_motion(th::FLIGHT) }
    } else {
        el().key("np-cover-gap").w(side).h(cover_h)
    };

    let card_shadow_col = th::rgba(0x000000, if light { 0.15 } else { 0.52 } * c_body);
    let card_glass = if fx::glass_enabled() {
        kit::glass_alpha(Glass::Card, CARD_R, c_body)
    } else {
        el().absolute(0.0, 0.0).w_full().h_full().radius(CARD_R).continuous_corners().fill(th::sheet_fill(c_body)).transition(Transition::none())
    };
    let cover_place = row().key("np-cover-place").absolute(0.0, 0.0).w(side).h(cover_h).justify_center().transition(Transition::none()).child(cover_slot);
    let smoke_hex = if light { 0xf5f5fa } else { 0x0c0c0d };
    let veil_y = (cover_h * 0.56).round();
    let veil_h = ((cover_h + 46.0) - veil_y).max(1.0);
    let mut veil = el()
        .key("np-card-veil")
        .absolute(0.0, veil_y)
        .w(side)
        .h(veil_h)
        .linear_gradient(
            std::f32::consts::PI,
            [
                (0.0, th::rgba(smoke_hex, 0.0)),
                (0.54, th::rgba(smoke_hex, if light { 0.34 } else { 0.40 })),
                (0.78, th::rgba(smoke_hex, if light { 0.14 } else { 0.16 })),
                (1.0, th::rgba(smoke_hex, 0.0)),
            ],
        )
        .transition(Transition::none());
    if c_body < 0.999 {
        veil = veil.opacity(c_body);
    }

    let badge_y = if tight_h { 12.0 } else { 14.0 };
    let mut inner_close_btn = inner_close.then(|| {
        let mut btn = row()
            .key("np-close-card")
            .role("button")
            .label(S::CollapsePlayer.get(lang))
            .help(S::CollapsePlayer.get(lang))
            .absolute(14.0, badge_y)
            .w(28.0)
            .h(28.0)
            .radius(14.0)
            .center()
            .no_window_drag()
            .shadow(4.0, 14.0, th::rgba(0x000000, 0.28 * c_body))
            .transition(Transition::none())
            .child(kit::glass_alpha(Glass::Chip, 14.0, c_body))
            .child(icon(&ui_icons::CHEVRON_DOWN, 15.0).color(th::rgba(0xffffff, 0.94 * c_body)));
        if c_body < 0.999 {
            btn = btn.offset(0.0, -(1.0 - c_body) * 8.0);
        }
        if front {
            btn = btn.cursor(Cursor::Pointer).hov(th::rgba(0xffffff, 0.14)).glow_press(14.0).on_press(|s: &mut State| s.set_np(false));
        }
        btn
    });
    let (top_scrim, source_badge) = if let Some(from) = &s.playing_from {
        let src_text = from.line_for_track(lang, Some(t));
        let src_style = TextStyle::new(12.5, 580.0).family(th::SANS).lh(16.0);
        let max_pw = if inner_close { (side - 104.0).clamp(92.0, 224.0) } else { (side - 36.0).clamp(112.0, 260.0) }.min((side - 12.0).max(80.0));
        let overhead = 9.0 + 14.0 + 6.0 + 12.0;
        let tw = kit::measure_w(&src_text, src_style).ceil().min((max_pw - overhead).max(0.0));
        let pw = (overhead + tw + 4.0).min(max_pw);
        let px = ((side - pw) * 0.5).round();
        let glyph = kit::source_glyph(from, th::rgba(0xffffff, 0.92 * c_body), 13.5);
        let page = from.page.clone();
        let mut pill = row()
            .key("np-source")
            .role(if page.is_some() { "link" } else { "note" })
            .label(src_text.as_str())
            .absolute(px, badge_y)
            .w(pw)
            .max_w(max_pw)
            .h(28.0)
            .pl(9.0)
            .pr(12.0)
            .gap(6.0)
            .radius(14.0)
            .items_center()
            .shadow(4.0, 14.0, th::rgba(0x000000, 0.28 * c_body))
            .transition(Transition::none())
            .child(kit::glass_alpha(Glass::Chip, 14.0, c_body))
            .child(glyph)
            .child(label(src_text, src_style, th::rgba(0xffffff, 0.94 * c_body)).truncate().grow(1.0).min_w(0.0));
        if c_body < 0.999 {
            pill = pill.offset(0.0, -(1.0 - c_body) * 8.0);
        }
        if front && let Some(pg) = page {
            pill = pill.cursor(Cursor::Pointer).hov(th::rgba(0xffffff, 0.14)).glow_press(14.0).on_press(move |s: &mut State| s.go(pg.clone()));
        }
        let scrim = el()
            .key("np-top-scrim")
            .absolute(0.0, 0.0)
            .w(side)
            .h(58.0)
            .corners([CARD_R, CARD_R, 0.0, 0.0])
            .continuous_corners()
            .linear_gradient(std::f32::consts::PI, [(0.0, th::rgba(0x000000, 0.30 * c_body)), (1.0, th::rgba(0x000000, 0.0))])
            .transition(Transition::none());
        (Some(scrim), Some(pill))
    } else if inner_close_btn.is_some() {
        let scrim = el()
            .key("np-top-scrim")
            .absolute(0.0, 0.0)
            .w(side)
            .h(58.0)
            .corners([CARD_R, CARD_R, 0.0, 0.0])
            .continuous_corners()
            .linear_gradient(std::f32::consts::PI, [(0.0, th::rgba(0x000000, 0.26 * c_body)), (1.0, th::rgba(0x000000, 0.0))])
            .transition(Transition::none());
        (Some(scrim), None)
    } else {
        (None, None)
    };

    let mut controls = col()
        .key("np-controls")
        .absolute(0.0, cover_h - if tight_h { 44.0 } else { 48.0 })
        .w(side)
        .px(card_pad)
        .items_center()
        .child(info)
        .child(seek_bar)
        .child(times)
        .child(transport)
        .child(vol_row)
        .child(utility_pill);
    if c_body < 0.999 {
        controls = controls.offset(0.0, (1.0 - c_body) * if front { 22.0 } else { 16.0 }).scale(0.975 + 0.025 * c_body).opacity(c_body);
    }
    let card_rim =
        el().key("np-card-rim").absolute(0.0, 0.0).w_full().h_full().radius(CARD_R).continuous_corners().border(1.0, th::sheet_border(c_body)).transition(Transition::none());
    el().key("np-left")
        .absolute(x, top)
        .w(side)
        .h(card_h)
        .radius(CARD_R)
        .continuous_corners()
        .shadow(18.0, 44.0, card_shadow_col)
        .transition(Transition::none())
        .animated_changes()
        .motion(slide)
        .child(card_glass)
        .child(cover_place)
        .children(top_scrim)
        .child(veil)
        .child(controls)
        .children(inner_close_btn.take())
        .children(source_badge)
        .child(card_rim)
}
