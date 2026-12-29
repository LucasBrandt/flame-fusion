//! grep-like tool core: compile a pattern with flags, report errors, highlight.
use regex::{Error, Regex, RegexBuilder};
use std::fmt::Write as _;

#[derive(Default, Clone, Copy)]
struct Flags {
    ignore_case: bool,
    multi_line: bool,
    dot_all: bool,
    swap_greed: bool,
    extended: bool,
    ascii: bool,
}

fn compile(pattern: &str, f: Flags) -> Result<Regex, Error> {
    RegexBuilder::new(pattern)
        .case_insensitive(f.ignore_case)
        .multi_line(f.multi_line)
        .dot_matches_new_line(f.dot_all)
        .swap_greed(f.swap_greed)
        .ignore_whitespace(f.extended)
        .unicode(!f.ascii)
        .size_limit(1 << 20)
        .build()
}

fn highlight(re: &Regex, hay: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for m in re.find_iter(hay) {
        write!(out, "{}«{}»", &hay[last..m.start()], m.as_str()).unwrap();
        last = m.end();
    }
    out + &hay[last..]
}

fn main() -> Result<(), Error> {
    let none = Flags::default();
    let text = "The cat.\nthe Cat sat; CATALOG\nnaïve café 12½";
    let cases = [
        ("cat", none),
        ("cat", Flags { ignore_case: true, ..none }),
        ("^the", Flags { ignore_case: true, multi_line: true, ..none }),
        (r"\w+$", Flags { multi_line: true, ..none }),
        (r"cat.+Cat", Flags { dot_all: true, ..none }),
        ("a.*t", Flags { swap_greed: true, ..none }),
        (r" c a t  # with spaces ", Flags { extended: true, ..none }),
        (r"[\w&&[^aeiou\d]]{2,}", none),
        (r"\p{Lu}\p{Ll}+", none),
        (r"[^\x00-\x7F]", none),
        (r"\b", none),
    ];
    for (pattern, flags) in cases {
        let re = compile(pattern, flags)?;
        println!("/{pattern}/ {} matches", re.find_iter(text).count());
        println!("{}", highlight(&re, text));
    }

    println!("---- errors");
    let bad = [
        "foo(bar", "foo)", "[a-", "[b-a]", "x{5,2}", "*a", r"\8", r"(?P<x>a)(?P<x>b)", r"\p{Klingon}", "(?<=a)b", "(?q)",
        r"\x{D800}", "a\n  (b\nc", "[[:wat:]]", "(?i",
    ];
    for p in bad {
        match Regex::new(p) {
            Err(Error::Syntax(msg)) => println!("{msg}\n"),
            Err(Error::CompiledTooBig(n)) => println!("too big: {n}"),
            Err(other) => println!("other: {other}"),
            Ok(re) => println!("fine: {re}"),
        }
    }
    println!("ascii negation: {}", compile(r"\W", Flags { ascii: true, ..none }).unwrap_err());
    match compile(r"\w{500}{40}", none) {
        Err(e @ Error::CompiledTooBig(_)) => println!("{e} / {e:?}"),
        other => println!("unexpected {other:?}"),
    }

    let mut offsets = compile(r"(\d+)(\D)?", none)?.capture_locations();
    let re = compile(r"(\d+)(\D)?", none)?;
    let whole = re.captures_read(&mut offsets, "abc123");
    println!("{whole:?} {:?} {:?} len={}", offsets.get(1), offsets.get(2), offsets.len());

    let re = compile("(unclosed|group", none)?;
    println!("never reached: {re}");
    Ok(())
}
