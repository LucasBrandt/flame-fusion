trait N: AsRef<str> {} trait O: AsRef<[i32]> + PartialEq<Q> {} struct S(String, Vec<i32>); struct Q;
impl AsRef<[i32]> for S { fn as_ref(&self) -> &[i32] { &self.1 } } impl AsRef<str> for S { fn as_ref(&self) -> &str { &self.0 } } impl PartialEq<i32> for S { fn eq(&self, _: &i32) -> bool { false } } impl PartialEq<Q> for S { fn eq(&self, _: &Q) -> bool { true } }
impl N for S {} impl O for S {} impl N for String {} impl N for &str {}
fn main() { let s = S("x".into(), vec![4, 5]); let v: Vec<Box<dyn N>> = vec![Box::new("a"), Box::new(String::from("b")), Box::new(S("c".into(), vec![]))]; for x in &v { let y: &str = (**x).as_ref(); println!("{y}"); }
 let o: &dyn O = &s; println!("{:?} {} {}", o.as_ref(), *o == Q, *o != Q); let n: &dyn N = &s; println!("{}", n.as_ref()); }
