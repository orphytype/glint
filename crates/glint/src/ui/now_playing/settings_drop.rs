use rune::{Cursor, El, TextStyle, Transition, col, el, icon, row};

use super::layout::TITLE_H_PAD;
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::store::PlayerLayout;
use crate::theme as th;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, TITLE_H, label},
    menu,
};

pub const BTN_S: f32 = 38.0;
const BTN_GAP: f32 = 8.0;
const DROP_GAP: f32 = 8.0;
const CARD_W: f32 = 356.0;
const CARD_R: f32 = 20.0;
const PAD_X: f32 = 16.0;
const TRAY_W: f32 = 194.0;
const TRAY_H: f32 = 36.0;
const TRAY_PAD: f32 = 3.0;
const TRAY_SPRING: rune::Spring = rune::Spring::new(0.28, 0.12);
const LYRIC_FACES: [&str; 2] = ["Onest", "Cormorant"];

fn btn_origin(lead: f32) -> (f32, f32) {
    let x = 16.0 + lead + BTN_S + BTN_GAP;
    let y = (kit::safe_top() + ((TITLE_H - BTN_S) * 0.5).max(TITLE_H_PAD)).round();
    (x, y)
}

pub fn look_button(s: &State, lead: f32, t: f32, interactive: bool) -> El {
    let t = t.clamp(0.0, 1.0);
    let open = s.np_settings_open;
    let (bx, by) = btn_origin(lead);
    let r = BTN_S * 0.5;
    let kind = if open { crate::fx::SurfaceGlass::FrostedActive } else { crate::fx::SurfaceGlass::FrostedPill };
    let mut btn = row()
        .key("np-look-btn")
        .role("button")
        .label(S::PlayerSettings.get(s.lang))
        .help(S::PlayerSettings.get(s.lang))
        .checked(open)
        .absolute(bx, by)
        .w(BTN_S)
        .h(BTN_S)
        .radius(r)
        .offset(0.0, -(1.0 - t) * 10.0)
        .center()
        .no_window_drag()
        .transition(Transition::none())
        .motion(rune::Spring::NONE);
    if t < 0.999 {
        btn = btn.opacity(t);
    }
    let ic = if open { &icons::NAV_SETTINGS_ON } else { &icons::NAV_SETTINGS };
    btn = btn
        .child(crate::ui::design::surface_glass_layer(kind, r, if open { 0.32 } else { 0.0 }, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .child(icon(ic, 16.5).color(th::text().alpha(if open { 1.0 } else { 0.92 })));
    if interactive {
        btn = btn.cursor(Cursor::Pointer).glow_press(r).on_press(|s: &mut State| s.toggle_np_settings());
    }
    btn
}

pub fn source_header_pill(s: &State, lead: f32, t: f32, interactive: bool, win_w: f32) -> Option<El> {
    let from = s.playing_from.as_ref()?;
    let track = s.current()?;
    let t = t.clamp(0.0, 1.0);
    if t <= 0.005 {
        return None;
    }
    let (bx, by) = btn_origin(lead);
    let sx = bx + BTN_S + 10.0;
    let max_w = (win_w - sx - 160.0).clamp(110.0, 320.0);
    let src_text = from.line_for_track(s.lang, Some(track));
    let src_style = TextStyle::new(13.0, 520.0).family(th::SANS).lh(16.0);
    let glyph = kit::source_glyph(from, th::text2(), 14.0);
    let r = BTN_S * 0.5;
    let mut pill = row()
        .key("np-source")
        .absolute(sx, by)
        .h(BTN_S)
        .max_w(max_w)
        .pl(12.0)
        .pr(14.0)
        .gap(7.0)
        .radius(r)
        .continuous_corners()
        .items_center()
        .no_window_drag()
        .offset(0.0, -(1.0 - t) * 10.0)
        .transition(Transition::none())
        .motion(rune::Spring::NONE);
    if t < 0.999 {
        pill = pill.opacity(t);
    }
    pill = pill
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::FrostedPill, r, 0.0, false))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
        .child(glyph)
        .child(label(src_text.clone(), src_style, th::text().alpha(0.90)).truncate().min_w(0.0));
    if let Some(target) = from.page.clone().or_else(|| from.wave.then(|| s.wave_source_page()).flatten())
        && interactive
    {
        pill = pill.role("link").label(src_text).cursor(Cursor::Pointer).glow_press(r).on_press(move |s: &mut State| {
            s.set_np(false);
            s.go(target.clone());
        });
    }
    Some(pill)
}

fn section_label(text: &str) -> El {
    row().w_full().pb(2.0).items_center().child(kit::caps(text, th::text3()))
}

fn inline_row(name: &str, control: El) -> El {
    row().w_full().h(42.0).gap(12.0).items_center().child(label(name.to_owned(), th::BODY, th::text()).truncate().grow(1.0).min_w(0.0)).child(control)
}

