// Unions, transmute and bytes seen through casts.
use std::mem::{self, size_of, transmute, transmute_copy, ManuallyDrop, MaybeUninit};
use std::slice;

#[repr(C)]
union Num { i: i32, u: u32, f: f32, b: [u8; 4], h: Halves }
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Halves { lo: u16, hi: u16 }
#[repr(C)]
#[derive(Clone, Copy)]
union Value { int: i64, num: f64, flag: bool, ptr: *const u8 }
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag { Int, Num, Flag }
#[derive(Clone, Copy)]
struct Tagged { tag: Tag, value: Value }
impl std::fmt::Display for Tagged {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        unsafe { match self.tag { Tag::Int => write!(f, "{}", self.value.int), Tag::Num => write!(f, "{:.2}", self.value.num), Tag::Flag => write!(f, "{}", self.value.flag) } }
    }
}
union Slot { text: ManuallyDrop<String>, small: [u8; 3] }
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Pixel { r: u8, g: u8, b: u8, a: u8 }
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Wire { kind: u8, len: u32, sum: u16 }
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
struct Id(u32);
#[repr(i8)]
#[derive(Clone, Copy, Debug)]
enum Dir { Down = -1, Flat, Up }
fn bytes_of<T: Copy>(x: &T) -> &[u8] { unsafe { slice::from_raw_parts(x as *const T as *const u8, size_of::<T>()) } }
fn fast_inverse_sqrt(x: f32) -> f32 {
    let i = 0x5f3759df - (unsafe { *(&x as *const f32 as *const i32) } >> 1);
    let y = unsafe { *(&i as *const i32 as *const f32) };
    y * (1.5 - 0.5 * x * y * y)
}
fn main() {
    let mut n = Num { f: 1.0 };
    unsafe {
        println!("{:#x} {} {:?} {:?}", n.u, n.i, n.b, n.h);
        n.b[3] = 0x40;
        println!("{} {:?}", n.f, n.h);
        n.h.lo = 0xffff;
        n.h.hi = 0xffff;
        println!("{} {}", n.i, n.f.is_nan());
        let r = &mut n.u;
        *r = 0x01020304;
        println!("{:?} {}", n.b, size_of::<Num>());
        match n { Num { u: 1 } => println!("one"), Num { b } => println!("bytes {:?}", b) }
    }
    let all = [Tagged { tag: Tag::Int, value: Value { int: -7 } }, Tagged { tag: Tag::Num, value: Value { num: 2.5 } }, Tagged { tag: Tag::Flag, value: Value { flag: true } }];
    for t in &all { print!("{t} "); }
    let mut t = all[0];
    t.value.num = 0.5;
    println!("{:#x} {}", unsafe { t.value.int }, all[0]);
    let mut s = Slot { text: ManuallyDrop::new("héllo".to_string()) };
    unsafe {
        (*s.text).push('!');
        println!("{} {}", *s.text, s.text.len());
        ManuallyDrop::drop(&mut s.text);
    }
    s.small = [1, 2, 3];
    println!("{:?}", unsafe { s.small });

    let px = Pixel { r: 1, g: 2, b: 3, a: 255 };
    println!("{:#010x} {:?}", unsafe { transmute::<Pixel, u32>(px) }, unsafe { transmute::<u32, Pixel>(0x11223344) });
    let words = [0x01020304u32, 0xdeadbeef];
    let pixels: [Pixel; 2] = unsafe { transmute(words) };
    println!("{:?}", pixels);
    println!("{:?} {:?}", bytes_of(&words), bytes_of(&1.5f64));
    println!("{:?}", bytes_of(&px));
    let mut image = vec![Pixel::default(); 3];
    let raw: &mut [u8] = unsafe { slice::from_raw_parts_mut(image.as_mut_ptr() as *mut u8, image.len() * size_of::<Pixel>()) };
    for (i, b) in raw.iter_mut().enumerate() { *b = i as u8; }
    raw[4] = 99;
    println!("{:?} {}", image[1], raw.len());
    let w = Wire { kind: 1, len: 0x0a0b0c0d, sum: 7 };
    println!("{:?} {}", unsafe { transmute::<Wire, [u8; 7]>(w) }, { w.len });
    println!("{:?} {:?}", unsafe { transmute::<i8, Dir>(1) }, unsafe { transmute::<Dir, u8>(Dir::Down) });
    println!("{:?} {}", unsafe { transmute::<u32, Id>(9) }, unsafe { mem::transmute::<Id, u32>(Id(8)) });
    println!("{:?} {:?}", unsafe { transmute::<Option<bool>, u8>(None) }, unsafe { transmute::<u8, Option<bool>>(1) });
    println!("{:?}", unsafe { transmute::<Option<char>, u32>(None) });
    println!("{:?} {:?}", unsafe { transmute::<char, u32>('é') }, unsafe { transmute::<[u8; 4], char>([0x41, 0, 0, 0]) });
    println!("{:?}", unsafe { transmute::<(u8, u8, u16), [u16; 2]>((1, 2, 3)) }[1]);
    let f: fn(i32) -> i32 = unsafe { transmute(double as *const ()) };
    println!("{} {}", f(21), unsafe { transmute_copy::<[u8; 4], u16>(&[1, 2, 3, 4]) });
    println!("{:.4}", fast_inverse_sqrt(4.0));
    let z: Pixel = unsafe { mem::zeroed() };
    let zs: (u32, [bool; 2], Option<&u8>) = unsafe { mem::zeroed() };
    println!("{:?} {:?}", z, zs);
    let data = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    let (a, b, c) = unsafe { data.align_to::<u16>() };
    println!("{} {} {}", a.len() + b.len() * 2 + c.len(), b.len() >= 3, a.iter().chain(c).count() < 4);
    let mut arr: [MaybeUninit<String>; 3] = unsafe { MaybeUninit::uninit().assume_init() };
    for (i, x) in arr.iter_mut().enumerate() { x.write(format!("s{i}")); }
    let arr: [String; 3] = unsafe { transmute(arr) };
    println!("{:?}", arr);
    let text: &str = unsafe { transmute::<&[u8], &str>(b"bytes") };
    let (ptr, len): (usize, usize) = unsafe { transmute(text) };
    println!("{} {} {}", text, len, ptr != 0);
    let boxed: Box<[u16]> = vec![1, 2, 3].into_boxed_slice();
    let raw = Box::into_raw(boxed);
    unsafe { (*raw)[1] = 20; println!("{:?} {}", Box::from_raw(raw), 0); }
    let v = vec![1u32, 2, 3];
    let mut v = ManuallyDrop::new(v);
    let back = unsafe { Vec::from_raw_parts(v.as_mut_ptr() as *mut i32, v.len(), v.capacity()) };
    println!("{:?}", back);
}
fn double(x: i32) -> i32 { x * 2 }
