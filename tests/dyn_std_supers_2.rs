use std::cmp::Ordering; use std::fmt; use std::io::Write;
struct Foo; struct Q(i32); trait E: PartialEq<i32> + PartialOrd<i32> + fmt::Display {} impl PartialEq<i32> for Q { fn eq(&self, o: &i32) -> bool { self.0 == *o + 1 } } impl PartialOrd<i32> for Q { fn partial_cmp(&self, o: &i32) -> Option<Ordering> { self.0.partial_cmp(&(o + 1)) } }
impl fmt::Display for Q { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "Q{}", self.0) } } impl E for Q {}
fn c(x: &dyn E) { println!("{} {} {} {} {x}", *x == 1, *x != 1, *x < 5, *x >= 1); println!("{:?}", x.partial_cmp(&0)); }
trait W: Write { fn two(&mut self) { self.write_all(b"2\n").unwrap(); } } impl W for Vec<u8> {} struct Up(Vec<u8>); impl Write for Up { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.push(b[0]); Ok(1) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } } impl W for Up {}
fn d(w: &mut dyn W) { w.two(); writeln!(w, "abc").unwrap(); }
trait F: Fn(i32) -> i32 { fn t(&self) -> i32 { self(1) + self(2) } } impl<T: Fn(i32) -> i32> F for T {}

fn main() { c(&Q(2)); let mut v = vec![]; d(&mut v); println!("{v:?}"); let mut u = Up(vec![]); d(&mut u); println!("{:?}", u.0);  let _ = Foo; }
