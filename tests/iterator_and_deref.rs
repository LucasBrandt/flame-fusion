use std::ops::*;
#[derive(Clone, Debug)]
struct L(Vec<u8>, u8);
impl Iterator for L {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.1 == 0 {
            None
        } else {
            self.1 -= 1;
            Some(self.1)
        }
    }
}
impl Deref for L {
    type Target = Vec<u8>;
    fn deref(&self) -> &Vec<u8> {
        &self.0
    }
}
impl DerefMut for L {
    fn deref_mut(&mut self) -> &mut Vec<u8> {
        &mut self.0
    }
}
trait Q {
    fn last(&self) -> &'static str {
        "Q"
    }
    fn cmp(&self, _: &Self) -> &'static str {
        "Q"
    }
}
impl Q for L {}
impl Q for u8 {}
fn a<T: Iterator<Item = u8> + Deref<Target = Vec<u8>>>(t: T) {
    println!("{:?} {}", t.iter().next(), t.iter().count());
    println!("{:?}", t.first());
    println!("{:?}", t.contains(&9));
    println!("{:?}", t.last());
}
fn b<T: Iterator<Item = u8> + DerefMut<Target = Vec<u8>>>(mut t: T) {
    t.iter_mut().for_each(|x| *x += 1);
    t.push(3);
    t.sort();
    t.swap(0, 1);
    println!("{:?} {:?}", *t, t.get(0));
    t.reverse();
    println!("{:?}", t.to_vec());
    println!("{:?}", t.next());
    t.clear();
    println!("{} {:?}", t.is_empty(), t.min());
}
fn c<T: Iterator<Item = u8>>(t: T) {
    println!("{:?}", t.last());
}
fn d<T: Ord>(t: T, u: T) {
    println!("{:?}", t.cmp(&u));
}
fn main() {
    a(L(vec![8, 9], 5));
    b(L(vec![8, 9], 5));
    c(L(vec![8, 9], 5));
    d(8u8, 9);
    let l = L(vec![8, 9], 5);
    println!("{:?} {:?}", l.iter().next(), l.clone().last());
}
