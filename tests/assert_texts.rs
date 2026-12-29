macro_rules! chk { ($c:expr) => { assert!($c) }; ($a:expr, $b:expr) => { assert!($a == $b) }; }
macro_rules! neg { ($c:expr) => { assert!(!$c) }; }
macro_rules! twice { ($c:expr) => { assert!($c * 2 == $c + 1 && !($c).is_positive()) }; }
macro_rules! meth { ($c:expr) => { assert!($c.is_empty()) }; }
macro_rules! ty { ($t:ty, $p:pat, $i:ident, $l:literal) => { assert!(<$t>::MAX == $l && matches!($i, $p)) }; }
macro_rules! cast { ($c:expr) => { assert!($c as u8 > 5 && $c < 3) }; }
macro_rules! own { ($($t:tt)*) => { assert!($($t)*) }; }
fn t(f: impl FnOnce() + std::panic::UnwindSafe) { let _ = std::panic::catch_unwind(f); }
#[derive(Debug, Clone, Copy, PartialEq)] struct Pt { x: i32, y: i32 }
struct G<T>(T); impl<T: Default + PartialEq> G<T> { const N: usize = 3; fn ok(&self) -> bool { self.0 == T::default() } }
fn main() {
  let a: i32 = 1; let p = Pt { x: 1, y: 2 }; let v: Vec<i32> = vec![1, 2, 3]; let w = v.clone();
  t(|| chk!(a == 2)); t(|| chk!(a + 1, 3 * 4)); t(|| neg!(a == 1)); t(|| neg!(a > 0 && true)); t(|| neg!(true)); t(|| twice!(a + 1i32)); t(|| twice!(a)); t(|| meth!("a".trim())); t(|| meth!([1, 2])); t(|| ty!(u8, 1 | 2, a, 3)); t(|| cast!(a + 2)); t(|| cast!(-a)); t(|| own!(a==3)); t(|| own!(a==3,"x{}",1));
  t(move || assert!(v.iter().any(|&x| x == 9), "no nine in {:?}", v)); t(move || assert!(p == Pt { x: 1, y: 3, })); t(move || assert!(matches!(p, Pt { x: 2, .. }))); t(|| assert!(G::<i32>(1).ok())); t(|| assert!(G::<Vec<Vec<i32>>>::N == 4)); t(|| assert!(std::mem::size_of::<(u8, u16)>() == 3));
  t(move || assert!(
      w.len() == 3
          && w.contains(&7),
  )); t(|| assert!("abc"
      .chars()
      .rev()
      .collect::<String>()
      .is_empty())); t(|| assert!((|| false)())); t(|| assert!(async { 1 }.into_future_is())); t(|| assert!(f(a, &p, |x: i32| -> bool { x > 5 }))); t(|| assert!(a << 1 >> 2 != 0)); t(|| assert!((1..3).len() == 5)); t(|| assert!([1, 2, 3][1..].is_empty())); t(|| assert!((p.x..p.y) == (0..0))); t(|| assert!('l: { break 'l false })); t(|| assert!(if let Some(x) = Some(1) { x > 2 } else { true })); t(|| assert!(!matches!(a, 1..=3 if a > 0)));  t(|| assert!(Some(1).is_none_or(|x| { let y = x; y > 1 }))); t(|| assert!(a % 2 == 0, "")); t(|| assert!(&mut 1 == &mut 2)); t(|| assert!(!!!true)); t(|| assert!(- - a == 0)); t(|| assert!(*&&a == &2)); t(|| assert!((a, ) == (2, ))); t(|| assert!(b"a" == b"b")); t(|| assert!(r"x" == r#"y"#)); t(|| assert!(1_000 == 1u32)); t(|| assert!(Vec::<i32>::with_capacity(3).capacity() < 1)); t(|| assert!(<Vec<i32> as IntoIterator>::into_iter(vec![]).next().is_some())); t(|| assert!((a as f64).max(2.0) as i64 as u8 == 3)); t(|| assert!(a == if a > 0 { 2 } else { 3 }));
}
trait Q { fn into_future_is(self) -> bool; } impl<T> Q for T { fn into_future_is(self) -> bool { false } }
fn f(_: i32, _: &Pt, g: fn(i32) -> bool) -> bool { g(1) }
