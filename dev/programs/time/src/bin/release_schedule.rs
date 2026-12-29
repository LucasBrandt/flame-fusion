//! Dates, durations and calendar arithmetic with the `time` crate.
use time::error::ComponentRange;
use time::ext::{NumericalDuration, NumericalStdDuration};
use time::macros::{date, datetime, offset, time};
use time::util::{days_in_month, is_leap_year, weeks_in_year};
use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset, Weekday};

fn train(start: Date, weeks: i64) -> impl Iterator<Item = (u32, Date)> {
    (0..).map(move |i| (i + 60, start + (weeks * i as i64).weeks()))
}

fn add_months(d: Date, n: i32) -> Result<Date, ComponentRange> {
    let index = d.year() * 12 + d.month() as i32 - 1 + n;
    let year = index.div_euclid(12);
    let month = Month::try_from(index.rem_euclid(12) as u8 + 1)?;
    Date::from_calendar_date(year, month, d.day().min(days_in_month(month, year)))
}

fn human(d: Duration) -> String {
    let sign = if d.is_negative() { "-" } else { "" };
    let d = d.abs();
    format!("{sign}{}d {:02}h {:02}m", d.whole_days(), d.whole_hours() % 24, d.whole_minutes() % 60)
}

fn main() {
    let first = date!(2022 - 04 - 07);
    for (version, day) in train(first, 6).take(6) {
        let beta = day - 6.weeks();
        println!("1.{version} {day} {:<9} beta {beta} week {} ordinal {}", day.weekday().to_string(), day.iso_week(), day.ordinal());
    }

    println!("-- calendar");
    println!("next Monday {} / previous Friday {}", first.next_occurrence(Weekday::Monday), first.prev_occurrence(Weekday::Friday));
    println!("3rd Sunday after {}", first.nth_next_occurrence(Weekday::Sunday, 3));
    println!("{:?} {:?}", first.to_iso_week_date(), first.to_ordinal_date());
    println!("julian {} and back {:?}", first.to_julian_day(), Date::from_julian_day(2_451_545));
    println!("leap {} weeks {}", is_leap_year(2100), weeks_in_year(2020));
    for n in [-14, 1, 10, 11] {
        println!("2024-03-31 {n:+} months = {}", add_months(date!(2024 - 03 - 31), n).unwrap());
    }
    let mut d = date!(2024 - 02 - 27);
    while let Some(next) = d.next_day().filter(|n| n.day() != 3) {
        print!("{next} ");
        d = next;
    }
    println!();
    println!("months: {}", std::iter::successors(Some(Month::November), |m| (*m != Month::February).then(|| m.next())).map(|m| m.to_string()).collect::<Vec<_>>().join(", "));

    println!("-- date-times and offsets");
    let launch: PrimitiveDateTime = first.with_hms(22, 30, 0).unwrap();
    let paris = launch.assume_offset(offset!(+2));
    println!("{launch} | {paris} | {}", paris.to_offset(UtcOffset::UTC));
    let tokyo = paris.to_offset(UtcOffset::from_hms(9, 0, 0).unwrap());
    println!("{tokyo} equal={} unix={}", tokyo == paris, tokyo.unix_timestamp());
    println!("{:?}", OffsetDateTime::from_unix_timestamp(1_234_567_890));
    println!("{}", datetime!(2000-01-01 0:00 UTC) - OffsetDateTime::UNIX_EPOCH);
    println!("replace: {:?}", paris.replace_hour(3).map(|t| t.time()));
    println!("{:?}", time!(23:15).duration_until(time!(1:00)));

    println!("-- durations");
    let total: Duration = [90.minutes(), 1.5.hours(), (-20).seconds()].into_iter().sum();
    println!("{total} | {total:.1} | {total:?} | {}", total.as_seconds_f64());
    println!("{} | {} | {}", human(paris - datetime!(2022-04-01 0:00 UTC)), human(-(36.hours())), 1.std_seconds() + 5.milliseconds());
    println!("{:?} {:?}", Duration::MAX.checked_add(1.seconds()), Duration::MAX.saturating_add(1.days()) == Duration::MAX);
    println!("{:?}", std::time::Duration::try_from(-(1.seconds())).map_err(|e| e.to_string()));

    println!("-- range errors");
    let errors: Vec<ComponentRange> = vec![
        Date::from_calendar_date(2023, Month::February, 29).unwrap_err(),
        Date::from_ordinal_date(2023, 366).unwrap_err(),
        Date::from_iso_week_date(2021, 53, Weekday::Monday).unwrap_err(),
        Time::from_hms(24, 0, 0).unwrap_err(),
        UtcOffset::from_hms(26, 0, 0).unwrap_err(),
        Month::try_from(13).unwrap_err(),
        OffsetDateTime::from_unix_timestamp(i64::MAX).unwrap_err(),
    ];
    for e in &errors {
        println!("{:<13} {e}", e.name());
    }
    println!("{:?} {:?}", Date::MAX.next_day(), Date::MAX.checked_add(1.days()));
    let end = Date::MAX.midnight() + 2.days();
    println!("not printed {end}");
}
