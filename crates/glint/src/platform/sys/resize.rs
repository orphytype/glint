use rune::raw_window_handle::RawWindowHandle;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetClientRect, KillTimer, SIZE_RESTORED, SetTimer, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_MOVING, WM_NCDESTROY, WM_PAINT, WM_SIZE, WM_TIMER,
};

const IDLE: usize = 0;
const DRAGGING: usize = 1;
const PENDING: usize = 2;

pub fn install(handle: &rune::WindowHandle) {
    let _ = handle.with_raw_handle(|handle| {
        if let RawWindowHandle::Win32(w) = handle.as_raw() {
            unsafe { SetWindowSubclass(w.hwnd.get() as HWND, Some(resize), resize as *const () as usize, IDLE) };
        }
    });
}

pub fn install_mini_clamp(handle: &rune::WindowHandle) {
    let _ = handle.with_raw_handle(|handle| {
        if let RawWindowHandle::Win32(w) = handle.as_raw() {
            unsafe { SetWindowSubclass(w.hwnd.get() as HWND, Some(mini_clamp), mini_clamp as *const () as usize, 0) };
        }
    });
}

unsafe extern "system" fn mini_clamp(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, id: usize, _data: usize) -> LRESULT {
    unsafe {
        match msg {
            WM_MOVING if lp != 0 => {
                let rect = &mut *(lp as *mut RECT);
                let mon = MonitorFromRect(rect, MONITOR_DEFAULTTONEAREST);
                if !mon.is_null() {
                    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                    if GetMonitorInfoW(mon, &mut info) != 0 {
                        let wa = info.rcWork;
                        let w = rect.right - rect.left;
                        let h = rect.bottom - rect.top;
                        let left = rect.left.clamp(wa.left, (wa.right - w).max(wa.left));
                        let top = rect.top.clamp(wa.top, (wa.bottom - h).max(wa.top));
                        rect.left = left;
                        rect.top = top;
                        rect.right = left + w;
                        rect.bottom = top + h;
                    }
                }
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(hwnd, Some(mini_clamp), id);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

unsafe extern "system" fn resize(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, id: usize, state: usize) -> LRESULT {
    unsafe {
        match msg {
            WM_ENTERSIZEMOVE => {
                SetWindowSubclass(hwnd, Some(resize), id, DRAGGING);
            }
            WM_SIZE if state != IDLE && wp == SIZE_RESTORED as usize && lp != 0 => {
                if state == PENDING {
                    return 0;
                }
                if SetTimer(hwnd, id, 32, None) != 0 {
                    SetWindowSubclass(hwnd, Some(resize), id, PENDING);
                    return 0;
                }
            }
            WM_PAINT if state == PENDING => return DefWindowProcW(hwnd, msg, wp, lp),
            WM_TIMER if wp == id => {
                if state == PENDING {
                    KillTimer(hwnd, id);
                    SetWindowSubclass(hwnd, Some(resize), id, DRAGGING);
                    deliver_size(hwnd);
                }
                return 0;
            }
            WM_EXITSIZEMOVE => {
                SetWindowSubclass(hwnd, Some(resize), id, IDLE);
                if state == PENDING {
                    KillTimer(hwnd, id);
                    deliver_size(hwnd);
                }
            }
            WM_SIZE if state == PENDING => {
                KillTimer(hwnd, id);
                SetWindowSubclass(hwnd, Some(resize), id, DRAGGING);
            }
            WM_NCDESTROY => {
                if state == PENDING {
                    KillTimer(hwnd, id);
                }
                RemoveWindowSubclass(hwnd, Some(resize), id);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

unsafe fn deliver_size(hwnd: HWND) {
    unsafe {
        let mut rect = RECT::default();
        if GetClientRect(hwnd, &mut rect) != 0 {
            let size = (rect.right as u32 & 0xffff) | ((rect.bottom as u32) << 16);
            DefSubclassProc(hwnd, WM_SIZE, SIZE_RESTORED as usize, size as LPARAM);
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
    }
}
