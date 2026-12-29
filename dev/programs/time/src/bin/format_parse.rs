//! Format descriptions, well-known formats, and parse failures.
use time::error::Parse;
use time::format_description::well_known::{Iso8601, Rfc2822, Rfc3339};
use time::format_description::{self, BorrowedFormatItem};
use time::macros::{datetime, format_description};
use time::{Date, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset, Weekday};

const LOG_FORMAT: &[BorrowedFormatItem<'_>] =
    format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]");

#[derive(Debug)]
struct Entry<'a> {
    at: PrimitiveDateTime,
    message: &'a str,
}

fn parse_entry(line: &str) -> Result<Entry<'_>, String> {
    let (stamp, message) = line.split_at_checked(23).ok_or_else(|| format!("short line {line:?}"))?;
    let at = PrimitiveDateTime::parse(stamp, LOG_FORMAT).map_err(|e| format!("{stamp:?}: {e}"))?;
    Ok(Entry { at, message: message.trim() })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dt = datetime!(2023-11-05 07:08:09.012_345_678 -3:30);
    println!("{}\n{}\n{}", dt.format(&Rfc3339)?, dt.format(&Rfc2822)?, dt.format(&Iso8601::DEFAULT)?);
    let descriptions = [
        "[weekday], [day padding:none] [month repr:long] [year]",
        "[weekday repr:short] [month repr:short] [day padding:space] [hour repr:12]:[minute] [period]",
        "[hour repr:12 padding:none][period case:lower] [[literal]",
        "[year repr:last_two][ordinal] W[week_number] [weekday repr:monday]",
        "[offset_hour sign:mandatory]:[offset_minute] [subsecond digits:6]",
        "[year]/[month]/[day][optional [ at [hour]]]",
        "[unix_timestamp] [unix_timestamp precision:millisecond]",
    ];
    for text in descriptions {
        match format_description::parse_borrowed::<1>(text) {
            Ok(f) => println!("{text}\n    {:?}", dt.format(&f)),
            Err(e) => println!("{text}\n    invalid: {e}"),
        }
    }

    println!("-- bad descriptions");
    for text in ["[year", "[yeer]", "[hour repr:13]", "[day padding]", "[]"] {
        println!("{text:<16} {}", format_description::parse_borrowed::<1>(text).unwrap_err());
    }

    println!("-- formatting without the needed parts");
    let hour = format_description!("[hour]:[minute]");
    println!("{}", dt.date().format(hour).unwrap_err());
    println!("{:?}", dt.time().format(hour));

    println!("-- log lines");
    let log = "2024-01-02 03:04:05.678 started\n2024-01-02 03:04:06.001 ready\n2024-01-32 00:00:00.000 bad day\n2024-01-02 3:04:05.678 no zero\noops\n2024-02-30 10:00:00.000 no such day";
    let mut previous: Option<PrimitiveDateTime> = None;
    for line in log.lines() {
        match parse_entry(line) {
            Ok(e) => {
                let delta = previous.replace(e.at).map(|p| e.at - p);
                println!("{} +{:?} {}", e.at, delta.map(|d| d.whole_milliseconds()), e.message);
            }
            Err(e) => println!("skipped: {e}"),
        }
    }

    println!("-- other parses");
    let date = format_description!("[day]/[month]/[year]");
    println!("{:?}", Date::parse("29/02/2024", date));
    println!("{:?}", Date::parse("29/02/2024 ", date).map_err(|e| e.to_string()));
    match Date::parse("29/02/2023", date) {
        Err(Parse::TryFromParsed(e)) => println!("shape ok, value bad: {e}"),
        other => println!("{other:?}"),
    }
    println!("{:?}", Time::parse("11:59 PM", format_description!("[hour repr:12]:[minute] [period]")));
    println!("{:?}", UtcOffset::parse("-0945", format_description!("[offset_hour sign:mandatory][offset_minute]")));
    for s in ["1985-04-12T23:20:50.52Z", "1990-12-31T23:59:60Z", "1985-04-12 23:20", "1985-04-12T23:20:50"] {
        println!("{s:<26} {:?}", OffsetDateTime::parse(s, &Rfc3339).map(|d| d.to_string()).map_err(|e| e.to_string()));
    }
    println!("{}", OffsetDateTime::parse("Sat, 12 Jun 1993 13:25:19 GMT", &Rfc2822)?);
    println!("{:?} {:?}", "Tuesday".parse::<Weekday>(), "Tue".parse::<Weekday>().map_err(|e| e.to_string()));

    let when = PrimitiveDateTime::parse("2024-05-06T07:08", &Iso8601::DEFAULT)?;
    println!("iso without seconds: {when}");
    let failed = PrimitiveDateTime::parse("2024-05-06T25:08:00", &Iso8601::DEFAULT)?;
    println!("not printed: {failed}");
    Ok(())
}
