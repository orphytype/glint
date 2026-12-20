//! UI spring animations (`Pop`) and scroll-thumb tracking.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// A pop-up that opens and closes on a spring: `t` is openness (0 shut, 1 open), `v` is velocity.
///
/// Velocity is preserved when the target flips, so reversing mid-flight has no jump. Reduce motion
/// snaps straight to the target.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pop {
    pub t: f32,
    pub v: f32,
}

impl Pop {
    /// Steps toward open or shut over `dt` seconds. Returns whether anything moved.
    pub fn step(&mut self, open: bool, dt: f32, reduce_motion: bool) -> bool {
        let target = if open { 1.0 } else { 0.0 };
        if self.t == target && self.v == 0.0 {
            return false;
        }
        if reduce_motion {
            (self.t, self.v) = (target, 0.0);
            return true;
        }
        let (response, zeta) = if open { (0.26, 0.92) } else { (0.20, 1.0) };
        self.spring(target, response, zeta, dt)
    }

    /// Spring for the details card: gentle settle on open, critically damped close.
    pub fn morph(&mut self, open: bool, dt: f32, reduce_motion: bool) -> bool {
        let target = if open { 1.0 } else { 0.0 };
        if self.t == target && self.v == 0.0 {
            return false;
        }
        if reduce_motion {
            (self.t, self.v) = (target, 0.0);
            return true;
        }
        let (response, zeta) = if open { (0.38, 0.90) } else { (0.28, 1.0) };
        self.spring(target, response, zeta, dt)
    }

    pub fn lightbox(&mut self, open: bool, dt: f32, reduce_motion: bool) -> bool {
        let target = if open { 1.0 } else { 0.0 };
        if self.t == target && self.v == 0.0 {
            return false;
        }
        if reduce_motion {
            (self.t, self.v) = (target, 0.0);
            return true;
        }
        let (response, zeta) = if open { (0.38, 0.92) } else { (0.28, 0.98) };
        self.spring(target, response, zeta, dt)
    }

    /// Springs to any `target` value with `response` seconds and damping ratio `zeta`.
    pub fn settle(&mut self, target: f32, response: f32, zeta: f32, dt: f32) -> bool {
        if self.t == target && self.v == 0.0 {
            return false;
        }
        self.spring(target, response, zeta, dt)
    }

    /// Critically damped, interruptible spring used for the Now Playing overlay.
    pub fn glide(&mut self, open: bool, dt: f32, reduce_motion: bool) -> bool {
        let target = if open { 1.0 } else { 0.0 };
        if self.t == target && self.v == 0.0 {
            return false;
        }
        if reduce_motion {
            (self.t, self.v) = (target, 0.0);
            return true;
        }
        let (response, zeta) = if open { (0.30, 0.90) } else { (0.26, 0.96) };
        self.spring(target, response, zeta, dt)
    }

    /// Critically damped navigation spring (`dampingRatio = 1.0`) for page transitions:
    /// settles smoothly into `1.0` with zero overshoot and preserves momentum when interrupted.
    pub fn nav(&mut self, dt: f32, reduce_motion: bool) -> bool {
        if self.t == 1.0 && self.v == 0.0 {
            return false;
        }
        if reduce_motion {
            (self.t, self.v) = (1.0, 0.0);
            return true;
        }
        self.spring(1.0, 0.20, 1.0, dt)
    }

    fn spring(&mut self, target: f32, response: f32, zeta: f32, dt: f32) -> bool {
        let s = rune_motion::Spring::from_response(response.max(0.01), zeta.max(0.05));
        let (t, v) = s.sample(self.t, self.v, target, dt.max(0.0));
        self.t = t;
        self.v = v;
        if (self.t - target).abs() < 0.0008 && self.v.abs() < 0.008 {
            (self.t, self.v) = (target, 0.0);
        }
        true
    }

    /// Whether the spring has not yet settled at `open`.
    pub fn moving(self, open: bool) -> bool {
        self.t != (if open { 1.0 } else { 0.0 }) || self.v != 0.0
    }
}

/// Points one mouse-wheel notch scrolls. Also handed to RUNE as `wheel_line`.
pub const WHEEL_STEP: f32 = 98.0;

/// How far ahead of playback the synced lyrics run, in milliseconds.
pub const LYRIC_LEAD_MS: u64 = 250;

struct ScrollThumb {
    rect: rune::Live<[f32; 4]>,
    vp_h: f32,
    track_h: f32,
    x: f32,
    w: f32,
}

