#![allow(dead_code)]
use std::fmt::Debug; use std::any::type_name;
fn n<T>(_: T) -> &'static str { type_name::<T>() }
#[derive(Debug, Clone, PartialEq, Default)] struct Foo; #[derive(Debug, Clone)] struct G<T>(T);
struct M; impl Debug for M { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("m") } }
fn main() { more::main();
    println!("{}", n(<Foo as Debug>::fmt)); println!("{}", n(<M as Debug>::fmt)); println!("{}", n(<Foo as Clone>::clone)); println!("{}", n(<Foo as Default>::default));
    println!("{}", n(<G<u8> as Clone>::clone)); println!("{}", n(<u8 as Debug>::fmt)); println!("{}", n(<String as Clone>::clone));
}
#[allow(dead_code)] mod more {
    use std::any::TypeId; use std::fmt::Debug;
    fn id<T: 'static>(_: T) -> TypeId { TypeId::of::<T>() } fn n<T>(_: T) -> &'static str { std::any::type_name::<T>() }
    pub fn main() {
        println!("{} {}", id(u8::clone) == id(<u8 as Clone>::clone), id(<u8 as Clone>::clone) == id(<u16 as Clone>::clone));
        println!("{}", n([<super::Foo as Debug>::fmt as fn(&super::Foo, &mut std::fmt::Formatter<'_>) -> std::fmt::Result]));
        println!("{}", n(Some(<Vec<u8> as Default>::default))); println!("{:?}", (<super::Foo as Default>::default)());
    }
}
