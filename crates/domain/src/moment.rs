//! A point in time as the teacher wrote it: Unix seconds (what Moodle stores) plus her UTC offset (to show it back on her clock).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub unix: i64,
    pub offset_minutes: i32,
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

impl Moment {
    /// `(year, month, day, hour, minute, second)` on the clock of `offset_minutes` east of UTC.
    pub fn from_local(date: (i64, i64, i64), time: (i64, i64, i64), offset_minutes: i32) -> Moment {
        let seconds = days_from_civil(date.0, date.1, date.2) * 86400 + time.0 * 3600 + time.1 * 60 + time.2;
        Moment { unix: seconds - i64::from(offset_minutes) * 60, offset_minutes }
    }

    /// `20/01/2027 09:00` on the teacher's clock.
    pub fn local_text(&self) -> String {
        let local = self.unix + i64::from(self.offset_minutes) * 60;
        let (y, m, d) = civil_from_days(local.div_euclid(86400));
        let rest = local.rem_euclid(86400);
        format!("{d:02}/{m:02}/{y} {:02}:{:02}", rest / 3600, rest % 3600 / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_convert_a_local_time_with_offset_to_unix_seconds() {
        assert_eq!(Moment::from_local((2027, 1, 20), (9, 0, 0), 60).unix, 1800432000);
        assert_eq!(Moment::from_local((2024, 2, 29), (23, 59, 59), 0).unix, 1709251199);
    }

    #[test]
    fn should_show_the_time_on_the_teachers_clock_when_the_offset_is_not_zero() {
        assert_eq!(Moment::from_local((2027, 1, 20), (9, 0, 0), 60).local_text(), "20/01/2027 09:00");
        assert_eq!(Moment::from_local((2027, 7, 1), (0, 30, 0), 120).local_text(), "01/07/2027 00:30");
    }
}
