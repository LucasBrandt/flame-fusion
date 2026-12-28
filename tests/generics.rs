use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::marker::PhantomData;
use std::ops::{Add, Mul};

trait Shape {
    fn new(size: u32) -> Self;
    const SIDES: u32;
    fn name() -> String;
    fn area(&self) -> u32;
}
#[derive(Debug, Default, Clone)]
struct Sq(u32);
#[derive(Debug, Default, Clone)]
struct Tri {
    base: u32,
}
impl Shape for Sq {
    fn new(size: u32) -> Self {
        Sq(size)
    }
    const SIDES: u32 = 4;
    fn name() -> String {
        "square".into()
    }
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}
impl Shape for Tri {
    fn new(size: u32) -> Self {
        Tri { base: size }
    }
    const SIDES: u32 = 3;
    fn name() -> String {
        "triangle".into()
    }
    fn area(&self) -> u32 {
        self.base * self.base / 2
    }
}
fn build<T: Shape + Debug>(n: u32) -> T {
    T::new(n)
}
fn describe<T: Shape>() -> String {
    format!(
        "{} has {} sides, unit area {}",
        T::name(),
        T::SIDES,
        T::new(1).area()
    )
}

struct Matrix<const R: usize, const C: usize> {
    d: [[i32; C]; R],
}
impl<const R: usize, const C: usize> Matrix<R, C> {
    fn zero() -> Self {
        Matrix { d: [[0; C]; R] }
    }
    fn transpose(&self) -> Matrix<C, R> {
        let mut m = Matrix::<C, R>::zero();
        for i in 0..R {
            for j in 0..C {
                m.d[j][i] = self.d[i][j];
            }
        }
        m
    }
    const CELLS: usize = R * C;
}
fn sum_arr<const N: usize>(a: [i32; N]) -> i32 {
    let mut s = 0;
    for i in 0..N {
        s += a[i];
    }
    s
}

trait Describe {
    fn describe(&self) -> String;
}
impl Describe for i32 {
    fn describe(&self) -> String {
        format!("i32 {}", self)
    }
}
impl Describe for u8 {
    fn describe(&self) -> String {
        format!("u8 {}", self)
    }
}
impl Describe for i64 {
    fn describe(&self) -> String {
        format!("i64 {}", self)
    }
}
impl Describe for bool {
    fn describe(&self) -> String {
        format!("bool {}", self)
    }
}
impl<T: Describe> Describe for Vec<T> {
    fn describe(&self) -> String {
        self.iter().map(|x| x.describe()).collect::<Vec<_>>().join("+")
    }
}
impl<T: Describe> Describe for Option<T> {
    fn describe(&self) -> String {
        match self {
            Some(x) => format!("some {}", x.describe()),
            None => "none".to_string(),
        }
    }
}
impl<A: Describe, B: Describe> Describe for (A, B) {
    fn describe(&self) -> String {
        format!("<{} & {}>", self.0.describe(), self.1.describe())
    }
}
fn show(x: &dyn Describe) -> String {
    x.describe()
}

fn add_all<T: Add<Output = T> + Copy>(xs: &[T], zero: T) -> T {
    let mut t = zero;
    for x in xs {
        t = t + *x;
    }
    t
}
fn dot<T>(a: &[T], b: &[T]) -> T
where
    T: Mul<Output = T> + Add<Output = T> + Default + Copy,
{
    a.iter().zip(b).fold(T::default(), |acc, (x, y)| acc + *x * *y)
}

#[derive(Debug, Clone, PartialEq)]
struct Wrap<T> {
    v: T,
}
impl<T: Default + Display> Wrap<T> {
    fn fresh() -> Self {
        Wrap { v: T::default() }
    }
    fn show(&self) -> String {
        format!("[{}]", self.v)
    }
}
impl<T: Debug> Wrap<T> {
    fn dbg(&self) -> String {
        format!("{:?}", self.v)
    }
}

trait Counter {
    fn tick(&mut self) -> u32;
}
#[derive(Debug)]
enum Phase {
    A,
    B(u32),
}
impl Counter for Phase {
    fn tick(&mut self) -> u32 {
        match self {
            Phase::A => {
                *self = Phase::B(1);
                0
            }
            Phase::B(n) => {
                *n += 1;
                *n
            }
        }
    }
}
impl Counter for u32 {
    fn tick(&mut self) -> u32 {
        *self += 1;
        *self
    }
}
fn run(c: &mut dyn Counter) -> u32 {
    c.tick();
    c.tick()
}
fn run_gen<C: Counter>(c: &mut C) -> u32 {
    c.tick();
    c.tick()
}

