use std::sync::atomic::*;
fn at<T>(p: *mut T) -> u32 { let a: &AtomicU32; a = unsafe { &*(p as *const _ as *const _) }; a.fetch_add(1, Ordering::SeqCst); a.load(Ordering::SeqCst) }
struct En { a: u8, b: i32 }
fn bucket<T>(n: usize) -> *mut En { Box::into_raw((0..n).map(|i| En { a: i as u8, b: 5 }).collect()) as *mut _ }
fn main() {
    let mut x = 5i32;
    println!("{}", at(&mut x));
    println!("{}", at(&mut x));
    let y = &mut x as *mut i32 as *mut _;
    let z: *mut i32 = y;
    println!("{}", unsafe { *z });
    let q = &x as *const _;
    println!("{}", unsafe { *q } + 1);
    let b = bucket::<()>(3);
    println!("{}", unsafe { (*b.add(2)).a as i32 + (*b).b });
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(b, 3)) });
    let s: Box<[i32]> = (0..3).collect();
    println!("{:?}", s);
}
