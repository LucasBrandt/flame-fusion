// Names that are not ASCII: what may be in one, and how rustc spells it (NFC), so that `é` is one name however it was typed.
// The tables are in unicode.txt, which dev/unicode writes.
use std::collections::HashMap;

use crate::places::FIRST_MARK;

const TABLES: &str = include_str!("unicode.txt");

// Can this go on a name? Letters and digits can, and marks such as the one that takes the vowel out of a Hindi consonant.
pub fn goes_on(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c > '\u{7f}' && in_ranges(TABLES.lines().next().unwrap_or(""), c as u32)
}

// The same in the Ruby that was written, where whatever is not ASCII is in a name or a text, or is a mark of `places::MARK`'s kind.
pub fn in_name(c: char) -> bool {
    c > '\u{7f}' && c < FIRST_MARK || c.is_ascii_alphanumeric() || c == '_'
}

fn in_ranges(list: &str, c: u32) -> bool {
    list.split(' ').any(|r| range(r).is_some_and(|(a, b)| a <= c && c <= b))
}

fn hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 16).ok()
}

fn range(s: &str) -> Option<(u32, u32)> {
    match s.split_once('-') {
        Some((a, b)) => Some((hex(a)?, hex(b)?)),
        None => hex(s).map(|a| (a, a)),
    }
}

// Nothing in these can be spelled in another way: Latin with accents, Chinese, Korean and Japanese as they are typed.
fn is_plain(c: char) -> bool {
    matches!(c, '\0'..='\u{2ff}' | '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fe}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}')
}

// Korean syllables are put together by counting: of 19 beginnings, 21 vowels and 27 ends.
const HANGUL: u32 = 0xac00;

fn take_apart(c: u32, apart: &HashMap<u32, Vec<u32>>, out: &mut Vec<u32>) {
    if (HANGUL..HANGUL + 19 * 21 * 28).contains(&c) {
        let n = c - HANGUL;
        out.push(0x1100 + n / (21 * 28));
        out.push(0x1161 + n % (21 * 28) / 28);
        if n % 28 > 0 {
            out.push(0x11a7 + n % 28);
        }
        return;
    }
    match apart.get(&c) {
        Some(parts) => out.extend(parts),
        None => out.push(c),
    }
}

fn put_together(a: u32, b: u32, pairs: &HashMap<(u32, u32), u32>) -> Option<u32> {
    if (0x1100..0x1113).contains(&a) && (0x1161..0x1176).contains(&b) {
        return Some(HANGUL + ((a - 0x1100) * 21 + b - 0x1161) * 28);
    }
    if (HANGUL..HANGUL + 19 * 21 * 28).contains(&a) && (a - HANGUL) % 28 == 0 && (0x11a8..0x11c3).contains(&b) {
        return Some(a + b - 0x11a7);
    }
    pairs.get(&(a, b)).copied()
}

pub fn normalized(name: &str) -> String {
    if name.chars().all(is_plain) {
        return name.to_string();
    }
    let lines: Vec<&str> = TABLES.lines().collect();
    let mut pairs: HashMap<(u32, u32), u32> = HashMap::new();
    for entry in lines[2].split(' ') {
        if let Some((from, to)) = entry.split_once('=') {
            if let (Some((a, b)), Some(c)) = (from.split_once('+'), hex(to)) {
                pairs.insert((hex(a).unwrap_or(0), hex(b).unwrap_or(0)), c);
            }
        }
    }
    let mut apart: HashMap<u32, Vec<u32>> = HashMap::new();
    for entry in lines[3].split(' ') {
        if let Some((c, to)) = entry.split_once('=') {
            apart.insert(hex(c).unwrap_or(0), to.split('+').filter_map(hex).collect());
        }
    }
    let class = |c: u32| -> u32 {
        let found = lines[1].split(' ').filter_map(|e| e.split_once(':')).find(|(r, _)| range(r).is_some_and(|(a, b)| a <= c && c <= b));
        found.and_then(|(_, n)| hex(n)).unwrap_or(0)
    };
    let mut parts: Vec<u32> = Vec::new();
    for c in name.chars() {
        take_apart(c as u32, &apart, &mut parts);
    }
    let mut parts: Vec<(u32, u32)> = parts.into_iter().map(|c| (c, class(c))).collect();
    // Marks on the same letter stand in the order of their classes.
    let mut from = 0;
    while from < parts.len() {
        let mut to = from;
        while to < parts.len() && parts[to].1 > 0 {
            to += 1;
        }
        parts[from..to].sort_by_key(|p| p.1);
        from = to + 1;
    }
    let mut out: Vec<(u32, u32)> = Vec::new();
    let mut letter: Option<usize> = None;
    for (c, class) in parts {
        if let Some(at) = letter {
            // Not past a mark of the same class, nor past a letter.
            let last = out[out.len() - 1].1;
            let free = out.len() - 1 == at || last > 0 && last < class;
            if let (true, Some(one)) = (free, put_together(out[at].0, c, &pairs)) {
                out[at].0 = one;
                continue;
            }
        }
        if class == 0 {
            letter = Some(out.len());
        }
        out.push((c, class));
    }
    out.into_iter().filter_map(|(c, _)| char::from_u32(c)).collect()
}
