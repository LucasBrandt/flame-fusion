// An `impl Shape` that went through a generic function or came out of a future is still nothing but a Shape.
mod functions {
    trait Foo { fn name(&self) -> String; }
    #[derive(Clone)] struct S(u32); impl S { fn name(&self) -> &str { "INHERENT" } } impl Foo for S { fn name(&self) -> String { format!("S{}", self.0) } }
    fn first<I: Iterator>(mut i: I) -> I::Item { i.next().unwrap() }
    fn firsti<I: IntoIterator>(i: I) -> I::Item { i.into_iter().next().unwrap() }
    fn id<T>(t: T) -> T { t }
    fn call<R, F: Fn() -> R>(f: F) -> R { f() }
    fn op<T: std::ops::Add>(a: T, b: T) -> T::Output { a + b }
    fn g<T: Foo + Clone>(t: T) { println!("{}", first(vec![t.clone()].into_iter()).name()); println!("{}", firsti(vec![t.clone()]).name()); println!("{}", id(t.clone()).name()); println!("{}", call(|| t.clone()).name()); println!("{}", vec![t.clone()].pop().unwrap().name()); println!("{}", vec![t.clone()].iter().next().unwrap().name()); println!("{}", Some(&t).map(|x| x.clone()).unwrap().name()); println!("{}", std::iter::once(t).next().unwrap().name()); }
    fn o() -> impl Iterator<Item = impl Foo> { vec![S(4)].into_iter() }
    pub fn main() { g(S(1)); println!("{} {}", first(o()).name(), firsti(o()).name()); }
}

mod iterators {
    trait Foo { fn name(&self) -> String; }
    struct S(u32); impl S { fn name(&self) -> &str { "INHERENT" } } impl Foo for S { fn name(&self) -> String { format!("S{}", self.0) } }
    fn first<I: Iterator>(mut i: I) -> I::Item { i.next().unwrap() }
    fn o() -> impl Iterator<Item = impl Foo> { vec![S(4)].into_iter() }
    pub fn main() { println!("{}", first(o()).name()); let a = o().next().unwrap(); println!("{}", a.name()); for x in o() { println!("{}", x.name()); } println!("{}", o().map(|x| x.name()).last().unwrap()); }
}

mod others {
    trait Foo { fn name(&self) -> String; }
    struct S(u32); impl S { fn name(&self) -> &str { "INHERENT" } } impl Foo for S { fn name(&self) -> String { format!("S{}", self.0) } }
    fn opt<T>(o: Option<T>) -> T { o.unwrap() }
    fn first<T, I: Iterator<Item = T>>(mut i: I) -> T { i.next().unwrap() }
    fn o() -> Option<impl Foo> { Some(S(4)) }
    fn i() -> impl Iterator<Item = impl Foo> { vec![S(4)].into_iter() }
    fn p() -> impl Foo { S(5) }
    fn id<T>(t: T) -> T { t }
    pub fn main() { println!("{}", opt(o()).name()); println!("{}", id(p()).name()); let x = p(); println!("{}", id(x).name()); println!("{}", first(i()).name()); println!("{}", id(&p()).name()); println!("{}", Some(p()).unwrap().name()); println!("{}", vec![p()][0].name()); struct W<T>(T); println!("{}", W(p()).0.name()); println!("{}", W(&p()).0.name()); }
}

mod futures {
    use std::future::Future; use std::pin::Pin; use std::task::{Context, Poll, Waker};
    trait Foo { fn name(&self) -> String; fn boxed(self: Box<Self>) -> String { format!("boxed {}", self.name()) } fn me(self) -> Self where Self: Sized { self } }
    struct S(u32); impl S { fn name(&self) -> &str { "INHERENT" } } impl Foo for S { fn name(&self) -> String { format!("S{}", self.0) } }
    impl Drop for S { fn drop(&mut self) { println!("drop {}", self.0); } }
    fn run<F: Future>(f: F) -> F::Output { let mut f = Box::pin(f); let mut cx = Context::from_waker(Waker::noop()); loop { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return x; } } }
    async fn it(n: u32) -> impl Iterator<Item = u32> { 0..n }
    async fn clo(n: u32) -> impl Fn(u32) -> u32 { move |x| x + n }
    async fn own<T: Foo>(t: T) -> impl Foo { println!("own {}", t.name()); t }
    async fn lent<'a>(t: &'a S) -> impl Foo + 'a { struct L<'b>(&'b S); impl<'b> Foo for L<'b> { fn name(&self) -> String { format!("L{}", self.0.name()) } } L(t) }
    async fn res(n: u32) -> Result<impl Foo, String> { if n > 2 { Err(format!("e{}", n)) } else { Ok(S(n)) } }
    trait Svc { async fn call(&self, n: u32) -> impl Foo; }
    impl Svc for u8 { async fn call(&self, n: u32) -> impl Foo { S(n + *self as u32) } }
    async fn svc(s: impl Svc) -> String { let f = s.call(4).await; f.name() }
    async fn all() -> String {
        let i = it(3).await; println!("{}", i.map(|x| x + 1).sum::<u32>());
        println!("{}", (clo(3).await)(4));
        let o = own(S(3)).await; let o = own(o).await; println!("{}", o.me().name());
        let s = S(9); println!("{}", lent(&s).await.name());
        let r = res(1).await.map(|x| x.name()); println!("{:?} {:?}", r, res(3).await.map(|x| x.name()));
        let b: Box<dyn Foo> = Box::new(own(S(5)).await); println!("{}", b.boxed());
        svc(7u8).await
    }
    pub fn main() { println!("{}", run(all())); let f = own(S(8)); let mut f: Pin<Box<dyn Future<Output = _>>> = Box::pin(f); let mut cx = Context::from_waker(Waker::noop()); if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { println!("{}", x.name()); } let c = async |n: u32| own(S(n)).await; println!("{}", run(c(1)).name()); }
}

fn main() {
    functions::main();
    iterators::main();
    others::main();
    futures::main();
}
