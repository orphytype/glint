//! Virtualized Now Playing queue panel with history, active source heading, and up-next section.

use std::borrow::Cow;

use rune::{Cursor, El, GrowthSpec, ScrollSpec, col, el, row};

use super::notice;
use crate::app::State;
use crate::i18n::S;
use crate::theme::{self as th, Pal};
use crate::ui::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};
use crate::ui::shapes::Ill;

/// Top breathing room inside the queue viewport (starts right below the title bar).
pub const QUEUE_TOP: f32 = 24.0;

/// Scroll offset showing the track before `cur` peeking gently above Now Playing.
pub fn queue_offset(cur: usize) -> f32 {
    cur.saturating_sub(1) as f32 * kit::row_h()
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
    let rh = kit::row_h();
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
    let top_pad = if mobile { 10.0 } else { QUEUE_TOP };
    let bot_pad = if mobile { 36.0 } else { (h * 0.48).max(72.0) };
    col()
        .key("np-queue")
        .absolute(x, top_y)
        .w(w)
        .h(vp_h)
        .motion(rune::Spring::NONE)
        .scroll(ScrollSpec { stick_bottom: false })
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

/// Right of a heading, its text ends where the durations of the rows below end.
const HEAD_END: f32 = kit::ROW_TIME_INSET;

/// A heading holds still while the tracks slide past it to their new places; it fades out for
/// that moment so a passing title never runs over its text.
fn passing(s: &State, head: El) -> El {
    head.opacity(if s.queue_passing.is_some() { 0.0 } else { 1.0 }).opacity_motion(rune::Spring::new(0.14, 0.0))
}

fn now_heading(s: &State) -> El {
    col().key("q-now-h").w_full().h(kit::row_h()).px(kit::ROW_PAD).justify_end().pb(6.0).child(passing(
        s,
        row().w_full().h(26.0).pr(HEAD_END).items_center().child(label(S::NowPlaying.get(s.lang), th::H2, th::text2())),
    ))
}

fn next_heading(s: &State, after: usize) -> El {
    let lang = s.lang;
    let count_text = lang.tracks(after);
    let clear_text = S::ClearQueue.get(lang);
    let count_w = rune::text::measure(&count_text, &[], th::SMALL, None).0.ceil();
    let clear_w = rune::text::measure(clear_text, &[], th::SMALL, None).0.ceil();
    let morph_w = count_w.max(clear_w) + 2.0;
    let morph_clear = if kit::is_mobile() {
        row()
            .gap(8.0)
            .items_center()
            .child(label(count_text, th::SMALL, th::text3()))
            .child(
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
            .h(26.0)
            .px(8.0)
            .mr(-8.0)
            .radius(8.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .hov(th::glass_hover())
            .glow_press(8.0)
            .hov_group()
            .on_press(State::clear_up_next)
            .child(
                el().w(morph_w)
                    .h(20.0)
                    .child(row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_end().child(label(count_text, th::SMALL, th::text3()).gop(1.0, 0.0)))
                    .child(row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_end().child(label(clear_text, th::SMALL, th::text()).gop(0.0, 1.0))),
            )
    };
    col()
        .key("q-next-h")
        .w_full()
        .h(kit::row_h())
        .px(kit::ROW_PAD)
        .justify_end()
        .pb(6.0)
        .child(passing(
            s,
            row().w_full().h(26.0).pr(HEAD_END).gap(8.0).items_center().child(label(S::UpNext.get(lang), th::H2, th::text2())).child(el().grow(1.0)).child(morph_clear),
        ))
}
