use glint_core::api::{LyricLine, LyricWord, LyricsSource, join_words};
use rune::{Cursor, El, ScrollSpec, Span, Tx, col, el, icon, row};

use super::count::{count_note, count_start, counting};
use super::notice;
use crate::app::{Load, State};
use crate::i18n::{Lang, S};
use crate::theme::{self as th, Pal};
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, label};
use crate::ui::shapes::Ill;

pub const REST: f32 = 0.46;
const FOCUS_REST: f32 = 0.495;

const UNSUNG: f32 = 0.44;
const WORD_STEPS: f32 = 48.0;

#[inline]
fn word_step(w: &LyricWord, pos_ms: u32) -> u8 {
    let p = w.progress(pos_ms);
    if p <= 0.0 {
        return 0;
    }
    if p >= 1.0 {
        return WORD_STEPS as u8;
    }
    let e = p * p * (3.0 - 2.0 * p);
    (e * WORD_STEPS).round() as u8
}

pub fn sung_spans(words: &[LyricWord], pos_ms: u32) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::with_capacity(4);
    let mut at = 0usize;
    let mut last: Option<(u8, usize)> = None;
    let last_idx = words.len().saturating_sub(1);
    for (i, w) in words.iter().enumerate() {
        let step = word_step(w, pos_ms);
        let end = at + w.text.len() + usize::from(w.space_after && i < last_idx);
        match last {
            Some((prev_step, idx)) if prev_step == step && spans[idx].end as usize == at => spans[idx].end = end as u32,
            _ => {
                let q = f32::from(step) / WORD_STEPS;
                spans.push(Span::new(at, end).color(th::veil(UNSUNG + (1.0 - UNSUNG) * q)));
                last = Some((step, spans.len() - 1));
            }
        }
        at = end;
    }
    spans
}

fn words_hash(words: &[LyricWord], pos_ms: u32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for w in words {
        h = (h ^ u64::from(word_step(w, pos_ms))).wrapping_mul(0x100_0000_01b3);
    }
    h
}

pub fn wiping(s: &State) -> bool {
    let (Load::Ready(l), Some(i)) = (&s.lyrics.lyrics, s.lyrics.active) else { return false };
    let Some(line) = l.lines.get(i) else { return false };
    let Some(end) = line.words.last().map(|w| w.end_ms).max(line.backing.last().map(|w| w.end_ms)) else { return false };
    s.player.playing && s.lyric_ms() <= end + 200
}

