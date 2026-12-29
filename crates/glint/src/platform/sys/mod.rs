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
pub mod thumbbar;
#[cfg(windows)]
pub mod windows;

#[cfg(windows)]
pub use windows::{attach_parent_console, display_refresh_hz, monitor_work_area};

#[cfg(not(windows))]
pub fn monitor_work_area(position: (i32, i32), _size: (f32, f32)) -> (i32, i32) {
    position
}

#[cfg(not(windows))]
pub fn display_refresh_hz() -> Option<u32> {
    None
}
