// `P: AsRef<Rel>` for a P that is a reference: the impl is that of what it refers to, also if there is one for another type.
use std::borrow::Cow;
#[repr(transparent)]
struct Rel { inner: str }
struct RelBuf { inner: String }
impl Rel {
    fn new<S: AsRef<str> + ?Sized>(s: &S) -> &Rel { unsafe { &*(s.as_ref() as *const str as *const Rel) } }
    fn starts_with_sep(&self) -> bool { self.inner.starts_with('/') }
}
impl AsRef<Rel> for Rel { fn as_ref(&self) -> &Rel { self } }
impl AsRef<Rel> for RelBuf { fn as_ref(&self) -> &Rel { Rel::new(&self.inner) } }
impl AsRef<Rel> for str { fn as_ref(&self) -> &Rel { Rel::new(self) } }
impl AsRef<Rel> for String { fn as_ref(&self) -> &Rel { Rel::new(self) } }
impl<'a> AsRef<Rel> for Cow<'a, str> { fn as_ref(&self) -> &Rel { Rel::new(self) } }
impl AsRef<str> for Rel { fn as_ref(&self) -> &str { &self.inner } }
impl RelBuf {
    fn push<P>(&mut self, path: P) where P: AsRef<Rel> {
        let other = path.as_ref();
        let other = if other.starts_with_sep() { &other.inner[1..] } else { &other.inner[..] };
        if !self.inner.is_empty() { self.inner.push('/'); }
        self.inner.push_str(other);
    }
}
fn main() {
    let mut b = RelBuf { inner: String::new() };
    b.push("a"); b.push("/b"); b.push(String::from("c")); b.push(&String::from("/d")); b.push(Rel::new("e")); b.push(Cow::from("f"));
    let c = RelBuf { inner: "g/h".to_string() };
    b.push(&c); b.push(c);
    fn twice<P: AsRef<Rel>>(p: &P) -> usize { p.as_ref().inner.len() + (&p).as_ref().inner.len() }
    println!("{} {} {}", twice(&"abc"), twice(&&Rel::new("ab")), twice(&&&String::from("a")));
    println!("{}", b.inner);
}
