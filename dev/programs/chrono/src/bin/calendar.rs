//! Print month calendars and compute holidays with NaiveDate.
use chrono::{Datelike, Days, Month, Months, NaiveDate, NaiveWeek, Weekday};

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn print_month(year: i32, month: Month) {
    let first = ymd(year, month.number_from_month(), 1);
    println!("{:^20}", format!("{} {year}", month.name()));
    println!("Mo Tu We Th Fr Sa Su");
    print!("{}", "   ".repeat(first.weekday().num_days_from_monday() as usize));
    for day in first.iter_days().take_while(|d| d.month() == first.month()) {
        let last_col = day.weekday() == Weekday::Sun;
        print!("{:>2}{}", day.day(), if last_col { "\n" } else { " " });
    }
    println!();
}

/// Anonymous Gregorian algorithm.
fn easter(year: i32) -> NaiveDate {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    ymd(year, (n / 31) as u32, (n % 31 + 1) as u32)
}

fn add_business_days(mut date: NaiveDate, mut n: u32, holidays: &[NaiveDate]) -> NaiveDate {
    while n > 0 {
        date = date.succ_opt().unwrap();
        let weekend = matches!(date.weekday(), Weekday::Sat | Weekday::Sun);
        if !weekend && !holidays.contains(&date) {
            n -= 1;
        }
    }
    date
}

fn main() {
    print_month(2024, Month::February);
    print_month(2023, Month::October);

    let year = 2025;
    let holidays = [
        ("New Year", ymd(year, 1, 1)),
        ("MLK Day", NaiveDate::from_weekday_of_month_opt(year, 1, Weekday::Mon, 3).unwrap()),
        ("Good Friday", easter(year) - Days::new(2)),
        ("Easter", easter(year)),
        ("Thanksgiving", NaiveDate::from_weekday_of_month_opt(year, 11, Weekday::Thu, 4).unwrap()),
    ];
    for (name, d) in &holidays {
        println!("{name:<13} {d} {} day {:>3} {}", d.weekday(), d.ordinal(), d.format("%A, %-d %B %Y"));
    }
    println!("easters: {}", (2020..2030).map(|y| easter(y).format("%m-%d").to_string()).collect::<Vec<_>>().join(" "));

    let closed: Vec<_> = holidays.iter().map(|h| h.1).collect();
    println!("10 business days after Apr 11: {}", add_business_days(ymd(2025, 4, 11), 10, &closed));

    println!("-- month arithmetic");
    let end = ymd(2024, 1, 31);
    for n in [1, 3, 13, 25] {
        println!("{end} + {n:>2} months = {:?}, - {n} = {}", end.checked_add_months(Months::new(n)), end - Months::new(n));
    }
    println!("leap day in 2023: {:?}", ymd(2024, 2, 29).with_year(2023));
    println!("Feb 30: {:?}, week 53 of 2021: {:?}", NaiveDate::from_ymd_opt(2024, 2, 30), NaiveDate::from_isoywd_opt(2021, 53, Weekday::Mon));

    println!("-- iso weeks");
    for d in [ymd(2020, 12, 31), ymd(2021, 1, 3), ymd(2021, 1, 4), ymd(2024, 12, 30)] {
        let week: NaiveWeek = d.week(Weekday::Mon);
        println!("{d} {:?} {} days {}..{}", d.iso_week(), d.format("%G-W%V-%u / %U %W"), week.first_day(), week.last_day());
    }

    println!("-- ages and spans");
    let born = ymd(1992, 2, 29);
    for on in [ymd(2020, 2, 28), ymd(2020, 2, 29), ymd(2021, 3, 1), ymd(1990, 1, 1)] {
        println!("on {on}: {:?} years, {} days", on.years_since(born), (on - born).num_days());
    }
    println!("mondays: {:?}", ymd(2024, 7, 1).iter_weeks().take(4).map(|d| d.to_string()).collect::<Vec<_>>());
    println!("leap years: {:?}", (1896..=1912).filter(|y| ymd(*y, 1, 1).leap_year()).collect::<Vec<_>>());
    println!("range {} .. {}", NaiveDate::MIN, NaiveDate::MAX);
    println!("{:?} {:?} {:?}", NaiveDate::MAX.succ_opt(), Weekday::Sun.succ(), Month::January.pred());
}
