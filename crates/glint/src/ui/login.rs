//! Minimal dark sign-in screen: Glint emblem, one-line instruction, compact dark matte card
//! with Yandex OAuth launcher, token input with live detection, and sign-in button.

use std::sync::OnceLock;

use rune::{Align, Cursor, El, Shape, TextStyle, Transition, Tx, canvas, col, el, icon, row, text_input};

use super::design as ds;
use super::icons;
use super::kit::{self, GlowPress as _, Hover as _, label};
use crate::app::State;
use crate::brand_mark as mark;
use crate::i18n::{Lang, S};
use crate::theme as th;

fn brand_mark(side: f32) -> El {
    struct CachedMark {
        pebble: Vec<[f32; 2]>,
        glint: Vec<[f32; 2]>,
        bounds: [f32; 4],
    }
    static MARK: OnceLock<CachedMark> = OnceLock::new();
    let m = MARK.get_or_init(|| {
        let pebble = mark::pebble(128);
        let (top, bottom) = pebble.iter().fold((f32::MAX, f32::MIN), |(a, b), pt| (a.min(pt[1]), b.max(pt[1])));
        let (left, right) = pebble.iter().fold((f32::MAX, f32::MIN), |(a, b), pt| (a.min(pt[0]), b.max(pt[0])));
        CachedMark { pebble, glint: mark::glint(128), bounds: [top, bottom, left, right] }
    });
    let [top, bottom, left, right] = m.bounds;
    let span = (bottom - top).max(right - left).max(1.0);
    let scale = (side * 0.86) / span;
    let mid = [(left + right) * 0.5, (top + bottom) * 0.5];
    let c = side * 0.5;
    let map = |pts: &[[f32; 2]]| pts.iter().map(|[x, y]| [c + (x - mid[0]) * scale, c + (y - mid[1]) * scale]).collect::<Vec<_>>();
    let shape = Shape::new().fill(map(&m.pebble), th::solid()).fill(map(&m.glint), th::on_solid()).view_box(side, side);
    canvas(shape).w(side).h(side).transition(Transition::none())
}

