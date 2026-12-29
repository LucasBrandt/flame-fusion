//# utf8parse = "0.2"
use utf8parse::{Parser, Receiver};
struct Out(String);
impl Receiver for Out {
    fn codepoint(&mut self, c: char) { self.0.push(c) }
    fn invalid_sequence(&mut self) { self.0.push('?') }
}
fn main() {
    let (mut p, mut o) = (Parser::new(), Out(String::new()));
    for b in b"h\xc3\xa9\xff\xf0\x9f\x98\x80\xe2z" { p.advance(&mut o, *b) }
    println!("{}", o.0);
}
