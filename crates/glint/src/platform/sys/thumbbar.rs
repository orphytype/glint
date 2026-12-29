use std::cell::RefCell;
use std::sync::{Arc, Mutex, OnceLock};

use glint_core::storage::Repeat;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Shell::{ITaskbarList3, THB_FLAGS, THB_ICON, THB_TOOLTIP, THBF_DISABLED, THBF_ENABLED, THUMBBUTTON, TaskbarList};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO, RegisterWindowMessageW};
use windows::core::w;

use crate::i18n::{Lang, S};
use crate::platform::Command;

const BTN_SHUFFLE: u32 = 1;
const BTN_DISLIKE: u32 = 2;
const BTN_PREV: u32 = 3;
const BTN_TOGGLE: u32 = 4;
const BTN_NEXT: u32 = 5;
const BTN_LIKE: u32 = 6;
const BTN_REPEAT: u32 = 7;

const ICON_PX: i32 = 32;

const WHITE: [u8; 3] = [245, 245, 248];
const ACCENT: [u8; 3] = [255, 212, 71];
const RED: [u8; 3] = [255, 92, 92];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThumbState {
    pub has_track: bool,
    pub playing: bool,
    pub has_prev: bool,
    pub has_next: bool,
    pub liked: bool,
    pub disliked: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub lang: Lang,
}

type CommandCb = Arc<dyn Fn(Command) + Send + Sync>;

static CALLBACK: Mutex<Option<CommandCb>> = Mutex::new(None);
static MSG_TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

struct IconSet {
    shuffle_off: HICON,
    shuffle_on: HICON,
    dislike_off: HICON,
    dislike_on: HICON,
    prev: HICON,
    play: HICON,
    pause: HICON,
    next: HICON,
    like_off: HICON,
    like_on: HICON,
    repeat_off: HICON,
    repeat_all: HICON,
    repeat_one: HICON,
}

impl IconSet {
    fn new() -> Self {
        Self {
            shuffle_off: make_icon(draw_shuffle, WHITE),
            shuffle_on: make_icon(draw_shuffle, ACCENT),
            dislike_off: make_icon(draw_dislike_outline, WHITE),
            dislike_on: make_icon(draw_dislike_filled, RED),
            prev: make_icon(draw_prev, WHITE),
            play: make_icon(draw_play, WHITE),
            pause: make_icon(draw_pause, WHITE),
            next: make_icon(draw_next, WHITE),
            like_off: make_icon(draw_heart_outline, WHITE),
            like_on: make_icon(draw_heart_filled, RED),
            repeat_off: make_icon(draw_repeat, WHITE),
            repeat_all: make_icon(draw_repeat, ACCENT),
            repeat_one: make_icon(draw_repeat_one, ACCENT),
        }
    }
}

impl Drop for IconSet {
    fn drop(&mut self) {
        let icons = [
            self.shuffle_off,
            self.shuffle_on,
            self.dislike_off,
            self.dislike_on,
            self.prev,
            self.play,
            self.pause,
            self.next,
            self.like_off,
            self.like_on,
            self.repeat_off,
            self.repeat_all,
            self.repeat_one,
        ];
        unsafe {
            for h in icons {
                if !h.is_invalid() {
                    let _ = DestroyIcon(h);
                }
            }
        }
    }
}

#[derive(Default)]
struct Bar {
    hwnd: HWND,
    taskbar: Option<ITaskbarList3>,
    icons: Option<IconSet>,
    added: bool,
    last: Option<ThumbState>,
}

thread_local! {
    static BAR: RefCell<Bar> = RefCell::new(Bar::default());
}

pub fn taskbar_created_msg() -> u32 {
    *MSG_TASKBAR_CREATED.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) })
}

pub fn set_callback(cb: Arc<dyn Fn(Command) + Send + Sync>) {
    if let Ok(mut slot) = CALLBACK.lock() {
        *slot = Some(cb);
    }
}

pub fn clear_callback() {
    if let Ok(mut slot) = CALLBACK.lock() {
        *slot = None;
    }
}

pub fn attach(hwnd: HWND) {
    BAR.with(|cell| {
        let mut bar = cell.borrow_mut();
        if bar.hwnd != hwnd {
            bar.hwnd = hwnd;
            bar.added = false;
            bar.last = None;
        }
        let state = bar.last.unwrap_or_default();
        try_flush(&mut bar, state);
    });
}

