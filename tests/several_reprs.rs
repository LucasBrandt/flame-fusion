use std::mem::{size_of, align_of};
#[repr(C, u8)] enum A { X(u16), Y }
#[repr(u8)] enum B { X(u16), Y }
#[repr(C)] enum C { X(u16), Y }
#[repr(align(1), align(16))] #[repr(align(32))] #[repr(align(4))] enum D { X, Y }
#[repr(align(8), align(2))] struct E(u8);
#[repr(align(2))] #[repr(C)] #[repr(align(16))] struct F(u8, u16);
#[repr(C, i16)] enum G { X(u8), Y(u32) }
fn main() {
    println!("{} {}, {} {}, {} {}", size_of::<A>(), align_of::<A>(), size_of::<B>(), align_of::<B>(), size_of::<C>(), align_of::<C>());
    println!("{} {}, {} {}, {} {}", size_of::<D>(), align_of::<D>(), size_of::<E>(), align_of::<E>(), size_of::<F>(), align_of::<F>());
    println!("{} {}", size_of::<G>(), align_of::<G>());
}
