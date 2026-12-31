// And with an `impl Deref`: `*x`, `x.field`, `x[i]` and methods of what it leads to.
mod stars {
    use std::ops::Deref;
    fn plain() -> impl Deref<Target = u64> { Box::new(3_000_000_000) }
    fn rec(n: u32) -> impl Deref<Target = u64> { if n == 0 { return Box::new(3_000_000_000); } let y = *rec(n - 1); Box::new(y + 1) }
    fn text(n: u32) -> impl Deref<Target = str> { if n > 0 { let t = text(n - 1); println!("{} {}", (*t).len(), &*t); println!("{}", t[1..].to_uppercase()); let r: &str = &*t; println!("{:?}", r); } format!("t{}", n) }
    fn list(n: u32) -> impl Deref<Target = [u32]> { if n > 0 { let t = list(n - 1); println!("{} {:?}", (*t).len(), (&*t).iter().map(|x| x + 1).collect::<Vec<_>>()); for x in &*t { print!("{} ", x); } println!("{:?} {}", (*t).first(), t[0]); } vec![n; n as usize + 1] }
    struct S { x: u32, y: String }
    fn st(n: u32) -> impl Deref<Target = S> { if n > 0 { let t = st(n - 1); let i = t.x; let S { x, y } = &*t; println!("{} {} {} {}", i, t.y, x, y); } Box::new(S { x: n, y: n.to_string() }) }
    pub fn main() { println!("{}", *plain()); println!("{}", *rec(3)); println!("{}", text(3).len()); println!("{:?}", &*list(2)); println!("{}", st(3).y); }
}

mod methods {
    use std::ops::{Deref, DerefMut};
    use std::rc::Rc; use std::cell::RefCell;
    trait Foo { fn method(&self) -> String; fn put(&mut self, x: u32); }
    struct S(u32);
    impl S { fn method(&self) -> String { format!("INHERENT {}", self.0) } }
    impl Foo for S { fn method(&self) -> String { format!("trait {}", self.0) } fn put(&mut self, x: u32) { self.0 += x; } }
    struct P<T>(T);
    impl<T> P<T> { fn method(&self) -> String { "P's own".into() } }
    impl<T> Deref for P<T> { type Target = T; fn deref(&self) -> &T { println!("deref"); &self.0 } }
    impl<T> DerefMut for P<T> { fn deref_mut(&mut self) -> &mut T { println!("deref_mut"); &mut self.0 } }
    impl<T> Drop for P<T> { fn drop(&mut self) { println!("drop P"); } }
    fn a(n: u32) -> impl DerefMut<Target = impl Foo> {
        if n > 0 { let mut y = a(n - 1); println!("{}", y.method()); y.put(3); (*y).put(4); println!("{}", (*y).method()); let z = &mut *y; z.put(1); println!("{}", z.method()); println!("{}", y.deref().method()); }
        P(S(n))
    }
    fn b(n: u32) -> Option<Rc<impl Deref<Target = S>>> { if n > 0 { if let Some(x) = b(n - 1) { println!("{} {}", (**x).method(), x.0); } } Some(Rc::new(P(S(n)))) }
    fn c(n: u32) -> Rc<RefCell<impl Foo>> { if n > 0 { let q = c(n - 1); q.borrow_mut().put(5); println!("{}", q.borrow().method()); } Rc::new(RefCell::new(S(n))) }
    fn d(n: u32) -> impl Deref<Target = impl Deref<Target = impl Foo>> { if n > 0 { let q = d(n - 1); println!("{} {}", q.method(), (*q).method()); println!("{}", (**q).method()); } P(Rc::new(S(n))) }
    fn e(n: u32) -> Box<impl Deref<Target: Foo>> { if n > 0 { let q = e(n - 1); println!("{}", q.method()); let q = &q; println!("{}", q.method()); } Box::new(P(S(n))) }
    pub fn main() { println!("{}", a(2).method()); println!("{}", b(2).unwrap().method()); println!("{}", c(2).borrow().method()); println!("{} {}", d(2).method(), e(2).method()); }
}

mod fields {
    use std::ops::{Deref, DerefMut, Index};
    struct In { x: u32, l: Vec<u32> }
    struct Out { x: &'static str, inner: In }
    impl Deref for Out { type Target = In; fn deref(&self) -> &In { &self.inner } }
    impl DerefMut for Out { fn deref_mut(&mut self) -> &mut In { &mut self.inner } }
    fn get<T: Deref<Target = In>>(t: T) -> u32 { t.x + t.l[0] }
    fn set(mut t: impl DerefMut<Target = In>) -> u32 { t.x += 4; t.l[1] = 9; t.l.push(3); t.x + t.l.len() as u32 + t.l[1] }
    fn make(n: u32) -> impl DerefMut<Target = In> { if n > 0 { let mut m = make(n - 1); m.x += 1; m.l[0] = 5; let k: u32 = m.x + m.l[0]; println!("{}", k); } Out { x: "out", inner: In { x: n, l: vec![1, 2] } } }
    fn rf(n: u32) -> Box<impl Deref<Target = In>> { if n > 0 { let m = rf(n - 1); let r = &m; println!("{} {}", m.x, r.l[1]); } Box::new(Out { x: "o", inner: In { x: n, l: vec![1, 2] } }) }
    struct L(Vec<u32>, Vec<u32>);
    impl Index<usize> for L { type Output = u32; fn index(&self, i: usize) -> &u32 { println!("L's index"); &self.0[i] } }
    impl Deref for L { type Target = [u32]; fn deref(&self) -> &[u32] { println!("L's deref"); &self.1 } }
    fn at<T: Deref<Target = [u32]>>(t: T) -> u32 { t[0] }
    fn at2<T: Deref<Target = [u32]> + Index<usize, Output = u32>>(t: T) -> u32 { t[0] }
    fn at3(n: u32) -> impl Deref<Target = [u32]> { if n > 0 { println!("rec {}", at3(n - 1)[0]); } L(vec![n], vec![n + 100]) }
    fn at4(n: u32) -> impl Index<usize, Output = u32> { if n > 0 { println!("rec {}", at4(n - 1)[0]); } L(vec![n], vec![n + 100]) }
    pub fn main() {
      let mk = || Out { x: "s", inner: In { x: 1, l: vec![5, 6] } };
      println!("{} {} {}", mk().x, get(mk()), get(Box::new(In { x: 3, l: vec![4] }))); println!("{}", set(mk()));
      println!("{}", make(2).x); println!("{}", rf(2).x);
      println!("{}", at(L(vec![1], vec![2]))); println!("{}", at2(L(vec![1], vec![2]))); println!("{}", at3(2)[0]); println!("{}", at4(2)[0]);
    }
}

fn main() {
    stars::main();
    methods::main();
    fields::main();
}
