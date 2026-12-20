//! Synced and plain lyrics panel, word-by-word fill spans, and line emphasis stepping.

use std::borrow::Cow;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

use rune::{Cursor, El, ScrollSpec, Span, Tx, col, el, icon, row};
use ym_api::{LyricLine, LyricWord, LyricsSource, join_words};

use super::count::{COUNT_W, TargetLine, count_note, count_start};
use super::notice;
use crate::app::{Load, State};
use crate::i18n::{Lang, S};
use crate::theme::{self as th, Pal};
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, label};
use crate::ui::shapes::Ill;

/// Where the sung line rests, as a fraction of the window's height (slightly below upper third,
/// above center).
pub const REST: f32 = 0.42;

/// Unsung word opacity next to sung words.
const UNSUNG: f32 = 0.46;

/// Builds quantized character-level color spans for word-synced lines so held words wipe smoothly
/// while merging consecutive characters of equal brightness to minimize text-shaping churn.
pub fn sung_spans(words: &[LyricWord], pos_ms: u32) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut at = 0usize;
    let mut last: Option<(u8, usize)> = None;
    for (i, w) in words.iter().enumerate() {
        let p = w.progress(pos_ms);
        let n = w.text.chars().count().max(1) as f32;
        for (k, (off, ch)) in w.text.char_indices().enumerate() {
            let lit = (p * n - k as f32).clamp(0.0, 1.0);
            let e = lit * lit * (3.0 - 2.0 * lit);
            let step = (e * 8.0).round() as u8;
            let (from, to) = (at + off, at + off + ch.len_utf8());
            match last {
                Some((prev_step, idx)) if prev_step == step && spans[idx].end as usize == from => spans[idx].end = to as u32,
                _ => {
                    let q = f32::from(step) / 8.0;
                    spans.push(Span::new(from, to).color(th::veil(UNSUNG + (1.0 - UNSUNG) * q)));
                    last = Some((step, spans.len() - 1));
                }
            }
        }
        at += w.text.len();
        if w.space_after && i + 1 < words.len() {
            at += 1;
        }
    }
    spans
}

/// Whether the active lyric line has word timing and playback is still inside it.
pub fn wiping(s: &State) -> bool {
    let (Load::Ready(l), Some(i)) = (&s.lyrics.lyrics, s.lyrics.active) else { return false };
    let Some(line) = l.lines.get(i) else { return false };
    let Some(end) = line.words.last().map(|w| w.end_ms).max(line.backing.last().map(|w| w.end_ms)) else { return false };
    s.player.playing && s.lyric_ms() <= end + 400
}

fn credit(s: &State) -> Option<El> {
    let Load::Ready(l) = &s.lyrics.lyrics else { return None };
    if l.source != LyricsSource::LrcRed {
        return None;
    }
    let url = l.link.clone().unwrap_or_else(|| ym_api::lrcred::HOME.to_owned());
    Some(
        row()
            .key("lrc-credit")
            .items_center()
            .gap(8.0)
            .min_h(40.0)
            .cursor(Cursor::Pointer)
            .radius(8.0)
            .glow_press(8.0)
            .on_press(move |_s: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&url);
            })
            .child(label(S::LyricsBy.get(s.lang), th::LABEL, th::text3()))
            .child(icon(&icons::EXTERNAL, 14.0).color(th::text3())),
    )
}

/// Translates common English song section headings ("Verse 2", "Chorus") into Russian when needed.
pub fn part_name(part: &str, lang: Lang) -> String {
    if lang != Lang::Ru {
        return part.to_owned();
    }
    let p = part.trim().trim_start_matches('[').trim_end_matches(']').trim();
    let lower = p.to_lowercase();
    const PARTS: [(&str, &str); 17] = [
        ("pre-chorus", "Предприпев"),
        ("prechorus", "Предприпев"),
        ("post-chorus", "Постприпев"),
        ("postchorus", "Постприпев"),
        ("chorus", "Припев"),
        ("verse", "Куплет"),
        ("bridge", "Бридж"),
        ("intro", "Вступление"),
        ("outro", "Концовка"),
        ("hook", "Хук"),
        ("refrain", "Рефрен"),
        ("interlude", "Интерлюдия"),
        ("instrumental", "Инструментал"),
        ("break", "Брейк"),
        ("drop", "Дроп"),
        ("skit", "Скит"),
        ("spoken", "Речитатив"),
    ];
    for (en, ru) in PARTS {
        if let Some(rest) = lower.strip_prefix(en) {
            if rest.chars().next().is_some_and(char::is_alphabetic) {
                continue;
            }
            return format!("{ru}{}", &p[en.len()..]);
        }
    }
    p.to_owned()
}

