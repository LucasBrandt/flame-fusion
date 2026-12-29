mod side; pub fn name() -> String { let async = 1; format!("{} {} {} {}", env!("CARGO_PKG_NAME"), ::side::f(), cfg!(feature = "x"), async) } pub trait Tr { fn m(&self, i32) -> i32; } impl Tr for u8 { fn m(&self, x: i32) -> i32 { x + *self as i32 } } pub fn ed() -> i32 { let b: Box<Tr> = Box::new(4u8); b.m(3) }
mod m { pub fn async() -> i32 { 4 } pub struct S { pub await: i32, pub dyn: u8 } }
pub fn old_names() -> String {
    let async = 1; let await = 2; let dyn = async + await; let try = 3;
    let s = m::S { await: 1, dyn: 2 };
    macro_rules! add { ($e:expr) => { $e + async } }
    let r: Result<i32, String> = (|| { let x = try!(Err("no".to_string())); Ok(x) })();
    format!("{} {async} {} {:?} {} {} {} {} {:?} {}", async, dyn, (async, await), try, s.await, s.dyn, add!(await), r, ::m::async())
}
