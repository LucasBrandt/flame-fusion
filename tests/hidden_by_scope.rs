// What a field or method is only shown to: `pub(super)`, `pub(in ..)`, `pub(crate)`. Others go on to what the type derefs to.
mod foo {
    pub use crate::foo::bar::{Deep, S};
    pub mod bar {
        #[derive(Default)]
        pub struct S {
            pub(in crate::foo) x: i32,
            pub(super) y: i32,
            pub(self) z: i32,
            pub(crate) w: i32,
            pub to: S2,
        }
        impl S {
            pub(in crate::foo) fn f(&self) -> i32 { 1 }
            pub(super) fn g(&self) -> i32 { 2 }
            pub(self) fn h(&self) -> i32 { 3 }
            pub(crate) fn i(&self) -> i32 { 4 }
            pub fn own(&self) -> i32 { self.x + self.y + self.z + self.w + self.f() + self.g() + self.h() + self.i() }
        }
        #[derive(Default)]
        pub struct S2 {
            pub(crate) x: bool,
            pub y: bool,
            pub z: bool,
            pub w: bool,
        }
        impl S2 {
            pub(crate) fn f(&self) -> bool { false }
            pub fn g(&self) -> bool { true }
            pub fn h(&self) -> bool { false }
            pub fn i(&self) -> bool { true }
        }
        impl std::ops::Deref for S {
            type Target = S2;
            fn deref(&self) -> &S2 { println!("deref"); &self.to }
        }
        pub struct Deep(pub(in super::super) u8, pub(super) u8, pub(crate) u8);
        impl Deep { pub fn new() -> Deep { Deep(1, 2, 3) } }
        impl std::ops::Deref for Deep {
            type Target = (char, char, char);
            fn deref(&self) -> &(char, char, char) { &('a', 'b', 'c') }
        }
    }
    pub fn inside() {
        let s = S::default();
        println!("{} {} {} {}", s.x, s.y, s.z, s.w);
        println!("{} {} {} {} {}", s.f(), s.g(), s.h(), s.i(), s.own());
        let d = Deep::new();
        println!("{} {} {}", d.0, d.1, d.2);
    }
    pub mod sister {
        pub fn inside() {
            let s = super::S::default();
            println!("{} {} {} {}", s.x, s.y, s.z, s.w);
            println!("{} {} {} {}", s.f(), s.g(), s.h(), s.i());
        }
    }
}

fn main() {
    let s = foo::S::default();
    println!("{} {} {} {}", s.x, s.y, s.z, s.w);
    println!("{} {} {} {}", s.f(), s.g(), s.h(), s.i());
    let d = foo::Deep::new();
    println!("{} {} {}", d.0, d.1, d.2);
    foo::inside();
    foo::sister::inside();
}