impl ScrollThumb {
    fn sync(&self, offset: f32, max: f32) {
        if max <= 2.0 || self.track_h <= 1.0 || self.vp_h <= 1.0 {
            self.rect.set([self.x, 0.0, 0.0, 0.0]);
            return;
        }
        let total = self.vp_h + max;
        let thumb_h = (self.track_h * (self.vp_h / total)).clamp(28.0, self.track_h);
        let frac = (offset / max).clamp(0.0, 1.0);
        let y = frac * (self.track_h - thumb_h);
        self.rect.set([self.x, y, self.w, thumb_h]);
    }
}

static PAGE_SCROLL_MAP: LazyLock<Mutex<HashMap<String, [f32; 2]>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static SCROLL_THUMBS_MAP: LazyLock<Mutex<HashMap<String, ScrollThumb>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn page_scroll_map() -> &'static Mutex<HashMap<String, [f32; 2]>> {
    &PAGE_SCROLL_MAP
}

fn scroll_thumbs_map() -> &'static Mutex<HashMap<String, ScrollThumb>> {
    &SCROLL_THUMBS_MAP
}

static PAGE_KEY: Mutex<String> = Mutex::new(String::new());

/// Records the scroll key of the active page (for forwarding wheel events over inner widgets).
pub fn set_page_key(key: &str) {
    if let Ok(mut k) = PAGE_KEY.lock() {
        k.clear();
        k.push_str(key);
    }
}

/// Clears the active page scroll key (e.g. on non-scrolling Home).
pub fn clear_page_key() {
    if let Ok(mut k) = PAGE_KEY.lock() {
        k.clear();
    }
}

/// Returns the scroll key of the active page.
pub fn page_key() -> String {
    PAGE_KEY.lock().map(|k| k.clone()).unwrap_or_default()
}

/// Last reported `[offset, max]` scroll state for `key`.
pub fn page_scroll(key: &str) -> Option<[f32; 2]> {
    page_scroll_map().lock().ok()?.get(key).copied()
}

/// Records the latest scroll position and moves the matching live scrollbar thumb in place.
pub fn report_scroll(key: &str, p: rune::ScrollPos) {
    let (offset, max) = (p.offset[1], p.max[1]);
    if let Ok(mut m) = page_scroll_map().lock() {
        if m.len() > 24 && !m.contains_key(key) {
            m.retain(|k, _| !k.starts_with("sheet-scroll-"));
        }
        m.insert(key.to_owned(), [offset, max]);
    }
    if let Ok(m) = scroll_thumbs_map().lock()
        && let Some(t) = m.get(key)
    {
        t.sync(offset, max);
    }
}

/// Registers geometry for `key`'s scrollbar thumb and returns its live `[x, y, w, h]` handle.
pub fn scroll_thumb(key: &str, vp_h: f32, track_h: f32, x: f32, w: f32) -> rune::Live<[f32; 4]> {
    let pos = page_scroll(key).unwrap_or([0.0, 0.0]);
    if let Ok(mut m) = scroll_thumbs_map().lock() {
        if m.len() > 24 && !m.contains_key(key) {
            m.retain(|k, _| !k.starts_with("sheet-scroll-"));
        }
        let t = m.entry(key.to_owned()).or_insert_with(|| ScrollThumb { rect: rune::Live::new([x, 0.0, 0.0, 0.0]), vp_h, track_h, x, w });
        t.vp_h = vp_h;
        t.track_h = track_h;
        t.x = x;
        t.w = w;
        t.sync(pos[0], pos[1]);
        return t.rect.clone();
    }
    rune::Live::new([x, 0.0, 0.0, 0.0])
}

/// Drops cached scroll state for `key` (called before switching to a page so stale thumbs hide).
pub fn clear_scroll(key: &str) {
    if let Ok(mut m) = page_scroll_map().lock() {
        m.remove(key);
    }
    if let Ok(m) = scroll_thumbs_map().lock()
        && let Some(t) = m.get(key)
    {
        t.sync(0.0, 0.0);
    }
}

/// Drops all cached page scroll offsets and thumb handles (called on session reset / sign-out).
pub fn clear_all_scrolls() {
    clear_page_key();
    if let Ok(mut m) = page_scroll_map().lock() {
        m.clear();
    }
    if let Ok(mut m) = scroll_thumbs_map().lock() {
        m.clear();
    }
}
