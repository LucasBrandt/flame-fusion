//! Serialising structs to TOML, dates, Spanned values and a catalogue of errors.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toml::value::{Date, Datetime, Time};
use toml::Spanned;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Report {
    name: String,
    ratio: f64,
    limits: [i64; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    created: Datetime,
    owner: Owner,
    jobs: Vec<Job>,
    env: BTreeMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Owner {
    id: u32,
    at: Time,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind")]
enum Job {
    Build { target: String },
    Test { filter: Vec<String>, due: Date },
}

#[derive(Debug, Deserialize)]
struct Limits {
    low: Spanned<i64>,
    high: Spanned<i64>,
}

fn check(source: &str) -> Result<Limits, toml::de::Error> {
    toml::from_str(source)
}

fn main() {
    let report = Report {
        name: "nightly \"x\"\tüber\nline 2".into(),
        ratio: 3.0,
        limits: [i64::MIN, i64::MAX],
        note: None,
        created: "1987-07-05T17:45:56.123+02:00".parse().unwrap(),
        owner: Owner { id: 7, at: Time { hour: 6, minute: 5, second: Some(4), nanosecond: None } },
        jobs: vec![
            Job::Build { target: "wasm32".into() },
            Job::Test { filter: vec!["a".into(), "it's".into()], due: Date { year: 2030, month: 1, day: 9 } },
        ],
        env: [("PATH", "/bin"), ("with space", ""), ("é", "\\")].map(|(k, v)| (k.into(), v.into())).into(),
    };
    let text = toml::to_string(&report).unwrap();
    println!("{text}");
    println!("{}", toml::to_string_pretty(&report).unwrap());
    println!("round trip: {}", toml::from_str::<Report>(&text).unwrap() == report);

    println!("== serialize errors");
    println!("{:?}", toml::to_string(&5).map_err(|e| e.to_string()));
    println!("{:?}", toml::to_string(&BTreeMap::from([("big", u64::MAX)])).map_err(|e| e.to_string()));
    println!("{:?}", toml::to_string(&BTreeMap::from([("unit", ())])).map_err(|e| e.to_string()));
    println!("{:?}", toml::to_string(&BTreeMap::from([("inf", f64::INFINITY)])));

    println!("== parse errors");
    let mut errors = 0;
    for source in [
        "low = 1\nhigh = 2",
        "low = 1",
        "low = 1\nhigh = \"2\"",
        "low = 1\nlow = 2",
        "low = \nhigh = 2",
        "low = 1\nhigh = 99999999999999999999",
        "[section\nlow = 1",
        "low = 'unterminated\nhigh = 1",
        "low = 1979-13-01",
        "low = \"\\q\"",
        "high = 01",
        "low 5",
    ] {
        match check(source) {
            Ok(limits) => println!(
                "ok: low={} at {:?}, high={} at {:?}",
                limits.low.get_ref(), limits.low.span(), limits.high.as_ref(), limits.high.span()
            ),
            Err(e) => {
                errors += 1;
                println!("span={:?} message={}\n{e}", e.span(), e.message());
            }
        }
    }

    let limits = check("low = 10 # comment\nhigh = 3").unwrap();
    if limits.low.get_ref() > limits.high.get_ref() {
        eprintln!("low at bytes {:?} exceeds high; {errors} earlier errors", limits.low.span());
        std::process::exit(2);
    }
}
