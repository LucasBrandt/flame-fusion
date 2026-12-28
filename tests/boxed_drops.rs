struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn a() { let o: Option<Box<D>> = Some(D("a")).map(|d| Box::new(d)); println!("{}", o.is_some()); }
fn b() { let o = Some(Box::new(D("b"))); println!("{}", o.is_some()); }
fn c() { let o = Box::new(D("c")); println!("{}", o.0); }
fn d() { let o = Some(D("d")); println!("{}", o.is_some()); }
fn e() { let p = Some(D("e")).map(Box::new); println!("{}", p.is_some()); let v: Vec<Box<u8>> = vec![1u8, 2].into_iter().map(Box::new).collect(); println!("{:?}", v); }
fn main() { a(); b(); e(); c(); d(); }
