// exit: 101
use std::fmt; use std::io::{self, BufWriter, Write};
struct Bad; impl fmt::Display for Bad { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("<")?; Err(fmt::Error) } }
fn main() { let mut o = BufWriter::new(io::stdout()); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| write!(o, "a{}", Bad))); println!("{:?}", r.is_err()); let mut v = Vec::new(); let _ = write!(v, "a{}", Bad); }
