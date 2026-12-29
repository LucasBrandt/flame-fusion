// mem::swap, replace and take, of variables and fields.
#[derive(Debug)] struct S { a: i32, v: Vec<i32>, n: Option<Box<i32>>, s: String }
impl S { fn go(&mut self) -> Vec<i32> { let v = std::mem::take(&mut self.v); let o = std::mem::replace(&mut self.a, 7); self.v = vec![o]; let n = self.n.take(); self.s = std::mem::take(&mut self.s) + "x"; println!("{n:?}"); v } }
fn main() {
    let (mut a, mut b) = (1, 2); std::mem::swap(&mut a, &mut b); let c = std::mem::replace(&mut a, 5);
    let mut arr = [1, 2]; let mut x = 9; std::mem::swap(&mut arr[0], &mut x);
    let mut s = S { a: 1, v: vec![1, 2], n: Some(Box::new(3)), s: "q".into() }; let r = s.go(); std::mem::swap(&mut s.a, &mut x);
    let r1 = &mut a; let r2 = &mut b; std::mem::swap(r1, r2);
    println!("{a} {b} {c} {arr:?} {x} {s:?} {r:?}");
}
