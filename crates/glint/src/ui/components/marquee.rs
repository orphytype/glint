use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use rune::{ArenaOutput, El, GesturePhase, PanRecognizer, RecognizerOutput, Transition, Tx, el, row};

use super::under;
use crate::app::{MarqueeScrub, State};

const MARQUEE_GAP: f32 = 48.0;
const MARQUEE_SPEED: f32 = 44.0;
const MARQUEE_HOLD_SECS: f64 = 3.5;

static ROOM: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn room_map() -> &'static Mutex<HashMap<String, f32>> {
    &ROOM
}

pub fn clear_cache() {
    if let Ok(mut m) = room_map().lock() {
        m.clear();
    }
}

pub fn marquee(key: impl Into<String>, width: f32, line_w: f32, moving: bool, reduce: bool, build: impl Fn() -> El) -> El {
    let key: String = key.into();
    if !width.is_finite() {
        return el().key(key).w_full().min_w(0.0).clip_fade(0.0, 0.0, 26.0, 0.0).transition(Transition::none()).child(row().transition(Transition::none()).child(build()));
    }
    if line_w <= width + 0.5 {
        return build();
    }
    if !moving || reduce {
        let strip = row().key(format!("{key}-still")).w(line_w).items_center().transition(Transition::none()).instant_changes().child(build());
        return el().key(key).w(width).min_w(0.0).clip_fade(0.0, 0.0, 26.0, 0.0).transition(Transition::none()).instant_changes().child(strip);
    }
    const LEAD: f32 = 10.0;
    let travel = line_w + MARQUEE_GAP;
    let strip_w = LEAD + 2.0 * line_w + MARQUEE_GAP;
    let period = f64::from(travel / MARQUEE_SPEED);
    let spec = rune::LoopSpec::slide(period, [0.0, 0.0], [-travel / strip_w, 0.0]).easing(rune::Easing::LINEAR);
    let copy = |i: u8| row().key(format!("{key}-c{i}")).w(line_w).min_w(line_w).items_center().transition(Transition::none()).instant_changes().child(build());
    let strip = row()
        .key(format!("{key}-strip"))
        .w(strip_w)
        .pl(LEAD)
        .gap(MARQUEE_GAP)
        .items_center()
        .transition(Transition::none())
        .instant_changes()
        .child(copy(0))
        .child(copy(1))
        .looping(spec);
    el().key(key)
        .w(width)
        .min_w(0.0)
        .transition(Transition::none())
        .instant_changes()
        .child(el().w(width + LEAD).min_w(width + LEAD).offset(-LEAD, 0.0).clip_fade(LEAD, 0.0, 24.0, 0.0).transition(Transition::none()).instant_changes().child(strip))
}

/// Interactive marquee that auto-scrolls when idle, and lets the user touch/drag horizontally
/// to pause and scrub directly to any artist or part of a long title without blocking taps
/// or vertical sheet-dismiss gestures.
pub fn marquee_interactive(s: &State, key: impl Into<String>, width: f32, line_w: f32, moving: bool, reduce: bool, build: impl Fn() -> El) -> El {
    let key: String = key.into();
    if !width.is_finite() || line_w <= width + 0.5 || !moving {
        return marquee(key, width, line_w, moving, reduce, build);
    }
    let max_scroll = (line_w - width + 16.0).max(0.0);
    let scrub_key = key.clone();
    let active_scrub = s.marquee_scrub.as_ref().filter(|m| m.key == key);
    let inner = if let Some(ms) = active_scrub {
        let fade_l = if ms.offset < -2.0 { 16.0 } else { 0.0 };
        let fade_r = if ms.offset > -max_scroll + 2.0 { 22.0 } else { 0.0 };
        let strip = row().key(format!("{key}-scrub")).w(line_w).items_center().offset(ms.offset, 0.0).transition(Transition::none()).instant_changes().child(build());
        el().key(key).w(width).min_w(0.0).clip_fade(fade_l, 0.0, fade_r, 0.0).transition(Transition::none()).instant_changes().child(strip)
    } else {
        marquee(key, width, line_w, moving, reduce, build)
    };
    inner.on_gesture_arena(
        |arena| {
            arena.add(PanRecognizer::horizontal().with_slop(4.5));
        },
        move |s: &mut State, out: ArenaOutput, tx: &mut Tx| {
            let RecognizerOutput::Pan { phase, dx, cancelled, .. } = out.output else { return };
            match phase {
                GesturePhase::Began => {
                    let hold = s.now + MARQUEE_HOLD_SECS;
                    if let Some(ms) = s.marquee_scrub.as_mut().filter(|m| m.key == scrub_key) {
                        ms.dragging = true;
                        ms.max_scroll = max_scroll;
                        ms.vel = 0.0;
                        ms.hold_until = hold;
                    } else {
                        s.marquee_scrub = Some(MarqueeScrub { key: scrub_key.clone(), offset: 0.0, max_scroll, vel: 0.0, dragging: true, hold_until: hold });
                    }
                }
                GesturePhase::Moved => {
                    let hold = s.now + MARQUEE_HOLD_SECS;
                    if let Some(ms) = s.marquee_scrub.as_mut().filter(|m| m.key == scrub_key) {
                        ms.dragging = true;
                        ms.max_scroll = max_scroll;
                        let lo = -max_scroll;
                        let at_edge = (ms.offset >= 0.0 && dx > 0.0) || (ms.offset <= lo && dx < 0.0);
                        let step = if at_edge { dx * 0.28 } else { dx };
                        ms.offset = (ms.offset + step).clamp(lo - 26.0, 26.0);
                        ms.vel = ms.vel * 0.45 + (dx * 55.0).clamp(-1200.0, 1200.0) * 0.55;
                        ms.hold_until = hold;
                    }
                }
                GesturePhase::Ended => {
                    let hold = s.now + MARQUEE_HOLD_SECS;
                    if let Some(ms) = s.marquee_scrub.as_mut().filter(|m| m.key == scrub_key) {
                        ms.dragging = false;
                        ms.hold_until = hold;
                        if cancelled {
                            ms.vel = 0.0;
                        }
                    }
                    tx.wake_after(Duration::from_secs_f64(MARQUEE_HOLD_SECS + 0.05));
                }
            }
        },
    )
}

pub fn marquee_hover(key: String) -> impl Fn(&mut State, bool, &mut Tx) + 'static {
    move |s: &mut State, on: bool, _tx: &mut Tx| {
        if on {
            if s.marquee_hot.as_deref() != Some(key.as_str()) {
                s.marquee_hot = Some(key.clone());
            }
        } else if s.marquee_hot.as_deref() == Some(key.as_str()) {
            s.marquee_hot = None;
        }
    }
}

pub fn room(key: &str) -> f32 {
    room_map().lock().ok().and_then(|m| m.get(key).copied()).unwrap_or(f32::INFINITY)
}

pub fn measure_room(e: El, key: String) -> El {
    e.on_layout_tx(move |_s: &mut State, r: [f32; 4], tx: &mut Tx| {
        let changed = room_map().lock().is_ok_and(|mut m| {
            if let Some(old) = m.get_mut(&key) {
                let diff = (*old - r[2]).abs() > 1.0;
                *old = r[2];
                diff
            } else {
                if m.len() >= 256 {
                    m.clear();
                }
                m.insert(key.clone(), r[2]);
                true
            }
        });
        if !changed {
            tx.live_only();
        }
    })
}

pub fn marquee_on(s: &State, key: &str) -> bool {
    s.marquee_hot.as_deref() == Some(key) && !under()
}
