// What a `T: Tree` has of its own by its methods' `impl Trait`s, and recursion through several impls.
mod trees {
    use std::ops::Deref; use std::rc::Rc; use std::sync::{Arc, Mutex}; use std::cell::RefCell;
    trait Node { fn sum(&self) -> i64; fn kids(&self) -> Vec<Rc<dyn Node>> { vec![] } fn label(&self) -> String { format!("n{}", self.sum()) } }
    #[derive(Clone)] struct Leaf(i64);
    impl Leaf { fn sum(&self) -> &'static str { "inherent" } }
    impl Node for Leaf { fn sum(&self) -> i64 { self.0 } }
    struct Pair<A, B>(A, B);
    impl<A: Node, B: Node> Node for Pair<A, B> { fn sum(&self) -> i64 { self.0.sum() + self.1.sum() } fn label(&self) -> String { format!("({} {})", self.0.label(), self.1.label()) } }
    trait Tree { type Item: Node; fn grow(&self, n: u32) -> impl Deref<Target = Self::Item>; fn walk(&self, n: u32) -> impl Node; }
    struct Oak; struct Elm<T>(T);
    impl Tree for Oak {
        type Item = Leaf;
        fn grow(&self, n: u32) -> impl Deref<Target = Leaf> { if n > 0 { let k = self.grow(n - 1); println!("oak {}", (*k).sum()); } Rc::new(Leaf(n as i64)) }
        fn walk(&self, n: u32) -> impl Node { if n > 0 { println!("walk {} {}", self.walk(n - 1).sum(), self.walk(n - 1).label()); } Pair(Leaf(n as i64), Pair(Leaf(1), Leaf(2))) }
    }
    impl<T: Tree> Tree for Elm<T> {
        type Item = T::Item;
        fn grow(&self, n: u32) -> impl Deref<Target = T::Item> { if n > 1 { let k = self.grow(n - 1); println!("elm {}", k.sum()); } self.0.grow(n) }
        fn walk(&self, n: u32) -> impl Node { let a = self.0.walk(n / 2); if n > 0 { println!("elm walk {}", self.walk(n - 1).sum()); } Pair(a, Leaf(100)) }
    }
    fn generic<T: Tree>(t: &T) { println!("{} {}", t.grow(2).sum(), t.walk(2).sum()); println!("{}", t.grow(1).label()); }
    fn shared(n: u32) -> Arc<Mutex<impl Node>> { if n > 0 { let s = shared(n - 1); println!("shared {}", s.lock().unwrap().sum()); let g = s.lock().unwrap(); println!("{}", g.label()); } Arc::new(Mutex::new(Leaf(n as i64))) }
    fn by_closure(n: u32) -> impl Fn() -> i64 { let inner = if n > 0 { let f = by_closure(n - 1); println!("f {}", f()); f() } else { 0 }; move || inner + n as i64 }
    fn in_closure(n: u32) -> impl Node { let v: Vec<i64> = (0..n).map(|i| in_closure(i).sum()).collect(); println!("{:?}", v); let g = |i: u32| if i > 0 { in_closure(i - 1).label() } else { String::new() }; println!("{:?}", g(n)); Leaf(v.iter().sum::<i64>() + 1) }
    fn moved(n: u32) -> impl Node + Clone { if n > 0 { let a = moved(n - 1); let b = a.clone(); let cell = RefCell::new(Some(a)); let taken = cell.borrow_mut().take(); if let Some(t) = taken { println!("{} {}", t.sum(), b.sum()); } let arr = [b.clone(), b]; println!("{}", arr.iter().map(|x| x.sum()).sum::<i64>()); } Leaf(n as i64) }
    fn early(n: u32) -> Result<impl Node, String> { if n == 7 { return Err("seven".to_string()); } let k = if n > 0 { early(n - 1)?.sum() } else { 0 }; Ok(Leaf(k + n as i64)) }
    fn matched(n: u32) -> impl Node { match n { 0 => return Leaf(0), k if k % 2 == 0 => { let m = matched(k - 1); println!("even {}", m.sum()); return Leaf(m.sum() * 2) } _ => {} } Leaf(matched(n - 1).sum() + 1) }
    pub fn main() { generic(&Oak); generic(&Elm(Oak)); generic(&Elm(Elm(Oak))); shared(2); println!("{}", by_closure(3)()); in_closure(3); moved(2); println!("{:?} {:?}", early(4).map(|x| x.sum()), early(9).map(|x| x.sum())); println!("{}", matched(6).sum()); }
}

mod all_ways {
    use std::ops::Deref; use std::rc::Rc;
    trait Node { fn sum(&self) -> i64; }
    struct Leaf(i64);
    impl Leaf { fn sum(&self) -> &'static str { "inherent" } }
    impl Node for Leaf { fn sum(&self) -> i64 { self.0 } }
    trait Tree { type Item: Node; fn a(&self) -> Self::Item; fn b(&self) -> Box<Self::Item>; fn c(&self) -> impl Deref<Target = Self::Item>; type P: Deref<Target = Self::Item>; fn d(&self) -> Self::P; fn e(&self) -> impl Iterator<Item = Self::Item>; fn f(&self) -> impl Node; fn g(&self) -> Option<impl Deref<Target: Node>>; }
    struct Oak;
    impl Tree for Oak { type Item = Leaf; type P = Rc<Leaf>; fn a(&self) -> Leaf { Leaf(1) } fn b(&self) -> Box<Leaf> { Box::new(Leaf(2)) } fn c(&self) -> impl Deref<Target = Leaf> { Rc::new(Leaf(3)) } fn d(&self) -> Rc<Leaf> { Rc::new(Leaf(4)) }
      fn e(&self) -> impl Iterator<Item = Leaf> { vec![Leaf(5)].into_iter() } fn f(&self) -> impl Node { Leaf(6) } fn g(&self) -> Option<impl Deref<Target: Node>> { Some(Box::new(Leaf(7))) } }
    fn go<T: Tree>(t: &T) { println!("{}", t.a().sum()); println!("{}", t.b().sum()); println!("{}", t.c().sum()); println!("{}", t.d().sum()); for x in t.e() { println!("{}", x.sum()); } println!("{}", t.f().sum()); println!("{}", t.g().unwrap().sum()); println!("{}", (*t.c()).sum()); println!("{}", t.c().deref().sum()); }
    pub fn main() { go(&Oak); }
}

fn main() {
    trees::main();
    all_ways::main();
}
