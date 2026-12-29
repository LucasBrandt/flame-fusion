//! Proleptic Gregorian dates without any library.

use std::fmt;
use std::ops::{Add, AddAssign, RangeInclusive, Sub};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday { Mon, Tue, Wed, Thu, Fri, Sat, Sun }

use Weekday::*;

impl Weekday {
    const ALL: [Weekday; 7] = [Mon, Tue, Wed, Thu, Fri, Sat, Sun];

    fn is_weekend(self) -> bool {
        matches!(self, Sat | Sun)
    }
}

/// Days since 1970-01-01.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(i32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateError {
    Syntax(String),
    MonthOutOfRange(u32),
    DayOutOfRange { year: i32, month: u32, day: u32, max: u32 },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Syntax(s) => write!(f, "cannot read {s:?} as a date"),
            Self::MonthOutOfRange(m) => write!(f, "month {m} is not in 1..=12"),
            Self::DayOutOfRange { year, month, day, max } => {
                write!(f, "{} {year} has {max} days, not {day}", MONTHS[*month as usize - 1])
            }
        }
    }
}

impl From<std::num::ParseIntError> for DateError {
    fn from(e: std::num::ParseIntError) -> Self {
        DateError::Syntax(e.to_string())
    }
}

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
    "November", "December",
];

pub fn is_leap(y: i32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Date, DateError> {
        if !(1..=12).contains(&month) {
            return Err(DateError::MonthOutOfRange(month));
        }
        let max = days_in_month(year, month);
        if day == 0 || day > max {
            return Err(DateError::DayOutOfRange { year, month, day, max });
        }
        let y = if month <= 2 { year - 1 } else { year };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let mp = (month as i32 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + day as i32 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Ok(Date(era * 146_097 + doe - 719_468))
    }

    pub fn ymd(self) -> (i32, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        (yoe + era * 400 + i32::from(m <= 2), m, d)
    }

    pub fn weekday(self) -> Weekday {
        Weekday::ALL[(self.0 + 3).rem_euclid(7) as usize]
    }

    pub fn day_of_year(self) -> u32 {
        let (y, ..) = self.ymd();
        (self - Date::new(y, 1, 1).unwrap()) as u32 + 1
    }

    pub fn iso_week(self) -> (i32, u32) {
        let thursday = self + (3 - self.weekday() as i32);
        let (y, _, _) = thursday.ymd();
        (y, (thursday.day_of_year() - 1) / 7 + 1)
    }

    pub fn add_months(self, n: i32) -> Date {
        let (y, m, d) = self.ymd();
        let total = y * 12 + m as i32 - 1 + n;
        let (y, m) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        Date::new(y, m, d.min(days_in_month(y, m))).unwrap()
    }
}

impl Add<i32> for Date {
    type Output = Date;
    fn add(self, days: i32) -> Date { Date(self.0 + days) }
}
impl AddAssign<i32> for Date {
    fn add_assign(&mut self, days: i32) { self.0 += days; }
}
impl Sub for Date {
    type Output = i32;
    fn sub(self, other: Date) -> i32 { self.0 - other.0 }
}
impl Sub<i32> for Date {
    type Output = Date;
    fn sub(self, days: i32) -> Date { Date(self.0 - days) }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = self.ymd();
        if f.alternate() {
            f.pad(&format!("{:?} {d} {} {y}", self.weekday(), &MONTHS[m as usize - 1][..3]))
        } else {
            let w = if y < 0 { 5 } else { 4 };
            f.pad(&format!("{y:0w$}-{m:02}-{d:02}"))
        }
    }
}

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Date({self})")
    }
}

impl FromStr for Date {
    type Err = DateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || DateError::Syntax(s.to_owned());
        let (negative, body) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let mut it = body.splitn(3, '-');
        let (Some(y), Some(m), Some(d)) = (it.next(), it.next(), it.next()) else {
            return Err(bad());
        };
        if y.len() < 4 || m.len() != 2 || d.len() != 2 {
            return Err(bad());
        }
        let year: i32 = y.parse()?;
        Date::new(if negative { -year } else { year }, m.parse()?, d.parse()?)
    }
}

fn easter(y: i32) -> Date {
    let a = y % 19;
    let (b, c) = (y / 100, y % 100);
    let (d, e) = (b / 4, b % 4);
    let g = (8 * b + 13) / 25;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 19 * l) / 433;
    let n = (h + l - 7 * m + 90) / 25;
    let p = (h + l - 7 * m + 33 * n + 19) % 32;
    Date::new(y, n as u32, p as u32).expect("easter is a date")
}

struct Days { next: Date, last: Date }

