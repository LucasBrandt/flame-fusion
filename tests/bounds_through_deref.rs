// Of what a `T: Deref<Target = U>` leads to, all that is known is what was promised of U, whatever methods the type has itself.
mod returned {
    use std::ops::{Deref, DerefMut};
    trait Foo { fn method(&self) -> String; fn put(&mut self, x: u32) { println!("trait put {}", x); } }
    struct S(u32);
    impl S { fn method(&self) -> String { format!("INHERENT {}", self.0) } fn put(&mut self, x: u32) { println!("INHERENT put {}", x); } }
    impl Foo for S { fn method(&self) -> String { format!("trait {}", self.0) } }
    struct P<T>(T);
    impl<T> P<T> { fn method(&self) -> String { "P's own".into() } }
    impl<T> Deref for P<T> { type Target = T; fn deref(&self) -> &T { println!("deref"); &self.0 } }
    impl<T> DerefMut for P<T> { fn deref_mut(&mut self) -> &mut T { println!("deref_mut"); &mut self.0 } }
    fn a() -> Box<impl Deref<Target = impl Foo>> { Box::new(Box::new(S(1))) }
    fn b() -> impl DerefMut<Target = impl Foo> { P(S(2)) }
    fn c() -> Option<impl Deref<Target = S>> { Some(P(S(3))) }
    fn d<'a>(s: &'a S) -> &'a impl Foo { s }
    pub fn main() {
        println!("{}", a().method()); println!("{}", (**a()).method());
        let mut y = b(); println!("{}", y.method()); y.put(3); (*y).put(4); println!("{}", (&*y).method());
        println!("{}", c().unwrap().method());
        println!("{}", d(&S(5)).method());
        let z = &mut *y; z.put(8); println!("{}", z.method());
        let r = y.deref(); println!("{}", r.method());
    }
}

mod given {
    use std::ops::{Deref, DerefMut};
    trait Foo { fn method(&self) -> String; }
    impl Foo for u32 { fn method(&self) -> String { format!("u32 {}", self) } }
    fn a<T: Deref<Target = U>, U: Foo>(t: T) -> String { t.method() }
    fn b<T: Deref<Target: Foo>>(t: T) -> String { t.method() }
    fn c<T: Deref>(t: T) -> String where T::Target: Foo { t.method() }
    struct S(u32); impl S { fn method(&self) -> String { "INHERENT".into() } }
    impl Foo for S { fn method(&self) -> String { format!("trait {}", self.0) } }
    trait Has { type K: Deref<Target: Foo>; fn k(&self) -> Self::K; }
    impl Has for u8 { type K = Box<S>; fn k(&self) -> Box<S> { Box::new(S(9)) } }
    fn e<H: Has>(h: H) -> String { h.k().method() }
    struct P<T>(T);
    impl<T> P<T> { fn method(&self) -> String { "P's own".into() } }
    impl<T> Deref for P<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
    fn f(t: impl Deref<Target = impl Foo>) -> String { t.method() }
    pub fn main() {
      println!("{} {} {}", a(Box::new(1u32)), b(Box::new(2u32)), c(Box::new(3u32)));
      println!("{} {} {}", a(Box::new(S(1))), b(Box::new(S(2))), c(Box::new(S(3))));
      println!("{} {} {}", a(P(S(1))), b(P(S(2))), c(P(S(3))));
      println!("{} {} {}", f(P(S(1))), f(Box::new(S(2))), e(1u8));
      println!("{}", f(std::rc::Rc::new(S(2))));
      println!("{}", f(&S(2)));
    }
}

mod own {
    use std::ops::Deref;
    use std::fmt::{self, Display};
    #[derive(Clone, Debug, PartialEq)] struct S(u32);
    impl S { fn len(&self) -> u32 { self.0 } fn take(self) -> u32 { self.0 } fn is(&self) -> u8 { 7 } }
    impl Display for S { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "S{}", self.0) } }
    struct P(S);
    impl P { fn len(&self) -> u32 { 1000 } fn is(&self) -> u8 { 1 } }
    impl Clone for P { fn clone(&self) -> P { println!("clone P"); P(self.0.clone()) } }
    impl Display for P { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "P's") } }
    impl Deref for P { type Target = S; fn deref(&self) -> &S { &self.0 } }
    fn a<T: Deref<Target = S>>(t: T) -> u32 { t.len() }
    fn b<T: Deref<Target = S> + Clone>(t: T) -> u32 { let u = t.clone(); let v = u.clone(); v.len() + t.is() as u32 }
    fn c<T: Deref<Target = S>>(t: T) -> S { t.clone() }
    fn d<T: Deref<Target = S> + Display>(t: T) -> String { format!("{} {} {}", t, t.to_string(), *t) }
    fn e<T: Deref<Target = S>>(t: &T) -> String { format!("{} {}", t.to_string(), t.len()) }
    fn f<T: Deref<Target = U>, U: Display>(t: T) -> String { t.to_string() }
    fn g<T: Deref<Target = U>, U: Clone + Display>(t: T) -> String { let u = t.clone(); u.to_string() }
    pub fn main() {
      println!("{} {} {:?} {} {}", a(P(S(1))), b(P(S(2))), c(P(S(3))), d(P(S(4))), e(&P(S(5))));
      println!("{} {}", f(P(S(6))), g(P(S(7))));
      println!("{} {}", a(Box::new(S(1))), a(&S(2)));
    }
}

fn main() {
    returned::main();
    given::main();
    own::main();
}
