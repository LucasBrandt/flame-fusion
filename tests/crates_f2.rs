use std::cmp::Ordering; use std::hash::{Hash, Hasher}; use std::collections::HashSet;
#[derive(Debug)] struct By(Vec<u8>);
impl std::ops::Deref for By { type Target = [u8]; fn deref(&self) -> &[u8] { &self.0 } }
impl PartialEq for By { fn eq(&self, o: &By) -> bool { self.0 == o.0 } } impl PartialEq<str> for By { fn eq(&self, o: &str) -> bool { &**self == o.as_bytes() } } impl PartialEq<By> for [u8] { fn eq(&self, o: &By) -> bool { *self == **o } }
impl PartialOrd<By> for By { fn partial_cmp(&self, o: &By) -> Option<Ordering> { (**self).partial_cmp(&**o) } }
impl PartialOrd<str> for By { fn partial_cmp(&self, o: &str) -> Option<Ordering> { (**self).partial_cmp(o.as_bytes()) } }
impl PartialOrd<By> for [u8] { fn partial_cmp(&self, o: &By) -> Option<Ordering> { <[u8] as PartialOrd<[u8]>>::partial_cmp(self, o) } }
trait Idx: Copy { fn new(x: usize) -> Self; fn index(&self) -> usize; } impl Idx for u32 { fn new(x: usize) -> Self { x as u32 } fn index(&self) -> usize { *self as usize } }
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)] struct Node<Ix>(Ix); impl<Ix: Idx> Node<Ix> { fn index(self) -> usize { self.0.index() } } impl<Ix: Idx> From<Ix> for Node<Ix> { fn from(i: Ix) -> Self { Node(i) } }
fn edge<I: Into<Node<Ix>>, J: Into<Node<Ix>>, Ix: Idx + Ord>(a: I, b: J) -> usize { let (s, t) = (a.into(), b.into()); let nx = std::cmp::max(s, t); nx.index() }
struct F(f32); impl Hash for F { fn hash<H: Hasher>(&self, h: &mut H) { self.0.to_bits().hash(h) } }
fn main() {
    let (a, b) = (By(vec![1, 2]), By(b"ab".to_vec())); println!("{:?} {:?} {:?} {}", a.partial_cmp(&b), b.partial_cmp("ab"), a[..].partial_cmp(&b), b == *"ab"); println!("{:?}", [1u8, 2][..].partial_cmp(&[1u8][..]));
    println!("{}", edge(Node(3u32), Node(7u32))); println!("{}", edge::<_, _, u32>(5, 2)); println!("{}", Ord::max(3usize, 4)); println!("{}", usize::max(3, 4)); let c = [0u8; 4].chunks_exact(3).remainder().len(); println!("{}", c);
}
