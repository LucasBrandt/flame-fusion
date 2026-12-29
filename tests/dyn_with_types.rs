// What a trait object says about its associated types.
trait Tree { type Value; fn current(&self) -> Self::Value; fn go(&mut self) -> bool; }
impl<T: Tree + ?Sized> Tree for Box<T> { type Value = T::Value; fn current(&self) -> Self::Value { (**self).current() } fn go(&mut self) -> bool { (**self).go() } }
struct A(u8); impl Tree for A { type Value = Vec<u8>; fn current(&self) -> Vec<u8> { vec![self.0] } fn go(&mut self) -> bool { self.0 += 1; true } }
struct B(String); impl Tree for B { type Value = String; fn current(&self) -> String { self.0.clone() } fn go(&mut self) -> bool { false } }
type Boxed<T> = Box<dyn Tree<Value = T>>;
struct Wrap<T>(Boxed<T>);
impl<T> Tree for Wrap<T> { type Value = T; fn current(&self) -> T { self.0.current() } fn go(&mut self) -> bool { self.0.go() } }
fn show<T: Tree>(t: &T) -> T::Value where T::Value: std::fmt::Debug { let v = t.current(); println!("{:?}", v); v }
fn main() {
    let mut w = Wrap(Box::new(A(3)) as Boxed<Vec<u8>>); w.go(); println!("{:?}", w.current());
    let b: Boxed<String> = Box::new(B("x".into())); println!("{}", show(&b) + "y"); println!("{}", show(&w).len());
    println!("{} {} {}", pair(&5), alike(Box::new(6)), small(&3u8));
    println!("{}", sum(&[Box::new(1u8), Box::new(2u8)]));
}
trait Pair<K> { type A; type B; fn a(&self, k: K) -> Self::A; fn b(&self) -> Self::B; }
impl Pair<u8> for i32 { type A = Option<u8>; type B = char; fn a(&self, k: u8) -> Option<u8> { Some(k) } fn b(&self) -> char { 'b' } }
fn pair(p: &dyn Pair<u8, B = char, A = Option<u8>>) -> String { let x = p.a(1).map(|x| x + 1); let y = p.b().to_ascii_uppercase(); format!("{x:?}{y}") }
fn alike(p: Box<dyn Pair<u8, A = Option<u8>, B = char>>) -> String { pair(&*p) }
trait Small: Tree<Value = u8> { fn twice(&self) -> u8 { self.current() * 2 } }
impl Tree for u8 { type Value = u8; fn current(&self) -> u8 { *self } fn go(&mut self) -> bool { false } }
impl Small for u8 {}
fn small(s: &dyn Small) -> u8 { let v = s.current(); v.pow(2) + s.twice() }
fn sum(list: &[Box<dyn Tree<Value = u8>>]) -> u32 { list.iter().map(|t| t.current() as u32).sum() }
