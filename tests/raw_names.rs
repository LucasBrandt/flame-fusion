#[allow(non_camel_case_types)] #[derive(Debug, Clone, Copy, PartialEq, Hash, Eq, PartialOrd, Ord)] enum E { r#type, r#fn(i32), r#match { r#in: i32, x: i32 }, plain }
#[allow(non_camel_case_types)] #[derive(Debug, Default)] struct r#struct { r#mod: i32, r#self_: i32, end: i32, class: i32 }
#[derive(Debug)] struct r#abc(i32);
#[derive(Debug)] struct Unit;
#[derive(Debug)] enum Neg { A = -5, B, C = 10 }
#[derive(Debug)] enum Opt { None, Some(i32), Ok, Err }
trait r#trait { fn r#loop(&self) -> i32; } impl r#trait for i32 { fn r#loop(&self) -> i32 { *self } }
macro_rules! mk { ($n:ident, $($v:ident),*) => { #[derive(Debug)] #[allow(non_camel_case_types)] enum $n { $($v),* } impl $n { fn all() -> Vec<&'static str> { vec![$(stringify!($v)),*] } } } }
mk!(K, r#as, r#box, b);
fn r#return(r#let: i32) -> i32 { r#let + 1 }
const r#CONST: i32 = 4; static r#if: i32 = 5;
fn main() {
  println!("{:?} {:?} {:?} {:?}", E::r#type, E::r#fn(1), E::r#match { r#in: 1, x: 2 }, E::plain); println!("{:?} {:?}", r#struct::default(), r#abc(1)); println!("{:#?}", E::r#match { r#in: 1, x: 2 });
  match E::r#fn(3) { E::r#type => println!("t"), E::r#fn(r#ref) => println!("{} {ref}", r#ref), E::r#match { r#in, .. } => println!("{}", r#in), _ => () }
  println!("{} {} {:?} {} {}", Neg::A as i32, Neg::B as i32, Neg::C, 5.r#loop(), r#return(2)); println!("{:?} {:?} {:?} {:?}", Opt::None, Opt::Some(1), Opt::Ok, Opt::Err); println!("{:?} {:?} {:?} {:?}", K::r#as, K::r#box, K::b, K::all()); println!("{} {}", r#CONST, r#if); println!("{}", std::any::type_name::<E>()); println!("{:?}", E::r#type < E::plain);
  let s = r#struct { r#mod: 1, ..Default::default() }; let r#struct { r#mod, .. } = s; println!("{mod}");
}
