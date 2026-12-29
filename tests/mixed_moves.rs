struct L(u32);
impl Drop for L { fn drop(&mut self) { print!("d{} ", self.0); } }
fn f([a, ref mut b, ref xs @ .., ref c, d]: [L; 6]) { b.0 += 100; print!("{} {} {} {} {} ", a.0, b.0, xs.len(), c.0, d.0); }
fn g((ref a, b): (L, L), L(n): &L, (c, _): (L, L)) { print!("{} {} {} {} ", a.0, b.0, n, c.0); }
enum T { A(L, L), }
fn main() {
    { let (a, ref b) = (L(9), L(10)); let (ref c, d) = (L(11), L(12)); print!("{} {} {} {} ", a.0, b.0, c.0, d.0); } println!();
    f([L(13), L(14), L(15), L(16), L(17), L(18)]); println!();
    g((L(1), L(2)), &L(3), (L(4), L(5))); println!();
    let lam = |(a, ref b, c, ref mut d): (L, L, L, L)| { print!("{} {} {} {} ", a.0, b.0, c.0, d.0); }; lam((L(19), L(20), L(21), L(22))); println!();
    match T::A(L(1), L(2)) { T::A(ref a, b) => print!("{} {} ", a.0, b.0) } println!();
    let x = T::A(L(3), L(4)); match x { T::A(a, ref b) => print!("{} {} ", a.0, b.0) } println!();
    { let T::A(a, _) = T::A(L(5), L(6)); print!("{} ", a.0); } println!();
    { let T::A(ref a, b) = T::A(L(5), L(6)); print!("{} {} ", a.0, b.0); } println!();
    for (i, ref l) in [(1, L(1)), (2, L(2))] { print!("{} {} ", i, l.0); } println!();
    for (ref a, b) in vec![(L(1), L(2)), (L(3), L(4))] { print!("{} {} ", a.0, b.0); } println!();
}
