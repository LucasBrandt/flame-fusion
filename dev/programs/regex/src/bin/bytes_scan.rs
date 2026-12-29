//! Scan binary data with regex::bytes, then mix in some text extraction.
use regex::bytes::{Captures, Regex as BytesRegex, RegexBuilder as BytesBuilder, RegexSet as BytesSet};
use regex::Regex;

fn hexdump(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
}

/// Like the `strings` tool.
fn strings(data: &[u8], min: usize) -> Vec<(usize, String)> {
    let re = BytesRegex::new(&format!(r"(?-u)[\x20-\x7e]{{{min},}}")).unwrap();
    re.find_iter(data).map(|m| (m.start(), String::from_utf8_lossy(m.as_bytes()).into_owned())).collect()
}

fn parse_headers(raw: &[u8]) -> Option<(u16, Vec<(String, String)>, &[u8])> {
    let head = BytesRegex::new(r"(?s-u)^HTTP/1\.[01] (\d{3}) [^\r\n]*\r\n(.*?)\r\n\r\n(.*)$").unwrap();
    let field = BytesRegex::new(r"(?m)^([\w-]+):[ \t]*(.*?)\r?$").unwrap();
    let (_, [status, fields, body]) = head.captures(raw)?.extract();
    let fields = field
        .captures_iter(fields)
        .map(|c| c.extract())
        .map(|(_, [k, v])| (String::from_utf8_lossy(k).to_ascii_lowercase(), String::from_utf8_lossy(v).into_owned()))
        .collect();
    Some((std::str::from_utf8(status).ok()?.parse().ok()?, fields, body))
}

fn main() {
    let mut blob = b"\x7fELF\x02\x01\x00\x00".to_vec();
    blob.extend_from_slice(b"/lib/ld.so\0\xff\xfe\x00main\0ab\0printf\x01\x80libc.so.6\0");
    for (at, s) in strings(&blob, 4) {
        println!("{at:>4} {s}");
    }

    let magic = BytesSet::new([r"(?-u)^\x7fELF", r"(?-u)^\x89PNG\r\n\x1a\n", r"^%PDF-(\d)", r"(?-u)\xff\xfe"]).unwrap();
    for sample in [&blob[..], b"\x89PNG\r\n\x1a\n\0\0", b"%PDF-1.7", b"plain"] {
        println!("{:<30} {:?}", hexdump(&sample[..sample.len().min(8)]), magic.matches(sample).into_iter().collect::<Vec<_>>());
    }

    let raw = b"HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nX-Empty:\r\nServer:  demo/0.1\r\n\r\nnot\xffhere\r\n\r\n";
    match parse_headers(raw) {
        Some((status, fields, body)) => {
            println!("status {status}");
            for (k, v) in fields {
                println!("  {k} = {v:?}");
            }
            println!("  body {}", hexdump(body));
        }
        None => println!("malformed response"),
    }
    println!("malformed: {:?}", parse_headers(b"HTTP/2 200\r\n\r\n"));

    let runs = BytesRegex::new(r"(?-u)(\x00+)").unwrap();
    let packed = runs.replace_all(b"a\0\0\0b\0c\0\0", |c: &Captures| vec![0u8, c[1].len() as u8]);
    println!("packed {}", hexdump(&packed));
    let crlf = BytesBuilder::new("$").multi_line(true).crlf(true).build().unwrap();
    println!("crlf ends {:?}", crlf.find_iter(b"a\r\nbc\n").map(|m| m.start()).collect::<Vec<_>>());
    println!("templated {:?}", String::from_utf8_lossy(&BytesRegex::new(r"(\w)(\w)").unwrap().replace_all(b"abcd", &b"$2$1"[..])));

    // Text side: extract::<N>, split_inclusive-like behaviour and named lookups.
    let re = Regex::new(r"(?<key>\w+)=(?<value>\w*)").unwrap();
    let query = "a=1&b=&long_name=xyz&=bad";
    for (full, [key, value]) in re.captures_iter(query).map(|c| c.extract()) {
        println!("{full:<14} {key} -> {value:?}");
    }
    let amp = Regex::new("&").unwrap();
    println!("{:?} {:?}", amp.split(query).collect::<Vec<_>>(), amp.splitn(query, 2).last());
    println!("static captures: {:?} {:?}", re.static_captures_len(), Regex::new("(a)|b").unwrap().static_captures_len());
    println!("{:?}", re.captures("k=v").unwrap());

    let port = Regex::new(r":(\d+)").unwrap();
    let ports: Vec<_> = ["h:80", "h:65536"].iter().map(|h| port.captures(h).unwrap()[1].parse::<u16>()).collect();
    println!("{ports:?}");
    let caps = port.captures("localhost:8080").unwrap();
    println!("{}", &caps["port"]);
}
