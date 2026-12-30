// Structs that are nothing but one number, where the memory they are in is a row of such numbers: written
// by write_bytes, read whole, changed in place, looked at as numbers and the other way round.
use std::alloc::{alloc, dealloc, Layout};

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(transparent)]
struct Tag(u8);

impl Tag {
    const EMPTY: Tag = Tag(0xff);
    fn bump(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Weight {
    grams: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct Id(u32);

#[derive(Clone, Copy, Debug)]
struct Wrapped(Tag);

fn tags(n: usize) {
    unsafe {
        let layout = Layout::array::<Tag>(n).unwrap();
        let p = alloc(layout) as *mut Tag;
        p.write_bytes(0xff, n);
        *p.add(3) = Tag(7);
        p.add(5).write(Tag(9));
        let before = *p.add(3);
        (*p.add(3)).bump();
        println!("{:?} {:?} {:?}", before, *p.add(3), p.add(4).read() == Tag::EMPTY);
        // One that is copied out is on its own.
        let mut mine = *p.add(5);
        mine.bump();
        println!("{:?} {:?}", mine, *p.add(5));
        // Two ways to the same one.
        let there = &mut *p.add(6);
        there.bump();
        there.0 += 40;
        println!("{} {:?}", *(p.add(6) as *const u8), *p.add(6));
        *(p as *mut u8).add(6) = 77;
        println!("{:?}", *p.add(6));
        let old = std::mem::replace(&mut *p.add(7), Tag(1));
        println!("{:?} {:?}", old, *p.add(7));
        std::ptr::swap(p.add(5), p.add(7));
        let bytes = std::slice::from_raw_parts(p as *const u8, 10);
        println!("{:?}", bytes);
        let all = std::slice::from_raw_parts_mut(p, n);
        all[n - 1] = Tag(33);
        for t in all.iter_mut().take(2) {
            t.bump();
        }
        println!("{:?} {}", *p.add(n - 1), all.iter().filter(|t| **t == Tag::EMPTY).count());
        println!("{:x}", (p.add(4) as *const u32).read_unaligned());
        (p.add(8) as *mut u32).write_unaligned(0x0403_0201);
        println!("{:?} {:?}", *p.add(8), *p.add(11));
        p.copy_to(p.add(12), 4);
        p.write_bytes(0, 4);
        println!("{:?} {:?} {:?}", *p, *p.add(12), *p.add(15));
        println!("{:?}", *(p.add(3) as *const Wrapped));
        dealloc(p as *mut u8, layout);
    }
}

fn others() {
    let mut numbers = [1.5f32, 2.5, -0.0, f32::INFINITY];
    let mut ids = vec![1u32, 2, 3, u32::MAX];
    unsafe {
        let w = numbers.as_mut_ptr() as *mut Weight;
        let first = *w;
        *w.add(1) = Weight { grams: 9.25 };
        *w = Weight { grams: 4.0 };
        println!("{:?} {:?} {:?}", first, w.read(), w.add(2).read());
        let i = ids.as_mut_ptr() as *mut Id;
        *i.add(2) = Id(30);
        let copy = i.add(3).read();
        *i.add(3) = Id(copy.0 - 5);
        println!("{:?} {:?} {:?}", copy, i.add(3).read(), i.read());
    }
    println!("{:?} {:?}", numbers, ids);
}

// One long row next to many small things in the same piece of memory.
fn mixed() {
    unsafe {
        let layout = Layout::from_size_align(6000, 8).unwrap();
        let p = alloc(layout);
        for i in 0..100usize {
            (p as *mut u64).add(i).write(i as u64 * 3);
        }
        p.add(800).write_bytes(0xee, 5000);
        for i in 0..20usize {
            *p.add(800 + 200 * i) = i as u8;
        }
        (p.add(5800) as *mut u16).write(515);
        println!("{} {}", *(p as *const u64).add(99), (p.add(1200) as *const u32).read());
        p.copy_to(p.add(3), 1000);
        println!("{} {}", (p.add(3) as *const u64).read_unaligned(), (p.add(3 + 8 * 7) as *const u64).read_unaligned());
        let sum: u64 = (0..5802).map(|i| *p.add(i) as u64).sum();
        println!("{} {}", sum, *(p.add(5800) as *const u16));
        dealloc(p, layout);
    }
}

fn main() {
    tags(40);
    tags(3000);
    others();
    mixed();
}
