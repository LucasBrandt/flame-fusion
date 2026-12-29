// `Some(a) | Some(b)` for what is looked at without an Option.
struct L { s: Vec<u8> }
fn f(b: &[u8], i: usize) -> bool { if let Some(b' ') | Some(b'\n') | None = b.get(i) { return true; } false }
fn g(b: &[u8], i: usize) -> u8 { while let Some(b'a' | b'>') = b.get(i) { return 1; } match b.get(i) { Some(b']') | Some(b'>') => 2, _ => 3 } }
fn h(b: &[u8], mut i: usize) -> usize { loop { if matches!(b.get(i), Some(b' ') | Some(b'>')) { break; } i += 1; if i > 9 { break } } i }
fn k(v: &mut Vec<u8>) -> usize { let mut n = 0; while let Some(b'a') | Some(b'>') = v.pop() { n += 1; } if let Some(1) | Some(2) = v.last() { n += 100 } n }
fn main() { println!("{} {} {} {} {}", f(b"a b", 1), f(b"ab", 0), g(b">", 0), g(b"]", 0), h(b"ab>", 0)); println!("{}", k(&mut vec![1, b'x', b'a', b'>'])); }
