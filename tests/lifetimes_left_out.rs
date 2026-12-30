#![allow(dead_code)]
use std::any::type_name as n; type A1<'a, X> = fn(&'a X, X) -> &'a X; struct S1<'a>(&'a u8);
fn main() {
    println!("{}", n::<fn(A1<'_, u8>) -> &str>()); 
    println!("{}", n::<fn(fn(&u8), &u8) -> &str>()); println!("{}", n::<for<'x> fn(A1<'x, u8>) -> S1>());
}
