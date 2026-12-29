use std::rc::Rc;
struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
type Op = fn(i32) -> i32;
fn inc(x: i32) -> i32 { x + 1 }
fn dbl(x: i32) -> i32 { x * 2 }
#[derive(Clone)] struct T { f: Op, g: Option<Op>, name: String }
#[derive(Clone, Copy)] struct C { f: Op, g: Option<fn(i32) -> i32> }
struct G<C> { guard: Option<fn(&C) -> bool>, act: Option<Box<dyn Fn(&C)>> }
fn twice(t: &T) -> i32 { let f = t.f; f(1) + (t.f)(2) + t.g.map_or(0, |g| g(3)) + t.g.map_or(0, |g| g(3)) }
fn main() {
    let _l = L("end");
    let t = T { f: inc, g: Some(dbl), name: "t".into() };
    println!("{} {}", twice(&t), twice(&t));
    let c = C { f: dbl, g: Some(inc) };
    let d = c;
    println!("{} {}", (c.f)(2) + (d.f)(3), c.g.unwrap()(1) + d.g.unwrap()(1) + c.g.unwrap()(5));
    let h = t.f; let i = t.f; let j = h;
    println!("{} {} {}", h(1), i(2), j(3));
    let ops: Vec<(char, Op)> = vec![('i', inc), ('d', dbl)];
    let first = ops[0].1; let again = ops[0].1;
    println!("{} {}", first(1), again(1));
    for (n, o) in ops.iter().chain(&ops) { let o = *o; println!("{n} {}", o(5)); }
    let l = L("captured");
    let gs = vec![G { guard: Some(|x: &i32| *x > 1), act: Some(Box::new(move |x| println!("{} {x}", l.0))) }, G { guard: None, act: None }];
    for _ in 0..2 { for g in &gs { if g.guard.map_or(true, |f| f(&2)) { if let Some(a) = &g.act { a(&7) } } } }
    println!("{}", gs.iter().filter(|g| g.guard.is_none()).count() + gs.iter().filter(|g| g.guard.is_some_and(|f| f(&0))).count());
    let arr = [inc as Op; 3]; let a = arr[0]; let b = arr[0];
    println!("{}", a(b(arr[0](0))));
    let r: Rc<Op> = Rc::new(inc); let k = *r; let m = *r; println!("{}", k(m(1)));
    let mut cur: Op = inc; let old = cur; cur = dbl; println!("{} {} {}", old(10), cur(10), t.name.len());
    drop(gs);
}
