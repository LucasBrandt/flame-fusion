//! Fixed-offset time zones, timestamps and format specifiers.
use chrono::{DateTime, Datelike, FixedOffset, MappedLocalTime, NaiveDate, Offset, SecondsFormat, TimeZone, Timelike, Utc};
use std::collections::BTreeMap;

const HOUR: i32 = 3600;

struct Office {
    city: &'static str,
    zone: FixedOffset,
    open: std::ops::Range<u32>,
}

fn offices() -> Vec<Office> {
    vec![
        Office { city: "Honolulu", zone: FixedOffset::west_opt(10 * HOUR).unwrap(), open: 8..16 },
        Office { city: "St. John's", zone: FixedOffset::west_opt(3 * HOUR + 1800).unwrap(), open: 9..17 },
        Office { city: "London", zone: Utc.fix(), open: 9..17 },
        Office { city: "Mumbai", zone: FixedOffset::east_opt(5 * HOUR + 1800).unwrap(), open: 10..19 },
        Office { city: "Auckland", zone: FixedOffset::east_opt(13 * HOUR).unwrap(), open: 9..17 },
    ]
}

fn main() {
    let instant = Utc.with_ymd_and_hms(2024, 1, 31, 21, 15, 7).unwrap();
    println!("UTC {instant} / {instant:?}");
    for o in offices() {
        let local = instant.with_timezone(&o.zone);
        let state = if o.open.contains(&local.hour()) { "open" } else { "closed" };
        println!("{:<11} {} {:>6} {:<6} same instant: {}", o.city, local.format("%a %d %b %H:%M %z"), local.offset(), state, local == instant);
    }

    println!("-- meeting hours (UTC) by number of open offices");
    let mut by_count: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for hour in 0..24 {
        let t = instant.with_hour(hour).unwrap();
        let n = offices().iter().filter(|o| o.open.contains(&t.with_timezone(&o.zone).hour())).count();
        by_count.entry(n).or_default().push(hour);
    }
    println!("{by_count:?}");

    println!("-- strftime");
    let zone = FixedOffset::east_opt(2 * HOUR).unwrap();
    let dt = zone.with_ymd_and_hms(2001, 7, 8, 0, 34, 59).unwrap() + chrono::TimeDelta::nanoseconds(1_026_490_708);
    for spec in ["%Y %C %y", "%m %b %B %h", "%d %e %-d %_m", "%a %A %w %u", "%U %W %G %V", "%j %D %x %F", "%H %k %I %l %P %p",
        "%M %S %f %.f %.3f %.6f %3f", "%R %T %X %r", "%z %:z %::z", "%c", "%+", "%s", "%t|%n|%%", "%q"] {
        println!("{spec:<28} {:?}", dt.format(spec).to_string());
    }
    println!("{} | {}", dt.to_rfc3339(), dt.to_rfc2822());
    println!("{} | {}", dt.to_rfc3339_opts(SecondsFormat::Millis, true), dt.to_utc().to_rfc3339_opts(SecondsFormat::Secs, true));

    println!("-- timestamps");
    for ts in [0, 1_000_000_000, -1, 253_402_300_800, i64::MAX] {
        println!("{ts:>20} {:?}", DateTime::from_timestamp(ts, 0));
    }
    let ms = DateTime::from_timestamp_millis(1_700_000_000_123).unwrap();
    println!("{ms} us={} ns={:?} sub={}", ms.timestamp_micros(), ms.timestamp_nanos_opt(), ms.timestamp_subsec_millis());

    println!("-- local results");
    println!("bad offset: {:?}", FixedOffset::east_opt(24 * HOUR));
    match zone.with_ymd_and_hms(2023, 2, 29, 12, 0, 0) {
        MappedLocalTime::Single(t) => println!("single {t}"),
        MappedLocalTime::Ambiguous(a, b) => println!("ambiguous {a} {b}"),
        MappedLocalTime::None => println!("no such local time"),
    }
    let naive = NaiveDate::from_ymd_opt(2024, 3, 1).unwrap().and_hms_opt(1, 0, 0).unwrap();
    let there = naive.and_local_timezone(zone).unwrap();
    println!("{there} is {} in UTC; date changes: {}", there.to_utc(), there.day() != there.to_utc().day());

    let mut log = [there.to_utc(), instant, dt.to_utc()];
    log.sort();
    println!("{:?}", log.map(|t| t.year()));
    let late = log.iter().filter(|t| **t > instant).count();
    std::process::exit(late as i32 + 10);
}
