// Names written as raw ones, in each edition.
#[derive(Debug, Default, Clone, Copy)] struct r#gen { r#gen: u8, r#async: u8, r#foo: u8, r#union: u8, r#try: u8, r#type: u8 }
mod r#union { pub mod r#foo { pub fn at() -> &'static str { module_path!() } } }
mod r#gen2 { pub mod r#gen { pub mod r#try { pub mod r#dyn { pub fn at() -> &'static str { module_path!() } pub struct S; } } } }
macro_rules! s { ($($t:tt)*) => { stringify!($($t)*) } }
macro_rules! e { ($t:expr) => { stringify!($t) } }
macro_rules! i { ($t:ident) => { (stringify!($t), concat!(stringify!($t), "")) } }
macro_rules! t { ($t:ty) => { stringify!($t) } }
fn said(f: impl FnOnce()) { let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_err(); println!("{}", e.downcast_ref::<String>().cloned().unwrap_or_else(|| e.downcast_ref::<&str>().unwrap().to_string())); }
enum E { r#Self1, r#async, r#gen }
impl std::fmt::Debug for E { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(match self { E::r#async => stringify!(E::r#async), _ => "x" }) } }
fn r#async() -> u8 { 1 }
pub fn run() {
    let v: r#gen = r#gen::default();
    println!("{:?}", v);
    println!("{} {}", r#union::foo::at(), r#gen2::r#gen::r#try::r#dyn::at());
    println!("{}", std::any::type_name::<r#gen2::r#gen::r#try::r#dyn::S>());
    println!("{} {} {:?} {}", s!(r#gen r#async r#foo r#union), e!(r#gen + r#foo.r#union), i!(r#gen), t!(r#gen<r#foo>));
    let (r#foo, r#union, r#try, r#type) = (1, 2, 3, 4);
    said(|| assert!(r#foo > r#union));
    said(|| assert!(v.r#gen > v.r#async));
    said(|| assert!(v.r#foo > v.r#try));
    said(|| assert!(v.r#type > r#type));
    said(|| assert!(r#async() > r#try && r#union::r#foo::at() == ""));
    said(|| assert!(matches!(E::r#gen, E::r#async)));
    said(|| assert!({ let r#gen = 1; r#gen } > 1));
    said(|| assert!(s!(r#gen) == "x"));
    println!("{foo} {}", r#type, r#foo = 3);
}
