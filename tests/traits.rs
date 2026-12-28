use std::collections::HashMap;
use std::fmt::{self, Display};
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct V2 {
    x: i32,
    y: i32,
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}
impl Sub for V2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self::Output {
        V2 {
            x: self.x - o.x,
            ..self + -o
        }
    }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2 {
            x: -self.x,
            y: -self.y,
        }
    }
}
impl Mul<i32> for V2 {
    type Output = V2;
    fn mul(self, k: i32) -> V2 {
        V2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}
impl Mul<V2> for V2 {
    type Output = i32;
    fn mul(self, o: V2) -> i32 {
        self.x * o.x + self.y * o.y
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}

struct Grid<T> {
    w: usize,
    cells: Vec<T>,
}

impl<T: Clone> Grid<T> {
    fn new(w: usize, h: usize, fill: T) -> Self {
        Grid {
            w,
            cells: vec![fill; w * h],
        }
    }
}
impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T {
        &self.cells[r * self.w + c]
    }
}
impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        &mut self.cells[r * self.w + c]
    }
}

trait Animal {
    const LEGS: u32;
    fn name(&self) -> String;
    fn noise(&self) -> &str;
    fn legs(&self) -> u32 {
        Self::LEGS
    }
    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.noise())
    }
}

struct Dog {
    name: String,
}
struct Bird;

impl Animal for Dog {
    const LEGS: u32 = 4;
    fn name(&self) -> String {
        self.name.clone()
    }
    fn noise(&self) -> &str {
        "woof"
    }
}
impl Animal for Bird {
    const LEGS: u32 = 2;
    fn name(&self) -> String {
        "bird".into()
    }
    fn noise(&self) -> &str {
        "tweet"
    }
    fn speak(&self) -> String {
        self.noise().to_uppercase()
    }
}

trait Handler {
    fn handle(&mut self, msg: &str) -> bool;
}
struct Counter {
    seen: usize,
}
impl Handler for Counter {
    fn handle(&mut self, msg: &str) -> bool {
        self.seen += msg.len();
        self.seen > 5
    }
}
struct Log(Vec<String>);
impl Handler for Log {
    fn handle(&mut self, msg: &str) -> bool {
        self.0.push(msg.to_string());
        false
    }
}

trait Double {
    fn double(&self) -> Self;
}
impl Double for i32 {
    fn double(&self) -> i32 {
        self * 2
    }
}
impl Double for String {
    fn double(&self) -> String {
        format!("{}{}", self, self)
    }
}

struct Fib {
    a: u64,
    b: u64,
}
impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        self.a = self.b;
        self.b += r;
        Some(r)
    }
}

#[derive(Debug)]
enum AppError {
    Parse(std::num::ParseIntError),
    Negative(i64),
    Missing { key: String },
}
impl From<std::num::ParseIntError> for AppError {
    fn from(e: std::num::ParseIntError) -> Self {
        AppError::Parse(e)
    }
}
impl Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "bad number: {}", e),
            AppError::Negative(n) => write!(f, "negative: {}", n),
            AppError::Missing { key } => write!(f, "missing {}", key),
        }
    }
}
impl std::error::Error for AppError {}

fn lookup(env: &HashMap<String, String>, key: &str) -> Result<i64, AppError> {
    let raw = env
        .get(key)
        .ok_or_else(|| AppError::Missing { key: key.to_string() })?;
    let n: i64 = raw.parse()?;
    if n < 0 {
        return Err(AppError::Negative(n));
    }
    Ok(n)
}

fn boxed(flag: bool) -> Result<u8, Box<dyn std::error::Error>> {
    if flag {
        return Err("plain string".into());
    }
    let n: u8 = "256".parse()?;
    Ok(n)
}

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

fn make_adders() -> Vec<Box<dyn Fn(i32) -> i32>> {
    let mut out: Vec<Box<dyn Fn(i32) -> i32>> = Vec::new();
    for n in 1..=3 {
        out.push(Box::new(move |x| x + n));
    }
    out
}

fn show_all<T>(items: &[T]) -> String
where
    T: Display,
{
    items.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
}

fn main() {
    let a = V2 { x: 1, y: 2 };
    let mut b = V2 { x: 3, y: 4 };
    b += a;
    println!("{:?} {:?} {:?} {}", a + b, a - b, b * 3, a * b);

    let mut g = Grid::new(3, 2, 0);
    g[(1, 2)] = 5;
    g[(1, 2)] += 2;
    println!("{} {:?}", g[(1, 2)], g.cells);

    let zoo: Vec<Box<dyn Speaker>> = vec![
        Box::new(Dog {
            name: "Rex".to_string(),
        }),
        Box::new(Bird),
    ];
    for z in zoo.iter() {
        println!("{}", z.line());
    }

    let mut hs: Vec<Box<dyn Handler>> = vec![Box::new(Counter { seen: 0 }), Box::new(Log(vec![]))];
    for msg in ["abc", "defg"] {
        let r: Vec<bool> = hs.iter_mut().map(|h| h.handle(msg)).collect();
        println!("{:?}", r);
    }

    println!("{} {}", 21.double(), String::from("ab").double());
    println!(
        "{:?}",
        Fib { a: 0, b: 1 }.skip(5).step_by(2).take(4).collect::<Vec<_>>()
    );
    let mut total = 0;
    for f in (Fib { a: 0, b: 1 }) {
        if f > 50 {
            break;
        }
        total += f;
    }
    println!("{}", total);

    let mut env = HashMap::new();
    env.insert("ok".to_string(), "42".to_string());
    env.insert("neg".to_string(), "-1".to_string());
    env.insert("bad".to_string(), "4x".to_string());
    for k in ["ok", "neg", "bad", "gone"] {
        match lookup(&env, k) {
            Ok(n) => println!("{} = {}", k, n),
            Err(e) => println!("{} -> {} / {:?}", k, e, e),
        }
    }
    println!("{} | {}", boxed(true).unwrap_err(), boxed(false).unwrap_err());

    let f = compose(|x: i32| x + 1, |y: i32| format!("<{}>", y));
    println!("{}", f(4));
    println!("{:?}", make_adders().iter().map(|f| f(10)).collect::<Vec<_>>());
    println!("{}", show_all(&[1.5, 2.0]));
    let mut count = 0;
    let mut tick = || {
        count += 1;
        count
    };
    tick();
    tick();
    println!("{}", count);
    let mut start = 5;
    let mut own = move || {
        start += 1;
        start
    };
    start = 100;
    println!("{} {} {}", own(), own(), start);
    let mut fs: Vec<Box<dyn Fn() -> usize>> = Vec::new();
    let mut i = 0;
    while i < 3 {
        let sq = i * i;
        fs.push(Box::new(move || sq + i));
        i += 1;
    }
    println!("{:?}", fs.iter().map(|f| f()).collect::<Vec<_>>());
    let names = vec!["b", "a"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<String>>();
    println!("{:?} {:?}", names, Some(3).map(Some));
    let firsts: Option<Vec<char>> = names.iter().map(|n| n.chars().next()).collect();
    println!("{:?}", firsts);
    println!(
        "{}",
        (1..=5)
            .map(|x| {
                if x == 3 {
                    return 0;
                }
                x
            })
            .fold(0, |a, b| a * 10 + b)
    );
}

trait Speaker {
    fn line(&self) -> String;
}
impl<T: Animal> Speaker for T {
    fn line(&self) -> String {
        format!("{} ({} legs)", self.speak(), self.legs())
    }
}
