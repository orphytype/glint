use glint_core::release_notes::{self, NoteKind, ReleaseNotes};
use rune::{Align, Cursor, El, Transition, Tx, col, el, icon, row};

use super::app_mark;
use crate::app::{APP_URL, Pop, State};
use crate::i18n::{Lang, S};
use crate::theme::{self as th, veil};
use crate::ui::{
    design as ds, icons,
    kit::{self, GlowPress as _, Hover as _, label},
};

const CURRENT_NOTES_MD: &str = include_str!("../../../../../packaging/release-notes.md");

impl State {
    pub fn open_whats_new(&mut self) {
        self.close_popover();
        self.whats_new_open = true;
        if self.settings.reduce_motion {
            self.whats_new_pop = Pop { t: 1.0, v: 0.0 };
        }
    }

    pub fn close_whats_new(&mut self) {
        self.whats_new_open = false;
        if self.settings.reduce_motion {
            self.whats_new_pop = Pop::default();
        }
    }
}

pub(super) fn notes_view(notes: &ReleaseNotes, lang: Lang, compact: bool) -> El {
    let line_style = if compact { ds::row_sub() } else { ds::row_title() };
    let dot_sz = if compact { 4.0 } else { 5.0 };
    let dot_mt = ((line_style.line_height - dot_sz) * 0.5).max(0.0);
    let mut out = col().w_full().gap(if compact { 10.0 } else { 18.0 });

    if let Some(summary) = &notes.summary
        && !compact
    {
        out = out.child(label(summary.clone(), ds::row_sub(), th::text2()).w_full().wrap().align(Align::Start));
    }

    for section in &notes.sections {
        if section.items.is_empty() {
            continue;
        }
        let heading = match section.kind {
            NoteKind::New => S::WhatsNewNew.get(lang).to_owned(),
            NoteKind::Changed => S::WhatsNewChanged.get(lang).to_owned(),
            NoteKind::Fixed => S::WhatsNewFixed.get(lang).to_owned(),
            NoteKind::Other => section.heading.clone(),
        };
        let mut list = col().w_full().gap(if compact { 6.0 } else { 10.0 });
        for entry in &section.items {
            list = list.child(
                row()
                    .w_full()
                    .gap(if compact { 8.0 } else { 10.0 })
                    .items_start()
                    .child(el().w(dot_sz).h(dot_sz).radius(dot_sz * 0.5).mt(dot_mt).fill(th::text3()))
                    .child(label(entry.clone(), line_style, th::text2()).grow(1.0).min_w(0.0).wrap().align(Align::Start)),
            );
        }
        let mut sec_col = col().w_full().gap(if compact { 5.0 } else { 8.0 });
        if !heading.is_empty() {
            sec_col = sec_col.child(label(heading, ds::section_cap(), th::text3()).pl(if compact { 0.0 } else { 2.0 }));
        }
        out = out.child(sec_col.child(list));
    }
    out
}

pub fn modal(s: &State, w: f32, h: f32) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let t = if s.headless && s.whats_new_open && s.whats_new_pop.t == 0.0 { 1.0 } else { s.whats_new_pop.t.clamp(0.0, 1.0) };
    let e = t * t * (3.0 - 2.0 * t);
    let (sh_y, sh_blur, shell_shadow) = th::surface_shadow(3, e);
    let modal_r = if mobile { 0.0 } else { 20.0 };

    let cw = if mobile { w } else { (w - 48.0).clamp(320.0, 540.0) };
    let ch = if mobile { h } else { (h - 72.0).clamp(280.0, 580.0) };
    let pad_x = if mobile { 16.0 } else { 24.0 };

    let ver_badge = row().h(20.0).px(8.0).radius(10.0).center().fill(veil(0.07)).child(label(format!("v{}", env!("CARGO_PKG_VERSION")), th::MONO, th::text2()));

    let close_sz = if mobile { ds::btn_sm_h() } else { 34.0 };
    let close_btn = row()
        .key("wn-close")
        .role("button")
        .label(S::Close.get(lang))
        .help(S::Close.get(lang))
        .w(close_sz)
        .h(close_sz)
        .radius(close_sz * 0.5)
        .continuous_corners()
        .center()
        .fill(th::glass_fill())
        .hov(th::glass_hover())
        .press(th::glass_press())
        .cursor(Cursor::Pointer)
        .glow_press(close_sz * 0.5)
        .on_press(|s: &mut State| s.close_whats_new())
        .child(icon(&icons::CLOSE, 15.0).color(th::text2()));

    let head = row()
        .key("wn-head")
        .w_full()
        .px(pad_x)
        .pt(if mobile { 12.0 } else { 20.0 })
        .pb(14.0)
        .gap(12.0)
        .items_center()
        .child(app_mark(36.0))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(row().gap(8.0).items_center().child(label(S::WhatsNew.get(lang).to_owned(), th::H2, th::text()).truncate().min_w(0.0)).child(ver_badge)),
        )
        .child(close_btn);

    let parsed = release_notes::parse(CURRENT_NOTES_MD);
    let sections_col = notes_view(&parsed, lang, false).key("wn-sections");

    let scroll =
        col().key("wn-scroll").w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).child(col().w_full().px(pad_x).pt(2.0).pb(18.0).child(sections_col));

    let tag_url = format!("{APP_URL}/releases/tag/v{}", env!("CARGO_PKG_VERSION"));
    let release_btn = kit::btn_small("wn-release-page", S::UpdateReleasePage.get(lang), Some(&icons::EXTERNAL)).on_press(move |_s: &mut State, tx: &mut Tx| {
        let _ = tx.open_url(&tag_url);
    });
    let ok_btn = kit::btn_small_primary("wn-ok", S::Close.get(lang), None).on_press(|s: &mut State| s.close_whats_new());
    let foot =
        row().key("wn-foot").w_full().px(pad_x).pt(12.0).pb(if mobile { 16.0 } else { 18.0 }).gap(10.0).items_center().child(release_btn).child(el().grow(1.0)).child(ok_btn);

    let mut card = if mobile {
        col()
            .key("wn-card")
            .role("dialog")
            .label(S::WhatsNew.get(lang))
            .w(cw)
            .h(ch)
            .pt(kit::safe_top())
            .pb(kit::safe_bottom().max(kit::keyboard_inset()))
            .fill(super::surface_shell())
            .offset(0.0, (1.0 - e) * 20.0)
            .transition(Transition::none())
            .animated_changes()
            .on_press(|_s: &mut State| {})
            .child(head)
            .child(scroll)
            .child(foot)
    } else {
        let content = col().w_full().h_full().child(head).child(scroll).child(foot);
        let content = if e < 0.999 { content.opacity(e) } else { content };
        ds::sheet_surface(col().key("wn-card").role("dialog").label(S::WhatsNew.get(lang)).w(cw).h(ch).offset(0.0, (1.0 - e) * 14.0), modal_r, e)
            .shadow(sh_y, sh_blur, shell_shadow)
            .transition(Transition::none())
            .animated_changes()
            .on_press(|_s: &mut State| {})
            .child(content)
    };
    if s.whats_new_open {
        card = card.modal(true, |s: &mut State| s.close_whats_new());
    }
    let mut backdrop = el().key("whats-new-modal").absolute(0.0, 0.0).w_full().h_full().center().fill(th::scrim(e)).transition(Transition::none()).instant_changes();
    if s.whats_new_open {
        backdrop = backdrop.on_press(|s: &mut State| s.close_whats_new());
    }
    backdrop.child(card)
}
