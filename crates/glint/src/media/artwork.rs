use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rune::Pixels;

use crate::palette::Palette;

pub const COVER_SM: u32 = 200;
pub const COVER_CARD: u32 = 200;
pub const COVER_LG: u32 = 600;
pub const COVER_FULL: u32 = 1000;
pub const COVER_PX: u32 = COVER_CARD;

pub fn decode_px_for_key(key: &str) -> u32 {
    let max_px = COVER_FULL;
    let path = key.split(['?', '#']).next().unwrap_or(key);
    let seg = path.rsplit('/').next().unwrap_or("");
    if let Some((w, h)) = seg.split_once('x')
        && let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>())
        && w > 0
        && h > 0
    {
        let side = w.max(h);
        return side.clamp(64, max_px);
    }
    COVER_CARD.min(max_px)
}

#[derive(Clone)]
pub struct ArtCache(Arc<Mutex<Inner>>);

struct Inner {
    map: HashMap<String, Entry>,
    raw: HashMap<String, (Arc<[u8]>, u64)>,
    raw_bytes: usize,
    wanted: Vec<String>,
    in_flight: HashSet<String>,
    failed: HashMap<String, Instant>,
    tick: u64,
    page: u64,
    view_gen: u64,
    watched: HashSet<String>,
    watched_landed: u64,
}

struct Entry {
    pixels: Pixels,
    palette: Option<Palette>,
    thumb: Option<Arc<Thumb>>,
    ready: bool,
    used: u64,
    page: u64,
    seen_view: u64,
    seen_at: Instant,
    bytes: usize,
    soft: Option<Pixels>,
    stage_bg: Option<(bool, Pixels)>,
}

pub struct Thumb {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub const THUMB: u32 = 40;

impl Thumb {
    pub fn from_rgba(w: u32, h: u32, rgba: &[u8]) -> Option<Thumb> {
        if w == 0 || h == 0 || rgba.len() < (w * h * 4) as usize {
            return None;
        }
        Some(Thumb { width: THUMB, height: THUMB, rgba: shrink(w, h, rgba, THUMB) })
    }

    pub fn bytes(&self) -> usize {
        self.rgba.len()
    }
}

fn shrink(w: u32, h: u32, rgba: &[u8], n: u32) -> Vec<u8> {
    let mut out = vec![0u8; (n * n * 4) as usize];
    for ty in 0..n {
        let (y0, y1) = (ty * h / n, ((ty + 1) * h / n).max(ty * h / n + 1).min(h));
        for tx in 0..n {
            let (x0, x1) = (tx * w / n, ((tx + 1) * w / n).max(tx * w / n + 1).min(w));
            let mut acc = [0u32; 4];
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = ((y * w + x) * 4) as usize;
                    for c in 0..4 {
                        acc[c] += u32::from(rgba[i + c]);
                    }
                }
            }
            let cnt = ((y1 - y0) * (x1 - x0)).max(1);
            let o = ((ty * n + tx) * 4) as usize;
            for c in 0..4 {
                out[o + c] = (acc[c] / cnt) as u8;
            }
        }
    }
    out
}

fn melt(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut a: Vec<f32> = rgba.iter().map(|&v| f32::from(v)).collect();
    let mut b = vec![0.0f32; a.len()];
    const R: isize = 4;
    for _ in 0..3 {
        for (along, across, step_along, step_across) in [(w, h, 4, w * 4), (h, w, w * 4, 4)] {
            for j in 0..across {
                for i in 0..along {
                    let mut acc = [0.0f32; 4];
                    for d in -R..=R {
                        let k = (i as isize + d).clamp(0, along as isize - 1) as usize;
                        let o = j * step_across + k * step_along;
                        for c in 0..4 {
                            acc[c] += a[o + c];
                        }
                    }
                    let o = j * step_across + i * step_along;
                    for c in 0..4 {
                        b[o + c] = acc[c] / (2 * R + 1) as f32;
                    }
                }
            }
            std::mem::swap(&mut a, &mut b);
        }
    }
    let mut out = vec![0u8; a.len()];
    for (px, o) in a.as_chunks::<4>().0.iter().zip(out.as_chunks_mut::<4>().0.iter_mut()) {
        let grey = px[0] * 0.2126 + px[1] * 0.7152 + px[2] * 0.0722;
        for c in 0..3 {
            o[c] = (grey + (px[c] - grey) * 1.25).round().clamp(0.0, 255.0) as u8;
        }
        o[3] = 255;
    }
    out
}

