// Which impl it is depends on a parameter of the trait, which only what follows settles.
use std::marker::PhantomData;
trait To<T> { type Out; fn to(self) -> Self::Out; }
impl To<u8> for i32 { type Out = u8; fn to(self) -> u8 { self as u8 } }
impl To<String> for i32 { type Out = String; fn to(self) -> String { format!("s{}", self) } }
struct Tag<T>(PhantomData<T>); impl<T> Tag<T> { fn new() -> Self { Tag(PhantomData) } fn like(&self, _: &T) {} }
fn conv<T>(n: i32, _t: &Tag<T>) -> <i32 as To<T>>::Out where i32: To<T> { n.to() }
trait Pick<K> { type V; fn pick(&self, k: K) -> Self::V; }
struct S; impl Pick<u8> for S { type V = &'static str; fn pick(&self, k: u8) -> &'static str { if k > 1 { "many" } else { "one" } } }
impl Pick<char> for S { type V = Vec<char>; fn pick(&self, k: char) -> Vec<char> { vec![k; 2] } }
impl Pick<(u8, char)> for S { type V = i64; fn pick(&self, k: (u8, char)) -> i64 { k.0 as i64 + k.1 as i64 } }
fn get<K, P: Pick<K>>(p: &P, k: K) -> P::V { p.pick(k) }
fn main() {
    let t = Tag::new(); let r = conv(300, &t); t.like(&String::new()); println!("{:?}", r);
    let t = Tag::new(); let r = conv(300, &t); t.like(&1u8); println!("{:?}", r);
    println!("{:?} {:?} {:?}", get(&S, 2), get(&S, 'c'), get(&S, (1, 'a')));
    let k = Default::default(); let v = get(&S, k); let _: &char = &k; println!("{:?}", v);
    let v = S.pick('x').len() + S.pick(1u8).len(); println!("{}", v);
    let n = 7; let v = S.pick(n); println!("{}", v); let _m: u8 = n;
    let f = |k| S.pick(k); println!("{:?}", f('q'));
}
