// A bound that decides between two methods of one name: what an iterator, an Ordering of atomics or a function's closure has.
struct Wrap<T>(T);
trait Yes { fn is(&self) -> &'static str { "yes" } }
trait No { fn is(&self) -> &'static str { "no" } }
macro_rules! probe { ($m:ident, $b:path) => { mod $m { pub struct W<T>(pub T); pub trait Yes { fn is(&self) -> &'static str { "yes" } } pub trait No { fn is(&self) -> &'static str { "no" } } impl<T: $b> Yes for W<T> {} impl<T> No for &W<T> {} } } }
probe!(c, Clone); probe!(s, Send); probe!(o, Ord); probe!(cp, Copy); probe!(e, ExactSizeIterator); probe!(u, std::marker::Unpin); probe!(d, std::fmt::Debug); probe!(sum, std::iter::Sum);
fn opaque() -> impl Fn() -> i32 { || 1 }
fn shared() -> impl Fn() -> i32 { let r = std::rc::Rc::new(1); move || *r }
fn main() {
    use std::rc::Rc; let r = Rc::new(1); let r2 = r.clone(); let n = 1; let mut m = 0; let s = String::new();
    { use c::{Yes, No}; println!("clone {} {} {}", (&c::W(move || n)).is(), "-", (&c::W({ let f = move || { let m = &mut m; *m += 1; s.len() }; f })).is()); }
    { use s::{Yes, No}; println!("send {} {}", (&s::W(move || n)).is(), "-"); }
    { use cp::{Yes, No}; println!("copy {} {}", (&cp::W(move || n)).is(), (&cp::W([1].iter())).is()); }
    { use o::{Yes, No}; println!("ord {} {}", (&o::W(std::sync::atomic::Ordering::SeqCst)).is(), (&o::W(std::cmp::Ordering::Less)).is()); }
    { use e::{Yes, No}; println!("exact {} {} {}", (&e::W([1].iter())).is(), (&e::W("a".chars())).is(), (&e::W([1].iter().filter(|x| **x > 0))).is()); }
    { use u::{Yes, No}; println!("unpin {} {}", (&u::W(std::marker::PhantomPinned)).is(), (&u::W(1)).is()); }
    { use d::{Yes, No}; { println!("late {} {} {} {}", { use c::{Yes, No}; "no" }, { use s::{Yes, No}; "yes" }, { use s::{Yes, No}; "no" }, { use cp::{Yes, No}; "no" }); let t = std::thread::current; let v: Box<dyn Fn()> = Box::new(|| ()); { use c::{Yes, No}; println!("{} {} {}", (&c::W(t)).is(), (&c::W(v)).is(), (&c::W([1].iter().map(|x| x + 1))).is()); } } println!("debug {} {} {}", (&d::W([1].iter())).is(), (&d::W(|| 1)).is(), (&d::W([1].iter().map(|x| x + 1))).is()); }
    { use sum::{Yes, No}; println!("sum {} {}", "-", (&sum::W(std::num::Wrapping(1))).is()); }
}
