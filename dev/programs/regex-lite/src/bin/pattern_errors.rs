//! Validate user-supplied patterns and show how each one behaves.
use regex_lite::{Error, Regex, RegexBuilder};
use std::str::FromStr;

struct Rule {
    name: &'static str,
    regex: Regex,
}

fn compile_rules(raw: &[(&'static str, &str)]) -> Result<Vec<Rule>, (&'static str, Error)> {
    raw.iter()
        .map(|&(name, p)| Regex::new(p).map(|regex| Rule { name, regex }).map_err(|e| (name, e)))
        .collect()
}

fn main() {
    let bad = [
        "(", ")", "a)", "(?<n", "(?<1>x)", "(?<a>.)(?<a>.)", "[a-z", "[z-a]", "[]", "*", "a**", "a{2", "a{3,1}",
        "a{,5}", r"\", r"\q", r"\p{Greek}", r"\xZZ", r"\x{110000}", "(?z)", "(?i", r"(a)\1", "(?=x)", "x{1001}{1001}", "[[:foo:]]", "[a&&b]",
    ];
    let mut rejected = 0;
    for p in bad {
        match Regex::new(p) {
            Ok(re) => println!("{p:<18} ok, matches empty: {}", re.is_match("")),
            Err(e) => {
                rejected += 1;
                println!("{p:<18} {e}");
            }
        }
    }
    println!("{rejected} of {} rejected", bad.len());

    let small = RegexBuilder::new(r"\w{100}").size_limit(500).build();
    println!("size limit: {}", small.map(|_| "fits".to_string()).unwrap_or_else(|e| e.to_string()));
    let nested = RegexBuilder::new("((((a))))").nest_limit(2).build();
    println!("nest limit: {}", nested.map(|_| "fits".to_string()).unwrap_or_else(|e| e.to_string()));

    let rules = compile_rules(&[
        ("ipv4", r"^(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)(?:\.|$)){4}$"),
        ("hex color", r"^#(?i:[0-9a-f]{3}){1,2}$"),
        ("identifier", r"^[[:alpha:]_][[:word:]]*$"),
        ("quoted", r#"^"(?:[^"\\]|\\.)*"$"#),
        ("float", r"^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$"),
    ])
    .unwrap_or_else(|(name, e)| panic!("rule {name}: {e}"));
    let inputs = ["192.168.0.1", "256.1.1.1", "#FfAa09", "#12345", "_tmp1", "-1.5e-3", ".5", r#""a \" b""#, "10"];
    for input in inputs {
        let names: Vec<_> = rules.iter().filter(|r| r.regex.is_match(input)).map(|r| r.name).collect();
        println!("{input:<12} {names:?}");
    }

    // Greedy and lazy, and anchored searches from an offset.
    for p in ["<.+>", "<.+?>", "<[^>]*>", "(?U)<.+>", "(?s)<.+>"] {
        let re = Regex::from_str(p).unwrap();
        println!("{:<10} {:?}", re.as_str(), re.find("x <b>bold</b>\n<i>").map(|m| m.as_str()));
    }
    let word = Regex::new(r"\b\w+\b").unwrap();
    println!("find_at: {:?}", word.find_at("foo bar baz", 5));
    println!("shortest: {:?}", Regex::new("a+").unwrap().shortest_match("baaa"));
    println!("display={word} debug={word:?}");

    let compiled = compile_rules(&[("ok", "a|b"), ("trailing", "a|(b")]);
    if let Err((name, err)) = &compiled {
        println!("rule {name} is broken: {err} / {err:?}");
    }
    let rules = compiled.map_err(|(_, e)| e).unwrap();
    println!("never printed: {}", rules.len());
}
