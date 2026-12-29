// The same bytes as arrays of different numbers, back and forth, as vector code does it.
#[derive(Clone, Copy)]
#[repr(C)]
union Lanes {
    d: [u32; 4],
    q: [u64; 2],
    b: [u8; 16],
    s: [i16; 8],
    f: [f64; 2],
    o: u128,
}

fn main() {
    let mut v = Lanes { d: [1, 0xffff_ffff, 0x8000_0000, 4] };
    let copy = v;
    unsafe {
        println!("{:x?} {:x?} {:?}", v.q, v.b, v.s);
        v.q[1] = 0x0102_0304_0506_0708;
        println!("{:x?} {:x}", v.d, v.o);
        println!("{:x?} {:x?}", copy.d, copy.q);

        // Through pointers, with looks at it as something else in between.
        let p = std::ptr::addr_of_mut!(v.d) as *mut u32;
        *p.add(1) = 7;
        println!("{:x?}", v.q);
        *p.add(2) = 9;
        println!("{:x?} {:x?}", v.b, v.q);

        v.f = [1.5, -0.0];
        println!("{:x?} {:?}", v.q, v.s);
        v.b[7] = 0xff;
        println!("{:?} {:?}", v.f[0].is_nan(), v.f[1]);
        let d = &mut v.d;
        d.rotate_left(1);
        d[0] ^= 1;
        println!("{:x?}", v.q);
    }

    let mut words = [0u32; 12];
    let (head, tail) = words.split_at_mut(8);
    for (i, four) in head.chunks_exact_mut(4).enumerate() {
        four[1..3].copy_from_slice(&[i as u32 + 1; 2]);
        for x in &mut four[3..] {
            *x = 9;
        }
    }
    tail[..=1][1] = 5;
    println!("{words:?}");
    let caught = std::panic::catch_unwind(|| {
        let mut words = [0u32; 12];
        let n = words.len();
        let (_, tail) = words.split_at_mut(8);
        tail[2..n][0] = 1;
    });
    println!("{}", caught.unwrap_err().downcast_ref::<String>().unwrap());
}
