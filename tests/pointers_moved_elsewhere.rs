fn main() {
    let a = Box::new(1u8);
    let b = Box::new(2u8);
    let p1 = &*a as *const u8 as usize;
    let p2 = &*b as *const u8 as usize;
    let w = p1 as *const u8;
    unsafe { println!("{}", *w); let w = w.wrapping_offset(p2 as isize - p1 as isize); println!("{}", *w); 
    let w = w.wrapping_offset(p1 as isize - p2 as isize); println!("{}", *w); }
}