pub struct Decoded {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn keep_limits() -> (usize, usize) {
    if cfg!(target_os = "android") { (96, 16 * 1024 * 1024) } else { (320, 64 * 1024 * 1024) }
}

fn offscreen_limits() -> (usize, usize) {
    if cfg!(target_os = "android") { (64, 10 * 1024 * 1024) } else { (240, 48 * 1024 * 1024) }
}

fn raw_limits() -> (usize, usize) {
    if cfg!(target_os = "android") { (160, 10 * 1024 * 1024) } else { (512, 32 * 1024 * 1024) }
}

fn is_live(e: &Entry, cur_view: u64, cur_page: u64) -> bool {
    e.seen_view.saturating_add(1) >= cur_view || (e.page >= cur_page && e.seen_at.elapsed() < Duration::from_secs(2))
}
const FAIL_COOLDOWN: Duration = Duration::from_secs(20);

impl Inner {
    fn trim_raw(&mut self, keep: usize, budget: usize, keep_keys: &[&str]) -> bool {
        if self.raw.len() <= keep && self.raw_bytes <= budget {
            return false;
        }
        let mut by_use: Vec<(u64, String)> = self.raw.iter().filter(|(k, _)| !keep_keys.contains(&k.as_str())).map(|(k, (_, u))| (*u, k.clone())).collect();
        by_use.sort_unstable();
        let mut evicted = false;
        for (_, k) in by_use {
            if self.raw.len() <= keep && self.raw_bytes <= budget * 3 / 4 {
                break;
            }
            if let Some((old, _)) = self.raw.remove(&k) {
                self.raw_bytes = self.raw_bytes.saturating_sub(old.len());
                evicted = true;
            }
        }
        if evicted && self.raw.capacity() > self.raw.len() * 2 + 16 {
            self.raw.shrink_to_fit();
        }
        evicted
    }

