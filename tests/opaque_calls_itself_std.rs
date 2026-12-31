// The same with traits of std's, whose methods are found in other ways.
mod iterators {
    use std::fmt::{Debug, Display};
    fn it(n: u32) -> impl Iterator<Item = u32> {
        if n > 0 { println!("sum {}", it(n - 1).map(|x| x + 1).sum::<u32>()); for x in it(n - 1) { print!("{} ", x.pow(2)); } println!(); }
        let mut v: Vec<u32> = (0..n).collect(); v.push(n); v.into_iter()
    }
    fn items(n: u32) -> impl Iterator<Item = impl Display + Debug> {
        if n > 0 { for x in items(n - 1) { println!("{} {:?} {}", x, x, x.to_string()); } }
        (0..n).map(|x| format!("<{}>", x))
    }
    fn into(n: u32) -> impl IntoIterator<Item = u32> + Clone {
        if n > 0 { let l = into(n - 1); for x in l.clone() { print!("{} ", x + 1); } println!("{}", l.into_iter().count()); }
        vec![n; n as usize]
    }
    pub fn main() { for x in it(3) { println!("{}", x); } for x in items(3) { println!("{}", x); } println!("{}", into(3).into_iter().sum::<u32>()); }
}

mod operators {
    use std::fmt::{Debug, Display};
    fn shown(n: u32) -> impl Display { if n > 0 { println!("{} {}", shown(n - 1), shown(n - 1).to_string().len()); } format!("[{}]", n) }
    fn dbg(n: u32) -> impl Debug + Clone + PartialEq { if n > 0 { let a = dbg(n - 1); let b = a.clone(); println!("{:?} {}", a, a == b); } (n, "x") }
    fn f(n: u32) -> impl Fn(u32) -> u32 { if n > 0 { println!("f {}", f(n - 1)(10)); let g = f(n - 1); println!("g {}", g(5)); } move |x| x * 10 + n }
    fn ord(n: u32) -> impl Ord + Copy + Debug { if n > 0 { println!("{:?} {:?}", ord(n - 1).max(ord(n - 1)), ord(n - 1).cmp(&ord(n - 1))); } n as i64 - 100 }
    fn add(n: u32) -> impl std::ops::Add<u32, Output = u32> { if n > 0 { println!("{}", add(n - 1) + 3); } n }
    fn conv(n: u32) -> impl Into<String> { if n > 0 { let s: String = conv(n - 1).into(); println!("{}", s); } "abc" }
    fn asr(n: u32) -> impl AsRef<str> { if n > 0 { println!("{}", asr(n - 1).as_ref().len()); } "abc".to_string() }
    pub fn main() { println!("{}", shown(3)); println!("{:?}", dbg(2)); println!("{}", f(3)(1)); println!("{:?}", ord(2)); println!("{}", add(2) + 1); let s: String = conv(2).into(); println!("{}", s); println!("{}", asr(2).as_ref()); }
}

mod futures {
    use std::future::Future; use std::pin::Pin; use std::task::{Context, Poll, Waker};
    trait Foo { fn name(&self) -> String; }
    impl Foo for u32 { fn name(&self) -> String { format!("u{}", self) } }
    fn run<F: Future>(f: F) -> F::Output { let mut f = Box::pin(f); let mut cx = Context::from_waker(Waker::noop()); loop { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return x; } } }
    async fn fact(n: u64) -> u64 { if n == 0 { 1 } else { n * Box::pin(fact(n - 1)).await } }
    async fn deep(n: u32) -> impl Foo { if n > 0 { println!("{}", Box::pin(deep(n - 1)).await.name()); } n }
    fn fut(n: u32) -> impl Future<Output = u32> { if n > 0 { println!("{}", run(fut(n - 1)) + 1); } async move { n } }
    fn boxed(n: u32) -> Pin<Box<dyn Future<Output = u32>>> { Box::pin(async move { if n == 0 { 0 } else { boxed(n - 1).await + n } }) }
    pub fn main() { println!("{}", run(fact(5))); println!("{}", run(deep(3)).name()); println!("{}", run(fut(3))); println!("{}", run(boxed(4))); }
}

