//! Minimal floating popover panel for Now Playing look (lyrics, effects, and backdrop).

use rune::{Cursor, El, Transition, col, el, icon, row};

use super::{EDGE, Entry, PAD};
use crate::app::State;
use crate::i18n::S;
use crate::store::{BackdropLook, LyricLook, StageLook};
use crate::theme as th;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, label},
    np, settings,
};

const STAGE_MIN: f32 = 280.0;
const STAGE_MAX: f32 = 388.0;
const STAGE_ROW: f32 = 34.0;
const PICK_W: f32 = 144.0;
const PICK_H: f32 = 24.0;
const PICK_PAD: f32 = 2.0;
const PICK_SEG_MIN: f32 = 56.0;
const STAGE_CAPTION: f32 = 22.0;
const STAGE_HEAD: f32 = 34.0;
const STAGE_DIV: f32 = 9.0;
const STAGE_MARGIN: f32 = 2.0 * EDGE + 2.0 * PAD + 8.0;
const PICK_SPRING: rune::Spring = rune::Spring::new(0.34, 0.12);
const LYRIC_FACES: [&str; 3] = ["Commissioner", "Onest", "Cormorant"];

pub fn lyric_rows() -> [(S, [S; 3]); 2] {
    [(S::LyricSize, [S::SizeSmall, S::SizeMedium, S::SizeLarge]), (S::LyricAlign, [S::AlignLeft, S::AlignCenter, S::AlignRight])]
}

pub fn stage_value(s: &State, i: usize) -> u8 {
    let (look, ly) = (&s.settings.stage, &s.settings.lyric_look);
    [look.effects, ly.size, ly.align][i]
}

pub fn set_stage_value(s: &mut State, i: usize, v: u8) {
    let (l, ly) = (&mut s.settings.stage, &mut s.settings.lyric_look);
    match i {
        0 => l.effects = v,
        1 => ly.size = v,
        _ => ly.align = v,
    }
    s.mark_settings_dirty();
}

pub fn look_changed(s: &State) -> bool {
    let bd_rest = BackdropLook { rev: s.settings.backdrop.rev, ..Default::default() };
    s.settings.stage != StageLook::default() || s.settings.lyric_look != LyricLook::default() || s.settings.backdrop != bd_rest
}

pub fn reset_look(s: &mut State) {
    s.settings.stage = StageLook::default();
    s.settings.lyric_look = LyricLook::default();
    if s.settings.backdrop.on {
        s.drop_backdrop();
    }
    s.settings.backdrop = BackdropLook { rev: s.settings.backdrop.rev, ..Default::default() };
    s.mark_settings_dirty();
}

#[derive(Clone, Copy)]
enum Face {
    Word,
    Size,
    Align,
    Font,
}

fn face(f: Face, j: usize, name: &str, on: bool) -> El {
    let mobile = kit::is_mobile();
    let ink = if on { th::text() } else { th::text2() };
    match f {
        Face::Word => label(
            name.to_owned(),
            rune::TextStyle::new(if mobile { 13.5 } else { 11.5 }, if on { 600.0 } else { 440.0 }).family(th::SANS).lh(if mobile { 17.0 } else { 15.0 }),
            ink,
        )
        .truncate(),
        Face::Size => {
            let px = if mobile { [13.0, 16.0, 19.5][j.min(2)] } else { [10.5, 13.0, 16.0][j.min(2)] };
            label("Aa".to_owned(), rune::TextStyle::new(px, 620.0).family(th::SANS).lh(if mobile { 22.0 } else { 18.0 }), ink)
        }
        Face::Font => {
            let mut st = th::lyric_face(th::LYRIC_CARD, j as u8);
            st.size *= if mobile { 0.78 } else { 0.62 };
            st.line_height = if mobile { 24.0 } else { 20.0 };
            label(if mobile { name.to_owned() } else { "Aa".to_owned() }, st, ink).truncate()
        }
        Face::Align => {
            let w_full = if mobile { 18.0 } else { 14.0 };
            let bars = col().w(w_full).gap(if mobile { 3.0 } else { 2.0 });
            let bars = match j {
                0 => bars.items_start(),
                1 => bars.items_center(),
                _ => bars.items_end(),
            };
            let lens = if mobile { [18.0, 11.0, 14.5] } else { [14.0, 8.0, 11.0] };
            let bh = if mobile { 2.2 } else { 1.8 };
            bars.children(lens.map(|w| el().w(w).h(bh).radius(bh * 0.5).fill(ink)))
        }
    }
}