pub fn wiping_key(s: &State) -> Option<u64> {
    let Load::Ready(l) = &s.lyrics.lyrics else { return None };
    let pos = s.lyric_ms();
    if counting(s) {
        return Some(0x8000_0000_0000_0000u64 ^ u64::from(pos / 16));
    }
    let i = s.lyrics.active?;
    let line = l.lines.get(i)?;
    let end = line.words.last().map(|w| w.end_ms).max(line.backing.last().map(|w| w.end_ms))?;
    if !s.player.playing || pos > end + 200 {
        return None;
    }
    let mut h = (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= words_hash(&line.words, pos);
    if !line.backing.is_empty() {
        h = h.rotate_left(17) ^ words_hash(&line.backing, pos);
    }
    Some(h)
}

fn credit(s: &State, align: u8) -> Option<El> {
    let Load::Ready(l) = &s.lyrics.lyrics else { return None };
    let lang = s.lang;
    let side = match align {
        1 => rune::Align::Center,
        2 => rune::Align::End,
        _ => rune::Align::Start,
    };
    let meta_style = rune::TextStyle::new(13.0, 500.0).family(th::SANS).lh(18.5);
    let mut parts: Vec<El> = Vec::new();
    if !l.writers.is_empty() {
        let joined = l.writers.join(", ");
        let text = format!("{}: {joined}", S::LyricsWriters.get(lang));
        parts.push(label(text, meta_style, th::text3()).w_full().wrap().align(side));
    }
    if l.source == LyricsSource::LrcRed {
        let url = l.link.clone().unwrap_or_else(|| glint_core::api::lrcred::HOME.to_owned());
        let source_row = row()
            .key("lrc-credit")
            .items_center()
            .gap(6.0)
            .min_h(32.0)
            .cursor(Cursor::Pointer)
            .radius(8.0)
            .glow_press(8.0)
            .on_press(move |_s: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&url);
            })
            .child(label(format!("{}: lrc.red", S::LyricsSource.get(lang)), meta_style, th::text3()))
            .child(icon(&icons::EXTERNAL, 13.5).color(th::text3()));
        let wrap = match align {
            1 => row().w_full().justify_center().child(source_row),
            2 => row().w_full().justify_end().child(source_row),
            _ => row().w_full().justify_start().child(source_row),
        };
        parts.push(wrap);
    } else {
        let provider = l.provider.as_deref().or(match l.source {
            LyricsSource::Musixmatch => Some("Musixmatch"),
            LyricsSource::Lrclib => Some("LRCLIB"),
            LyricsSource::SpicyLyrics => Some("Spicy Lyrics"),
            _ => None,
        });
        if let Some(name) = provider {
            let text = format!("{}: {name}", S::LyricsSource.get(lang));
            parts.push(label(text, meta_style, th::text3()).w_full().wrap().align(side));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(col().key("lyrics-credits").w_full().gap(6.0).children(parts))
}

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
                1 => 0.46,
                2 => 0.30,
                3 => 0.18,
                4 => 0.11,
                _ => 0.06,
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
    let side = match ctx.align {
        1 => rune::Align::Center,
        2 => rune::Align::End,
        _ => rune::Align::Start,
    };
    let timed = !line.words.is_empty();
    let main = if timed { join_words(&line.words) } else { line.text.clone() };
    let target_opacity = if !ctx.synced { 0.95 } else { stepped_opacity(delta, ctx.hover, ctx.user_scrolling) };
    let animate = near && !ctx.reduce && !ctx.resizing;
    let anim: rune::Anim = if animate { rune::Spring::new(0.32, 0.0).into() } else { rune::Anim::INSTANT };
    let quote_line = main.trim().to_owned();

    let mut text = if animate || active {
        label(main, ctx.style, th::veil(1.0)).key(format!("ly-{i}")).w_full().wrap().align(side).opacity(target_opacity).opacity_motion(anim).motion(rune::Spring::NONE)
    } else {
        label(main, ctx.style, th::veil(target_opacity)).key(format!("ly-{i}")).w_full().wrap().align(side).motion(rune::Spring::NONE)
    };
    if timed && active && !ctx.reduce {
        text = text.spans(sung_spans(&line.words, ctx.pos_ms));
    }
    let mut block = col().key(format!("ly-row-{i}")).w_full().gap(6.0).transition(rune::Transition::none()).motion(rune::Spring::NONE).child(text);
    if !line.backing.is_empty() {
        let mut back = if animate || active {
            label(line.backing_text(), ctx.aside_style, th::veil(0.64)).w_full().wrap().align(side).opacity(target_opacity).opacity_motion(anim).motion(rune::Spring::NONE)
        } else {
            label(line.backing_text(), ctx.aside_style, th::veil(0.64 * target_opacity)).w_full().wrap().align(side).motion(rune::Spring::NONE)
        };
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

pub(super) fn lyrics_view(s: &State, p: &Pal, x: f32, w: f32, h: f32, focus: bool) -> El {
    let lang = s.lang;
    match &s.lyrics.lyrics {
        Load::Idle | Load::Loading => {
            let mobile = kit::is_mobile();
            let top = if mobile { kit::safe_top() + 58.0 } else { 0.0 };
            let bot = if mobile { kit::MOBILE_BAR_H + kit::safe_bottom() + 20.0 } else { 0.0 };
            let vis_h = (h - top - bot).max(160.0);
            let hpad = if mobile { 12.0 } else { 0.0 };
            let widths = [0.68, 0.52, 0.78, 0.46, 0.64];
            let bones = col().w_full().px(hpad).gap(20.0).children(widths.iter().enumerate().map(|(i, frac)| {
                el().key(format!("ly-load-{i}")).w(((w - 2.0 * hpad) * frac).max(60.0)).h(22.0).radius(8.0).fill(th::veil(0.08)).looping(rune::LoopSpec::opacity(
                    1.3,
                    0.09 * i as f64,
                    0.35,
                    0.85,
                ))
            }));
            col()
                .key("np-lyrics-loading")
                .absolute(x, top)
                .w(w)
                .h(vis_h)
                .justify_center()
                .transition(if s.settings.reduce_motion {
                    rune::Transition::none()
                } else {
                    rune::Transition::opacity().springs(rune::SpringPair::new(rune::Spring::new(0.20, 0.0), rune::Spring::new(0.16, 0.0)))
                })
                .child(bones)
        }
        Load::Failed(_) => notice(p, x, w, h, Ill::Mic, S::NoLyrics.get(lang)),
        Load::Ready(l) if l.instrumental => notice(p, x, w, h, Ill::Tape, S::Instrumental.get(lang)),
        Load::Ready(l) if !l.has_words() => notice(p, x, w, h, Ill::Mic, S::NoLyrics.get(lang)),
        Load::Ready(l) => {
            let active = if l.synced { s.lyrics.active } else { None };
            let mobile = kit::is_mobile();
            let (clip_top, clip_h, vp_top, vp_h) = if mobile {
                const MOBILE_REST: f32 = 0.42;
                let top = kit::safe_top() + 58.0;
                let bot = kit::MOBILE_BAR_H + kit::safe_bottom() + 20.0;
                let vis_h = (h - top - bot).max(160.0);
                let vh = vis_h * (2.0 * (1.0 - MOBILE_REST));
                (top, vis_h, vis_h * MOBILE_REST - vh * 0.5, vh)
            } else {
                let rest = if focus { FOCUS_REST } else { REST };
                let vh = h * (2.0 * (1.0 - rest));
                (0.0, h, h * rest - vh * 0.5, vh)
            };
            let pos = s.lyric_ms();
            let look = s.settings.lyric_look;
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
            let credit_el = credit(s, look.align);
            let hpad = if mobile { 12.0 } else { 0.0 };
            let inner_w = (w - 2.0 * hpad).max(60.0);
            let track_key = s.lyrics.for_track.as_deref().unwrap_or("");
            let track_tr = if s.settings.reduce_motion {
                rune::Transition::none()
            } else {
                rune::Transition::asymmetric(rune::Transition::opacity().combined(rune::Transition::offset(0.0, 10.0)), rune::Transition::opacity())
                    .springs(rune::SpringPair::new(rune::Spring::new(0.24, 0.0), rune::Spring::new(0.16, 0.0)))
            };
            let mut lines =
                col().key(format!("np-lyrics-body-{track_key}")).w_full().px(hpad).gap(line_gap).pt(vp_h * 0.5).pb(vp_h * 0.5).transition(track_tr).motion(rune::Spring::NONE);
            if let Some(first) = count_start(l) {
                lines = lines.child(count_note(first, pos, inner_w, look.align, s.settings.reduce_motion));
            }
            let hover = s.lyrics.hover;
            let user_scrolling = s.lyrics.user_scroll_at.is_some_and(|at| s.now - at < 3.5);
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
                let is_active = l.synced && active == Some(i);
                let near = active.is_none_or(|a| i.abs_diff(a) <= 6);
                if l.synced
                    && let Some(part) = line.part.as_deref()
                {
                    let name = part_name(part, lang);
                    let part_op = stepped_opacity(delta, hover, user_scrolling);
                    let part_anim: rune::Anim = if near && !ctx.reduce && !ctx.resizing { rune::Spring::new(0.32, 0.0).into() } else { rune::Anim::INSTANT };
                    let caps =
                        kit::caps(name.as_str(), th::text3()).key(format!("ly-part-{i}")).w_full().opacity(part_op).opacity_motion(part_anim).motion(rune::Spring::NONE).align(
                            match look.align {
                                1 => rune::Align::Center,
                                2 => rune::Align::End,
                                _ => rune::Align::Start,
                            },
                        );
                    lines = lines.child(caps.mt(if i == 0 { 0.0 } else { 18.0 }));
                }
                let row_el = if is_active && !ctx.reduce && (!line.words.is_empty() || !line.backing.is_empty()) {
                    let word_hash = words_hash(&line.words, pos) ^ words_hash(&line.backing, pos).rotate_left(13);
                    let version = (s.lyrics_gen, word_hash, look.size, look.align, look.font, scale_key, ctx.resizing, th::light());
                    rune::memo(format!("ly-memo-{i}"), version, || lyric_line(i, line, true, 0, true, &ctx))
                } else {
                    let delta_bucket = delta.clamp(-7, 7);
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
                lines = lines.child(c.mt(24.0));
            }
            let mut scroller = col()
                .key("np-lyrics")
                .absolute(if mobile { 0.0 } else { x }, vp_top)
                .w(w)
                .h(vp_h)
                .motion(rune::Spring::NONE)
                .on_hover_change(|s: &mut State, on: bool, _tx: &mut Tx| s.lyrics.hover = on)
                .on_wheel(|s: &mut State, e: rune::WheelEvent, tx: &mut Tx| {
                    if e.dy.abs() > 0.01 && s.lyrics_snap == 0 {
                        s.lyrics.user_scroll_at = Some(s.now);
                        s.scroll_lyrics = false;
                        tx.wake_after(std::time::Duration::from_secs_f64(3.55));
                    }
                    false
                })
                .on_scroll_offset_state(|s: &mut State, pos: rune::ScrollPos, tx: &mut Tx| {
                    let settled_open = s.lyrics_snap == 0 && (s.now - s.lyrics_opened_at) >= 0.35;
                    let is_user = pos.source == rune::ScrollSource::Direct || (pos.source == rune::ScrollSource::Momentum && s.lyrics.user_scroll_at.is_some());
                    if settled_open && is_user {
                        let already = s.lyrics.user_scroll_at.is_some();
                        s.lyrics.user_scroll_at = Some(s.now);
                        s.scroll_lyrics = false;
                        tx.wake_after(std::time::Duration::from_secs_f64(3.55));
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
                el().key("np-lyrics-clip").absolute(x, clip_top).w(w).h(clip_h).clip_fade(0.0, 56.0, 0.0, 56.0).motion(rune::Spring::NONE).child(scroller)
            } else {
                scroller = scroller.scroll_edge_fade(56.0);
                scroller
            }
        }
    }
}
