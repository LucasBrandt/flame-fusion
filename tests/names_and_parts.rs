use std::fmt;
#[derive(Debug, Clone, PartialEq)] struct Ref<T>(T);
#[derive(Debug)] struct RefMut<T> { a: T }
#[derive(Debug)] struct MutexGuard<T>(T, i32);
#[derive(Debug)] struct PeekMut<T>(T);
#[derive(Debug)] struct Weak<T>(T);
#[derive(Debug)] struct Pin<T>(T);
#[derive(Debug)] struct Box2<T>(T);
#[derive(Debug, Default)] struct Fuse<T>(T);
#[derive(Debug)] enum Entry { A(i32), B }
#[derive(Debug)] struct Iter<'a>(&'a str);
mod sync { #[derive(Debug)] pub struct Arc<T>(pub T); #[derive(Debug)] pub struct Mutex(pub i32); #[derive(Debug)] pub struct Rc<T>(pub T, pub T); }
mod iter { #[derive(Debug)] pub struct Map<T>(pub T); #[derive(Debug)] pub struct Take { pub n: i32 } }
mod my { #[derive(Debug)] pub enum Error { Bad(i32) } pub type Result<T> = std::result::Result<T, Error>; pub fn f(x: i32) -> Result<i32> { if x > 0 { Ok(x) } else { Err(Error::Bad(x)) } } }
trait Iterator { fn next(&self) -> i32 { 7 } } impl Iterator for i32 {}
trait Error { fn code(&self) -> i32 { 3 } } impl Error for u8 {}
fn dynb(e: Box<dyn Error>) -> i32 { e.code() }
fn it(e: &dyn Iterator) -> i32 { e.next() }
fn cap<'a>(v: &'a [i32]) -> impl std::iter::Iterator<Item = &'a i32> + use<'a> { v.iter().filter(|x| **x > 1) }
thread_local! { #[cfg(windows)] static TL: i32 = 1; #[cfg(not(windows))] static TL: i32 = 2; #[cfg(windows)] static TM: std::cell::Cell<i32> = const { std::cell::Cell::new(1) }; }
fn f(i: i32) -> i32 { println!("f{i}"); i }
struct P { x: i32, y: (i32, i32) }
fn cc<const N: usize, const B: bool, const C: char>() -> String { format!("{N} {B} {C}") }
fn main() {
    println!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", Ref(1), RefMut { a: 2 }, MutexGuard("x", 1), PeekMut(1), Weak(2), Pin(3), Fuse::<i32>::default(), Iter("q"));
    let r: Ref<Ref<i32>> = Ref(Ref(3)); println!("{:?} {:?}", r.0.0, r.clone() == r); let m: MutexGuard<i32> = MutexGuard(1, 2); println!("{} {}", m.0, m.1);
    println!("{:?} {:?} {:?} {:?} {:?}", sync::Arc(1), sync::Mutex(3), sync::Rc(1, 2), iter::Map("a"), iter::Take { n: 1 }); let a: sync::Rc<i32> = sync::Rc(5, 6); println!("{}", a.1); let e = [Entry::A(1), Entry::B]; println!("{e:?}");
    println!("{:?} {:?}", my::f(1), my::f(0)); println!("{} {} {}", it(&5), dynb(Box::new(1u8)), Iterator::next(&3)); println!("{:?}", cap(&[1, 2, 3]).collect::<Vec<_>>()); TL.with(|t| println!("{t}"));
    let mut v = [0, 0, 0]; let mut i = 0; (i, v[i]) = (1, 9); println!("{i} {v:?}"); (v[i], i) = (4, 2); println!("{i} {v:?}"); (v[f(0) as usize], v[f(1) as usize]) = (f(10), f(11)); println!("{v:?}"); [v[0], v[1]] = [v[1], v[0]]; println!("{v:?}");
    let mut p = P { x: 1, y: (2, 3) }; (p.x, p.y.0) = (p.y.0, p.x); println!("{} {:?}", p.x, p.y); let (mut a, mut b); (a, b) = (1, 2); (a, b) = (b, a); println!("{a} {b}"); (a, _) = (5, String::from("x")); (.., b) = (1, 2, 3); println!("{a} {b}"); P { x: a, y: (b, _) } = p; println!("{a} {b}"); let mut s = String::from("s"); let mut t = vec![1]; (s, t) = (s + "z", { t.push(2); t }); println!("{s} {t:?}"); (a, (b, i)) = (1, (2, 3)); println!("{a}{b}{i}");
    let r#type = 5; println!("{type} {} {type:>4}", r#type); println!("{type}", type = 9); println!("{r}", r = 1); let w = 6; println!("[{:w$}] [{:>1$}] [{:.*}] [{3:.*}] [{:>w$.2}] [{:#>8}] [{:0>3}] [{: ^5}] [{:+.1e}]", 1, 5, 2, 1.23456, 1, 3.14159, "ab", 7, 'c', 1234.5);
    println!("{} {}", cc::<3, true, 'x'>(), cc::<{ 1 + 2 }, { 1 > 2 }, '\''>()); println!("{}", concat!("a", 1, 2u8, -3, 1.50, 1e3, 'c', true, 0x1F, 1_000, -1.0, stringify!(a b), "\n").len()); println!("{}", concat!("a", 1, 2u8, -3, 1.50, 1e3, 'c', true, 0x1F, 1_000, -1.0, 2., 1.5f32));
    let c = || -> i32 { 5 }(); println!("{c}"); println!("{}", -1i32.pow(2)); println!("{}", -2i32 as u8 as char as u32); println!("{}", 1 + 2 * 3 % 4 - 5 << 1 & 7 | 8 ^ 3); println!("{}", !0u8 >> 4 == 15 && 1 < 2 || false); println!("{:?}", (1..2 + 3).len()); println!("{}", 2 as f64 / 3 as f64); println!("{}", if true { 1 } else { 2 } + 1);
    let x = 5; match x { 1 | 2 => println!("a"), n @ (3 | 5) if n > 4 => println!("b{n}"), _ => {} } match (x, -1) { (i32::MIN..=0, _) => println!("neg"), (1.., ..0) => println!("pos"), _ => {} } match "ab" { "a" | "ab" => println!("s"), _ => {} } match [1, 2, 3, 4] { [a, .., b] => println!("{a}{b}") } match &[1, 2, 3][..] { [a, rest @ ..] => println!("{a}{rest:?}"), [] => {} } match 'c' { 'a'..='f' => println!("hex"), _ => {} } match 5u8 { ..5 => println!("lt"), 5.. => println!("ge") }
    match x { 1 => 1, _ => 2 }; { 3 }; if x == 5 { println!("semi") } -1; let y = { let z = 1; z } + 1; println!("{y}"); let z = 'a: loop { loop { break 'a 5; } }; println!("{z}"); let q = 'b: { if x == 5 { break 'b 1; } 2 }; println!("{q}");
    let Some(k) = Some(3) else { panic!() }; println!("{k}"); while let Some(1) = Some(2) {} let t = (1, (2, 3.5)); println!("{} {}", t.1.0, t.1 .1); println!("{}", { fn g() -> i32 { 3 } g }()); println!("{:?}", [[0u8; 2]; 3]); println!("{:?}", [1, 2,]); let u = (1,); println!("{u:?}"); println!("{:?}", ((1)));
    let o = |a: i32, b: i32| a - b; println!("{}", o(5, 3)); let f2 = |(a, b): (i32, i32), [c, d]: [i32; 2]| a * b + c * d; println!("{}", f2((1, 2), [3, 4])); let g = |&x: &i32| x; println!("{}", g(&3)); println!("{}", (|| 1)() + (|x| x)(2)); println!("{:?}", (|| ..=5)()); let rr = &&5; println!("{}", **rr); println!("{}", 5 & 3 & !1); println!("{}", x.pow(2) as f32 * 1.5);
}
