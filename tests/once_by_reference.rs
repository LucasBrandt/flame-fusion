struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
trait P { fn go<F: FnOnce(&i32) -> bool>(&mut self, f: F) -> Option<i32>; } struct S(Vec<i32>);
impl P for S { fn go<F: FnOnce(&i32) -> bool>(&mut self, f: F) -> Option<i32> { let x = self.0.pop()?; if f(&x) { Some(x) } else { self.0.push(x); None } } }
struct W<'a, I: P, F> { i: &'a mut I, f: F } impl<I: P, F: FnMut(&i32) -> bool> Iterator for W<'_, I, F> { type Item = i32; fn next(&mut self) -> Option<i32> { self.i.go(&mut self.f) } }
fn once<F: FnOnce(i32) -> i32>(f: F) -> i32 { f(1) }
fn main() { let d = D("kept"); let mut hits = 0; let mut f = move |x: i32| { hits += x; println!("{} {hits}", d.0); hits }; once(&mut f); once(&mut f); println!("--"); once(f); println!("=="); let mut n = 0; let mut s = S(vec![1, 2, 3, 4]); println!("{:?}", W { i: &mut s, f: |x: &i32| { n += 1; *x > 2 } }.collect::<Vec<_>>()); println!("{n}"); let mut k = 0; let mut g = |x| { k += x; k }; println!("{} {} {}", once(&mut g), once(&mut g), once(g)); let h = |x| x + 1; println!("{}", once(&h)); let p: fn(i32) -> i32 = |x| x * 2; println!("{}", once(&p)); }
