// What a method that nobody can call, and a match on something of unknown type, are to rustc.
use std::fmt::Debug;
trait Foo { fn say(&self) -> String; }
trait Broken { type Assoc; fn broken(&self) -> String where Self::Assoc: Foo; fn whole(&self) -> u8 { 7 } }
impl<T: Debug> Broken for T { type Assoc = (); fn broken(&self) -> String where Self::Assoc: Foo { format!("{:?}", self) } }
#[derive(Default, PartialEq, Debug)]
struct S(u8);
impl S { fn method(&self) -> bool { self.0 > 3 } }
fn get<T: Default>() -> T { T::default() }
fn number<T: std::str::FromStr>(s: &str) -> T { s.parse().ok().unwrap() }
fn main() {
    let b: &dyn Broken<Assoc = ()> = &3;
    println!("{}", b.whole());
    match get() {
        x if S::method(&x) => println!("big"),
        S(1) => println!("one"),
        x if x.method() => println!("never"),
        S(n) => println!("{}", n),
    }
    println!("{}", match number("-7") { x if i32::abs(x) > 9 => 1, -7 => 2, x => x.pow(2) });
    println!("{}", match number("300") { 0 => 0, x if x > 200u16 => x.count_ones(), _ => 9 });
    match get() { x if x.method() => println!("m"), S(2) => {} other => println!("{:?}", other) }
}
