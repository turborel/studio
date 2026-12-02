//! The database's clock, read of the text the server writes a timestamp
//! as (RULES.md D77): how long a session has waited, run its statement or
//! held its transaction, counted from STATEMENT_BEGAN and TRANSACTION_BEGAN
//! to the CURRENT_TIMESTAMP of the same second
//! (`[DOC operator/11-monitoring.md What each session does]`), so Studio's
//! own clock, which may differ from the server's, plays no part.

/// The microseconds of a millisecond.
const MICROS_PER_MILLI: i64 = 1_000;
/// The microseconds of a second.
const MICROS_PER_SECOND: i64 = 1_000_000;
/// The seconds of a minute.
const SECONDS_PER_MINUTE: i64 = 60;
/// The seconds of an hour.
const SECONDS_PER_HOUR: i64 = 3_600;
/// The seconds of a day.
const SECONDS_PER_DAY: i64 = 86_400;
/// The digits of a fraction of a second a timestamp's text carries at most:
/// microseconds, as the server writes a TIMESTAMP WITH TIME ZONE.
const FRACTION_DIGITS: u32 = 6;
/// The ten each digit is worth over the next.
const TEN: i64 = 10;

// The days since 1970-01-01 of a civil date in the proleptic Gregorian
// calendar, by Howard Hinnant's `days_from_civil`: a year counted from
// March, so a leap day is the last of its year, in eras of 400 years.
/// The years of an era, after which the calendar repeats.
const YEARS_PER_ERA: i64 = 400;
/// The days of an era.
const DAYS_PER_ERA: i64 = 146_097;
/// The days of a year that is not a leap year.
const DAYS_PER_YEAR: i64 = 365;
/// A leap year comes each 4 years...
const LEAP_EVERY: i64 = 4;
/// ...but at a century...
const CENTURY: i64 = 100;
/// The months of a year.
const MONTHS_PER_YEAR: i64 = 12;
/// What a month is moved by to count from March: March is 0.
const FROM_MARCH: i64 = 9;
/// The days before each month counted from March are `(153 m + 2) / 5`.
const MONTH_DAYS: (i64, i64, i64) = (153, 2, 5);
/// The last month counted in the year before, as the year begins in March.
const FEBRUARY: i64 = 2;
/// The days from 0000-03-01 to 1970-01-01.
const EPOCH_DAYS: i64 = 719_468;

/// The days since 1970-01-01 of `year`-`month`-`day`.
fn days(year: i64, month: i64, day: i64) -> Option<i64> {
    let year = if month <= FEBRUARY { year.checked_sub(1)? } else { year };
    let era = year.div_euclid(YEARS_PER_ERA);
    let of_era = year.rem_euclid(YEARS_PER_ERA);
    let from_march = month.checked_add(FROM_MARCH)?.rem_euclid(MONTHS_PER_YEAR);
    let (slope, offset, divisor) = MONTH_DAYS;
    let of_year = slope.checked_mul(from_march)?.checked_add(offset)?.checked_div(divisor)?.checked_add(day)?.checked_sub(1)?;
    let leaps = of_era.checked_div(LEAP_EVERY)?.checked_sub(of_era.checked_div(CENTURY)?)?;
    let of_era_days = of_era.checked_mul(DAYS_PER_YEAR)?.checked_add(leaps)?.checked_add(of_year)?;
    era.checked_mul(DAYS_PER_ERA)?.checked_add(of_era_days)?.checked_sub(EPOCH_DAYS)
}

