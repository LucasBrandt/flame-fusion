// exit: 101
// What was printed before a Display panicked, whatever made it: and nobody gets into the middle of a line.
use std::fmt::{self, Display, Debug, Write as _}; use std::io::Write; use std::cell::RefCell; use std::panic::{catch_unwind, AssertUnwindSafe as A}; use std::thread; use std::time::Duration;
struct Ix(Vec<i32>); impl Display for Ix { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "[{} ", self.0[0])?; write!(f, "{}]", self.0[1]) } }
struct Un(Option<u8>); impl Debug for Un { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("un ")?; write!(f, "{}", self.0.unwrap()) } }
struct Sub(u8); impl Display for Sub { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "sub {}", helper(self.0)) } } fn helper(x: u8) -> u8 { deeper(x) } fn deeper(x: u8) -> u8 { x - 1 }
struct Rc2(RefCell<i32>); impl Display for Rc2 { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "rc {}", self.0.borrow()) } }
#[derive(Debug)] struct Holds { a: i32, u: Un } #[derive(Debug)] enum En { V(Vec<Un>) } fn genr<T: Display>(t: T) { println!("gen {t} end"); }
struct Slow(i32); impl Display for Slow { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { for i in 0..3 { write!(f, "{}", self.0 * 1)?; thread::sleep(Duration::from_millis(i)); } Ok(()) } }
fn main() {
    let t = |f: &dyn Fn()| { let r = catch_unwind(A(|| f())); println!("|{}", r.is_err()); };
    t(&|| println!("a {} b", Ix(vec![1]))); t(&|| println!("a {} b", Ix(vec![1, 2]))); t(&|| print!("p {:?}", Un(None))); t(&|| println!("{:?}", Holds { a: 1, u: Un(None) })); t(&|| println!("{:#?}", Holds { a: 1, u: Un(None) })); t(&|| println!("{:?}", En::V(vec![Un(Some(1)), Un(None)]))); t(&|| println!("x {}", Sub(0))); t(&|| genr(Sub(0))); t(&|| genr(&Ix(vec![]))); t(&|| { let b: Box<dyn Display> = Box::new(Sub(0)); println!("dyn {b}"); }); let r = Rc2(RefCell::new(1)); t(&|| { let _g = r.0.borrow_mut(); println!("cell {r}"); }); t(&|| println!("cell {r}"));
    t(&|| eprintln!("err {} b", Ix(vec![1]))); let mut o = std::io::stdout(); t(&|| writeln!(std::io::stdout().lock(), "lock {}", Sub(0)).unwrap()); writeln!(o, "fine {}", Sub(2)).unwrap(); let s = RefCell::new(String::new()); t(&|| write!(s.borrow_mut(), "str {}", Sub(0)).unwrap()); println!("{:?}", s.try_borrow().map(|s| s.clone())); let v = RefCell::new(Vec::new()); t(&|| write!(v.borrow_mut(), "vec {}", Ix(vec![7])).unwrap()); println!("{:?}", String::from_utf8(v.borrow().clone())); println!("{:?}", catch_unwind(|| format!("{}", Sub(0))).is_err());
    let hs: Vec<_> = (1..5).map(|_| thread::spawn(move || for _ in 0..5 { println!("{}", Slow(1)); println!("111"); })).collect(); for h in hs { h.join().unwrap(); }
    println!("{} {}", thread::spawn(|| { println!("inner {}", Slow(2)); 5 }).join().unwrap(), Slow(3));
    println!("last {}", Ix(vec![]));
}
