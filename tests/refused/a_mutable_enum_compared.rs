// refused: where that is a cell
#[derive(Debug)] enum E { A, B(i32), C }
impl E { fn n(&self) -> i32 { match self { E::A => 0, E::B(n) => *n, E::C => 1 } } }
impl PartialEq for &mut E { fn eq(&self, o: &Self) -> bool { self.n() == o.n() } }
struct S(i32);
impl PartialEq for &mut S { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
fn main() {
    let (mut a, mut b, mut c) = (E::A, E::B(1), E::C);
    println!("{} {}", &mut a == &mut b, &mut b == &mut c);
    println!("{}", Some(&mut b) == Some(&mut c));
    println!("{}", vec![&mut b] == vec![&mut c]);
    let (mut s, mut t) = (S(1), S(1));
    println!("{} {}", &mut s == &mut t, Some(&mut s) == Some(&mut t));
}
