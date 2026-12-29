//! A small JSON "linter" that reports category, line and column, with a caret.
use serde::Deserialize;
use serde_json::error::Category;
use std::process::ExitCode;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Package {
    name: String,
    version: (u16, u16, u16),
    #[serde(default)]
    authors: Vec<Author>,
    license: Option<License>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Author {
    name: String,
    age: u8,
}

#[derive(Debug, Deserialize)]
enum License {
    #[serde(rename = "MIT")]
    Mit,
    #[serde(rename = "Apache-2.0")]
    Apache2,
}

fn explain(name: &str, source: &str) -> Result<Package, String> {
    serde_json::from_str::<Package>(source).map_err(|err| {
        let category = match err.classify() {
            Category::Io => "io",
            Category::Syntax => "syntax",
            Category::Data => "data",
            Category::Eof => "eof",
        };
        let mut report = format!("{name}:{}:{}: [{category}] {err}", err.line(), err.column());
        if let Some(text) = source.lines().nth(err.line().saturating_sub(1)) {
            report += &format!("\n  | {text}\n  | {:>width$}", "^", width = err.column().max(1));
        }
        report
    })
}

fn main() -> ExitCode {
    let samples = [
        ("good.json", "{\"name\": \"a\", \"version\": [1, 2, 3], \"license\": \"MIT\"}"),
        ("trailing_comma.json", "{\n  \"name\": \"a\",\n  \"version\": [1, 2, 3],\n}"),
        ("wrong_type.json", "{\n  \"name\": 5\n}"),
        ("short_tuple.json", "{\"name\": \"a\", \"version\": [1, 2]}"),
        ("long_tuple.json", "{\"name\": \"a\", \"version\": [1, 2, 3, 4]}"),
        ("range.json", "{\"name\": \"a\", \"version\": [1, 2, 70000]}"),
        ("nested.json", "{\"name\": \"a\",\n \"version\": [1,2,3],\n \"authors\": [\n  {\"name\": \"x\", \"age\": 3},\n  {\"name\": \"y\"}\n ]}"),
        ("variant.json", "{\"name\": \"a\", \"version\": [1,2,3], \"license\": \"GPL\"}"),
        ("eof.json", "{\"name\": \"a\", \"version\": [1, 2"),
        ("empty.json", ""),
        ("trailing.json", "{\"name\":\"a\",\"version\":[0,0,1]} extra"),
        ("control.json", "{\"name\": \"a\nb\"}"),
        ("escape.json", "{\"name\": \"a\\qb\"}"),
        ("surrogate.json", "{\"name\": \"\\ud800\"}"),
        ("literal.json", "{\"name\": \"a\", \"license\": nul}"),
        ("colon.json", "{\"name\" \"a\"}"),
        ("number.json", "{\"version\": [01, 2, 3]}"),
        ("key.json", "{name: 1}"),
        ("float.json", "{\"version\": [1.5, 2, 3]}"),
        ("array.json", "[]"),
    ];
    let mut bad = 0u8;
    for (name, source) in samples {
        match explain(name, source) {
            Ok(pkg) => println!("{name}: ok {pkg:?}"),
            Err(report) => {
                bad += 1;
                println!("{report}");
            }
        }
    }

    let deep = "[".repeat(200);
    println!("{}", serde_json::from_str::<serde_json::Value>(&deep).unwrap_err());
    let err = serde_json::from_str::<u8>("\"x\"").unwrap_err();
    println!("{err:?} data={} syntax={} eof={} io={}", err.is_data(), err.is_syntax(), err.is_eof(), err.is_io());
    let io: std::io::Error = serde_json::from_str::<u8>("").unwrap_err().into();
    println!("{:?}: {io}", io.kind());
    let custom = <serde_json::Error as serde::de::Error>::custom("quota exceeded");
    println!("{custom} at {}:{}", custom.line(), custom.column());

    eprintln!("{bad} of {} files are invalid", samples.len());
    if bad == 0 { ExitCode::SUCCESS } else { ExitCode::from(bad) }
}
