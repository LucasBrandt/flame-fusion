use std::ops::Index;
struct Lb<I: Iterator> { it: I, buffer: Vec<I::Item> }
impl<I, J> Index<J> for Lb<I> where I: Iterator, I::Item: Sized, Vec<I::Item>: Index<J> { type Output = <Vec<I::Item> as Index<J>>::Output; fn index(&self, index: J) -> &Self::Output { self.buffer.index(index) } }
impl<I: Iterator> Lb<I> where I::Item: Clone { fn fill(&mut self, n: usize) { while self.buffer.len() < n { match self.it.next() { Some(x) => self.buffer.push(x), None => break } } } fn part(&self, k: usize) -> Vec<I::Item> { self[0..k].to_vec() } fn two(&self) -> Vec<I::Item> { vec![self[0].clone(), self[1].clone()] } }
fn main() { let mut b = Lb { it: 5..9, buffer: vec![] }; b.fill(3); println!("{:?} {} {:?}", b.part(2), b[1], b.two()); println!("{:?} {}", &b[1..], b[..].len()); let mut c = Lb { it: "xyz".chars(), buffer: vec![] }; c.fill(9); println!("{:?} {:?}", c.part(1), c[2]); let i = 1; println!("{}", b[i] + b[i + 1]); }