struct LineCtx {
    style: rune::TextStyle,
    aside_style: rune::TextStyle,
    pos_ms: u32,
    synced: bool,
    align: u8,
    reduce: bool,
    resizing: bool,
    hover: bool,
    user_scrolling: bool,
}

/// Computes progressive per-line opacity for synced lyrics:
/// - active line: full brightness (`1.0`);
/// - upcoming lines below: fade out gradually step by step;
/// - past lines above: fade out progressively faster than upcoming lines (staying subtly visible
///   instead of vanishing abruptly), brighten on hover, and become clearly readable when the user
///   manually scrolls through the lyrics.
fn stepped_opacity(delta: isize, hover: bool, user_scrolling: bool) -> f32 {
    if delta == 0 {
        1.0
    } else if user_scrolling {
        if delta > 0 {
            match delta {
                1 => 0.68,
                2 => 0.56,
                3 => 0.46,
                4 => 0.38,
                _ => 0.32,
            }
        } else {
            match -delta {
                1 => 0.62,
                2 => 0.50,
                3 => 0.40,
                4 => 0.32,
                _ => 0.26,
            }
        }
    } else if delta > 0 {
        if hover {
            match delta {
                1 => 0.50,
                2 => 0.34,
                3 => 0.22,
                4 => 0.14,
                _ => 0.08,
            }
        } else {
            match delta {
                1 => 0.48,
                2 => 0.32,
                3 => 0.20,
                4 => 0.12,
                _ => 0.07,
            }
        }
    } else if hover {
        match -delta {
            1 => 0.36,
            2 => 0.23,
            3 => 0.14,
            4 => 0.08,
            _ => 0.04,
        }
    } else {
        match -delta {
            1 => 0.24,
            2 => 0.12,
            3 => 0.06,
            4 => 0.025,
            _ => 0.0,
        }
    }
}

fn lyric_line(i: usize, line: &LyricLine, active: bool, delta: isize, near: bool, ctx: &LineCtx) -> El {
    let (side, ox) = match ctx.align {
        1 => (rune::Align::Center, 0.5),
        2 => (rune::Align::End, 1.0),
        _ => (rune::Align::Start, 0.0),
    };
    let timed = !line.words.is_empty();
    let main = if timed { join_words(&line.words) } else { line.text.clone() };
    let target_opacity = if !ctx.synced { 0.95 } else { stepped_opacity(delta, ctx.hover, ctx.user_scrolling) };
    // Only animate lines close to the active line.
    let anim: rune::Anim = if ctx.reduce || ctx.resizing || !near { rune::Anim::INSTANT } else { rune::Spring::new(0.28, 0.0).into() };
    // Apply opacity on leaf text elements (never on the `col()` container) so RUNE paints every
    // lyric line directly in the main pass instead of allocating an offscreen `Rgba16Float` layer
    // per line.
    let quote_line = main.trim().to_owned();
    let mut text = label(main, ctx.style, th::veil(1.0)).key(format!("ly-{i}")).w_full().wrap().align(side).opacity(target_opacity).opacity_motion(anim).motion(rune::Spring::NONE);
    if timed && active && !ctx.reduce {
        text = text.spans(sung_spans(&line.words, ctx.pos_ms));
    }
    let mut block = col().key(format!("ly-row-{i}")).w_full().gap(6.0).transition(rune::Transition::none()).motion(rune::Spring::NONE).child(text);
    let target_scale = if !ctx.synced || active { 1.0 } else { 0.92 };
    block = block.animated_changes().origin(ox, 0.5).scale(target_scale).scale_motion(anim);
    if !line.backing.is_empty() {
        let mut back =
            label(line.backing_text(), ctx.aside_style, th::veil(0.64)).w_full().wrap().align(side).opacity(target_opacity).opacity_motion(anim).motion(rune::Spring::NONE);
        if active && !ctx.reduce {
            back = back.spans(sung_spans(&line.backing, ctx.pos_ms));
        }
        block = block.child(back);
    }
    if ctx.synced
        && let Some(ms) = line.time_ms
    {
        block = block.cursor(Cursor::Pointer).on_press(move |s: &mut State| {
            s.lyrics.user_scroll_at = None;
            s.seek_ms(u64::from(ms));
        });
    }
    if !quote_line.is_empty() {
        block = block.on_secondary_press(move |s: &mut State, _press, tx: &mut Tx| {
            let formatted = if let Some(t) = s.current() {
                let artist = t.artists_line();
                let title = t.full_title();
                if s.lang == Lang::Ru { format!("«{quote_line}» — {artist}, {title}") } else { format!("\"{quote_line}\" — {artist}, {title}") }
            } else {
                quote_line.clone()
            };
            tx.copy(formatted);
            crate::haptic::light();
            let msg = s.tr(S::LyricCopied);
            s.toast(msg);
        });
    }
    block
}

