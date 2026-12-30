use std::fmt; use std::cell::Cell;
struct D(&'static str);
impl fmt::Display for D { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { print!("[{}]", self.0); f.pad(self.0) } }
fn d(s: &'static str) -> D { print!("({s})"); D(s) }
thread_local! { static N: Cell<i32> = Cell::new(0); }
struct C; 
impl fmt::Display for C { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { N.set(N.get() + 1); write!(f, "c{}", N.get()) } }
fn c() -> C { N.set(N.get() * 2); C }
struct P;
impl fmt::Display for P { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("in fmt") } }
fn p() -> P { println!("made p"); P }
fn id<T>(t: T) -> T { t }
fn main() {
    println!("a{}b{}", d("1"), d("2"));
    let t = format!("a{}b{}", d("1"), d("2")); println!("{t}");
    println!("a{}b{}", c(), c());
    println!("a{}b{}", c(), c());
    println!("a{}b{}", id(format_args!("{}", d("1"))), d("2"));
    println!("a{0}b{0}", format_args!("{}", d("1")));
    println!("a{0}b{0}{1}", c(), format_args!("{:?}", d("1").0));
    let r = std::panic::catch_unwind(|| println!("{}{}", p(), p()));
    println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| { let v: Vec<i32> = vec![]; println!("{}{}", d("8"), v[id(0)]) });
    println!("{}", r.is_err());
    eprintln!("a{}b{}", d("1"), d("2"));
    assert!(d("0").0 == "0", "{}{}", d("1"), d("2"));
    std::panic::set_hook(Box::new(|i| println!("{:?} {:?}", i.payload().downcast_ref::<&str>(), i.payload().downcast_ref::<String>())));
    let _ = std::panic::catch_unwind(|| panic!("{}{}", d("1"), d("2")));
    let _ = std::panic::catch_unwind(|| panic!("{}", "x"));
    let _ = std::panic::catch_unwind(|| panic!("a{}", "x"));
    let _ = std::panic::catch_unwind(|| panic!("{}", format_args!("x")));
    let _ = std::panic::catch_unwind(|| panic!("b{}", format_args!("x")));
    let _ = std::panic::catch_unwind(|| unreachable!("{}", "x"));
    let _ = std::panic::catch_unwind(|| unreachable!("a{}", 1));
    let _ = std::panic::catch_unwind(|| unreachable!("a{}", 'a'));
    let _ = std::panic::catch_unwind(|| todo!("{}", "x"));
    let _ = std::panic::catch_unwind(|| todo!("x"));
    let _ = std::panic::catch_unwind(|| todo!());
    let _ = std::panic::catch_unwind(|| unimplemented!("{}", format_args!("x")));
    let _ = std::panic::catch_unwind(|| assert!(id(false), "{}", "x"));
    let _ = std::panic::catch_unwind(|| assert!(id(false), "a{}", "x"));
    let _ = std::panic::catch_unwind(|| assert!(id(false), "a{}", 'x'));
    let _ = std::panic::catch_unwind(|| assert_eq!(1, id(2), "a{}", "x"));
    let _ = std::panic::catch_unwind(|| panic!("{}", 3));
    let _ = std::panic::catch_unwind(|| panic!("a{}", b'a'));
    const M: &str = "m";
    let _ = std::panic::catch_unwind(|| panic!("{}", M));
    let _ = std::panic::catch_unwind(|| panic!("{M}"));
    let _ = std::panic::catch_unwind(|| panic!("a{M}"));
    let _ = std::panic::catch_unwind(|| None::<i32>.expect("x"));
    let _ = std::panic::catch_unwind(|| unreachable!("{M}"));
    let _ = std::panic::catch_unwind(|| unreachable!());
}
