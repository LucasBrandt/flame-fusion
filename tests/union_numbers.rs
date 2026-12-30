// Plain numbers read as other plain numbers, through unions, transmute and pointers.
#[derive(Clone, Copy)]
union U { a: [u32; 4], b: [u64; 2], c: [u128; 1], d: [i128; 1], e: [u8; 16], f: [i64; 2] }
fn main() {
    more();
    let u = U { a: [1, u32::MAX, 0x80000001, 0xF0000002] };
    unsafe {
        println!("{:x?} {:x?} {:?} {:?} {:?}", u.b, u.c, u.d, u.e, u.f);
        let v = U { d: [-5] };
        println!("{:?} {:?} {:?} {:?} {:?}", v.a, v.b, v.c, v.d, v.f);
        let w = U { c: [u.c[0] ^ v.c[0]] };
        println!("{:?} {:?}", w.a, w.d);
        let mut x = U { c: [7] };
        x.b[1] = 9;
        println!("{:?} {:?} {:?}", x.c, x.a, x.d);
    }
}
#[repr(C)] #[derive(Clone, Copy, Debug)] struct S([u32; 4]);
#[repr(C)] #[derive(Clone, Copy, Debug)] struct P { a: u16, b: u8 }
fn more() {
    unsafe {
        let s = S([1, 2, 0xffff_fffe, 4]);
        let b: [u8; 16] = std::mem::transmute(s);
        let q: [u64; 2] = std::mem::transmute(s);
        let w: [u128; 1] = std::mem::transmute(s);
        println!("{:?} {:?} {:?}", b, q, w);
        let mut v = vec![9u8; 24];
        v[4..20].as_mut_ptr().cast::<[u8; 16]>().write(std::mem::transmute(s));
        println!("{:?}", v);
        let mut u = vec![0u32; 6];
        (u.as_mut_ptr().add(1) as *mut u8).cast::<[u8; 8]>().write_unaligned([1, 2, 3, 4, 5, 6, 7, 255]);
        (u.as_mut_ptr() as *mut u8).add(13).cast::<[u8; 2]>().write_unaligned([1, 2]);
        println!("{:x?}", u);
        let mut i = [0i16; 4];
        *(i.as_mut_ptr() as *mut [u8; 4]) = [255, 255, 0, 128];
        println!("{:?}", i);
        let mut d: std::collections::VecDeque<u8> = (0..8).collect();
        d.rotate_left(3); d.push_front(77);
        println!("{:?} {:?}", d, std::mem::size_of::<P>());
    }
}
