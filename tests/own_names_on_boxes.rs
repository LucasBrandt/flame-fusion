mod blanket { pub trait All { fn as_mut(&self) -> &'static str { "all" } fn b(self) -> &'static str where Self: Sized { "all" } } impl<T> All for T {} }
mod own {
    trait Own { fn as_mut(&self) -> &'static str { "ours" } fn b(self) -> &'static str where Self: Sized { "ours" } }
    impl Own for Box<i32> {}
    pub fn run() { let p = Box::new(1); println!("{} {}", p.as_mut(), p.b()); }
}
fn main() { own::run(); two::run(); any::run(); }
mod two {
    pub trait All { fn a(self) -> &'static str where Self: Sized { "all" } fn b(&self) -> &'static str { "all" } fn c(&self) -> &'static str { "all" } } impl<T> All for T {}
    trait Own { fn a(&self) -> &'static str { "ours" } fn b(self) -> &'static str where Self: Sized { "ours" } fn c(&mut self) -> &'static str { "ours" } }
    impl Own for Box<i32> { fn a(&self) -> &'static str { "own" } } impl Own for i32 {}
    pub fn run() { let mut p = Box::new(1); println!("{}", p.c()); println!("{}", p.a()); println!("{}", Box::new(1).b()); let mut i = 1i32; println!("{} {} {}", i.a(), i.b(), i.c()); }
}
mod any {
    use std::any::Any;
    trait P { fn downcast_ref<T>(&self) -> &'static str { "ours" } fn is<T>(&self) -> &'static str { "ours" } fn downcast_mut<T>(&self) -> &'static str { "ours" } }
    impl P for i32 {} impl Q for dyn Any {}
    trait Q { fn is(&mut self) -> u8 { 1 } }
    impl P for Box<dyn Any> {}
    fn f(b: &mut dyn Any) { println!("{:?} {} {:?}", (*b).downcast_ref::<i32>(), (*b).is::<i32>(), 1); println!("{:?}", b.downcast_mut::<i32>()); }
    pub fn run() { f(&mut 5); println!("{}", 5.is::<i32>()); let b: Box<dyn Any> = Box::new(1); println!("{} {}", b.is::<i32>(), b.downcast_mut::<u8>()); }
}
