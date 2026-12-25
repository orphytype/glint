use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, mpsc};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::storage::Settings;

const MAX_FILE_BYTES: u64 = 512 * 1024;
const LOG_FILE: &str = "glint.log";
const PREV_FILE: &str = "glint.prev.log";
const SYS_FILE: &str = "system.txt";

static ENABLED: AtomicBool = AtomicBool::new(false);
static LOG_DIR: OnceLock<PathBuf> = OnceLock::new();
static TX: OnceLock<mpsc::SyncSender<Msg>> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

enum Msg {
    Line(String),
    Mem { stamp: String, reason: String, art: (usize, usize, usize, usize), gpu: (usize, usize, usize) },
    System(String),
    Clear,
}

pub fn init(dir: Option<PathBuf>, enabled: bool) {
    let _ = START.get_or_init(Instant::now);
    ENABLED.store(enabled, Ordering::Relaxed);
    let Some(dir) = dir else { return };
    let _ = LOG_DIR.set(dir.clone());
    let (tx, rx) = mpsc::sync_channel::<Msg>(256);
    if TX.set(tx).is_err() {
        return;
    }
    let _ = std::thread::Builder::new().name("glint-log".into()).spawn(move || writer_loop(&dir, rx));
    let panic_dir = LOG_DIR.get().cloned();
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(dir) = &panic_dir {
            let loc = info.location().map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column())).unwrap_or_else(|| "unknown".into());
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_owned()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "non-string panic payload".into()
            };
            append_capped(dir, &format!("{} [panic] {loc}: {msg}\n", stamp()));
        }
        prev_hook(info);
    }));
    if enabled {
        event("app", &format!("start version={} arch={} os={}", env!("CARGO_PKG_VERSION"), std::env::consts::ARCH, std::env::consts::OS));
    }
}

pub fn set_enabled(enabled: bool) {
    let prev = ENABLED.swap(enabled, Ordering::Relaxed);
    if !prev && enabled {
        event("app", "logging enabled");
    }
}

pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn event(category: &str, message: &str) {
    if !is_enabled() {
        return;
    }
    let Some(tx) = TX.get() else { return };
    let line = format!("{} [{category}] {message}\n", stamp());
    let _ = tx.try_send(Msg::Line(line));
}

pub fn log_memory(reason: &str, art: (usize, usize, usize, usize), gpu: (usize, usize, usize)) {
    if !is_enabled() {
        return;
    }
    let Some(tx) = TX.get() else { return };
    let _ = tx.try_send(Msg::Mem { stamp: stamp(), reason: reason.to_owned(), art, gpu });
}

pub fn write_system(settings: &Settings, install_method: &str, win_size: [f32; 2], gpu_adapter: &str) {
    if !is_enabled() {
        return;
    }
    let Some(tx) = TX.get() else { return };
    let text = build_system_info(settings, install_method, win_size, gpu_adapter);
    let _ = tx.try_send(Msg::System(text));
}

pub fn clear() {
    if let Some(tx) = TX.get() {
        let _ = tx.try_send(Msg::Clear);
    } else if let Some(dir) = LOG_DIR.get() {
        clear_files(dir);
    }
}

pub fn total_bytes() -> u64 {
    let Some(dir) = LOG_DIR.get() else { return 0 };
    [LOG_FILE, PREV_FILE, SYS_FILE].iter().filter_map(|name| fs::metadata(dir.join(name)).ok().map(|m| m.len())).sum()
}

