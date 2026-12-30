use std::fmt::{self, Debug, Display};
struct Plain; 
impl Debug for Plain { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("Plain") } }
struct G<T>(T);
impl<T> Debug for G<T> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("G") } }
impl<T: Display> Display for G<T> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "G{}", self.0) } }
impl<T: PartialEq> PartialEq for G<T> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
impl<T: Clone> Clone for G<T> { fn clone(&self) -> Self { G(self.0.clone()) } }
impl<T: Default> Default for G<T> { fn default() -> Self { G(T::default()) } }
struct N;
// Which method is meant hangs on whether a `&T` has what T was given by hand.
macro_rules! ask { ($name:ident, $t:ident) => {
    mod $name { use super::*;
        pub trait Yes { fn yes(&self) -> bool { true } }
        impl<A: $t> Yes for (A,) {}
        pub trait No { fn yes(&self) -> bool { false } }
        impl<A> No for &(A,) {}
    }
} }
ask!(dbg_, Debug); ask!(dsp, Display); ask!(eq, PartialEq); ask!(cl, Clone); ask!(df, Default); ask!(eq2, Eq);
macro_rules! row { ($($x:expr),* $(,)?) => { $( {
    let x = ($x,);
    let a = { use dbg_::{Yes, No}; (&x).yes() };
    let b = { use dsp::{Yes, No}; (&x).yes() };
    let c = { use eq::{Yes, No}; (&x).yes() };
    let d = { use cl::{Yes, No}; (&x).yes() };
    let e = { use df::{Yes, No}; (&x).yes() };
    let f = { use eq2::{Yes, No}; (&x).yes() };
    println!("{:16} debug {a} display {b} eq {c} clone {d} default {e} Eq {f}", stringify!($x));
} )* } }
#[allow(dead_code)]
enum Enum<T: ?Sized> { Thing(std::marker::PhantomData<T>), Generic }
impl<T: ?Sized> Debug for Enum<T> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("Generic") } }
impl<T: ?Sized> PartialEq for Enum<T> { fn eq(&self, _: &Self) -> bool { true } }
fn main() {
    row!(Plain, &Plain, &&Plain, &mut Plain, N, &N, G(1), &G(1), &&G(1), &mut G(1), G(N), &G(N), &mut G(N), G("a"), &G("a"));
    row!(Some(G(1)), Some(&G(1)), &Some(G(N)), Some(&G(N)));
    row!(&Enum::<dyn Debug + Sync>::Generic, &Enum::<str>::Generic, Enum::<[u8]>::Generic);
}
