//! Money with exact decimals.
use rust_decimal::prelude::*;
use rust_decimal::RoundingStrategy;
use rust_decimal_macros::dec;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Credit,
    Debit,
}

fn interest(principal: Decimal, rate: Decimal, years: u32) -> Decimal {
    (0..years).fold(principal, |p, _| (p * (Decimal::ONE + rate)).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero))
}
fn split(total: Decimal, n: u32) -> Vec<Decimal> {
    let share = (total / Decimal::from(n)).round_dp_with_strategy(2, RoundingStrategy::ToZero);
    let mut parts = vec![share; n as usize];
    let rest = total - share * Decimal::from(n);
    parts[0] += rest;
    parts
}

fn main() {
    println!("{} {}", 0.1 + 0.2, dec!(0.1) + dec!(0.2));
    let entries = [(Kind::Credit, "1200.00"), (Kind::Debit, "33.335"), (Kind::Debit, "4e1"), (Kind::Credit, "0.005")];
    let mut sums: BTreeMap<Kind, Decimal> = BTreeMap::new();
    for (kind, text) in entries {
        let amount = Decimal::from_str(text).or_else(|_| Decimal::from_scientific(text)).unwrap();
        *sums.entry(kind).or_default() += amount;
    }
    println!("{sums:?}");
    let balance = sums[&Kind::Credit] - sums[&Kind::Debit];
    println!("{balance} {:.1} {:>12} {}", balance, balance, balance.round_dp(2));
    println!("{} {:?}", interest(dec!(1000), dec!(0.0325), 5), split(dec!(100), 3));
    println!("{} {} {}", dec!(2.50).normalize(), dec!(2.50).scale(), dec!(2.50) == dec!(2.5));
    println!("{} {} {}", dec!(-7.5) % dec!(2), dec!(-7.5).trunc(), dec!(-7.5).abs().floor());
    println!("{} {}", dec!(10) / dec!(3), dec!(2).powi(-3));
    println!("{:?} {:?}", Decimal::MAX.checked_add(Decimal::ONE), dec!(1).checked_div(Decimal::ZERO));
    println!("{:?} {:?} {:?}", dec!(42.9).to_i32(), dec!(1.25).to_f64(), Decimal::from_f64(0.1));
    println!("{:?}", "12,5".parse::<Decimal>().map_err(|e| e.to_string()));
    println!("{} {}", dec!(2).sqrt().unwrap(), dec!(1234567.891).to_string().len());
    let mut v = vec![dec!(3), dec!(-1.5), dec!(2.25)];
    v.sort();
    println!("{v:?} {} {:?}", v.iter().sum::<Decimal>(), v.iter().max());
}