fn layout_tray(current: PlayerLayout, lang: Lang) -> El {
    let items = [(PlayerLayout::Focus, S::PlayerLayoutStandard.get(lang)), (PlayerLayout::Standard, S::PlayerLayoutClassic.get(lang))];
    let at = items.iter().position(|(l, _)| *l == current).unwrap_or(0);
    let tray_w = CARD_W - 2.0 * PAD_X;
    let inner_w = tray_w - 2.0 * TRAY_PAD;
    let inner_h = 38.0 - 2.0 * TRAY_PAD;
    let seg = inner_w / 2.0;
    let outer_r = 19.0;
    let inner_r = inner_h * 0.5;
    let thumb = el()
        .key("np-drop-layout-thumb")
        .absolute(TRAY_PAD + at as f32 * seg, TRAY_PAD)
        .w(seg)
        .h(inner_h)
        .radius(inner_r)
        .continuous_corners()
        .motion(TRAY_SPRING)
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::ControlActive, inner_r, 0.22, false));
    let mut line = row().absolute(TRAY_PAD, TRAY_PAD).w(inner_w).h(inner_h);
    for (idx, (layout, name)) in items.into_iter().enumerate() {
        let on = at == idx;
        line = line.child(
            row()
                .key(format!("np-drop-layout-{idx}"))
                .role("radio")
                .label(name)
                .checked(on)
                .w(seg)
                .h_full()
                .radius(inner_r)
                .center()
                .cursor(Cursor::Pointer)
                .hov(th::veil(if on { 0.0 } else { 0.045 }))
                .on_press(move |s: &mut State| {
                    s.settings.player_layout = layout;
                    s.mark_settings_dirty();
                })
                .child(kit::btn_text(name.to_owned(), TextStyle::new(14.0, if on { 600.0 } else { 480.0 }).family(th::SANS).lh(18.0), if on { th::text() } else { th::text2() })),
        );
    }
    el().key("np-drop-layout-tray")
        .w(tray_w)
        .h(38.0)
        .radius(outer_r)
        .continuous_corners()
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, outer_r, 0.06, false))
        .child(thumb)
        .child(line)
}

fn pill_tray<const N: usize>(key: &'static str, labels: [&str; N], current: usize, cell: impl Fn(usize, bool) -> El, set: impl Fn(&mut State, usize) + Clone + 'static) -> El {
    let at = current.min(N - 1);
    let inner_w = TRAY_W - 2.0 * TRAY_PAD;
    let inner_h = TRAY_H - 2.0 * TRAY_PAD;
    let seg = inner_w / N as f32;
    let outer_r = TRAY_H * 0.5;
    let inner_r = inner_h * 0.5;
    let thumb = el()
        .key(format!("{key}-thumb"))
        .absolute(TRAY_PAD + at as f32 * seg, TRAY_PAD)
        .w(seg)
        .h(inner_h)
        .radius(inner_r)
        .continuous_corners()
        .motion(TRAY_SPRING)
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::ControlActive, inner_r, 0.22, false));
    let mut line = row().absolute(TRAY_PAD, TRAY_PAD).w(inner_w).h(inner_h);
    for (j, &lbl) in labels.iter().enumerate() {
        let on = at == j;
        let set_j = set.clone();
        line = line.child(
            row()
                .key(format!("{key}-{j}"))
                .role("radio")
                .label(lbl)
                .help(lbl)
                .checked(on)
                .w(seg)
                .h_full()
                .radius(inner_r)
                .center()
                .cursor(Cursor::Pointer)
                .hov(th::veil(if on { 0.0 } else { 0.045 }))
                .on_press(move |s: &mut State| set_j(s, j))
                .child(cell(j, on)),
        );
    }
    el().key(key)
        .w(TRAY_W)
        .h(TRAY_H)
        .radius(outer_r)
        .continuous_corners()
        .child(crate::ui::design::surface_glass_layer(crate::fx::SurfaceGlass::Control, outer_r, 0.06, false))
        .child(thumb)
        .child(line)
}

fn font_picker(current: u8) -> El {
    pill_tray(
        "np-drop-font",
        LYRIC_FACES,
        usize::from(current.min(1)),
        |j, on| {
            let mut st = th::lyric_face(th::LYRIC_CARD, j as u8);
            st.size = if j == 1 { 14.5 } else { 12.5 };
            st.line_height = 16.0;
            st.weight = if on { 620.0 } else { 480.0 };
            kit::btn_text(LYRIC_FACES[j].to_owned(), st, if on { th::text() } else { th::text2() })
        },
        |s, j| {
            s.settings.lyric_look.font = j as u8;
            s.mark_settings_dirty();
        },
    )
}

