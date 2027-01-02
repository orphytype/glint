use std::borrow::Cow;

use rune::{Color, Cursor, El, GrowthSpec, ScrollSpec, TextStyle, Transition, col, el, icon, row};

use super::icons as np_icons;
use super::notice;
use crate::app::State;
use crate::i18n::S;
use crate::store::Repeat;
use crate::theme::{self as th, Pal};
use crate::ui::design as ds;
use crate::ui::kit::{self, GlowPress as _, Hover as _, TITLE_H, label};
use crate::ui::shapes::Ill;

pub fn queue_offset(_cur: usize) -> f32 {
    0.0
}

pub(super) fn queue_view(s: &State, p: &Pal, x: f32, w: f32, h: f32) -> El {
    let lang = s.lang;
    let n = s.player.queue.len();
    if n == 0 {
        return notice(p, x, w, h, Ill::Tape, S::QueueEmpty.get(lang));
    }
    let cur = s.player.index.unwrap_or(0).min(n - 1);
    let after = n.saturating_sub(cur + 1);
    let mobile = kit::is_mobile();
    let top_y = if mobile { kit::safe_top() + 58.0 } else { TITLE_H + 14.0 };
    let bot_res = if mobile { kit::MOBILE_BAR_H + kit::safe_bottom() + 14.0 } else { 18.0 };
    let vp_h = (h - top_y - bot_res).max(160.0);

    // Keep "Now playing" anchored rock-solid near the top of the column so switching tracks
    // never shifts or jitters the current track card.
    let now_card = s.player.queue.get(cur).map(|track| current_track_card(s, track, cur));
    let pinned_now = col().key("np-queue-now-box").w_full().gap(8.0).child(now_heading(s)).children(now_card);

    let under = kit::under();
    let rh = kit::queue_row_h();
    let up_next_block = if after > 0 {
        let rows = col().key("np-queue-rows").w_full().growth(GrowthSpec::default()).virtual_rows(
            after,
            rh,
            move |s: &State, i: usize| {
                let q = cur + 1 + i;
                let id = s.player.queue.get(q).map_or("", |t| t.id.as_str());
                let occ = s.player.queue.iter().take(q).filter(|t| t.id == id).count();
                Cow::Owned(format!("q-{id}-{occ}"))
            },
            move |s: &State, i: usize| {
                let q = cur + 1 + i;
                kit::built_under(under, || match s.player.queue.get(q) {
                    Some(t) => kit::queue_row(s, t, q, false),
                    None => el().h(rh),
                })
            },
        );
        let scroller = col()
            .key("np-queue")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .motion(rune::Spring::NONE)
            .scroll(ScrollSpec { stick_bottom: false })
            .on_scroll_offset(|pos: rune::ScrollPos| crate::app::report_scroll("np-queue", pos))
            .scroll_edge_fade(if mobile { 24.0 } else { 32.0 })
            .child(
                col()
                    .w_full()
                    .pb(if mobile { 28.0 } else { 36.0 })
                    .animated_changes()
                    .motion(if s.row_drag.as_ref().is_some_and(|d| d.queue) { rune::Spring::new(0.24, 0.86) } else { rune::Spring::NONE })
                    .child(rows),
            );
        col().key("np-queue-next-box").w_full().grow(1.0).min_h(0.0).mt(16.0).gap(6.0).child(next_heading(s, after)).child(scroller)
    } else {
        col()
            .key("np-queue-next-empty")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .mt(16.0)
            .gap(8.0)
            .child(next_heading(s, 0))
            .child(row().w_full().px(if mobile { kit::ROW_PAD } else { 8.0 }).pt(4.0).child(label(S::QueueEmpty.get(lang), th::SMALL, th::text3())))
    };

    col().key("np-queue-pane").absolute(x, top_y).w(w).h(vp_h).transition(Transition::none()).motion(rune::Spring::NONE).child(pinned_now).child(up_next_block)
}

fn current_track_card(s: &State, t: &glint_core::api::Track, qi: usize) -> El {
    let r = 15.0;
    let fill = th::veil(if th::light() { 0.065 } else { 0.075 });
    el().key("q-current-card").w_full().radius(r).continuous_corners().fill(fill).transition(Transition::none()).child(kit::queue_row(s, t, qi, false))
}

const HEAD_END: f32 = kit::ROW_TIME_INSET;

