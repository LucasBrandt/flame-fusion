//! Tokenising and compressing text with peeking and coalescing adaptors.
use itertools::{Itertools, PeekingNext, Position};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i64),
    Ident(String),
    Symbol(char),
}

fn tokenize(src: &str) -> Vec<Token> {
    let mut chars = src.chars().peekable();
    let mut out = Vec::new();
    loop {
        chars.peeking_take_while(|c| c.is_whitespace()).for_each(drop);
        let digits: String = chars.peeking_take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            out.push(Token::Number(digits.parse().unwrap()));
            continue;
        }
        let word: String = chars.peeking_take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if !word.is_empty() {
            out.push(Token::Ident(word));
            continue;
        }
        match chars.next() {
            Some(c) => out.push(Token::Symbol(c)),
            None => return out,
        }
    }
}

fn run_length(s: &str) -> String {
    s.chars()
        .dedup_with_count()
        .map(|(n, c)| if n == 1 { c.to_string() } else { format!("{n}{c}") })
        .collect()
}

/// Collapse sorted numbers into "1-3,7,9-10".
fn ranges(nums: &[u32]) -> String {
    nums.iter()
        .map(|&n| (n, n))
        .coalesce(|a, b| if a.1 + 1 == b.0 { Ok((a.0, b.1)) } else { Err((a, b)) })
        .format_with(",", |(lo, hi), f| {
            if lo == hi { f(&lo) } else { f(&format_args!("{lo}-{hi}")) }
        })
        .to_string()
}

fn main() {
    for src in ["let x_1 = 42;", "a+b * (c - 10)", "  ", "9lives"] {
        println!("{src:?}");
        for t in tokenize(src) {
            println!("    {t:?}");
        }
    }
    println!("rle: {} | {} | {:?}", run_length("aaabccdddd"), run_length("abc"), run_length(""));
    println!("ranges: {}", ranges(&[1, 2, 3, 7, 9, 10, 20]));

    let words = "the quick the lazy dog the end quick".split(' ').collect_vec();
    println!("unique:     {}", words.iter().unique().join(" "));
    println!("unique_by:  {}", words.iter().unique_by(|w| w.len()).join(" "));
    println!("duplicates: {}", words.iter().duplicates().join(" "));
    println!("all_unique: {} all_equal: {}", words.iter().all_unique(), [7, 7, 7].iter().all_equal());
    println!("contains:   {}", words.iter().contains(&"lazy"));

    let sentence: String = Itertools::intersperse(words.iter().copied().take(4), "·").collect();
    println!("{sentence}");
    let list: String = words.iter().take(3).with_position()
        .map(|(Position { is_first, is_last }, w)| match (is_first, is_last) {
            (true, _) => format!("[{w}"),
            (_, true) => format!(", and {w}]"),
            _ => format!(", {w}"),
        })
        .collect();
    println!("{list}");

    let hex = [0xdeu8, 0xad, 0xbe, 0xef, 0x01];
    println!("{:02x} | {:#04X} | {:?}", hex.iter().format(":"), hex.iter().format(" "), hex.iter().format("/"));
    for chunk in &hex.iter().chunks(2) {
        print!("<{:02X}>", chunk.format(""));
    }
    println!();

    let (evens, odds) = (1..=9).tee();
    println!("{:?} {:?}", evens.step_by(2).collect_vec(), odds.skip(1).step_by(2).collect_vec());

    let mut it = [1, 2, 3, 10, 4].iter().peekable();
    while let Some(x) = it.peeking_next(|x| **x < 5) {
        print!("{x} ");
    }
    println!("then {:?}", it.next());
    let mut mp = "abcdef".chars().multipeek();
    println!("{:?} {:?} {:?} next={:?}", mp.peek().copied(), mp.peek().copied(), mp.peek().copied(), mp.next());
}