fn size_picker(current: u8, lang: Lang) -> El {
    let labels = [S::SizeSmall.get(lang), S::SizeMedium.get(lang), S::SizeLarge.get(lang)];
    let sizes = [11.0f32, 13.5, 16.5];
    pill_tray(
        "np-drop-size",
        labels,
        usize::from(current.min(2)),
        |j, on| kit::btn_text("Aa".to_owned(), TextStyle::new(sizes[j], if on { 660.0 } else { 520.0 }).family(th::SANS).lh(18.0), if on { th::text() } else { th::text2() }),
        |s, j| {
            s.settings.lyric_look.size = j as u8;
            s.mark_settings_dirty();
        },
    )
}

fn align_picker(current: u8, lang: Lang) -> El {
    let labels = [S::AlignLeft.get(lang), S::AlignCenter.get(lang), S::AlignRight.get(lang)];
    let lens = [14.0f32, 8.5, 11.5];
    pill_tray(
        "np-drop-align",
        labels,
        usize::from(current.min(2)),
        |j, on| {
            let ink = if on { th::text() } else { th::text2() };
            let bars = col().w(14.0).gap(2.2);
            let bars = match j {
                0 => bars.items_start(),
                1 => bars.items_center(),
                _ => bars.items_end(),
            };
            bars.children(lens.map(|w| el().w(w).h(1.8).radius(0.9).fill(ink)))
        },
        |s, j| {
            s.settings.lyric_look.align = j as u8;
            s.mark_settings_dirty();
        },
    )
}

fn reset_all(s: &mut State) {
    menu::reset_look(s);
    s.settings.player_layout = PlayerLayout::Focus;
    s.mark_settings_dirty();
}

pub fn droplet_menu(s: &State, lead: f32, win_w: f32, win_h: f32) -> El {
    let t = if s.headless && s.np_settings_open && s.np_settings_pop.t == 0.0 { 1.0 } else { s.np_settings_pop.t.clamp(0.0, 1.0) };
    let e = 1.0 - (1.0 - t).powi(3);
    let lang = s.lang;
    let (_, by) = btn_origin(lead);
    let card_x = (16.0 + lead).min((win_w - CARD_W - 16.0).max(12.0));
    let card_y = by + BTN_S + DROP_GAP;
    let _ = win_h;

    let changed = menu::look_changed(s) || s.settings.player_layout != PlayerLayout::Focus;
    let reset = changed.then(|| {
        row()
            .key("np-drop-reset")
            .role("button")
            .label(S::StageReset.get(lang))
            .help(S::StageReset.get(lang))
            .w(28.0)
            .h(28.0)
            .radius(14.0)
            .continuous_corners()
            .center()
            .fill(th::glass_fill())
            .hov(th::glass_hover())
            .press(th::glass_press())
            .cursor(Cursor::Pointer)
            .on_press(reset_all)
            .child(icon(&icons::RESET, 13.5).color(th::text2()))
    });
    let head = row()
        .w_full()
        .h(50.0)
        .pl(PAD_X)
        .pr(12.0)
        .gap(8.0)
        .items_center()
        .child(label(S::PlayerSettings.get(lang).to_owned(), TextStyle::new(16.0, 640.0).family(th::SANS).lh(20.0), th::text()).truncate().grow(1.0).min_w(0.0))
        .children(reset);

    let screen_section = col().w_full().gap(8.0).child(section_label(S::SetPlayerScreen.get(lang))).child(layout_tray(s.settings.player_layout, lang));

    let lyrics_section = col()
        .w_full()
        .gap(2.0)
        .child(section_label(S::LyricText.get(lang)))
        .child(inline_row(S::LyricsFont.get(lang), font_picker(s.settings.lyric_look.font)))
        .child(inline_row(S::LyricSize.get(lang), size_picker(s.settings.lyric_look.size, lang)))
        .child(inline_row(S::LyricAlign.get(lang), align_picker(s.settings.lyric_look.align, lang)));

    let body = col().w_full().px(PAD_X).pt(2.0).pb(16.0).gap(18.0).child(screen_section).child(lyrics_section);

    let (sy, sblur, shadow_col) = th::surface_shadow(4, e);
    let card = el()
        .key("np-drop-card")
        .w(CARD_W)
        .radius(CARD_R)
        .continuous_corners()
        .shadow(sy, sblur, shadow_col)
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .child(crate::ui::design::surface_glass_alpha(crate::fx::SurfaceGlass::FrostedCard, CARD_R, 0.0, e))
        .child(if e < 0.999 { col().w_full().opacity(e).child(head).child(body) } else { col().w_full().child(head).child(body) })
        .on_press(|_s: &mut State| {})
        .on_secondary_press(|_s: &mut State, _, _| {});

    let holder = el().key("np-drop-holder").absolute(card_x, card_y).w(CARD_W).offset(0.0, -(1.0 - e) * 8.0).transition(Transition::none()).motion(rune::Spring::NONE).child(card);

    el().key("np-drop-layer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .child(
            el().key("np-drop-scrim")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(|s: &mut State| s.np_settings_open = false)
                .on_secondary_press(|s: &mut State, _, _| s.np_settings_open = false),
        )
        .child(holder)
}
