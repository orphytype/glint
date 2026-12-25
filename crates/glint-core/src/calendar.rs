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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

impl Season {
    pub fn from_month(month: u8) -> Season {
        match month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }
}

pub fn current_season() -> Season {
    local_calendar_date().map_or(Season::Winter, |(_, month, _, _)| Season::from_month(month))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Whole days elapsed since a release date using the user's local calendar date.
pub fn days_since_release(date: &str) -> Option<i64> {
    let s = date.trim();
    if s.len() < 10 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let rel = days_from_civil(y, m, d);
    let (ly, lm, ld, _) = local_calendar_date()?;
    let today = days_from_civil(i64::from(ly), i64::from(lm), i64::from(ld));
    Some(today - rel)
}

/// Returns `Some(true)` if the release instant has arrived, `Some(false)` if it is still in the future.
pub fn is_release_past(date: &str) -> Option<bool> {
    if let Some(ts) = crate::api::parse_iso_timestamp_secs(date)
        && let Ok(dur) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
    {
        return Some(dur.as_secs() as i64 >= ts);
    }
    days_since_release(date).map(|days| days >= 0)
}

pub fn is_album_released(a: &crate::api::Album) -> bool {
    a.is_already_released() || a.release_date.as_deref().and_then(is_release_past) == Some(true)
}
