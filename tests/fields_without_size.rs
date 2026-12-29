struct F<A, B, C> { a: A, n: u8, b: B, c: C } fn x(i: i32) -> i32 { i + 1 } fn y(i: i32) -> i32 { i * 10 } #[derive(Clone, Copy, Debug)] struct U; #[derive(Clone, Copy, Debug)] struct W;
trait G { fn go(&mut self, i: i32) -> i32; } impl<T: FnMut(i32) -> i32> G for T { fn go(&mut self, i: i32) -> i32 { self(i) } }
struct T2<A, B>(A, u16, B);
fn main() { let mut f = F { a: x, n: 3, b: y, c: U }; println!("{} {} {:?} {}", f.a.go(1), f.b.go(1), f.c, f.n); let p = &raw const f; unsafe { println!("{} {}", ((*p).b)(4), ((*p).a)(4)); }
  let mut t = T2(y, 7, x); println!("{} {} {}", t.0.go(2), t.2.go(2), t.1); let mut u = (x, y, W, U); println!("{} {} {:?} {:?}", u.0.go(3), u.1.go(3), u.2, u.3); println!("{} {}", std::mem::size_of_val(&f), std::mem::size_of_val(&u));
  let base = &f as *const _ as usize; println!("{}", (&f.c as *const U as usize) - base <= 1); }
