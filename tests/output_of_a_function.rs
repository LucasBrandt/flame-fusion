// `F::Output` of a function is what it gives, also next to an `impl Parser for F` that has an Output of its own.
trait Parser<I> { type Output; type Error; fn parse(&mut self, i: I) -> Result<(I, Self::Output), Self::Error>; }
impl<I, O, E, F> Parser<I> for F where F: FnMut(I) -> Result<(I, O), E> { type Output = O; type Error = E; fn parse(&mut self, i: I) -> Result<(I, O), E> { self(i) } }
trait Iter { type Item; fn next(&mut self) -> Option<Self::Item>; }
struct Count(u8);
impl Iter for Count { type Item = u8; fn next(&mut self) -> Option<u8> { self.0 += 1; if self.0 < 4 { Some(self.0) } else { None } } }
struct Map<I, F> { i: I, f: F }
impl<I: Iter, F, R> Iter for Map<I, F> where F: Fn(I::Item) -> R { type Item = F::Output; fn next(&mut self) -> Option<F::Output> { self.i.next().map(|x| (self.f)(x)) } }
trait Op<T> { type Left; fn left(&self, t: T) -> Self::Left; }
struct First;
impl<A, B> Op<(A, B)> for First { type Left = A; fn left(&self, t: (A, B)) -> A { t.0 } }
struct By<I, O> { i: I, o: O }
impl<I: Iter, O: Op<I::Item>> Iter for By<I, O> { type Item = O::Left; fn next(&mut self) -> Option<O::Left> { let x = self.i.next()?; Some(self.o.left(x)) } }
fn all<I: Iter>(mut i: I) -> Vec<I::Item> { let mut v = vec![]; while let Some(x) = i.next() { v.push(x) } v }
fn main() {
    println!("{:?}", all(By { i: Map { i: Count(0), f: |x| (x as f64 / 2.0, "b") }, o: First }));
    println!("{:?}", all(Map { i: Count(0), f: |x: u8| -> Result<(u8, String), u8> { if x > 1 { Ok((x, x.to_string())) } else { Err(x) } } }));
    let f = |x: u8| vec![x]; println!("{:?} {:?}", all(Map { i: Count(1), f: &f }), all(Map { i: Count(1), f: Box::new(f) as Box<dyn Fn(u8) -> Vec<u8>> }));
    println!("{:?}", all(Map { i: Count(1), f: u32::from }));
    let mut p = |i: u8| -> Result<(u8, char), ()> { Ok((i, 'x')) }; println!("{:?}", p.parse(3));
}
