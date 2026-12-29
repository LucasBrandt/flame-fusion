use std::panic::catch_unwind;
struct L(u32);
impl Drop for L { fn drop(&mut self) { print!("d{} ", self.0); } }
impl L { fn r(&self) -> &L { self } fn with(self, _: L, _: u32) -> L { self } }
fn boom() -> u32 { std::panic::resume_unwind(Box::new(1)) }
fn f(_: L, _: &L, _: L, _: u32) {} fn g(_: L, _: u32) -> u32 { 0 }
struct S<'a> { a: L, b: &'a L, c: L, d: u32 }
fn main() {
    let _ = catch_unwind(|| { (L(4), &L(5), L(6), &L(7), boom()); }); println!();
    let _ = catch_unwind(|| { f(L(1), &L(2), L(3), boom()) }); println!();
    let _ = catch_unwind(|| { f(L(1), &L(2), L(3), g(L(4), boom())) }); println!();
    let _ = catch_unwind(|| { f(L(1), L(2).r(), L(3), g(L(4), boom() + L(5).r().0)) }); println!();
    let _ = catch_unwind(|| { let _s = S { a: L(1), b: &L(2), c: L(3), d: boom() }; }); println!();
    let _ = catch_unwind(|| { let _x = L(9); L(1).with(L(2), boom()); }); println!();
    let _ = catch_unwind(|| { let _v = vec![L(1), L(2), { let _k = L(3); L(boom()) }]; }); println!();
    let _ = catch_unwind(|| { [L(1).r().0, L(2).r().0, boom()] }); println!();
    let _ = catch_unwind(|| { L(1).r().0 + g(L(2), L(3).r().0 + boom()) }); println!();
}
