// Closures that own nothing and closures that do, through the same generic functions: only the latter drop anything.
use std::mem::size_of_val;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn find(xs: &[u32], mut eq: impl FnMut(&u32) -> bool) -> Option<usize> {
    let f = move |i: usize| eq(&xs[i]);
    run(xs.len(), f)
}

fn run<F: FnMut(usize) -> bool>(n: usize, mut f: F) -> Option<usize> {
    for i in 0..n {
        if f(i) {
            println!("found");
            return Some(i);
        }
    }
    None
}

struct Held<F> {
    f: F,
    n: u8,
}

impl<F: Fn(u8) -> u8> Held<F> {
    fn call(self) -> u8 {
        let Held { f, n } = self;
        let r = f(n);
        println!("called");
        r
    }
}

fn pick<F: Fn(u8) -> u8>(first: bool, f: F, g: F) -> F {
    if first { f } else { g }
}

fn adder(d: Noisy) -> impl Fn(u8) -> u8 {
    move |x| x + d.0
}

fn plain(n: u8) -> impl Fn(u8) -> u8 {
    move |x| x + n
}

fn later<F: FnOnce() -> u8>(f: F) -> impl FnOnce() -> u8 {
    move || f() + 1
}

fn twice<F: FnMut() -> u8 + Clone>(mut f: F) -> [u8; 4] {
    let mut g = f.clone();
    [f(), f(), g(), f.clone()()]
}

fn main() {
    let xs = [1, 2, 3];
    let key = 2;
    println!("{:?} {}", find(&xs, |x| *x == key), size_of_val(&key));
    let n = Noisy(3);
    println!("{:?}", find(&xs, move |x| { let n = &n; *x == n.0 as u32 }));
    println!("after");
    println!("{}", Held { f: |x| x * 2, n: 4 }.call());
    let d = Noisy(5);
    println!("{}", Held { f: move |x| { let d = &d; x * d.0 }, n: 4 }.call());
    println!("{}", pick(true, adder(Noisy(6)), adder(Noisy(7)))(1));
    println!("{}", pick(false, plain(6), plain(7))(1));
    let e = Noisy(8);
    println!("{} {}", later(|| 1)(), later(move || { let e = e; e.0 })());
    let mut count = 0;
    println!("{:?}", twice(move || { count += 1; count }));
    println!("{count}");
    let some: Option<Held<_>> = Some(Held { f: adder(Noisy(9)), n: 0 });
    let none = Some(Held { f: plain(1), n: 0 });
    println!("{}", some.is_some() && none.is_some());
    let words = vec![String::from("a")];
    let has = |w: &str| words.iter().any(|x| x == w);
    let all: [&dyn Fn(&str) -> bool; 2] = [&has, &|w| !has(w)];
    println!("{} {}", all[0]("a"), all[1]("a"));
}
