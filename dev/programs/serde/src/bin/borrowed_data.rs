//! Zero-copy deserialization: &str, Cow, #[serde(borrow)] and owned fallbacks.
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
struct LogLine<'a> {
    level: &'a str,
    #[serde(borrow)]
    message: Cow<'a, str>,
    #[serde(borrow, default)]
    fields: BTreeMap<&'a str, Cow<'a, str>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Envelope<'a, T> {
    source: &'a str,
    seq: u32,
    #[serde(bound(deserialize = "T: Deserialize<'de>"))]
    payload: T,
}

#[derive(Debug, Deserialize)]
struct OwnedLine {
    level: String,
    message: String,
}

fn kind(c: &Cow<str>) -> &'static str {
    match c {
        Cow::Borrowed(_) => "borrowed",
        Cow::Owned(_) => "owned",
    }
}

fn points_into(haystack: &str, needle: &str) -> bool {
    let range = haystack.as_bytes().as_ptr_range();
    range.contains(&needle.as_ptr())
}

fn load<T: DeserializeOwned>(text: String) -> serde_json::Result<T> {
    serde_json::from_str(&text)
}

fn main() {
    let log = r#"{"level":"info","message":"started","fields":{"port":"8080","path":"C:\\tmp"}}
{"level":"warn","message":"tab\there \u00e9\ud83e\udd80"}
{"level":"error","message":"plain é text","fields":{}}"#;

    for line in log.lines() {
        let entry: LogLine = serde_json::from_str(line).expect("valid log line");
        println!("[{:>5}] {} ({}, in input: {})", entry.level, entry.message, kind(&entry.message),
            points_into(line, &entry.message));
        for (k, v) in &entry.fields {
            println!("        {k} = {v} ({})", kind(v));
        }
        println!("        -> {}", serde_json::to_string(&entry).unwrap());
    }

    let text = String::from(r#"{"source":"web","seq":7,"payload":{"level":"debug","message":"nested"}}"#);
    let env: Envelope<LogLine> = serde_json::from_str(&text).unwrap();
    println!("{} #{}: {}/{}", env.source, env.seq, env.payload.level, env.payload.message);
    let nums: Envelope<Vec<(u8, char)>> =
        serde_json::from_str(r#"{"source":"t","seq":1,"payload":[[1,"a"],[2,"ß"]]}"#).unwrap();
    println!("{nums:?}");

    let owned: OwnedLine = load(log.lines().nth(1).unwrap().to_owned()).unwrap();
    println!("{}: {} chars, {} bytes", owned.level, owned.message.chars().count(), owned.message.len());

    // Escapes cannot be borrowed as &str.
    let err = serde_json::from_str::<LogLine>(r#"{"level":"in\nfo","message":""}"#).unwrap_err();
    println!("error: {err}");
    // from_reader needs an owned type, because the bytes are gone afterwards.
    let err = serde_json::from_reader::<_, OwnedLine>(&b"{\"level\":\"x\"}"[..]);
    println!("reader: {}", err.map(|e| e.level).unwrap_err());
    let bytes: &[u8] = serde_json::from_str("\"raw bytes\"").unwrap();
    println!("{bytes:?}");
    let invalid = serde_json::from_slice::<&str>(b"\"\xff\xfe\"");
    println!("utf8: {}", invalid.unwrap_err());

    let lines: Result<Vec<LogLine>, _> = ["{\"level\":\"a\",\"message\":\"b\"}", "{\"level\":3}"]
        .iter()
        .map(|l| serde_json::from_str(l))
        .collect();
    let all = lines.unwrap();
    println!("unreachable: {}", all.len());
}
