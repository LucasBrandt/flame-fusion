#![allow(dead_code, unused)]
use std::any::{type_name, type_name_of_val};
use std::fmt::Debug;
fn n<T>(_: T) -> &'static str { type_name::<T>() }
fn plain() {} fn gen<T>(_: T) {} fn gen2<T, const N: usize>(_: [T; N]) {} fn life<'a>(x: &'a u8) -> &'a u8 { x } fn early<'a: 'a, T>(x: &'a T) {}
struct Foo; struct G<T>(T); struct Lt<'a>(&'a u8);
impl Foo { fn new() -> Foo { Foo } fn m(&self) {} fn g<T>(&self, _: T) {} fn clo(&self) -> impl Fn() { || {} } }
impl<T> G<T> { fn new(t: T) -> G<T> { G(t) } fn g<U>(&self, _: U) {} fn clo(&self) -> impl Fn() + '_ { move || {} } fn st() -> &'static str { n(|| 1) } }
impl G<u8> { fn special(&self) -> &'static str { n(|| 1) } }
impl<'a> Lt<'a> { fn m(&self) -> &'static str { n(|x: &u8| 1) } }
trait Tr { fn t(&self) {} fn dflt(&self) -> &'static str { n(|| 2) } fn stat() {} fn gt<T>(&self, _: T) -> &'static str { n(|| 2) } }
impl Tr for Foo { fn t(&self) {} fn stat() {} }
impl<T> Tr for G<T> { fn dflt(&self) -> &'static str { n(|| 3) } }
impl Tr for u8 {}
impl Tr for [Foo] { fn dflt(&self) -> &'static str { n(|| 3) } }
impl<T: Debug> Tr for Vec<T> { fn dflt(&self) -> &'static str { n(|| 3) } }
impl Debug for Foo { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(n(|| ())) } }
mod inner { pub fn f() -> &'static str { super::n(|| ()) } pub mod deep { pub fn g<T>(_: T) -> &'static str { super::super::n(|| ()) } } pub struct X; }
impl inner::X { fn far(&self) -> &'static str { n(|| ()) } }
mod other { impl super::inner::X { pub fn away(&self) -> &'static str { super::n(|| ()) } } impl super::Tr for super::inner::X { fn dflt(&self) -> &'static str { super::n(|| ()) } } }
enum E { A(u8), B { x: u8 } } struct Tup(u8);
const C: fn() -> &'static str = || n(|| ());
static S: fn() -> &'static str = || n(|| ());
async fn af(x: u8) -> u8 { x }
async fn ag<T>(x: T) -> T { x }
impl Foo { async fn am(&self) {} }
fn ret_impl() -> impl Debug { struct Hidden; 5u8 }
fn nest() -> &'static str { fn inside() -> &'static str { n(|| ()) } struct L; impl L { fn m(&self) -> &'static str { n(|| ()) } } println!("{}", L.m()); println!("{}", n(L::m)); inside() }
macro_rules! mk { () => { || n(|| ()) } }
fn main() {
    println!("{}", n(plain)); println!("{}", n(gen::<u8>)); println!("{}", n(gen::<&'static str>)); println!("{}", n(gen2::<u8, 3>)); println!("{}", n(life)); println!("{}", n(early::<u8>));
    println!("{}", n(Foo::new)); println!("{}", n(Foo::m)); println!("{}", n(Foo::g::<u8>)); 
    println!("{}", n(G::<u8>::new)); println!("{}", n(G::<u8>::g::<Foo>));  println!("{}", G::<String>::st()); println!("{}", G(1u8).special()); println!("{}", Lt(&1).m());
    println!("{}", n(<Foo as Tr>::t)); println!("{}", n(Foo::stat)); println!("{}", n(<u8 as Tr>::t)); println!("{}", n(<Foo as Tr>::gt::<u8>)); println!("{}", n(<G<u8> as Tr>::t)); println!("{}", n(<G<u8> as Tr>::dflt));
    println!("{}", Foo.dflt()); println!("{}", 1u8.dflt()); println!("{}", G(1i8).dflt()); println!("{}", [Foo][..].dflt()); println!("{}", vec![1u8].dflt()); println!("{}", Tr::gt(&1u8, "x")); println!("{:?}", Foo);
    println!("{}", inner::f()); println!("{}", inner::deep::g(1u8)); println!("{}", inner::X.far()); println!("{}", inner::X.away()); println!("{}", inner::X.dflt());
    println!("{}", n(E::A)); println!("{}", n(Tup)); println!("{}", n(Some::<u8>)); println!("{}", n(G::<u8>));
    println!("{}", C()); println!("{}", S()); println!("{}", n(|| || 1)); println!("{}", n((|| || 1)())); println!("{}", n(|x: u8| x)); let c = move |x: u8| n(|| x); println!("{} {}", c(1), type_name_of_val(&c));
    println!("{}", n(af(1))); println!("{}", n(af)); println!("{}", n(ag("x"))); println!("{}", n(Foo.am())); println!("{}", n(async { 1 })); println!("{}", n(async move { async { 2 } })); println!("{}", n(async || 1)); println!("{}", n((async || 1)()));
    println!("{}", n(ret_impl())); println!("{}", nest()); println!("{}", mk!()()); println!("{}", n([plain as fn()])); println!("{}", n((plain, || ())));
    println!("{}", n(Box::new(|| ()) as Box<dyn Fn()>)); println!("{}", n(Some(|| ()))); println!("{}", n(Box::new(plain)));
    let arr = [1, 2].map(|_| n(|| ())); println!("{}", arr[0]);
    if true { let q = { || () }; println!("{}", n(q)); }
}
