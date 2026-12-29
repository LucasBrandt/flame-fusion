//! Parse web-server access log lines with regex-lite and summarise them.
use regex_lite::{Captures, Regex};
use std::collections::BTreeMap;
use std::fmt;

const LOG: &str = r#"
127.0.0.1 - - [10/Oct/2023:13:55:36 +0000] "GET /index.html HTTP/1.1" 200 2326
10.0.0.7 - alice [10/Oct/2023:13:55:40 +0000] "POST /api/items?id=7 HTTP/1.1" 201 57
10.0.0.7 - alice [10/Oct/2023:13:56:02 +0000] "GET /api/items HTTP/2" 500 -
this line is garbage
192.168.1.9 - - [10/Oct/2023:14:01:11 +0000] "GET /favicon.ico HTTP/1.1" 404 209
127.0.0.1 - bob [10/Oct/2023:14:07:00 +0000] "DELETE /api/items/3 HTTP/1.1" 204 0
"#;

#[derive(Debug)]
struct Hit<'h> {
    ip: &'h str,
    user: Option<&'h str>,
    time: (u8, u8, u8),
    method: &'h str,
    path: &'h str,
    status: u16,
    bytes: Option<u64>,
}

#[derive(Debug, PartialEq)]
struct BadLine(usize, String);

impl fmt::Display for BadLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: cannot parse {:?}", self.0, self.1)
    }
}

fn line_regex() -> Regex {
    Regex::new(
        r#"(?x)
        ^(?<ip>\d{1,3}(?:\.\d{1,3}){3}) \s - \s (?<user>\S+) \s
        \[ (?<date>[^:\]]+) : (?<h>\d\d):(?<m>\d\d):(?<s>\d\d) \s [^\]]+ \] \s
        "(?P<method>[A-Z]+) \s (?P<path>[^\s?]+) (?:\?(?P<query>\S*))? \s HTTP/[\d.]+" \s
        (?<status>\d{3}) \s (?<bytes>\d+|-)$   # size may be a dash
        "#,
    )
    .expect("valid pattern")
}

fn to_hit<'h>(caps: &Captures<'h>) -> Hit<'h> {
    let get = |name| caps.name(name).map(|m| m.as_str()).unwrap();
    let num = |name| get(name).parse::<u8>().unwrap();
    Hit {
        ip: get("ip"),
        user: Some(get("user")).filter(|u| *u != "-"),
        time: (num("h"), num("m"), num("s")),
        method: get("method"),
        path: get("path"),
        status: caps["status"].parse().unwrap(),
        bytes: caps["bytes"].parse().ok(),
    }
}

fn main() {
    let re = line_regex();
    println!("groups: {:?}", re.capture_names().flatten().collect::<Vec<_>>());
    println!("captures_len: {}", re.captures_len());

    let mut hits = Vec::new();
    let mut errors = Vec::new();
    for (n, line) in LOG.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        match re.captures(line) {
            Some(caps) => {
                if let Some(q) = caps.name("query") {
                    println!("query {:?} at {:?}", q.as_str(), q.range());
                }
                hits.push(to_hit(&caps));
            }
            None => errors.push(BadLine(n, line.to_string())),
        }
    }
    for hit in &hits {
        println!("{hit:?}");
    }

    let mut by_class: BTreeMap<u16, Vec<&str>> = BTreeMap::new();
    for h in &hits {
        by_class.entry(h.status / 100).or_default().push(h.path);
    }
    for (class, paths) in &by_class {
        println!("{class}xx: {}", paths.join(" "));
    }
    let total: u64 = hits.iter().filter_map(|h| h.bytes).sum();
    let users = hits.iter().filter_map(|h| h.user).collect::<Vec<_>>();
    println!("total bytes {total}, users {users:?}, last at {:?}", hits.last().map(|h| h.time));
    println!("{} DELETE from {}", hits.iter().filter(|h| h.method == "DELETE").count(), hits[4].ip);

    for e in &errors {
        eprintln!("warning: {e}");
    }
    std::process::exit(if errors.is_empty() { 0 } else { 65 });
}
