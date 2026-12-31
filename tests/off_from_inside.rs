// `#![cfg(..)]` in an item is about all of it.
struct A;
impl A { #![cfg(false)] fn f(&self) -> i32 { 1 } fn g(&self) -> i32 { 1 } }
impl A { #![cfg(not(any()))] #![allow(dead_code)] #[cfg(false)] fn f(&self) -> i32 { 2 } fn f(&self) -> i32 { 3 } fn g(&self) -> i32 { 4 } }
trait T { #![cfg(any())] fn t(&self) -> i32 { 1 } }
trait T { #![cfg(all())] fn t(&self) -> i32 { 2 } }
impl T for A { #![cfg(any())] fn t(&self) -> i32 { 3 } }
impl T for A { #![allow(unused)] }
fn free() -> i32 { #![cfg(false)] 1 }
fn free() -> i32 { #![cfg(true)] 2 }
mod m { #![cfg(false)] pub fn x() -> i32 { 1 } }
mod m { #![cfg(true)] pub fn x() -> i32 { 2 } }
struct W<const N: usize>;
impl W<{ 1 + 2 }> { #![cfg(false)] fn n(&self) -> i32 { 1 } }
impl W<{ 1 + 2 }> { fn n(&self) -> i32 { 5 } }
fn main() {
    println!("{} {} {} {} {} {}", A.f(), A.g(), A.t(), free(), m::x(), W::<3>.n());
    fn inner() -> i32 { #![cfg(false)] 1 }
    fn inner() -> i32 { 7 }
    impl A { #![cfg(false)] fn late(&self) -> i32 { 1 } }
    impl A { fn late(&self) -> i32 { 8 } }
    println!("{} {}", inner(), A.late());
}
