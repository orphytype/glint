use std::borrow::Cow;

use rune::{Cursor, El, GrowthSpec, ScrollSpec, TextStyle, col, el, icon, row};

use super::icons as np_icons;
use super::notice;
use crate::app::State;
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme::{self as th, Pal};
use crate::ui::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};
use crate::ui::shapes::Ill;

pub fn queue_offset(cur: usize) -> f32 {
    cur.saturating_sub(1) as f32 * kit::queue_row_h()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum QueueItem {
    Track(usize),
    Now,
    Next,
}

fn queue_item(cur: usize, i: usize) -> QueueItem {
    if i < cur {
        QueueItem::Track(i)
    } else if i == cur {
        QueueItem::Now
    } else if i == cur + 1 {
        QueueItem::Track(cur)
    } else if i == cur + 2 {
        QueueItem::Next
    } else {
        QueueItem::Track(i - 2)
    }
}

pub(super) fn queue_view(s: &State, p: &Pal, x: f32, w: f32, h: f32) -> El {
    let lang = s.lang;
    let n = s.player.queue.len();
    if n == 0 {
        return notice(p, x, w, h, Ill::Tape, S::QueueEmpty.get(lang));
    }
    let cur = s.player.index.unwrap_or(0).min(n - 1);
    let after = n - cur - 1;
    let total = cur + 2 + if after > 0 { 1 + after } else { 0 };
    let under = kit::under();
    let rh = kit::queue_row_h();
    let rows = col().key("np-queue-rows").w_full().growth(GrowthSpec::default()).virtual_rows(
        total,
        rh,
        move |s: &State, i: usize| match queue_item(cur, i) {
            QueueItem::Track(q) => {
                let id = s.player.queue.get(q).map_or("", |t| t.id.as_str());
                let occ = s.player.queue.iter().take(q).filter(|t| t.id == id).count();
                Cow::Owned(format!("q-{id}-{occ}"))
            }
            QueueItem::Now => Cow::Borrowed("q-now"),
            QueueItem::Next => Cow::Borrowed("q-next"),
        },
        move |s: &State, i: usize| {
            kit::built_under(under, || match queue_item(cur, i) {
                QueueItem::Track(q) => match s.player.queue.get(q) {
                    Some(t) => kit::queue_row(s, t, q, q < cur),
                    None => el().h(rh),
                },
                QueueItem::Now => now_heading(s),
                QueueItem::Next => next_heading(s, s.player.queue.len().saturating_sub(cur + 1)),
            })
        },
    );
    let mobile = kit::is_mobile();
    let top_y = if mobile { kit::safe_top() + 58.0 } else { TITLE_H };
    let bot_res = if mobile { kit::MOBILE_BAR_H + kit::safe_bottom() + 14.0 } else { 0.0 };
    let vp_h = (h - top_y - bot_res).max(140.0);
    let visible_rows = total.saturating_sub(cur);
    let content_h = visible_rows as f32 * rh;
    let (top_pad, bot_pad) = if mobile {
        (10.0, 36.0)
    } else if cur == 0 && content_h < vp_h - 48.0 {
        let center_pad = ((vp_h - content_h) * 0.44 - 18.0).max(8.0).round();
        (center_pad, 28.0)
    } else {
        (8.0, 36.0)
    };
    col()
        .key("np-queue")
        .absolute(x, top_y)
        .w(w)
        .h(vp_h)
        .motion(rune::Spring::NONE)
        .scroll(ScrollSpec { stick_bottom: false })
        .on_scroll_offset(|p: rune::ScrollPos| crate::app::report_scroll("np-queue", p))
        .scroll_edge_fade(if mobile { 32.0 } else { 44.0 })
        .child(
            col()
                .w_full()
                .pt(top_pad)
                .pb(bot_pad)
                .animated_changes()
                .motion(if s.queue_passing.is_some() || s.row_drag.as_ref().is_some_and(|d| d.queue) { th::SLIDE } else { rune::Spring::NONE })
                .child(rows),
        )
}

const HEAD_END: f32 = kit::ROW_TIME_INSET;

fn passing(s: &State, head: El) -> El {
    head.opacity(if s.queue_passing.is_some() { 0.0 } else { 1.0 }).opacity_motion(rune::Spring::new(0.14, 0.0))
}

fn now_heading(s: &State) -> El {
    let mobile = kit::is_mobile();
    let pad_x = if mobile { kit::ROW_PAD } else { 14.0 };
    let lang = s.lang;
    let light = th::light();
    let mut head_row = row().w_full().h(32.0).pr(HEAD_END).gap(8.0).items_center().child(label(S::NowPlaying.get(lang), th::H2, th::text().alpha(0.84)));
    if mobile {
        let mode_btn = |key: &'static str, ic: &'static rune::Icon, active: bool, lbl: &str| {
            row()
                .key(key)
                .role("button")
                .label(lbl)
                .checked(active)
                .w(32.0)
                .h(32.0)
                .radius(16.0)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .fill(if active { th::surface_selected() } else { th::veil(if light { 0.06 } else { 0.10 }) })
                .hov(th::glass_hover())
                .glow_press(16.0)
                .child(icon(ic, 16.0).color(if active { th::text() } else { th::text2() }))
        };
        let rep_ic = if s.player.repeat == Repeat::One { &np_icons::REPEAT_ONE } else { &np_icons::REPEAT };
        head_row = head_row
            .child(el().grow(1.0))
            .child(mode_btn("q-shuffle", &np_icons::SHUFFLE, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
            .child(mode_btn("q-repeat", rep_ic, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()));
    }
    col().key("q-now-h").w_full().h(kit::queue_row_h()).px(pad_x).justify_end().pb(10.0).child(passing(s, head_row))
}

fn next_heading(s: &State, after: usize) -> El {
    let lang = s.lang;
    let count_text = lang.tracks(after);
    let clear_text = S::ClearQueue.get(lang);
    let count_style = TextStyle::new(13.5, 480.0).family(th::SANS).lh(18.0);
    let count_w = rune::text::measure(&count_text, &[], count_style, None).0.ceil();
    let clear_w = rune::text::measure(clear_text, &[], count_style, None).0.ceil();
    let morph_w = count_w.max(clear_w) + 2.0;
    let pad_x = if kit::is_mobile() { kit::ROW_PAD } else { 14.0 };
    let morph_clear = if kit::is_mobile() {
        row().gap(8.0).items_center().child(label(count_text, count_style, th::text2())).child(
            row()
                .key("q-clear")
                .role("button")
                .label(clear_text)
                .h(26.0)
                .px(10.0)
                .radius(13.0)
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::veil(if th::light() { 0.08 } else { 0.12 }))
                .hov(th::glass_hover())
                .glow_press(13.0)
                .on_press(State::clear_up_next)
                .child(label(clear_text, th::SMALL, th::text().alpha(0.92))),
        )
    } else {
        row()
            .key("q-clear")
            .role("button")
            .label(clear_text)
            .h(28.0)
            .px(10.0)
            .mr(-10.0)
            .radius(9.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(9.0)
            .hov_group()
            .on_press(State::clear_up_next)
            .child(
                el().w(morph_w)
                    .h(20.0)
                    .child(row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_end().child(label(count_text, count_style, th::text2()).gop(1.0, 0.0)))
                    .child(row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_end().child(label(clear_text, count_style, th::text()).gop(0.0, 1.0))),
            )
    };
    col().key("q-next-h").w_full().h(kit::queue_row_h()).px(pad_x).justify_end().pb(10.0).child(passing(
        s,
        row().w_full().h(28.0).pr(HEAD_END).gap(8.0).items_center().child(label(S::UpNext.get(lang), th::H2, th::text().alpha(0.84))).child(el().grow(1.0)).child(morph_clear),
    ))
}
