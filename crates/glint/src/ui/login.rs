use std::f32::consts::TAU;
use std::sync::OnceLock;

use rune::{Align, Color, Cursor, El, LineCap, Shape, TextStyle, Transition, Tx, canvas, col, el, icon, row, text_input};

use super::icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use crate::app::State;
use crate::brand_mark as mark;
use crate::i18n::{Lang, S};
use crate::theme as th;

fn arc_pts(c: [f32; 2], r: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    let n = (((a1 - a0).abs() * r) / 2.2).ceil().max(12.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn circle_pts(c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let n = ((TAU * r) / 2.2).ceil().max(32.0) as usize;
    (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

struct CachedMark {
    pebble: Vec<[f32; 2]>,
    glint: Vec<[f32; 2]>,
    bounds: [f32; 4],
}

fn cached_mark() -> &'static CachedMark {
    static MARK: OnceLock<CachedMark> = OnceLock::new();
    MARK.get_or_init(|| {
        let pebble = mark::pebble(128);
        let (top, bottom) = pebble.iter().fold((f32::MAX, f32::MIN), |(a, b), pt| (a.min(pt[1]), b.max(pt[1])));
        let (left, right) = pebble.iter().fold((f32::MAX, f32::MIN), |(a, b), pt| (a.min(pt[0]), b.max(pt[0])));
        CachedMark { pebble, glint: mark::glint(128), bounds: [top, bottom, left, right] }
    })
}

fn map_mark(pts: &[[f32; 2]], center: [f32; 2], side: f32) -> Vec<[f32; 2]> {
    let m = cached_mark();
    let [top, bottom, left, right] = m.bounds;
    let span = (bottom - top).max(right - left).max(1.0);
    let scale = (side * 0.86) / span;
    let mid = [(left + right) * 0.5, (top + bottom) * 0.5];
    pts.iter().map(|[x, y]| [center[0] + (x - mid[0]) * scale, center[1] + (y - mid[1]) * scale]).collect()
}

fn brand_mark(side: f32) -> El {
    let m = cached_mark();
    let c = [side * 0.5, side * 0.5];
    let shape = Shape::new().fill(map_mark(&m.pebble, c, side), th::solid()).fill(map_mark(&m.glint, c, side), th::on_solid()).view_box(side, side);
    canvas(shape).w(side).h(side).transition(Transition::none())
}

fn login_illustration(w: f32, h: f32, accent: Color, light: bool) -> El {
    let base_w = 212.0f32;
    let base_h = 140.0f32;
    let s = (w / base_w).min(h / base_h).min(1.18);
    let box_w = (base_w * s).round();
    let box_h = (base_h * s).round();

    let disc_d = (120.0 * s).round();
    let disc_r = disc_d * 0.5;
    let disc_x = (84.0 * s).round();
    let disc_y = ((box_h - disc_d) * 0.5).round();

    let sleeve_d = (124.0 * s).round();
    let sleeve_r = (24.0 * s).round();
    let sleeve_x = (8.0 * s).round();
    let sleeve_y = ((box_h - sleeve_d) * 0.5).round();

    let vc = [disc_r, disc_r];
    let groove_col = th::rgba(0xffffff, if light { 0.08 } else { 0.06 });
    let sheen_col = th::rgba(0xffffff, if light { 0.16 } else { 0.11 });
    let label_col = if light { accent.alpha(0.84) } else { accent.alpha(0.76) };
    let spindle_col = if light { th::rgb(0x1b1b1e) } else { th::rgb(0x101012) };

    let mut vinyl_sh = Shape::new().view_box(disc_d, disc_d);
    for frac in [0.85f32, 0.72, 0.59] {
        vinyl_sh = vinyl_sh.stroke_with(circle_pts(vc, disc_r * frac), true, (0.9 * s).max(0.75), LineCap::Round, groove_col);
    }
    for (frac, a0, a1) in [(0.79f32, -0.92, -0.28), (0.66, -0.82, -0.34), (0.79, 2.24, 2.78)] {
        vinyl_sh = vinyl_sh.stroke_with(arc_pts(vc, disc_r * frac, a0, a1), false, (1.5 * s).max(1.0), LineCap::Round, sheen_col);
    }
    vinyl_sh = vinyl_sh.fill(circle_pts(vc, disc_r * 0.34), label_col).fill(circle_pts(vc, disc_r * 0.085), spindle_col);

    let vinyl = el()
        .key("login-art-vinyl")
        .absolute(disc_x, disc_y)
        .w(disc_d)
        .h(disc_d)
        .radius(disc_r)
        .linear_gradient(
            2.35,
            if light {
                [(0.0, th::rgb(0x28282c)), (0.55, th::rgb(0x19191c)), (1.0, th::rgb(0x111113))]
            } else {
                [(0.0, th::rgb(0x1c1c1f)), (0.55, th::rgb(0x121214)), (1.0, th::rgb(0x0b0b0c))]
            },
        )
        .shadow(4.0 * s, 22.0 * s, th::rgba(0x000000, if light { 0.16 } else { 0.48 }))
        .transition(Transition::none())
        .child(canvas(vinyl_sh).w(disc_d).h(disc_d).transition(Transition::none()));

    let bar_w = (5.0 * s).clamp(3.5, 6.0);
    let bar_gap = (6.0 * s).clamp(4.0, 7.5);
    let bar_base = if light { th::rgb(0x18181b) } else { th::rgb(0xffffff) };
    let bars = row().gap(bar_gap).items_center().children([(16.0f32, 0.34f32), (30.0, 0.62), (44.0, 0.90), (26.0, 0.62), (18.0, 0.34)].into_iter().map(|(bh, a)| {
        let h_px = (bh * s).round().max(8.0);
        el().w(bar_w).h(h_px).radius(bar_w * 0.5).fill(bar_base.alpha(a)).transition(Transition::none())
    }));

    let sleeve = row()
        .key("login-art-sleeve")
        .absolute(sleeve_x, sleeve_y)
        .w(sleeve_d)
        .h(sleeve_d)
        .radius(sleeve_r)
        .continuous_corners()
        .center()
        .linear_gradient(2.65, if light { [(0.0, th::rgb(0xffffff)), (1.0, th::rgb(0xf2f2f5))] } else { [(0.0, th::rgb(0x2f2f33)), (1.0, th::rgb(0x212124))] })
        .shadow(8.0 * s, 26.0 * s, th::rgba(0x000000, if light { 0.14 } else { 0.52 }))
        .transition(Transition::none())
        .child(bars);

    let glow_d = (86.0 * s).round();
    let glow = el()
        .key("login-art-glow")
        .absolute(((box_w - glow_d) * 0.5).round(), ((box_h - glow_d) * 0.5).round())
        .w(glow_d)
        .h(glow_d)
        .radius(glow_d * 0.5)
        .fill(accent.alpha(if light { 0.04 } else { 0.05 }))
        .shadow(0.0, 44.0 * s, accent.alpha(if light { 0.14 } else { 0.22 }))
        .transition(Transition::none());

    let stage = el().w(box_w).h(box_h).transition(Transition::none()).child(glow).child(vinyl).child(sleeve);
    row().key("login-art").w(w).h(h).center().transition(Transition::none()).child(stage)
}

fn step_badge(num: &'static str) -> El {
    row().w(20.0).h(20.0).radius(10.0).center().fill(th::glass_fill()).child(label(num, TextStyle::new(11.0, 620.0).family(th::SANS).lh(13.0), th::text2()))
}

pub fn page(s: &State) -> El {
    let p = s.pal();
    let lang = s.lang;
    let busy = s.login.busy;
    let w = s.win_w.get().max(320.0);
    let h = s.win_size.get()[1].max(520.0);
    let mobile = kit::is_mobile() || w < 620.0;
    let desktop_split = !mobile && w >= 860.0 && h >= 540.0;
    let tablet = !mobile && !desktop_split;
    let light = th::light();

    let token_valid = glint_core::api::auth::extract_token(&s.login.token.text).is_some();
    let has_input = !s.login.token.text.trim().is_empty();
    let ctl_h = if mobile { 48.0 } else { 44.0 };
    let ctl_r = if mobile { 15.0 } else { 14.0 };

    let mut field = text_input(&s.login.token, if mobile { TextStyle::new(15.0, 440.0).family(th::SANS).lh(20.0) } else { th::BODY })
        .key("token")
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .color(th::text())
        .placeholder(S::TokenHint.get(lang), th::text3())
        .caret(s.caret_color(s.login.token.focused, p.accent), p.accent.alpha(0.30))
        .on_edit(|s: &mut State| &mut s.login.token)
        .on_submit(|s: &mut State, _tx: &mut Tx| s.submit_token());
    if !s.login.reveal {
        field = field.secure();
    }

    let field_fill = if token_valid {
        th::rgb(0x3dd27f).alpha(if light { 0.10 } else { 0.12 })
    } else if s.login.error.is_some() {
        th::rgb(0xff6b5e).alpha(if light { 0.10 } else { 0.12 })
    } else {
        th::glass_fill()
    };

    let input = row()
        .key("token-field")
        .w_full()
        .h(ctl_h)
        .pl(15.0)
        .pr(6.0)
        .items_center()
        .radius(ctl_r)
        .continuous_corners()
        .clip_rounded(ctl_r)
        .fill(field_fill)
        .hov(th::glass_hover())
        .child(field.mr(4.0))
        .child(kit::ibtn("paste-token", &icons::PASTE, 16.5, 34.0, th::text2(), S::Paste.get(lang)).on_press(|_s: &mut State, tx: &mut Tx| {
            tx.read_clipboard(|s: &mut State, content, _| {
                let pasted = content.text().trim();
                if !pasted.is_empty() {
                    s.login.token = rune::TextEdit::new(pasted);
                    s.login.token.set_secure(!s.login.reveal);
                    s.login.error = None;
                }
            });
        }))
        .child(
            kit::ibtn(
                "reveal",
                if s.login.reveal { &icons::EYE_OFF } else { &icons::EYE },
                16.5,
                34.0,
                if s.login.reveal { th::text() } else { th::text3() },
                if s.login.reveal { S::HideToken.get(lang) } else { S::ShowToken.get(lang) },
            )
            .on_press(|s: &mut State| {
                s.login.reveal = !s.login.reveal;
                s.login.token.set_secure(!s.login.reveal);
            }),
        );

    let open_actions = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(
            row()
                .key("open-yandex")
                .role("button")
                .label(S::OpenYandex.get(lang))
                .grow(1.0)
                .min_w(0.0)
                .h(ctl_h)
                .px(16.0)
                .gap(9.0)
                .radius(ctl_r)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::glass_fill())
                .hov(th::glass_hover())
                .press(th::glass_press())
                .glow_press(ctl_r)
                .on_press(|_s: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url(&glint_core::api::auth::authorize_url());
                })
                .child(icon(&icons::EXTERNAL, 16.0).color(th::text()))
                .child(label(S::OpenYandex.get(lang).to_owned(), th::BODY_M, th::text()).truncate()),
        )
        .child(
            row()
                .key("copy-yandex")
                .role("button")
                .label(S::CopyLoginLink.get(lang))
                .help(S::CopyLoginLink.get(lang))
                .w(ctl_h)
                .h(ctl_h)
                .radius(ctl_r)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::glass_fill())
                .hov(th::glass_hover())
                .press(th::glass_press())
                .glow_press(ctl_r)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    tx.copy(glint_core::api::auth::authorize_url());
                    let text = s.tr(S::LinkCopied);
                    s.toast(text);
                })
                .child(icon(&icons::COPY, 16.5).color(th::text2())),
        );

    let status = if token_valid {
        Some(row().key("login-token-ok").gap(6.0).pl(2.0).items_center().child(icon(&icons::CHECK, 14.0).color(th::rgb(0x3dd27f))).child(label(
            S::TokenReady.get(lang).to_owned(),
            th::SMALL,
            th::rgb(0x3dd27f),
        )))
    } else {
        s.login.error.map(|e| label(e.get(lang), th::SMALL, th::rgb(0xff6b5e)).key("login-err").pl(2.0).transition(kit::pop_in(0.96, -4.0, th::RISE)).wrap().w_full())
    };

    let can_submit = !busy && has_input;
    let submit_btn = row()
        .key("sign-in")
        .role("button")
        .label(S::SignIn.get(lang))
        .w_full()
        .h(ctl_h)
        .radius(ctl_r)
        .continuous_corners()
        .center()
        .cursor(if can_submit { Cursor::Pointer } else { Cursor::Default })
        .fill(th::solid())
        .hov(th::solid().alpha(0.90))
        .press(th::solid().alpha(0.80))
        .opacity(if busy {
            0.60
        } else if has_input {
            1.0
        } else {
            0.34
        })
        .glow_press_solid(ctl_r)
        .on_press(|s: &mut State| {
            if !s.login.busy {
                s.submit_token();
            }
        })
        .child(label(if busy { S::SigningIn.get(lang) } else { S::SignIn.get(lang) }.to_owned(), th::BODY_M, th::on_solid()));

    let next_lang = if lang == Lang::Ru { Lang::En } else { Lang::Ru };
    let lang_label = if lang == Lang::Ru { "English" } else { "Русский" };
    let lang_pill = row()
        .key("login-lang")
        .role("button")
        .label(lang_label)
        .h(30.0)
        .px(12.0)
        .radius(15.0)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(th::glass_fill())
        .hov(th::glass_hover())
        .press(th::glass_press())
        .glow_press(15.0)
        .on_press(move |s: &mut State| s.set_lang(next_lang))
        .child(label(lang_label.to_owned(), TextStyle::new(12.5, 520.0).family(th::SANS).lh(16.0), th::text2()));

    let step1_text = match lang {
        Lang::Ru => "Авторизуйтесь в браузере",
        Lang::En => "Sign in via browser",
    };
    let step2_text = match lang {
        Lang::Ru => "Вставьте адрес страницы или токен",
        Lang::En => "Paste the page URL or token",
    };
    let step_style = TextStyle::new(12.5, 520.0).family(th::SANS).lh(16.0);

    let form_fields = col()
        .key("login-fields")
        .w_full()
        .gap(14.0)
        .child(col().w_full().gap(7.0).child(row().w_full().gap(8.0).items_center().child(step_badge("1")).child(label(step1_text, step_style, th::text2()))).child(open_actions))
        .child(col().w_full().gap(7.0).child(row().w_full().gap(8.0).items_center().child(step_badge("2")).child(label(step2_text, step_style, th::text2()))).child(input))
        .children(status)
        .child(submit_btn.mt(4.0));

    let privacy_text = if cfg!(windows) { S::PrivacyNote } else { S::PrivacyNoteFile }.get(lang);
    let privacy = row()
        .key("login-privacy")
        .w_full()
        .gap(8.0)
        .items_start()
        .child(row().h(16.0).items_center().child(icon(&icons::LOCK, 13.0).color(th::text3())))
        .child(label(privacy_text.to_owned(), TextStyle::new(12.0, 430.0).family(th::SANS).lh(16.5), th::text3()).wrap().grow(1.0).min_w(0.0).align(Align::Start));

    let title_style =
        if mobile { TextStyle::new(24.0, 740.0).family(th::SANS).tracking(-0.45).lh(29.0) } else { TextStyle::new(26.0, 740.0).family(th::SANS).tracking(-0.5).lh(31.0) };
    let sub_style = TextStyle::new(14.0, 440.0).family(th::SANS).lh(20.0);

    let card_tr = Transition::asymmetric(Transition::offset(0.0, 12.0), Transition::none()).springs(th::PAGE_IN);
    let (sh_y, sh_blur, sh_col) = th::surface_shadow(3, 1.0);

    let body = if desktop_split {
        let card_w = (w - 64.0).clamp(780.0, 880.0);
        let art_w = (card_w * 0.46).round();
        let form_w = card_w - art_w;
        let card_r = 28.0;

        let art_tagline = match lang {
            Lang::Ru => "Ваша музыка, волна и коллекция в одном спокойном плеере",
            Lang::En => "Your music, wave, and library in one calm player",
        };
        let left_panel = col()
            .key("login-art-pane")
            .w(art_w)
            .h_full()
            .px(32.0)
            .py(36.0)
            .corners([card_r, 0.0, 0.0, card_r])
            .continuous_corners()
            .fill(th::surface_bg(2, 1.0))
            .justify_between()
            .items_center()
            .child(row().w_full().gap(10.0).items_center().child(brand_mark(28.0)).child(label(
                "Glint",
                TextStyle::new(16.5, 680.0).family(th::SANS).tracking(-0.25).lh(20.0),
                th::text(),
            )))
            .child(login_illustration(art_w - 48.0, 248.0, p.accent, light))
            .child(label(art_tagline, TextStyle::new(13.0, 440.0).family(th::SANS).lh(18.5), th::text2()).wrap().w_full().align(Align::Center));

        let right_head = col()
            .w_full()
            .gap(6.0)
            .child(row().w_full().items_center().justify_between().child(label(S::Welcome.get(lang).to_owned(), title_style, th::text())).child(lang_pill))
            .child(label(S::LoginHint.get(lang).to_owned(), sub_style, th::text2()).wrap().w_full());

        let right_panel = col().key("login-form-pane").w(form_w).px(36.0).py(36.0).gap(22.0).justify_center().child(right_head).child(form_fields).child(privacy);

        row()
            .key("login-card")
            .w(card_w)
            .min_h(484.0)
            .radius(card_r)
            .continuous_corners()
            .fill(th::surface_bg(3, 1.0))
            .shadow(sh_y, sh_blur, sh_col)
            .transition(card_tr)
            .child(left_panel)
            .child(right_panel)
    } else if tablet {
        let card_w = (w - 48.0).clamp(420.0, 500.0);
        let card_r = 26.0;
        let art_banner = col()
            .key("login-art-pane")
            .w_full()
            .px(24.0)
            .pt(18.0)
            .pb(14.0)
            .corners([card_r, card_r, 0.0, 0.0])
            .continuous_corners()
            .fill(th::surface_bg(2, 1.0))
            .items_center()
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(row().gap(9.0).items_center().child(brand_mark(26.0)).child(label(
                        "Glint",
                        TextStyle::new(15.5, 680.0).family(th::SANS).tracking(-0.2).lh(19.0),
                        th::text(),
                    )))
                    .child(lang_pill),
            )
            .child(login_illustration(card_w - 64.0, 168.0, p.accent, light));

        let head = col()
            .w_full()
            .gap(5.0)
            .child(label(S::Welcome.get(lang).to_owned(), title_style, th::text()))
            .child(label(S::LoginHint.get(lang).to_owned(), sub_style, th::text2()).wrap().w_full());

        let form_body = col().w_full().px(28.0).pt(22.0).pb(26.0).gap(18.0).child(head).child(form_fields).child(privacy);

        col()
            .key("login-card")
            .w(card_w)
            .radius(card_r)
            .continuous_corners()
            .fill(th::surface_bg(3, 1.0))
            .shadow(sh_y, sh_blur, sh_col)
            .transition(card_tr)
            .child(art_banner)
            .child(form_body)
    } else {
        let form_w = (w - 32.0).clamp(280.0, 420.0);
        let top_bar = row()
            .w(form_w)
            .items_center()
            .justify_between()
            .child(row().gap(9.0).items_center().child(brand_mark(28.0)).child(label("Glint", TextStyle::new(16.0, 700.0).family(th::SANS).tracking(-0.2).lh(20.0), th::text())))
            .child(lang_pill);

        let art_h = if h < 660.0 { 132.0 } else { 158.0 };
        let head = col()
            .w(form_w)
            .gap(5.0)
            .items_center()
            .child(label(S::Welcome.get(lang).to_owned(), title_style, th::text()).align(Align::Center))
            .child(label(S::LoginHint.get(lang).to_owned(), sub_style, th::text2()).wrap().w_full().align(Align::Center));

        let m_card =
            col().key("login-card").w(form_w).padding(18.0).gap(16.0).radius(24.0).continuous_corners().fill(th::surface_bg(2, 1.0)).transition(card_tr).child(form_fields);

        col()
            .key("login-mobile-stack")
            .w(form_w)
            .gap(16.0)
            .items_center()
            .child(top_bar)
            .child(login_illustration(form_w - 16.0, art_h, p.accent, light))
            .child(head)
            .child(m_card)
            .child(privacy.px(4.0))
    };

    let top_pad = kit::safe_top() + if mobile { 16.0 } else { 32.0 };
    let bot_pad = kit::safe_bottom().max(kit::keyboard_inset()) + if mobile { 24.0 } else { 32.0 };
    let scroll_wrap = col()
        .key("login-scroll")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .scroll(rune::ScrollSpec { stick_bottom: false })
        .transition(Transition::none())
        .child(col().w_full().min_h(h).pt(top_pad).pb(bot_pad).px(if mobile { 16.0 } else { 24.0 }).center().cursor(Cursor::Default).child(body));

    el().key("login").absolute(0.0, 0.0).w_full().h_full().fill(th::bg()).transition(Transition::none()).child(scroll_wrap)
}
