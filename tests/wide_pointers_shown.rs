// Pointers with a length or a vtable, printed.
use std::fmt::Debug; use std::rc::Rc;
fn t(s: String) -> String { let mut o = String::new(); let mut it = s.chars().peekable(); while let Some(c) = it.next() { if c == '0' && it.peek() == Some(&'x') { it.next(); while it.peek().map_or(false, |c| c.is_ascii_hexdigit()) { it.next(); } o.push('#'); } else { o.push(c); } } o }
fn main() {
    let v = vec![1, 2, 3]; let s: &[i32] = &v; #[derive(Debug)] struct S(u8); let q = S(1); let d: &dyn Debug = &q; let b: Box<dyn Debug> = Box::new(S(5)); let r: Rc<[i32]> = Rc::from(vec![1]); let x = "héy"; let n = std::ptr::NonNull::from(s);
    println!("{}", t(format!("{:p} {:p} {:p} {:p} {:p} {:p} {:p}", s, d, b, r, x, &v, n)));
    println!("{}", t(format!("{:?} {:?} {:?} {:?} {:?}", s as *const [i32], d as *const dyn Debug, x as *const str, n, &v as *const Vec<i32>)));
    println!("{}", t(format!("{:#?}", s as *const [i32]))); println!("{}", t(format!("{:#?}", d as *const dyn Debug)));
    println!("[{:>5}] [{:05p}]", t(format!("{:p}", s)), 5 as *const u8);
    let z = std::ptr::slice_from_raw_parts(std::ptr::null::<u8>(), 3); println!("{:?} {:20p}|{:#p}", z, z, z);
    println!("{:?}", Some(z)); println!("{:#?}", (z, 1));
}
