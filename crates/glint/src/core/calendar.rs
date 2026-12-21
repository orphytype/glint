#[cfg(not(any(windows, unix)))]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(feature = "dev-tools")]
static DEV_FORCE_HOLIDAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(feature = "dev-tools")]
pub fn dev_force_holiday() -> bool {
    DEV_FORCE_HOLIDAY.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(feature = "dev-tools")]
pub fn set_dev_force_holiday(on: bool) {
    DEV_FORCE_HOLIDAY.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(windows)]
pub fn local_calendar_date() -> Option<(u16, u8, u8, u8)> {
    let mut st = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    #[allow(clippy::undocumented_unsafe_blocks)]
    unsafe {
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut st);
    }
    if st.wYear == 0 || !(1..=12).contains(&st.wMonth) || !(1..=31).contains(&st.wDay) {
        return None;
    }
    Some((st.wYear, st.wMonth as u8, st.wDay as u8, (st.wHour as u8).min(23)))
}

#[cfg(unix)]
pub fn local_calendar_date() -> Option<(u16, u8, u8, u8)> {
    #[allow(clippy::undocumented_unsafe_blocks)]
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        if now == -1 {
            return None;
        }
        let mut tm = std::mem::MaybeUninit::<libc::tm>::zeroed();
        if libc::localtime_r(&now, tm.as_mut_ptr()).is_null() {
            return None;
        }
        let tm = tm.assume_init();
        let year = (tm.tm_year + 1900).max(0) as u16;
        let month = (tm.tm_mon + 1).clamp(1, 12) as u8;
        let day = tm.tm_mday.clamp(1, 31) as u8;
        let hour = tm.tm_hour.clamp(0, 23) as u8;
        Some((year, month, day, hour))
    }
}

#[cfg(not(any(windows, unix)))]
pub fn local_calendar_date() -> Option<(u16, u8, u8, u8)> {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let hour = (secs_of_day / 3_600).clamp(0, 23) as u8;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1).clamp(1, 31) as u8;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }).clamp(1, 12) as u8;
    let year = (y + i64::from(month <= 2)).max(0) as u16;
    Some((year, month, day, hour))
}

pub fn upcoming_new_year() -> u16 {
    local_calendar_date().map_or(2027, |(year, month, day, _)| if month == 1 && day <= 10 { year } else { year.saturating_add(1) })
}

pub fn holiday_season_year() -> Option<u16> {
    #[cfg(feature = "dev-tools")]
    if dev_force_holiday() {
        return Some(upcoming_new_year());
    }
    let (year, month, day, _) = local_calendar_date()?;
    if month == 12 && day >= 15 {
        Some(year.saturating_add(1))
    } else if month == 1 && day <= 10 {
        Some(year)
    } else {
        None
    }
}

pub fn is_holiday_season() -> bool {
    holiday_season_year().is_some()
}
