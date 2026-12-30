// `into_iter` of an iterator gives that iterator: same type, same methods, same traits.
use std::cell::RefCell;
use std::iter::Peekable;

struct Down(u8);
struct Up(u8, u8);
impl Iterator for Down {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) }
    }
}
impl Iterator for Up {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.0 == self.1 { None } else { self.0 += 1; Some(self.0) }
    }
    fn size_hint(&self) -> (usize, Option<usize>) { (7, None) }
}
trait Named {
    fn name(&self) -> String;
}
impl Named for Down {
    fn name(&self) -> String { format!("Down from {}", self.0) }
}
impl Named for Up {
    fn name(&self) -> String { format!("Up from {} to {}", self.0, self.1) }
}
impl<T: Named> Named for &mut T {
    fn name(&self) -> String { format!("&mut {}", (**self).name()) }
}
impl Drop for Up {
    fn drop(&mut self) { println!("{} is gone", self.name()); }
}

struct Holder<K, I: Iterator, F> { inner: RefCell<Inner<K, I, F>> }
struct Inner<K, I: Iterator, F> { f: F, iter: I, last: Option<K> }
impl<K, I: Iterator + Named, F: FnMut(&I::Item) -> K> Inner<K, I, F> {
    fn step(&mut self) -> Option<I::Item> {
        print!("[{}] ", self.iter.name());
        let x = self.iter.next()?;
        self.last = Some((self.f)(&x));
        Some(x)
    }
}
struct Steps<'a, K, I: Iterator, F> { parent: &'a Holder<K, I, F> }
impl<'a, K, I: Iterator + Named, F: FnMut(&I::Item) -> K> Iterator for Steps<'a, K, I, F> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> { self.parent.inner.borrow_mut().step() }
}
impl<'a, K, I: Iterator + Named, F: FnMut(&I::Item) -> K> IntoIterator for &'a Holder<K, I, F> {
    type Item = I::Item;
    type IntoIter = Steps<'a, K, I, F>;
    fn into_iter(self) -> Steps<'a, K, I, F> { Steps { parent: self } }
}
fn new<K, J, F>(iter: J, f: F) -> Holder<K, J::IntoIter, F>
where
    J: IntoIterator,
    F: FnMut(&J::Item) -> K,
{
    Holder { inner: RefCell::new(Inner { f, iter: iter.into_iter(), last: None }) }
}
trait Tools: Iterator {
    fn by<K, F>(self, key: F) -> Holder<K, Self, F>
    where
        Self: Sized,
        F: FnMut(&Self::Item) -> K,
    {
        new(self, key)
    }
}
impl<I: Iterator + ?Sized> Tools for I {}

fn named<J: IntoIterator>(j: J) -> String
where
    J::IntoIter: Named,
{
    j.into_iter().name()
}

struct Ahead<J: IntoIterator> { it: Peekable<J::IntoIter>, spare: Option<J::IntoIter> }
fn ahead<J: IntoIterator + Clone>(j: J) -> Ahead<J> {
    Ahead { it: j.clone().into_iter().peekable(), spare: Some(IntoIterator::into_iter(j)) }
}

fn main() {
    let h = Down(3).by(|x| *x as i32 + 1);
    for x in &h {
        println!("{x}");
    }
    println!("{:?}", h.inner.borrow().last);
    {
        let h = Up(1, 3).by(|x| x.to_string());
        for x in &h {
            println!("{x}");
        }
        println!("{:?}", h.inner.borrow().last);
    }
    let mut up = Up(0, 9);
    {
        let h = (&mut up).by(|x| *x == 2);
        for x in (&h).into_iter().take(2) {
            println!("{x}");
        }
        println!("{:?}", h.inner.borrow().last);
    }
    println!("{}", named(&mut up));
    println!("{:?}", (&mut up).into_iter().next());
    println!("{}", up.name());
    println!("{}", named(up));
    println!("{}", Down(7).into_iter().name());
    println!("{:?}", Up(2, 4).into_iter().size_hint());
    println!("{:?}", Up(2, 4).into_iter().map(|x| x * 2).collect::<Vec<_>>());

    let mut a = ahead(vec![1, 2, 3]);
    println!("{:?} {:?}", a.it.peek(), a.spare.map(|s| s.sum::<i32>()));
    println!("{:?}", a.it.next());
}
