#![allow(dead_code)]
use std::any::{type_name, type_name_of_val};
trait De<'a> { fn de() -> &'static str; }
trait Two<'a, T> { fn two(&self) -> &'static str; }
struct K; struct S<'a>(&'a u8); struct Lb<'a, 'b: 'a, T: 'b>(&'a u8, &'b T);
impl<'a> De<'a> for K { fn de() -> &'static str { struct Field; type_name::<Field>() } }
impl<'a> De<'a> for S<'a> { fn de() -> &'static str { struct Field; type_name::<Field>() } }
impl<'a, T> Two<'a, T> for S<'a> { fn two(&self) -> &'static str { struct Field; type_name_of_val(&Field) } }
impl<'a> S<'a> { fn own(&self) -> &'static str { struct Field; type_name_of_val(&Field) } }
impl S<'static> { fn own2(&self) -> &'static str { struct Field; type_name_of_val(&Field) } }
impl<T: Clone> De<'static> for Vec<T> { fn de() -> &'static str { struct Field; type_name::<Field>() } }
mod m { pub struct P; impl super::De<'_> for [P] { fn de() -> &'static str { enum E {} std::any::type_name::<E>() } } }
impl<'a> De<'a> for &'a str { fn de() -> &'static str { struct Field; type_name::<Field>() } }
fn main() {
    println!("{}\n{}", K::de(), S::de());
    println!("{}", Two::<u8>::two(&S(&1)));
    println!("{}\n{}", S(&1).own(), S(&1).own2());
    println!("{}\n{}\n{}", <Vec<u8>>::de(), <[m::P]>::de(), <&str>::de());
    println!("{}", type_name::<Lb<u8>>());
    println!("{:?} {:?}", std::marker::PhantomData::<*const u8>, Tagged::<fn(&u8)> { of: std::marker::PhantomData, m: std::mem::MaybeUninit::uninit() });
    println!("{:?}", std::marker::PhantomData::<Lb<'static, 'static, u8>>);


}
#[derive(Debug)] struct Tagged<T> { of: std::marker::PhantomData<T>, m: std::mem::MaybeUninit<*const T> }
#[allow(dead_code)] fn dbg() { }
