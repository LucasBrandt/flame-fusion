use std::mem::{self, transmute, MaybeUninit};
fn main() {
    unsafe {
        let ptrs = [&42, &43];
        let ints: [usize; 2] = transmute(ptrs);
        println!("{}", ptrs[0] as *const _ as usize == ints[0]);
        let back: [&i32; 2] = transmute(ints);
        println!("{:?}", back);
        let b = [Box::new(5usize), Box::new(6)];
        let n: [usize; 2] = transmute(b);
        println!("{}", n[0] != 5);
        let b: [Box<usize>; 2] = transmute(n);
        println!("{:?}", b);
        let one = Box::new(7u64);
        let i: u64 = transmute(one);
        println!("{}", i != 7);
        println!("{}", *transmute::<u64, Box<u64>>(i));
        let m: MaybeUninit<usize> = transmute(&9i32);
        println!("{}", *transmute::<_, &i32>(m));
        let mut a = &1; let mut c = &2;
        std::ptr::swap_nonoverlapping(&mut a as *mut _ as *mut MaybeUninit<u8>, &mut c as *mut _ as *mut MaybeUninit<u8>, 8);
        println!("{a} {c}");
    }
    let _ = mem::size_of::<u8>();
}
