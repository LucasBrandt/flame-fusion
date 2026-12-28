use std::panic::catch_unwind;
fn main() {
    let v = vec![1, 2, 3];
    let i = v.len() - 3;
    let r = catch_unwind(|| { let v = vec![1]; v[(i as u64).wrapping_sub(1) as usize] });
    println!("{}", r.is_err());
    println!("{:?} {:?}", v.get(i.wrapping_sub(1)), v.get(i.wrapping_sub(1)..));
    let mut w = vec![1, 2];
    let r = catch_unwind(std::panic::AssertUnwindSafe(|| { w[i.wrapping_sub(1)] = 3; }));
    println!("{}", r.is_err());
}
