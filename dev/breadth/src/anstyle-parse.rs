//# anstyle-parse = "1"
use anstyle_parse::{DefaultCharAccumulator, Params, Parser, Perform};
struct Log;
impl Perform for Log {
    fn print(&mut self, c: char) { println!("print {c:?}") }
    fn execute(&mut self, b: u8) { println!("execute {b:02x}") }
    fn csi_dispatch(&mut self, p: &Params, i: &[u8], ignore: bool, c: u8) { println!("csi {:?} {i:?} {ignore} {}", p.iter().collect::<Vec<_>>(), c as char) }
    fn osc_dispatch(&mut self, p: &[&[u8]], bell: bool) { println!("osc {p:?} {bell}") }
}
fn main() {
    let mut p = Parser::<DefaultCharAccumulator>::new();
    for b in "a\x1b[1;38:2:3mé\n\x1b]0;t\x07".bytes() {
        p.advance(&mut Log, b);
    }
}
