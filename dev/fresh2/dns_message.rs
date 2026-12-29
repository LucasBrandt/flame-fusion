//! DNS wire format: names with compression pointers, several record types, a little resolver.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Name(Vec<Box<[u8]>>);

#[derive(Debug, PartialEq, Eq)]
enum WireError {
    Short { at: usize, need: usize },
    PointerLoop(usize),
    BadLabel(u8),
    LabelTooLong(String),
    NameTooLong(usize),
    BadType(u16),
}

type Result<T> = std::result::Result<T, WireError>;

impl Name {
    fn parse(s: &str) -> Result<Name> {
        let labels: Vec<Box<[u8]>> = s
            .trim_end_matches('.')
            .split('.')
            .filter(|l| !l.is_empty())
            .map(|l| match l.len() {
                0..=63 => Ok(l.to_ascii_lowercase().into_bytes().into_boxed_slice()),
                _ => Err(WireError::LabelTooLong(l.chars().take(8).collect::<String>() + "...")),
            })
            .collect::<Result<_>>()?;
        let total = labels.iter().map(|l| l.len() + 1).sum::<usize>() + 1;
        if total > 255 { Err(WireError::NameTooLong(total)) } else { Ok(Name(labels)) }
    }
    fn parent(&self) -> Option<Name> {
        self.0.split_first().map(|(_, rest)| Name(rest.to_vec()))
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str(".");
        }
        for l in &self.0 {
            for &b in l.iter() {
                match b {
                    b'.' | b'\\' => write!(f, "\\{}", b as char)?,
                    0x21..=0x7e => write!(f, "{}", b as char)?,
                    _ => write!(f, "\\{b:03}")?,
                }
            }
            f.write_str(".")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Data {
    A(Ipv4Addr),
    Aaaa(Ipv6Addr),
    Cname(Name),
    Mx { preference: u16, exchange: Name },
    Txt(Vec<Vec<u8>>),
    Other(u16, Vec<u8>),
}

impl Data {
    const fn code(&self) -> u16 {
        match self {
            Data::A(_) => 1,
            Data::Cname(_) => 5,
            Data::Mx { .. } => 15,
            Data::Txt(_) => 16,
            Data::Aaaa(..) => 28,
            Data::Other(t, _) => *t,
        }
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Data::A(ip) => write!(f, "A {ip}"),
            Data::Aaaa(ip) => write!(f, "AAAA {ip}"),
            Data::Cname(n) => write!(f, "CNAME {n}"),
            Data::Mx { preference, exchange } => write!(f, "MX {preference} {exchange}"),
            Data::Txt(parts) => {
                write!(f, "TXT")?;
                parts.iter().try_for_each(|p| write!(f, " \"{}\"", p.escape_ascii()))
            }
            Data::Other(t, d) => write!(f, "TYPE{t} {}", d.iter().map(|b| format!("{b:02x}")).collect::<String>()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Record {
    name: Name,
    ttl: u32,
    data: Data,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Message {
    id: u16,
    response: bool,
    recursion: bool,
    rcode: u8,
    questions: Vec<(Name, u16)>,
    answers: Vec<Record>,
    extra: Vec<Record>,
}

struct Encoder {
    out: Vec<u8>,
    seen: HashMap<Vec<Box<[u8]>>, u16>,
}

impl Encoder {
    fn u16(&mut self, v: u16) {
        self.out.extend_from_slice(&v.to_be_bytes());
    }
    fn name(&mut self, n: &Name) {
        for i in 0..n.0.len() {
            let suffix = &n.0[i..];
            if let Some(&at) = self.seen.get(suffix) {
                return self.u16(0xc000 | at);
            }
            if self.out.len() < 0x4000 {
                self.seen.insert(suffix.to_vec(), self.out.len() as u16);
            }
            self.out.push(suffix[0].len() as u8);
            self.out.extend_from_slice(&suffix[0]);
        }
        self.out.push(0);
    }
    fn record(&mut self, r: &Record) {
        self.name(&r.name);
        self.u16(r.data.code());
        self.u16(1);
        self.out.extend(r.ttl.to_be_bytes());
        let at = self.out.len();
        self.u16(0);
        match &r.data {
            Data::A(ip) => self.out.extend(ip.octets()),
            Data::Aaaa(ip) => self.out.extend(ip.octets()),
            Data::Cname(n) => self.name(n),
            Data::Mx { preference, exchange } => {
                self.u16(*preference);
                self.name(exchange);
            }
            Data::Txt(parts) => {
                for p in parts {
                    self.out.push(p.len() as u8);
                    self.out.extend(p);
                }
            }
            Data::Other(_, d) => self.out.extend(d),
        }
        let len = (self.out.len() - at - 2) as u16;
        self.out[at..at + 2].copy_from_slice(&len.to_be_bytes());
    }
}

impl Message {
    fn encode(&self) -> Vec<u8> {
        let mut e = Encoder { out: Vec::with_capacity(512), seen: HashMap::new() };
        e.u16(self.id);
        e.u16((self.response as u16) << 15 | (self.recursion as u16) << 8 | self.rcode as u16 & 0xf);
        for n in [self.questions.len(), self.answers.len(), 0, self.extra.len()] {
            e.u16(n as u16);
        }
        for (n, t) in &self.questions {
            e.name(n);
            e.u16(*t);
            e.u16(1);
        }
        self.answers.iter().chain(&self.extra).for_each(|r| e.record(r));
        e.out
    }

    fn decode(buf: &[u8]) -> Result<Message> {
        let mut d = Decoder { buf, at: 0 };
        let id = d.u16()?;
        let flags = d.u16()?;
        let [qd, an, ns, ar] = [d.u16()?, d.u16()?, d.u16()?, d.u16()?];
        let questions = (0..qd)
            .map(|_| {
                let n = d.name()?;
                let t = d.u16()?;
                d.u16().map(|_class| (n, t))
            })
            .collect::<Result<Vec<_>>>()?;
        let answers = (0..an).map(|_| d.record()).collect::<Result<_>>()?;
        let mut extra: Vec<Record> = (0..ns).map(|_| d.record()).collect::<Result<_>>()?;
        for _ in 0..ar {
            extra.push(d.record()?);
        }
        Ok(Message { id, response: flags >> 15 == 1, recursion: flags & 0x100 != 0, rcode: (flags & 0xf) as u8, questions, answers, extra })
    }
}

struct Decoder<'b> {
    buf: &'b [u8],
    at: usize,
}

impl<'b> Decoder<'b> {
    fn bytes(&mut self, n: usize) -> Result<&'b [u8]> {
        let s = self.buf.get(self.at..self.at + n).ok_or(WireError::Short { at: self.at, need: n })?;
        self.at += n;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.bytes(N).map(|b| <[u8; N]>::try_from(b).unwrap())
    }
    fn u16(&mut self) -> Result<u16> {
        self.array().map(u16::from_be_bytes)
    }
    fn name(&mut self) -> Result<Name> {
        let mut labels = Vec::new();
        let mut visited = HashSet::new();
        let mut resume = None;
        loop {
            let start = self.at;
            match self.bytes(1)?[0] {
                0 => break,
                n @ 1..=63 => labels.push(self.bytes(n as usize)?.to_ascii_lowercase().into()),
                hi @ 0xc0.. => {
                    let to = usize::from(hi & 0x3f) << 8 | self.bytes(1)?[0] as usize;
                    resume.get_or_insert(self.at);
                    if !visited.insert(to) {
                        return Err(WireError::PointerLoop(start));
                    }
                    self.at = to;
                }
                other => return Err(WireError::BadLabel(other)),
            }
        }
        if let Some(at) = resume {
            self.at = at;
        }
        Ok(Name(labels))
    }
    fn record(&mut self) -> Result<Record> {
        let name = self.name()?;
        let kind = self.u16()?;
        let _class = self.u16()?;
        let ttl = u32::from_be_bytes(self.array()?);
        let len = self.u16()? as usize;
        let end = self.at + len;
        let data = match kind {
            1 => Data::A(self.array::<4>()?.into()),
            28 => Data::Aaaa(Ipv6Addr::from(self.array::<16>()?)),
            5 => Data::Cname(self.name()?),
            15 => Data::Mx { preference: self.u16()?, exchange: self.name()? },
            16 => {
                let mut parts = vec![];
                while self.at < end {
                    let n = self.array::<1>()?[0];
                    parts.push(self.bytes(n.into())?.to_vec());
                }
                Data::Txt(parts)
            }
            0 => return Err(WireError::BadType(kind)),
            t => Data::Other(t, self.bytes(len)?.to_vec()),
        };
        Ok(Record { name, ttl, data })
    }
}

#[derive(Default)]
struct Zone(BTreeMap<Name, Vec<(u32, Data)>>);

impl Zone {
    fn load(text: &str) -> std::result::Result<Zone, String> {
        let mut zone = Zone::default();
        for (i, line) in text.lines().map(str::trim).enumerate().filter(|(_, l)| !l.is_empty()) {
            let mut w = line.split_whitespace();
            let mut parse = || -> Option<std::result::Result<(Name, u32, Data), WireError>> {
                let name = Name::parse(w.next()?);
                let ttl = w.next()?.parse().ok()?;
                let (kind, value) = (w.next()?, w.next()?);
                let data = match (kind, value.parse::<IpAddr>()) {
                    ("A", Ok(IpAddr::V4(ip))) => Data::A(ip),
                    ("AAAA", Ok(IpAddr::V6(ip))) => Data::Aaaa(ip),
                    ("CNAME", _) => match Name::parse(value) { Ok(n) => Data::Cname(n), Err(e) => return Some(Err(e)) },
                    ("MX", _) => Data::Mx { preference: value.parse().ok()?, exchange: Name::parse(w.next()?).ok()? },
                    ("TXT", _) => Data::Txt(std::iter::once(value).chain(w.by_ref()).map(|s| s.as_bytes().to_vec()).collect()),
                    _ => return None,
                };
                Some(name.map(|n| (n, ttl, data)))
            };
            let (n, ttl, data) = parse().ok_or_else(|| format!("line {}: cannot parse {line:?}", i + 1))?.map_err(|e| format!("line {}: {e:?}", i + 1))?;
            zone.0.entry(n).or_default().push((ttl, data));
        }
        Ok(zone)
    }

    fn answer(&self, query: &Message) -> Message {
        let mut m = Message { response: true, ..query.clone() };
        for (name, kind) in &query.questions {
            let mut cur = name.clone();
            for _hop in 0..5 {
                let Some(records) = self.lookup(&cur) else {
                    m.rcode = 3;
                    break;
                };
                let hits = records.iter().filter(|(_, d)| d.code() == *kind || d.code() == 5);
                m.answers.extend(hits.map(|(ttl, data)| Record { name: cur.clone(), ttl: *ttl, data: data.clone() }));
                match m.answers.last() {
                    Some(Record { data: Data::Cname(next), .. }) if *kind != 5 => cur = next.clone(),
                    _ => break,
                }
            }
        }
        let hosts: Vec<Name> = m.answers.iter().filter_map(|r| if let Data::Mx { exchange, .. } = &r.data { Some(exchange.clone()) } else { None }).collect();
        for h in hosts {
            for (ttl, d) in self.0.get(&h).into_iter().flatten().filter(|(_, d)| matches!(d, Data::A(_) | Data::Aaaa(_))) {
                m.extra.push(Record { name: h.clone(), ttl: *ttl, data: d.clone() });
            }
        }
        m
    }

    /// Exact match first, then wildcards on each parent.
    fn lookup(&self, name: &Name) -> Option<&Vec<(u32, Data)>> {
        if let Some(r) = self.0.get(name) {
            return Some(r);
        }
        let mut cur = name.parent();
        while let Some(p) = cur {
            let mut labels = p.0.clone();
            labels.insert(0, Box::from(&b"*"[..]));
            if let Some(r) = self.0.get(&Name(labels)) {
                return Some(r);
            }
            cur = p.parent();
        }
        None
    }
}

fn dump(b: &[u8]) {
    for (i, row) in b.chunks(16).enumerate() {
        let hex: Vec<String> = row.chunks(2).map(|p| p.iter().map(|b| format!("{b:02x}")).collect()).collect();
        let text: String = row.iter().map(|&b| if b.is_ascii_graphic() { b as char } else { '.' }).collect();
        println!("  {:04x}  {:<39}  {text}", i * 16, hex.join(" "));
    }
}

const ZONE: &str = "
    example.com      3600 A     93.184.216.34
    example.com      3600 AAAA  2606:2800:220:1::1946
    example.com      300  MX    10 mail.example.com
    example.com      300  MX    20 backup.example.net
    mail.example.com 300  A     10.0.0.25
    mail.example.com 300  AAAA  ::1
    www.example.com  60   CNAME example.com
    blog.example.com 60   CNAME www.example.com
    loop.example.com 60   CNAME loop.example.com
    *.dev.example.com 5   A     127.0.0.1
    example.com      1    TXT   v=spf1 \"-all\" tab\there
";

fn main() {
    let zone = Zone::load(ZONE).unwrap();
    println!("{} names: {}", zone.0.len(), zone.0.keys().map(|n| n.to_string()).collect::<Vec<_>>().join(" "));
    let queries = [("Example.COM.", 1), ("example.com", 15), ("example.com", 16), ("blog.example.com", 28), ("a.b.dev.example.com", 1), ("nope.org", 1), ("loop.example.com", 1), ("mail.example.com", 16)];
    for (i, (n, t)) in queries.into_iter().enumerate() {
        let q = Message { id: 0x1000 + i as u16, recursion: true, questions: vec![(Name::parse(n).unwrap(), t)], ..Message::default() };
        let wire = zone.answer(&q).encode();
        let m = Message::decode(&wire).unwrap();
        println!("{:#06x} {n} type {t}: rcode {}, {} bytes", m.id, m.rcode, wire.len());
        for (tag, r) in m.answers.iter().map(|r| ("", r)).chain(m.extra.iter().map(|r| ("+", r))) {
            println!("  {tag:1}{} {} {}", r.name, r.ttl, r.data);
        }
        if i == 1 {
            dump(&wire);
        }
        assert_eq!(m.encode(), wire);
    }

    let q = Message { questions: vec![(Name::parse("example.com").unwrap(), 15)], ..Default::default() };
    let wire = zone.answer(&q).encode();
    for cut in [5, 20, 40, wire.len() - 1] {
        println!("cut at {cut}: {:?}", Message::decode(&wire[..cut]).unwrap_err());
    }
    let mut evil = q.encode();
    evil.splice(12.., [3, b'a', 0xff, b'.', 0xc0, 12]);
    println!("{:?}", Message::decode(&evil));
    evil.splice(16.., [0, 0, 0x29, 0, 1]);
    println!("{}", Message::decode(&evil).unwrap().questions[0].0);
    evil[12] = 0x80;
    println!("{:?}", Message::decode(&evil).unwrap_err());
    println!("{:?}", Name::parse(&"x".repeat(64)));
    println!("{:?}", Name::parse(&vec!["abcdefgh"; 30].join(".")));
    for z in ["a.b 5 A ::1", "a.b five A 1.2.3.4", "\n\na 1 CNAME", "a 1 CNAME zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"] {
        println!("{:?}", Zone::load(z).err());
    }
    let v6 = ["::", "2001:db8::1:0:0:1", "1:0:0:4::8", "::ffff:1.2.3.4", "fe80::1"].map(|s| s.parse::<Ipv6Addr>().unwrap());
    println!("{}", v6.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" "));
    println!("{:?} {:?}", v6.iter().max(), Ipv4Addr::new(192, 168, 1, 7).is_private());
}
