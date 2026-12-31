use std::mem::{size_of, size_of_val};

fn here() -> &'static str { "here" }
fn size<T>(_: T) -> usize { size_of::<T>() }

fn main() {
    println!("{:?} {:?}", old::tokens!(), new::tokens!());
    {
        old::kinds!();
        println!("{} {} {}", kind!(const { 1 }), kind!(1 + 1), home!());
    }
    {
        new::kinds!();
        println!("{} {} {}", kind!(const { 1 }), kind!(1 + 1), home!());
    }
    println!("{:?} {:?}", old::boxed_slice!(), new::boxed_slice!());
    let pair = ([1u8; 3], 2u8);
    println!("{} {}", old::caught!(pair), new::caught!(pair));
}
