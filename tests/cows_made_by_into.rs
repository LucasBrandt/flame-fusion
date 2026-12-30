// What a Cow holds follows from what goes into it, also through an `I: Into<Cow<'a, S>>`: S is not left open.
use std::borrow::Cow;
use std::fmt;
pub struct Gen<'a, S: 'a + ToOwned + ?Sized> where <S as ToOwned>::Owned: fmt::Debug { n: u8, s: Cow<'a, S> }
pub type Text<'a> = Gen<'a, str>;
trait AnyWrite { type Wstr: ?Sized; type Error; fn write_str(&mut self, s: &Self::Wstr) -> Result<(), Self::Error>; }
impl<'a> AnyWrite for dyn fmt::Write + 'a { type Wstr = str; type Error = fmt::Error; fn write_str(&mut self, s: &str) -> Result<(), fmt::Error> { fmt::Write::write_str(self, s) } }
impl<'a> AnyWrite for dyn std::io::Write + 'a { type Wstr = [u8]; type Error = std::io::Error; fn write_str(&mut self, s: &[u8]) -> Result<(), std::io::Error> { std::io::Write::write_all(self, s) } }
impl<'a, S: 'a + ToOwned + ?Sized> Gen<'a, S> where <S as ToOwned>::Owned: fmt::Debug, &'a S: AsRef<[u8]> {
    fn write_any<W: AnyWrite<Wstr = S> + ?Sized>(&self, w: &mut W) -> Result<(), W::Error> { w.write_str(self.s.as_ref()) }
}
fn paint<'a, I, S: 'a + ToOwned + ?Sized>(n: u8, x: I) -> Gen<'a, S> where I: Into<Cow<'a, S>>, <S as ToOwned>::Owned: fmt::Debug { Gen { n, s: x.into() } }
impl<'a> fmt::Display for Text<'a> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let w: &mut dyn fmt::Write = f; self.write_any(w) } }
trait Kind { fn kind(&self) -> &'static str; }
impl Kind for Gen<'_, str> { fn kind(&self) -> &'static str { "text" } }
impl Kind for Gen<'_, [u8]> { fn kind(&self) -> &'static str { "bytes" } }
impl Kind for Gen<'_, std::path::Path> { fn kind(&self) -> &'static str { "path" } }
fn held<'a, S: ToOwned + ?Sized + 'a>(x: impl Into<Cow<'a, S>>) -> usize where Cow<'a, S>: std::fmt::Debug { let c: Cow<S> = x.into(); println!("{c:?}"); std::mem::size_of_val(&*c) }
fn main() {
    println!("{} {} {} {}", paint(1, "a").kind(), paint(1, String::new()).kind(), paint(1, vec![1u8]).kind(), paint(1, std::path::PathBuf::from("a")).kind());
    println!("{} {} {}", paint(1, &[1u8, 2][..]).kind(), paint(1, &String::new()).kind(), paint(1, Cow::from("x")).kind());
    println!("{} {}", held(vec![1u16, 2]), held("abc"));
 println!("{}", paint(1, "a")); println!("{} {}", paint(1, "a").n, paint(1, String::from("b"))); }
