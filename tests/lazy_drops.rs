use std::sync::*; use std::cell::*; struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct S { l: LazyCell<D>, k: LazyLock<D> }
fn main() { { let a = LazyCell::new(|| D(1)); println!("{}", a.0); } { let _b = LazyCell::new(|| D(2)); println!("never"); } { let c = LazyLock::new(|| D(3)); println!("{}", c.0); }
  let s = S { l: LazyCell::new(|| D(4)), k: LazyLock::new(|| D(5)) }; println!("{} {}", s.k.0, s.l.0); drop(s); let d = D(6); { let e = LazyCell::new(move || { println!("run {}", d.0); 1 }); println!("{}", *e); println!("ran"); } let f = D(7); { let _g = LazyCell::new(move || f.0); println!("not run"); } let v = vec![LazyLock::new(|| D(8))]; println!("{}", v[0].0); println!("end"); }
