struct N(i32); impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } } struct A { f: fn(i32) -> i32 } struct B { f: fn(*const ()) -> i32, g: fn() -> &'static str } struct C { f: fn(i32) }
fn go() -> *const A { let a = &A { f: |x| x + 1 }; a as *const A } fn gb() -> *const B { let b = &B { f: |x| x.is_null() as i32, g: || "g" }; b as *const B } fn gc() -> *const C { let c = &C { f: |x| println!("{x}") }; c }
fn main() { let _n = N(1); unsafe { println!("{}", ((*go()).f)(2)); println!("{} {}", ((*gb()).f)(std::ptr::null()), ((*gb()).g)()); ((*gc()).f)(4); } }
