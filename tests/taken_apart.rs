#[derive(Debug, Default)] struct P { x: i32, y: String, z: [u8; 2] }
struct T(i32, L); struct L(u32); impl Drop for L { fn drop(&mut self) { print!("d{} ", self.0); } }
enum E { A(i32), } mod m { pub struct Q<T>(pub T, pub T); }
fn main() {
    let (mut a, mut b, mut c); let mut v = vec![1, 2, 3]; let mut p = P::default();
    (a, (b, c)) = (1, (2, 3)); println!("{a} {b} {c}");
    [a, _, c] = [4, 5, 6]; println!("{a} {b} {c}");
    [v[0], .., p.x] = [7, 8, 9, 10]; println!("{v:?} {p:?}");
    P { x: b, y: p.y, .. } = P { x: 3, y: "k".into(), z: [1, 2] }; println!("{b} {p:?}");
    let y; P { y, .. } = P { x: 3, y: "k".into(), z: [1, 2] }; println!("{y}");
    m::Q(a, b) = m::Q(b, a); println!("{a} {b}");
    let mut l = L(1); let i = 0; T(v[i], l) = T(5, L(2)); println!("{v:?} {}", l.0);
    T(_, l) = T(5, L(3)); print!("| "); (_, l) = (L(9), L(4)); print!("| "); (_, _) = (L(6), L(7)); print!("| ");
    E::A(a) = E::A(11); println!("{a}");
    let mut n = [1, 2, 3, 4]; (n[0], n[3]) = (n[3], n[0]); [n[1], n[2]] = [n[2], n[1]]; println!("{n:?}");
    (a, ..) = (1, "x", 2.0); (.., b) = (1, "x", 2); println!("{a} {b}");
    let mut s = (1, 2); (s.0, s.1) = (s.1, s.0 + s.1); println!("{s:?}");
}
