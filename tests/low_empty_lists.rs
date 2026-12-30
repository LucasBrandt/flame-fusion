// An empty Vec or String points nowhere, and std says where that is; once it has had room, it is elsewhere.
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let p = v.as_ptr();
    println!("{}", p == v.as_ptr());
    v.push(1);
    println!("{} {}", p == v.as_ptr(), p as usize);
    v.clear();
    println!("{}", p == v.as_ptr());
    let mut s = String::new();
    let q = s.as_ptr();
    s.push('a');
    println!("{} {}", q == s.as_ptr(), q as usize);
    s.pop();
    let mut w: Vec<u64> = Vec::new();
    let a = w.as_ptr() as usize;
    println!("{}", a);
    w.push(1);
    w.pop();
    let b = w.as_ptr();
    println!("{}", a == b as usize);
    w.shrink_to_fit();
    println!("{}", w.as_ptr() as usize);
    let e: &[u16] = &[];
    let z: Vec<u16> = Vec::new();
    println!("{}", z.as_ptr() as usize);
    let mut x: Vec<u8> = Vec::with_capacity(4);
    let c = x.as_ptr();
    x.extend([1, 2, 3]);
    println!("{}", c == x.as_ptr());
    x.clear();
    println!("{}", c == x.as_ptr());
    let y = std::mem::take(&mut x);
    println!("{} {}", c == y.as_ptr(), x.as_ptr() as usize);
    let mut g: Vec<i32> = vec![];
    let r = g.as_mut_ptr();
    g.reserve(3);
    println!("{}", r == g.as_mut_ptr());
    let bs: Box<[i32]> = Box::new([]);
    println!("{}", bs.as_ptr() as usize);
    more();
}
#[derive(Clone, Debug)]
struct Z;
pub fn more() {
    let mut z: Vec<Z> = Vec::new();
    let p = z.as_ptr();
    z.push(Z);
    println!("{} {}", p == z.as_ptr(), p as usize);
    let mut v: Vec<i32> = Vec::new();
    let p = v.as_mut_ptr();
    let s = unsafe { std::slice::from_raw_parts_mut(p, 0) };
    println!("{:?} {}", s, s.as_ptr() == p);
    let e = p.wrapping_add(v.len());
    println!("{}", e == p);
    let mut i = v.as_ptr();
    let end = unsafe { i.add(v.len()) };
    let mut n = 0;
    while i != end {
        n += 1;
        i = unsafe { i.add(1) };
    }
    println!("{}", n);
    unsafe {
        std::ptr::copy_nonoverlapping(v.as_ptr(), p, 0);
        std::ptr::drop_in_place(std::ptr::slice_from_raw_parts_mut(p, 0));
    }
    let v2 = unsafe { Vec::from_raw_parts(p, 0, 0) };
    println!("{:?}", v2);
    std::mem::forget(v2);
    let r = v.as_ptr_range();
    println!("{} {:?}", r.start == r.end, v.is_empty());
    let mut s = String::new();
    let q = s.as_mut_ptr();
    println!("{:?}", unsafe { String::from_raw_parts(q, 0, 0) });
    let m = std::mem::ManuallyDrop::new(vec![1u8; 0]);
    println!(
        "{:?} {}",
        unsafe { std::slice::from_raw_parts(m.as_ptr(), m.len()) },
        m.as_ptr().is_null()
    );
    s.push_str("ab");
    println!("{}", s.as_ptr() != q as *const u8);
}
