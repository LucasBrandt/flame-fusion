// Text: every pattern method on awkward strings, String editing, and what chars know about themselves.
use std::borrow::Cow;
use std::collections::HashSet;

fn pats(s: &str) {
    println!("== {s:?}");
    println!("{:?} {:?} {:?}", s.split(',').collect::<Vec<_>>(), s.split("").collect::<Vec<_>>(), s.split(", ").collect::<Vec<_>>());
    println!("{:?} {:?}", s.split(char::is_whitespace).collect::<Vec<_>>(), s.split(&[',', ' '][..]).collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", s.rsplit(',').collect::<Vec<_>>(), s.splitn(2, ',').collect::<Vec<_>>(), s.rsplitn(2, ',').collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", s.splitn(0, ',').collect::<Vec<_>>(), s.splitn(1, ',').collect::<Vec<_>>(), s.rsplitn(3, "a").collect::<Vec<_>>());
    println!("{:?} {:?}", s.split_terminator(',').collect::<Vec<_>>(), s.rsplit_terminator(',').collect::<Vec<_>>());
    println!("{:?} {:?}", s.split_inclusive(',').collect::<Vec<_>>(), s.split_inclusive(|c: char| c == 'a' || c == '\n').collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", s.split_whitespace().collect::<Vec<_>>(), s.split_ascii_whitespace().rev().collect::<Vec<_>>(), s.lines().collect::<Vec<_>>());
    println!("{:?} {:?} {:?} {:?}", s.split_once(','), s.rsplit_once(','), s.split_once("a,"), s.rsplit_once(char::is_alphabetic));
    println!("{:?} {:?}", s.matches("aa").collect::<Vec<_>>(), s.rmatches(|c: char| c.is_uppercase()).collect::<Vec<_>>());
    println!("{:?} {:?}", s.match_indices("aa").collect::<Vec<_>>(), s.rmatch_indices("aa").collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", s.match_indices("").collect::<Vec<_>>(), s.rmatch_indices("").collect::<Vec<_>>(), s.match_indices('é').collect::<Vec<_>>());
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", s.find('a'), s.rfind('a'), s.find("aa"), s.rfind("aa"), s.find(""), s.rfind(""));
    println!("{:?} {:?} {:?} {:?}", s.find(['x', 'é']), s.find(&['x', 'é']), s.find(|c: char| !c.is_ascii()), s.find(&String::from("a")));
    println!("{:?} {:?} {:?} {:?}", s.trim(), s.trim_start(), s.trim_end(), s.trim_matches(['a', ' ', ',']));
    println!("{:?} {:?} {:?}", s.trim_start_matches("aa"), s.trim_end_matches('a'), s.trim_matches(char::is_alphanumeric));
    println!("{:?} {:?} {:?} {:?}", s.strip_prefix("a"), s.strip_suffix('a'), s.strip_prefix(char::is_numeric), s.strip_suffix(""));
    println!("{:?} {:?} {:?} {:?}", s.replace('a', "[&\\0]"), s.replace("aa", ""), s.replacen("a", "\\1", 2), s.replace("", "-"));
    println!("{} {} {} {}", s.starts_with('a'), s.ends_with("a"), s.starts_with(""), s.ends_with(|c: char| c.is_whitespace()));
    println!("{} {} {}", s.contains("a,"), s.contains(['z', 'A']), s.contains(&"aa".to_string()));
    println!("{:?} {:?}", s.to_uppercase(), s.to_lowercase());
    println!("{:?} {:?} {}", s.to_ascii_uppercase(), s.to_ascii_lowercase(), s.is_ascii());
    println!("{:?}", s.char_indices().rev().map(|(i, c)| format!("{i}{c}")).collect::<Vec<_>>().join("|"));
    println!("{:?} {:?} {:?}", s.chars().rev().collect::<String>(), s.bytes().rev().take(3).collect::<Vec<_>>(), s.chars().last());
    println!("{} {} {}", s.escape_debug(), s.escape_default(), s.escape_unicode().count());
    println!("{:?}", (0..=s.len() + 1).map(|i| (s.is_char_boundary(i), s.get(i..), s.get(..i).map(|x| x.len()), s.floor_char_boundary(i), s.ceil_char_boundary(i.min(s.len())))).collect::<Vec<_>>());
    println!("{:?} {:?}", s.split_at_checked(2), s.split_at_checked(100));
    let mut t = s.to_string();
    t.retain(|c| c != 'a');
    t.make_ascii_uppercase();
    println!("{t:?} {:?} {:?}", t.pop(), t.len());
    println!("{:?} {:?}", s.repeat(2), s.cmp("aa"));
}

fn owned() {
    let mut s = String::from("héllo wörld");
    s.insert(3, '¡');
    s.insert_str(0, "<<");
    println!("{s} {:?} {:?} {}", s.remove(3), s.pop(), s.len());
    s.truncate(5);
    println!("{s:?}");
    s.push_str("abcdef");
    println!("{:?} {s}", s.drain(2..3).collect::<String>());
    s.replace_range(1..2, "ZZZ");
    s.replace_range(..1, "");
    s.replace_range(s.len().., "end");
    println!("{s} {:?}", s.split_off(5));
    s.extend(['x', 'y']);
    s.extend(vec!["1", "2"]);
    s.extend([String::from("3")]);
    s.extend(&['q', 'r']);
    s += "+";
    s = s + "a" + &String::from("b");
    s.extend_from_within(..2);
    println!("{s} {:?}", s.char_indices().nth(3));
    let c: String = vec!["a", "b"].into_iter().collect();
    let d = String::from_iter(['x', 'y']);
    let e: Box<str> = "boxed".into();
    let f: String = e.clone().into();
    let g = String::from('c') + &Cow::from("cow") + &e;
    println!("{c}{d}{e}{f}{g} {}", ["a", "b"].concat() + &["c", "d"].join("--"));
    println!("{:?} {:?}", "a-b_c".split(|c| c == '-' || c == '_').collect::<Vec<&str>>(), "Mary had".split(' ').map(str::to_owned).collect::<Vec<String>>());
    let mut it = "a,b,c,d".split(',');
    println!("{:?} {:?} {:?} {:?}", it.next(), it.next_back(), it.remainder_check(), it.collect::<Vec<_>>());
    let chars = "añb".chars();
    println!("{:?} {:?}", chars.as_str(), chars.clone().map(|c| c.len_utf8()).collect::<Vec<_>>());
    let mut ci = "añb".char_indices();
    ci.next();
    println!("{} {:?} {:?}", ci.as_str(), ci.offset(), ci.next());
    println!("{:?}", "one two  three".split(' ').filter(|s| !s.is_empty()).map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>());
    println!("{:?} {:?}", "ß".to_uppercase(), "ΑΣ ΑΣΑ Σ aΣ".to_lowercase());
    println!("{} {} {}", "a" < "b", "Z" < "a", "abc" < "abcd");
    println!("{:?} {:?}", "x=1;y=2".split(';').map(|kv| kv.split_once('=').unwrap()).collect::<Vec<_>>(), "tic-tac".chars().collect::<HashSet<_>>().len());
    println!("{:?}", "  lead".trim_start().as_bytes().iter().map(|b| b.to_string()).collect::<Vec<_>>().concat());
    println!("{:?} {:?}", String::from_utf8_lossy(b"ok"), "a\u{0}b\u{7f}".escape_debug().to_string());
    println!("{:?} {:?} {:?}", "+5".parse::<i32>(), " 5".parse::<i32>().is_err(), "5".parse::<String>());
    println!("{:?}", "line1\r\nline2\n\nline4\r".lines().collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", "abc".strip_circumfix_check(), "héé".bytes().len(), "x".eq_ignore_ascii_case("X"));
    println!("{:?}", 1);
    println!("{:?} {:?}", "Grüße".encode_utf16().collect::<Vec<_>>(), "a b".split(' ').rev().collect::<Vec<_>>());
    let v: Vec<char> = "hello".chars().collect();
    println!("{} {}", v.iter().collect::<String>(), v.iter().rev().collect::<String>());
    let words = vec!["apple", "Bob", "cat"];
    let mut sorted = words.clone();
    sorted.sort_by_key(|s| s.to_lowercase());
    println!("{sorted:?} {:?}", words.iter().max_by_key(|w| w.len()));
}

trait Checks { fn remainder_check(&self) -> i32 { 1 } fn strip_circumfix_check(&self) -> i32 { 2 } }
impl<T: ?Sized> Checks for T {}

fn chars() {
    for c in ['a', 'Z', '5', ' ', 'é', 'ß', '٣', '½', '\n', '\u{3000}', 'ǅ', '中', '\u{301}', '\u{0}', '😀', 'Ⅷ', '²', 'ı', 'İ', 'ŉ', 'ﬁ'] {
        println!("{:?} {} {} {} {} {} {} {} {:?} {:?} {:?} {:?} {}", c, c.is_alphabetic(), c.is_numeric(), c.is_alphanumeric(), c.is_whitespace(),
            c.is_uppercase(), c.is_lowercase(), c.is_control(), c.to_digit(10), c.to_digit(16), c.to_uppercase().collect::<String>(), c.to_lowercase().to_string(), c.len_utf8());
        println!("{} {} {} {:?} {}", c.is_ascii_punctuation(), c.is_ascii_graphic(), c.is_ascii_hexdigit(), c.to_ascii_uppercase(), c.escape_default());
        println!("{} {} {}", c.escape_unicode(), c.escape_debug(), c as u32);
    }
    println!("{:?} {:?} {:?}", ('a'..='e').collect::<String>(), ('a'..'e').rev().step_by(2).collect::<Vec<_>>(), char::from_digit(7, 10));
    println!("{:?} {:?}", ('\u{D7FE}'..='\u{E001}').map(|c| c as u32).collect::<Vec<_>>(), 'a'.max('b'));
    println!("{:?}", ('a'..='z').nth(25).unwrap().is_ascii_lowercase());
}

fn main() {
    for s in ["", "a,b, c", "aaaa", " aa,Aé a\n", ",", "a\tbb \u{a0}x\r\ny\n", "日本語a,"] {
        pats(s);
    }
    owned();
    chars();
}
