// exit: 101
// A Display that gives up: what was printed before it stays, and then the program panics.
use std::fmt;

struct Picky(i32);
impl fmt::Display for Picky {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}", self.0)?;
        if self.0 > 1 {
            return Err(fmt::Error);
        }
        f.write_str(">")
    }
}

fn main() {
    println!("{} and {:?}", Picky(1), "text");
    print!("a {} ", Picky(0));
    println!("b {} c", Picky(2));
}
