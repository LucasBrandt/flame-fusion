// Types that inference leaves open for long: numbers with traits for references to them, `impl Trait` made of numbers, one `impl Deref`.
mod a2 {
    use std::rc::Rc; use std::sync::Arc;
    trait Get { fn get(self) -> isize; }
    impl<'a> Get for &'a isize { fn get(self) -> isize { *self } }
    pub fn main() {
        let x: Box<_> = 6.into();
        println!("y={}", x.get());
        let x: Box<_> = 6u8.into();
        println!("y={}", x.leading_zeros());
        let x: Arc<_> = 2.5f32.into();
        println!("y={}", x.sqrt());
        let x: Rc<_> = 6u16.into();
        println!("y={}", x.leading_zeros());
        let x: Box<_> = 7.into();
        let y: u64 = *x;
        println!("{y}");
        let z: Box<i64> = 9.into();
        println!("{z}");
        let z: Box<f64> = 9f32.into2();
        println!("{z}");
    }
    trait I2 { fn into2(self) -> Box<f64>; }
    impl I2 for f32 { fn into2(self) -> Box<f64> { Box::new(self as f64) } }
}

mod a3 {
    trait Get { fn get(self) -> isize; }
    impl<'a> Get for &'a isize { fn get(self) -> isize { *self } }
    trait Up { fn up(&self) -> u8; }
    impl Up for u8 { fn up(&self) -> u8 { *self + 1 } }
    trait Two { fn two(self) -> String; }
    impl Two for &u64 { fn two(self) -> String { "u64".into() } }
    impl Two for &String { fn two(self) -> String { "S".into() } }
    pub fn main() {
        let x = 6;
        println!("y={}", x.get());
        let x = Box::new(7);
        println!("y={}", x.get());
        let x = &8;
        println!("y={}", x.get());
        let x = Box::new(9);
        println!("y={}", x.up());
        let x = Box::new(255 - 1);
        println!("y={}", x.up());
        let x = Box::new(255 - 1);
        println!("y={}", x.two());
    }
}

mod b2 {
    use std::fmt::Display;
    #[derive(Debug)] struct W<T>(T);
    impl<T> From<W<T>> for Vec<T> { fn from(w: W<T>) -> Vec<T> { vec![w.0] } }
    fn a<T>(t: T) -> impl Into<Vec<T>> { W(t) }
    fn b<T: Display>(t: T) -> impl Display { t }
    fn c<T: Clone>(t: T) -> impl Into<Option<T>> + Clone { t }
    fn d<T>(t: T) -> impl Into<Vec<T>> + Into<Option<Vec<T>>> { vec![t] }
    fn e<T: TryInto<u8>>(t: T) -> impl TryInto<u8> { t }
    pub fn main() {
        let mut v = a(1).into(); v.push(300u16); println!("{:?}", v);
        println!("{}", b(4).to_string().len());
        println!("{:?}", c(4).clone().into().map(|x| x + 1));
        println!("{:?}", c("x").into().unwrap().len());
        let v: Vec<_> = d('c').into(); println!("{:?}", v);
        println!("{:?}", e(300).try_into().is_ok());
        println!("{:?}", e(200i64).try_into().ok());
    }
}

mod b3 {
    use std::hash::{Hash, Hasher, DefaultHasher};
    use std::fmt::{Debug, Display};
    fn a<T: PartialOrd + Copy>(t: T) -> impl PartialOrd + Copy { t }
    fn b<T: Ord + Debug>(t: T) -> impl Ord + Debug { t }
    fn c<T: Hash>(t: T) -> impl Hash { t }
    fn d<T: Clone + Debug>(t: T) -> impl Clone + Debug { t }
    fn e<T>(t: Vec<T>) -> impl IntoIterator<Item = T> { t }
    fn f<T: std::ops::Add<Output = T> + Copy>(t: T) -> impl std::ops::Add<Output = T> { t }
    fn g<T>(t: T) -> impl AsRef<[T]> { [t] }
    fn h<T: Default>(_: T) -> impl Default + Debug { 5u8 }
    fn i<T: Display>(t: T) -> impl ToString { t }
    pub fn main() {
        println!("{:?}", a(1).partial_cmp(&a(2)));
        println!("{:?}", b(1).cmp(&b(2)));
        println!("{:?}", b(1).max(b(2)));
        let mut s = DefaultHasher::new(); c(1u8).hash(&mut s); println!("{}", s.finish() > 0);
        let mut s = DefaultHasher::new(); c(1).hash(&mut s); println!("{}", s.finish() > 0);
        println!("{:?}", d(1).clone());
        for x in e(vec![1, 2]).into_iter() { println!("{x}"); }
        for x in e(vec![1, 2]) { println!("{x}"); }
        println!("{:?}", g(3).as_ref().len());
        println!("{}", i(3).to_string());
        let x: Box<_> = 'c'.into(); println!("{}", *x);
    }
}