mod traits {
    use std::io::{Read, Write}; use std::hash::{Hash, Hasher}; use std::borrow::Borrow; use std::error::Error; use std::ops::*; use std::str::FromStr;
    fn rd(n: u8) -> impl Read { if n > 0 { let mut s = String::new(); rd(n - 1).read_to_string(&mut s).unwrap(); println!("{:?}", s); let mut b = [0; 1]; println!("{:?}", rd(n - 1).read(&mut b).unwrap()); println!("{}", rd(n - 1).bytes().count()); } std::io::Cursor::new(vec![b'a' + n; n as usize]) }
    fn wr(n: u8) -> impl Write { if n > 0 { let mut w = wr(n - 1); write!(w, "hi {}", n).unwrap(); w.write_all(b"x").unwrap(); w.flush().unwrap(); } Vec::new() }
    fn hs(n: u8) -> impl Hash { if n > 0 { let mut h = std::collections::hash_map::DefaultHasher::new(); hs(n - 1).hash(&mut h); println!("{}", h.finish() != 1); } (n, "a") }
    fn bo(n: u8) -> impl Borrow<str> { if n > 0 { println!("{}", bo(n - 1).borrow().len()); } String::from("abc") }
    fn er(n: u8) -> impl Error { if n > 0 { println!("{} {}", er(n - 1), er(n - 1).source().is_none()); } u8::from_str("x").unwrap_err() }
    fn ix(n: u8) -> impl Index<usize, Output = u8> { if n > 0 { println!("{}", ix(n - 1)[1] + 1); } vec![n, n + 1] }
    fn ne(n: i8) -> impl Neg<Output = i8> + Copy { if n > 0 { println!("{}", -ne(n - 1)); } n }
    fn no(n: u8) -> impl Not<Output = u8> { if n > 0 { println!("{}", !no(n - 1)); } n }
    fn aa(n: u8) -> impl AddAssign<u8> + std::fmt::Debug { if n > 0 { let mut x = aa(n - 1); x += 4; println!("{:?}", x); } n }
    fn am(n: u8) -> impl AsMut<[u8]> { if n > 0 { let mut x = am(n - 1); x.as_mut()[0] = 9; println!("{:?}", x.as_mut()); } vec![n, 2] }
    fn ti(n: u32) -> impl TryInto<u8> { if n > 0 { println!("{}", ti(n - 1).try_into().is_ok()); } 255 + n }
    fn ex(n: u8) -> impl Extend<u8> + std::fmt::Debug { if n > 0 { let mut x = ex(n - 1); x.extend([1, 2]); println!("{:?}", x); } vec![n] }
    fn po(n: u8) -> impl PartialOrd { if n > 0 { println!("{} {}", po(n - 1) < po(n - 1), po(n - 1) == po(n - 1)); } n }
    fn ts(n: u8) -> impl ToString { if n > 0 { println!("{}", ts(n - 1).to_string()); } n }
    pub fn main() { rd(2); wr(2); hs(2); println!("{}", bo(2).borrow()); er(2); println!("{}", ix(2)[0]); ne(2); no(2); aa(2); am(2); ti(2); ex(2); po(2); ts(2); }
}

