// Structs with parts of no size, written as one type and read as another; a program with a type called Unit.
use std::mem::{self, MaybeUninit}; use std::marker::PhantomData; use std::ptr;
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct Unit; #[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct P(u16, Unit, u16);
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct Q { a: [u8; 0], b: PhantomData<u32>, c: u32, u: Unit, d: P }
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct W { u: Unit, p: [P; 2], e: () }
#[repr(u8)] #[derive(Debug, Clone, Copy, PartialEq)] enum E { A = 1, B = 2 } #[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct F { e: E, z: Unit, f: [E; 3], g: u32 }
unsafe fn over<A: Copy, B: Copy>(a: A) -> B { let mut m = MaybeUninit::<B>::uninit(); ptr::write(m.as_mut_ptr() as *mut A, a); m.assume_init() }
unsafe fn halves<A: Copy, B: Copy, C: Copy>(a: A, b: B) -> C { let mut m = MaybeUninit::<C>::uninit(); let p = m.as_mut_ptr() as *mut u8; ptr::write_unaligned(p.add(mem::size_of::<A>()) as *mut B, b); ptr::write(p as *mut A, a); m.assume_init() }
fn main() { unsafe {
    let q = Q { a: [], b: PhantomData, c: 0x0002_0001, u: Unit, d: P(3, Unit, 4) }; let w: W = over(q); println!("{:?}", w); println!("{}", over::<W, Q>(w) == q);
    println!("{:?}", halves::<P, u32, W>(P(1, Unit, 2), 0x0004_0003)); println!("{:?}", halves::<u16, [u16; 3], W>(9, [8, 7, 6]));
    println!("{:?}", over::<[u8; 8], F>([1, 2, 1, 1, 5, 0, 0, 0])); println!("{:?}", halves::<F, F, [u64; 2]>(F { e: E::A, z: Unit, f: [E::B; 3], g: 7 }, F { e: E::B, z: Unit, f: [E::A; 3], g: 8 }));
    let mut x = MaybeUninit::<(W, W)>::uninit(); let p = x.as_mut_ptr() as *mut P; for i in 0..4 { p.add(i).write(P(i as u16, Unit, 10 + i as u16)); } println!("{:?}", x.assume_init());
    println!("{:?}", over::<(Unit, u32, ()), (u32,)>((Unit, 77, ()))); println!("{:?}", over::<Option<Unit>, u8>(Some(Unit)));
} }