pub fn on_taskbar_created(hwnd: HWND) {
    BAR.with(|cell| {
        let mut bar = cell.borrow_mut();
        bar.hwnd = hwnd;
        bar.taskbar = None;
        bar.added = false;
        if let Some(state) = bar.last {
            try_flush(&mut bar, state);
        }
    });
}

pub fn on_destroy(hwnd: HWND) {
    BAR.with(|cell| {
        let mut bar = cell.borrow_mut();
        if bar.hwnd == hwnd {
            bar.hwnd = HWND::default();
            bar.taskbar = None;
            bar.icons = None;
            bar.added = false;
            bar.last = None;
        }
    });
}

pub fn sync(state: ThumbState) {
    BAR.with(|cell| {
        let mut bar = cell.borrow_mut();
        if bar.added && bar.last == Some(state) {
            return;
        }
        bar.last = Some(state);
        if !bar.hwnd.is_invalid() {
            try_flush(&mut bar, state);
        }
    });
}

pub fn handle_command(id: u32) -> bool {
    let cmd = match id {
        BTN_SHUFFLE => Command::Shuffle,
        BTN_DISLIKE => Command::Dislike,
        BTN_PREV => Command::Prev,
        BTN_TOGGLE => Command::Toggle,
        BTN_NEXT => Command::Next,
        BTN_LIKE => Command::Like,
        BTN_REPEAT => Command::Repeat,
        _ => return false,
    };
    let cb = CALLBACK.lock().ok().and_then(|s| s.clone());
    if let Some(cb) = cb {
        cb(cmd);
    }
    true
}

fn ensure_taskbar(bar: &mut Bar) -> bool {
    if bar.taskbar.is_some() {
        return true;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(tb): windows::core::Result<ITaskbarList3> = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) else {
            return false;
        };
        if tb.HrInit().is_err() {
            return false;
        }
        bar.taskbar = Some(tb);
    }
    true
}

fn try_flush(bar: &mut Bar, state: ThumbState) {
    if bar.hwnd.is_invalid() || !ensure_taskbar(bar) {
        return;
    }
    let icons = bar.icons.get_or_insert_with(IconSet::new);
    let buttons = build_buttons(icons, state);
    let Some(tb) = &bar.taskbar else { return };
    unsafe {
        if !bar.added {
            if tb.ThumbBarAddButtons(bar.hwnd, &buttons).is_ok() {
                bar.added = true;
            }
        } else if tb.ThumbBarUpdateButtons(bar.hwnd, &buttons).is_err() {
            bar.added = false;
        }
    }
}

fn build_buttons(ic: &IconSet, s: ThumbState) -> [THUMBBUTTON; 7] {
    let lang = s.lang;
    let shuffle_tip = S::Shuffle.get(lang);
    let dislike_tip = if s.disliked { S::RemoveDislike.get(lang) } else { S::Dislike.get(lang) };
    let prev_tip = S::TrayPrevTrack.get(lang);
    let toggle_tip = if s.playing { S::TrayPause.get(lang) } else { S::TrayPlayTrack.get(lang) };
    let next_tip = S::TrayNextTrack.get(lang);
    let like_tip = if s.liked { S::Unlike.get(lang) } else { S::Like.get(lang) };
    let repeat_tip = match (s.repeat, lang) {
        (Repeat::Off, Lang::Ru) => "Повтор: выкл",
        (Repeat::All, Lang::Ru) => "Повтор: все",
        (Repeat::One, Lang::Ru) => "Повтор: один трек",
        (Repeat::Off, Lang::En) => "Repeat: off",
        (Repeat::All, Lang::En) => "Repeat: all",
        (Repeat::One, Lang::En) => "Repeat: one",
    };

    [
        thumb_btn(BTN_SHUFFLE, if s.shuffle { ic.shuffle_on } else { ic.shuffle_off }, shuffle_tip, true),
        thumb_btn(BTN_DISLIKE, if s.disliked { ic.dislike_on } else { ic.dislike_off }, dislike_tip, s.has_track),
        thumb_btn(BTN_PREV, ic.prev, prev_tip, s.has_track && s.has_prev),
        thumb_btn(BTN_TOGGLE, if s.playing { ic.pause } else { ic.play }, toggle_tip, s.has_track),
        thumb_btn(BTN_NEXT, ic.next, next_tip, s.has_track && s.has_next),
        thumb_btn(BTN_LIKE, if s.liked { ic.like_on } else { ic.like_off }, like_tip, s.has_track),
        thumb_btn(
            BTN_REPEAT,
            match s.repeat {
                Repeat::Off => ic.repeat_off,
                Repeat::All => ic.repeat_all,
                Repeat::One => ic.repeat_one,
            },
            repeat_tip,
            true,
        ),
    ]
}

