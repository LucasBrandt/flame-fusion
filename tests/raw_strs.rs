use std::cell::UnsafeCell;
fn main() {
    let mut buf = String::with_capacity(64);
    buf.push_str("hello");
    let hello: &str = unsafe { &*(buf.as_str() as *const _) };
    let p: *const str = buf.as_str();
    let r: *const str = &buf[1..3];
    buf.push_str(" world");
    println!("{hello} {} {} {}", hello.len(), unsafe { &*p }, unsafe { (&*r).len() });
    let mut v = Vec::with_capacity(16);
    v.extend([1, 2, 3]);
    let s: &[i32] = unsafe { &*(v.as_slice() as *const _) };
    let q: *const [i32] = &v[..];
    v.push(4);
    v[0] = 7;
    println!("{:?} {} {:?}", s, s.len(), unsafe { &*q });
    v.truncate(2);
    println!("{:?} {}", unsafe { (&*q).len() }, unsafe { (&(*q))[1] });
    v.push(8);
    println!("{:?}", s);
    let b: &[u8] = unsafe { &*(buf.as_bytes() as *const _) };
    buf.push('!');
    println!("{}", b.len());
    println!("{hello} {}", b[0]);
    let c = UnsafeCell::new([1usize, 2]);
    let e = c.get().cast::<usize>();
    let u = UnsafeCell::raw_get(e.cast::<UnsafeCell<usize>>());
    unsafe { *u += 5; *UnsafeCell::raw_get((e as *const UnsafeCell<usize>).add(1)) = 9; }
    println!("{:?}", c.into_inner());
}
