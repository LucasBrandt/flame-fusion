trait Okay<F> { type Cur; } struct S(i32); impl Okay<i32> for S { type Cur = CC; } struct CC {}
type Cur<F, T> = <T as Okay<F>>::Cur;
mod p { pub type Cur2<F, T> = <T as super::Okay<F>>::Cur; }
struct W<T>(T); impl<F, T: Okay<F>> Okay<W<F>> for W<T> { type Cur = T::Cur; }
fn main() { let _ = Cur::<i32, S> {}; let _ = p::Cur2::<W<i32>, W<S>> {}; let CC {} = Cur::<i32, S> {}; println!("ok {}", S(1).0); }
