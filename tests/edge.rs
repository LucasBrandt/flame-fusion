use std::collections::HashMap;
use std::fmt::Debug;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
enum Op {
    Add = b'+',
    Sub = b'-',
    Mul = b'*',
}
impl TryFrom<char> for Op {
    type Error = String;
    fn try_from(c: char) -> Result<Self, String> {
        match c {
            '+' => Ok(Op::Add),
            '-' => Ok(Op::Sub),
            '*' => Ok(Op::Mul),
            _ => Err(format!("bad op {c}")),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
enum Ast {
    Num(i64),
    Bin(Box<Ast>, Op, Box<Ast>),
    Neg(Box<Ast>),
}
fn eval(a: &Ast) -> Option<i64> {
    Some(match a {
        Ast::Num(n) => *n,
        Ast::Neg(x) => eval(x)?.checked_neg()?,
        Ast::Bin(l, op, r) => {
            let (l, r) = (eval(l)?, eval(r)?);
            match op {
                Op::Add => l.checked_add(r)?,
                Op::Sub => l.checked_sub(r)?,
                Op::Mul => l.checked_mul(r)?,
            }
        }
    })
}
fn simplify(a: Ast) -> Ast {
    match a {
        Ast::Bin(l, Op::Mul, r) if *l == Ast::Num(1) => simplify(*r),
        Ast::Bin(l, op, r) => Ast::Bin(Box::new(simplify(*l)), op, Box::new(simplify(*r))),
        Ast::Neg(x) => match *x {
            Ast::Neg(y) => simplify(*y),
            o => Ast::Neg(Box::new(simplify(o))),
        },
        n => n,
    }
}
struct Machine {
    regs: [i32; 4],
    pc: usize,
    stack: Vec<i32>,
    trace: bool,
}
enum Ins {
    Load(usize, i32),
    AddR(usize, usize),
    Jnz(usize, isize),
    Dec(usize),
    Push(usize),
    Halt,
}
impl Machine {
    fn run(&mut self, prog: &[Ins]) -> Result<usize, String> {
        let mut steps = 0;
        loop {
            steps += 1;
            if steps > 1000 {
                return Err("too long".into());
            }
            match prog.get(self.pc).ok_or_else(|| format!("pc {}", self.pc))? {
                &Ins::Load(r, v) => self.regs[r] = v,
                Ins::AddR(a, b) => self.regs[*a] += self.regs[*b],
                Ins::Jnz(r, off) => {
                    if self.regs[*r] != 0 {
                        self.pc = (self.pc as isize + off) as usize;
                        continue;
                    }
                }
                Ins::Dec(r) => self.regs[*r] -= 1,
                Ins::Push(r) => self.stack.push(self.regs[*r]),
                Ins::Halt => {
                    if self.trace {
                        println!("halt after {steps}");
                    }
                    return Ok(steps);
                }
            }
            self.pc += 1;
        }
    }
}
#[derive(Clone, Debug, Default)]
struct Cfg {
    name: String,
    opts: HashMap<String, Vec<u8>>,
    lim: Option<u32>,
    pt: (i32, f64),
    nested: Inner,
}
#[derive(Clone, Debug, Default, PartialEq)]
struct Inner {
    a: [u8; 3],
    s: String,
}
struct Lru<K, V> {
    cap: usize,
    order: Vec<K>,
    map: HashMap<K, V>,
}
impl<K: Clone + Eq + std::hash::Hash + Debug, V> Lru<K, V> {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            order: Vec::with_capacity(cap),
            map: HashMap::new(),
        }
    }
    fn touch(&mut self, k: &K) {
        if let Some(i) = self.order.iter().position(|x| x == k) {
            let k = self.order.remove(i);
            self.order.push(k);
        }
    }
    fn get(&mut self, k: &K) -> Option<&mut V> {
        if self.map.contains_key(k) {
            self.touch(k);
            self.map.get_mut(k)
        } else {
            None
        }
    }
    fn put(&mut self, k: K, v: V) -> Option<K> {
        let mut ev = None;
        if self.map.insert(k.clone(), v).is_some() {
            self.touch(&k);
            return None;
        }
        if self.order.len() == self.cap {
            let old = self.order.remove(0);
            self.map.remove(&old);
            ev = Some(old);
        }
        self.order.push(k);
        ev
    }
}
fn permute<T: Clone>(v: &mut Vec<T>, k: usize, out: &mut Vec<Vec<T>>) {
    if k == v.len() {
        out.push(v.clone());
        return;
    }
    for i in k..v.len() {
        v.swap(k, i);
        permute(v, k + 1, out);
        v.swap(k, i);
    }
}
fn lcs(a: &str, b: &str) -> String {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut t = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            t[i][j] = if a[i - 1] == b[j - 1] {
                t[i - 1][j - 1] + 1
            } else {
                t[i - 1][j].max(t[i][j - 1])
            };
        }
    }
    let (mut i, mut j) = (a.len(), b.len());
    let mut out = vec![];
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            out.push(a[i - 1]);
            i -= 1;
            j -= 1;
        } else if t[i - 1][j] >= t[i][j - 1] {
            i -= 1
        } else {
            j -= 1
        }
    }
    out.iter().rev().collect()
}
fn bits(n: u32) -> String {
    (0..8)
        .rev()
        .map(|i| if n >> i & 1 == 1 { '1' } else { '0' })
        .collect()
}
fn collatz(n: u64) -> impl Iterator<Item = u64> {
    std::iter::successors(Some(n), |&x| {
        if x == 1 {
            None
        } else if x % 2 == 0 {
            Some(x / 2)
        } else {
            Some(3 * x + 1)
        }
    })
}
fn main() {
    let e = Ast::Bin(
        Box::new(Ast::Num(1)),
        Op::Mul,
        Box::new(Ast::Neg(Box::new(Ast::Neg(Box::new(Ast::Bin(
            Box::new(Ast::Num(4)),
            Op::Sub,
            Box::new(Ast::Num(6)),
        )))))),
    );
    println!("{:?} {:?}", eval(&e), simplify(e.clone()));
    println!(
        "{:?} {:?} {}",
        Op::try_from('+'),
        Op::try_from('%'),
        Op::Mul as u8 as char
    );
    let r: Result<Op, _> = '-'.try_into();
    println!("{r:?}");
    println!("{:?}", eval(&Ast::Neg(Box::new(Ast::Num(i64::MIN)))));
    let mut m = Machine {
        regs: [0; 4],
        pc: 0,
        stack: vec![],
        trace: true,
    };
    println!(
        "{:?} {:?} {:?}",
        m.run(&[
            Ins::Load(0, 5),
            Ins::Load(1, 3),
            Ins::AddR(2, 1),
            Ins::Push(2),
            Ins::Dec(0),
            Ins::Jnz(0, -3),
            Ins::Halt
        ]),
        m.regs,
        m.stack
    );
    m.pc = 9;
    println!("{:?}", m.run(&[]));
    let c = Cfg {
        name: "n".into(),
        lim: Some(3),
        ..Default::default()
    };
    let mut d = c.clone();
    d.nested.a[1] = 7;
    d.opts.entry("k".into()).or_default().extend([1, 2]);
    d.pt.1 += 0.5;
    println!("{:?}\n{:?} {}", c, d, c.nested == Inner::default());
    println!("{:#?}", d);
    let mut l = Lru::new(2);
    println!("{:?}", l.put("a", 1));
    println!("{:?}", l.put("b", 2));
    *l.get(&"a").unwrap() += 10;
    println!("{:?} {:?}", l.put("c", 3), l.get(&"b").is_none());
    println!("{:?}", l.order);
    let mut out = vec![];
    permute(&mut vec![1, 2, 3], 0, &mut out);
    println!("{out:?}");
    println!(
        "{} {} {:?}",
        lcs("AGGTAB", "GXTXAYB"),
        bits(0b1010_0110),
        collatz(6).collect::<Vec<_>>()
    );
    let mut grid = vec![vec![0i32; 4]; 3];
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, c) in row.iter_mut().enumerate() {
            *c = (x as i32 - 1) * (y as i32 + 1);
        }
    }
    let flat: Vec<i32> = grid.concat();
    println!(
        "{:?} {:?} {:?}",
        flat,
        grid.iter().map(|r| r.iter().sum::<i32>()).max(),
        grid.iter().flatten().filter(|&&x| x < 0).count()
    );
    let mx = flat.iter().copied().fold(i32::MIN, i32::max);
    println!("{mx} {:?}", flat.iter().min_by_key(|x| (*x - 2).abs()));
    let mut fns: Vec<(&str, fn(f64) -> f64)> = vec![("sin", f64::sin), ("sq", |x| x * x)];
    fns.push(("neg", |x| -x));
    for (n, f) in &fns {
        print!("{n}={:.3} ", f(2.0));
    }
    println!();
    let s = "ünïcödé";
    println!(
        "{} {} {:?} {:?}",
        s.len(),
        s.chars().count(),
        s.char_indices().nth(2),
        s.to_uppercase()
    );
    println!("{:?}", s.bytes().take(3).collect::<Vec<u8>>());
    let mut cs: Vec<char> = s.chars().collect();
    cs.sort();
    cs.dedup();
    println!("{}", cs.iter().collect::<String>());
    let v: Vec<u32> = Vec::from([3, 1, 2]);
    let (min, max) = v
        .iter()
        .fold((u32::MAX, 0), |(lo, hi), &x| (lo.min(x), hi.max(x)));
    println!(
        "{min} {max} {:?}",
        v.iter().map(|&x| x as f32 / 2.0).collect::<Vec<_>>()
    );
    println!(
        "{:?} {:?}",
        v.chunks(2).map(|c| c.to_vec()).collect::<Vec<_>>(),
        v.iter()
            .rev()
            .enumerate()
            .map(|(i, x)| i as u32 * x)
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        v.iter()
            .zip(v.iter().skip(1))
            .map(|(a, b)| *a as i32 - *b as i32)
            .collect::<Vec<_>>()
    );
    let o: Option<&u32> = v.iter().find(|&&x| x > 5);
    println!("{:?} {}", o, o.map_or("none".to_string(), |x| x.to_string()));
    println!(
        "{:?}",
        "3 4 x 5"
            .split(' ')
            .flat_map(|s| s.parse::<i32>())
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        (1..=3)
            .flat_map(|i| (0..i).map(move |j| (i, j)))
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        vec!["a", "b"].into_iter().cycle().take(5).collect::<String>()
    );
    let mut it = (1..10).into_iter();
    let small: Vec<_> = it.by_ref().take_while(|x| *x < 4).collect();
    println!("{small:?} {:?}", it.collect::<Vec<_>>());
    let mut arr2 = [[1, 2], [3, 4]];
    let row = arr2[0];
    arr2[0][0] = 100;
    println!("{row:?} {arr2:?}");
    let mut a3 = arr2;
    a3[1] = row;
    println!("{:?} {:?}", arr2, a3);
    let t = (arr2, 5);
    let mut u = t;
    u.0[0][1] = 0;
    println!("{:?} {:?}", t, u);
    let mut st = [Inner::default(), Inner::default()];
    st[0].s.push('z');
    println!("{:?}", st);
    println!("{}", i64::pow(2, 40) + 10i64.pow(3));
    println!(
        "{:?} {:?}",
        u8::from_str_radix("ff", 16),
        i8::from_str_radix("-81", 16).is_err()
    );
}
