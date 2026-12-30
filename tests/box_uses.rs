// What one can do with a Box of a number, in a program that asks where it is.

mod part_g {
pub fn main() {
    let mut five = Box::<u32>::new_uninit();
    five.write(5);
    let p = five.as_ptr();
    let five: Box<u32> = unsafe { five.assume_init() };
    println!("{five} {}", p == &*five as *const u32);
    let b = Box::map(five, |x| x + 1);
    println!("{b}");
    let c = Box::write(Box::new_uninit(), 7u8);
    println!("{c} {}", *c + 1);
    let z = unsafe { Box::<u16>::new_zeroed().assume_init() };
    println!("{z}");
    let mut x = Box::new(1); match x { y => { x = Box::new(2); println!("{y} {x}"); } }
    match &x { y => println!("{}", **y + 1) }
    if let Some(ref mut q) = Some(Box::new(4)) { **q += 1; println!("{q}"); }
    match (Box::new(1), 2) { (a, b) => println!("{}", *a + b) }
    let t = [Box::new('a'), Box::new('b')]; let [m, n] = t; println!("{m}{n}");
    let mut v = vec![Box::new(3), Box::new(1), Box::new(2)]; v.sort(); println!("{v:?} {:?}", v.iter().max()); v.sort_by(|a, b| b.cmp(a)); println!("{v:?}");
    println!("{}", v.iter().map(|x| **x).sum::<i32>()); println!("{:?}", v.iter().min_by_key(|x| (***x - 2).abs()));
    let mut h = std::collections::HashMap::new(); h.insert(Box::new(1), Box::new("a")); println!("{:?} {:?}", h.get(&1), h.get(&Box::new(1))); *h.get_mut(&1).unwrap() = Box::new("b"); println!("{:?}", h[&1]);
    println!("{} {}", Box::new(1) < Box::new(2), Box::new(1.5) == Box::new(1.5)); println!("{:?}", Box::new(1).cmp(&Box::new(0)));
    let d: Box<Option<Box<i32>>> = Default::default(); println!("{d:?}"); let s: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + 1); println!("{}", s(1));
    println!("{:>4}|{:<4}|{:04}", Box::new(7), Box::new('c'), Box::new(5)); println!("{:#?}", Box::new(Some(1)));
}
}

mod part_n {
trait W { fn w(&self) -> String; }
impl W for i32 { fn w(&self) -> String { "i32".into() } }
impl<T: W + ?Sized> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } }
struct B(Box<Box<u8>>);
trait K { fn k(&self) -> &'static str; }
impl K for u8 { fn k(&self) -> &'static str { "bare" } }
impl K for Box<u8> { fn k(&self) -> &'static str { "boxed" } }
fn kind<T: K>(t: &T) -> &'static str { t.k() }
pub fn main() {
    println!("{}", Box::new(Box::new(1)).w());
    println!("{:?}", Box::new(Box::new(3u8)));
    println!("{}", kind(&Box::new(3u8)));
    let b = B(Box::new(Box::new(9)));
    println!("{} {}", **b.0, kind(&*b.0));
}
}

mod part_f {
#[derive(Debug, Clone)] struct A;
struct R(String);
impl From<Box<&A>> for R { fn from(a: Box<&A>) -> R { R(format!("Box& {:?}", a)) } }
impl From<Box<A>> for R { fn from(a: Box<A>) -> R { R(format!("Box {:?}", a)) } }
pub fn main() { let a = A; println!("{}", R::from(Box::new(&a)).0); println!("{}", R::from(Box::new(A)).0); 
  let q = (1, Box::new(String::new()));
  let f = |(x, q): (i32, Box<String>)| { let g = move || { let q = q; q.len() }; println!("{x} {}", g()); }; f(q); }
}

fn main() {
    part_g::main();
    part_n::main();
    part_f::main();
}
