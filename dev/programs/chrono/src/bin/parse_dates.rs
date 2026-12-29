//! Parsing many formats, and what the errors look like.
use chrono::format::{Item, ParseErrorKind, StrftimeItems};
use chrono::{DateTime, FixedOffset, Month, NaiveDate, NaiveDateTime, NaiveTime, ParseError, Utc, Weekday};

fn guess(s: &str) -> Result<NaiveDateTime, String> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(s).or_else(|_| DateTime::parse_from_rfc2822(s)) {
        return Ok(dt.naive_utc());
    }
    for f in ["%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%dT%H:%M", "%d.%m.%Y %H:%M", "%b %e, %Y %I:%M %p"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, f) {
            return Ok(dt);
        }
    }
    for f in ["%Y-%m-%d", "%d/%m/%Y", "%Y%m%d", "%Y-%j", "%G-W%V-%u", "%d %B %Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(s, f) {
            return Ok(d.and_time(NaiveTime::MIN));
        }
    }
    Err(format!("unrecognised date: {s:?}"))
}

fn show<T: std::fmt::Debug>(label: &str, r: Result<T, ParseError>) {
    match r {
        Ok(v) => println!("{label:<34} {v:?}"),
        Err(e) => println!("{label:<34} {e} [{:?}]", e.kind()),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for s in [
        "2024-02-29T23:59:60Z", "1996-12-19T16:39:57-08:00", "Tue, 1 Jul 2003 10:52:37 +0200",
        "2015-09-05 23:56:04.123456", "2024-06-01T08:30", "24.12.2023 18:00", "Jan  5, 2021 12:05 AM",
        "14/07/1789", "20240131", "2024-060", "2020-W53-5", "3 March 1999", "yesterday",
    ] {
        match guess(s) {
            Ok(dt) => println!("{s:<32} -> {dt}"),
            Err(e) => println!("{e}"),
        }
    }

    println!("-- errors");
    show("2024-02-30", "2024-02-30".parse::<NaiveDate>());
    show("2024-13-01", "2024-13-01".parse::<NaiveDate>());
    show("2024-1", "2024-1".parse::<NaiveDate>());
    show("2024-01-01x", "2024-01-01x".parse::<NaiveDate>());
    show("(empty)", "".parse::<NaiveDate>());
    show("25:00", "25:00".parse::<NaiveTime>());
    show("12:34:56.789", "12:34:56.789".parse::<NaiveTime>());
    show("only a year", NaiveDate::parse_from_str("2024", "%Y"));
    show("wrong weekday", NaiveDate::parse_from_str("Mon 2024-01-02", "%a %Y-%m-%d"));
    show("bad format", NaiveDate::parse_from_str("2024", "%Y %!"));
    show("rfc3339 without zone", DateTime::parse_from_rfc3339("2024-01-01T00:00:00"));
    show("rfc2822 wrong day", DateTime::parse_from_rfc2822("Mon, 1 Jul 2003 10:52:37 GMT"));
    show("offset", "+05:30".parse::<FixedOffset>());
    show("bad offset", "0530".parse::<FixedOffset>());
    println!("{:?} {:?}", "thursday".parse::<Weekday>(), "thurs".parse::<Weekday>().map_err(|e| e.to_string()));
    println!("{:?} {:?}", "sept".parse::<Month>(), Month::try_from(13u8).map_err(|e| e.to_string()));

    println!("-- parsed with offsets");
    let dt: DateTime<FixedOffset> = DateTime::parse_from_str("2023-03-26 01:30:00.5 +0100", "%Y-%m-%d %H:%M:%S%.f %z")?;
    println!("{dt} | {:?} | {}", dt, dt.with_timezone(&Utc));
    let utc: DateTime<Utc> = "2023-03-26T01:30:00+01:00".parse()?;
    println!("{utc}, ts={}", utc.timestamp());
    let (d, rest) = NaiveDate::parse_and_remainder("2024-05-06 and then some", "%Y-%m-%d")?;
    println!("{d} rest={rest:?}");

    println!("-- format strings");
    for f in ["%Y/%m", "%Q", "at %T"] {
        let items: Vec<Item> = StrftimeItems::new(f).collect();
        println!("{f:?} valid={} {items:?}", !items.contains(&Item::Error));
    }

    let deadline = "2024-11-31";
    let date = NaiveDate::parse_from_str(deadline, "%Y-%m-%d").inspect_err(|e| {
        if e.kind() == ParseErrorKind::OutOfRange {
            eprintln!("deadline {deadline} is not a real day");
        }
    })?;
    println!("due {date}");
    Ok(())
}
