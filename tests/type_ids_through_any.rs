use std::any::{Any, TypeId};
use std::error::Error;
fn id<T: Any>(_: &T) -> TypeId { TypeId::of::<T>() }
fn back<T: Any + Copy>(x: T) -> bool { let b: Box<dyn Any> = Box::new(x); let r: &dyn Any = &x; b.is::<T>() && r.downcast_ref::<T>().is_some() && b.downcast::<T>().is_ok() }
fn same<T: Any>(x: &T) -> bool { let r: &dyn Any = x; r.type_id() == TypeId::of::<T>() && x.type_id() == TypeId::of::<T>() }
fn f(x: u8) -> u8 { x }
fn sync() -> Box<dyn Error + Send + Sync> { "x".into() }
fn plain() -> Result<(), Box<dyn Error>> { Err("x")? }
fn main() {
    let c = |x: u8| x;
    println!("{} {} {} {}", back(c), back(f), back(f as fn(u8) -> u8), back(Some(c)));
    println!("{} {} {} {}", same(&c), same(&f), same(&(f as fn(u8) -> u8)), same(&Some(f)));
    let e: Box<dyn Error + Send + Sync> = From::from("x"); println!("{}", id(&e) == TypeId::of::<Box<dyn Error + Send + Sync>>());
    let e = Box::<dyn Error + Send + Sync>::from("x"); println!("{} {}", id(&e) == TypeId::of::<Box<dyn Error + Send + Sync>>(), id(&e) == TypeId::of::<Box<dyn Error>>());
    let e = Box::<dyn Error>::from("x"); println!("{} {}", id(&e) == TypeId::of::<Box<dyn Error + Send + Sync>>(), id(&e) == TypeId::of::<Box<dyn Error>>());
    println!("{} {}", id(&sync()) == TypeId::of::<Box<dyn Error + Send + Sync>>(), id(&plain().unwrap_err()) == TypeId::of::<Box<dyn Error>>());
    let l = [c, c]; println!("{}", id(&l[0]) == id(&c));
    let e: Box<dyn Error + Send> = Box::new(std::fmt::Error); let b: Box<dyn Any> = Box::new(e); println!("{} {}", b.is::<Box<dyn Error>>(), b.is::<Box<dyn Error + Send>>());
    let r: Result<u8, Box<dyn Any + Send>> = std::panic::catch_unwind(|| f(1)); println!("{}", id(&r) == TypeId::of::<Result<u8, Box<dyn Any + Send>>>());
    let j = std::thread::spawn(|| 1u8); println!("{}", id(&j.join()) == TypeId::of::<std::thread::Result<u8>>());
    println!("{}", TypeId::of::<std::thread::Result<u8>>() == TypeId::of::<Result<u8, Box<dyn Any + Send + 'static>>>());
}
