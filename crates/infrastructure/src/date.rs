//! Today's date, with no clock crate.

use std::time::{SystemTime, UNIX_EPOCH};

/// `AAAA-MM-DD` (UTC) for a number of days since 1970-01-01 (Howard Hinnant's civil-from-days).
pub fn date_from_days(days_since_epoch: i64) -> String {
    let days = days_since_epoch + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Today as `AAAA-MM-DD` (UTC).
pub fn today() -> String {
    date_from_days(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64)
}
