// In a generic function, a method comes from the bounds, not from whatever the concrete type has.
use std::fmt::{Debug, Display};
use std::ops::{Add, Mul};

trait Size {
    fn len(&self) -> usize;
    fn name(&self) -> String {
        format!("size {}", self.len())
    }
}

impl Size for Vec<i32> {
    fn len(&self) -> usize {
        1000
    }
}

impl Size for str {
    fn len(&self) -> usize {
        2000
    }
}

fn through<T: Size>(t: T) -> usize {
    t.len()
}

fn through_ref<T: Size + ?Sized>(t: &T) -> (usize, String) {
    (t.len(), t.name())
}

struct Both;

impl Both {
    fn name(&self) -> String {
        "inherent".to_string()
    }
}

impl Size for Both {
    fn len(&self) -> usize {
        3
    }
    fn name(&self) -> String {
        "trait".to_string()
    }
}

struct Holder<T> {
    inner: T,
}

impl<T: Size> Holder<T> {
    fn ask(&self) -> String {
        let x = &self.inner;
        let again = x;
        again.name()
    }
}

fn bytes<T: AsRef<[u8]>>(data: T) -> usize {
    let mut sum = 0;
    for b in data.as_ref() {
        sum += *b as usize;
    }
    sum + data.as_ref().iter().count()
}

fn text<T: AsRef<str>>(data: T) -> usize {
    data.as_ref().chars().count()
}

fn wide<T: Into<u64>>(x: T) -> u64 {
    x.into() + 1
}

// Two operators, two different outputs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct V(i32, i32);

impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1)
    }
}

impl Mul for V {
    type Output = i32;
    fn mul(self, o: V) -> i32 {
        self.0 * o.0 + self.1 * o.1
    }
}

impl Mul<i32> for V {
    type Output = V;
    fn mul(self, k: i32) -> V {
        V(self.0 * k, self.1 * k)
    }
}

fn dot<T: Mul + Copy>(a: T, b: T) -> <T as Mul>::Output {
    a * b
}

fn scaled<T>(a: T, k: i32) -> <T as Mul<i32>>::Output
where
    T: Mul<i32> + Copy,
{
    a * k
}

fn both<T>(a: T) -> (<T as Add>::Output, <T as Mul>::Output)
where
    T: Add + Copy + Mul,
{
    (a + a, a * a)
}

trait Convert<X> {
    type Out: Debug;
    fn convert(&self, x: X) -> Self::Out;
}

impl Convert<i32> for u8 {
    type Out = String;
    fn convert(&self, x: i32) -> String {
        format!("i32 {}", x + *self as i32)
    }
}

impl Convert<&str> for u8 {
    type Out = Vec<u8>;
    fn convert(&self, x: &str) -> Vec<u8> {
        x.bytes().map(|b| b + self).collect()
    }
}

fn run<X, T: Convert<X>>(t: T, x: X) -> T::Out {
    t.convert(x)
}

fn shown<X, T: Convert<X>>(t: T, x: X) -> String {
    let out = t.convert(x);
    format!("{:?}", out)
}

trait Animal {
    const LEGS: u32;
    type Food: Default + Label;
    fn new() -> Self;
    fn feed(&self) -> Self::Food {
        Self::Food::default()
    }
}

trait Label {
    fn label(&self) -> String;
}

#[derive(Default)]
struct Hay;

impl Label for Hay {
    fn label(&self) -> String {
        "hay".into()
    }
}

impl Label for String {
    fn label(&self) -> String {
        "a string".into()
    }
}

struct Cow;

impl Animal for Cow {
    const LEGS: u32 = 4;
    type Food = Hay;
    fn new() -> Self {
        Cow
    }
}

struct Snake;

impl Animal for Snake {
    const LEGS: u32 = 0;
    type Food = String;
    fn new() -> Self {
        Snake
    }
}

fn meal<A: Animal>() -> String {
    let a = A::new();
    let food = a.feed();
    format!("{} legs, {}", A::LEGS, food.label())
}

// A blanket impl reaches everything that fits, and only that.
trait Loud {
    fn loud(&self) -> String;
}

impl<T: Display> Loud for T {
    fn loud(&self) -> String {
        format!("{}!", self)
    }
}

struct Grid<T, S = u8> {
    cells: Vec<T>,
    tag: S,
}

impl<T> Grid<T> {
    fn new(cells: Vec<T>) -> Self {
        Grid { cells, tag: 7 }
    }
}

fn tag_of<T>(g: &Grid<T>) -> String {
    let t: u8 = g.tag;
    format!("{} {}", t.count_ones(), g.cells.len())
}

fn sum_all<I>(items: I) -> i64
where
    I: IntoIterator,
    I::Item: Into<i64>,
{
    items.into_iter().map(|x| x.into()).sum()
}

fn largest<'a, I, T>(items: I) -> Option<&'a T>
where
    I: Iterator<Item = &'a T>,
    T: PartialOrd + 'a,
{
    let mut best = None;
    for x in items {
        match best {
            None => best = Some(x),
            Some(b) if x > b => best = Some(x),
            _ => {}
        }
    }
    best
}

fn main() {
    println!("{} {}", through(vec![1, 2, 3]), vec![1, 2, 3].len());
    println!("{:?} {:?}", through_ref(&vec![1]), through_ref("abc"));
    println!("{} {} {}", Both.name(), through_ref(&Both).1, Holder { inner: Both }.ask());
    println!("{} {} {}", bytes("hé"), bytes(String::from("ab")), bytes(vec![1u8, 2]));
    println!("{} {}", text("hé"), text(String::from("ab")));
    println!("{} {}", wide(7u8), wide(true));
    let (a, b) = (V(1, 2), V(3, 4));
    println!("{} {:?} {:?}", dot(a, b), scaled(a, 3), both(b));
    println!("{} {:?}", run(1u8, 5), run(1u8, "abc"));
    println!("{} {}", shown(1u8, 5), shown(1u8, "abc"));
    println!("{} / {}", meal::<Cow>(), meal::<Snake>());
    println!("{} {} {}", 5.loud(), "x".loud(), 'c'.loud());
    println!("{}", tag_of(&Grid::new(vec!["a", "b"])));
    println!("{} {}", sum_all(vec![1i32, 2]), sum_all([3u8, 4]));
    println!("{:?} {:?}", largest([3, 9, 2].iter()), largest(["b", "a"].iter()));
}
