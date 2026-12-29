#[derive(Debug, PartialEq)]
struct S(u8);
#[derive(Debug, PartialEq)]
enum E { U(u8), V }
struct F;
impl F { fn f(x: u8) -> u8 { x } fn m(&self) -> u8 { 3 } }
trait T { fn t(&self) -> u8 { 1 } fn s() -> u8; }
impl T for F { fn s() -> u8 { 2 } }
impl T for u8 { fn s() -> u8 { 4 } }
fn free(x: u8) -> S { S(x) }
fn a() -> fn(u8) -> S { S }
fn b() -> fn(u8) -> E { E::U }
fn c() -> fn(u8) -> u8 { F::f }
fn d() -> fn(&F) -> u8 { <F as T>::t }
fn e<X: T>() -> fn() -> u8 { X::s }
fn main() {
    println!("{}", a() as *const () == S as *const ());
    println!("{}", b() as *const () == E::U as *const ());
    println!("{}", c() as *const () == F::f as *const ());
    println!("{}", c() as usize == F::f as usize);
    println!("{}", d() as *const () == F::t as *const ());
    println!("{}", d() == <F as T>::t as fn(&F) -> u8);
    println!("{} {}", e::<F>() == e::<F>(), e::<F>() == e::<u8>());
    println!("{} {}", F::m as *const () == F::m as *const (), F::m as *const () == <F as T>::t as *const ());
    println!("{} {}", free as *const () == free as *const (), a()(3) == free(3));
    let i: fn(u8) -> Option<u8> = Some; println!("{:?} {}", i(3), i == Some as fn(u8) -> Option<u8>);
    let g: [fn(u8) -> u8; 2] = [F::f, |x| x + 1]; println!("{} {:?}", g[0] == F::f as fn(u8) -> u8, E::V);
}
