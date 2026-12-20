//! The window reopens where it was closed: its frame, its size and whether it was maximized are
//! saved (`window.json`) when it closes, and given to RUNE before it opens next time, unless that
//! place is no longer on any display (a monitor unplugged since).

use std::sync::Mutex;

use crate::store::{SavedWindow, Store};

static WINDOW: Mutex<Option<rune::WindowHandle>> = Mutex::new(None);

pub fn keep_window(handle: &rune::WindowHandle) {
    #[cfg(windows)]
    super::resize::install(handle);
    if let Ok(mut w) = WINDOW.lock() {
        *w = Some(handle.clone());
    }
}

/// Saves where the window is now; a maximized or minimized one saves the frame restoring it
/// returns to. Call it on the UI thread.
pub fn save(store: &Store) {
    let Some(p) = WINDOW.lock().ok().and_then(|w| w.as_ref().and_then(rune::WindowHandle::placement)) else { return };
    if p.full_screen {
        return;
    }
    if p.minimized && p.restore.is_none() {
        return;
    }
    let (position, size) = p.restore.unwrap_or((p.position, p.content_size));
    store.save_window(&SavedWindow { position, size, scale: p.scale, maximized: p.maximized });
}

/// Before the window hides. It gives its GPU back then and RUNE makes it again on the next
/// open, so RUNE is told where the window stands now. Returns whether it was maximized, which
/// a remade window doesn't keep on its own.
pub fn hold(app: &rune::AppHandle<crate::app::State>) -> bool {
    let Some(p) = WINDOW.lock().ok().and_then(|w| w.as_ref().and_then(rune::WindowHandle::placement)) else { return false };
    if p.full_screen || p.minimized {
        return false;
    }
    app.set_position(p.restore.map_or(p.position, |(position, _)| position));
    p.maximized
}

/// Whether the window is maximized now. None while it doesn't exist.
pub fn maximized() -> Option<bool> {
    WINDOW.lock().ok().and_then(|w| w.as_ref().and_then(rune::WindowHandle::placement)).map(|p| p.maximized)
}

/// Whether a rectangle intersects any connected display (cross-platform via `rune::displays`).
pub fn rect_on_screen(position: (i32, i32), size: (u32, u32)) -> bool {
    let displays = rune::displays();
    if displays.is_empty() {
        return true;
    }
    let (x, y) = position;
    let (r, b) = (x + (size.0 as i32).max(1), y + (size.1 as i32).max(1));
    displays.iter().any(|d| {
        let (dx, dy) = d.position;
        let (dr, db) = (dx + d.size.0 as i32, dy + d.size.1 as i32);
        x < dr && r > dx && y < db && b > dy
    })
}

/// Clamps a window's `(x, y)` position so the entire window stays inside the nearest monitor's work area.
#[cfg(windows)]
pub fn clamp_pos(position: (i32, i32), size: (f32, f32)) -> (i32, i32) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect};
    let (x, y) = position;
    let w = size.0.round().max(1.0) as i32;
    let h = size.1.round().max(1.0) as i32;
    let rect = RECT { left: x, top: y, right: x + w, bottom: y + h };
    // SAFETY: plain read-only monitor query with initialized struct size.
    let mon = unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST) };
    if mon.is_invalid() {
        return position;
    }
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: `mon` is a valid monitor handle checked above and `info.cbSize` is initialized.
    if unsafe { GetMonitorInfoW(mon, &mut info) }.as_bool() {
        let wa = info.rcWork;
        let max_x = (wa.right - w).max(wa.left);
        let max_y = (wa.bottom - h).max(wa.top);
        return (x.clamp(wa.left, max_x), y.clamp(wa.top, max_y));
    }
    position
}

#[cfg(not(windows))]
pub fn clamp_pos(position: (i32, i32), _size: (f32, f32)) -> (i32, i32) {
    position
}
