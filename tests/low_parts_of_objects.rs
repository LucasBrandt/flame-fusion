// Bytes and parts of what lies in memory that belongs to nobody, or in a union: found by dev/fuzz raw.
#![allow(dangerous_implicit_autorefs)]
use std::alloc::{self, Layout};
use std::cell::Cell;
use std::mem::{self, MaybeUninit};
use std::ptr;
use std::slice;

#[repr(C)]
#[derive(Clone, Copy)]
union U {
    w: u32,
    f: f32,
    h: [u16; 2],
    b: [u8; 4],
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
enum E {
    A = 1,
    B = 2,
}

#[repr(C)]
#[derive(Debug, Clone, PartialEq)]
struct O {
    s: String,
    u: u64,
    l: [[u16; 2]; 3],
    e: E,
    v: Vec<u8>,
    g: (u8, i64),
}

fn new() -> O {
    O { s: "text".into(), u: 0x0102030405060708, l: [[1, 2], [3, 4], [5, 6]], e: E::A, v: vec![1], g: (3, 4) }
}

unsafe fn change(p: *mut O) {
    // A Cell over a number in there.
    println!("{:?}", (&*(&raw mut (*p).u as *const Cell<u64>)).replace(5));
    *(&raw mut (*p).e as *mut u8) = 2;
    *(&raw mut (*p).u as *mut u8).add(1) = 9;
    // Some of the bytes, from the middle of one item to the middle of another.
    (&raw mut (*p).l as *mut u8).add(3).write_bytes(7, 6);
    for b in slice::from_raw_parts_mut(&raw mut (*p).u as *mut u8, 8) {
        *b = b.wrapping_add(1);
    }
    println!("{:?} {:?}", &*p, *(&raw const (*p).l as *const [u16; 6]));
    ptr::swap(&raw mut (*p).g, &raw mut (*p).g);
    let bytes: [u8; 12] = mem::transmute((*p).l);
    println!("{:?}", bytes);
    // What is at the start of something is not all of it.
    ptr::drop_in_place(&raw mut (*p).s);
    ptr::write(&raw mut (*p).s, "other".to_string());
    println!("{:?}", mem::replace(&mut (*p).v, vec![4, 5]));
}

fn main() {
    unsafe {
        let layout = Layout::new::<O>();
        let p = alloc::alloc(layout) as *mut O;
        p.write(new());
        change(p);
        println!("{:?}", p.read());
        alloc::dealloc(p.cast(), layout);

        let mut x = MaybeUninit::<O>::uninit();
        x.write(new());
        change(x.as_mut_ptr());
        println!("{:?}", x.assume_init());

        let mut l = [new(), new()];
        change(l.as_mut_ptr().add(1));
        println!("{:?}", l);

        // The array in a union, whatever was written last.
        let mut x = [U { w: 1 }, U { f: f32::INFINITY }];
        let p = x.as_mut_ptr().add(1);
        let h = &raw mut (*p).h;
        (*h)[0] += 1;
        println!("{:x} {:x} {}", (*p).w, (*p).f.to_bits(), (*p).f.is_nan());
        (*h).swap(0, 1);
        (*p).b[2] ^= 0xff;
        println!("{:x?} {:x?}", *h, (*p).b);
        for n in (*h).iter_mut() {
            *n = n.rotate_left(4);
        }
        let U { h: [a, b] } = &mut *p;
        mem::swap(a, b);
        println!("{:x}", (*p).w);

        // An enum that lies across the borders of what the memory was made of.
        let room = Box::into_raw(vec![MaybeUninit::<u64>::uninit(); 4].into_boxed_slice());
        let bytes = room as *mut u8;
        let (a, b, c) = (bytes as *mut Option<i32>, bytes.add(12) as *mut Option<i32>, bytes.add(24) as *mut i64);
        b.write(Some(35));
        println!("{:?} {:?}", *b, *(b as *const [u32; 2]));
        c.write(87);
        a.write(Some(21));
        println!("{:?} {:?} {}", *a, *b, *c);
        *b = None;
        println!("{:?} {:?} {} {}", *a, *b, *c, *(b as *const u32));
        drop(Box::from_raw(room));
    }
    // Not every NaN is the usual one.
    let x = f32::from_bits(0x7f800001);
    println!("{:x} {:x} {:x}", x.to_bits(), (-x).to_bits(), x.abs().to_bits());
    println!("{:x?}", unsafe { mem::transmute::<[u8; 4], f32>([1, 0, 0x80, 0xff]) }.to_bits());
}
