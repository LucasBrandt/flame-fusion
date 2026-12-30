use std::mem::transmute;
fn show(p: *const i32) -> i32 { unsafe { *p } }
fn set(p: *mut u32, x: u32) { unsafe { *p = x } }
fn first(p: *const (i32, u8)) -> *const i32 { p as *const i32 }
unsafe fn len(s: &Vec<i32>) -> usize { s.len() }
struct Table { show: unsafe fn(*const ()) -> i32, len: unsafe fn(*const ()) -> usize }
fn main() {
    unsafe {
        let n = 70000;
        let f: fn(*const u8) -> i32 = transmute(show as fn(*const i32) -> i32);
        println!("{}", f(&n as *const i32 as *const u8));
        let mut m = 1u32;
        let g: Option<unsafe extern "C" fn(*mut u8, u32)> = transmute(Some(set as fn(*mut u32, u32)));
        g.unwrap()(&mut m as *mut u32 as *mut u8, 99999);
        println!("{m}");
        let t = Table { show: transmute(show as fn(*const i32) -> i32), len: transmute(len as unsafe fn(&Vec<i32>) -> usize) };
        println!("{} {}", (t.show)(&n as *const i32 as *const ()), (t.len)(&vec![1, 2, 3] as *const Vec<i32> as *const ()));
        let back: fn(*const i32) -> i32 = transmute(t.show);
        println!("{} {}", back(&n), back as usize == show as fn(*const i32) -> i32 as usize);
        let i = g.unwrap() as usize;
        let k: fn(*mut u8, u32) = transmute(i);
        k(&mut m as *mut u32 as *mut u8, 77777);
        println!("{m} {}", i == set as fn(*mut u32, u32) as usize);
        let h: fn(*const (i32, u8)) -> *const u8 = transmute(first as fn(*const (i32, u8)) -> *const i32);
        println!("{}", *h(&(258, 1)));
    }
}
