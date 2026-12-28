// exit: d77exit
// operand evaluation that stops halfway
use std::panic::{catch_unwind, AssertUnwindSafe as A};
#[derive(Debug, Clone, PartialEq)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!(" d{}", self.0) } }
impl D { fn new(n: i32) -> D { D(n) } fn id(self) -> D { self } fn two(self, o: D) -> i32 { self.0 + o.0 } fn by(&self, o: D) -> i32 { self.0 + o.0 } } impl std::ops::Add for D { type Output = D; fn add(self, o: D) -> D { D(self.0 + o.0) } }
fn boom(n: i32) -> D { if n > 0 { panic!("boom") } D(n) }
fn f(a: D, b: D, c: D) -> i32 { print!(" f"); a.0 + b.0 + c.0 }
struct P { a: D, b: D, c: D } enum E { X(D, D), Y { p: D, q: D } }
fn t(n: &str, g: impl FnOnce()) { print!("{n}:"); let r = catch_unwind(A(g)); println!(" {}", r.is_err()); }
fn q(o: Option<i32>) -> Option<i32> { let x = D(50); Some(f(D(1), x, D(o?))) }
fn r(o: Result<i32, D>) -> Result<D, D> { let v = vec![D(1), D(2), D(o?)]; print!(" got{}", v.len()); Ok(D(3)) }
fn main() {
 std::panic::set_hook(Box::new(|_| {}));
 for n in [0, 1] { println!("n{n}");
 t("args", || { f(D(1), D(2), boom(n)); }); t("args2", || { f(D(1), boom(n), D(2)); }); t("moved", || { let x = D(7); let y = D(8); f(x, y, boom(n)); }); t("tuple", || { let _t = (D(1), D(2), boom(n)); print!(" ok"); }); t("array", || { let _t = [D(1), boom(n)]; print!(" ok"); }); t("vec", || { let _t = vec![D(1), boom(n)]; print!(" ok"); });
 t("struct", || { let p = P { c: D(3), a: D(1), b: boom(n) }; print!(" ok{}", p.a.0 + p.b.0 + p.c.0); }); t("base", || { let p = P { a: D(1), b: D(2), c: D(3) }; let q = P { b: boom(n), ..p }; print!(" ok{}", q.a.0); }); t("enum", || { let e = E::X(D(1), boom(n)); if let E::X(a, _) = &e { print!(" {}", a.0) } }); t("enum2", || { let e = E::Y { q: D(1), p: boom(n) }; if let E::Y { p, q } = &e { print!(" {}", p.0 + q.0) } });
 t("recv", || { D(1).two(boom(n)); }); t("recvref", || { D(1).by(boom(n)); }); t("add", || { let _x = D(1) + boom(n); }); t("add3", || { let _x = D(1) + D(2) + boom(n) + D(3); }); t("nested", || { f(D(1), f2(D(2), boom(n)), D(3)); }); t("push", || { let mut v = vec![D(1)]; v.push(boom(n)); v.insert(0, { D(4); D(5) }); v.insert(n as usize * 9, D(6)); });
 t("temp", || { let _k = D(1).0 + D(2).0 + boom(n).0; }); t("some", || { let _o = Some((D(1), boom(n))); }); t("box", || { let _o = Box::new((D(1), Box::new(boom(n)))); }); t("block", || { let _t = (D(1), { let _z = D(2); boom(n) }); }); t("closure", || { let g = |a: D, b: D| a.0 + b.0; g(D(1), boom(n)); }); t("macro", || { println!("{:?} {:?}", D(1), boom(n)); }); t("eq", || { assert_eq!(D(1), boom(n + 1 - 1)); });
 t("loop", || { for i in 0..3 { let _t = (D(i), if i == 1 { continue } else { D(9) }); print!(" it"); } }); t("break", || { let _x = loop { let _t = (D(1), break D(5)); }; }); t("match", || { let _t = (D(1), match n { 0 => D(2), _ => boom(n) }); }); t("div", || { let _t = (D(1), 10 / n); }); t("idx", || { let _t = (D(1), [1, 2][n as usize * 5]); }); t("unwrap", || { let _t = (D(1), if n == 0 { Some(1) } else { None }.unwrap()); });
 t("map", || { let _x: Vec<D> = (0..3).map(|i| if i == 2 { boom(n) } else { D(i) }).collect(); }); t("amap", || { let mut k = 0; let _x = [D(1), D(2), D(3)].map(|d| { k += 1; if k == 2 { boom(n) } else { D(d.0 + 10) } }); }); t("afrom", || { let _x: [D; 3] = std::array::from_fn(|i| if i == 2 { boom(n) } else { D(i as i32) }); }); t("fold", || { (0..3).fold(D(0), |a, i| if i == 2 { boom(n) } else { D(a.0 + 1) }); }); t("assign", || { let mut x = D(1); x = boom(n); print!(" {}", x.0); }); t("field", || { let mut x = (D(1), D(2)); x.0 = boom(n); print!(" {}", x.0.0); }); t("ret", || { let g = |n| -> (D, D) { (D(1), if n == 0 { return (D(8), D(9)) } else { D(2) }) }; let _ = g(n); }); t("opas", || { let mut v = vec![D(1), D(2)]; v[n as usize * 7] = D(3); }); }
 println!("{:?} {:?}", q(Some(2)), q(None)); println!("{:?}", r(Ok(1)).is_ok()); println!("{:?}", r(Err(D(77))).is_ok());
}
fn f2(a: D, b: D) -> D { D(a.0 + b.0 + 20) }