fn pick_cell_h() -> f32 {
    if kit::is_mobile() { 36.0 } else { PICK_H - 2.0 * PICK_PAD }
}

fn pick_pad() -> f32 {
    if kit::is_mobile() { 3.0 } else { PICK_PAD }
}

fn pick_lines(width: f32, n: usize) -> usize {
    let min_seg = if kit::is_mobile() { 82.0 } else { PICK_SEG_MIN };
    if (width - 2.0 * pick_pad()) / n.max(1) as f32 >= min_seg { 1 } else { 2 }
}

fn pick_h(width: f32, n: usize) -> f32 {
    pick_lines(width, n) as f32 * pick_cell_h() + 2.0 * pick_pad()
}

fn picker(key: &str, width: f32, names: &[&str], current: usize, look: Face, i: usize, set: fn(&mut State, usize, usize)) -> El {
    let mobile = kit::is_mobile();
    let pad = pick_pad();
    let cell = pick_cell_h();
    let n = names.len().max(1);
    let per = if matches!(look, Face::Word) { n.div_ceil(pick_lines(width, n)) } else { n };
    let lines = n.div_ceil(per);
    let seg = (width - 2.0 * pad) / per as f32;
    let height = lines as f32 * cell + 2.0 * pad;
    let at = current.min(n - 1);
    let inner_r = if lines == 1 {
        cell * 0.5
    } else if mobile {
        12.0
    } else {
        8.0
    };
    let outer_r = if lines == 1 {
        height * 0.5
    } else if mobile {
        16.0
    } else {
        11.0
    };
    let thumb_fill = if th::light() { th::rgb(0xffffff) } else { th::rgba(0xffffff, 0.14) };
    let thumb = el()
        .key(format!("{key}-thumb"))
        .absolute(pad + (at % per) as f32 * seg, pad + (at / per) as f32 * cell)
        .w(seg)
        .h(cell)
        .radius(inner_r)
        .continuous_corners()
        .fill(thumb_fill)
        .border(1.0, th::glass_border())
        .motion(PICK_SPRING);
    let mut choices = col().absolute(pad, pad).w(width - 2.0 * pad).h(height - 2.0 * pad);
    let mut line = row().w_full().h(cell);
    for (j, &name) in names.iter().enumerate() {
        let on = at == j;
        let mut c = row()
            .key(format!("{key}-{j}"))
            .role("radio")
            .label(name)
            .checked(on)
            .w(seg)
            .h_full()
            .px(if mobile { 6.0 } else { 3.0 })
            .radius(inner_r)
            .center()
            .cursor(Cursor::Pointer)
            .hov(th::veil(if on { 0.0 } else { 0.045 }))
            .on_press(move |s: &mut State| set(s, i, j))
            .child(face(look, j, name, on));
        if !matches!(look, Face::Word) {
            c = c.help(name);
        }
        line = line.child(c);
        if (j + 1) % per == 0 || j + 1 == names.len() {
            choices = choices.child(line);
            line = row().w_full().h(cell);
        }
    }
    el().key(key.to_owned()).w(width).h(height).radius(outer_r).continuous_corners().fill(th::glass_fill()).border(1.0, th::glass_border()).child(thumb).child(choices)
}

fn mini_switch(key: &str, on: bool, accent: rune::Color, name: &str, toggle: fn(&mut State)) -> El {
    let mobile = kit::is_mobile();
    let w = if mobile { 48.0 } else { 34.0 };
    let h = if mobile { 28.0 } else { 20.0 };
    let knob = if mobile { 22.0 } else { 14.0 };
    let pad = (h - knob) * 0.5;
    let x = if on { w - knob - pad } else { pad };
    let track = if on { accent } else { th::veil(0.16) };
    let dot = th::rgb(0xffffff);
    el().key(key.to_owned())
        .role("switch")
        .label(name)
        .checked(on)
        .w(w)
        .h(h)
        .radius(h * 0.5)
        .fill(track)
        .cursor(Cursor::Pointer)
        .glow_press(h * 0.5)
        .on_press(toggle)
        .child(el().key(format!("{key}-knob")).absolute(x, pad).w(knob).h(knob).radius(knob * 0.5).fill(dot).motion(PICK_SPRING))
}