/// Unconstrained lyrics width, cached by lyrics generation and typography so window resizes
/// clamp without re-measuring every line.
fn lyrics_block_width(lyrics_gen: u64, l: &ym_api::Lyrics, style: rune::TextStyle, font: u8, max_w: f32, has_credit: bool, lang: Lang) -> f32 {
    static CACHE: Mutex<Option<(u64, f32)>> = Mutex::new(None);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    lyrics_gen.hash(&mut hasher);
    (l.lines.as_ptr() as usize).hash(&mut hasher);
    l.lines.len().hash(&mut hasher);
    l.synced.hash(&mut hasher);
    style.size.to_bits().hash(&mut hasher);
    font.hash(&mut hasher);
    has_credit.hash(&mut hasher);
    (lang as u8).hash(&mut hasher);
    let key = hasher.finish();
    if let Some(w) = CACHE.lock().ok().and_then(|c| c.and_then(|(k, w)| (k == key).then_some(w))) {
        return w.clamp(COUNT_W.min(max_w), max_w);
    }
    let mut widest = if count_start(l).is_some() { COUNT_W } else { 0.0 };
    if has_credit {
        widest = widest.max(rune::text::measure(S::LyricsBy.get(lang), &[], th::LABEL, None).0 + 22.0);
    }
    let aside_style = th::lyric_face(th::ASIDE, font);
    for line in &l.lines {
        let text: Cow<'_, str> = if !line.words.is_empty() { Cow::Owned(join_words(&line.words)) } else { Cow::Borrowed(&line.text) };
        if !text.trim().is_empty() {
            widest = widest.max(rune::text::measure(&text, &[], style, None).0);
        }
        if !line.backing.is_empty() {
            widest = widest.max(rune::text::measure(&line.backing_text(), &[], aside_style, None).0);
        }
        if l.synced
            && let Some(part) = line.part.as_deref()
        {
            widest = widest.max(rune::text::measure(&part_name(part, lang), &[], th::LABEL, None).0);
        }
    }
    let raw = widest.ceil() + 2.0;
    if let Ok(mut c) = CACHE.lock() {
        *c = Some((key, raw));
    }
    raw.clamp(COUNT_W.min(max_w), max_w)
}

