// Where things are that take no room, and lists that never had any.

mod part_l {
use std::rc::Rc; use std::mem::MaybeUninit; use std::ptr::NonNull;
#[repr(align(4))] struct Foo; static FOO: Foo = Foo; const A: *const () = (&() as *const ()).wrapping_byte_add(2); const B: *const () = (&Foo as *const _ as *const ()).wrapping_byte_add(usize::MAX);
pub fn main() {
    println!("1 {}", Vec::<i32>::new().as_ptr() as usize);
    println!("2 {}", <&[i32]>::default().as_ptr() as usize);
    println!("3 {}", <Box<[i32]>>::default().as_ptr() as usize);
    let e: &[u64] = &[]; println!("4 {}", e.as_ptr() as usize);
    println!("5 {}", String::new().as_ptr() as usize);
    println!("6 {}", "".as_ptr() as usize > 0);
    let x: &'static () = &(); println!("7 {}", x as *const () as usize);
    let x: &'static Foo = &Foo; println!("8 {}", x as *const Foo as usize);
    println!("9 {} {}", A.addr(), B.addr());
    println!("10 {}", &FOO as *const Foo as usize == 4);
    println!("11 {}", Vec::<Foo>::with_capacity(3).as_ptr() as usize);
    println!("12 {}", vec![(), ()].as_ptr() as usize);
    println!("14 {}", &*Box::<()>::new_uninit() as *const _ as usize);
    println!("15 {}", Box::<[()]>::new_uninit_slice(4).as_ptr() as usize);
    println!("16 {}", Box::<[String]>::new_uninit_slice(0).as_ptr() as usize);
    println!("17 {}", vec![0u16; 0].as_ptr() as usize);
    let v: Vec<u32> = Vec::new(); println!("18 {}", v.as_slice().as_ptr() as usize);
    let v: Vec<u32> = [1, 2].iter().filter(|x| **x > 5).copied().collect(); println!("19 {}", v.as_ptr() as usize);
    let b: Box<[u64]> = Vec::new().into_boxed_slice(); println!("20 {}", b.as_ptr() as usize);
    let r: Rc<()> = Rc::new(()); println!("21 {}", Rc::as_ptr(&r) as usize % 8 == 0);
    println!("22 {:?}", NonNull::<MaybeUninit<String>>::dangling().as_ptr() as usize);
    let z: [i32; 0] = []; println!("23 {}", z.as_ptr() as usize % 4);
    println!("24 {}", Box::new([0u64; 0]).as_ptr() as usize);
}
}

mod part_m {
pub fn main() {
    let mut v: Vec<u32> = Vec::new(); let a = v.as_ptr() as usize; println!("{a}"); v.push(1); let b = v.as_ptr() as usize; println!("{}", a == b); v.clear(); println!("{}", b == v.as_ptr() as usize);
    v.shrink_to_fit(); println!("{}", v.as_ptr() as usize);
    let w: Vec<u64> = Vec::with_capacity(4); println!("{}", w.as_ptr() as usize == 8);
    let mut s = String::new(); println!("{}", s.as_ptr() as usize); s.push('x'); println!("{}", s.as_ptr() as usize == 1); s.pop(); println!("{}", s.as_ptr() as usize == 1); s.shrink_to_fit(); println!("{}", s.as_ptr() as usize);
    let t = std::mem::take(&mut s); println!("{}", t.as_ptr() as usize); let mut z = vec![1u16, 2]; let old = std::mem::take(&mut z); println!("{} {}", z.as_ptr() as usize, old.as_ptr() as usize == 2);
}
}

fn main() {
    part_l::main();
    part_m::main();
}
