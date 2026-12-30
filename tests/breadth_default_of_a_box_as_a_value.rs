use std::collections::HashMap; use std::error::Error;
struct Raw([u8]); impl Raw { fn b(b: Box<[u8]>) -> Box<Raw> { unsafe { Box::from_raw(Box::into_raw(b) as *mut Raw) } } } impl Default for Box<Raw> { fn default() -> Self { Raw::b(Box::new([1, 2])) } }
type M = HashMap<u8, Box<dyn Error>>; struct Ex { map: Option<Box<M>> }
type BoxError = Box<dyn Error + Send + Sync>; type Plain = Box<dyn Error>; type V = Vec<u8>; type BS = Box<str>;
fn e(x: i32) -> Result<i32, BoxError> { if x > 0 { Ok(x) } else { Err(BoxError::from("neg")) } }
fn main() { let mut x = Ex { map: None }; x.map.get_or_insert_with(Box::default).insert(1, "a".into()); println!("{:?}", x.map.as_ref().unwrap().get(&1).unwrap().to_string());
 let r: Option<Box<Raw>> = None; println!("{:?}", &r.unwrap_or_else(Box::default).0); println!("{:?} {}", e(1), e(-1).unwrap_err()); println!("{} {:?} {}", Plain::from(String::from("s")), V::from("ab"), BS::from("q")); let d = Box::<Raw>::default(); println!("{}", d.0.len()); }
