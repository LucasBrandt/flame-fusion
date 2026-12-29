// swap and copy do not care what type the memory has.
use std::ptr;
#[repr(C)] struct H(usize, u8);
fn main() {
    let (mut x, mut y) = (5u8, 6u8); let (p, q) = ((&raw mut x).cast::<bool>(), (&raw mut y).cast::<bool>());
    unsafe { ptr::swap(p, q); } println!("{} {}", x, y); unsafe { ptr::swap_nonoverlapping(p, q, 1); } println!("{} {}", x, y);
    unsafe { ptr::copy(p, q, 1); } println!("{} {}", x, y); x = 9; unsafe { ptr::copy_nonoverlapping(p, q, 1); } println!("{} {}", x, y);
    let (mut a, mut b) = ([1000usize, 2000], [3000usize, 4000]);
    unsafe { ptr::swap_nonoverlapping(a.as_mut_ptr().cast::<H>(), b.as_mut_ptr().cast::<H>(), 1); } println!("{:?} {:?}", a, b);
    let mut c = [1u32, 2, 3, 4]; unsafe { ptr::swap(c.as_mut_ptr().cast::<[u32; 2]>(), c.as_mut_ptr().add(2).cast()); } println!("{:?}", c);
    let mut c = [1u32, 2, 3]; unsafe { let p = c.as_mut_ptr(); ptr::swap(p.cast::<[u32; 2]>(), p.add(1).cast()); } println!("{:?}", c);
    // Moving things along with room that nobody has written to yet.
    use std::mem::MaybeUninit; let mut m: [MaybeUninit<String>; 4] = [const { MaybeUninit::uninit() }; 4]; m[0].write("a".to_string()); m[1].write("b".to_string());
    unsafe { let p = m.as_mut_ptr(); ptr::copy(p, p.add(1), 3); p.write(MaybeUninit::new("c".to_string())); ptr::copy(p.add(2), p.add(3), 1); ptr::swap(p, p.add(2)); println!("{} {} {}", m[0].assume_init_ref(), m[1].assume_init_ref(), m[2].assume_init_ref()); }
}
