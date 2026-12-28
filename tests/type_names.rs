use std::any::type_name as n;
use std::marker::PhantomData as P;
struct Top;
mod inner { pub struct In<T>(pub T); pub fn f() -> &'static str { struct Loc; std::any::type_name::<Loc>() } pub trait Tr {} }
trait Tr2 {}
impl Top { fn m(&self) -> &'static str { enum E {} n::<E>() } }
impl Tr3 for Top { fn t() -> &'static str { struct Q; n::<Q>() } }
trait Tr3 { fn t() -> &'static str; fn d() -> &'static str { struct D; n::<D>() } }
fn gen<T>(_: T) -> &'static str { struct G<U>(U); n::<G<T>>() }
fn of<T>(_: &T) -> &'static str { n::<T>() }
fn main() {
    println!("{} {} {}", n::<std::rc::Rc<u8>>(), n::<std::sync::Arc<u8>>(), n::<Box<dyn Tr2>>());
    println!("{} {}", n::<std::rc::Weak<u8>>(), n::<std::sync::Weak<u8>>());
    println!("{} {} {}", n::<Top>(), n::<inner::In<Top>>(), inner::f());
    println!("{} {} {} {}", Top.m(), Top::t(), Top::d(), gen(1u8));
    struct Local; { struct Deep; println!("{}", n::<Deep>()); }
    println!("{} {}", n::<Local>(), of(&Local));
    let c = || { struct InC; n::<InC>() };
    println!("{} {}", c(), n::<fn(Box<u8>) -> std::sync::Arc<str>>());
    println!("{:?} {:?}", P::<Local>, P::<dyn inner::Tr>);
    println!("{} {} {}", n::<std::sync::Mutex<u8>>(), n::<std::sync::RwLock<Box<u8>>>(), n::<std::sync::OnceLock<u8>>());
    println!("{}", n::<std::mem::MaybeUninit<u8>>());
    println!("{}", n::<std::borrow::Cow<str>>());
}
