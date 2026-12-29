use std::mem::transmute;
#[repr(u32)] #[derive(Clone, Copy, PartialEq, Debug)] enum Foo { A = 0, B = 23 } fn foo(_x: usize) -> Foo { Foo::B } fn back(f: Foo) -> bool { f == Foo::B } fn opt(x: &isize) -> Option<&isize> { Some(x) } fn bits(x: f32) -> f32 { x } #[repr(transparent)] struct W(i32); fn w(x: W) -> W { W(x.0 + 1) }
fn main() { unsafe {
 let f: fn(usize) -> u32 = transmute(foo as fn(usize) -> Foo); println!("{}", f(1) + 1); let g: fn(u32) -> bool = transmute(back as fn(Foo) -> bool); println!("{} {}", g(23), g(0));
 let h: fn(&isize) -> &isize = transmute(opt as fn(&isize) -> Option<&isize>); println!("{}", *h(&5)); let k: fn(i32) -> i32 = transmute(w as fn(W) -> W); println!("{}", k(4)); let same: fn(f32) -> f32 = transmute(bits as unsafe fn(f32) -> f32); println!("{}", same(1.5)); println!("{}", foo(0) as u32);
} }
