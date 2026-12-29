use std::io::Write;
trait Speak { fn say(&mut self, s: &str); }
struct Loud(u32);
impl Speak for Loud { fn say(&mut self, s: &str) { self.0 += 1; println!("{} {}", self.0, s); } }
impl<T: Speak + ?Sized> Speak for &mut T { fn say(&mut self, s: &str) { print!("via "); (**self).say(s) } }
struct S { raw: std::io::StdoutLock<'static>, l: Loud, v: Vec<u8> }
fn lock<'a>(x: &'a mut std::io::StdoutLock<'static>) -> &'a mut std::io::StdoutLock<'static> { x }
fn same<T>(x: &mut T) -> &mut T { x }
fn all(raw: &mut dyn Write, b: &[u8]) -> std::io::Result<()> { raw.write_all(b)?; raw.write_all(b"\n") }
fn speak(raw: &mut dyn Speak, b: &str) { raw.say(b); raw.say(b) }
fn main() {
    let mut s = S { raw: std::io::stdout().lock(), l: Loud(1), v: vec![] };
    all(&mut same(&mut s.v), b"hi").unwrap();
    all(&mut same(&mut s.v), b"hi").unwrap();
    println!("{:?}", s.v);
    all(&mut lock(&mut s.raw), b"hello").unwrap();
    all(&mut same(&mut s.raw), b"hello").unwrap();
    let mut r = &mut s.raw;
    all(&mut r, b"hello").unwrap();
    speak(&mut same(&mut s.l), "x");
    speak(&mut s.l, "y");
    let mut r = &mut s.l;
    speak(&mut r, "z");
    let mut b: Box<dyn Speak> = Box::new(same(&mut s.l));
    b.say("b");
    speak(&mut b, "c");
}
impl<T: Speak + ?Sized> Speak for Box<T> { fn say(&mut self, s: &str) { print!("box "); (**self).say(s) } }