fn inline_btn(key: &str, text: &str) -> El {
    let mobile = kit::is_mobile();
    let h = if mobile { 36.0 } else { 28.0 };
    let r = h * 0.5;
    row()
        .key(key.to_owned())
        .role("button")
        .label(text)
        .h(h)
        .px(if mobile { 15.0 } else { 11.0 })
        .radius(r)
        .center()
        .fill(th::glass_fill())
        .border(1.0, th::glass_border())
        .cursor(Cursor::Pointer)
        .hov(th::glass_hover())
        .glow_press(r)
        .child(label(text.to_owned(), if mobile { rune::TextStyle::new(14.0, 560.0).family(th::SANS).lh(18.0) } else { th::SMALL }, th::text()))
}

fn row_label_style() -> rune::TextStyle {
    if kit::is_mobile() { rune::TextStyle::new(15.5, 500.0).family(th::SANS).lh(20.0) } else { th::BODY }
}

fn look_row(name: &str, control: El) -> (El, f32) {
    let mobile = kit::is_mobile();
    let rh = if mobile { 48.0 } else { STAGE_ROW };
    (row().w_full().h(rh).pl(10.0).pr(8.0).gap(12.0).items_center().child(label(name.to_owned(), row_label_style(), th::text()).truncate().grow(1.0).min_w(0.0)).child(control), rh)
}

fn look_row_below(name: &str, control: El, ctl_h: f32) -> (El, f32) {
    let mobile = kit::is_mobile();
    let top_h = if mobile { 30.0 } else { 24.0 };
    let pad_b = if mobile { 12.0 } else { 8.0 };
    let h = top_h + ctl_h + pad_b;
    (col().w_full().h(h).pl(10.0).pr(8.0).child(row().w_full().h(top_h).items_center().child(label(name.to_owned(), row_label_style(), th::text()).truncate())).child(control), h)
}

fn look_section(key: &str, caption: &str, rows: Vec<(El, f32)>) -> (El, f32) {
    let mobile = kit::is_mobile();
    let cap_h = if mobile { 28.0 } else { STAGE_CAPTION };
    let cap_el = if mobile { label(caption.to_owned(), rune::TextStyle::new(13.0, 620.0).family(th::SANS).lh(16.0), th::text3()) } else { kit::caps(caption, th::text3()) };
    let mut body = col().key(key.to_owned()).w_full().child(row().w_full().h(cap_h).pl(10.0).pb(4.0).items_end().child(cap_el));
    let mut h = cap_h;
    for (r, rh) in rows {
        body = body.child(r);
        h += rh;
    }
    (body.h(h), h)
}

fn section_divider() -> (El, f32) {
    (row().w_full().h(STAGE_DIV).px(8.0).items_center().child(el().w_full().h(1.0).fill(th::hairline())), STAGE_DIV)
}

fn set_look(s: &mut State, i: usize, v: usize) {
    set_stage_value(s, i, v as u8);
}

fn set_face(s: &mut State, _: usize, v: usize) {
    s.settings.lyric_look.font = v as u8;
    s.mark_settings_dirty();
}

fn set_effect(s: &mut State, _: usize, v: usize) {
    s.settings.backdrop.effect = v as u8;
    s.mark_settings_dirty();
}

fn toggle_effects(s: &mut State) {
    s.settings.stage.effects = u8::from(s.settings.stage.effects == 0);
    s.mark_settings_dirty();
}

fn toggle_waveform(s: &mut State) {
    s.settings.stage.waveform = !s.settings.stage.waveform;
    s.mark_settings_dirty();
}

