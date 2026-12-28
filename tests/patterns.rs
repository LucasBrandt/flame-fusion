use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::*;
use std::fmt;
use std::rc::Rc;
#[derive(Debug, Clone, PartialEq)]
enum Maybe<T> {
    Just(T),
    Nope,
}
impl<T: fmt::Display + Clone + Default> Maybe<T> {
    fn text(&self) -> String {
        match self {
            Maybe::Just(x) => format!("just {}", x),
            Maybe::Nope => format!("nope({})", T::default()),
        }
    }
    fn map<U>(self, f: impl FnOnce(T) -> U) -> Maybe<U> {
        match self {
            Self::Just(x) => Maybe::Just(f(x)),
            Self::Nope => Maybe::Nope,
        }
    }
    fn or_default(&self) -> T {
        if let Maybe::Just(x) = self {
            x.clone()
        } else {
            T::default()
        }
    }
}
trait Observer {
    fn notify(&self, e: &str);
    fn id(&self) -> u32 {
        0
    }
}
struct L {
    id: u32,
    seen: RefCell<Vec<String>>,
}
impl Observer for L {
    fn notify(&self, e: &str) {
        self.seen.borrow_mut().push(format!("{}:{}", self.id, e));
    }
    fn id(&self) -> u32 {
        self.id
    }
}
struct Quiet;
impl Observer for Quiet {
    fn notify(&self, _: &str) {}
}
#[derive(Default)]
struct Bus {
    subs: Vec<Rc<dyn Observer>>,
}
impl Bus {
    fn add(&mut self, o: Rc<dyn Observer>) -> &mut Self {
        self.subs.push(o);
        self
    }
    fn emit(&self, e: &str) {
        self.subs.iter().for_each(|s| s.notify(e));
    }
}
struct Stack<T> {
    v: Vec<T>,
}
impl<T> From<Vec<T>> for Stack<T> {
    fn from(v: Vec<T>) -> Self {
        Stack { v }
    }
}
impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        println!("stack of {} gone", self.v.len());
    }
}
impl<T: Ord + Copy> Stack<T> {
    fn take_max(&mut self) -> Option<T> {
        let m = *self.v.iter().max()?;
        self.v.retain(|x| *x != m);
        Some(m)
    }
    fn update(&mut self, f: impl Fn(&mut T)) {
        self.v.iter_mut().for_each(|x| f(x));
    }
    fn get(&self, i: usize) -> Option<&T> {
        self.v.get(i)
    }
}
struct Graph {
    adj: HashMap<u32, Vec<u32>>,
}
impl Graph {
    fn dfs<'a>(&'a self, n: u32, seen: &mut HashSet<u32>, visit: &mut dyn FnMut(u32)) {
        if !seen.insert(n) {
            return;
        }
        visit(n);
        if let Some(ns) = self.adj.get(&n) {
            for &m in ns {
                self.dfs(m, seen, visit);
            }
        }
    }
    fn topo(&self) -> Vec<u32> {
        let mut deg: BTreeMap<u32, usize> = BTreeMap::new();
        for (k, vs) in &self.adj {
            deg.entry(*k).or_insert(0);
            for v in vs {
                *deg.entry(*v).or_insert(0) += 1;
            }
        }
        let mut out = vec![];
        while let Some((&n, _)) = deg.iter().find(|(_, d)| **d == 0) {
            deg.remove(&n);
            out.push(n);
            if let Some(vs) = self.adj.get(&n) {
                for v in vs {
                    if let Some(d) = deg.get_mut(v) {
                        *d -= 1;
                    }
                }
            }
        }
        out
    }
}
fn norm(s: &str) -> Cow<str> {
    if s.contains(' ') {
        Cow::Owned(s.replace(' ', "_"))
    } else {
        Cow::Borrowed(s)
    }
}
trait Visitor {
    type Out;
    fn num(&mut self, n: f64) -> Self::Out;
    fn add(&mut self, a: Self::Out, b: Self::Out) -> Self::Out;
}
enum Ex {
    N(f64),
    Add(Box<Ex>, Box<Ex>),
}
impl Ex {
    fn accept<V: Visitor>(&self, v: &mut V) -> V::Out {
        match self {
            Ex::N(n) => v.num(*n),
            Ex::Add(a, b) => {
                let x = a.accept(v);
                let y = b.accept(v);
                v.add(x, y)
            }
        }
    }
}
struct Ev;
struct Sh {
    depth: usize,
}
impl Visitor for Ev {
    type Out = f64;
    fn num(&mut self, n: f64) -> f64 {
        n
    }
    fn add(&mut self, a: f64, b: f64) -> f64 {
        a + b
    }
}
impl Visitor for Sh {
    type Out = String;
    fn num(&mut self, n: f64) -> String {
        self.depth += 1;
        n.to_string()
    }
    fn add(&mut self, a: String, b: String) -> String {
        format!("({a} + {b})")
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Lvl {
    Lo = 1,
    Mid = 5,
    Hi = 10,
}
impl Lvl {
    const ALL: [Lvl; 3] = [Lvl::Lo, Lvl::Mid, Lvl::Hi];
    fn cmp_name(&self, o: &Lvl) -> bool {
        format!("{:?}", self) < format!("{:?}", o)
    }
}
struct Tokens<'a> {
    src: &'a str,
}
impl<'a> Iterator for Tokens<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let s = self.src.trim_start();
        if s.is_empty() {
            return None;
        }
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        let (tok, rest) = s.split_at(end);
        self.src = rest;
        Some(tok)
    }
}
fn rpn(s: &str) -> Result<f64, String> {
    let mut st: Vec<f64> = vec![];
    for t in (Tokens { src: s }) {
        let v = match t {
            "+" | "-" | "*" | "/" => {
                let (b, a) = (
                    st.pop().ok_or("empty")?,
                    st.pop().ok_or_else(|| "empty".to_string())?,
                );
                match t {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    _ => a / b,
                }
            }
            n => n.parse().map_err(|_| format!("bad {n}"))?,
        };
        st.push(v);
    }
    if st.len() == 1 {
        Ok(st[0])
    } else {
        Err(format!("left {}", st.len()))
    }
}
fn slices(v: &[i32]) -> String {
    match v {
        [] => "none".into(),
        [a] => format!("one {a}"),
        [a, b] => format!("two {a} {b}"),
        [first, .., last] if first == last => format!("same {first}"),
        [first, mid @ .., last] => format!("{first} {} {last}", mid.len()),
    }
}
fn compose2(fs: Vec<Box<dyn Fn(i32) -> i32>>) -> impl Fn(i32) -> i32 {
    move |x| fs.iter().fold(x, |a, f| f(a))
}
fn main() {
    println!(
        "{} {} {}",
        Maybe::Just(3).text(),
        Maybe::<i32>::Nope.text(),
        Maybe::<String>::Nope.text()
    );
    println!(
        "{:?} {:?} {}",
        Maybe::Just(2).map(|x| x as f64 / 4.0),
        Maybe::<u8>::Nope.map(|x| x + 1),
        Maybe::Just("x".to_string()).or_default()
    );
    let a = Rc::new(L {
        id: 1,
        seen: RefCell::new(vec![]),
    });
    let mut b = Bus::default();
    b.add(a.clone()).add(Rc::new(Quiet)).add(a.clone());
    b.emit("hi");
    println!(
        "{:?} {:?} {}",
        a.seen.borrow(),
        b.subs.iter().map(|s| s.id()).collect::<Vec<_>>(),
        Rc::strong_count(&a)
    );
    {
        let mut s: Stack<i32> = vec![3, 9, 2, 9].into();
        s.update(|x| *x += 1);
        println!("{:?} {:?} {:?}", s.take_max(), s.v, s.get(0));
        let t = Stack::from(vec!['a']);
        println!("{:?}", t.get(5));
    }
    let g = Graph {
        adj: HashMap::from([(1, vec![2, 3]), (2, vec![4]), (3, vec![4]), (4, vec![])]),
    };
    let mut order = vec![];
    g.dfs(1, &mut HashSet::new(), &mut |n| order.push(n));
    println!("{:?} {:?}", order, g.topo());
    println!("{} {} {}", norm("a b"), norm("ab"), norm("x y").len());
    let e = Ex::Add(
        Box::new(Ex::N(1.5)),
        Box::new(Ex::Add(Box::new(Ex::N(2.0)), Box::new(Ex::N(3.0)))),
    );
    let mut sh = Sh { depth: 0 };
    println!("{} {} {}", e.accept(&mut Ev), e.accept(&mut sh), sh.depth);
    println!(
        "{:?} {} {}",
        Lvl::ALL.iter().map(|l| *l as i32).collect::<Vec<_>>(),
        Lvl::Hi > Lvl::Mid,
        Lvl::Hi.cmp_name(&Lvl::Lo)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        rpn("3 4 + 2 *"),
        rpn("1 +"),
        rpn("x"),
        rpn("1 2")
    );
    for v in [&[][..], &[1], &[1, 2], &[7, 8, 7], &[1, 2, 3, 4]] {
        print!("{} | ", slices(v));
    }
    println!();
    println!("{}", compose2(vec![Box::new(|x| x + 1), Box::new(|x| x * 10)])(4));
    let mut fl = vec![2.5, -1.0, 7.25];
    fl.sort_by(|a, b| b.partial_cmp(a).unwrap());
    println!("{fl:?} {:?}", fl.iter().cloned().fold(f64::INFINITY, f64::min));
    let mut names = vec!["bob".to_string(), "Al".into(), "cy".into()];
    names.sort_by_key(|s| s.to_lowercase());
    println!("{names:?}");
    let total: f64 = [1.0f64, 2.0].iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
    println!("{total:.4}");
    let words = ["apple", "bob", "cat"];
    let lens: HashMap<_, _> = words.iter().map(|w| (*w, w.len())).collect();
    let mut ks: Vec<_> = lens.keys().copied().collect();
    ks.sort();
    println!("{ks:?} {}", lens["apple"]);
    let s = String::from("hello");
    let t = s.clone() + " " + &s + "!";
    println!(
        "{t} {} {:?}",
        &t[6..],
        t.chars().filter(|c| "aeiou".contains(*c)).collect::<Vec<_>>()
    );
    let mut c = 0;
    let r = loop {
        c += 1;
        if c % 7 == 0 && c % 5 == 0 {
            break c;
        }
    };
    println!("{r}");
    let v: Vec<i32> = (0..20).collect();
    println!(
        "{:?} {:?}",
        v.iter()
            .filter(|x| *x % 3 == 0)
            .map(|x| x * x)
            .take(4)
            .collect::<Vec<_>>(),
        v.binary_search(&7)
    );
    println!("{:?}", v.iter().skip(2).step_by(5).rev().collect::<Vec<_>>());
    let (l, rr) = v.split_at(3);
    println!("{l:?} {}", rr.len());
    let mut d: VecDeque<_> = (1..=5).collect();
    d.rotate_left(2);
    println!("{d:?} {:?}", d.iter().rev().take(2).collect::<Vec<_>>());
    let text = "line one\nline two\n\nlast";
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        print!("{i}:{l};");
    }
    println!();
    println!("{}", i32::MAX.wrapping_add(1));
    println!(
        "{:?}",
        "a-b_c"
            .split(|c| c == '-' || c == '_')
            .map(str::to_uppercase)
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        std::iter::repeat("ab").take(2).collect::<Vec<_>>().concat()
    );
    let o: Option<Option<i32>> = Some(None);
    println!("{:?} {:?}", o, o.flatten());
    println!(
        "{:?}",
        vec![Some(1), None, Some(3)].into_iter().flatten().sum::<i32>()
    );
    println!(
        "{:?}",
        (1..=4)
            .map(|x| if x < 5 { Ok(x) } else { Err("big") })
            .collect::<Result<Vec<i32>, _>>()
    );
    let z: Vec<(usize, char)> = "xyz".chars().rev().enumerate().collect();
    println!("{z:?}");
    println!(
        "{:5}|{:<5}|{:^5}|{:>5}|{:05}|{:+}|{:#06x}|{:e}",
        42, 42, 42, 42, -42, 42, 255, 1500.0
    );
}