    fn put_raw(&mut self, key: &str, bytes: Arc<[u8]>) {
        self.tick += 1;
        let tick = self.tick;
        let len = bytes.len();
        if let Some((old, _)) = self.raw.insert(key.to_owned(), (bytes, tick)) {
            self.raw_bytes = self.raw_bytes.saturating_sub(old.len());
        }
        self.raw_bytes = self.raw_bytes.saturating_add(len);
        let (raw_keep, raw_budget) = raw_limits();
        if self.raw.len() > raw_keep + 8 || self.raw_bytes > raw_budget {
            self.trim_raw(raw_keep, raw_budget, &[]);
        }
    }
}

impl ArtCache {
    pub fn new() -> ArtCache {
        ArtCache(Arc::new(Mutex::new(Inner {
            map: HashMap::new(),
            raw: HashMap::new(),
            raw_bytes: 0,
            wanted: Vec::new(),
            in_flight: HashSet::new(),
            failed: HashMap::new(),
            tick: 0,
            page: 1,
            view_gen: 1,
            watched: HashSet::new(),
            watched_landed: 0,
        })))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn begin_view(&self) {
        let mut g = self.lock();
        g.watched.clear();
        g.view_gen = g.view_gen.wrapping_add(1);
    }

    pub fn clear_watched(&self) {
        self.lock().watched.clear();
    }

    pub fn bump_page(&self) {
        self.lock().page += 1;
    }

    pub fn pixels(&self, key: &str) -> Pixels {
        let mut g = self.lock();
        g.tick += 1;
        let (tick, page, view_gen) = (g.tick, g.page, g.view_gen);
        let now = Instant::now();
        if let Some(e) = g.map.get_mut(key) {
            e.used = tick;
            e.page = page;
            e.seen_view = view_gen;
            e.seen_at = now;
            return e.pixels.clone();
        }
        if let Some(&at) = g.failed.get(key) {
            if at.elapsed() < FAIL_COOLDOWN {
                return Pixels::new();
            }
            g.failed.remove(key);
        }
        let pixels = Pixels::new();
        g.map.insert(
            key.to_owned(),
            Entry { pixels: pixels.clone(), palette: None, thumb: None, ready: false, used: tick, page, seen_view: view_gen, seen_at: now, bytes: 0, soft: None, stage_bg: None },
        );
        if g.in_flight.insert(key.to_owned()) {
            g.wanted.push(key.to_owned());
        }
        pixels
    }

    pub fn prefetch(&self, key: &str) {
        let mut g = self.lock();
        if g.map.contains_key(key) || g.in_flight.contains(key) || g.wanted.len() >= 140 {
            return;
        }
        if let Some(&at) = g.failed.get(key) {
            if at.elapsed() < FAIL_COOLDOWN {
                return;
            }
            g.failed.remove(key);
        }
        g.tick += 1;
        let (tick, page, view_gen) = (g.tick, g.page, g.view_gen);
        g.map.insert(
            key.to_owned(),
            Entry {
                pixels: Pixels::new(),
                palette: None,
                thumb: None,
                ready: false,
                used: tick,
                page,
                seen_view: view_gen,
                seen_at: Instant::now(),
                bytes: 0,
                soft: None,
                stage_bg: None,
            },
        );
        if g.in_flight.insert(key.to_owned()) {
            g.wanted.push(key.to_owned());
        }
    }

    pub fn palette(&self, key: &str) -> Option<Palette> {
        let mut g = self.lock();
        if let Some(p) = g.map.get(key).and_then(|e| e.palette) {
            return Some(p);
        }
        g.watched.insert(key.to_owned());
        None
    }

    pub fn ready(&self, key: &str) -> bool {
        self.lock().map.get(key).is_some_and(|e| e.ready)
    }

    pub fn watch(&self, key: &str) {
        let mut g = self.lock();
        if !g.map.get(key).is_some_and(|e| e.ready) {
            g.watched.insert(key.to_owned());
        }
    }

    pub fn watched_landed(&self) -> u64 {
        self.lock().watched_landed
    }

    pub fn encoded(&self, key: &str) -> Option<Arc<[u8]>> {
        let mut g = self.lock();
        g.tick += 1;
        let tick = g.tick;
        let entry = g.raw.get_mut(key)?;
        entry.1 = tick;
        Some(entry.0.clone())
    }

    pub fn store_encoded(&self, key: &str, bytes: Arc<[u8]>) {
        self.lock().put_raw(key, bytes);
    }

    pub fn clear_raw(&self) {
        let mut g = self.lock();
        g.raw.clear();
        g.raw_bytes = 0;
    }

    pub fn trim_offscreen(&self, keep_keys: &[&str]) -> bool {
        let mut g = self.lock();
        let (raw_keep, raw_budget) = raw_limits();
        let mut evicted = g.trim_raw(raw_keep, raw_budget, keep_keys);
        let cur_view = g.view_gen;
        let cur_page = g.page;

        for (k, e) in &mut g.map {
            if !is_live(e, cur_view, cur_page) && !keep_keys.contains(&k.as_str()) {
                if e.soft.take().is_some() {
                    evicted = true;
                }
                if e.stage_bg.take().is_some() {
                    evicted = true;
                }
            }
        }

        let mut offscreen: Vec<(bool, u64, usize, String)> = g
            .map
            .iter()
            .filter(|(k, e)| e.ready && !is_live(e, cur_view, cur_page) && !keep_keys.contains(&k.as_str()))
            .map(|(k, e)| (e.page >= cur_page, e.used, e.bytes, k.clone()))
            .collect();
        let (off_keep, off_budget) = offscreen_limits();
        let mut off_count = offscreen.len();
        let mut off_bytes: usize = offscreen.iter().map(|x| x.2).sum();
        if off_count > off_keep || off_bytes > off_budget {
            offscreen.sort_unstable();
            for (_, _, b, k) in offscreen {
                if off_count <= off_keep && off_bytes <= off_budget {
                    break;
                }
                if g.map.remove(&k).is_some() {
                    off_count -= 1;
                    off_bytes = off_bytes.saturating_sub(b);
                    evicted = true;
                }
            }
        }
        if evicted && g.map.capacity() > g.map.len() * 2 + 24 {
            g.map.shrink_to_fit();
        }
        if !g.failed.is_empty() {
            g.failed.retain(|_, at| at.elapsed() < FAIL_COOLDOWN);
            if g.failed.capacity() > g.failed.len() * 2 + 16 {
                g.failed.shrink_to_fit();
            }
        }
        evicted
    }

    pub fn trim_hidden(&self, keep_key: Option<&str>) {
        let mut g = self.lock();
        if cfg!(target_os = "android") {
            g.map.retain(|k, e| !e.ready || keep_key == Some(k.as_str()));
            for e in g.map.values_mut() {
                e.soft = None;
                e.stage_bg = None;
            }
            let keep = keep_key.map(|k| [k]);
            let keep_slice: &[&str] = match &keep {
                Some(a) => a,
                None => &[],
            };
            g.trim_raw(2, 64 * 1024, keep_slice);
        } else {
            for e in g.map.values_mut() {
                e.soft = None;
                e.stage_bg = None;
            }
            let (keep_n, keep_b) = (96usize, 16 * 1024 * 1024usize);
            let mut entries: Vec<(u64, usize, String)> = g.map.iter().filter(|(k, e)| e.ready && keep_key != Some(k.as_str())).map(|(k, e)| (e.used, e.bytes, k.clone())).collect();
            let mut total_n = entries.len();
            let mut total_b: usize = entries.iter().map(|x| x.1).sum();
            if total_n > keep_n || total_b > keep_b {
                entries.sort_unstable();
                for (_, b, k) in entries {
                    if total_n <= keep_n && total_b <= keep_b {
                        break;
                    }
                    if g.map.remove(&k).is_some() {
                        total_n -= 1;
                        total_b = total_b.saturating_sub(b);
                    }
                }
            }
        }
        if g.map.capacity() > g.map.len() * 2 + 8 {
            g.map.shrink_to_fit();
        }
    }

    pub fn stats(&self) -> (usize, usize, usize, usize) {
        let g = self.lock();
        let decoded_bytes: usize = g.map.values().map(|e| e.bytes).sum();
        (g.map.len(), decoded_bytes, g.raw.len(), g.raw_bytes)
    }

    pub fn soft(&self, key: &str) -> Option<Pixels> {
        let mut g = self.lock();
        let Some(e) = g.map.get_mut(key) else {
            g.watched.insert(key.to_owned());
            return None;
        };
        if let Some(p) = &e.soft {
            return Some(p.clone());
        }
        let Some(t) = e.thumb.clone() else {
            g.watched.insert(key.to_owned());
            return None;
        };
        let px = Pixels::new();
        e.soft = Some(px.clone());
        drop(g);
        px.set(t.width, t.height, melt(t.width, t.height, &t.rgba));
        Some(px)
    }

    pub fn soft_stage(&self, key: &str, canvas: [f32; 3], light: bool) -> Option<Pixels> {
        let mut g = self.lock();
        let Some(e) = g.map.get_mut(key) else {
            g.watched.insert(key.to_owned());
            return None;
        };
        if let Some((was_light, p)) = &e.stage_bg
            && *was_light == light
        {
            return Some(p.clone());
        }
        let Some(t) = e.thumb.clone() else {
            g.watched.insert(key.to_owned());
            return None;
        };
        let px = Pixels::new();
        e.stage_bg = Some((light, px.clone()));
        drop(g);
        let mut rgba = melt(t.width, t.height, &t.rgba);
        let bg = [canvas[0] * 255.0, canvas[1] * 255.0, canvas[2] * 255.0];
        let mut luma_sum = 0.0f32;
        let mut max_luma = 0.0f32;
        let px_count = (rgba.len() / 4).max(1) as f32;
        for chunk in rgba.as_chunks::<4>().0 {
            let l = (0.2126 * f32::from(chunk[0]) + 0.7152 * f32::from(chunk[1]) + 0.0722 * f32::from(chunk[2])) / 255.0;
            luma_sum += l;
            if l > max_luma {
                max_luma = l;
            }
        }
        let avg_luma = (luma_sum / px_count).clamp(0.02, 1.0);
        if light {
            let alpha = 0.38f32;
            let sat = 1.24f32;
            for chunk in rgba.as_chunks_mut::<4>().0 {
                let r = f32::from(chunk[0]);
                let g = f32::from(chunk[1]);
                let b = f32::from(chunk[2]);
                let grey = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let src = [(grey + (r - grey) * sat).clamp(0.0, 255.0), (grey + (g - grey) * sat).clamp(0.0, 255.0), (grey + (b - grey) * sat).clamp(0.0, 255.0)];
                for c in 0..3 {
                    chunk[c] = (bg[c] * (1.0 - alpha) + src[c] * alpha).round().clamp(0.0, 255.0) as u8;
                }
                chunk[3] = 255;
            }
        } else {
            // Keep rich colors vivid while smoothly rolling off bright/white cover regions so
            // white lyrics and controls always keep crisp contrast on top.
            let target_luma = if avg_luma > 0.55 {
                0.18
            } else if avg_luma < 0.16 {
                0.20
            } else {
                0.22
            };
            let peak_cap = (0.52 / max_luma.max(0.05)).clamp(0.24, 1.65);
            let gain = (target_luma / avg_luma).clamp(0.18, peak_cap);
            let sat = 1.32f32;
            let floor_mix = 0.14f32;
            const KNEE: f32 = 0.26;
            const CEIL: f32 = 0.39;
            for chunk in rgba.as_chunks_mut::<4>().0 {
                let r = f32::from(chunk[0]) * gain;
                let g = f32::from(chunk[1]) * gain;
                let b = f32::from(chunk[2]) * gain;
                let grey = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let l = (grey / 255.0).max(0.0);
                let roll = if l > KNEE {
                    let excess = l - KNEE;
                    let span = CEIL - KNEE;
                    (KNEE + span * (excess / (excess + span))) / l
                } else {
                    1.0
                };
                let sat_rgb = [
                    ((grey + (r - grey) * sat) * roll).clamp(0.0, 255.0),
                    ((grey + (g - grey) * sat) * roll).clamp(0.0, 255.0),
                    ((grey + (b - grey) * sat) * roll).clamp(0.0, 255.0),
                ];
                for c in 0..3 {
                    let v = bg[c] * floor_mix + sat_rgb[c] * (1.0 - floor_mix);
                    chunk[c] = v.round().clamp(0.0, 255.0) as u8;
                }
                chunk[3] = 255;
            }
        }
        px.set(t.width, t.height, rgba);
        Some(px)
    }

    pub fn thumb(&self, key: &str) -> Option<Arc<Thumb>> {
        self.lock().map.get(key).and_then(|e| e.thumb.clone())
    }

    pub fn take_wanted(&self) -> Vec<String> {
        std::mem::take(&mut self.lock().wanted)
    }

    pub fn finish(&self, key: &str, image: Option<Decoded>, raw: Option<Arc<[u8]>>) {
        let Some(image) = image else {
            let mut g = self.lock();
            g.in_flight.remove(key);
            g.map.remove(key);
            g.failed.insert(key.to_owned(), Instant::now());
            return;
        };
        let side = decode_px_for_key(key);
        let want_meta = (150..=COVER_LG).contains(&side);
        let palette = want_meta.then(|| Palette::from_rgba(image.width, image.height, &image.rgba));
        let thumb = want_meta.then(|| Thumb::from_rgba(image.width, image.height, &image.rgba).map(Arc::new)).flatten();
        let thumb_bytes = thumb.as_ref().map_or(0, |t| t.bytes());
        let mut g = self.lock();
        g.in_flight.remove(key);
        g.failed.remove(key);
        if let Some(bytes) = raw {
            g.put_raw(key, bytes);
        }
        let Some(e) = g.map.get_mut(key) else { return };
        let was_ready = e.ready;
        let pixels = e.pixels.clone();
        e.palette = palette;
        e.thumb = thumb;
        e.ready = true;
        e.bytes = image.rgba.len() + thumb_bytes;
        if g.watched.remove(key) {
            g.watched_landed += 1;
        }
        let (keep, budget) = keep_limits();
        let total: usize = g.map.values().map(|e| e.bytes).sum();
        if g.map.len() > keep + 24 || total > budget {
            let cur_page = g.page;
            let cur_view = g.view_gen;
            let mut by_prio: Vec<(bool, u64, String)> =
                g.map.iter().filter(|(k, e)| e.ready && k.as_str() != key && !is_live(e, cur_view, cur_page)).map(|(k, e)| (e.page >= cur_page, e.used, k.clone())).collect();
            by_prio.sort_unstable();
            let (mut count, mut total) = (g.map.len(), total);
            for (_, _, k) in by_prio {
                if count <= keep && total <= budget * 3 / 4 {
                    break;
                }
                if let Some(e) = g.map.remove(&k) {
                    count -= 1;
                    total -= e.bytes;
                }
            }
        }
        drop(g);
        if !was_ready {
            pixels.set(image.width, image.height, image.rgba);
        }
    }
}

impl Default for ArtCache {
    fn default() -> Self {
        ArtCache::new()
    }
}

pub fn decode(bytes: &[u8], max_side: u32) -> Option<Decoded> {
    let (width, height, rgba) = rune::image::raster_rgba_contain(bytes, max_side, max_side, rune::image::ImageLimits::new()).ok()?;
    Some(Decoded { width, height, rgba })
}

pub fn encode_png(image: &Decoded) -> Option<Vec<u8>> {
    let expected = (image.width as usize).checked_mul(image.height as usize)?.checked_mul(4)?;
    if image.rgba.len() < expected {
        return None;
    }
    rune::image::encode_png_rgba8(image.width, image.height, &image.rgba[..expected]).ok()
}
