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

pub fn hold(app: &rune::AppHandle<crate::app::State>) -> bool {
    let Some(p) = WINDOW.lock().ok().and_then(|w| w.as_ref().and_then(rune::WindowHandle::placement)) else { return false };
    if p.full_screen || p.minimized {
        return false;
    }
    app.set_position(p.restore.map_or(p.position, |(position, _)| position));
    p.maximized
}

pub fn maximized() -> Option<bool> {
    WINDOW.lock().ok().and_then(|w| w.as_ref().and_then(rune::WindowHandle::placement)).map(|p| p.maximized)
}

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

pub fn clamp_pos(position: (i32, i32), size: (f32, f32)) -> (i32, i32) {
    super::sys::monitor_work_area(position, size)
}