pub fn read_tail(max_lines: usize) -> String {
    let Some(dir) = LOG_DIR.get() else { return String::new() };
    let raw = fs::read_to_string(dir.join(LOG_FILE)).unwrap_or_default();
    if raw.trim().is_empty() {
        return fs::read_to_string(dir.join(SYS_FILE)).unwrap_or_default();
    }
    let lines: Vec<&str> = raw.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

pub fn read_full_export() -> String {
    let Some(dir) = LOG_DIR.get() else { return String::new() };
    let mut out = String::new();
    for (title, name) in [("system.txt", SYS_FILE), ("glint.prev.log", PREV_FILE), ("glint.log", LOG_FILE)] {
        if let Ok(content) = fs::read_to_string(dir.join(name))
            && !content.trim().is_empty()
        {
            if !out.is_empty() {
                out.push_str("\n\n");
            }
            out.push_str("===== ");
            out.push_str(title);
            out.push_str(" =====\n");
            out.push_str(content.trim_end());
        }
    }
    out
}

fn stamp() -> String {
    let up = START.get_or_init(Instant::now).elapsed().as_secs_f64();
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (h, m, s) = ((secs / 3600) % 24, (secs / 60) % 60, secs % 60);
    format!("[{h:02}:{m:02}:{s:02} +{up:8.3}s]")
}

fn writer_loop(dir: &Path, rx: mpsc::Receiver<Msg>) {
    while let Ok(msg) = rx.recv() {
        match msg {
            Msg::Line(line) => append_capped(dir, &line),
            Msg::Mem { stamp, reason, art, gpu } => {
                let mem = sample_process_memory();
                let (dec_n, dec_mb, raw_n, raw_mb) = (art.0, art.1 as f64 / 1_048_576.0, art.2, art.3 as f64 / 1_048_576.0);
                let (pyrs, pyr_mb, ubufs) = (gpu.0, gpu.1 as f64 / 1_048_576.0, gpu.2);
                let line = format!("{stamp} [mem] {reason}: {mem} art={dec_n}({dec_mb:.1}MiB) raw={raw_n}({raw_mb:.1}MiB) pyrs={pyrs}({pyr_mb:.1}MiB) ubufs={ubufs}\n");
                append_capped(dir, &line);
            }
            Msg::System(text) => {
                let _ = fs::create_dir_all(dir);
                let tmp = dir.join("system.txt.tmp");
                let dst = dir.join(SYS_FILE);
                if fs::write(&tmp, text.as_bytes()).is_ok() {
                    let _ = fs::rename(&tmp, &dst);
                }
            }
            Msg::Clear => clear_files(dir),
        }
    }
}

fn clear_files(dir: &Path) {
    for name in [LOG_FILE, PREV_FILE, SYS_FILE, "system.txt.tmp"] {
        let _ = fs::remove_file(dir.join(name));
    }
}

fn append_capped(dir: &Path, line: &str) {
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let active = dir.join(LOG_FILE);
    let len = fs::metadata(&active).map_or(0, |m| m.len());
    if len.saturating_add(line.len() as u64) > MAX_FILE_BYTES {
        let prev = dir.join(PREV_FILE);
        let _ = fs::remove_file(&prev);
        let _ = fs::rename(&active, &prev);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&active) {
        let _ = file.write_all(line.as_bytes());
    }
}

fn build_system_info(settings: &Settings, install_method: &str, win_size: [f32; 2], gpu: &str) -> String {
    let cores = std::thread::available_parallelism().map_or(0, usize::from);
    let (os_name, cpu_name, ram_mb, screen) = platform_system_info();
    let (w, h) = (win_size[0].round() as u32, win_size[1].round() as u32);
    format!(
        "Glint system summary (anonymized, local only)\n\
         app = Glint {}\n\
         arch = {}\n\
         install = {}\n\
         os = {}\n\
         cpu = {} ({} logical cores)\n\
         ram_total_mb = {}\n\
         gpu_adapter = {}\n\
         display = {}\n\
         window = {}x{}\n\
         settings = theme:{:?} reduce_motion:{} quality:{:?} layout:{:?} butterflies:{}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        install_method,
        os_name,
        cpu_name,
        cores,
        ram_mb,
        gpu,
        screen,
        w,
        h,
        settings.theme,
        settings.reduce_motion,
        settings.quality,
        settings.player_layout,
        settings.butterflies,
    )
}

#[cfg(windows)]
pub fn trim_working_set() {
    // SAFETY: GetCurrentProcess returns a valid pseudo-handle and K32EmptyWorkingSet only trims resident pages.
    unsafe {
        let _ = windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet(windows_sys::Win32::System::Threading::GetCurrentProcess());
    }
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

#[cfg(windows)]
pub fn trim_working_set_if_above(threshold_bytes: usize) -> bool {
    use windows_sys::Win32::System::ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut counters = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: GetCurrentProcess returns a valid pseudo-handle and `counters` is properly sized.
    let proc = unsafe { GetCurrentProcess() };
    // SAFETY: `counters` is valid for writes up to `counters.cb`.
    let ok = unsafe { K32GetProcessMemoryInfo(proc, (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), counters.cb) };
    if ok != 0 && counters.WorkingSetSize > threshold_bytes {
        // SAFETY: `proc` is the current process pseudo-handle.
        unsafe {
            let _ = K32EmptyWorkingSet(proc);
        }
        return true;
    }
    false
}

#[cfg(not(windows))]
pub fn trim_working_set_if_above(_threshold_bytes: usize) -> bool {
    false
}

#[cfg(windows)]
fn platform_system_info() -> (String, String, u64, String) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    let os = win_os_string();
    let cpu = win_reg_string(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").unwrap_or_else(|| "unknown".into());
    let mut mem = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: `mem` has `dwLength` initialized to its exact struct size.
    let ram_mb = if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 { mem.ullTotalPhys / (1024 * 1024) } else { 0 };
    // SAFETY: GetSystemMetrics with standard screen metric constants has no preconditions.
    let (sx, sy) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    (os, cpu.trim().to_owned(), ram_mb, format!("{sx}x{sy}"))
}

#[cfg(windows)]
fn win_os_string() -> String {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = win_reg_string(key, "CurrentBuildNumber").unwrap_or_default();
    let build_num = build.parse::<u32>().unwrap_or(0);
    let display = win_reg_string(key, "DisplayVersion").unwrap_or_default();
    let edition = win_reg_string(key, "EditionID").unwrap_or_default();
    let ubr = win_reg_dword(key, "UBR");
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

#[cfg(windows)]
fn win_reg_string(subkey: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut bytes: u32 = 0;
    // SAFETY: `sub` and `val` are NUL-terminated UTF-16 strings; `bytes` is a valid out-pointer.
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut bytes) };
    if status != 0 || !(2..=4096).contains(&bytes) {
        return None;
    }
    let mut buf = vec![0u16; (bytes as usize).div_ceil(2)];
    // SAFETY: `buf` has at least `bytes` bytes allocated.
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut bytes) };
    if status != 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

