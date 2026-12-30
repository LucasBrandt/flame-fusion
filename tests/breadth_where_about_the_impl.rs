struct Name(&'static str); struct Map(&'static [i32]);
trait Parse { const S: &'static Name; fn p() -> &'static str { Self::S.0 } }
trait Enum: Sized { const S: &'static Map; }
struct W; impl Parse for W { const S: &'static Name = &Name("w"); } impl Enum for W { const S: &'static Map = &Map(&[1, 2]); }
struct D<T> { m: &'static Map, t: std::marker::PhantomData<T> }
impl<T> D<T> { fn new() -> Self where T: Enum { D { m: T::S, t: std::marker::PhantomData } } fn name() -> &'static str where T: Parse { T::S.0 } fn both(&self) -> usize where T: Parse + Enum { <T as Parse>::S.0.len() + <T as Enum>::S.0.len() } }
impl<T: Enum> D<T> { const L: usize = T::S.0.len(); }
fn main() { let d = D::<W>::new(); println!("{} {} {} {} {}", d.m.0[1], D::<W>::name(), d.both(), D::<W>::L, W::p()); }
