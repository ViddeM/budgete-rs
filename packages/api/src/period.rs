//! Pure budget/salary-period date math (no DB, compiles for client and server).

use crate::models::{BudgetPeriodConfig, PeriodUnit};
use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// Inclusive `[start, end]` of the budget period `offset` steps away from the one
/// containing `today` (0 = current, -1 = previous, +1 = next).
pub fn period_containing(
    config: &BudgetPeriodConfig,
    today: NaiveDate,
    offset: i32,
) -> (NaiveDate, NaiveDate) {
    match config.unit {
        PeriodUnit::Month => {
            let k = month_k_containing(config.anchor, config.count, today) + offset;
            let start_nominal = nominal_month_boundary(config.anchor, config.count, k);
            let end_nominal = nominal_month_boundary(config.anchor, config.count, k + 1);
            if config.respect_red_days {
                (
                    previous_business_day(start_nominal),
                    previous_business_day(end_nominal) - Duration::days(1),
                )
            } else {
                (start_nominal, end_nominal - Duration::days(1))
            }
        }
        PeriodUnit::Day => {
            let span = config.count as i64;
            let k = (today - config.anchor).num_days().div_euclid(span) + offset as i64;
            let start = config.anchor + Duration::days(k * span);
            (start, start + Duration::days(span - 1))
        }
    }
}

/// The last `n` periods ending with the one containing `today`, oldest first.
/// (Thin helper for a future multi-period trend view.)
pub fn nth_period_back(
    config: &BudgetPeriodConfig,
    today: NaiveDate,
    n: u32,
) -> Vec<(NaiveDate, NaiveDate)> {
    (0..n as i32)
        .rev()
        .map(|i| period_containing(config, today, -i))
        .collect()
}

