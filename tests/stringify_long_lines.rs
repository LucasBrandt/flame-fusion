macro_rules! p { ($($t:tt)*) => { println!("[{}]", stringify!($($t)*)) } }
macro_rules! e { ($e:expr) => { println!("[{}]", stringify!($e)); println!("[{}]", stringify!(let x = $e;)); println!("[{}]", stringify!(f($e, 2))); p!($e) } }
macro_rules! it { ($i:item) => { println!("[{}]", stringify!($i)); println!("[{}]", stringify!(mod a { $i })); } }
macro_rules! st { ($s:stmt) => { println!("[{}]", stringify!($s)); } }
macro_rules! t { ($t:ty) => { println!("[{}]", stringify!($t)); println!("[{}]", stringify!(fn f(a: $t) {})); } }
macro_rules! pt { ($t:pat) => { println!("[{}]", stringify!($t)); } }
macro_rules! b { ($t:block) => { println!("[{}]", stringify!($t)); } }
fn main() {
  e!(aaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbb * cccccccccccccccccccccc - dddddddddddddddddddddd / eeeeeeeeeeeeeeeeeee);
  e!(aaaaaaaaaaaaaaaaaa && bbbbbbbbbbbbbbbbbbbbbbbbb || cccccccccccccccccccccc && ddddddddddddddddddddddd || eeeeeeeeeeeeeeeeeeee == f);
  e!(aaaaaaaaaaaaaaaaaaaa.iter().map(|xxxxxxxxxxx| xxxxxxxxxxx + 1).filter(|yyyyyyyyy| yyyyyyyyy > 3).collect::<Vec<_>>().len());
  e!(foo(aaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbb, bar(cccccccccccccccccccccc, dddddddddddddddddddddd), eeeeeeeee));
  e!([1000000, 2000000, 3000000, 4000000, 5000000, 6000000, 7000000, 8000000, 9000000, 10000000, 11000000, 12000000, 13000000]);
  e!(SomeStruct { aaaaaaaaaaaaaaaaaaaa: 1, bbbbbbbbbbbbbbbbbbbbbbbbbbbb: 2, cccccccccccccccccccccccc: 3, ddddddddddd: 4 });
  e!(if aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb } else if cccccccccccccccccccc { ddddddddddddd } else { eeeeeee });
  e!(match aaaaaaaaaaaaaaaaaaaaaa { Some(bbbbbbbbbbbbbbbbbbbbbbbbbbb) if cccccccccccccccccc => ddddddddddddddddddddddd, None => { let x = 1; x } });
  e!(|aaaaaaaaaaaaaaaaaaaaa: u8, bbbbbbbbbbbbbbbbbbbb: u8| -> u8 { aaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbb + ccccccccccccccccccc });
  e!("a long string that goes on and on and on and on and on and on and on and on and on and on and on" == other_thing);
  e!((aaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, cccccccccccccccccccccccccccccc, dddddddddddddddddddddddddd));
  e!(println!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa {} {}", bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccccc));
  e!(for x in aaaaaaaaaaaaaaaaa..bbbbbbbbbbbbbbbbb { foo(x); if x { continue; } }); e!({ a; b; { c } }); e!(unsafe { a; });
  it!(fn aaaaaaaaaaaaaaaaaaaaaaa(bbbbbbbbbbbbbbbbbbbbbb: Vec<u8>, ccccccccccccccccccc: Option<String>, ddddd: u8) -> Result<(), String> { let x = 1; if x == 1 { return Ok(()); } Err("a".into()) });
  it!(fn a<T>(b: T) where T: Aaaaaaaaaaaaaaaaaaaaaaaaa + Bbbbbbbbbbbbbbbbbbbbbbbbbbbb + Cccccccccccccccccc + Ddddddddd, U: X {}); it!(struct A<T> where T: X { a: Vec<Vec<T>>, #[b] pub(crate) c: u8 });
  it!(enum Aaaaaaaaaaaaaaaaa { Bbbbbbbbbbbbbbbbbbbbb, Cccccccccccccccccccccc(u8, u16), Dddddddddddddddddd { a: u8 }, Eeeeeeeeeeeeeeeee = 3 });
  it!(impl<T: X> Y for Z<T> { type A = B; fn c(&self) -> u8 { self.d.e(1, 2) } }); it!(use aaaaaaaaaaaaaaaaaaaaaaaaa::{bbbbbbbbbbbbbbbbbbbbbbbbb, cccccccccccccccccccccccc::{ddddddddddddddd, eeeeeeeeeeeeeee}};);
  st!(let aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: Vec<u8> = bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb(ccccccccccccccccccccccccccccc, 1)); st!(let Some(x) = y else { return }); 
  t!(HashMap<Aaaaaaaaaaaaaaaaaaaaaaaaaaaaa, Vec<Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb<Cccccccccccccccccccccccc>>>); t!(fn(aaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, cccccccccccc) -> ddddddd);
  pt!(Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa { bbbbbbbbbbbbbbbbbbbbbbbbbbbb: Some(1..=2), ccccccccccccccccccccccccccc, .. }); pt!(a | b | Some(_)); pt!([a, .., b @ ..]); pt!(&mut (ref x, _));
  b!({ let aaaaaaaaaaaaaaaaaaaaaaaaaaaa = bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb + ccccccccccccccccccccccc; loop { break; } });
}
