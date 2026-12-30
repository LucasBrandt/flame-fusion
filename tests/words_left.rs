// What is left to come of `split_ascii_whitespace`, of what is escaped and of the matches of a pattern, by size_hint and by a clone.
fn main() { for s in ["", " ", "a", " a", "a ", "a b", " a  b ", "a b c ", "\n\ta\r\x0cb é", "aaAb\u{301},"] {
  let mut it = s.split_ascii_whitespace(); print!("{:?}", it.size_hint()); while let Some(x) = it.next() { print!(" {x:?}{:?}", it.size_hint()); } println!(" {:?}", it.size_hint());
  let mut it = s.split_ascii_whitespace(); while let Some(x) = it.next_back() { print!(" {x:?}{:?}", it.size_hint()); } println!(" {:?}", it.size_hint());
  let mut it = s.split_ascii_whitespace(); loop { let (a, h, b) = (it.next(), it.size_hint(), it.next_back()); print!(" {a:?}{h:?}{b:?}{:?}", it.size_hint()); if a.is_none() || b.is_none() { break; } } println!();
  println!("{:?} {:?} {:?} {:?}", s.split_ascii_whitespace().rev().collect::<Vec<_>>(), s.split_ascii_whitespace().nth(1), s.split_ascii_whitespace().clone().last(), s.split_ascii_whitespace().map(str::len).sum::<usize>());
} escaped::all(); rest(); }
mod escaped {
pub fn all() { for s in ["", "a", "\n", "a\n", "\nb\u{301}é", "'ab\"\0", "\u{301}x"] {
  let mut it = s.escape_debug(); print!("{:?}", it.size_hint()); while let Some(x) = it.next() { print!(" {x}{:?}", it.size_hint()); } println!();
  let mut it = s.escape_default(); print!("{:?}", it.size_hint()); while let Some(x) = it.next() { print!(" {x}{:?}", it.size_hint()); } println!();
  let mut it = s.escape_unicode(); it.next(); it.nth(2); print!("{:?}", it.size_hint()); println!(" {} {} {}", s.escape_debug(), s.escape_default().to_string(), it);
  let mut it = s.as_bytes().escape_ascii(); print!("{:?}", it.size_hint()); while let Some(x) = it.next_back() { print!(" {x}{:?}", it.size_hint()); it.next(); print!("{:?}", it.size_hint()); } println!(" {} {:?}", s.as_bytes().escape_ascii(), b"\x01q".escape_ascii().rev().collect::<Vec<_>>());
  println!("{:?} {:?}", s.chars().map(|c| c.escape_debug().size_hint()).collect::<Vec<_>>(), s.escape_debug().collect::<String>());
} println!("{:?} {}", 'é'.escape_unicode().len(), b'\n'.escape_ascii()); }
}
fn again<'a, I: Iterator<Item = (usize, &'a str)> + Clone>(mut it: I) { it.next(); let c = it.clone(); println!("{} {:?}", c.count(), it.collect::<Vec<_>>()); }
fn rest() {
  again("abab,b".match_indices('b')); again("abab,b".rmatch_indices(char::is_alphabetic)); again("aaaa".match_indices("aa")); println!("{:?}", "a1b22".rmatches(|c: char| c.is_numeric()).clone().collect::<Vec<_>>());
  std::panic::set_hook(Box::new(|_| {})); let q = std::collections::VecDeque::from([1, 2]);
  for (a, b) in [(1, 2), (4, 6), (1, 3), (2, 1), (5, 4), (0, 0)] { println!("{:?} {:?} {:?}", std::panic::catch_unwind(|| q.range(a..b).count()).map_err(|e| *e.downcast::<String>().unwrap()), std::panic::catch_unwind(|| q.clone().range_mut(a..b).count()).map_err(|e| *e.downcast::<String>().unwrap()), std::panic::catch_unwind(|| [1, 2][a..b].len()).map_err(|e| *e.downcast::<String>().unwrap())); }
}
