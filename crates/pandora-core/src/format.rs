//! Turning numbers and times into something people read.

/// A byte count, as people read it, such as `1.5 MB`.
///
/// Whole bytes are kept, so nothing is lost.
#[must_use]
pub fn human_bytes(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];

    let mut value = size;
    let mut unit = 0usize;
    let mut remainder = 0u64;

    while value >= 1024 && unit + 1 < UNITS.len() {
        remainder = value % 1024;
        value /= 1024;
        unit += 1;
    }

    if unit == 0 {
        return format!("{value} B");
    }

    let mut tenths = ((remainder * 10) + 512) / 1024;
    if tenths == 10 {
        value += 1;
        tenths = 0;
        if value == 1024 && unit + 1 < UNITS.len() {
            value = 1;
            unit += 1;
        }
    }

    if tenths == 0 {
        format!("{value} {}", UNITS[unit])
    } else {
        format!("{value}.{tenths} {}", UNITS[unit])
    }
}

/// How long ago something happened, in words.
///
/// `None` when the time cannot be worked out, which happens when the clock
/// is set before the file was made.
#[must_use]
pub fn time_ago(time: std::time::SystemTime) -> Option<String> {
    let seconds = time.elapsed().ok()?.as_secs();

    Some(match seconds {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{} min ago", seconds / 60),
        3600..=86_399 => format!("{} hours ago", seconds / 3600),
        _ => format!("{} days ago", seconds / 86_400),
    })
}

#[cfg(test)]
mod tests {
    use super::{human_bytes, time_ago};
    use std::time::{Duration, SystemTime};

    #[test]
    fn times_are_read_the_way_people_read_them() {
        let now = SystemTime::now();

        assert_eq!(time_ago(now), Some("just now".to_string()));
        assert_eq!(
            time_ago(now - Duration::from_mins(5)),
            Some("5 min ago".to_string())
        );
        assert_eq!(
            time_ago(now - Duration::from_hours(3)),
            Some("3 hours ago".to_string())
        );
        assert_eq!(
            time_ago(now - Duration::from_hours(24 * 5)),
            Some("5 days ago".to_string())
        );
    }

    #[test]
    fn byte_counts_are_read_the_way_people_read_them() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1024), "1 KB");
        assert_eq!(human_bytes(1536), "1.5 KB");
        assert_eq!(human_bytes(1024 * 1024), "1 MB");
        assert_eq!(human_bytes(42 * 1024 * 1024), "42 MB");
        assert_eq!(human_bytes(1500 * 1024 * 1024), "1.5 GB");
        assert_eq!(human_bytes(1023 * 1024 * 1024), "1023 MB");
        assert_eq!(human_bytes(1024 * 1024 - 1), "1 MB");
        assert_eq!(human_bytes(1024 * 1024 * 1024 - 1), "1 GB");
    }
}
