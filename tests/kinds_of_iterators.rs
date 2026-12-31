// A trait for several of std's iterators, which are all one type to Flame Fusion.
trait Nm { fn nm(&self) -> &'static str; }
impl<I: Iterator> Nm for std::iter::Peekable<I> { fn nm(&self) -> &'static str { "peekable" } }
impl<'a, T> Nm for std::slice::Iter<'a, T> { fn nm(&self) -> &'static str { "slice" } }
impl<I> Nm for std::iter::Rev<I> { fn nm(&self) -> &'static str { "rev" } }
impl<'a> Nm for std::str::Chars<'a> { fn nm(&self) -> &'static str { "chars" } }
fn show<T: Nm>(t: &T) { print!("{} ", t.nm()); }
trait Peek: Iterator {
    fn peek_next<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item>;
}
impl<I: Iterator> Peek for std::iter::Peekable<I> {
    fn peek_next<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> {
        if self.peek().is_some_and(f) { self.next() } else { None }
    }
}
macro_rules! by_clone {
    ([$($g:tt)*] $t:ty) => {
        impl<$($g)*> Peek for $t {
            fn peek_next<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> {
                let saved = self.clone();
                let r = self.next()?;
                if f(&r) { Some(r) } else { *self = saved; None }
            }
        }
    };
}
by_clone! { ['a, T] std::slice::Iter<'a, T> }
by_clone! { ['a] ::std::str::Chars<'a> }
by_clone! { [I: Clone + Peek + DoubleEndedIterator] std::iter::Rev<I> }

fn while_small<I: Peek<Item = i32>>(it: &mut I) -> Vec<i32> {
    let mut out = Vec::new();
    while let Some(x) = it.peek_next(|x| *x < 3) { out.push(x); }
    out
}

fn main() {
    let mut p = vec![1, 2, 3, 1].into_iter().peekable();
    println!("{:?} {:?}", while_small(&mut p), p.collect::<Vec<_>>());
    let list = [5, 6, 7, 8];
    let (mut a, mut b) = (list.iter(), list.iter().rev());
    println!("{:?} {:?} {:?}", a.peek_next(|x| **x == 5), a.peek_next(|x| **x == 5), a.next());
    println!("{:?} {:?} {:?}", b.peek_next(|x| **x == 8), b.peek_next(|x| **x == 8), b.next());
    let mut c = "xy".chars();
    println!("{:?} {:?} {:?}", c.peek_next(|c| *c == 'x'), c.peek_next(|c| *c == 'x'), c.as_str());
    let v = vec![1, 2, 3];
    println!("{} {} {} {}", v.iter().nm(), v.iter().peekable().nm(), v.iter().rev().nm(), "abc".chars().nm());
    show(&v.iter()); show(&v.iter().peekable()); show(&v.iter().rev()); show(&"abc".chars()); show(&"abc".chars().rev().peekable()); println!();
}
