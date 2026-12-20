//! Overflowing line marquee scrolling and row-width measurement cache.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use rune::{El, Transition, Tx, el, row};

use super::under;
use crate::app::State;

const MARQUEE_GAP: f32 = 48.0;
const MARQUEE_SPEED: f32 = 58.0;

static ROOM: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn room_map() -> &'static Mutex<HashMap<String, f32>> {
    &ROOM
}

pub fn clear_cache() {
    if let Ok(mut m) = room_map().lock() {
        m.clear();
    }
}

/// Renders a single-line widget inside `width`, looping smoothly when `line_w > width` and `moving`.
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
    const LEAD: f32 = 14.0;
    let travel = line_w + MARQUEE_GAP;
    let strip_w = LEAD + 2.0 * line_w + MARQUEE_GAP;
    let period = f64::from(travel / MARQUEE_SPEED * 1.25 + 1.1);
    let spec = rune::LoopSpec::slide(period, [0.0, 0.0], [-travel / strip_w, 0.0]).easing(rune::Easing::cubic(0.36, 0.0, 0.2, 1.0));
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
    el().key(key).w(width + LEAD).ml(-LEAD).min_w(0.0).clip_fade(LEAD, 0.0, 26.0, 0.0).transition(Transition::none()).instant_changes().child(strip)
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

/// Records `e`'s laid-out width for `key`, skipping rebuilds and key clones when unchanged.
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
