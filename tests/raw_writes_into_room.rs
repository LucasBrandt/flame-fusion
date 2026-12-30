fn main() {
    two();
    let mut v: Vec<u8> = Vec::with_capacity(5000);
    v.push(1);
    let n = v.capacity() - 1;
    unsafe {
        let p = v.as_mut_ptr().add(1);
        std::ptr::write_bytes(p, 7, n);
        *v.as_mut_ptr().add(4999) = 9;
        v.set_len(5000);
    }
    println!("{} {} {}", v[1], v[4998], v[4999]);
    let mut w: Vec<u32> = Vec::new();
    w.reserve(3000);
    unsafe { for i in 0..3000 { w.as_mut_ptr().add(i).write(i as u32); } w.set_len(3000); }
    println!("{}", w.iter().sum::<u32>());
    let mut z: Vec<u8> = Vec::with_capacity(2000);
    unsafe { z.as_mut_ptr().add(1500).write(5); std::ptr::write_bytes(z.as_mut_ptr(), 1, 1500); z.set_len(1501); }
    println!("{}", z.iter().map(|x| *x as u32).sum::<u32>());
}
#[allow(dead_code)]
fn two() {
    let mut a: Vec<u8> = Vec::with_capacity(3000);
    let mut b: Vec<u8> = Vec::with_capacity(3000);
    a.push(1); b.push(2);
    unsafe {
        let (p, q) = (a.as_mut_ptr(), b.as_mut_ptr());
        std::hint::black_box((p as usize, q as usize));
        std::ptr::write_bytes(p, 3, 3000);
        std::ptr::write_bytes(q.add(1), 4, 2999);
        a.set_len(3000); b.set_len(3000);
    }
    println!("{} {}", a.iter().map(|x| *x as u32).sum::<u32>(), b.iter().map(|x| *x as u32).sum::<u32>());
}
