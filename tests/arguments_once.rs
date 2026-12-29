#![allow(invalid_atomic_ordering, deprecated, dropping_references)]
// Arguments of library calls are evaluated once each, from left to right, whatever the call becomes.
use std::panic::{catch_unwind, AssertUnwindSafe};
macro_rules! s { ($($e:expr),* $(,)?) => { $( println!("{:?}", $e); )* } }
macro_rules! p { ($($e:expr),* $(,)?) => { $( match catch_unwind(AssertUnwindSafe(|| $e)) { Ok(x) => println!("{} = {:?}", stringify!($e), x), Err(_) => println!("{} panicked", stringify!($e)) } )* } }
use std::collections::*; use std::sync::atomic::{AtomicI32, AtomicUsize, AtomicBool, Ordering::*, fence};
fn t<T>(s: &str, x: T) -> T { println!("eval {s}"); x }
#[derive(Debug, Clone, PartialEq)] struct D(i32);
impl Default for D { fn default() -> D { println!("default!"); D(7) } }
struct N(&'static str); impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0) } }
fn main() {
  let v = vec![1, 2, 3];
  p!(v.starts_with(&t("a", vec![1, 2])), v.ends_with(&t("b", vec![2, 3])));
  p!(Some(D(1)).unwrap_or_default(), None::<D>.unwrap_or_default());
  p!(Ok::<D, i32>(D(1)).unwrap_or_default(), Err::<D, i32>(1).unwrap_or_default());
  s!({ let mut o = Some(D(2)); o.get_or_insert_default().0 += 1; o });
  p!(std::hint::select_unpredictable(t("c", true), t("x", 1), t("y", 2)));
  s!({ let n = std::hint::select_unpredictable(true, N("p"), N("q")); println!("have {}", n.0); });
  let a = BTreeSet::from([1, 2]); let b = BTreeSet::from([1, 2, 3]);
  p!(t("r", &b).is_superset(t("a", &a)));
  let a = HashSet::from([1, 2]); let b = HashSet::from([1, 2, 3]);
  p!(t("r", &b).is_superset(t("a", &a)), t("r", &a).is_subset(t("a", &b)));
  let b = std::thread::Builder::new().stack_size(t("n", 99999)); println!("{:?}", b.spawn(|| 3).unwrap().join().unwrap());
  p!(v.trim_prefix(t("pre", &[1][..])), t("vv", &v).trim_suffix(t("suf", &[2, 3][..])));
  let at = AtomicI32::new(3);
  p!(at.load(t("o",Release)), at.load(t("o",AcqRel)), at.store(1, t("o",Acquire)), at.store(1, t("o",AcqRel)), at.compare_exchange(1, 2, SeqCst, Release), at.compare_exchange(1, 2, SeqCst, AcqRel), at.fetch_update(SeqCst, Release, |x| Some(x)));
  p!(fence(Relaxed), fence(Acquire));
  p!(at.fetch_add(t("one", 1), t("ord", SeqCst)), at.fetch_add(i32::MAX, SeqCst), at.load(SeqCst));
  p!(at.fetch_nand(12, SeqCst), at.fetch_xor(5, SeqCst), at.fetch_max(100, SeqCst), at.fetch_min(-4, SeqCst), at.swap(1, SeqCst));
  p!(at.compare_exchange(1, 9, SeqCst, SeqCst), at.compare_exchange(1, 9, SeqCst, SeqCst));
  let ab = AtomicBool::new(true);
  p!(ab.fetch_nand(true, SeqCst), ab.fetch_not(SeqCst), ab.fetch_xor(true, SeqCst), ab, at, AtomicUsize::default());
  p!(i32::pow(t("base", 2), t("exp", 3)), t("l", 5i32).rem_euclid(t("m", 3)), t("l", 5i32).checked_div(t("m", 3)));
  p!(true.then(|| 1), false.then_some(t("ts", 1)));
  p!(t("k", 1.5f64).total_cmp(t("j", &2.5)));
  s!({ let mut s = String::from("hello"); s.extend_from_within(1..3); s });
  s!({ let mut s = String::from("hello"); s.insert_str(t("i", 1), t("s", "XX")); s });
  p!(Some(1).map_or(t("d", 1), |x| x + 1), Some(1).xor(t("o", None)), Some(3).or(t("or", Some(4))), None::<i32>.and(t("and", Some(4))));
  p!(Some(1).ok_or(t("e", 1)), Some(1).zip(t("z", Some(1))), None::<i32>.zip(t("z", Some(1))), Ok::<i32, i32>(1).unwrap_or(t("uo", 2)), Ok::<i32, i32>(1).and(t("a", Err::<u8, i32>(2))));
  s!({ let mut o = Some(1); *o.get_or_insert(t("goi", 5)) });
  let mut m = HashMap::from([(1, 2)]);
  p!(*m.entry(1).or_insert(t("oi", 3)), *m.entry(5).or_default());
  p!(v.iter().copied().fold(t("init", 0), |a, b| a * 10 + b));
  p!(v.get(t("ix", 1)..t("jx", 2)));
  unsafe { std::hint::assert_unchecked(t("asrt", true)); }
  p!(std::array::repeat::<D, 2>(t("rep", D(1))));
  p!(std::iter::repeat_n(t("rn", 1), t("n", 3)).collect::<Vec<_>>());
  p!(i32::from_str_radix(t("s", "12"), t("r", 3)), char::from_digit(t("s", 3), t("r", 10)));
  p!(std::cmp::max_by(t("a", 1), t("b", 2), |a, b| { println!("cmp {a} {b}"); a.cmp(b) }), std::cmp::min_by_key(1, 2, |a| { println!("key {a}"); *a }));
  more();
  again();
  places();
}
struct S { s: String, n: u8 }
impl S { fn s(&mut self) -> &mut String { println!("s()"); &mut self.s } fn n(&mut self) -> &mut u8 { println!("n()"); &mut self.n } fn b(&mut self) -> u8 { println!("b()"); self.n } }
fn more() {
  let mut x = S { s: "héllo".into(), n: 65 };
  let mut it = b"\x01\x02ab".iter().copied();
  p!(it.next().unwrap().is_ascii_control(), it.next().unwrap().is_ascii_control(), it.next(), x.b().is_ascii_control(), x.b().is_ascii());
  x.s().make_ascii_uppercase(); x.n().make_ascii_lowercase();
  println!("{} {}", x.s, x.n);
  x.s().extend_from_within(0..1);
  let mut cs = "a\u{1}\u{2}b".chars();
  p!(cs.next().unwrap().is_ascii_control(), cs.next().unwrap().is_ascii_control(), cs.next().unwrap().is_ascii_control());
  let mut vs = vec![vec![1u8], vec![2, 3], vec![200]];
  vs.pop().unwrap().make_ascii_uppercase(); println!("{vs:?}");
  p!(vs.pop().unwrap().as_array::<2>().is_some()); println!("{vs:?}");
  let mut fs = vec![1.5f64, 2.5]; p!(fs.pop().unwrap().fract()); println!("{fs:?}");
  let mut b = vec![true, false]; let mut f = || { println!("f"); b.pop().unwrap() }; p!(f().then(|| 1));
  let mut c = vec![std::ops::ControlFlow::<i32, i32>::Break(1), std::ops::ControlFlow::Continue(2)]; 
  p!(c.pop().unwrap().is_break(), c.len());
  let mut q: VecDeque<Vec<i32>> = VecDeque::new(); q.push_back(vec![1]);
  q.back_mut().unwrap().extend_from_within(..); p!(q);
  s!({let mut i = [3i32, 5].into_iter(); (i.next().unwrap() - 4).checked_isqrt()});
  s!({let mut i = [3u8, 5].into_iter(); let r = i.next().unwrap().bit_width(); (r, i.len())});
  p!("x y".split_at_checked(1), { let mut ss = vec![String::from("ab")]; ss.last_mut().unwrap().split_at_mut_checked(1).is_some() });
  s!({let mut i = [3f32, 5.].into_iter(); let r = i.next().unwrap().sin_cos(); (r.0 > 0., i.len())}, {let mut i = [3f64, 5.].into_iter(); let r = i.next().unwrap().sin_cos(); (r.0 > 0., i.len())});
  let mut e = vec!["a\0", "b"]; p!(e.pop().unwrap().repeat({ e.pop(); 2 }), e.len());
}
fn again() {
  println!("{:?}", "a-b-c".splitn(t("n", 2), t("p", "-")).collect::<Vec<_>>());
  println!("{:?}", "a-b-c".rsplitn(t("n", 2), t("p", "-")).collect::<Vec<_>>());
  println!("{}", std::mem::size_of_val(&t("v", 5u16)));
  println!("{}", std::mem::align_of_val(&t("v", 5u16)));
  let mut v = vec![1, 2];
  *v.insert_mut(t("i", 1), t("x", 5)) += 1;
  println!("{v:?}");
  println!("{}", (t("a", 5u8) as i8).rem_euclid(t("b", 3)));

  let v: Vec<i32> = Vec::with_capacity(t("n", 2)); println!("{v:?}");
  let v: String = String::with_capacity(t("n", 2)); println!("{v:?}");
  let v: HashMap<i32, i32> = HashMap::with_capacity(t("n", 2)); println!("{v:?}");
  
  let v: BinaryHeap<i32> = BinaryHeap::with_capacity(t("n", 2)); println!("{v:?}");
  let mut s = L { next: 0, a: vec![1] };
  let v: Vec<i32> = Vec::with_capacity(s.len()); println!("{v:?}");
  println!("{}", s.a().starts_with(&s.a) && s.a.starts_with(s.a()));
  println!("{}", s.next.is_ascii_control());
  println!("{}", <[u8]>::starts_with(s.a(), &t("x", [1])));
  println!("{}", u8::is_ascii_control(&t("x", 1)));
  let n = v.len();
  if std::env::args().count() == 1 { let r = std::panic::catch_unwind(|| { let v: Vec<i32> = Vec::with_capacity(n - 1); println!("no {v:?}"); }); println!("{}", r.is_err()); }
}
struct L { next: u8, a: Vec<u8> }
impl L { fn len(&mut self) -> usize { self.next += 1; self.next as usize } fn a(&self) -> &Vec<u8> { &self.a } }
// A panic in what a macro was given is where that was written.
macro_rules! q { ($e:expr) => { $e } }
macro_rules! w { ($e:expr) => { $e; } }
macro_rules! outer { ($x:expr) => { w!($x.unwrap()); } }
macro_rules! outer1 { ($x:expr) => { w!($x.unwrap()) } }
macro_rules! outer2 { ($x:expr) => { $x.unwrap() } }
fn places() {
  let fs: [fn(); 4] = [
    || { outer!(None::<i32>); },
    || { outer1!(None::<i32>); },
    || { outer2!(None::<i32>); },
    || { q!(None::<i32>.unwrap()); },
  ];
  for f in fs { let _ = catch_unwind(f); }
}