/// The whole number of `text`, of digits alone.
fn number(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// The microseconds of a fraction of a second's digits.
fn fraction(digits: &str) -> Option<i64> {
    let kept: String = digits.chars().take(usize::try_from(FRACTION_DIGITS).ok()?).collect();
    let short = FRACTION_DIGITS.checked_sub(u32::try_from(kept.len()).ok()?)?;
    number(&kept)?.checked_mul(TEN.checked_pow(short)?)
}

/// The seconds east of UTC an offset's text, `+HH:MM` or `-HH:MM`, says.
fn offset(sign: char, text: &str) -> Option<i64> {
    let (hours, minutes) = text.split_once(':').unwrap_or((text, "0"));
    let seconds = number(hours)?.checked_mul(SECONDS_PER_HOUR)?.checked_add(number(minutes)?.checked_mul(SECONDS_PER_MINUTE)?)?;
    if sign == '-' { seconds.checked_neg() } else { Some(seconds) }
}

/// A time of day's text and the seconds east of UTC its offset says; a
/// time of no offset, or of `Z`, is UTC.
fn zoned(time: &str) -> Option<(&str, i64)> {
    let Some(at) = time.find(['+', '-', 'Z']) else { return Some((time, 0)) };
    let (clock, zone) = time.split_at(at);
    let mut chars = zone.chars();
    let sign = chars.next()?;
    Some((clock, if sign == 'Z' { 0 } else { offset(sign, chars.as_str())? }))
}

/// The microseconds since midnight of a time of day's text,
/// `HH:MM:SS[.ffffff]`.
fn of_day(clock: &str) -> Option<i64> {
    let (whole, part) = clock.split_once('.').unwrap_or((clock, ""));
    let mut hms = whole.splitn(3, ':').map(number);
    let (h, m, s) = (hms.next()??, hms.next()??, hms.next()??);
    let seconds = h.checked_mul(SECONDS_PER_HOUR)?.checked_add(m.checked_mul(SECONDS_PER_MINUTE)?)?.checked_add(s)?;
    let part = if part.is_empty() { 0 } else { fraction(part)? };
    seconds.checked_mul(MICROS_PER_SECOND)?.checked_add(part)
}

/// The microseconds since 1970-01-01 UTC of `text`, a timestamp as the
/// server writes one, `2026-11-02 09:30:00.000000+01:00`; its fraction and
/// its offset may be left out, a time of no offset taken as UTC.
pub fn micros(text: &str) -> Option<i64> {
    let (date, time) = text.trim().split_once([' ', 'T'])?;
    let mut ymd = date.splitn(3, '-').map(number);
    let days = days(ymd.next()??, ymd.next()??, ymd.next()??)?;
    let (clock, zone) = zoned(time)?;
    let midnight = days.checked_mul(SECONDS_PER_DAY)?.checked_sub(zone)?.checked_mul(MICROS_PER_SECOND)?;
    midnight.checked_add(of_day(clock)?)
}

/// The milliseconds from `then` to `now`, each a timestamp's text of the
/// database's clock: none if either is not one, 0 if `then` is later, as a
/// statement begun in the second read is.
pub fn elapsed_ms(now: &str, then: &str) -> Option<u64> {
    let since = micros(now)?.checked_sub(micros(then)?)?.max(0);
    u64::try_from(since.checked_div(MICROS_PER_MILLI)?).ok()
}

#[cfg(test)]
mod tests {
    use super::{elapsed_ms, micros};

    /// [DESIGN] D77 [DOC operator/11-monitoring.md What each session does]:
    /// a timestamp as the server writes one is read to the microsecond, its
    /// offset taken off, so 1970-01-01 is 0 and an hour east is an hour
    /// earlier; a fraction of fewer digits, none, or no offset, are read.
    #[test]
    fn a_timestamp_is_read_as_the_server_writes_it() {
        assert_eq!(micros("1970-01-01 00:00:00.000000+00:00"), Some(0));
        assert_eq!(micros("1970-01-01 01:00:00+01:00"), Some(0));
        assert_eq!(micros("1969-12-31 19:00:00.5-05:00"), Some(500_000));
        assert_eq!(micros("2000-03-01 00:00:00Z"), Some(951_868_800_000_000));
        assert_eq!(micros("2024-02-29T12:00:00"), Some(1_709_208_000_000_000));
        assert_eq!(micros("2026-11-02 09:30:00.000001+01:00"), Some(1_793_608_200_000_001));
        for wrong in ["", "now", "2026-11-02", "2026-11-02 9:3x:00", "2026-11-02 09:30:00+xx", "2026-1a-02 09:30:00"] {
            assert_eq!(micros(wrong), None, "{wrong}");
        }
    }

    /// [DESIGN] D77: the time from a session's STATEMENT_BEGAN to the
    /// database's clock is counted across midnight, a month's end and time
    /// zones, never below 0.
    #[test]
    fn elapsed_time_is_counted_on_the_database_clock() {
        assert_eq!(elapsed_ms("2026-12-01 00:00:01.250000+00:00", "2026-11-30 23:59:59.000000+00:00"), Some(2_250));
        assert_eq!(elapsed_ms("2026-12-01 01:00:00+01:00", "2026-11-30 23:59:00+00:00"), Some(60_000));
        assert_eq!(elapsed_ms("2026-12-01 00:00:00+00:00", "2026-12-01 00:00:05+00:00"), Some(0));
        assert_eq!(elapsed_ms("2026-12-01 00:00:00+00:00", "soon"), None);
    }
}
