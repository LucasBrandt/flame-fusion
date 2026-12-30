// Types of the program's own that are called like the runtime's descriptions of types.
use std::mem::{size_of, transmute, MaybeUninit};
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Bool(u8);
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Char { c: char, b: Bool }
#[repr(C)] #[derive(Debug, Clone, Copy)] struct Str([Char; 2]);
#[repr(u8)] #[derive(Debug, Clone, Copy, PartialEq)] enum U8 { One = 1, Two }
#[repr(C)] #[derive(Clone, Copy)] union F32 { f: f32, u: u32 }
#[repr(transparent)] #[derive(Debug, Clone, Copy)] struct I32(i32);
struct Usize(MaybeUninit<Str>, F32);
impl std::fmt::Debug for Usize { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{:?} {}", unsafe { self.0.assume_init() }, unsafe { self.1.u }) } }
fn main() {
    let s = Str([Char { c: 'a', b: Bool(1) }, Char { c: 'b', b: Bool(2) }]);
    println!("{} {} {}", size_of::<Str>(), size_of::<Usize>(), size_of::<U8>());
    println!("{:?}", Usize(MaybeUninit::new(s), F32 { f: 1.0 }));
    let two: U8 = unsafe { transmute(Bool(2)) };
    println!("{:?} {:?} {}", two, unsafe { transmute::<U8, Bool>(U8::One) }, two == U8::Two);
    let list = [I32(-1), I32(5)];
    let p = list.as_ptr() as *const u32;
    println!("{} {:?}", unsafe { *p }, unsafe { *(p.add(1) as *const I32) });
}