fn look_text(s: &State, full_w: f32) -> (El, f32) {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let mut rows = Vec::new();
    if mobile {
        let h_face = pick_cell_h() + 2.0 * pick_pad();
        rows.push(look_row_below(S::LyricFace.get(lang), picker("sl-face", full_w, &LYRIC_FACES, usize::from(s.settings.lyric_look.font), Face::Font, 0, set_face), h_face));
        for (k, (name, opts)) in lyric_rows().into_iter().enumerate() {
            let i = 1 + k;
            let names = opts.map(|o| o.get(lang));
            let look = match i {
                1 => Face::Size,
                2 => Face::Align,
                _ => Face::Word,
            };
            rows.push(look_row_below(name.get(lang), picker(&format!("sl-{i}"), full_w, &names, usize::from(stage_value(s, i)), look, i, set_look), h_face));
        }
    } else {
        rows.push(look_row(S::LyricFace.get(lang), picker("sl-face", PICK_W, &LYRIC_FACES, usize::from(s.settings.lyric_look.font), Face::Font, 0, set_face)));
        for (k, (name, opts)) in lyric_rows().into_iter().enumerate() {
            let i = 1 + k;
            let names = opts.map(|o| o.get(lang));
            let look = match i {
                1 => Face::Size,
                2 => Face::Align,
                _ => Face::Word,
            };
            rows.push(look_row(name.get(lang), picker(&format!("sl-{i}"), PICK_W, &names, usize::from(stage_value(s, i)), look, i, set_look)));
        }
    }
    look_section("sl-text", S::LyricText.get(lang), rows)
}

fn look_back(s: &State, full_w: f32) -> (El, f32) {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let mut rows = vec![
        look_row(S::Effects.get(lang), mini_switch("sl-0", s.settings.stage.effects > 0, s.pal().accent, S::Effects.get(lang), toggle_effects)),
        look_row(S::WaveformBars.get(lang), mini_switch("sl-waveform", s.settings.stage.waveform, s.pal().accent, S::WaveformBars.get(lang), toggle_waveform)),
    ];
    let bd = s.settings.backdrop;
    let pick = |key: &str, name: &str| inline_btn(key, name).on_press(|s: &mut State, tx: &mut rune::Tx| s.pick_backdrop(tx));
    let rm_sz = if mobile { 36.0 } else { 28.0 };
    let rm_r = rm_sz * 0.5;
    let picture = if bd.on {
        row().gap(6.0).items_center().child(pick("sl-bd-change", S::BdChange.get(lang))).child(
            row()
                .key("sl-bd-remove")
                .role("button")
                .label(S::BdRemove.get(lang))
                .help(S::BdRemove.get(lang))
                .w(rm_sz)
                .h(rm_sz)
                .radius(rm_r)
                .center()
                .fill(th::glass_fill())
                .border(1.0, th::glass_border())
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .glow_press(rm_r)
                .on_press(|s: &mut State| s.drop_backdrop())
                .child(icon(&icons::CLOSE, if mobile { 15.0 } else { 12.0 }).color(th::text2())),
        )
    } else {
        pick("sl-bd-pick", S::BdPick.get(lang))
    };
    rows.push(look_row(S::BdPicture.get(lang), picture));
    if bd.on {
        let lw = if mobile { (full_w * 0.52).clamp(140.0, 200.0) } else { PICK_W - 4.0 };
        rows.push(look_row(
            S::BdBlur.get(lang),
            settings::level_w("sl-bd-blur", bd.blur, lw, |s, f| {
                s.settings.backdrop.blur = f;
                s.mark_settings_dirty();
            })
            .mr(2.0),
        ));
        rows.push(look_row(
            S::BdDim.get(lang),
            settings::level_w("sl-bd-dim", bd.dim, lw, |s, f| {
                s.settings.backdrop.dim = f;
                s.mark_settings_dirty();
            })
            .mr(2.0),
        ));
        let names = crate::backdrop::EFFECTS.map(|e| e.get(lang));
        rows.push(look_row_below(S::BdEffect.get(lang), picker("sl-bd-effect", full_w, &names, usize::from(bd.effect), Face::Word, 0, set_effect), pick_h(full_w, names.len())));
    }
    look_section("sl-back", S::StageBack.get(lang), rows)
}