#[cfg(windows)]
fn win_reg_dword(subkey: &str, value: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};

    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut data: u32 = 0;
    let mut bytes: u32 = size_of::<u32>() as u32;
    // SAFETY: `sub` and `val` are NUL-terminated UTF-16 strings; `data` is a valid u32 out-buffer.
    let status = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut data as *mut u32).cast(), &mut bytes) };
    (status == 0).then_some(data)
}

#[cfg(windows)]
pub fn sample_process_memory() -> String {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_WRITECOMBINE, VirtualQuery};
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut counters = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: `GetCurrentProcess` returns a valid pseudo-handle and `counters` is sized with `cb`.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), counters.cb) };
    let (ws_mb, priv_mb) = if ok != 0 { (counters.WorkingSetSize as f64 / 1_048_576.0, counters.PrivateUsage as f64 / 1_048_576.0) } else { (0.0, 0.0) };

    let mut addr: usize = 0;
    let mut wc_bytes: u64 = 0;
    let mut mbi = MEMORY_BASIC_INFORMATION::default();
    let mbi_size = size_of::<MEMORY_BASIC_INFORMATION>();
    for _ in 0..65_536 {
        // SAFETY: `VirtualQuery` accepts any address and writes at most `mbi_size` bytes into `mbi`.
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

#[cfg(target_os = "linux")]
fn platform_system_info() -> (String, String, u64, String) {
    let pretty = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).map(|v| v.trim_matches('"').to_owned()))
        .unwrap_or_else(|| "Linux".into());
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").ok().map(|s| s.trim().to_owned()).unwrap_or_default();
    let os = if kernel.is_empty() { pretty } else { format!("{pretty} (kernel {kernel})") };
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("model name")).and_then(|r| r.split_once(':')).map(|(_, v)| v.trim().to_owned()))
        .unwrap_or_else(|| "unknown".into());
    let ram_mb = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("MemTotal:")).and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok()))
        .map_or(0, |kb| kb / 1024);
    (os, cpu, ram_mb, "unknown".into())
}

#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn sample_process_memory() -> String {
    let rss_kb = fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmRSS:")).and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok()))
        .unwrap_or(0);
    format!("rss={:.1}MiB", rss_kb as f64 / 1024.0)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn platform_system_info() -> (String, String, u64, String) {
    let os = std::env::consts::OS.to_owned();
    let ram_mb = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("MemTotal:")).and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok()))
        .map_or(0, |kb| kb / 1024);
    (os, "unknown".into(), ram_mb, "unknown".into())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "android")))]
pub fn sample_process_memory() -> String {
    "mem=n/a".into()
}
