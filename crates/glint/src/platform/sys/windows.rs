use std::os::windows::io::IntoRawHandle;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect};
use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle};

pub fn attach_parent_console() {
    let missing = |h: HANDLE| h.is_null() || h == INVALID_HANDLE_VALUE;
    unsafe {
        let (out, err) = (GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE));
        if !missing(out) && !missing(err) {
            return;
        }
        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            return;
        }
        for (slot, now) in [(STD_OUTPUT_HANDLE, out), (STD_ERROR_HANDLE, err)] {
            if missing(now)
                && let Ok(conout) = std::fs::OpenOptions::new().write(true).open("CONOUT$")
            {
                SetStdHandle(slot, conout.into_raw_handle() as HANDLE);
            }
        }
    }
}

pub fn monitor_work_area(position: (i32, i32), size: (f32, f32)) -> (i32, i32) {
    let (x, y) = position;
    let w = size.0.round().max(1.0) as i32;
    let h = size.1.round().max(1.0) as i32;
    let rect = RECT { left: x, top: y, right: x + w, bottom: y + h };
    let mon = unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST) };
    if mon.is_invalid() {
        return position;
    }
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if unsafe { GetMonitorInfoW(mon, &mut info) }.as_bool() {
        let wa = info.rcWork;
        let max_x = (wa.right - w).max(wa.left);
        let max_y = (wa.bottom - h).max(wa.top);
        return (x.clamp(wa.left, max_x), y.clamp(wa.top, max_y));
    }
    position
}

pub fn display_refresh_hz() -> Option<u32> {
    let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    let ok = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut mode) }.as_bool();
    if ok && (24..=1000).contains(&mode.dmDisplayFrequency) { Some(mode.dmDisplayFrequency) } else { None }
}
