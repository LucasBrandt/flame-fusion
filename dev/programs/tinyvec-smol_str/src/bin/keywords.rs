//! Small strings and lists, and a table made at compile time.
use phf::{phf_map, phf_set};
use smol_str::{format_smolstr, SmolStr, SmolStrBuilder, StrExt};
use std::collections::HashMap;
use tinyvec::{array_vec, tiny_vec, ArrayVec, TinyVec};
use unicase::UniCase;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Keyword {
    If,
    Else,
    While,
}
static KEYWORDS: phf::Map<&'static str, Keyword> = phf_map! {
    "if" => Keyword::If,
    "else" => Keyword::Else,
    "while" => Keyword::While,
};
static STOP: phf::Set<char> = phf_set! { '.', '!', '?' };

fn split(text: &str) -> TinyVec<[SmolStr; 4]> {
    text.split(' ').map(SmolStr::new).collect()
}

fn main() {
    let words = split("if x else y while z");
    println!("{words:?} {}", words.is_heap());
    println!("{:?}", words.iter().map(|w| KEYWORDS.get(w.as_str()).copied()).collect::<Vec<_>>());
    println!("{} {:?}", KEYWORDS.len(), KEYWORDS.get_entry("if"));
    println!("{}", "Hi! Who? me.".chars().filter(|c| STOP.contains(c)).count());
    let mut sorted: Vec<_> = KEYWORDS.keys().collect();
    sorted.sort();
    println!("{sorted:?}");

    let mut small: TinyVec<[i32; 3]> = tiny_vec![1, 2];
    small.push(3);
    print!("{} ", small.is_inline());
    small.extend([4, 5]);
    println!("{} {small:?} {:?}", small.is_inline(), small.drain(1..3).collect::<Vec<_>>());
    let mut fixed: ArrayVec<[u8; 4]> = array_vec!([u8; 4] => 9, 8);
    println!("{:?} {:?} {:?}", fixed.try_push(7), fixed.try_push(6), fixed.try_push(5));
    fixed.swap_remove(0);
    println!("{fixed:?} {}", fixed.capacity());

    let s = SmolStr::new_static("hello");
    let long = SmolStr::new("a string that does not fit in place");
    println!("{} {} {}", s.is_heap_allocated(), long.is_heap_allocated(), s == "hello");
    println!("{} {}", format_smolstr!("{s}-{}", 7), "MiXed".to_lowercase_smolstr());
    let mut b = SmolStrBuilder::new();
    for c in ['x', 'y'] {
        b.push(c);
    }
    b.push_str("z");
    println!("{:?}", b.finish());
    let mut headers = HashMap::new();
    headers.insert(UniCase::new("Content-Type"), "text/html");
    println!("{:?} {}", headers.get(&UniCase::new("content-TYPE")), UniCase::new("Maße") == UniCase::new("MASSE"));
}
