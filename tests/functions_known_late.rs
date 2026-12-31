// Something that becomes a `&dyn Fn` before anybody knows what it is: a Box, a pointer, a closure or a reference.
use std::rc::Rc; use std::mem::size_of_val; use std::any::type_name_of_val; use std::cell::{Cell, RefCell};
fn twice(x: i32) -> i32 { x * 2 }
struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0) } }
fn show<T>(w: &str, t: &T) { println!("{w}: {} {}", size_of_val(t), type_name_of_val(t).len()); }
fn main() {
    // Known only after it was a `&dyn Fn`.
    let mut o = None; if let Some(f) = &o { let r: &dyn Fn(i32) -> i32 = f; println!("{}", r(1)); }
    o = Some(Box::new(|x| x + 1) as Box<dyn Fn(i32) -> i32>); show("box", &o); println!("{}", o.as_ref().unwrap()(1)); let p = o.take(); println!("{}", p.unwrap()(4));
    let mut o = None; if let Some(f) = &o { let r: &dyn Fn(i32) -> i32 = f; println!("{}", r(1)); } o = Some(twice as fn(i32) -> i32); show("fn", &o); println!("{:?}", o == Some(twice as fn(i32) -> i32)); println!("{}", o.unwrap()(4));
    let mut o = None; if let Some(f) = &o { let r: &dyn Fn(i32) -> i32 = f; println!("{}", r(1)); } let d = D(1); o = Some(move |x: i32| x + d.0); show("closure", &o); println!("{}", o.as_ref().unwrap()(4)); drop(o); println!("-");
    let mut o = None; if let Some(f) = &mut o { let r: &mut dyn FnMut(i32) -> i32 = f; println!("{}", r(1)); } let mut n = 0; o = Some(|x: i32| { n += x; n }); println!("{} {}", o.as_mut().unwrap()(4), o.as_mut().unwrap()(4)); drop(o); println!("{n}");
    let mut v = Vec::new(); for f in &v { let r: &dyn Fn(i32) -> i32 = f; println!("{}", r(1)); } v.push(&twice); show("ref", &v[0]); println!("{}", v[0](3));
    let mut v = Vec::new(); for f in &v { let r: &dyn Fn(i32) -> i32 = f; println!("{}", r(1)); } let k = Cell::new(5); let g = |x| { k.set(k.get() + x); k.get() }; v.push(&g); v.push(&g); show("ref closure", &v[1]); println!("{} {}", v[0](3), v[1](3));
    let l = RefCell::new(Vec::new()); { let b = l.borrow(); let all: Vec<&dyn Fn() -> String> = b.iter().map(|f| f as &dyn Fn() -> String).collect(); println!("{}", all.len()); } let s = String::from("x"); l.borrow_mut().push(move || s.clone() + "y"); show("in cell", &l.borrow()[0]); println!("{}", l.borrow()[0]());
    let x; let r: &dyn Fn(i32) -> i32; x = Box::new(|x| x * 3) as Box<dyn Fn(i32) -> i32>; r = &x; println!("{}", r(2)); show("late", &x); let y = x; println!("{}", y(3));
    let mk = |f| { let r: &dyn Fn(i32) -> i32 = &f; let n = r(1); (f, n) }; let (f, n) = mk(&twice); show("param", &f); println!("{n} {}", f(1));
    let mk = |f| { let r: Box<dyn Fn(i32) -> i32> = Box::new(f); r(1) }; println!("{}", mk(Box::new(twice)));
    let mk = |f| { let r: &dyn Fn(D) = &f; r(D(7)); f }; let f = mk(|d: D| println!("has {}", d.0)); f(D(8)); show("d", &f);
}
