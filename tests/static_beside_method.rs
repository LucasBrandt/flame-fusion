// A trait's function without a `self`, called like a method of std's: `x.extend(..)` is never that.
use std::iter;
mod quote {
    pub trait Tokens { fn extend(tokens: &mut Vec<i32>, var: &Self); }
    impl Tokens for i32 { fn extend(tokens: &mut Vec<i32>, var: &Self) { tokens.extend(std::iter::once(*var)); } }
    impl Tokens for Vec<i32> { fn extend(tokens: &mut Vec<i32>, var: &Self) { tokens.extend(var.clone()); } }
    impl<T: Tokens> Tokens for Option<T> { fn extend(tokens: &mut Vec<i32>, var: &Self) { if let Some(var) = var { T::extend(tokens, var); } } }
    impl<T: Tokens> Tokens for &T { fn extend(tokens: &mut Vec<i32>, var: &Self) { T::extend(tokens, var); } }
}
fn main() {
    let mut v = Vec::new();
    quote::Tokens::extend(&mut v, &1);
    quote::Tokens::extend(&mut v, &Some(2));
    let o = Some(3);
    quote::Tokens::extend(&mut v, &o.as_ref());
    quote::Tokens::extend(&mut v, &vec![4, 5]);
    <Vec<i32> as Extend<_>>::extend(&mut v, iter::once(6));
    println!("{:?}", v);
}
