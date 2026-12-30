use std::any::{Any, TypeId}; use std::error::Error; use std::fmt::{Debug, Display};
trait Mine { fn type_id(&self) -> u8 { 1 } fn cause(&self) -> u8 { 2 } fn description(&self) -> u8 { 3 } fn is_it(&self) -> u8 { 4 } }
impl Mine for dyn Any {} impl Mine for dyn Error {} impl Mine for i32 {} impl Mine for dyn Debug {}
fn main() {
    let a: Box<dyn Any> = Box::new(1i32); println!("{}", (*a).type_id() == TypeId::of::<i32>()); let r: &dyn Any = &2u8; println!("{}", r.type_id() == TypeId::of::<u8>()); println!("{}", a.is_it());
    let e: Box<dyn Error> = "abc".into(); println!("{}", (*e).description()); println!("{}", e.is_it());
    println!("{}", 3i32.is_it());
}
