// How far apart two parts of a string or slice are.
trait Offset { fn offset(&self, second: &Self) -> usize; }
impl Offset for [u8] { fn offset(&self, second: &Self) -> usize { let f = self.as_ptr(); let s = second.as_ptr(); s as usize - f as usize } }
impl<'a> Offset for &'a [u8] { fn offset(&self, second: &Self) -> usize { let f = self.as_ptr(); let s = second.as_ptr(); s as usize - f as usize } }
impl Offset for str { fn offset(&self, second: &Self) -> usize { let f = self.as_ptr(); let s = second.as_ptr(); s as usize - f as usize } }
impl<'a> Offset for &'a str { fn offset(&self, second: &Self) -> usize { let f = self.as_ptr(); let s = second.as_ptr(); s as usize - f as usize } }
fn cut<'a>(i: &'a [u8]) -> (&'a [u8], &'a [u8]) { let (a, b) = i.split_at(2); (b, a) }
fn generic<T: Offset + Clone + std::fmt::Debug, F: FnMut(T) -> T>(mut f: F) -> impl FnMut(T) -> usize { move |i: T| { let j = i.clone(); let r = f(i); j.offset(&r) } }
fn main() {
    let a = &b"ab."[..];
    println!("{}", a.offset(&cut(a).0));
    println!("{}", generic(|x| cut(x).0)(&b"ab."[..]));
    println!("{}", generic(|x: &[u8]| &x[1..])(a));
    println!("{}", generic(|x: &str| &x[1..])("abc"));
    println!("{}", generic(|x: &str| &x[x.len()..])("abc"));
    println!("{}", generic(|x: &str| x)("abc"));
    let s = String::from("héllo"); let mut t = &s[..]; let mut seen = vec![];
    while let Some(c) = t.chars().next() { t = &t[c.len_utf8()..]; seen.push(s.as_str().offset(&t)); }
    println!("{:?}", seen);
    println!("{}", s[1..].offset(&s[3..]));
    println!("{}", s.trim_start_matches('h').offset(s.trim_start_matches("hé")));
    println!("{}", generic(|x: &str| x.get(1..).unwrap())("abc"));
    println!("{}", generic(|x: &str| unsafe { x.get_unchecked(x.len()..) })("abc"));
    println!("{:?} {:?}", s.get(2..), s.get(..=2).map(|p| s.as_str().offset(&p)));
    let (x, y) = s.split_once('l').unwrap(); println!("{} {}", s.as_str().offset(&x), s.as_str().offset(&y));
}
