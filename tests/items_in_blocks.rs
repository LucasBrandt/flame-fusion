// What a block declares comes before the variables around it; items of the same name in many functions.
mod p2 {
fn outer() -> i32 { 1 }
pub fn main() {
    let outer = || 5;
    println!("{}", outer());
    { fn outer() -> i32 { 2 } println!("{}", outer()); }
    let n = 3; { const N: i32 = 4; println!("{} {}", n, N); }
    #[allow(non_upper_case_globals)] { const n: i32 = 9; println!("{}", n); }
    println!("{0} {0} {1}", { println!("side"); 1 }, 2);
    let w = 7; println!("{0:1$} {w:>w$}", 5, 4);
}
}

mod p8 {
fn outer() -> i32 { 1 }
#[allow(non_upper_case_globals)]
pub fn main() {
    let outer = || 5; println!("{}", outer());
    { fn outer() -> i32 { 2 } println!("{}", outer()); let outer = || 6; println!("{}", outer()); }
    println!("{}", outer()); let n = 3;
    { println!("{}", n); const n: i32 = 9; println!("{}", n); }
    let max = 4; { use std::cmp::max; println!("{} {}", max(1, 2), n); } println!("{}", max);
    let f = |x: i32| { fn f(x: i32) -> i32 { x * 2 } f(x) }; println!("{}", f(4)); fn late(x: i32) -> i32 { x } let late = late(3); println!("{}", late); let id = 5; println!("{}", { static id: i32 = 7; id + 1 }); println!("{}", id);
}
}

mod n2 {
// hygiene of statics in fns, same names in different fns/closures/impls; nested fn/struct/const/impl per fn; generics fn-local items
fn a() -> (i32, &'static str) { const N: i32 = 1; #[derive(Debug)] struct S; impl S { fn n(&self) -> &'static str { "a::S" } } fn h() -> i32 { N } (h(), S.n()) } fn b() -> (i32, &'static str) { const N: i32 = 2; struct S; impl S { fn n(&self) -> &'static str { "b::S" } } fn h() -> i32 { N * 10 } (h(), S.n()) } struct S; impl S { fn n(&self) -> &'static str { "S" } fn m(&self) -> i32 { const N: i32 = 7; fn h() -> i32 { N } h() } fn k(&self) -> i32 { const N: i32 = 8; fn h() -> i32 { N } h() } } const N: i32 = 0; fn h() -> i32 { -1 }
fn gen<T: Default + std::fmt::Debug>() -> String { trait L { fn l() -> String; } impl L for i32 { fn l() -> String { "i".into() } } #[derive(Debug, Default)] struct W<U>(U); static mut C: i32 = 0; unsafe { C += 1; format!("{:?}{}{}", W::<T>::default(), C, <i32 as L>::l()) } } fn enums() -> String { enum E { A, B } use E::*; let v = [A, B]; v.iter().map(|e| match e { A => 'a', B => 'b' }).collect() } fn enums2() -> String { #[derive(Clone, Copy)] enum E { B = 5, A } use E::*; format!("{}{}", A as i32, B as i32) } fn shadow_types() -> usize { type Vec = std::collections::VecDeque<u8>; let mut v = Vec::new(); v.push_front(1); v.len() } fn inner_use() -> i32 { use std::cmp::max as min; min(1, 2) } fn block_items(x: i32) -> i32 { if x > 0 { fn f() -> i32 { 1 } f() } else { fn f() -> i32 { 2 } f() } } fn mods() -> i32 { mod inner { pub fn f() -> i32 { super::h() } } 1 } fn clos() -> i32 { let f = |x: i32| { fn g(x: i32) -> i32 { x * 3 } const K: i32 = 2; g(x) + K }; f(2) } fn later() -> i32 { return g() + Z; fn g() -> i32 { 4 } const Z: i32 = 6; } fn rec(n: i32) -> i32 { fn rec(n: i32) -> i32 { if n > 2 { 100 } else { rec(n + 1) } } rec(n) + n }
fn with_const<const N: usize>() -> usize { struct Q<const N: usize>; impl<const N: usize> Q<N> { fn n(&self) -> usize { N } } Q::<{ 5 }>.n() + N } impl PartialEq<i32> for S { fn eq(&self, _: &i32) -> bool { true } } mod lib { pub struct S(pub i32); impl S { pub const N: i32 = 50; pub fn n(&self) -> i32 { self.0 + Self::N + N } } const N: i32 = 500; } union U { a: u32, b: f32 }
pub fn main() { println!("{:?} {:?} {} {} {} {} {}", a(), b(), S.n(), S.m(), S.k(), N, h()); println!("{} {} {} {}", gen::<i32>(), gen::<String>(), gen::<i32>(), enums()); println!("{} {} {} {} {} {} {} {} {}", enums2(), shadow_types(), inner_use(), block_items(1), block_items(0), mods(), clos(), later(), rec(1)); println!("{} {} {}", with_const::<3>(), S == 4, lib::S(1).n()); let u = U { b: 1.0 }; println!("{:x}", unsafe { u.a }); }
}

mod a { pub trait Go { fn go(&self) -> i32 { 1 } } impl<T> Go for T {} }
mod b { pub trait Go { fn go(&self) -> i32 { 2 } } impl<T> Go for T {} }
fn two_traits() -> i32 {
    let x = { use a::Go; "s".go() };
    let y = { use b::Go; let f = || "s".go(); f() };
    x * 10 + y
}

fn main() {
    println!("{}", two_traits());
    p2::main();
    p8::main();
    n2::main();
}
