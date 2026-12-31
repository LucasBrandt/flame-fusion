// Functions that return an `impl Trait` and call themselves: until all of their body is read, what comes back is known by its bounds only.
mod nested {
    use std::ops::Deref;
    trait Foo { fn method(&self) -> String { "default".to_string() } fn twice(&self) -> u32; }
    impl Foo for u32 { fn twice(&self) -> u32 { println!("u32 {}", self); self * 2 } }
    fn nested(n: u32) -> Box<impl Deref<Target = impl Foo>> {
        if n > 0 {
            let got = nested(n - 1);
            println!("{} {}", got.method(), got.twice());
        }
        Box::new(Box::new(n))
    }
    pub fn main() { let x = nested(3); println!("{}", x.twice()); println!("{}", (**x).method()); }
}

mod two {
    trait Foo { fn name(&self) -> String; }
    struct A(u8);
    impl Foo for A { fn name(&self) -> String { format!("A{}", self.0) } }
    struct B<T>(T);
    impl<T: Foo> Foo for B<T> { fn name(&self) -> String { format!("B<{}>", self.0.name()) } }
    fn one(n: u8) -> impl Foo { if n > 0 { println!("one: {}", two(n - 1).name()); } A(n) }
    fn two(n: u8) -> impl Foo { if n > 0 { println!("two: {}", one(n - 1).name()); } B(A(n)) }
    pub fn main() { println!("{}", one(4).name()); println!("{}", two(3).name()); }
}

mod parts {
    trait Foo { fn name(&self) -> String; fn next(self) -> u8 where Self: Sized; }
    struct A(u8);
    impl Foo for A { fn name(&self) -> String { format!("A{}", self.0) } fn next(self) -> u8 { self.0 + 1 } }
    fn show(f: &impl Foo) -> String { f.name() }
    fn eat(f: impl Foo) -> u8 { f.next() }
    fn pair(n: u8) -> (impl Foo, Option<impl Foo>, Vec<impl Foo>) {
        if n > 0 {
            let (a, b, c) = pair(n - 1);
            println!("{} {}", a.name(), show(&a));
            if let Some(b) = &b { println!("some {}", b.name()); }
            for x in &c { println!("each {}", x.name()); }
            println!("{}", c.iter().map(|x| x.name()).collect::<Vec<_>>().join(","));
            println!("{} {}", eat(a), b.map(|b| b.next()).unwrap_or(0));
        }
        (A(n), if n % 2 == 0 { Some(A(n + 10)) } else { None }, vec![A(1), A(n)])
    }
    pub fn main() { pair(3); }
}

mod methods {
    trait Shape { type Unit: std::fmt::Debug + Copy; const N: usize; fn area(&self) -> Self::Unit; fn make() -> Self where Self: Sized; fn grow(&mut self, by: u32); }
    struct Sq(u32);
    impl Shape for Sq { type Unit = u32; const N: usize = 4; fn area(&self) -> u32 { self.0 * self.0 } fn make() -> Sq { Sq(7) } fn grow(&mut self, by: u32) { self.0 += by; } }
    fn n_of<S: Shape>(_: &S) -> usize { S::N }
    fn fresh<S: Shape>(_: &S) -> S { S::make() }
    struct Maker { k: u32 }
    impl Maker {
        fn build(&self, n: u32) -> impl Shape<Unit = u32> {
            if n > 0 {
                let mut s = self.build(n - 1);
                s.grow(self.k);
                println!("{} {}", s.area() + 1, n_of(&s));
                let u = s.area();
                println!("{:?} {}", u, fresh(&s).area());
                let f = |z: u32| { let mut q = self.build(z); q.grow(1); q.area() };
                println!("{}", f(n - 1));
            }
            Sq(n)
        }
        fn open(&self, n: u32) -> Result<impl Shape, String> {
            if n > 9 { return Err("big".into()); }
            if n > 0 { let s = self.open(n - 1)?; let u = s.area(); println!("{:?}", u); let e = self.open(n + 9); if let Err(e) = e { println!("{}", e); } }
            Ok(Sq(n))
        }
    }
    fn gen<T: Clone + std::fmt::Debug>(t: T, n: u32) -> impl Shape { if n > 0 { println!("{:?} {:?}", t, gen((t.clone(), n), n - 1).area()); } Sq(n) }
    pub fn main() { let m = Maker { k: 2 }; println!("{}", m.build(3).area()); println!("{:?}", m.open(3).map(|s| s.area())); println!("{:?}", 1); }
}

mod through_each_other {
    use std::ops::Deref;
    trait Foo { fn name(&self) -> String; }
    struct A(u8);
    impl Foo for A { fn name(&self) -> String { format!("A{}", self.0) } }
    struct B<T>(T);
    impl<T: Foo> Foo for B<T> { fn name(&self) -> String { format!("B<{}>", self.0.name()) } }
    fn one(n: u8) -> impl Foo { if n > 0 { println!("one: {}", two(n - 1).name()); } A(n) }
    fn two(n: u8) -> impl Foo { println!("in two"); B(one(n / 2)) }
    pub fn main() { println!("{}", one(4).name()); println!("{}", two(3).name()); }
}

mod numbers {
    trait Num { type T; fn get(&self) -> Self::T; }
    impl Num for u64 { type T = u64; fn get(&self) -> u64 { *self } }
    impl Num for i32 { type T = i32; fn get(&self) -> i32 { *self } }
    impl<T: Clone> Num for Option<T> { type T = Option<T>; fn get(&self) -> Option<T> { self.clone() } }
    fn rec(n: u32) -> impl Num<T = u64> { let y = if n > 0 { rec(n - 1).get() } else { 5 }; y + 1 }
    fn opt(n: u32) -> impl Num<T = Option<u64>> { let y = if n > 0 { opt(n - 1).get() } else { None }; y.map(|x| x + 1).or(Some(4)) }
    fn big(n: u32) -> impl Num<T = u64> { let mut y = 3_000_000_000; if n > 0 { y += big(n - 1).get(); } y }
    pub fn main() { println!("{}", rec(4).get()); println!("{:?}", opt(3).get()); println!("{}", big(3).get()); }
}

mod themselves {
    trait Foo { fn name(&self) -> String; fn deeper(&self) -> String; }
    impl<T, F: Fn(u32) -> T> Foo for F { fn name(&self) -> String { "function".into() } fn deeper(&self) -> String { self(0); "called".into() } }
    fn foo(n: u32) -> impl Foo { println!("foo {}", n); if n > 0 { println!("{}", foo(0).name()); } foo }
    fn copy() -> impl Copy { copy }
    fn ping() -> impl Copy + Fn() -> u8 { let _x = pong(); || 1 }
    fn pong() -> impl Copy { ping }
    fn a(n: u32) -> impl Foo { if n > 0 { println!("{}", b(n - 1).deeper()); } b }
    fn b(n: u32) -> impl Foo { if n > 0 { println!("{}", a(n - 1).deeper()); } a }
    pub fn main() { println!("{}", foo(2).deeper()); let c = copy(); let _d = (c, c); println!("{}", ping()()); pong(); println!("{}", a(2).name()); }
}

fn main() {
    nested::main();
    two::main();
    parts::main();
    methods::main();
    through_each_other::main();
    numbers::main();
    themselves::main();
}
