// Searching text for chars, lists of chars, closures and strings, from either end.
#[derive(Clone, Debug, Default, PartialEq)]
struct Tok {
    text: String,
    line: usize,
    tags: Vec<u8>,
}

fn main() {
    let s = "ababa, ñandú; ababa";
    println!("{:?}", s.match_indices("aba").collect::<Vec<_>>());
    println!("{:?}", s.rmatch_indices("aba").collect::<Vec<_>>());
    println!("{:?}", s.match_indices(['a', 'ú']).collect::<Vec<_>>());
    println!("{:?}", s.match_indices(|c: char| !c.is_ascii()).rev().collect::<Vec<_>>());
    println!("{:?}", s.matches("ba").count());
    println!("{:?}", s.matches(&['ñ', ';'][..]).collect::<Vec<_>>());
    println!("{:?}", s.rmatches(char::is_whitespace).collect::<Vec<_>>());
    println!("{:?} {:?}", "".matches("x").next(), "xx".matches("").count());
    println!("{} {} {}", s.contains('ñ'), s.contains(['x', 'y']), s.contains(|c: char| c == ';'));
    println!("{} {} {}", s.starts_with('a'), s.starts_with(['b', 'c']), s.ends_with(|c: char| c == 'a'));
    println!("{:?} {:?}", s.find(|c: char| !c.is_alphanumeric()), s.rfind(|c: char| c == 'ú' || c == 'd'));
    // Long enough that a search does not look at all of it at once.
    let long = "é".repeat(500) + "|" + &"é".repeat(700) + "|" + &"x".repeat(90);
    println!("{:?} {:?}", long.find(|c: char| c == '|'), long.rfind(|c: char| c == '|'));
    println!("{:?}", long.split(|c: char| c == '|').map(|p| p.chars().count()).collect::<Vec<_>>());
    println!("{:?}", long.rsplitn(2, |c: char| c == '|').map(|p| p.len()).collect::<Vec<_>>());
    println!("{:?} {:?}", s.chars().next(), "".chars().next());

    // A struct update over a default, and matches on two things at once.
    let base = Tok { text: "x".to_string(), ..Tok::default() };
    let t = Tok { line: 3, ..Default::default() };
    println!("{:?} {:?} {}", base, t, base == t);
    let parts = [(Some(1), "a"), (None, "a"), (Some(7), "b")];
    for (n, w) in parts {
        let said = match (n, w) {
            (Some(1), _) => "one".to_string(),
            (Some(k), "b") => format!("{} b", k),
            (None, w) if w == "a" => "none a".to_string(),
            _ => "?".to_string(),
        };
        println!("{}", said);
    }
    let whole = match (t.line, "z") {
        (0, _) => (0, "zero"),
        other => other,
    };
    println!("{:?}", whole);
    // Asking a list instead of an iterator.
    let list = vec![3, 1, 2];
    println!("{} {} {:?}", list.iter().any(|x| *x > 2), list[1..].iter().all(|x| *x > 2), list.iter().map(|x| x * 2).collect::<Vec<i32>>());
    println!("{:?}", list.iter().filter(|x| **x != 1).collect::<Vec<_>>());
}