fn thumb_btn(id: u32, icon: HICON, tip: &str, enabled: bool) -> THUMBBUTTON {
    let mut sz_tip = [0u16; 260];
    for (i, u) in tip.encode_utf16().take(259).enumerate() {
        sz_tip[i] = u;
    }
    THUMBBUTTON { dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS, iId: id, iBitmap: 0, hIcon: icon, szTip: sz_tip, dwFlags: if enabled { THBF_ENABLED } else { THBF_DISABLED } }
}

fn make_icon(draw: fn(f32, f32) -> f32, rgb: [u8; 3]) -> HICON {
    let sz = ICON_PX;
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: sz,
            biHeight: -sz,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    unsafe {
        let Ok(color_bmp) = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            return HICON::default();
        };
        if bits.is_null() {
            let _ = DeleteObject(color_bmp.into());
            return HICON::default();
        }
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u8>(), (sz * sz * 4) as usize);
        let samples = [0.25f32, 0.75f32];
        for y in 0..sz {
            for x in 0..sz {
                let mut acc = 0.0f32;
                for &sy in &samples {
                    for &sx in &samples {
                        let px = (x as f32 + sx) / sz as f32;
                        let py = (y as f32 + sy) / sz as f32;
                        acc += draw(px, py).clamp(0.0, 1.0);
                    }
                }
                let a = (acc * 0.25).clamp(0.0, 1.0);
                let idx = ((y * sz + x) * 4) as usize;
                let rf = rgb[0] as f32 * a;
                let gf = rgb[1] as f32 * a;
                let bf = rgb[2] as f32 * a;
                pixels[idx] = bf.round() as u8;
                pixels[idx + 1] = gf.round() as u8;
                pixels[idx + 2] = rf.round() as u8;
                pixels[idx + 3] = (a * 255.0).round() as u8;
            }
        }
        let mask_stride = ((sz + 31) / 32) * 4;
        let mask_data = vec![0u8; (mask_stride * sz) as usize];
        let mask_bmp = CreateBitmap(sz, sz, 1, 1, Some(mask_data.as_ptr().cast()));
        let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask_bmp, hbmColor: color_bmp };
        let hicon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color_bmp.into());
        if !mask_bmp.is_invalid() {
            let _ = DeleteObject(mask_bmp.into());
        }
        hicon
    }
}

fn fill(d: f32) -> f32 {
    (0.5 - d / 0.032).clamp(0.0, 1.0)
}

fn stroke(d: f32, half_w: f32) -> f32 {
    fill(d - half_w)
}

fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (vx, vy) = (bx - ax, by - ay);
    let (wx, wy) = (px - ax, py - ay);
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 1e-6 { ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let (dx, dy) = (wx - vx * t, wy - vy * t);
    (dx * dx + dy * dy).sqrt()
}

fn tri_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    let e0 = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let e1 = (c[0] - b[0]) * (p[1] - b[1]) - (c[1] - b[1]) * (p[0] - b[0]);
    let e2 = (a[0] - c[0]) * (p[1] - c[1]) - (a[1] - c[1]) * (p[0] - c[0]);
    let inside = (e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0) || (e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0);
    let d = seg_dist(p[0], p[1], a[0], a[1], b[0], b[1]).min(seg_dist(p[0], p[1], b[0], b[1], c[0], c[1])).min(seg_dist(p[0], p[1], c[0], c[1], a[0], a[1]));
    if inside { -d } else { d }
}

fn rrect_dist(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let dx = (px - cx).abs() - hx + r;
    let dy = (py - cy).abs() - hy + r;
    let out = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    out + dx.max(dy).min(0.0) - r
}

fn heart_dist(x: f32, y: f32) -> f32 {
    // Heart centered around (0.5, 0.52), pointing downward (+y).
    let px = (x - 0.5).abs() / 0.30;
    let py = (0.54 - y) / 0.30;
    let d_lobe = ((px - 0.52).powi(2) + (py - 0.34).powi(2)).sqrt() - 0.52;
    let d_bot = tri_dist([px, py], [0.0, -0.78], [1.01, 0.24], [0.0, 0.34]);
    d_lobe.min(d_bot) * 0.30
}

