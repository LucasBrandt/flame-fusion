//! Work shifts with NaiveDateTime, TimeDelta and rounding.
use chrono::{Duration, DurationRound, NaiveDate, NaiveDateTime, NaiveTime, SubsecRound, TimeDelta, Timelike, Utc};
use std::ops::AddAssign;

#[derive(Debug, Clone)]
struct Shift {
    who: &'static str,
    start: NaiveDateTime,
    length: TimeDelta,
}

impl Shift {
    fn end(&self) -> NaiveDateTime {
        self.start + self.length
    }
    fn overlap(&self, other: &Shift) -> Option<TimeDelta> {
        let gap = self.end().min(other.end()) - self.start.max(other.start);
        (gap > TimeDelta::zero()).then_some(gap)
    }
}

fn hms(d: TimeDelta) -> String {
    let sign = if d < TimeDelta::zero() { "-" } else { "" };
    let d = d.abs();
    format!("{sign}{}:{:02}:{:02}", d.num_hours(), d.num_minutes() % 60, d.num_seconds() % 60)
}

fn main() {
    let day = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let shifts = [
        Shift { who: "early", start: day.and_hms_opt(6, 0, 0).unwrap(), length: Duration::hours(8) },
        Shift { who: "late", start: day.and_hms_opt(13, 45, 0).unwrap(), length: Duration::minutes(495) },
        Shift { who: "night", start: day.and_hms_opt(21, 30, 0).unwrap(), length: Duration::hours(9) },
    ];
    let mut total = TimeDelta::zero();
    for s in &shifts {
        total.add_assign(s.length);
        println!("{:<6}{} -> {} ({})", s.who, s.start.format("%a %H:%M"), s.end().format("%a %H:%M %Y"), hms(s.length));
    }
    for (i, a) in shifts.iter().enumerate() {
        for b in &shifts[i + 1..] {
            println!("{}/{}: {:?}", a.who, b.who, a.overlap(b).map(hms));
        }
    }
    println!("total {} = {total} = {total:?}", hms(total));

    println!("-- TimeDelta");
    let d = TimeDelta::days(1) + TimeDelta::milliseconds(-1500);
    println!("{d} days={} secs={} ms={} subsec={}", d.num_days(), d.num_seconds(), d.num_milliseconds(), d.subsec_nanos());
    println!("{} {} {}", -d, d * 2, d / 7);
    println!("{:?} {:?}", TimeDelta::try_days(i64::MAX), TimeDelta::MAX.checked_add(&TimeDelta::nanoseconds(1)));
    println!("std: {:?} / {}", d.to_std(), (-d).to_std().unwrap_err());
    println!("from std: {:?}", TimeDelta::from_std(std::time::Duration::from_millis(2500)));

    println!("-- times wrap around");
    let t = NaiveTime::from_hms_milli_opt(23, 30, 15, 250).unwrap();
    println!("{t} +1h = {}, {:?}", t + TimeDelta::hours(1), t.overflowing_add_signed(TimeDelta::hours(25)));
    println!("{} {:?} {:?}", t.format("%I:%M:%S%.3f %p"), t.hour12(), t.with_minute(60));
    println!("from midnight: {}s", t.num_seconds_from_midnight());
    println!("invalid: {:?} {:?}", NaiveTime::from_hms_opt(24, 0, 0), day.and_hms_opt(12, 60, 0));

    println!("-- rounding");
    let stamp = day.and_hms_nano_opt(14, 37, 29, 987_654_321).unwrap().and_utc();
    for step in [TimeDelta::seconds(10), TimeDelta::minutes(15), TimeDelta::hours(6), TimeDelta::days(1)] {
        println!("{:>6}s round={} trunc={}", step.num_seconds(), stamp.duration_round(step).unwrap(), stamp.duration_trunc(step).unwrap());
    }
    println!("subsecs {} / {}", stamp.round_subsecs(2), stamp.trunc_subsecs(4));
    println!("round errors: {} | {}", stamp.duration_round(TimeDelta::zero()).unwrap_err(), stamp.duration_round(TimeDelta::MAX).unwrap_err());

    println!("-- limits");
    let max = NaiveDateTime::MAX;
    println!("{max} + 1s = {:?}", max.checked_add_signed(TimeDelta::seconds(1)));
    println!("time since epoch: {}", hms(day.and_time(NaiveTime::MIN).and_utc() - chrono::DateTime::<Utc>::UNIX_EPOCH));
    let broken = max + TimeDelta::seconds(1);
    println!("not printed: {broken}");
}