mod more_traits {
    use std::hash::{Hash, Hasher, BuildHasher}; use std::ops::{RangeBounds, Bound}; use std::fmt::{Write, Display, Debug}; use std::error::Error; use std::collections::*;
    fn hr(n: u8) -> impl Hasher { if n > 0 { let mut h = hr(n - 1); 5u32.hash(&mut h); h.write_u8(3); println!("{}", h.finish() == 0); } std::collections::hash_map::DefaultHasher::new() }
    fn bh(n: u8) -> impl BuildHasher { if n > 0 { let h = bh(n - 1); println!("{}", h.hash_one(3) == h.hash_one(3)); } std::hash::RandomState::new() }
    fn rb(n: u32) -> impl RangeBounds<u32> { if n > 0 { let r = rb(n - 1); println!("{} {:?}", r.contains(&3), r.start_bound()); } n..5 }
    fn fw(n: u8) -> impl Write + Display { if n > 0 { let mut w = fw(n - 1); w.write_str("abc").unwrap(); write!(w, "{}", 4).unwrap(); w.write_char('c').unwrap(); println!("{}", w); } String::from("x") }
    fn er(n: u8) -> Result<impl Display, impl Error> { if n > 0 { match er(n - 1) { Ok(x) => println!("ok {}", x), Err(e) => println!("err {}", e) } } if n % 2 == 0 { Ok(n) } else { Err(std::fmt::Error) } }
    fn own(n: u8) -> impl ToOwned<Owned = String> { if n > 0 { let o: String = own(n - 1).to_owned(); println!("{}", o); } String::from("x") }
    fn arr(n: u8) -> [impl Debug; 2] { if n > 0 { let [a, b] = arr(n - 1); println!("{:?} {:?}", a, b); println!("{:?}", arr(n - 1)); for x in arr(n - 1) { println!("{:?}", x); } } [n, n + 1] }
    fn map(n: u8) -> HashMap<u8, impl Display + Clone> { let mut m = if n > 0 { map(n - 1) } else { HashMap::new() }; if n > 0 { println!("{}", m[&(n - 1)]); if let Some(x) = m.get(&0) { println!("{}", x.clone()); } } m.insert(n, format!("v{}", n)); m }
    fn grow(n: u8) -> Vec<impl Display> { let mut v = if n > 0 { grow(n - 1) } else { vec![] }; v.push(n); for x in v.iter().rev() { print!("{} ", x); } println!(); v }
    fn cmp(n: u32) -> impl Ord + Copy + Debug + Default + Hash { if n > 0 { let mut v = vec![cmp(n - 1), cmp(0)]; v.sort(); println!("{:?} {:?} {:?}", v, v.iter().max(), v[0] == v[1]); let mut s = BTreeSet::new(); s.insert(cmp(n - 1)); println!("{:?}", s); let h: HashSet<_> = v.into_iter().collect(); println!("{}", h.len()); } n }
    pub fn main() { hr(2); bh(2); rb(2); println!("{}", fw(2)); er(3).ok(); let _ = own(2).to_owned(); arr(2); println!("{}", map(3).len()); println!("{}", grow(3).len()); cmp(2); }
}

mod asynchronous {
    use std::future::Future; use std::pin::Pin; use std::task::{Context, Poll, Waker}; use std::ops::Deref;
    trait Foo { fn name(&self) -> String; }
    struct S(u32); impl S { fn name(&self) -> &str { "INHERENT" } } impl Foo for S { fn name(&self) -> String { format!("S{}", self.0) } }
    fn run<F: Future>(f: F) -> F::Output { let mut f = Box::pin(f); let mut cx = Context::from_waker(Waker::noop()); loop { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return x; } } }
    async fn a(n: u32) -> impl Foo { if n > 0 { let x = Box::pin(a(n - 1)).await; println!("{}", x.name()); } S(n) }
    async fn b(n: u32) -> Box<impl Deref<Target = impl Foo>> { if n > 0 { let x = Box::pin(b(n - 1)).await; println!("{}", x.name()); } Box::new(Box::new(S(n))) }
    fn c(n: u32) -> impl Future<Output = impl Foo> { let before = if n > 0 { run(c(n - 1)).name() } else { "start".into() }; println!("{}", before); async move { S(n) } }
    fn d(n: u32) -> Pin<Box<impl Future<Output = u32>>> { if n > 0 { println!("{}", run(d(n - 1)) + 1); } Box::pin(async move { n }) }
    async fn e(n: u32) -> Vec<impl Foo> { let mut v = if n > 0 { Box::pin(e(n - 1)).await } else { Vec::new() }; for x in &v { print!("{} ", x.name()); } println!(); v.push(S(n)); v }
    pub fn main() { println!("{}", run(a(3)).name()); println!("{}", run(b(2)).name()); println!("{}", run(c(2)).name()); println!("{}", run(d(2))); println!("{}", run(e(3)).len()); }
}

fn main() {
    iterators::main();
    operators::main();
    futures::main();
    traits::main();
    more_traits::main();
    asynchronous::main();
}
