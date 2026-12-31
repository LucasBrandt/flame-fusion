// Everything that the words could be in 2015, for crates of any edition.
#[macro_export] macro_rules! old_words { ($d:tt) => {
    mod old {
    pub trait Shown { fn shown(&self) -> String; }
    impl Shown for u8 { fn shown(&self) -> String { format!("u8 {}", self) } }
    pub struct dyn<T>(pub T);
    impl<T> dyn<T> { pub fn new(t: T) -> dyn<T> { dyn(t) } pub fn of() -> &'static str { "dyn::of" } }
    pub struct async { pub x: u8 }
    pub struct await(u8);
    pub enum try { gen, async(u8), await { gen: u8 } }
    pub fn gen<async>(try: async) -> async { try }
    macro_rules! dyn { ($d x:expr) => { $d x + 1 } }
    macro_rules! await { ($d x:expr) => { $d x + 2 } }
    macro_rules! async { ($d ($d x:tt)*) => { stringify!($d ($d x)*) } }
    macro_rules! try { ($d x:expr) => { $d x * 10 } }
    fn b(x: &dyn Shown) -> String { x.shown() }
    fn bb(x: Box<dyn Shown + Send>, y: &(dyn Shown), z: &dyn (Shown)) -> String { x.shown() + &y.shown() + &z.shown() }
    fn bare(x: &Shown, y: Box<Shown + 'static>, z: &dyn<u8>, w: Box<dyn Fn(u8) -> u8>, f: &dyn for<'async> Fn(&'async u8) -> &'async u8) -> String { x.shown() + &y.shown() + &z.0.shown() + &w(3).shown() + f(&9).shown().as_str() }
    fn list<'async, 'await>(x: &'async u8, y: &'await u8) -> &'async u8 { x }
    pub fn all() {
        let mut async = 1;
        async = 3;
        async += 1;
        println!("{} {} {}", async, async - 1, -async);
        let async = async { x: 5 };
        println!("{}", async.x);
        if async.x == 5 { println!("five") }
        let try = true;
        if try { println!("try") }
        while try { println!("while"); break }
        match try { true => println!("t"), try => println!("{}", try) }
        try || panic!();
        let c = |async: u8| async + 1;
        let d = |try| try;
        println!("{} {}", c(1), d(2));
        dyn!(3);
        println!("{} {} {} {}", dyn!(3), await!(3), async!(a b), try!(4));
        println!("{} {}", dyn::<u8>::of(), dyn::new(4u8).0);
        println!("{}", dyn(5).0);
        let e = [try::gen, try::async(3), try::await { gen: 4 }];
        for x in &e { match *x { try::gen => println!("gen"), try::async(x) => println!("async {}", x), try::await { gen } => println!("await {}", gen) } }
        println!("{}", gen(4) + gen::<u8>(5));
        println!("{} {} {}", b(&1), bb(Box::new(2), &3, &4), bare(&5, Box::new(6), &dyn(7), Box::new(|x| x + 1), &|x| x));
        println!("{}", list(&1, &2));
        let mut n = 0;
        'async: loop { 'await: while true { n += 1; if n > 3 { break 'async } else { continue 'await } } }
        println!("{}", n);
        let gen = [1, 2, 3];
        println!("{:?} {}", &gen[1..], gen.len());
        let x: *const dyn Shown = &1u8; let y = &2u8 as &dyn Shown; let z = (&3u8 as &Shown).shown();
        println!("{} {}", y.shown(), z);
        struct S { await: u8 } let s = S { await: 1 }; println!("{} {}", s.await, s . await + 1);
        println!("{}", { let gen = 1; let async = 2; async | gen });
        println!("{}", std::mem::size_of::<dyn<u16>>() + std::mem::size_of::<Box<dyn Shown>>());
    }
    }
} }
