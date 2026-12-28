use std::panic::catch_unwind; use std::collections::*;
fn t<R: std::fmt::Debug>(n: &str, f: impl FnOnce() -> R + std::panic::UnwindSafe) { match catch_unwind(f) { Ok(r) => println!("{n} ok {r:?}"), Err(e) => println!("{n} panic {:?} {:?}", e.downcast_ref::<String>(), e.downcast_ref::<&str>()) } }
fn cnt(s: u64) -> u32 { let mut n = 0; for _ in s.. { n += 1; if n > 10 { break } } n }
struct S { a: std::ops::RangeFrom<i64>, b: std::ops::RangeInclusive<i8> }
fn main() {
 std::panic::set_hook(Box::new(|_| {}));
 t("a", || cnt(u64::MAX - 3)); t("b", || cnt(u64::MAX - 11)); t("b2", || cnt(5));
 t("c", || (usize::MAX - 2..).map(|x| x % 10).collect::<HashSet<_>>().len());
 t("d", || { let s = i64::MAX - 2; (s..).take(2).collect::<Vec<_>>() });
 t("d3", || { let s = i64::MAX - 2; (s..).take(3).collect::<Vec<_>>() });
 t("e", || (0u64..).nth(usize::MAX)); t("e2", || (0u64..).nth(usize::MAX - 1)); t("e3", || (1i64..).nth(1 << 63)); t("e4", || (0i32..).nth(1 << 31)); t("e5", || (0i32..).nth((1 << 31) - 2));
 t("f", || (0u32..).skip(u32::MAX as usize).next()); t("f1", || (0u32..).step_by(1 << 31).take(3).collect::<Vec<_>>());
 t("g", || { let mut s = S { a: i64::MAX - 1.., b: 126..=127 }; (s.a.next(), s.b.next(), s.b.next(), s.b.next(), format!("{:?}{:?}", s.a, s.b)) });
 t("g2", || { let mut s = S { a: i64::MAX - 1.., b: 126..=127 }; s.a.next(); s.a.next() });
 t("h", || { let mut b = -128i8..=-127; (b.next_back(), b.next_back(), b.next_back(), format!("{:?}", b), b == (-128..=127), b.is_empty()) });
 t("i", || { let mut b = 5u8..=250; (b.nth(300), format!("{:?}", b), b.nth_back(3)) });
 t("j", || { let mut b = 5u8..=250; (b.nth_back(300), format!("{:?}", b), b.nth_back(3)) });
 t("j2", || { let mut b = 5u8..=250; (b.nth_back(100), b.nth(100), format!("{:?}", b), b.nth(43), b.nth(0), b.nth(0)) });
 t("k", || { let mut b = 'x'..='\u{10FFFF}'; (b.nth(0x10FFFF), format!("{:?}", b)) });
 t("k2", || { let mut b = '\u{10FFFE}'..='\u{10FFFF}'; (b.next(), b.next(), b.next(), format!("{:?}", b)) });
 t("k3", || { let mut b = '\0'..='\u{1}'; (b.next_back(), b.next_back(), b.next_back(), format!("{:?}", b)) });
 t("k4", || { let mut b = '\u{D7FE}'..='\u{E001}'; (b.next(), b.next(), b.next(), format!("{:?}", b), b.next_back(), b.next()) });
 t("l", || { let mut b = 0usize..=usize::MAX; (b.size_hint(), b.nth(usize::MAX), format!("{:?}", b), b.next()) });
 t("m", || { let mut b = 1..=3; b.by_ref().for_each(drop); let mut s = HashSet::new(); s.insert(3..=3); (s.contains(&b), b == b.clone(), b.start_bound_dbg()) });
 t("n", || { let v = [1, 2, 3]; let mut b = 0..=2; b.by_ref().for_each(drop); (v[b.clone()].len(), v.get(b.clone()).map(|x| x.len()), "abc"[b.clone()].len(), b.contains(&2), b.clone().count(), b.min()) });
 t("o", || (0..=u64::MAX).count()); t("p", || (0..=u64::MAX).size_hint()); t("q", || (0u128..=u128::MAX).size_hint()); t("r", || (0u128..u128::MAX).size_hint()); t("s", || (i128::MIN..=i128::MAX).nth(5));
 t("u", || (0..=u64::MAX).rev().step_by(1 << 62).collect::<Vec<_>>()); t("v", || (0..u64::MAX).step_by(1 << 62).collect::<Vec<_>>()); t("w", || (0..u64::MAX).step_by(1 << 62).size_hint()); t("x", || (0..=u64::MAX).len2());
 t("y", || { let mut z = 0u8..=255; let a = z.by_ref().step_by(100).collect::<Vec<_>>(); (a, format!("{z:?}")) });
 t("z", || { let mut z = 0u8..=255; let a = z.by_ref().rev().take(2).collect::<Vec<_>>(); (a, format!("{z:?}")) });
 t("A", || { let mut z = 0u8..=3; let a = z.by_ref().map(|x| x * 2).rev().find(|x| *x == 0); (a, format!("{z:?}")) });
 t("B", || { let mut z = 0u8..=3; let a = z.by_ref().map(|x| if x < 2 { Ok(x) } else { Err(x) }).collect::<Result<Vec<_>, _>>(); (a, format!("{z:?}")) });
 t("C", || { let mut z = 0u8..=3; let a = z.by_ref().map(Some).collect::<Option<Vec<_>>>(); (a, format!("{z:?}")) });
 t("D", || { let mut z = 0u8..=3; let a = z.by_ref().map(Some).sum::<Option<u8>>(); (a, format!("{z:?}")) });
 t("E", || { let mut z = 0u8..=3; let a = z.by_ref().eq(0..=3); (a, format!("{z:?}")) });
 t("F", || { let mut z = 0u8..=3; let a = z.by_ref().is_sorted(); (a, format!("{z:?}")) });
 t("G", || { let mut z = 0u8..=3; let a = z.by_ref().take_while(|x| *x < 9).count(); (a, format!("{z:?}")) });
 t("H", || { let mut z = 0u8..=3; let a = z.by_ref().skip_while(|x| *x < 2).collect::<Vec<_>>(); (a, format!("{z:?}")) });
 t("I", || { let mut z = 0u8..=3; let a = z.by_ref().scan(0, |a, x| { *a += x; Some(*a) }).collect::<Vec<_>>(); (a, format!("{z:?}")) });
 t("J", || { let mut z = 0u8..=3; let a = z.by_ref().map_while(|x| (x < 3).then_some(x)).max(); (a, format!("{z:?}")) });
 t("K", || { let mut z = 0u8..=3; let a = z.by_ref().flat_map(|x| 0..x).collect::<Vec<_>>(); (a, format!("{z:?}")) });
 t("L", || { let mut z = 0u8..=3; let a = z.by_ref().flat_map(|x| 0..x).fold(0, |a, x| a + x); (a, format!("{z:?}")) });
 t("M", || { let mut z = 0u8..=3; let a = z.by_ref().peekable().peek().copied(); (a, format!("{z:?}")) });
 t("N", || { let mut z = 0u8..=3; let a = z.by_ref().enumerate().last(); (a, format!("{z:?}")) });
 t("O", || { let mut z = 0u8..=3; let a = z.by_ref().partition::<Vec<_>, _>(|x| x % 2 == 0); (a, format!("{z:?}")) });
 t("P", || { let mut z = 0u8..=3; let a = z.by_ref().min_by_key(|x| 9 - x); (a, format!("{z:?}")) });
 t("Q", || { let mut z = 0u8..=3; let a = z.by_ref().reduce(|a, b| a.max(b)); (a, format!("{z:?}")) });
 t("R", || { let mut z = 0u8..=0; let a = z.by_ref().reduce(|a, b| a.max(b)); (a, format!("{z:?}")) });
 t("S", || { let mut z = 0u8..=3; let a = z.by_ref().cmp(0..=2); (a, format!("{z:?}")) });
 t("T", || { let mut z = 0u8..=3; let mut v = vec![9]; v.extend(z.by_ref()); (v, format!("{z:?}")) });
 t("U", || { let mut z = 0u8..=3; let a = z.by_ref().try_fold(0u8, |a, x| a.checked_add(x * 100)); (a, format!("{z:?}")) });
 t("V", || { let mut z = 0u8..=3; let a = z.by_ref().try_for_each(|x| if x == 3 { Err(x) } else { Ok(()) }); (a, format!("{z:?}")) });
 t("W", || { let mut z = 0u8..=3; let a: String = z.by_ref().map(|x| x.to_string()).collect(); (a, format!("{z:?}")) });
 t("X", || { let mut z = 0u8..=3; let a: BTreeSet<_> = z.by_ref().collect(); (a, format!("{z:?}")) });
 t("Y", || { let mut z = 0u8..=3; let a: LinkedList<_> = z.by_ref().collect(); (a, format!("{z:?}")) });
 t("Z", || { let mut z = 0u8..=3; let a: [u8; 3] = std::array::from_fn(|_| z.next().unwrap()); (a, format!("{z:?}")) });
}
trait D { fn start_bound_dbg(&self) -> String; fn len2(&self) -> usize; }
impl<T: std::fmt::Debug> D for std::ops::RangeInclusive<T> { fn start_bound_dbg(&self) -> String { use std::ops::RangeBounds; format!("{:?} {:?} {:?}", self.start_bound(), self.end_bound(), self) } fn len2(&self) -> usize { 7 } }
