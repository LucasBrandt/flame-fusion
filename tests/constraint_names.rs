// The name in front of the `=` or `:` of a constraint may have arguments, also none, with and without a `::`.
#![allow(non_camel_case_types)]
use std::fmt::{Debug, Display};

mod to {
    pub trait somewhere {
        fn name(&self) -> String;
    }
    impl somewhere for u8 {
        fn name(&self) -> String {
            format!("u8 {self}")
        }
    }
    impl somewhere for String {
        fn name(&self) -> String {
            format!("String {self}")
        }
    }
}
use to::somewhere;

trait Take {
    type path;
    fn take(self) -> Self::path;
}
impl Take for i32 {
    type path = u8;
    fn take(self) -> u8 {
        self as u8
    }
}
impl Take for &str {
    type path = String;
    fn take(self) -> String {
        self.to_string()
    }
}

fn a(t: impl Take<path:to::somewhere>) -> String { t.take().name() }
fn b(t: impl Take<path::<>:to::somewhere>) -> String { t.take().name() }
fn c(t: impl Take<path<>:to::somewhere + Clone>) -> String { t.take().clone().name() }
fn d<T: Take<path::<>=u8>>(t: T) -> u8 { t.take() + 1 }
fn e<T: Take<path<>= String>>(t: T) -> usize { t.take().len() }
fn f<path>(p: path) -> String where path:to::somewhere { p.name() }
fn g<T>(t: T) -> String where T: Take, T::path:to::somewhere { t.take().name() }
fn h<T>(t: T) -> String where T: Take<path:>, <T as Take>::path:to::somewhere { t.take().name() }

// Generic ones: lifetimes, types and lengths.
trait Lend {
    type Item<'a> where Self: 'a;
    fn lend<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}
struct Windows(Vec<i32>, usize);
impl Lend for Windows {
    type Item<'a> = &'a mut [i32];
    fn lend<'a>(&'a mut self) -> Option<&'a mut [i32]> {
        self.1 += 1;
        self.0.get_mut(self.1 - 1..self.1 + 1)
    }
}
struct Words(String);
impl Lend for Words {
    type Item<'a> = &'a str;
    fn lend<'a>(&'a mut self) -> Option<&'a str> {
        self.0.pop();
        if self.0.is_empty() { None } else { Some(&self.0) }
    }
}
fn show_all<L>(mut l: L) where L: for<'a> Lend<Item<'a>: Debug> + 'static {
    while let Some(x) = l.lend() {
        print!("{x:?} ");
    }
    println!();
}
fn show_more<L>(mut l: L) where L: for<'a> Lend<Item::<'a>: Debug> + 'static {
    while let Some(x) = l.lend() {
        print!("{x:?}, ");
    }
    println!();
}
fn sum<L: for<'a> Lend<Item<'a> = &'a mut [i32]>>(l: &mut L) -> i32 {
    let mut n = 0;
    while let Some(x) = l.lend() {
        x[1] += x[0];
        n += x[1];
    }
    n
}
fn longest<L: for<'a> Lend<Item::<'a>= &'a str> + 'static>(mut l: L) -> usize {
    l.lend().map_or(0, |s| s.len())
}

trait Family {
    type Of<T: Clone>;
    type Many<T: Copy + Default, const N: usize>;
    fn make<T: Clone>(t: T) -> Self::Of<T>;
    fn fill<T: Copy + Default, const N: usize>(t: T) -> Self::Many<T, N>;
}
struct Vecs;
impl Family for Vecs {
    type Of<T: Clone> = Vec<T>;
    type Many<T: Copy + Default, const N: usize> = [T; N];
    fn make<T: Clone>(t: T) -> Vec<T> {
        vec![t.clone(), t]
    }
    fn fill<T: Copy + Default, const N: usize>(t: T) -> [T; N] {
        [t; N]
    }
}
struct Options;
impl Family for Options {
    type Of<T: Clone> = Option<T>;
    type Many<T: Copy + Default, const N: usize> = (T, [u8; N]);
    fn make<T: Clone>(t: T) -> Option<T> {
        Some(t)
    }
    fn fill<T: Copy + Default, const N: usize>(t: T) -> (T, [u8; N]) {
        (t, [N as u8; N])
    }
}
fn made<F: Family<Of<u8>: Debug + PartialEq>>() -> String {
    let x = F::make(7u8);
    format!("{:?} {}", x, x == F::make(7))
}
fn made_too<F: Family<Of::<Vec<i64>>: IntoIterator<Item: Debug>>>() -> String {
    F::make(vec![1i64]).into_iter().map(|x| format!("<{x:?}>")).collect()
}
fn given<F: Family<Of<char> = Vec<char>>>() -> usize {
    F::make('x').len()
}
fn given_too<F>() -> String where F: Family<Of::<Option<u8>>= Option<Option<u8>>, Many<u8, 3>: Debug> {
    let none = F::make(None);
    format!("{none:?} {:?}", F::fill::<u8, 3>(9))
}

trait Named {
    type Vec<T>: Display;
    type Box: Display;
    fn both(&self) -> (Self::Vec<u8>, Self::Box);
}
impl Named for char {
    type Vec<T> = char;
    type Box = i16;
    fn both(&self) -> (char, i16) {
        (*self, -1)
    }
}
// Names that are also std's.
fn std_names(n: &impl Named<Vec<u8>: Copy, Box<>: Into<i64>>) -> String {
    let (v, b) = n.both();
    format!("{v}{v} {b} ") + &(b.into() * 2).to_string()
}

fn main() {
    println!("{} {} {} {} {}", a(1), b(2), c(3), d(4), e("five"));
    println!("{} {} {}", f("six".to_string()), g("seven"), h(8));
    show_all(Windows(vec![1, 2, 3], 0));
    show_all(Words("abcd".to_string()));
    show_more(Words("abc".to_string()));
    show_more(Windows(vec![1, 2, 3], 0));
    println!("{} {}", sum(&mut Windows(vec![1, 2, 3], 0)), longest(Words("abcd".to_string())));
    println!("{} {}", made::<Vecs>(), made::<Options>());
    println!("{} {}", made_too::<Vecs>(), made_too::<Options>());
    println!("{} {}", given::<Vecs>(), given_too::<Options>());
    println!("{}", std_names(&'c'));
}
