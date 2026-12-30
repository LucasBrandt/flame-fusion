trait Ser { fn ser(self) -> String; fn twice(self) -> String where Self: Sized + Copy { format!("{}{}", self.ser(), self.ser()) } }
#[derive(Clone, Debug)] enum V { N, I(i64), L(Vec<V>) }
#[derive(Clone, Debug)] enum G<T> { A(T), B }
impl Ser for &V { fn ser(self) -> String { match self { V::N => "n".into(), V::I(i) => i.to_string(), V::L(l) => l.iter().map(|v| v.ser()).collect() } } }
impl<T: Copy> Ser for &G<T> where T: Into<i64> { fn ser(self) -> String { match self { G::A(t) => { let i: i64 = (*t).into(); format!("g{i}") } G::B => "b".into() } } }
fn go<T>(l: &[T]) -> String where for<'a> &'a T: Ser { l.iter().map(|x| x.twice()).collect() }
fn main() {
    let mut l = vec![V::N, V::I(3), V::L(vec![V::I(1), V::N])];
    let p = &mut l[1] as *mut V; unsafe { *p = V::I(9); println!("{:?}", *p.sub(1)); }
    println!("{} {}", go(&l), (&l[1]).twice());
    println!("{} {}", go(&[G::A(3i32), G::B]), go(&[G::A(4u8)]));
}
