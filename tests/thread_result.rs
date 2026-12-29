fn a() -> std::thread::Result<()> { std::thread::spawn(|| ()).join()?; Ok(()) }
fn b() -> std::fmt::Result { Ok(()) }
type R<T> = std::thread::Result<T>;
fn c() -> R<i32> { let x = std::thread::spawn(|| { if true { panic!("boom") } 1 }).join()?; Ok(x) }
fn main() { println!("{:?} {:?}", a(), b()); let e = c(); println!("{}", e.unwrap_err().downcast_ref::<&str>().unwrap()); }