fn now_heading(s: &State) -> El {
    let mobile = kit::is_mobile();
    let pad_x = if mobile { kit::ROW_PAD } else { 8.0 };
    let lang = s.lang;
    let head_style = TextStyle::new(13.0, 620.0).family(th::SANS).tracking(0.1).lh(17.0);
    let mut head_row = row().w_full().h(28.0).pr(HEAD_END).gap(8.0).items_center().child(label(S::NowPlaying.get(lang), head_style, th::text().alpha(0.76)));
    if mobile {
        let mode_btn = |key: &'static str, ic: &'static rune::Icon, active: bool, lbl: &str| {
            let r = 16.0;
            let mut b = row().key(key).role("button").label(lbl).checked(active).w(32.0).h(32.0).radius(r).center().cursor(Cursor::Pointer).glow_press(r);
            if active {
                b = b.child(ds::surface_glass_layer(crate::fx::SurfaceGlass::FrostedActive, r, 0.25, false));
            } else {
                b = b.child(ds::surface_glass_layer(crate::fx::SurfaceGlass::FrostedPill, r, 0.0, false));
            }
            b.child(el().absolute(0.0, 0.0).w_full().h_full().radius(r).fill(Color::TRANSPARENT).hov(th::glass_hover())).child(icon(ic, 15.5).color(if active {
                th::text()
            } else {
                th::text2()
            }))
        };
        let rep_ic = if s.player.repeat == Repeat::One { &np_icons::REPEAT_ONE } else { &np_icons::REPEAT };
        head_row = head_row
            .child(el().grow(1.0))
            .child(mode_btn("q-shuffle", &np_icons::SHUFFLE, s.player.shuffle, S::Shuffle.get(lang)).on_press(|s: &mut State| s.toggle_shuffle()))
            .child(mode_btn("q-repeat", rep_ic, s.player.repeat != Repeat::Off, S::Repeat.get(lang)).on_press(|s: &mut State| s.cycle_repeat()));
    }
    row().key("q-now-h").w_full().px(pad_x).items_center().child(head_row)
}

fn next_heading(s: &State, after: usize) -> El {
    let lang = s.lang;
    let count_text = if after > 0 { lang.tracks(after) } else { String::new() };
    let clear_text = S::ClearQueue.get(lang);
    let head_style = TextStyle::new(13.0, 620.0).family(th::SANS).tracking(0.1).lh(17.0);
    let count_style = TextStyle::new(12.5, 500.0).family(th::SANS).lh(16.0);
    let count_w = rune::text::measure(&count_text, &[], count_style, None).0.ceil();
    let clear_w = rune::text::measure(clear_text, &[], count_style, None).0.ceil();
    let morph_w = count_w.max(clear_w) + 2.0;
    let pad_x = if kit::is_mobile() { kit::ROW_PAD } else { 8.0 };
    let morph_clear = (after > 0).then(|| {
        if kit::is_mobile() {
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
                    .child(ds::surface_glass_layer(crate::fx::SurfaceGlass::FrostedPill, 13.0, 0.0, false))
                    .child(el().absolute(0.0, 0.0).w_full().h_full().radius(13.0).fill(Color::TRANSPARENT).hov(th::glass_hover()))
                    .glow_press(13.0)
                    .on_press(State::clear_up_next)
                    .child(kit::btn_text(clear_text, th::SMALL, th::text().alpha(0.92))),
            )
        } else {
            row()
                .key("q-clear")
                .role("button")
                .label(clear_text)
                .h(28.0)
                .px(10.0)
                .mr(-10.0)
                .radius(14.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .hov(th::glass_hover())
                .glow_press(14.0)
                .hov_group()
                .on_press(State::clear_up_next)
                .child(
                    el().w(morph_w)
                        .h(18.0)
                        .child(row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_end().child(kit::btn_text(count_text, count_style, th::text2()).gop(1.0, 0.0)))
                        .child(row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_end().child(kit::btn_text(clear_text, count_style, th::text()).gop(0.0, 1.0))),
                )
        }
    });
    row()
        .key("q-next-h")
        .w_full()
        .h(28.0)
        .px(pad_x)
        .pr(pad_x + HEAD_END)
        .gap(8.0)
        .items_center()
        .child(label(S::UpNext.get(lang), head_style, th::text().alpha(0.76)))
        .child(el().grow(1.0))
        .children(morph_clear)
}
