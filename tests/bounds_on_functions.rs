// Bounds that mention parameters inside of function types and projections.
use std::cell::Cell;
use std::fmt::Debug;
trait Convert<F> { fn convert(&self, f: F) -> String; }
struct Num(i32);
struct Text(&'static str);
impl Convert<fn(i32) -> i32> for Num { fn convert(&self, f: fn(i32) -> i32) -> String { format!("num {}", f(self.0)) } }
impl Convert<fn(&'static str) -> usize> for Text { fn convert(&self, f: fn(&'static str) -> usize) -> String { format!("text {}", f(self.0)) } }
impl Convert<fn(u8) -> u8> for Num { fn convert(&self, f: fn(u8) -> u8) -> String { format!("small {}", f(self.0 as u8)) } }
fn by<A, B, C: Convert<fn(A) -> B>>(c: C, f: fn(A) -> B) -> String { c.convert(f) }
fn items<I: Iterator, C: Convert<fn(I::Item) -> usize>>(_: I, c: C, f: fn(I::Item) -> usize) -> String { c.convert(f) }
trait Step { type Out; fn step(&self) -> fn(Self::Out) -> Self::Out; fn start(&self) -> Self::Out; fn me(&self) -> Option<Self::Out>; }
struct Double;
struct Shout;
impl Step for Double { type Out = i32; fn step(&self) -> fn(i32) -> i32 { |x| x * 2 } fn start(&self) -> i32 { 4 } fn me(&self) -> Option<i32> { Some(9) } }
impl Step for Shout { type Out = String; fn step(&self) -> fn(String) -> String { |s| s + "!" } fn start(&self) -> String { "a".into() } fn me(&self) -> Option<String> { None } }
fn twice<S: Step>(s: &S) -> S::Out where S::Out: Clone + Debug { let f = s.step(); println!("{:?}", s.me()); f(f(s.start())) }
struct Pair<S: Step> { f: fn(S::Out) -> S::Out, x: S::Out }
impl<S: Step> Pair<S> { fn of(s: &S) -> Self { Pair { f: s.step(), x: s.start() } } fn run(self) -> S::Out { (self.f)(self.x) } }
type Count = Cell<i32>;
#[derive(Clone, Debug)]
struct Tally { n: Count }
fn bump(t: &Tally) -> i32 { t.n.set(t.n.get() + 1); t.n.get() }
struct Atomics { n: i32 }
struct AtomicThing(Cell<i32>);
impl AtomicThing { fn add(&self) -> i32 { self.0.set(self.0.get() + 1); self.0.get() } }
impl Debug for AtomicThing { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "thing {}", self.0.get()) } }
fn main() {
    println!("{} {} {}", by(Num(3), |x: i32| x + 1), by(Text("four"), |s| s.len()), by(Num(3), |x: i32| x * 2));
    println!("{}", items(["a"].into_iter(), Text("xyz"), |s| s.len() * 2));
    println!("{} {}", twice(&Double), twice(&Shout));
    println!("{} {}", Pair::of(&Double).run(), Pair::of(&Shout).run());
    let g: fn(_) -> _ = |x: i64| x + 1;
    let h: Vec<fn(_, _) -> bool> = vec![|a: i32, b: i32| a < b, |a, b| a == b];
    println!("{} {:?}", g(1), h.iter().map(|f| f(1, 1)).collect::<Vec<_>>());
    let t = Tally { n: Cell::new(0) };
    println!("{:?} {} {:?}", t, bump(&t), t);
    println!("{} {:?} {}", bump(&t), t.clone(), bump(&t));
    let list = vec![Tally { n: Cell::new(1) }, Tally { n: Cell::new(2) }];
    println!("{:?} {} {:?}", list, bump(&list[0]), list);
    let a = AtomicThing(Cell::new(0));
    println!("{:?} {} {:?} {}", a, a.add(), a, Atomics { n: 3 }.n);
}
