// Arrays of bytes laid over other numbers, to be changed.
#[repr(transparent)] struct Words([u32; 4]);
fn fill(b: &mut [u8; 16]) { for (i, x) in b.iter_mut().enumerate() { *x = i as u8; } b[0] = 9; b[4..6].copy_from_slice(&[7, 7]); }
fn sum(b: &[u8]) -> u32 { b.iter().map(|x| *x as u32).sum() }
fn main() {
    let mut w = Words([0; 4]);
    fill(unsafe { &mut *(&mut w as *mut Words as *mut [u8; 16]) });
    println!("{:x?}", w.0);
    let r = unsafe { &mut *(&mut w.0 as *mut [u32; 4] as *mut [u8; 16]) };
    r[15] = 0; r.reverse(); println!("{} {:?}", sum(r), &r[..3]);
    println!("{:x?}", w.0);
    let mut x = 0x01020304u32;
    let b = unsafe { &mut *(&mut x as *mut u32 as *mut [u8; 4]) };
    b.swap(0, 3); *b.last_mut().unwrap() += 1;
    println!("{:x}", x);
    let mut pair = (1u64, 2u64);
    let q = unsafe { &mut *(&mut pair.1 as *mut u64 as *mut [u16; 4]) };
    q[3] = 1; let c = *q; println!("{:?} {:?}", c, pair);
}
