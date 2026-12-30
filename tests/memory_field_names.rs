use std::ptr::addr_of_mut;
#[repr(C)] #[derive(Clone, Debug)]
struct P { mem: i32, part: i32, mems: i32, through: i32, shared: i32, discr: i32, held: i32, kind: i32, cleanup: i32, buffer: i32 }
#[derive(Clone, Debug)]
#[repr(C)]
struct W { mem: P, part: P, through: Box<P>, mems: Vec<i32> }
fn p(n: i32) -> P { P { mem: n, part: n + 1, mems: n + 2, through: n + 3, shared: n + 4, discr: n + 5, held: n + 6, kind: n + 7, cleanup: n + 8, buffer: n + 9 } }
#[repr(C)] #[derive(Clone, Debug, PartialEq)]
struct Q { raw: i32, v: i32, copy: i32, field: i32, owner: i32, load: i32, store: i32, lent: i32, on_copy: i32, ref_at: i32, cells: i32, bytes: i32, slots: i32, size: i32, frozen: i32, swap_with: i32, mem_: i32 }
#[repr(C)] struct H { a: u32, q: Q }
fn two() {
    let mut h = H { a: 1, q: Q { raw: 1, v: 2, copy: 3, field: 4, owner: 5, load: 6, store: 7, lent: 8, on_copy: 9, ref_at: 10, cells: 11, bytes: 12, slots: 13, size: 14, frozen: 15, swap_with: 16, mem_: 17 } };
    let p = &mut h as *mut H;
    unsafe {
        let i = p as *mut i32;
        for k in 1..18 { *i.add(k) += k as i32; }
        let q = &mut *(i.add(1) as *mut Q);
        q.raw += 100; q.v += q.copy; q.owner += q.field; q.load -= q.store;
        let z = q.clone();
        println!("{:?} {}", q, z == *q);
        let b = i as *mut [i32; 18];
        let r = &mut *(b as *mut H);
        r.q.raw = 3; r.q.mem_ += 1; r.a = 5;
        println!("{:?}", *b);
    }
    println!("{:?} {}", h.q, h.a);
}
fn main() {
    keys();
    two();
    let mut w = W { mem: p(0), part: p(10), through: Box::new(p(20)), mems: vec![1] };
    let q = addr_of_mut!(w);
    unsafe {
        let a = addr_of_mut!((*q).mem);
        let b = addr_of_mut!((*q).part);
        (*a).part = 5;
        (*b).mem = 6;
        *(a as *mut i32) = 9;
        *addr_of_mut!((*b).through) += 1;
        println!("{} {}", b as usize - a as usize, std::mem::size_of::<W>());
        println!("{:?}", *q);
        std::ptr::swap(a, b);
        let c = (*q).clone();
        println!("{:?} {:?}", *q, c);
        let bx: *mut P = &mut *(*q).through;
        (*bx).mem = 77;
        *(bx as *mut i32).add(1) = 78;
    }
    println!("{:?}", w);
    let e = E::A { mem: 1, part: 2, discr: 3, shared: 4, through: 5 };
    let r = &e as *const E;
    println!("{:?} {:?}", unsafe { &*r }, unsafe { std::ptr::read(r) });
}
#[derive(Clone, Debug)]
enum E { A { mem: u8, part: u16, discr: u32, shared: u64, through: u8 }, #[allow(dead_code)] B }
#[derive(Debug, Clone)]
enum Key { Memo { memo: i32, member: String }, Part { part: u8 }, None }
fn keys() {
    let mut k = Key::Memo { memo: 1, member: "a".to_string() };
    let set = |k: &mut Key, n: i32| *k = Key::Memo { memo: n, member: n.to_string() };
    set(&mut k, 7);
    println!("{:?}", k);
    let mut list = vec![k.clone(), Key::Part { part: 3 }];
    for x in &mut list { *x = match x { Key::Memo { memo, .. } => Key::Part { part: *memo as u8 }, Key::Part { part } => Key::Memo { memo: *part as i32, member: String::new() }, Key::None => Key::None }; }
    println!("{:?}", list);
}