/// Nominal (pre-shift) start date of month boundary index `k`: `k * count` months
/// from the anchor, with the anchor's day-of-month clamped to the target month.
fn nominal_month_boundary(anchor: NaiveDate, count: i32, k: i32) -> NaiveDate {
    let total = anchor.year() * 12 + anchor.month0() as i32 + k * count;
    let year = total.div_euclid(12);
    let month = total.rem_euclid(12) as u32 + 1;
    let day = anchor.day().min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

/// Largest boundary index `k` whose nominal boundary is on or before `today`.
fn month_k_containing(anchor: NaiveDate, count: i32, today: NaiveDate) -> i32 {
    let months_between =
        (today.year() * 12 + today.month0() as i32) - (anchor.year() * 12 + anchor.month0() as i32);
    let mut k = months_between.div_euclid(count);
    while nominal_month_boundary(anchor, count, k + 1) <= today {
        k += 1;
    }
    while nominal_month_boundary(anchor, count, k) > today {
        k -= 1;
    }
    k
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .unwrap()
        .pred_opt()
        .unwrap()
        .day()
}

/// Walks backward over weekends and Swedish red days to the previous banking day.
pub fn previous_business_day(mut date: NaiveDate) -> NaiveDate {
    loop {
        let wd = date.weekday();
        if wd == Weekday::Sat || wd == Weekday::Sun || is_swedish_red_day(date) {
            date -= Duration::days(1);
        } else {
            return date;
        }
    }
}

/// Whether `date` is a Swedish public holiday (röd dag) or bank-free day.
pub fn is_swedish_red_day(date: NaiveDate) -> bool {
    let (m, day) = (date.month(), date.day());

    // Fixed-date holidays / bank-free days.
    if matches!(
        (m, day),
        (1, 1) | (1, 6) | (5, 1) | (6, 6) | (12, 24) | (12, 25) | (12, 26) | (12, 31)
    ) {
        return true;
    }

    // Easter-derived: Good Friday (-2), Easter Monday (+1), Ascension (+39), Whit Sunday (+49).
    let easter = easter_sunday(date.year());
    if [-2, 1, 39, 49]
        .iter()
        .any(|delta| date == easter + Duration::days(*delta))
    {
        return true;
    }

    let wd = date.weekday();
    // Midsummer Eve (Fri 19–25 Jun) and Midsummer Day (Sat 20–26 Jun).
    if m == 6 {
        if wd == Weekday::Fri && (19..=25).contains(&day) {
            return true;
        }
        if wd == Weekday::Sat && (20..=26).contains(&day) {
            return true;
        }
    }
    // All Saints' Day (Sat 31 Oct – 6 Nov).
    wd == Weekday::Sat && ((m == 10 && day == 31) || (m == 11 && (1..=6).contains(&day)))
}

/// Easter Sunday for `year` via the Anonymous Gregorian (Meeus/Jones/Butcher) algorithm.
fn easter_sunday(year: i32) -> NaiveDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let mth = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * mth + 114) / 31;
    let day = ((h + l - 7 * mth + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{BudgetPeriodConfig, PeriodUnit};
    use chrono::NaiveDate;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn month(anchor: NaiveDate, count: i32, respect_red_days: bool) -> BudgetPeriodConfig {
        BudgetPeriodConfig {
            unit: PeriodUnit::Month,
            count,
            anchor,
            respect_red_days,
        }
    }

    fn day(anchor: NaiveDate, count: i32) -> BudgetPeriodConfig {
        BudgetPeriodConfig {
            unit: PeriodUnit::Day,
            count,
            anchor,
            respect_red_days: true,
        }
    }

    #[test]
    fn easter_2026_is_april_5() {
        assert_eq!(easter_sunday(2026), d(2026, 4, 5));
    }

    #[test]
    fn swedish_red_days() {
        assert!(is_swedish_red_day(d(2026, 4, 3))); // Good Friday
        assert!(is_swedish_red_day(d(2026, 5, 14))); // Ascension
        assert!(is_swedish_red_day(d(2026, 6, 6))); // National Day
        assert!(is_swedish_red_day(d(2026, 12, 25))); // Christmas Day
        assert!(!is_swedish_red_day(d(2026, 3, 10))); // ordinary Tuesday
    }

    #[test]
    fn previous_business_day_walks_past_consecutive_red_days() {
        // Fri 25 Dec (Christmas) -> Thu 24 Dec (Christmas Eve, red) -> Wed 23 Dec.
        assert_eq!(previous_business_day(d(2026, 12, 25)), d(2026, 12, 23));
    }

    #[test]
    fn month_cycle_shifts_start_off_a_weekend() {
        // 25 Oct 2026 is a Sunday -> start shifts back to Fri 23 Oct; 25 Nov is a weekday.
        let cfg = month(d(2026, 1, 25), 1, true);
        assert_eq!(
            period_containing(&cfg, d(2026, 10, 26), 0),
            (d(2026, 10, 23), d(2026, 11, 24))
        );
    }

    #[test]
    fn consecutive_periods_tile_without_gap() {
        let cfg = month(d(2026, 1, 25), 1, true);
        let this = period_containing(&cfg, d(2026, 10, 26), 0);
        let next = period_containing(&cfg, d(2026, 10, 26), 1);
        assert_eq!(next.0, this.1 + chrono::Duration::days(1));
    }

    #[test]
    fn start_day_clamps_in_short_months() {
        let cfg = month(d(2026, 1, 31), 1, false);
        assert_eq!(
            period_containing(&cfg, d(2026, 2, 10), 0),
            (d(2026, 1, 31), d(2026, 2, 27))
        );
    }

    #[test]
    fn month_cycle_crosses_year_boundary() {
        let cfg = month(d(2026, 1, 25), 1, true);
        // today in Jan 2027: period is 25 Dec 2026 (red->23 Dec) .. 24 Jan 2027.
        assert_eq!(
            period_containing(&cfg, d(2027, 1, 10), 0),
            (d(2026, 12, 23), d(2027, 1, 24))
        );
    }

    #[test]
    fn day_cycle_ignores_red_days() {
        let cfg = day(d(2026, 1, 1), 7);
        assert_eq!(
            period_containing(&cfg, d(2026, 1, 10), 0),
            (d(2026, 1, 8), d(2026, 1, 14))
        );
    }

    #[test]
    fn day_cycle_handles_today_before_anchor() {
        let cfg = day(d(2026, 1, 1), 7);
        assert_eq!(
            period_containing(&cfg, d(2025, 12, 30), 0),
            (d(2025, 12, 25), d(2025, 12, 31))
        );
    }
}
