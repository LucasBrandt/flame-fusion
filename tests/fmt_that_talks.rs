// exit: 101
// A Display that prints, panics or gives up: what is before it in the line is out already.
use std::fmt;
use std::io::{BufWriter, LineWriter, Write};

struct Says(u8);

impl fmt::Display for Says {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("ab")?;
        match self.0 {
            0 => panic!("in fmt"),
            1 => return Err(fmt::Error),
            _ => note(self.0),
        }
        f.write_str("cd")
    }
}

fn note(n: u8) {
    println!("(asked {})", n);
}

fn tried<T: fmt::Debug>(what: &str, f: impl FnOnce() -> T) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    println!("\n{}: {:?}", what, r.map_err(|e| e.downcast_ref::<&str>().map(|s| s.to_string())));
}

fn main() {
    println!("a {} b {}", Says(2), Says(3));
    print!("a {} b\n", Says(4));
    println!("{}", format!("a {} b", Says(5)));
    for n in [0, 1] {
        tried("println", || println!("x{}y", Says(n)));
        tried("print", || print!("x{}y", Says(n)));
        tried("format", || format!("x{}y", Says(n)));
        tried("stdout", || write!(std::io::stdout(), "x{}y", Says(n)));
        tried("vec", || { let mut v = Vec::new(); let r = write!(v, "x{}y", Says(n)); (r.is_ok(), v) });
        tried("buffered", || { let mut v = BufWriter::new(Vec::new()); let r = write!(v, "x{}y", Says(n)); (r.is_ok(), v.into_inner().unwrap()) });
        tried("lines", || { let mut v = LineWriter::new(Vec::new()); let r = write!(v, "x{}y", Says(n)); (r.is_ok(), v.into_inner().unwrap()) });
        tried("sink", || write!(std::io::sink(), "x{}y", Says(n)).is_ok());
        tried("empty", || write!(std::io::empty(), "x{}y", Says(n)).is_ok());
    }
    print!("the last {}", Says(0));
}