mod b5 {
    use std::error::Error; use std::rc::Rc;
    #[derive(Debug)] struct P(i32);
    #[derive(Debug)] struct E1; impl std::fmt::Display for E1 { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("e1") } } impl Error for E1 {}
    fn run() -> Result<(), Box<dyn Error>> { let e: Box<_> = E1.into(); Err(e) }
    pub fn main() {
        let x: Box<_> = 'c'.into(); println!("{}", *x);
        let x: Rc<_> = P(3).into(); println!("{}", x.0);
        println!("{}", run().unwrap_err());
        let e: Box<dyn Error> = E1.into(); println!("{e}");
        let e: Box<dyn Error + Send + Sync> = "abc".into(); println!("{e}");
    }
}

mod m1 {
    use std::ops::Deref;
    trait T2 { fn f(&self) -> i32 { 7 } }
    impl T2 for u32 {}
    struct Bar<T>(T, u32);
    impl Deref for Bar<u8> { type Target = dyn T2; fn deref(&self) -> &(dyn T2 + 'static) { &self.1 } }
    struct Baz<T>(T, u32);
    impl Deref for Baz<u8> { type Target = u32; fn deref(&self) -> &u32 { &self.1 } }
    struct Q<T>(T, String);
    impl Deref for Q<u8> { type Target = String; fn deref(&self) -> &String { &self.1 } }
    pub fn main() {
        let b = Bar(0, 0); println!("{}", b.f());
        let b = Bar(Default::default(), 0); println!("{}", b.f()); println!("{:?}", b.0);
        let mut b = None; if b.is_none() { b = Some(Bar(Default::default(), 0)); } println!("{}", b.as_ref().unwrap().f());
        let b = Baz(250, 0); println!("{} {:?}", b.f(), b.0.checked_add(9));
        let b = Baz(250, 3); println!("{} {:?}", b.pow(2), b.0.checked_add(9));
        let b = Q(250, String::new()); println!("{} {:?}", b.len(), b.0.checked_add(9));
        let b = Q(250, String::new()); println!("{} {:?}", *b == "", b.0.checked_add(9));
        let b = Q(Default::default(), String::from("a")); println!("{} {:?}", b.len(), b.0);
        let mut b: Option<Bar<_>> = None; let mut first = true; loop { if !first { b.as_ref().unwrap().f(); break; } b = Some(Bar(Default::default(), 0)); first = false; } println!("{:?}", b.unwrap().0);
    }
}

mod d2 {
    use std::cell::Cell;
    #[derive(Default)] struct N { next: Cell<*const N>, v: Vec<i32>, s: &'static str }
    #[derive(Default)] struct L { head: *mut N, tail: *mut Vec<i32>, st: *const String, p: (*const u8, u8) }
    pub fn main() {
        let l = L::default(); println!("{} {} {} {}", l.head.is_null(), l.tail.is_null(), l.st.is_null(), l.p.0.is_null());
        let mut n = N::default(); n.v.push(1); let p: *mut N = &mut n; unsafe { (&mut (*p).v).push(2); (*p).next.set(p); println!("{:?} {}", (*(*p).next.get()).v, { let q = unsafe { &*p }; q.s.len() }); }
        let e: &mut [i32] = Default::default(); println!("{}", e.len());
        let e: &mut str = Default::default(); println!("{}", e.len());
        let mut l: L = Default::default(); let mut v = vec![1]; l.tail = &mut v; unsafe { (&mut *l.tail).push(5); } println!("{:?}", v);
        let p = std::mem::take(&mut l.tail); println!("{} {}", p.is_null(), l.tail.is_null());
    }
}

fn main() {
    a2::main();
    a3::main();
    b2::main();
    b3::main();
    b5::main();
    m1::main();
    d2::main();
}