impl Iterator for Days {
    type Item = Date;
    fn next(&mut self) -> Option<Date> {
        (self.next <= self.last).then(|| {
            let d = self.next;
            self.next += 1;
            d
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.last - self.next + 1).max(0) as usize;
        (n, Some(n))
    }
}
impl ExactSizeIterator for Days {}

fn days(range: RangeInclusive<Date>) -> Days {
    let (next, last) = range.into_inner();
    Days { next, last }
}

fn business_days(from: Date, to: Date, holidays: &[Date]) -> usize {
    days(from..=to).filter(|d| !d.weekday().is_weekend() && holidays.binary_search(d).is_err()).count()
}

fn nth_weekday(year: i32, month: u32, wd: Weekday, n: i32) -> Option<Date> {
    let first = Date::new(year, month, 1).ok()?;
    let last = first.add_months(1) - 1;
    let found = if n > 0 {
        first + (wd as i32 - first.weekday() as i32).rem_euclid(7) + (n - 1) * 7
    } else {
        last - (last.weekday() as i32 - wd as i32).rem_euclid(7) + (n + 1) * 7
    };
    (first..=last).contains(&found).then_some(found)
}

fn print_month(year: i32, month: u32) {
    let title = format!("{} {}", MONTHS[month as usize - 1], year);
    println!("{:^20}", title);
    println!("{}", Weekday::ALL.iter().map(|d| format!("{d:?}")[..2].to_string()).collect::<Vec<_>>().join(" "));
    let first = Date::new(year, month, 1).unwrap();
    print!("{:width$}", "", width = 3 * first.weekday() as usize);
    for d in days(first..=first.add_months(1) - 1) {
        let end = if d.weekday() == Sun { "\n" } else { " " };
        print!("{:2}{end}", d.ymd().2);
    }
    println!();
}

fn main() {
    for s in ["1970-01-01", "2000-02-29", "1900-02-28", "2024-12-30", "2021-01-03", "0001-01-01", "-0044-03-15", "9999-12-31"] {
        let d: Date = s.parse().unwrap();
        let (wy, w) = d.iso_week();
        println!("{d:>12} {d:#} day {:>8} doy {:>3} {wy}-W{w:02}-{}", d.0, d.day_of_year(), d.weekday() as u8 + 1);
        assert_eq!(d.to_string(), s);
    }

    for s in ["2023-02-29", "2023-13-01", "2023-1-1", "hello", "2023-00-10", "2023-04-31", "20x3-04-30", "1900-02-29"] {
        match s.parse::<Date>() {
            Ok(d) => println!("{s} is fine: {d:?}"),
            Err(e) => println!("{s}: {e}"),
        }
    }

    let start = Date::new(2024, 1, 31).unwrap();
    let billing: Vec<String> = (0..6).map(|i| start.add_months(i).to_string()).collect();
    println!("billing: {}", billing.join(", "));
    println!("back: {:?}", (1..=3).map(|i| start.add_months(-i * 5)).collect::<Vec<_>>());

    for y in [1961, 2000, 2024, 2025, 2038] {
        println!("easter {y}: {:<16}|", format!("{:#}", easter(y)));
    }

    let mut holidays: Vec<Date> = vec![easter(2025) - 2, easter(2025) + 1, "2025-12-25".parse().unwrap(), "2025-01-01".parse().unwrap()];
    holidays.sort();
    let q: Vec<usize> = (0..4)
        .map(|q| {
            let a = Date::new(2025, q * 3 + 1, 1).unwrap();
            business_days(a, a.add_months(3) - 1, &holidays)
        })
        .collect();
    println!("business days per quarter {q:?}, total {}", q.iter().sum::<usize>());

    println!("{:?}", nth_weekday(2025, 11, Thu, 4));
    println!("{:?}", nth_weekday(2025, 5, Mon, -1));
    println!("{:?}", nth_weekday(2025, 2, Sat, 5));
    print_month(2024, 2);
    print_month(2025, 6);

    let year = days(Date::new(2024, 1, 1).unwrap()..=Date::new(2024, 12, 31).unwrap());
    println!("2024 has {} days", year.len());
    let fri13: Vec<_> = year.filter(|d| d.ymd().2 == 13 && d.weekday() == Fri).map(|d| MONTHS[d.ymd().1 as usize - 1]).collect();
    println!("friday 13th: {fri13:?}");

    // every day over several centuries has to survive the round trip
    let mut n = 0u32;
    let mut d = Date::new(1896, 1, 1).unwrap();
    while d < Date::new(1908, 1, 1).unwrap() {
        let (y, m, dd) = d.ymd();
        assert_eq!(Date::new(y, m, dd), Ok(d));
        d += 1;
        n += 1;
    }
    println!("{n} days checked");
}
