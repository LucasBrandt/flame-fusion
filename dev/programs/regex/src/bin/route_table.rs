//! A URL router and lexer built from RegexSet plus individual captures.
use regex::{Regex, RegexSet, RegexSetBuilder};

struct Router {
    set: RegexSet,
    routes: Vec<(Regex, fn(&[&str]) -> Result<String, u16>)>,
}

impl Router {
    fn new(table: &[(&str, fn(&[&str]) -> Result<String, u16>)]) -> Result<Router, regex::Error> {
        let set = RegexSet::new(table.iter().map(|(p, _)| format!("^{p}$")))?;
        let routes = table
            .iter()
            .map(|(p, h)| Ok((Regex::new(&format!("^{p}$"))?, *h)))
            .collect::<Result<_, regex::Error>>()?;
        Ok(Router { set, routes })
    }

    fn dispatch(&self, path: &str) -> Result<String, u16> {
        let matches = self.set.matches(path);
        let index = matches.iter().next().ok_or(404u16)?;
        let (re, handler) = &self.routes[index];
        let caps = re.captures(path).unwrap();
        let args: Vec<&str> = caps.iter().skip(1).flatten().map(|m| m.as_str()).collect();
        handler(&args)
    }
}

fn lex(src: &str) -> Result<Vec<(&'static str, &str)>, String> {
    let re = Regex::new(
        r#"(?x) (?P<ws>\s+) | (?P<num>\d+(?:\.\d+)?) | (?P<ident>\p{XID_Start}\p{XID_Continue}*)
           | (?P<str>"[^"]*") | (?P<op>[-+*/=<>!]=?|[(){};,])"#,
    )
    .unwrap();
    let kinds = ["ws", "num", "ident", "str", "op"];
    let mut pos = 0;
    let mut out = vec![];
    while pos < src.len() {
        let caps = re.captures_at(src, pos).filter(|c| c.get(0).unwrap().start() == pos);
        let caps = caps.ok_or_else(|| format!("unexpected {:?} at byte {pos}", src[pos..].chars().next().unwrap()))?;
        let kind = *kinds.iter().find(|k| caps.name(k).is_some()).unwrap();
        let m = caps.get(0).unwrap();
        if kind != "ws" {
            out.push((kind, m.as_str()));
        }
        pos = m.end();
    }
    Ok(out)
}

fn main() {
    let router = Router::new(&[
        ("/", |_| Ok("home".into())),
        (r"/users/(\d+)", |a| a[0].parse::<u8>().map(|id| format!("user #{id}")).map_err(|_| 422)),
        (r"/users/([a-z][\w-]*)", |a| Ok(format!("user named {}", a[0]))),
        (r"/files/(.+)\.(tar\.gz|zip)", |a| Ok(format!("{} archive of {}", a[1], a[0]))),
        (r"/(\d{4})/(\d{2})(?:/(\d{2}))?", |a| Ok(format!("archive {}", a.join("-")))),
    ])
    .unwrap();
    for path in ["/", "/users/42", "/users/999", "/users/jo-ann", "/files/a/b.tar.gz", "/2024/02", "/2024/02/29", "/nope"] {
        match router.dispatch(path) {
            Ok(body) => println!("200 {path:<20} {body}"),
            Err(code) => println!("{code} {path}"),
        }
    }

    let set = RegexSetBuilder::new([r"\bfoo\b", "bar$", r"^\s*#", r"\d{3,}"])
        .case_insensitive(true)
        .build()
        .unwrap();
    println!("{} patterns: {:?}", set.len(), set.patterns());
    for line in ["FOO bar", "# comment 1234", "food", "x99 Bar"] {
        let m = set.matches(line);
        println!("{line:<16} any={} {:?} has#={}", m.matched_any(), m.iter().collect::<Vec<_>>(), m.matched(2));
    }
    println!("empty set: {}", RegexSet::empty().is_match("x"));
    println!("{}", RegexSet::new(["ok", "a{5,2}"]).unwrap_err());

    for src in ["let größe = 3.25 * (x1 + 2);", "print(\"hi there\") != 0", "a = b ? c : d"] {
        match lex(src) {
            Ok(tokens) => println!("{tokens:?}"),
            Err(e) => println!("lex error: {e}"),
        }
    }
}
