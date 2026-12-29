//! Several crates at once, as programs have them: parses a web server log and reports on it.
use anyhow::{bail, ensure, Context, Result};
use chrono::{DateTime, FixedOffset, Timelike};
use indexmap::IndexMap;
use regex::Regex;
use std::net::IpAddr;
use std::sync::LazyLock;

static LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(?P<ip>\S+) \S+ \S+ \[(?P<time>[^\]]+)\] "(?P<method>[A-Z]+) (?P<path>[^ "]+)[^"]*" (?P<status>\d{3}) (?P<size>\d+|-)$"#).unwrap()
});

struct Hit {
    ip: IpAddr,
    time: DateTime<FixedOffset>,
    path: String,
    status: u16,
    size: Option<u64>,
}

fn parse(line: &str) -> Result<Hit> {
    let c = LINE.captures(line).with_context(|| format!("not a log line: {line:?}"))?;
    let status: u16 = c["status"].parse()?;
    ensure!((100..600).contains(&status), "status {status} does not exist");
    if &c["method"] == "BREW" {
        bail!("this is not a teapot");
    }
    Ok(Hit {
        ip: c["ip"].parse().with_context(|| format!("bad address {}", &c["ip"]))?,
        time: DateTime::parse_from_str(&c["time"], "%d/%b/%Y:%H:%M:%S %z").context("bad time")?,
        path: c["path"].split('?').next().unwrap_or_default().to_owned(),
        status,
        size: c.name("size").and_then(|m| m.as_str().parse().ok()),
    })
}

const LOG: &str = r#"10.0.0.1 - - [10/Oct/2023:13:55:36 +0200] "GET /index.html HTTP/1.1" 200 2326
10.0.0.2 - ann [10/Oct/2023:13:56:01 +0200] "GET /img/a.png?v=2 HTTP/1.1" 304 -
::1 - - [10/Oct/2023:14:02:11 +0000] "POST /login HTTP/1.1" 500 12
10.0.0.1 - - [10/Oct/2023:14:05:00 +0200] "GET /index.html HTTP/1.1" 200 2326
what is this
999.1.1.1 - - [10/Oct/2023:14:05:00 +0200] "GET / HTTP/1.1" 200 1
10.0.0.3 - - [31/Feb/2023:14:05:00 +0200] "GET / HTTP/1.1" 200 1
10.0.0.3 - - [10/Oct/2023:14:05:00 +0200] "GET / HTTP/1.1" 799 1
10.0.0.4 - - [10/Oct/2023:14:05:00 +0200] "BREW /pot HTCPCP/1.0" 418 0"#;

fn main() -> Result<()> {
    let mut paths: IndexMap<String, (u32, u64)> = IndexMap::new();
    let mut hours = [0; 24];
    let mut last: Option<Hit> = None;
    for (n, line) in LOG.lines().enumerate() {
        match parse(line) {
            Ok(hit) => {
                let entry = paths.entry(hit.path.clone()).or_default();
                entry.0 += 1;
                entry.1 += hit.size.unwrap_or(0);
                hours[hit.time.to_utc().hour() as usize] += 1;
                last = Some(hit);
            }
            Err(e) => println!("line {}: {e:#}", n + 1),
        }
    }
    paths.sort_by(|a, x, b, y| y.0.cmp(&x.0).then_with(|| a.cmp(b)));
    for (path, (hits, bytes)) in &paths {
        println!("{path:<12} {hits} {bytes}");
    }
    println!("{:?}", hours.iter().enumerate().filter(|(_, n)| **n > 0).collect::<Vec<_>>());
    let last = last.context("no hits")?;
    println!("{} {} {} {:?}", last.ip, last.time.to_rfc3339(), last.status, last.ip.is_loopback());
    parse("").context("reading the end")?;
    Ok(())
}
