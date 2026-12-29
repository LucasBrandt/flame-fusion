// exit: 101
use std::fmt; use std::io::Write;
struct Bad; impl fmt::Display for Bad { fn fmt(&self, _: &mut fmt::Formatter) -> fmt::Result { Err(fmt::Error) } }
fn main() {
    let mut v: Vec<u8> = Vec::new();
    let r = std::panic::catch_unwind(|| { let mut v: Vec<u8> = Vec::new(); let r = writeln!(v, "{}", 
       Bad); r.is_err() });
    println!("{:?}", r);
    write!(&mut v, "a{}", Bad).unwrap();
}
