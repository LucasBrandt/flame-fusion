// exit: 101
// Where panics say they come from: macros, #[track_caller], operators, closures, drops, hooks, threads.
use std::panic::{self, catch_unwind, AssertUnwindSafe, Location};
use std::sync::*;
use std::ops::*;
fn t<T>(name: &str, f: impl FnOnce() -> T) {
    eprintln!("{name}: ");
    let _ = catch_unwind(AssertUnwindSafe(f));
}
#[inline(never)] fn id<T>(x: T) -> T { x }
macro_rules! add { ($a:expr, $b:expr) => { $a + $b } }
macro_rules! twice { ($a:expr) => { add!($a, $a) } }
macro_rules! idx { ($v:ident, $i:expr) => { $v[$i] } }
macro_rules! item { ($n:ident) => { pub fn $n(x: Option<i32>) -> i32 { x.unwrap() } } }
item!(made);
macro_rules! myassert { ($c:expr) => { if !$c { panic!("not {}", stringify!($c)) } } }
trait Shape {
    #[track_caller]
    fn area(&self) -> i32;
    #[track_caller]
    fn twice(&self) -> i32 { self.area() * 2 }
    fn plain(&self) -> i32 { panic!("plain") }
}
struct Sq(i32);
impl Shape for Sq { fn area(&self) -> i32 { if self.0 < 0 { panic!("negative") } self.0 } }
struct Ci;
impl Shape for Ci {
    #[track_caller]
    fn area(&self) -> i32 { None.unwrap() } }
