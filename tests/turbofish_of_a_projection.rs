// `<T as Trait>::Assoc::<U>`
trait Trait { type Assoc<T>; fn make<T>(t: T) -> Self::Assoc<T>; }
struct V; impl Trait for V { type Assoc<T> = Vec<T>; fn make<T>(t: T) -> Vec<T> { vec![t] } }
fn foo<T: Trait, U>(u: U) -> <T as Trait>::Assoc::<U> { T::make(u) }
fn main() { let v: <V as Trait>::Assoc::<i32> = foo::<V, _>(1); println!("{:?}", v); let w: Vec::<u8> = Vec::<u8>::new(); println!("{:?}", w); }
