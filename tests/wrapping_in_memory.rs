// A Wrapping or a Saturating is laid out as the number in it, whoever looks.
use std::mem::{self, MaybeUninit};
use std::num::{Saturating, Wrapping};
use std::slice;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct State {
    a: Wrapping<u16>,
    b: u8,
    c: Wrapping<i32>,
}

fn bytes<T>(x: &[T]) -> Vec<u8> {
    unsafe { slice::from_raw_parts(x.as_ptr() as *const u8, mem::size_of_val(x)) }.to_vec()
}

fn fill(dest: &mut [u8]) {
    for (i, b) in dest.iter_mut().enumerate() {
        *b = i as u8 + 1;
    }
}

fn main() {
    let mut a = [Wrapping(1u64), Wrapping(0x0102030405060708)];
    println!("{:?}", bytes(&a));
    println!("{:?} {:?}", bytes(&[Wrapping(-2i16)]), bytes(&[Saturating(7u32), Saturating(8)]));
    println!("{:?}", &bytes(&[Wrapping(5u128)])[..3]);
    fill(unsafe { slice::from_raw_parts_mut(a.as_mut_ptr() as *mut u8, 16) });
    println!("{:x} {:x}", a[0], a[1]);

    let plain: &mut [u64] = unsafe { &mut *(&mut a[..] as *mut [Wrapping<u64>] as *mut [u64]) };
    plain[1] = u64::MAX;
    a[1] += Wrapping(3);
    println!("{:?}", a);

    let mut v = vec![1u32, 2, 3];
    let w: &mut [Wrapping<u32>] = unsafe { slice::from_raw_parts_mut(v.as_mut_ptr() as *mut Wrapping<u32>, 3) };
    w[0] = w[0] - Wrapping(2);
    println!("{:?}", v);

    let n: u32 = unsafe { mem::transmute(Wrapping(5u32)) };
    let m: [Wrapping<u8>; 4] = unsafe { mem::transmute(0x01020304u32) };
    let k: [u16; 2] = unsafe { mem::transmute([Saturating(3u16), Saturating(4)]) };
    println!("{} {:?} {:?}", n, m, k);

    let mut s = State { a: Wrapping(1), b: 2, c: Wrapping(-1) };
    let p = &mut s as *mut State as *mut u8;
    unsafe {
        *p.add(1) = 1;
        p.add(4).write(0);
        println!("{} {} {:?}", *p, *p.add(7), s);
    }

    let mut u = MaybeUninit::<[Wrapping<u16>; 2]>::uninit();
    unsafe {
        u.as_mut_ptr().cast::<u32>().write_unaligned(0x00020001);
        println!("{:?}", u.assume_init());
    }
}
