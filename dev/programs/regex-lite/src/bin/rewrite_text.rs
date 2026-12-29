//! Search-and-replace jobs: templates, closures, splitting and case tricks.
use regex_lite::{Captures, NoExpand, Regex, RegexBuilder};
use std::borrow::Cow;

fn snake_case(name: &str) -> String {
    let re = Regex::new(r"([a-z0-9])([A-Z])|([A-Z])([A-Z][a-z])").unwrap();
    re.replace_all(name, |c: &Captures| match (c.get(1), c.get(3)) {
        (Some(a), _) => format!("{}_{}", a.as_str(), &c[2]),
        (_, Some(a)) => format!("{}_{}", a.as_str(), &c[4]),
        _ => unreachable!(),
    })
    .to_lowercase()
}

fn render(template: &str, vars: &[(&str, &str)]) -> Result<String, String> {
    let re = Regex::new(r"\{\{\s*(\w+)(?:\s*\|\s*(upper|lower))?\s*\}\}").unwrap();
    let mut missing = Vec::new();
    let out = re.replace_all(template, |c: &Captures<'_>| {
        let Some((_, value)) = vars.iter().find(|(k, _)| *k == &c[1]) else {
            missing.push(c[1].to_string());
            return String::new();
        };
        match c.get(2).map(|m| m.as_str()) {
            Some("upper") => value.to_uppercase(),
            Some("lower") => value.to_lowercase(),
            _ => value.to_string(),
        }
    });
    let out = out.into_owned();
    if missing.is_empty() { Ok(out) } else { Err(format!("undefined variables: {}", missing.join(", "))) }
}

fn main() {
    let date = Regex::new(r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})").unwrap();
    let text = "Released 2021-03-04, patched 2022-11-30 and 2023-01-01.";
    println!("{}", date.replace_all(text, "$d/$m/$y"));
    println!("{}", date.replace(text, "${d}th of month ${m}"));
    println!("{}", date.replacen(text, 2, "[$0]"));
    println!("{}", date.replace_all(text, "$y_$m"));
    println!("{}", date.replace_all(text, "$$1 $1"));
    println!("{}", date.replace_all(text, NoExpand("$y")));

    for s in ["no dates", "2020-01-01"] {
        match date.replace_all(s, "X") {
            Cow::Borrowed(b) => println!("unchanged: {b}"),
            Cow::Owned(o) => println!("rewritten: {o}"),
        }
    }

    for name in ["getHTTPResponseCode", "parseXml2Json", "already_snake", "ID"] {
        println!("{name} -> {}", snake_case(name));
    }

    let vars = [("name", "Ada"), ("lang", "Rust")];
    println!("{:?}", render("Hi {{name|upper}}, welcome to {{ lang }}{{lang | lower}}!", &vars));
    println!("{:?}", render("{{greeting}} {{name}} {{planet}}", &vars));

    let sep = Regex::new(r"\s*[,;]\s*").unwrap();
    println!("{:?}", sep.split("a , b;c;;  d,").collect::<Vec<_>>());
    println!("{:?}", sep.splitn("a , b;c;;  d", 3).collect::<Vec<_>>());

    let swap = RegexBuilder::new(r"^(\w+)\s+(\w+)$").multi_line(true).build().unwrap();
    println!("{}", swap.replace_all("hello world\nfoo   bar\none two three", "$2 $1"));

    let ci = RegexBuilder::new("straße|error").case_insensitive(true).build().unwrap();
    for m in ci.find_iter("ERROR: Error on the straße, STRAßE") {
        println!("{:>2}..{:<2} {}", m.start(), m.end(), m.as_str());
    }

    let mut expanded = String::from("=> ");
    date.captures(text).unwrap().expand("year=$y month=${m}!", &mut expanded);
    println!("{expanded}");
    println!("{}", regex_lite::escape("1+1=2? (yes) [a-z]{2} ^$ \\ | . *"));
}
