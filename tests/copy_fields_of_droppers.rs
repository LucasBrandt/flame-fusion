// Taking only Copy fields from another value leaves that one whole.
use std::sync::atomic::*;
struct P<'a> { c: &'a AtomicU32, a: bool }
impl Clone for P<'_> { fn clone(&self) -> Self { if self.a { panic!() } Self { ..*self } } }
impl Drop for P<'_> { fn drop(&mut self) { self.c.fetch_add(1, Ordering::SeqCst); } }
fn main() { let c = AtomicU32::new(0); { let p = P { c: &c, a: false }; let q = p.clone(); let _r = P { a: true, ..q.clone() }; } println!("{:?}", c); }
