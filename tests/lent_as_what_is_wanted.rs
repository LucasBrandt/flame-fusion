// `as_ref`, `as_mut`, `borrow` and `into` where the program has impls of its own beside std's: what is wanted says which one it is,
// and that may show only later.
#![allow(warnings)]
use std::borrow::*; use std::collections::*; use std::path::*; use std::ffi::*; use std::rc::Rc;
#[derive(Debug, PartialEq)] struct Raw(u8); static RAW: Raw = Raw(1);
#[derive(Debug, PartialEq, Eq, Hash)] struct Key(u8); static KEY: Key = Key(2);
impl AsRef<Raw> for str { fn as_ref(&self) -> &Raw { &RAW } }
impl AsRef<Raw> for String { fn as_ref(&self) -> &Raw { &RAW } }
impl AsRef<Raw> for Vec<u8> { fn as_ref(&self) -> &Raw { &RAW } }
impl AsRef<Raw> for [u8] { fn as_ref(&self) -> &Raw { &RAW } }
impl AsRef<Raw> for Path { fn as_ref(&self) -> &Raw { &RAW } }
impl Borrow<Key> for String { fn borrow(&self) -> &Key { &KEY } }
struct U(String, Vec<u8>);
impl AsRef<str> for U { fn as_ref(&self) -> &str { &self.0 } }
impl AsRef<[u8]> for U { fn as_ref(&self) -> &[u8] { &self.1 } }
impl AsRef<String> for U { fn as_ref(&self) -> &String { &self.0 } }
impl AsRef<Raw> for U { fn as_ref(&self) -> &Raw { &RAW } }
impl AsMut<Vec<u8>> for U { fn as_mut(&mut self) -> &mut Vec<u8> { &mut self.1 } }
impl AsMut<str> for U { fn as_mut(&mut self) -> &mut str { &mut self.0 } }
impl From<U> for String { fn from(u: U) -> String { u.0 } }
impl From<U> for Raw { fn from(u: U) -> Raw { Raw(9) } }
impl From<&str> for Raw { fn from(u: &str) -> Raw { Raw(u.len() as u8) } }
impl From<String> for Raw { fn from(u: String) -> Raw { Raw(7) } }
fn text(t: &str) -> usize { t.len() } fn same<T>(t: T) -> T { t }
fn f0() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    match u.as_ref() { "x" => println!("x"), _ => println!("no") }
}
fn f1() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    match u.as_ref() { Raw(1) => println!("raw"), _ => println!("no") }
}
fn f2() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    match s.as_ref() { Raw(1) => println!("raw"), _ => println!("no") }
}
fn f3() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = s.as_ref(); println!("{}", text(k)); println!("{}", k);
}
fn f4() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = same(s.as_ref()); println!("{}", text(k)); println!("{:?}", k);
}
fn f5() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = u.as_ref(); println!("{}", text(k)); println!("{:?}", k);
}
fn f6() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = Some(s.as_ref()); if let Some("x") = k { println!("yes"); } println!("{:?}", k);
}
fn f7() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let mut k = "z"; println!("{}", k); k = s.as_ref(); println!("{}", k);
}
fn f8() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k; k = s.as_ref(); let q: &Raw = k; println!("{:?} {:?}", k, q);
}
fn f9() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{}", "x" == AsRef::<str>::as_ref(&s)); println!("{:?}", <String as AsRef<Raw>>::as_ref(&s)); println!("{:?}", <str as AsRef<[u8]>>::as_ref(&s));
}
fn f10() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let p: &Path = s.as_ref(); let q: &Raw = p.as_ref(); let r: &OsStr = p.as_ref(); println!("{:?} {:?} {:?}", p, q, r);
}
fn f11() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = if s.len() == 1 { s.as_ref() } else { "none" }; println!("{}", k);
}
fn f12() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = if s.len() == 1 { "none" } else { s.as_ref() }; println!("{}", k);
}
fn f13() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    fn f(s: &String) -> &str { let r = s.as_ref(); r } println!("{}", f(&s));
}
fn f14() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    fn f(s: &String) -> Result<&str, ()> { Ok(s.as_ref()) } println!("{:?}", f(&s));
}
fn f15() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    struct H<'a> { t: &'a str, r: &'a Raw } let h = H { t: s.as_ref(), r: s.as_ref() }; println!("{} {:?}", h.t, h.r);
}
fn f16() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let mut u = u; { let q = u.as_mut(); let w: &mut Vec<u8> = q; w.push(3); } println!("{:?}", u.1);
}
fn f17() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    match s.borrow() { "x" => println!("x"), _ => println!("no") }
}
fn f18() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    match s.borrow() { Key(2) => println!("key"), _ => println!("no") }
}
fn f19() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k: &str = s.borrow(); let q: &Key = s.borrow(); let w: &String = s.borrow(); println!("{} {:?} {}", k, q, w);
}
fn f20() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = s.borrow(); println!("{}", text(k)); println!("{:?}", k);
}
fn f21() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = match u.into() { Raw(9) => 1, _ => 2 }; println!("{}", k);
}
fn f22() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = u.into(); let q: String = k; println!("{}", q);
}
fn f23() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = match "abc".into() { Raw(3) => 1, _ => 2 }; println!("{}", k);
}
fn f24() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = s.into(); let q: Box<str> = k; println!("{}", q);
}
fn f25() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = "ab".into(); let q: Raw = k; println!("{:?}", q); let k = "ab".into(); let q: String = k; println!("{:?}", q);
}
fn f26() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k: Vec<String> = ["a"].iter().map(|x| (*x).into()).collect(); println!("{:?}", k); let k: Vec<Raw> = ["a"].iter().map(|x| (*x).into()).collect(); println!("{:?}", k);
}
fn f27() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let r: Rc<String> = Rc::new("x".into()); let k: &String = r.as_ref(); println!("{}", k); let b: Box<str> = "y".into(); let k: &str = b.as_ref(); println!("{}", k);
}
fn f28() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let r: Rc<str> = "x".into(); match r.as_ref() { "x" => println!("x"), _ => println!("n") } let c: Cow<str> = "x".into(); match c.as_ref() { "x" => println!("x"), _ => println!("n") }
}
fn f29() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let a = [1u8, 2]; match a.as_ref() { [1, 2] => println!("x"), _ => println!("n") } let q: &Raw = a[..].as_ref(); println!("{:?}", q);
}
fn f30() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let o = Some(s.clone()); match o.as_ref() { Some(t) if t == "x" => println!("x"), _ => println!("n") } match o.as_deref() { Some("x") => println!("x"), _ => println!("n") }
}
fn f31() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = (s.as_ref(), 1); if let ("x", 1) = k { println!("yes"); } let w = [s.as_ref(), "b"]; println!("{:?}", w); println!("{:?}", ["b", s.as_ref()]);
}
fn f32() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let m: HashMap<&str, i32> = [("x", 4)].into(); println!("{:?}", m.get(s.as_ref() as &str)); println!("{:?}", m.get::<str>(s.as_ref()));
}
fn f33() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{}", format!("{}{}", text(s.as_ref()), { let t: &str = s.as_ref(); t })); let z = [String::from("a"), String::from("b")]; println!("{}", z.iter().map(|q| q.as_ref()).collect::<Vec<&str>>().join("-"));
}
fn f34() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{:?}", z().iter().map(AsRef::as_ref).collect::<Vec<&str>>()); fn z() -> Vec<String> { vec!["q".into()] } 
}
fn f35() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let mut t: &str = ""; for q in [&s] { t = q.as_ref(); } println!("{}", t); let c = |q: &String| -> usize { let w = q.as_ref(); text(w) }; println!("{}", c(&s));
}
fn f36() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{:?}", <str as AsRef<[u8]>>::as_ref(&s)); println!("{:?}", <String as AsRef<[u8]>>::as_ref(&s));
}
fn f37() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{:?}", AsRef::<[u8]>::as_ref(&s)); println!("{:?}", AsRef::<[u8]>::as_ref("a")); println!("{:?}", AsRef::<Path>::as_ref("a"));  println!("{:?}", AsRef::<OsStr>::as_ref(&s));
}
fn f38() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k: &str = s.borrow(); let w: &String = s.borrow(); println!("{} {}", k, w);
}
fn f39() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = s.into(); let q: Rc<str> = k; println!("{}", q); let k = "a".into(); let q: Box<str> = k; println!("{}", q); let k = "a".into(); let q: PathBuf = k; println!("{:?}", q);
}
fn f40() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    let k = v.into(); let q: Box<[u8]> = k; println!("{:?}", q); let k = "a".into(); let q: Vec<u8> = k; println!("{:?}", q); let k = 5u8.into(); let q: u64 = k; println!("{}", q);
}
fn f41() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{:?}", z().iter().map(AsRef::as_ref).collect::<Vec<&[u8]>>()); fn z() -> Vec<String> { vec!["q".into()] } 
}
fn f42() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{:?}", z().iter().map(Borrow::borrow).collect::<Vec<&str>>()); fn z() -> Vec<String> { vec!["q".into()] } 
}
fn f43() {
    let s = String::from("x");
    let mut v = vec![1u8, 2];
    let u = U("x".into(), vec![1, 2]);
    println!("{:?}", z().iter().map(|x| x.borrow()).collect::<Vec<&str>>()); fn z() -> Vec<String> { vec!["q".into()] } 
}
fn main() {
    f0();
    f1();
    f2();
    f3();
    f4();
    f5();
    f6();
    f7();
    f8();
    f9();
    f10();
    f11();
    f12();
    f13();
    f14();
    f15();
    f16();
    f17();
    f18();
    f19();
    f20();
    f21();
    f22();
    f23();
    f24();
    f25();
    f26();
    f27();
    f28();
    f29();
    f30();
    f31();
    f32();
    f33();
    f34();
    f35();
    f36();
    f37();
    f38();
    f39();
    f40();
    f41();
    f42();
    f43();
}
