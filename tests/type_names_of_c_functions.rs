use std::any::{type_name, Any, TypeId};
type Print = unsafe extern "C" fn(*const u8, ...) -> i32;
trait Tr { fn who(&self) -> &'static str; }
impl Tr for Print { fn who(&self) -> &'static str { "any number" } }
impl Tr for unsafe extern "C" fn(*const u8) -> i32 { fn who(&self) -> &'static str { "one" } }
extern "C" { fn printf(f: *const u8, ...) -> i32; }
unsafe extern "C" fn one(_: *const u8) -> i32 { 1 }
fn main() {
    println!("{}\n{}", type_name::<Print>(), type_name::<Option<unsafe extern "C" fn(fn(u8), &u8, ...)>>());
    println!("{}", type_name::<unsafe extern "C" fn(unsafe extern "C" fn(i32, ...), i32) -> i32>());
    println!("{}", TypeId::of::<Print>() == TypeId::of::<unsafe extern "C" fn(*const u8) -> i32>());
    println!("{} {}", (printf as Print).who(), (one as unsafe extern "C" fn(*const u8) -> i32).who());
    let b: Box<dyn Any> = Box::new(printf as Print);
    println!("{} {}", b.is::<Print>(), b.is::<unsafe extern "C" fn(*const u8) -> i32>());
}
