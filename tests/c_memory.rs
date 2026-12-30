use std::ffi::c_void;
extern "C" { fn malloc(n: usize) -> *mut c_void; fn calloc(n: usize, k: usize) -> *mut c_void; fn free(p: *mut c_void); fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void; }
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct S { x: i32, y: u8, z: [u16; 3] }
#[repr(C)]
struct Node { v: i64, next: *mut Node }
fn bump(s: &mut S) { s.x += 1; s.z[1] = 9; }
fn main() {
    unsafe {
        let p = malloc(std::mem::size_of::<S>()) as *mut S;
        p.write(S { x: 1, y: 2, z: [3, 4, 5] });
        let r = &mut *p;
        r.x = 5;
        println!("{:?}", *p);
        bump(r);
        bump(&mut *p);
        println!("{:?}", *p);
        (*p).z[2] += 1;
        let q = &mut (*p).z;
        q[0] = 77;
        println!("{:?}", *p);
        for i in q.iter_mut() { *i += 1; }
        println!("{:?}", *p);
        let shared = &*p;
        (*p).y = 40;
        memset(p as *mut c_void, 0, 4);
        println!("{} {}", shared.y, shared.x);
        free(p as *mut c_void);
        let list = calloc(4, 4) as *mut u32;
        let s = std::slice::from_raw_parts_mut(list, 4);
        s[2] = 6;
        println!("{:?} {}", s, *list.add(2));
        s.swap(0, 2);
        println!("{:?} {}", s, *list);
        free(list.cast());
        let mut head: *mut Node = std::ptr::null_mut();
        for i in 0..4 { let n = malloc(16) as *mut Node; n.write(Node { v: i, next: head }); head = n; }
        let mut at = head;
        while !at.is_null() { let n = &mut *at; n.v *= 10; at = n.next; }
        let mut at = head;
        while !at.is_null() { print!("{} ", (*at).v); let next = (*at).next; free(at.cast()); at = next; }
        println!();
        let r: &mut S = std::mem::transmute(malloc(12));
        *r = S { x: 8, y: 8, z: [8; 3] };
        println!("{:?}", r);
        free(r as *mut S as *mut c_void);
    }
}
