// A pointer to a struct that ends in a slice, made of one that ends in an array: the length goes with it.
use std::mem;

macro_rules! kinds {
    ($m:ident, $($r:tt)*) => {
        mod $m {
            #[repr($($r)*)]
            pub struct Sized { pub f: u8, pub d: [u32; 4] }
            #[repr($($r)*)]
            pub struct Open { pub f: u8, pub d: [u32] }
            #[repr($($r)*)]
            pub struct Outer { pub n: u16, pub o: Open }
            #[repr($($r)*)]
            pub struct Whole { pub n: u16, pub o: Sized }
        }
    };
}
kinds!(packed, C, packed);
kinds!(plain, C);

macro_rules! ask {
    ($m:ident) => {
        unsafe {
            let mut s = $m::Sized { f: 7, d: [1, 2, 3, 4] };
            let r: &$m::Open = mem::transmute((&s, 4usize));
            let p = r as *const $m::Open;
            let d = &raw const (*p).d;
            println!("{} {} {}", mem::size_of_val(&*p), d.len(), d.cast::<u32>().add(2).read_unaligned());
            println!("{}", (&raw const (*p).d).byte_offset_from(p.cast::<u8>()));
            let p: *mut $m::Open = mem::transmute((&raw mut s, 3usize));
            (*p).f += 1;
            (&raw mut (*p).d).cast::<u32>().add(1).write_unaligned(20);
            println!("{} {} {}", mem::size_of_val(&*p), (*p).f, (&raw const (*p).d).len());
            println!("{} {:?}", s.f, { s.d });
            let w = $m::Whole { n: 5, o: $m::Sized { f: 1, d: [9; 4] } };
            let o: &$m::Outer = mem::transmute((&w, 4usize));
            let q = &raw const o.o;
            println!("{} {} {} {}", { o.n }, mem::size_of_val(o), mem::size_of_val(&*q), (&raw const (*q).d).len());
        }
    };
}

fn main() {
    ask!(packed);
    ask!(plain);
}
