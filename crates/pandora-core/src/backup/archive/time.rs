//! Converting file times to and from the zip format, which has no time zone.

use super::{DateTime, Datelike, Local, SystemTime, TimeZone, Timelike};

/// The time of a file, as the zip format keeps it.
///
/// The format has no time zone and no seconds below two, so the time is
/// rounded down to the nearest two seconds.
pub(super) fn zip_time(time: SystemTime) -> zip::DateTime {
    let local: DateTime<Local> = time.into();

    let year = u16::try_from(local.year()).unwrap_or(1980);
    let month = u8::try_from(local.month()).unwrap_or(1);
    let day = u8::try_from(local.day()).unwrap_or(1);
    let hour = u8::try_from(local.hour()).unwrap_or(0);
    let minute = u8::try_from(local.minute()).unwrap_or(0);
    let second = u8::try_from(local.second() / 2 * 2).unwrap_or(0);

    zip::DateTime::from_date_and_time(year, month, day, hour, minute, second)
        .unwrap_or_else(|_| zip::DateTime::default_for_write())
}

/// The time a zip entry keeps, as a system time.
pub(super) fn entry_time(date: zip::DateTime) -> Option<SystemTime> {
    Local
        .with_ymd_and_hms(
            i32::from(date.year()),
            u32::from(date.month()),
            u32::from(date.day()),
            u32::from(date.hour()),
            u32::from(date.minute()),
            u32::from(date.second()),
        )
        .single()
        .map(SystemTime::from)
}
