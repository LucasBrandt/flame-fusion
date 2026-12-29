// Joins of things that lend text, Copy types with a clone of their own, clones and defaults that panic half way.
use std::borrow::Borrow; use std::cell::{Cell, RefCell, UnsafeCell}; use std::panic::{catch_unwind as c, AssertUnwindSafe as A};
struct Name(String); impl Borrow<str> for Name { fn borrow(&self) -> &str { &self.0 } }
struct L(Vec<i32>); impl Borrow<[i32]> for L { fn borrow(&self) -> &[i32] { &self.0 } }
#[derive(Copy)] struct Foo { x: i32 } impl Clone for Foo { fn clone(&self) -> Foo { panic!("cloned") } }
thread_local! { static N: Cell<i32> = Cell::new(0); }
struct B(i32); impl Default for B { fn default() -> B { let n = N.get(); if n == 3 { panic!("limit") } N.set(n + 1); B(n) } } impl Drop for B { fn drop(&mut self) { print!("[{}]", self.0); } }
impl Clone for B { fn clone(&self) -> B { if self.0 == 2 { panic!() } B(self.0 + 10) } }
struct X<'a> { cell: &'a Cell<u16>, name: &'static str } impl Drop for X<'_> { fn drop(&mut self) { print!("{} ", self.name); if self.cell.get() == 0 { self.cell.set(1); panic!("first") } } }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    println!("{} {}", [Name("a".into()), Name("b".into())].join("-"), [Name("a".into()), Name("b".into())].concat());
    println!("{:?} {:?}", [L(vec![1]), L(vec![2, 3])].join(&0), [L(vec![1]), L(vec![2, 3])].concat());
    let x = Cell::new(Foo { x: 22 }); let y = x.get(); let z = x.clone(); println!("{} {}", y.x, z.get().x);
    let r = c(|| <[B; 5]>::default()); println!(" {}", r.is_err()); N.set(0);
    let r = c(|| { let v: Vec<B> = std::iter::repeat_with(B::default).take(5).collect(); v.len() }); println!(" {}", r.is_err());
    let r = c(|| { let a = [B(0), B(1), B(2), B(3)]; let _ = a.clone(); }); println!(" {}", r.is_err());
    let r = c(|| { let a = (B(0), B(1), B(2)); let _ = a.clone(); }); println!(" {}", r.is_err());
    #[derive(Clone)] struct S { a: B, b: B, c: B } let r = c(|| { let a = S { a: B(0), b: B(2), c: B(3) }; let _ = a.clone(); }); println!(" {}", r.is_err());
    let cell = Cell::new(0); let r = c(A(|| { let _ = std::hint::select_unpredictable(true, X { cell: &cell, name: "sel" }, X { cell: &cell, name: "unsel" }); })); println!("{}", r.is_err());
    println!("{} {} {}", std::any::type_name::<dyn Send>(), std::any::type_name::<dyn std::fmt::Debug + Send>(), 1);
    let u: &UnsafeCell<[i32]> = &UnsafeCell::new([1, 2, 3]); unsafe { (*u.get())[0] = 4; println!("{:?}", &*u.get()); }
}
