use std::borrow::Cow; #[derive(Clone)] struct Pd<'a> { b: std::slice::Iter<'a, u8> } impl Iterator for Pd<'_> { type Item = u8; fn next(&mut self) -> Option<u8> { self.b.next().map(|b| b + 1) } }
impl<'a> From<Pd<'a>> for Cow<'a, [u8]> { fn from(i: Pd<'a>) -> Self { if i.b.len() > 2 { Cow::Owned(i.collect()) } else { Cow::Borrowed(i.b.as_slice()) } } }
fn low(i: Cow<'_, [u8]>) -> usize { i.len() * 100 + i[0] as usize } fn pd(b: &[u8]) -> Pd<'_> { Pd { b: b.iter() } }
impl<'a> Pd<'a> { fn dec(self) -> Result<Cow<'a, str>, std::str::Utf8Error> { match self.clone().into() { Cow::Borrowed(b) => match std::str::from_utf8(b) { Ok(s) => Ok(s.into()), Err(e) => Err(e) }, Cow::Owned(b) => match String::from_utf8(b) { Ok(s) => Ok(s.into()), Err(e) => Err(e.utf8_error()) } } } }
fn go(r: Cow<'_, [u8]>) -> usize { low(match pd(&r).into() { Cow::Owned(v) => Cow::Owned(v), Cow::Borrowed(_) => r }) }
fn main() { println!("{} {}", go(Cow::Borrowed(b"ab")), go(Cow::Borrowed(b"abc"))); println!("{:?} {:?}", pd(b"ab").dec(), pd(b"abc").dec()); let c: Cow<[u8]> = pd(b"xyz").into(); println!("{c:?}"); let s: Cow<str> = "a".into(); println!("{s}"); }
