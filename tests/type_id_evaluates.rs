use std::any::{Any, TypeId};
struct A(u8);
struct D(u8);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn mk() -> A {
    println!("made");
    A(1)
}
fn main() {
    println!("{}", D(1).type_id() == TypeId::of::<D>());
    println!("{}", Any::type_id(&D(2)) == TypeId::of::<D>());
    let t = D(3).type_id();
    println!("{}", t == TypeId::of::<D>());
    let s = vec![D(4)];
    println!("{}", s[0].type_id() == t);
    println!("{}", mk().type_id() == TypeId::of::<A>());
    println!("{}", Any::type_id(&mk()) == TypeId::of::<A>());
    let f = <A as Any>::type_id;
    println!("{}", f(&mk()) == TypeId::of::<A>());
    let g: fn(&u8) -> TypeId = Any::type_id;
    println!("{}", g(&1) == TypeId::of::<u8>());
    println!("{}", [1u8, 2].iter().map(Any::type_id).all(|x| x == TypeId::of::<u8>()));
    let v: Vec<Box<dyn Any>> = vec![Box::new(1u8), Box::new(A(2))];
    println!("{:?}", v.iter().map(|x| <dyn Any as Any>::type_id(&**x) == TypeId::of::<A>()).collect::<Vec<_>>());
    println!("{:?}", v.iter().map(|x| Any::type_id(x) == TypeId::of::<Box<dyn Any>>()).collect::<Vec<_>>());
    println!("{:?}", v.iter().map(|x| Any::type_id(x.as_ref()) == TypeId::of::<A>()).collect::<Vec<_>>());
    println!("{:?}", v.iter().map(AsRef::as_ref).map(<dyn Any as Any>::type_id).map(|t| t == TypeId::of::<u8>()).collect::<Vec<bool>>());
    let b = Box::new(A(3));
    println!("{} {}", <A as Any>::type_id(&b) == TypeId::of::<A>(), Any::type_id(&b) == TypeId::of::<Box<A>>());
    let r: &'static str = "x";
    println!("{}", Any::type_id(&r) == TypeId::of::<&'static str>());
}