#[track_caller]
fn outer(n: i32) -> i32 { inner(n) }
#[track_caller]
fn inner(n: i32) -> i32 { let v = vec![1, 2]; for i in 0..3 { if i > n { return v[id(9)]; } } 0 }
#[track_caller]
fn with_closure(n: i32) -> i32 { let f = |x: i32| x / n; f(3) }
#[track_caller]
fn loc() -> &'static Location<'static> { Location::caller() }
#[track_caller]
fn generic<T: std::fmt::Debug>(x: Result<T, T>) -> T { x.unwrap() }
#[derive(Clone, Copy, Debug)]
struct V(i32);
impl Add for V { type Output = V; #[track_caller] fn add(self, o: V) -> V { V(self.0 + o.0) } }
impl Index<usize> for V { type Output = i32; #[track_caller] fn index(&self, i: usize) -> &i32 { if i > 0 { panic!("only one") } &self.0 } }
impl AddAssign<i32> for V { #[track_caller] fn add_assign(&mut self, o: i32) { self.0 += o } }
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { eprintln!("drop {}", self.0); if self.0 == "bad" { panic!("in drop") } } }
struct W;
impl W { #[track_caller] fn m(self, x: i32) -> W { if x == 3 { panic!("m") } self } #[track_caller] fn st(x: i32) { assert!(x > 0, "st {x}") } }
const fn cf(x: u32) -> u32 { x - 1 }
fn main() {
    t("add!", || add!(id(i32::MAX), 1));
    t("twice!", || twice!(id(i32::MAX)));
    t("idx!", || { let v = vec![1]; idx!(v, id(3)) });
    t("item!", || made(None));
    t("myassert", || myassert!(1 > id(2)));
    t("area", || Sq(-1).area());
    t("twice", || Sq(-1).twice());
    t("plain", || Sq(-1).plain());
    t("dyn", || { let b: Box<dyn Shape> = Box::new(Sq(-1)); b.area() });
    t("dyn twice", || { let b: Box<dyn Shape> = Box::new(Sq(-1)); b.twice() });
    t("dyn ci", || { let b: &dyn Shape = &Ci; b.area() });
    t("impl", || { fn go(s: &impl Shape) -> i32 { s.area() } go(&Ci) });
    t("outer", || outer(1));
    t("with_closure", || with_closure(0));
    t("generic", || generic::<i32>(Err(3)));
    t("add op", || V(i32::MAX) + V(1));
    t("index op", || V(1)[2]);
    t("add_assign op", || { let mut v = V(i32::MAX); v += 1; v });
    t("chain", || W.m(1)
        .m(2)
        .m(3)
        .m(4));
    t("static", || W::st(0));
    t("const fn", || cf(id(0)));
    t("multi line", || {
        let x = id(vec![1, 2, 3]);
        x.iter()
            .map(|a| a * 2)
            .find(|a| *a > 100)
            .expect("nothing")
    });
    t("args", || std::cmp::max(
        id(1u8) - 1,
        id(1u8)
            - 2,
    ));
    t("ref ops", || &id(i32::MAX) + 1);
    t("i32 method path", || i32::pow(id(10), 20));
    t("Option::expect path", || Option::expect(id(None::<i32>), "via path"));
    t("drop order", || { let _a = D("a"); let _b = D("b"); panic!("first") });
    t("if let", || { if let Some(x) = id(Some(0)) { 1 / x } else { 2 } });
    t("match guard", || match id(0) { x if 1 / x > 0 => 1, _ => 2 });
    t("while", || { let mut n = id(3u32); while n - 1 < 10 { n -= 1; } });
    t("nested closure", || { let f = |x: i32| { let g = |y: i32| x / y; g(0) }; f(1) });
    t("return closure", || { fn mk(n: i32) -> impl Fn(i32) -> i32 { move |x| x / n } mk(0)(4) });
    t("boxed closure", || { let f: Box<dyn Fn(i32) -> i32> = Box::new(|x| 7 / x); f(0) });
    t("format arg", || format!("{} {}", id(1), id(None::<i32>).unwrap()));
    t("println arg", || println!("{}", id(vec![1])[id(4)]));
    t("struct field", || { struct P { a: i32, b: i32 } let p = P { a: 1, b: id(0) }; let P { a, b } = p; a / b });
    t("lazy lock", || { static L: LazyLock<i32> = LazyLock::new(|| panic!("lz")); let _ = catch_unwind(|| *L); *L });
    t("rwlock", || { let m = Arc::new(RwLock::new(1)); let n = m.clone(); let _ = std::thread::spawn(move || { let _g = n.write().unwrap(); panic!("w") }).join(); let _g = m.read().unwrap(); });
    t("question", || { fn f() -> Result<i32, std::num::ParseIntError> { let x: i32 = "x".parse()?; Ok(x) } f().unwrap() });
    t("tuple", || (id(1), id(0u8) - 1));
    t("array", || [id(1), id(0) - i32::MAX - 3]);
    t("shadow str", || { let s = "añb"; s[id(0)..id(2)].len() + s.len() });
    t("cast", || (id(300i32) as u8 as i32 - 300) as u8 / id(0));
    t("bool ops", || id(true) && 1 / id(0) > 0);
    t("unsafe", || unsafe { let p = &id(0) as *const i32; 1 / *p });
    println!("{} {}", loc(), Location::caller());
    let l = loc(); eprintln!("{:?} {} {} {}", l, l.file(), l.line(), l.column());
    let f: fn() -> &'static Location<'static> = loc; eprintln!("{}", f());
    panic::set_hook(Box::new(|info| { eprintln!("HOOK {info} at {:?} thread {:?}", info.location().unwrap(), std::thread::current().name()); }));
    t("hooked", || id(1) / id(0));
    t("hooked2", || panic!("x {}", 1));
    let _ = std::thread::Builder::new().name("w".to_string()).spawn(|| { let v: Vec<i32> = Vec::new(); v[id(0)] }).unwrap().join();
    let _ = panic::take_hook();
    t("resume", || panic::resume_unwind(Box::new("quiet")));
    t("unhooked", || id(1) / id(0));
    let _c = D("c");
    let r: Result<i32, String> = Err("end".into());
    let _d = D("d");
    r.unwrap();
}
