use std::any::{type_name, Any, TypeId};
use std::fmt::{self, Debug, Display};

type Hook = fn(fn(i32) -> i32) -> i32;
fn apply(f: fn(i32) -> i32) -> i32 { f(20) }
fn inc(x: i32) -> i32 { x + 1 }
fn id_of<T: 'static>(_: &T) -> TypeId { TypeId::of::<T>() }
fn pick<A: 'static, R: 'static>(_: fn(A) -> R) -> TypeId { TypeId::of::<fn(A) -> R>() }

struct Holder<T>(T);
impl Display for Holder<fn(fn())> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("takes a pointer") }
}
impl Display for Holder<fn(&dyn Fn())> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("takes an object") }
}
impl Display for Holder<fn(Box<dyn Fn()>)> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("takes a box") }
}
impl Display for Holder<fn()> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("is a pointer") }
}
impl Display for Holder<Box<dyn Fn()>> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("is a box") }
}
fn a(f: fn()) { f() }
fn b(f: &dyn Fn()) { f() }
fn c(f: Box<dyn Fn()>) { f() }

trait Named { fn name(&self) -> String; }
impl Named for Holder<fn(fn(u8) -> u8) -> u8> { fn name(&self) -> String { format!("pointer {}", (self.0)(|x| x + 1)) } }
impl Named for Holder<fn(&dyn Fn(u8) -> u8) -> u8> { fn name(&self) -> String { let k = 5; format!("object {}", (self.0)(&move |x| x + k)) } }


fn main() {
    let h: Hook = apply;
    println!("{} {}", id_of(&h) == TypeId::of::<Hook>(), id_of(&h) == TypeId::of::<fn(fn(i32) -> i32) -> i32>());
    println!("{} {}", pick(apply as Hook) == TypeId::of::<Hook>(), id_of(&h) == TypeId::of::<fn(fn(i32) -> i64) -> i32>());
    let any: Box<dyn Any> = Box::new(h);
    println!("{} {}", any.is::<Hook>(), any.is::<fn(i32) -> i32>());
    println!("{}", any.downcast_ref::<fn(fn(i32) -> i32) -> i32>().map(|f| f(inc)).unwrap_or(-1));
    let many: Vec<Box<dyn Any>> = vec![Box::new(a as fn(fn())), Box::new(c as fn(Box<dyn Fn()>)), Box::new(inc as fn(i32) -> i32)];
    println!("{:?}", many.iter().map(|m| (m.is::<fn(fn())>(), m.is::<fn(Box<dyn Fn()>)>(), m.is::<fn(i32) -> i32>())).collect::<Vec<_>>());
    println!("{}", type_name::<Hook>());
    fn p(f: fn(u8) -> u8) -> u8 { f(1) }
    fn q(f: &dyn Fn(u8) -> u8) -> u8 { f(1) }
    println!("{} {}", Holder(p as fn(fn(u8) -> u8) -> u8).name(), Holder(q as fn(&dyn Fn(u8) -> u8) -> u8).name());
}
