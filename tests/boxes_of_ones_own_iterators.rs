// A Box of an iterator goes by `next` where std's does, and the iterator in it is dropped once.
struct Own { n: u32, d: u32 }
impl Drop for Own { fn drop(&mut self) { print!("~own{} ", self.d); } }
impl Iterator for Own { type Item = u32; fn next(&mut self) -> Option<u32> { if self.n == 0 { None } else { self.n -= 1; Some(self.n) } }
 fn fold<B, F: FnMut(B, u32) -> B>(mut self, init: B, mut f: F) -> B { print!("F "); let mut acc = init; while let Some(x) = self.next() { acc = f(acc, x); } acc } }
impl DoubleEndedIterator for Own { fn next_back(&mut self) -> Option<u32> { self.next() } 
 fn rfold<B, F: FnMut(B, u32) -> B>(mut self, init: B, mut f: F) -> B { print!("G "); let mut acc = init; while let Some(x) = self.next() { acc = f(acc, x); } acc } }
fn own(d: u32) -> Own { Own { n: 3, d } }
fn give<I: Iterator<Item = u32>>(i: I) -> u32 { i.fold(0, |a, b| a + b) }
fn boxed<I: Iterator<Item = u32>>(i: I) -> Box<I> { Box::new(i) }
struct Holds { it: Box<std::iter::Skip<Own>> }
fn main() {
    println!("1 {}", Box::new(own(1)).rfold(0, |a, b| a + b));
    println!("2 {}", Box::new(own(1)).fold(0, |a, b| a + b));
    println!("3 {:?}", Box::new(own(1)).rev().max());
    println!("4 {:?}", Box::new(own(1)).max());
    println!("5 {:?}", Box::new(own(1).map(|x| x + 1)).max());
    println!("6 {:?}", Box::new(own(1).map(|x| x + 1)).map(|x| x + 1).max());
    println!("7 {:?}", vec![Box::new(own(1).map(|x| x + 1))].into_iter().flatten().max());
    let b: Box<_> = Box::new(own(1).map(|x| x + 1)); println!("8 {:?}", b.max());
    let b: Box<_> = Box::new(own(1).map(|x| x + 1)); for x in b { print!("{x} "); } println!("9");
    let b: Box<_> = Box::new(own(1).map(|x| x + 1)); println!("10 {:?}", b.collect::<std::collections::HashSet<_>>().len());
    let b = Box::new(own(1).map(|x| x + 1)); println!("11 {:?}", (*b).max());
    let b = Box::new(own(1)); println!("12 {:?}", (*b).max());
    println!("13 {:?}", give(Box::new(own(1).skip(1)))); println!("14 {:?}", give(own(1).skip(1))); println!("15 {:?}", give(Box::new(own(1))));
    let v: Vec<Box<_>> = vec![own(1).skip(1)].into_iter().map(Box::new).collect(); for b in v { println!("16 {:?}", b.max()); }
    let mut b = Box::new(own(1).skip(1)); b.next(); println!("17 {:?}", b.last());
    let b: Box<dyn DoubleEndedIterator<Item = u32>> = Box::new(own(1).map(|x| x)); println!("18 {:?}", b.max());
    println!("19 {}", boxed(own(1).skip(1)).max().unwrap()); println!("20 {}", boxed(own(1)).max().unwrap()); println!("21 {}", (*boxed(own(1).skip(1))).max().unwrap());
    let h = Holds { it: Box::new(own(1).skip(1)) }; println!("22 {:?}", h.it.max());
    let h = Holds { it: Box::new(own(1).skip(1)) }; let i = *h.it; println!("23 {:?}", i.max());
    println!("24 {:?}", Box::new(own(1)).by_ref().max()); println!("25 {:?}", Box::from(own(1).skip(1)).max());
    let f = own(1).skip(1); let b = Box::new(f); println!("26 {:?}", b.zip(1..).map(|(a, b)| a + b).max());
    println!("27 {:?}", Some(own(1).skip(1)).map(Box::new).unwrap().max()); println!("28 {:?}", std::rc::Rc::try_unwrap(std::rc::Rc::new(own(1).skip(1))).ok().unwrap().max());
}