pub(super) fn lyrics_view(s: &State, p: &Pal, x: f32, w: f32, h: f32) -> El {
    let lang = s.lang;
    match &s.lyrics.lyrics {
        Load::Idle | Load::Loading => el(),
        Load::Failed(_) => notice(p, x, w, h, Ill::Mic, S::NoLyrics.get(lang)),
        Load::Ready(l) if l.instrumental => notice(p, x, w, h, Ill::Tape, S::Instrumental.get(lang)),
        Load::Ready(l) if !l.has_words() => notice(p, x, w, h, Ill::Mic, S::NoLyrics.get(lang)),
        Load::Ready(l) => {
            let active = if l.synced { s.lyrics.active } else { None };
            let mobile = kit::is_mobile();
            let (clip_top, clip_h, vp_top, vp_h) = if mobile {
                const MOBILE_REST: f32 = 0.35;
                let top = kit::safe_top() + 58.0;
                let bot = kit::MOBILE_BAR_H + kit::safe_bottom() + 20.0;
                let vis_h = (h - top - bot).max(160.0);
                let vh = vis_h * (2.0 * (1.0 - MOBILE_REST));
                (top, vis_h, vis_h * MOBILE_REST - vh * 0.5, vh)
            } else {
                let vh = h * (2.0 * (1.0 - REST));
                (0.0, h, h * REST - vh * 0.5, vh)
            };
            let pos = s.lyric_ms();
            let look = s.settings.lyric_look;
            // Scale lyric typography smoothly with the lyrics panel width and window height so
            // narrow or compact windows stay readable without awkward 2-word wraps, while large
            // screens keep the full desktop scale.
            let win_scale = if kit::is_mobile() {
                ((w / 400.0).clamp(0.86, 1.06) * 50.0).round() / 50.0
            } else {
                let scale_w = (w / 620.0).clamp(0.56, 1.0);
                let scale_h = (h / 760.0).clamp(0.68, 1.0);
                ((scale_w.min(scale_h) * 50.0).round() / 50.0).clamp(0.56, 1.0)
            };
            let scale_key = (win_scale * 100.0).round() as u16;
            let scale_text = |mut st: rune::TextStyle| {
                st.size = (st.size * win_scale).round().max(15.0);
                st.line_height = (st.line_height * win_scale).round().max(st.size + 4.0);
                st.tracking *= win_scale;
                st
            };
            let base = match look.size {
                0 => th::LYRIC_XS,
                1 => th::LYRIC_S,
                _ => th::LYRIC,
            };
            let style = scale_text(th::lyric_face(base, look.font));
            let aside_style = scale_text(th::lyric_face(th::ASIDE, look.font));
            let line_gap = (20.0 * win_scale).round().max(12.0);
            let credit_el = credit(s);
            let block_w = lyrics_block_width(s.lyrics_gen, l, style, look.font, w, credit_el.is_some(), lang);
            let mut lines = col().w(block_w).gap(line_gap).pt(vp_h * 0.5).pb(vp_h * 0.5).motion(rune::Spring::NONE);
            if let Some(first) = count_start(l) {
                let mut empty_before = 0usize;
                let mut first_line_idx = None;
                for (i, line) in l.lines.iter().enumerate() {
                    if line.text.trim().is_empty() && line.words.is_empty() {
                        empty_before += 1;
                    } else {
                        first_line_idx = Some(i);
                        break;
                    }
                }
                let top_y = 38.0 + line_gap + empty_before as f32 * (20.0 + line_gap);
                let (target_text, target_style): (Cow<'_, str>, rune::TextStyle) = match first_line_idx.and_then(|i| l.lines.get(i)) {
                    Some(line) if l.synced && line.part.is_some() => {
                        let name = part_name(line.part.as_deref().unwrap_or_default(), lang);
                        (Cow::Owned(name), th::LABEL)
                    }
                    Some(line) => {
                        let main = if !line.words.is_empty() { Cow::Owned(join_words(&line.words)) } else { Cow::Borrowed(line.text.as_str()) };
                        (main, style)
                    }
                    None => (Cow::Borrowed(""), style),
                };
                lines = lines.child(count_note(
                    first,
                    pos,
                    block_w,
                    look.align,
                    s.settings.reduce_motion,
                    TargetLine { text: &target_text, style: target_style, font: look.font, top_y },
                ));
            }
            let pos_bucket = pos / 55;
            let hover = s.lyrics.hover;
            let user_scrolling = s.lyrics.user_scroll_at.is_some_and(|at| s.now - at < 5.0);
            let ctx = LineCtx {
                style,
                aside_style,
                pos_ms: pos,
                synced: l.synced,
                align: look.align,
                reduce: s.settings.reduce_motion,
                resizing: s.is_resizing(),
                hover,
                user_scrolling,
            };
            for (i, line) in l.lines.iter().enumerate() {
                if line.text.trim().is_empty() && line.words.is_empty() {
                    lines = lines.child(el().key(format!("ly-{i}")).h(20.0));
                    continue;
                }
                let delta: isize = match active {
                    Some(a) => i as isize - a as isize,
                    None => i as isize + 1,
                };
                if l.synced
                    && let Some(part) = line.part.as_deref()
                {
                    let name = part_name(part, lang);
                    let part_op = stepped_opacity(delta, hover, user_scrolling);
                    let caps = kit::caps(name.as_str(), th::text3()).w_full().opacity(part_op).align(match look.align {
                        1 => rune::Align::Center,
                        2 => rune::Align::End,
                        _ => rune::Align::Start,
                    });
                    lines = lines.child(caps.mt(if i == 0 { 0.0 } else { 18.0 }));
                }
                let is_active = l.synced && active == Some(i);
                let near = active.is_none_or(|a| i.abs_diff(a) <= 6);
                let row_el = if is_active && !ctx.reduce && (!line.words.is_empty() || !line.backing.is_empty()) {
                    let version = (s.lyrics_gen, pos_bucket, look.size, look.align, look.font, scale_key, ctx.resizing, th::light());
                    rune::memo(format!("ly-memo-{i}"), version, || lyric_line(i, line, true, 0, true, &ctx))
                } else {
                    let delta_bucket = delta.clamp(-5, 5);
                    let flags = u16::from(is_active)
                        | (u16::from(hover) << 1)
                        | (u16::from(near) << 2)
                        | (u16::from(l.synced) << 3)
                        | (u16::from(ctx.reduce) << 4)
                        | (u16::from(ctx.resizing) << 6)
                        | (u16::from(th::light()) << 7)
                        | (u16::from(user_scrolling) << 8);
                    let version = (s.lyrics_gen, delta_bucket, flags, look.size, look.align, look.font, scale_key);
                    rune::memo(format!("ly-memo-{i}"), version, || lyric_line(i, line, is_active, delta, near, &ctx))
                };
                lines = lines.child(row_el);
            }
            if let Some(c) = credit_el {
                let row_c = match look.align {
                    1 => row().w_full().justify_center(),
                    2 => row().w_full().justify_end(),
                    _ => row().w_full().justify_start(),
                };
                lines = lines.child(row_c.child(c).mt(12.0));
            }
            let mut scroller = col()
                .key("np-lyrics")
                .absolute(if mobile { 0.0 } else { x }, vp_top)
                .w(w)
                .h(vp_h)
                .motion(rune::Spring::NONE)
                .on_hover_change(|s: &mut State, on: bool, _tx: &mut Tx| s.lyrics.hover = on)
                .on_wheel(|s: &mut State, e: rune::WheelEvent, tx: &mut Tx| {
                    if e.dy.abs() > 0.01 {
                        s.lyrics.user_scroll_at = Some(s.now);
                        s.scroll_lyrics = false;
                        tx.wake_after(std::time::Duration::from_secs_f64(5.05));
                    }
                    false
                })
                .on_scroll_offset_state(|s: &mut State, pos: rune::ScrollPos, tx: &mut Tx| {
                    if matches!(pos.source, rune::ScrollSource::Direct | rune::ScrollSource::Momentum | rune::ScrollSource::EdgeReturn) {
                        let already = s.lyrics.user_scroll_at.is_some();
                        s.lyrics.user_scroll_at = Some(s.now);
                        s.scroll_lyrics = false;
                        tx.wake_after(std::time::Duration::from_secs_f64(5.05));
                        if already {
                            tx.live_only();
                        }
                    } else {
                        tx.live_only();
                    }
                })
                .scroll(ScrollSpec { stick_bottom: false })
                .child(lines);
            if mobile {
                el().key("np-lyrics-clip")
                    .absolute(x, clip_top)
                    .w(w)
                    .h(clip_h)
                    .clip_fade(0.0, 56.0, 0.0, 56.0)
                    .motion(rune::Spring::NONE)
                    .child(scroller)
            } else {
                scroller = scroller.scroll_edge_fade(56.0);
                scroller
            }
        }
    }
}