fn draw_play(x: f32, y: f32) -> f32 {
    fill(tri_dist([x, y], [0.31, 0.20], [0.31, 0.80], [0.80, 0.50]))
}

fn draw_pause(x: f32, y: f32) -> f32 {
    fill(rrect_dist(x, y, 0.36, 0.50, 0.085, 0.29, 0.03).min(rrect_dist(x, y, 0.64, 0.50, 0.085, 0.29, 0.03)))
}

fn draw_next(x: f32, y: f32) -> f32 {
    let t = tri_dist([x, y], [0.22, 0.23], [0.22, 0.77], [0.65, 0.50]);
    let b = rrect_dist(x, y, 0.73, 0.50, 0.055, 0.27, 0.02);
    fill(t.min(b))
}

fn draw_prev(x: f32, y: f32) -> f32 {
    draw_next(1.0 - x, y)
}

fn draw_heart_filled(x: f32, y: f32) -> f32 {
    fill(heart_dist(x, y))
}

fn draw_heart_outline(x: f32, y: f32) -> f32 {
    stroke(heart_dist(x, y).abs(), 0.036)
}

fn draw_dislike_outline(x: f32, y: f32) -> f32 {
    let h = stroke(heart_dist(x, y).abs(), 0.036);
    let slash = stroke(seg_dist(x, y, 0.20, 0.20, 0.80, 0.80), 0.036);
    h.max(slash)
}

fn draw_dislike_filled(x: f32, y: f32) -> f32 {
    let h = fill(heart_dist(x, y));
    let cut = fill(seg_dist(x, y, 0.20, 0.20, 0.80, 0.80) - 0.035);
    let slash = stroke(seg_dist(x, y, 0.20, 0.20, 0.80, 0.80), 0.034);
    (h * (1.0 - cut * 0.65)).max(slash)
}

fn draw_shuffle(x: f32, y: f32) -> f32 {
    let hw = 0.033;
    let d1 = seg_dist(x, y, 0.16, 0.30, 0.36, 0.30).min(seg_dist(x, y, 0.36, 0.30, 0.64, 0.70)).min(seg_dist(x, y, 0.64, 0.70, 0.82, 0.70));
    let d2 = seg_dist(x, y, 0.16, 0.70, 0.36, 0.70).min(seg_dist(x, y, 0.36, 0.70, 0.64, 0.30)).min(seg_dist(x, y, 0.64, 0.30, 0.82, 0.30));
    let a1 = seg_dist(x, y, 0.72, 0.20, 0.84, 0.30).min(seg_dist(x, y, 0.72, 0.40, 0.84, 0.30));
    let a2 = seg_dist(x, y, 0.72, 0.60, 0.84, 0.70).min(seg_dist(x, y, 0.72, 0.80, 0.84, 0.70));
    stroke(d1.min(d2).min(a1).min(a2), hw)
}

fn draw_repeat(x: f32, y: f32) -> f32 {
    let hw = 0.033;
    // Top bar going right + left hook
    let top = seg_dist(x, y, 0.24, 0.30, 0.76, 0.30).min(seg_dist(x, y, 0.20, 0.34, 0.20, 0.50)).min(seg_dist(x, y, 0.20, 0.34, 0.24, 0.30));
    let top_arrow = seg_dist(x, y, 0.67, 0.20, 0.79, 0.30).min(seg_dist(x, y, 0.67, 0.40, 0.79, 0.30));
    // Bottom bar going left + right hook
    let bot = seg_dist(x, y, 0.24, 0.70, 0.76, 0.70).min(seg_dist(x, y, 0.80, 0.50, 0.80, 0.66)).min(seg_dist(x, y, 0.80, 0.66, 0.76, 0.70));
    let bot_arrow = seg_dist(x, y, 0.33, 0.60, 0.21, 0.70).min(seg_dist(x, y, 0.33, 0.80, 0.21, 0.70));
    stroke(top.min(top_arrow).min(bot).min(bot_arrow), hw)
}

fn draw_repeat_one(x: f32, y: f32) -> f32 {
    let base = draw_repeat(x, y);
    let one = stroke(seg_dist(x, y, 0.50, 0.41, 0.50, 0.59).min(seg_dist(x, y, 0.45, 0.45, 0.50, 0.41)), 0.028);
    base.max(one)
}