struct Meters;
struct Feet;
struct Length<U> {
    n: f64,
    _u: PhantomData<U>,
}
trait Unit {
    const NAME: &'static str;
}
impl Unit for Meters {
    const NAME: &'static str = "m";
}
impl Unit for Feet {
    const NAME: &'static str = "ft";
}
impl<U: Unit> Length<U> {
    fn new(n: f64) -> Self {
        Length { n, _u: PhantomData }
    }
    fn text(&self) -> String {
        format!("{}{}", self.n, U::NAME)
    }
}

trait Container {
    type Item;
    fn get(&self, i: usize) -> Option<&Self::Item>;
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
    fn size(&self) -> usize;
}
struct Stack<T> {
    items: Vec<T>,
}
impl<T> Container for Stack<T> {
    type Item = T;
    fn get(&self, i: usize) -> Option<&T> {
        self.items.get(i)
    }
    fn size(&self) -> usize {
        self.items.len()
    }
}
fn last_of<C: Container>(c: &C) -> Option<&C::Item> {
    c.get(c.size() - 1)
}

fn memo<K: std::hash::Hash + Eq + Clone, V: Clone>(
    cache: &mut HashMap<K, V>,
    k: K,
    f: impl Fn(&K) -> V,
) -> V {
    cache.entry(k.clone()).or_insert_with(|| f(&k)).clone()
}
trait Named {
    fn name(&self) -> String;
}
trait Titled {
    fn name(&self) -> String;
}
struct Bob;
impl Named for Bob {
    fn name(&self) -> String {
        "bob".into()
    }
}
impl Titled for Bob {
    fn name(&self) -> String {
        "sir bob".into()
    }
}
impl Bob {
    fn name(&self) -> String {
        "just bob".into()
    }
}

fn main() {
    println!("{:?} {:?}", build::<Sq>(3), build::<Tri>(4));
    println!("{}; {}", describe::<Sq>(), describe::<Tri>());
    let mut m = Matrix::<2, 3>::zero();
    m.d[0][2] = 7;
    println!(
        "{:?} {} {}",
        m.transpose().d,
        Matrix::<2, 3>::CELLS,
        sum_arr([1, 2, 3, 4])
    );
    println!(
        "{} {} {} {}",
        5i32.describe(),
        5u8.describe(),
        vec![1i64, 2].describe(),
        (true, Some(3u8)).describe()
    );
    let xs: Vec<Box<dyn Describe>> = vec![Box::new(1i32), Box::new(2u8), Box::new(3i64), Box::new(vec![4u8])];
    println!(
        "{} {}",
        xs.iter().map(|x| show(x.as_ref())).collect::<Vec<_>>().join(", "),
        show(&9u8)
    );
    println!(
        "{} {} {}",
        add_all(&[1, 2, 3], 0),
        add_all(&[0.5, 0.25], 0.0),
        dot(&[1, 2], &[3, 4])
    );
    println!(
        "{} {} {:?}",
        Wrap::<i32>::fresh().show(),
        Wrap::<String>::fresh().show(),
        Wrap::<f64>::fresh()
    );
    println!(
        "{} {}",
        Wrap { v: (1, 'x') }.dbg(),
        Wrap { v: vec![("a", 1.0)] }.dbg()
    );
    let mut p = Phase::A;
    let mut n = 5u32;
    println!("{} {} {:?} {}", run(&mut p), run(&mut n), p, n);
    println!("{} {} {:?} {}", run_gen(&mut p), run_gen(&mut n), p, n);
    println!(
        "{} {}",
        Length::<Meters>::new(1.5).text(),
        Length::<Feet>::new(3.0).text()
    );
    let s = Stack {
        items: vec!['a', 'b', 'c'],
    };
    println!("{:?} {:?}", s.first(), last_of(&s));
    let mut cache = HashMap::new();
    println!(
        "{} {}",
        memo(&mut cache, "abc".to_string(), |k| k.len()),
        memo(&mut cache, "abc".to_string(), |_| 99)
    );
    println!(
        "{} {} {}",
        Bob.name(),
        Named::name(&Bob),
        <Bob as Titled>::name(&Bob)
    );
    let r = std::panic::catch_unwind(|| add_all(&[200u8, 100], 0));
    println!("{}", r.is_err());
}
