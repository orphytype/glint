use std::os::windows::io::IntoRawHandle;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect};
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle};
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_WRITECOMBINE, VirtualQuery};
use windows_sys::Win32::System::ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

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

pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: plain.len() as u32, pbData: plain.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let ok = CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out);
        if ok == 0 || out.pbData.is_null() {
            return None;
        }
        let sealed = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Some(sealed)
    }
}

pub fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: sealed.len() as u32, pbData: sealed.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let ok = CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out);
        if ok == 0 || out.pbData.is_null() {
            return None;
        }
        let plain = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Some(plain)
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

pub fn system_info() -> (String, String, u64, String) {
    let os = os_string();
    let cpu = reg_string(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").unwrap_or_else(|| "unknown".into());
    let mut mem = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let ram_mb = if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 { mem.ullTotalPhys / (1024 * 1024) } else { 0 };
    let (sx, sy) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    (os, cpu.trim().to_owned(), ram_mb, format!("{sx}x{sy}"))
}

fn os_string() -> String {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = reg_string(key, "CurrentBuildNumber").unwrap_or_default();
    let build_num = build.parse::<u32>().unwrap_or(0);
    let display = reg_string(key, "DisplayVersion").unwrap_or_default();
    let edition = reg_string(key, "EditionID").unwrap_or_default();
    let ubr = reg_dword(key, "UBR");
    let major = if build_num >= 22000 { "Windows 11" } else { "Windows 10" };
    let build_full = match ubr {
        Some(u) if !build.is_empty() => format!("{build}.{u}"),
        _ => build,
    };
    let mut out = major.to_owned();
    if !edition.is_empty() {
        out.push(' ');
        out.push_str(&edition);
    }
    if !display.is_empty() {
        out.push(' ');
        out.push_str(&display);
    }
    if !build_full.is_empty() {
        out.push_str(" (build ");
        out.push_str(&build_full);
        out.push(')');
    }
    out
}

fn reg_string(subkey: &str, value: &str) -> Option<String> {
    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut bytes: u32 = 0;
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut bytes) };
    if status != 0 || !(2..=4096).contains(&bytes) {
        return None;
    }
    let mut buf = vec![0u16; (bytes as usize).div_ceil(2)];
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut bytes) };
    if status != 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn reg_dword(subkey: &str, value: &str) -> Option<u32> {
    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut data: u32 = 0;
    let mut bytes: u32 = size_of::<u32>() as u32;
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut data as *mut u32).cast(), &mut bytes) };
    (status == 0).then_some(data)
}

pub fn trim_working_set() {
    unsafe {
        let _ = K32EmptyWorkingSet(GetCurrentProcess());
    }
}

pub fn trim_working_set_if_above(threshold_bytes: usize) -> bool {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    let proc = unsafe { GetCurrentProcess() };
    let ok = unsafe { K32GetProcessMemoryInfo(proc, (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), counters.cb) };
    if ok != 0 && counters.WorkingSetSize > threshold_bytes {
        unsafe {
            let _ = K32EmptyWorkingSet(proc);
        }
        return true;
    }
    false
}

pub fn sample_process_memory() -> String {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), counters.cb) };
    let (ws_mb, priv_mb) = if ok != 0 { (counters.WorkingSetSize as f64 / 1_048_576.0, counters.PrivateUsage as f64 / 1_048_576.0) } else { (0.0, 0.0) };

    let mut addr: usize = 0;
    let mut wc_bytes: u64 = 0;
    let mut mbi = MEMORY_BASIC_INFORMATION::default();
    let mbi_size = size_of::<MEMORY_BASIC_INFORMATION>();
    for _ in 0..65_536 {
        let ret = unsafe { VirtualQuery(addr as *const core::ffi::c_void, &mut mbi, mbi_size) };
        if ret == 0 || mbi.RegionSize == 0 {
            break;
        }
        if mbi.State == MEM_COMMIT && mbi.Type == MEM_PRIVATE && (mbi.Protect & PAGE_WRITECOMBINE) != 0 {
            wc_bytes = wc_bytes.saturating_add(mbi.RegionSize as u64);
        }
        match addr.checked_add(mbi.RegionSize) {
            Some(next) if next > addr => addr = next,
            _ => break,
        }
    }
    let wc_mb = wc_bytes as f64 / 1_048_576.0;
    format!("ws={ws_mb:.1}MiB priv={priv_mb:.1}MiB wc={wc_mb:.1}MiB")
}