pub fn page(s: &State) -> El {
    let p = s.pal();
    let lang = s.lang;
    let busy = s.login.busy;
    let w = s.win_w.get().max(320.0);
    let mobile = kit::is_mobile();
    let light = th::light();
    let card_w = if mobile { (w - 40.0).clamp(280.0, 360.0) } else { 368.0 };
    let token_valid = ym_api::auth::extract_token(&s.login.token.text).is_some();
    let has_input = !s.login.token.text.trim().is_empty();

    let mut field = text_input(&s.login.token, th::BODY)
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

    let field_border = if token_valid {
        th::rgb(0x3dd27f).alpha(0.55)
    } else if s.login.error.is_some() {
        th::rgb(0xff6b5e).alpha(0.55)
    } else {
        th::hairline()
    };

    let ctl_h = 44.0;
    let ctl_r = 13.0;
    let input = row()
        .key("token-field")
        .w_full()
        .h(ctl_h)
        .pl(14.0)
        .pr(6.0)
        .items_center()
        .radius(ctl_r)
        .continuous_corners()
        .clip_rounded(ctl_r)
        .fill(th::block_fill())
        .border(1.0, field_border)
        .child(field.mr(4.0))
        .child(kit::ibtn("paste-token", &icons::PASTE, 16.0, 32.0, th::text2(), S::Paste.get(lang)).on_press(|_s: &mut State, tx: &mut Tx| {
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
                16.0,
                32.0,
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
                .px(14.0)
                .gap(8.0)
                .radius(ctl_r)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::block_fill())
                .hov(th::block_raised())
                .press(th::glass_press())
                .border(1.0, th::hairline())
                .glow_press(ctl_r)
                .on_press(|_s: &mut State, tx: &mut Tx| {
                    let _ = tx.open_url(&ym_api::auth::authorize_url());
                })
                .child(icon(&icons::EXTERNAL, 15.0).color(th::text()))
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
                .fill(th::block_fill())
                .hov(th::block_raised())
                .press(th::glass_press())
                .border(1.0, th::hairline())
                .glow_press(ctl_r)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    tx.copy(ym_api::auth::authorize_url());
                    let text = s.tr(S::LinkCopied);
                    s.toast(text);
                })
                .child(icon(&icons::COPY, 15.5).color(th::text2())),
        );

    let status = if token_valid {
        Some(row().key("login-token-ok").gap(6.0).items_center().child(icon(&icons::CHECK, 13.0).color(th::rgb(0x3dd27f))).child(label(
            S::TokenReady.get(lang).to_owned(),
            th::SMALL,
            th::rgb(0x3dd27f),
        )))
    } else {
        s.login.error.map(|e| label(e.get(lang), th::SMALL, th::rgb(0xff6b5e)).key("login-err").transition(kit::pop_in(0.96, -4.0, th::RISE)).wrap().w_full())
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
            0.36
        })
        .glow_press_solid(ctl_r)
        .on_press(|s: &mut State| {
            if !s.login.busy {
                s.submit_token();
            }
        })
        .child(label(if busy { S::SigningIn.get(lang) } else { S::SignIn.get(lang) }.to_owned(), th::BODY_M, th::on_solid()));

    let card_r = 24.0;
    let card_tr = Transition::asymmetric(Transition::offset(0.0, 12.0), Transition::none()).springs(th::PAGE_IN);
    let card = ds::sheet_surface(col().key("login-card").w(card_w).padding(18.0).gap(12.0), card_r, 1.0)
        .shadow(0.0, 24.0, th::rgba(0x000000, if light { 0.08 } else { 0.44 }))
        .transition(card_tr)
        .child(open_actions)
        .child(input)
        .children(status)
        .child(submit_btn.mt(2.0));

    let brand = col().key("login-brand").w(card_w).items_center().gap(12.0).child(brand_mark(44.0)).child(
        col()
            .w_full()
            .items_center()
            .gap(5.0)
            .child(label(S::Welcome.get(lang).to_owned(), TextStyle::new(22.0, 700.0).family(th::SANS).tracking(-0.4).lh(26.0), th::text()).align(Align::Center))
            .child(label(S::LoginHint.get(lang).to_owned(), TextStyle::new(13.5, 440.0).family(th::SANS).lh(18.5), th::text2()).wrap().max_w(card_w - 24.0).align(Align::Center)),
    );

    let privacy = row().key("login-privacy").max_w(card_w - 12.0).gap(6.0).items_center().justify_center().child(icon(&icons::LOCK, 12.0).color(th::text3())).child(
        label(if cfg!(windows) { S::PrivacyNote } else { S::PrivacyNoteFile }.get(lang).to_owned(), TextStyle::new(11.5, 440.0).family(th::SANS).lh(15.5), th::text3())
            .wrap()
            .max_w(card_w - 40.0)
            .min_w(0.0)
            .align(Align::Center),
    );

    let next_lang = if lang == Lang::Ru { Lang::En } else { Lang::Ru };
    let lang_label = if lang == Lang::Ru { "English" } else { "Русский" };
    let lang_pill = row()
        .key("login-lang")
        .role("button")
        .label(lang_label)
        .h(28.0)
        .px(12.0)
        .radius(14.0)
        .center()
        .cursor(Cursor::Pointer)
        .fill(th::block_fill())
        .hov(th::block_raised())
        .glow_press(14.0)
        .on_press(move |s: &mut State| s.set_lang(next_lang))
        .child(label(lang_label.to_owned(), TextStyle::new(12.0, 520.0).family(th::SANS).lh(15.0), th::text2()));

    let center_col = col().key("login-stack").w(card_w).gap(18.0).items_center().child(kit::rise(brand, 0)).child(card).child(privacy).child(lang_pill);

    let scroll_wrap = col().key("login-scroll").absolute(0.0, 0.0).w_full().h_full().scroll(rune::ScrollSpec { stick_bottom: false }).transition(Transition::none()).child(
        col()
            .w_full()
            .min_h(s.win_size.get()[1].max(540.0))
            .pt(kit::safe_top() + 36.0)
            .pb(kit::safe_bottom().max(kit::keyboard_inset()) + 28.0)
            .px(20.0)
            .center()
            .cursor(Cursor::Default)
            .child(center_col),
    );

    el().key("login").absolute(0.0, 0.0).w_full().h_full().fill(th::bg()).transition(Transition::none()).child(scroll_wrap)
}
