use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
fn inc(x: i32) -> i32 { x + 1 }
struct H { f: fn(i32) -> i32, o: Option<fn(i32) -> i32> }
fn name<T>(_: &T) -> &'static str { type_name::<T>() }
trait Call { fn call(&self, x: i32) -> i32; }
impl Call for fn(i32) -> i32 { fn call(&self, x: i32) -> i32 { self(x) * 10 } }
impl Call for H { fn call(&self, x: i32) -> i32 { (self.f)(x) } }
fn apply<F: Fn(i32) -> i32>(f: F) -> i32 { f(1) }
fn main() { let _d = z();
    let h = H { f: inc, o: Some(inc) };
    let a: Box<dyn Any> = Box::new(h.f);
    let b: Box<dyn Any> = Box::new(h.o);
    println!("{} {}", a.is::<fn(i32) -> i32>(), b.downcast_ref::<Option<fn(i32) -> i32>>().is_some());
    println!("{}", TypeId::of::<fn(i32) -> i32>() == a.as_ref().type_id());
    println!("{} {}", name(&h.f), name(&h.o));
    println!("{}", h.f.call(1) + h.call(1));
    let c: Vec<Box<dyn Call>> = vec![Box::new(h.f), Box::new(H { f: |x| x - 1, o: None })];
    println!("{:?}", c.iter().map(|c| c.call(5)).collect::<Vec<_>>());
    let mut t: HashMap<&str, fn(f64) -> f64> = HashMap::new();
    t.insert("sin", f64::sin); t.insert("sq", |x| x * x);
    println!("{} {}", t["sq"](3.0), t.get("sin").map(|f| f(0.0)).unwrap());
    println!("{} {}", apply(h.f), apply(&h.f));
    println!("{} {}", size_of::<fn()>(), size_of::<Option<fn(u8)>>());
    println!("{}", h.f == inc as fn(i32) -> i32);
    let mut g = h.f; if h.o.is_some() { g = |x| x + 100; } println!("{}", g(1));
}
struct D; impl Drop for D { fn drop(&mut self) { println!("d"); } } #[allow(dead_code)] fn z() -> D { D }
