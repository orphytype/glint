#![allow(clippy::undocumented_unsafe_blocks)]

macro_rules! dlog {
    ($($t:tt)*) => {
        if crate::platform::debug_on() {
            eprintln!("[desktop] {}", format_args!($($t)*));
        }
    };
}

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(windows)]
pub mod resize;
#[cfg(windows)]
pub mod smtc;
#[cfg(windows)]
pub mod windows;

#[cfg(windows)]
pub use windows::{
    attach_parent_console, display_refresh_hz, monitor_work_area, protect, sample_process_memory, system_info, trim_working_set, trim_working_set_if_above, unprotect,
};

#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)]
pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
    Some(plain.to_vec())
}

#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)]
pub fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
    Some(sealed.to_vec())
}

#[cfg(not(windows))]
pub fn monitor_work_area(position: (i32, i32), _size: (f32, f32)) -> (i32, i32) {
    position
}

#[cfg(not(windows))]
pub fn display_refresh_hz() -> Option<u32> {
    None
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

#[cfg(not(windows))]
pub fn trim_working_set_if_above(_threshold_bytes: usize) -> bool {
    false
}
