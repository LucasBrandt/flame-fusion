//# anstream = "1"
use anstream::{adapter::strip_str, AutoStream, ColorChoice};
use std::io::Write;
fn main() {
    anstream::println!("\x1b[1mbold\x1b[0m plain {}", 5);
    let mut s = AutoStream::new(Vec::new(), ColorChoice::Never);
    write!(s, "\x1b[31mred\x1b[0m").unwrap();
    println!("{:?}", s.into_inner());
    println!("{}", strip_str("\x1b[32mgreen\x1b[0m"));
}
