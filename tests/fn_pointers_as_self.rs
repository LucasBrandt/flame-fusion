struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } } fn safe<T, F: FnOnce() -> T>(f: F) -> T { f() }
trait Te { fn r(&self) -> i32; } impl Te for fn(i32) -> D { fn r(&self) -> i32 { let s = *self; let x = safe(move || s(1)); x.0 + s(2).0 } }
fn main() { println!("{}", (D as fn(i32) -> D).r()); let f: fn(i32) -> D = D; let g = &f; let h = *g; let k = safe(move || h(3)); println!("{}", h(4).0 + k.0); }
