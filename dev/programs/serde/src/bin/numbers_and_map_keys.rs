//! Integer limits, float formatting and maps whose keys are not strings.
use serde::{Deserialize, Serialize};
use serde_json::{json, Number, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
enum Currency {
    Eur,
    Usd,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
struct AccountId(u32);

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Ledger {
    balances: BTreeMap<AccountId, BTreeMap<Currency, i128>>,
    flags: BTreeMap<bool, char>,
    offsets: BTreeMap<i8, Option<f32>>,
    seen: BTreeSet<u64>,
}

fn try_parse<T: for<'a> Deserialize<'a> + std::fmt::Debug>(text: &str) {
    let ty = std::any::type_name::<T>();
    match serde_json::from_str::<T>(text) {
        Ok(v) => println!("{ty:>4} {text:<24} {v:?}"),
        Err(e) => println!("{ty:>4} {text:<24} ! {e}"),
    }
}

fn main() {
    for f in [0.0, -0.0, 1.0, 0.1, 1.0 / 3.0, 1e15, 1e16, 1e21, 1.5e300, 5e-324, 1e-5, 123456789.125, f64::MAX] {
        let text = serde_json::to_string(&f).unwrap();
        let back: f64 = serde_json::from_str(&text).unwrap();
        println!("{text} bits_equal={}", back.to_bits() == f.to_bits());
    }
    println!("{}", serde_json::to_string(&[0.1f32, 16777216.0, 1e-7, f32::MAX]).unwrap());
    println!("{}", serde_json::to_string(&[f64::NAN, f64::INFINITY]).unwrap());
    println!("{:?} {:?}", Number::from_f64(f64::NAN), Number::from_f64(2.0));

    try_parse::<u8>("255");
    try_parse::<u8>("256");
    try_parse::<u8>("-1");
    try_parse::<i8>("-128");
    try_parse::<u64>("18446744073709551615");
    try_parse::<u64>("18446744073709551616");
    try_parse::<i64>("9223372036854775808");
    try_parse::<i64>("1.0");
    try_parse::<f64>("7");
    try_parse::<f64>("1e400");
    try_parse::<f32>("0.1");
    try_parse::<u128>("340282366920938463463374607431768211455");
    try_parse::<char>("\"\u{e9}\"");
    try_parse::<char>("\"ab\"");

    for text in ["12", "-12", "12.0", "1E2", "18446744073709551616", "-0"] {
        let v: Value = serde_json::from_str(text).unwrap();
        println!("{text}: {v} i64={} u64={} f64={} {:?}", v.is_i64(), v.is_u64(), v.is_f64(), v.as_f64());
    }

    let ledger = Ledger {
        balances: BTreeMap::from([
            (AccountId(7), BTreeMap::from([(Currency::Usd, -5), (Currency::Eur, 1 << 70)])),
            (AccountId(10), BTreeMap::new()),
        ]),
        flags: [(true, 'y'), (false, '\n')].into(),
        offsets: [(-3, None), (3, Some(0.25))].into(),
        seen: [3, 1, 2, 3].into(),
    };
    let text = serde_json::to_string(&ledger).unwrap();
    println!("{text}");
    println!("same={}", serde_json::from_str::<Ledger>(&text).unwrap() == ledger);

    let rates: HashMap<Currency, f64> = serde_json::from_str(r#"{"USD":1.08,"EUR":1}"#).unwrap();
    let mut sorted: Vec<_> = rates.into_iter().collect();
    sorted.sort_by_key(|(c, _)| *c);
    println!("{sorted:?}");
    println!("{}", serde_json::from_str::<BTreeMap<u8, u8>>(r#"{"1":1,"x":2}"#).unwrap_err());
    println!("{}", serde_json::from_str::<BTreeMap<u8, u8>>(r#"{"1":1,"300":2}"#).unwrap_err());
    println!("{}", serde_json::from_value::<BTreeMap<Currency, u8>>(json!({"GBP": 2})).unwrap_err());
    println!("{}", serde_json::to_string(&HashMap::from([(1.5f64.to_bits(), 1)])).unwrap());

    // Compound keys are rejected when serializing.
    let grid = BTreeMap::from([((0, 1), "a")]);
    println!("{}", serde_json::to_value(&grid).unwrap_err());
    serde_json::to_string(&grid).expect("tuple keys are not strings");
}
