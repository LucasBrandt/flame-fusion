// `&mut` to numbers and enums in a program that also looks at memory: of some types somebody asks where they are, of
// others nobody does, and changes arrive either way. And integers read as integers of another size.
use std::mem::transmute;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Four([u32; 4]);
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Mixed { a: u16, b: [u8; 2], c: u32, d: [Pair; 2] }
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Pair(i16, i16);
#[derive(Clone, Copy)]
#[repr(C)]
union Words { d: [u32; 4], q: [u64; 2], b: [u8; 16] }

struct Holder<'a> { top: Option<&'a i16>, seen: i16, places: [i16; 3], count: u32 }

fn bump(x: &mut i16) { *x += 1; }
fn put<'a>(o: &mut Option<&'a i16>, x: &'a i16) -> bool { o.replace(x).is_some() }
fn write_through(p: *mut u32) { unsafe { *p += 100 } }

impl<'a> Holder<'a> {
    fn next(&mut self) -> Option<&'a i16> {
        match self.top {
            None => None,
            ref mut some => some.take(),
        }
    }
    fn bump_all(&mut self) {
        bump(&mut self.seen);
        for i in 0..3 {
            bump(&mut self.places[i]);
        }
        write_through(&mut self.count);
        let r = &mut self.count;
        let again = &mut *r;
        *again += 1;
        write_through(again);
    }
}

fn main() {
    let (one, two) = (1i16, 2i16);
    let mut h = Holder { top: None, seen: 5, places: [1, 2, 3], count: 7 };
    println!("{:?} {}", h.next(), put(&mut h.top, &one));
    println!("{} {:?} {:?}", put(&mut h.top, &two), h.next(), h.next());
    h.bump_all();
    println!("{} {:?} {}", h.seen, h.places, h.count);
    let mut n = 3i16;
    let r = &mut n;
    bump(r);
    bump(&mut *r);
    println!("{n}");
    let at = &mut h.count as *mut u32 as usize;
    println!("{}", at == &h.count as *const u32 as usize);

    let four = Four([1, 0x0203_0405, u32::MAX, 0]);
    let bytes: [u8; 16] = unsafe { transmute(four) };
    println!("{:?} {:?}", bytes, unsafe { transmute::<[u8; 16], Four>(bytes) } == four);
    let mixed: Mixed = unsafe { transmute(four) };
    println!("{:?} {:?}", mixed, unsafe { transmute::<Mixed, [u16; 8]>(mixed) });
    let mut u = Words { d: four.0 };
    let q = unsafe { u.q };
    u.q = [q[1], q[0] ^ 1];
    let (mut d, b) = unsafe { (u.d, u.b) };
    let copy = d;
    d[0] = 9;
    println!("{:?} {:?} {:?} {:?}", q, d, copy, b);

    let mut words = [0u32; 8];
    let all = unsafe { std::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u8, 32) };
    for (i, part) in all.chunks_exact_mut(16).enumerate() {
        let mut four = four;
        four.0[i] = 77;
        unsafe { *(part.as_mut_ptr() as *mut [u8; 16]) = transmute(four) };
    }
    println!("{:?}", words);
    println!("{} {} {}", u64::from(d[0]) << 40, u32::from('x'), i32::from(true));
}
