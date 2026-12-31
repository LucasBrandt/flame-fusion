use std::any::{Any, TypeId};
#[derive(Debug, Clone, PartialEq)]
struct A(u8);
struct B(u8);
impl B {
    fn type_id(&self) -> &'static str {
        "own"
    }
}
trait Named {
    fn type_id(&self) -> u8 {
        7
    }
}
struct C;
impl Named for C {}
#[derive(Debug)]
enum E {
    X,
    Y(u8),
}
fn same<T: Any>(t: &T) -> bool {
    <T as Any>::type_id(t) == TypeId::of::<T>()
}
fn also<T: Any>(t: &T) -> bool {
    t.type_id() == TypeId::of::<T>() && Any::type_id(t) == TypeId::of::<T>() && T::type_id(t) == TypeId::of::<T>()
}
fn main() {
    let (a, b, c) = (A(1), B(2), C);
    println!("{} {}", <A as Any>::type_id(&a) == TypeId::of::<A>(), <A as Any>::type_id(&a) == TypeId::of::<B>());
    println!("{} {}", <B as Any>::type_id(&b) == TypeId::of::<B>(), <C as Any>::type_id(&c) == TypeId::of::<C>());
    println!("{} {} {}", b.type_id(), Named::type_id(&c), <C as Named>::type_id(&c));
    println!("{} {}", Any::type_id(&b) == TypeId::of::<B>(), Any::type_id(&c) == TypeId::of::<C>());
    println!("{} {} {}", same(&a), same(&b), same(&c));
    println!("{} {} {}", also(&a), also(&b), also(&c));
    println!("{} {} {}", same(&5u8), same(&"x"), same(&vec![1]));
    println!("{} {}", <u8 as Any>::type_id(&5) == TypeId::of::<u8>(), <E as Any>::type_id(&E::Y(1)) == Any::type_id(&E::X));
    let d: Box<dyn Any> = Box::new(B(1));
    println!("{} {}", (*d).type_id() == TypeId::of::<B>(), <dyn Any as Any>::type_id(&*d) == TypeId::of::<B>());
    let x: &dyn Any = &a;
    println!("{} {}", x.type_id() == TypeId::of::<A>(), <Box<dyn Any> as Any>::type_id(&d) == TypeId::of::<Box<dyn Any>>());
}
