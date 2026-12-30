// Impls for `&T`, `&&T`, `Box<&T>` in a program that asks for addresses, where a reference to a number is a place.
use std::collections::HashMap;
use std::rc::Rc;

struct G<T>(T);
#[derive(Clone, Copy)]
enum E {
    A,
    B(i32),
}

trait W {
    fn w(&self) -> String;
    fn d(&self) -> String {
        format!("default {}", self.w())
    }
    fn m(&mut self) -> String {
        format!("default m {}", self.w())
    }
    fn by(self) -> String
    where
        Self: Sized,
    {
        format!("default by {}", self.w())
    }
    // What the method for a reference is called in Ruby.
    fn w_at(&self) -> String {
        format!("w_at {}", self.w())
    }
}

impl W for bool {
    fn w(&self) -> String {
        "bool".into()
    }
    fn m(&mut self) -> String {
        *self = !*self;
        format!("m {}", self)
    }
}
impl W for i32 {
    fn w(&self) -> String {
        format!("i32 {}", self)
    }
}
impl W for f64 {
    fn w(&self) -> String {
        "f64".into()
    }
    fn d(&self) -> String {
        "d of f64".into()
    }
}
impl W for char {
    fn w(&self) -> String {
        "char".into()
    }
}
impl W for () {
    fn w(&self) -> String {
        "unit".into()
    }
}
impl W for E {
    fn w(&self) -> String {
        match self {
            E::A => "A".into(),
            E::B(n) => format!("B{}", n),
        }
    }
}
impl W for fn(i32) -> i32 {
    fn w(&self) -> String {
        format!("fn {}", self(1))
    }
}
impl<T: W> W for [T] {
    fn w(&self) -> String {
        format!("slice of {}", self.iter().map(|x| x.w()).collect::<Vec<_>>().join("/"))
    }
}
impl<T: W> W for G<T> {
    fn w(&self) -> String {
        format!("G({})", self.0.w())
    }
}
impl<T: W + ?Sized> W for &T {
    fn w(&self) -> String {
        format!("&{}", (**self).w())
    }
    fn by(self) -> String {
        format!("by & {}", self.w())
    }
}
impl<T: W + ?Sized> W for Box<T> {
    fn w(&self) -> String {
        format!("Box {}", (**self).w())
    }
}
impl<T: W + ?Sized> W for Rc<T> {
    fn w(&self) -> String {
        format!("Rc {}", (**self).w())
    }
}

fn generic<T: W + ?Sized>(x: &T) -> String {
    x.w() + " " + &x.w_at()
}
fn changed<T: W + ?Sized>(x: &mut T) -> String {
    x.m()
}
fn object(x: &dyn W) -> String {
    x.d() + " " + &x.w()
}
fn owned<T: W>(mut x: T) -> String {
    let a = x.m();
    a + " " + &x.by()
}
fn all<T: W + Clone>(x: T) {
    let mut c = x.clone();
    println!("{} | {} | {} | {}", generic(&x), changed(&mut c), object(&x), owned(x.clone()));
    println!("    {} | {} | {}", W::w(&x), Some(&x).map(W::w).unwrap(), [&x, &c].iter().map(|e| e.w()).collect::<String>());
}

trait Kind {
    type Out: std::fmt::Debug;
    const N: usize;
    fn out(&self) -> Self::Out;
}
impl Kind for i32 {
    type Out = i32;
    const N: usize = 1;
    fn out(&self) -> i32 {
        *self
    }
}
impl Kind for &i32 {
    type Out = String;
    const N: usize = 2;
    fn out(&self) -> String {
        format!("ref {}", self)
    }
}
impl Kind for &&i32 {
    type Out = (i32, usize);
    const N: usize = 3;
    fn out(&self) -> (i32, usize) {
        (***self, 2)
    }
}

fn next(n: i32) -> i32 {
    n + 1
}

fn main() {
    let (b, i, f, c, e) = (true, 7, 1.5, 'c', E::B(3));
    println!("{}", &i as *const i32 as usize == std::ptr::addr_of!(i) as usize);
    all(&b);
    all(&&b);
    all(&i);
    all(&&&i);
    all(&f);
    all(&&f);
    all(&());
    all(&&());
    all(&e);
    all(&E::A);
    all(&&e);
    all(Box::new(&c));
    all(Rc::new(&c));
    all(&Box::new(c));
    all(&(next as fn(i32) -> i32));
    all(&&(next as fn(i32) -> i32));
    let list = vec![G(true), G(false)];
    let part = &list[1..];
    all(part);
    all(&part);
    all(&&list[..]);

    let (r, mut rr) = (&i, &&i);
    println!("{:?} {:?} {:?}", i.out(), r.out(), rr.out());
    println!("{:?} {:?} {:?}", Kind::out(&i), Kind::out(&r), Kind::out(&rr));
    println!("{} {} {}", <i32 as Kind>::N, <&i32 as Kind>::N, <&&i32 as Kind>::N);
    let other = &8;
    rr = &other;
    println!("{:?} {}", rr.out(), generic(rr));

    // Handed out by the library.
    let map: HashMap<i32, i32> = [(1, 2)].into_iter().collect();
    for (k, v) in &map {
        println!("{} {} {:?}", generic(&k), generic(&v), k.out());
    }
    let numbers = [3, 1, 2];
    println!("{}", numbers.iter().max().map(|x| owned(x)).unwrap());
    println!("{}", numbers.iter().map(owned).collect::<Vec<_>>().join(", "));
    println!("{}", numbers.first().map(|x| object(&x)).unwrap());
    println!("{} {}", owned((1..=5).start()), object(&(1..=5).end()));
}