pub(super) fn stage_w(s: &State, w: f32, h: f32) -> f32 {
    let lang = s.lang;
    let (_, cover) = np::cover_span(s, w, h);
    // Measure all row labels + their inline controls so no label ever truncates (e.g. "Выравнивание").
    let pick_lbl_w = [S::LyricFace, S::LyricSize, S::LyricAlign].into_iter().map(|k| kit::measure_w(k.get(lang), th::BODY).ceil()).fold(0.0f32, f32::max);
    let sw_lbl_w = [S::Effects, S::WaveformBars].into_iter().map(|k| kit::measure_w(k.get(lang), th::BODY).ceil()).fold(0.0f32, f32::max);
    let pic_lbl_w = kit::measure_w(S::BdPicture.get(lang), th::BODY).ceil();
    let pic_btn_w = kit::measure_w(S::BdPick.get(lang), th::SMALL).max(kit::measure_w(S::BdChange.get(lang), th::SMALL)).ceil() + 28.0;
    let head_w = kit::measure_w(S::StageLook.get(lang), th::BODY_M).ceil() + kit::measure_w(S::StageReset.get(lang), th::SMALL).ceil() + 52.0;
    let chrome = 2.0 * PAD + 22.0 + 18.0; // card pad + row pad + comfortable label-to-control gap
    let needed = (pick_lbl_w + PICK_W + chrome).max(sw_lbl_w + 40.0 + chrome).max(pic_lbl_w + pic_btn_w + chrome).max(head_w + 2.0 * PAD);
    cover.max(needed).clamp(STAGE_MIN, STAGE_MAX).min((w - 2.0 * EDGE).max(STAGE_MIN))
}

pub(super) fn stage_entries(s: &State, pw: f32, win_h: f32) -> Vec<Entry> {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let changed = look_changed(s);
    let head_h = if mobile { 44.0 } else { STAGE_HEAD };
    let full_w = if mobile { (s.win_w.get() - 38.0).clamp(240.0, 420.0) } else { (pw - 2.0 * PAD - 18.0).max(PICK_W) };
    let reset = changed.then(|| {
        let r = if mobile { 10.0 } else { 7.0 };
        row()
            .key("sl-reset")
            .role("button")
            .label(S::StageReset.get(lang))
            .h(if mobile { 32.0 } else { 24.0 })
            .px(if mobile { 12.0 } else { 8.0 })
            .radius(r)
            .center()
            .fill(if mobile { th::veil(0.08) } else { rune::Color::TRANSPARENT })
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(r)
            .transition(Transition::none())
            .on_press(reset_look)
            .child(label(S::StageReset.get(lang).to_owned(), if mobile { rune::TextStyle::new(13.5, 560.0).family(th::SANS).lh(17.0) } else { th::SMALL }, th::text2()))
    });
    let head = row()
        .w_full()
        .h(head_h)
        .pl(10.0)
        .pr(6.0)
        .gap(8.0)
        .items_center()
        .child(
            label(S::StageLook.get(lang).to_owned(), if mobile { rune::TextStyle::new(18.5, 720.0).family(th::SANS).lh(23.0) } else { th::BODY_M }, th::text())
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .children(reset);
    let (div_top, div_top_h) = section_divider();
    let (text, text_h) = look_text(s, full_w);
    let (div_mid, div_mid_h) = section_divider();
    let (back, back_h) = look_back(s, full_w);
    let body_h = div_top_h + text_h + div_mid_h + back_h + 2.0;
    let room = (win_h - STAGE_MARGIN - head_h).max(160.0);
    let body = col().w_full().pb(if mobile { 16.0 } else { 2.0 }).child(div_top).child(text).child(div_mid).child(back);
    if mobile {
        return vec![Entry::Block(head, head_h), Entry::Block(body, body_h + 72.0)];
    }
    if body_h <= room {
        return vec![Entry::Block(head, head_h), Entry::Block(body.h(body_h), body_h)];
    }
    let scroll = col().key("sl-scroll").w_full().h(room).scroll(rune::ScrollSpec { stick_bottom: false }).child(body);
    vec![Entry::Block(head, head_h), Entry::Block(scroll, room)]
}
