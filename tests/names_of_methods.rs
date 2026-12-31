// Functions called what Flame Fusion calls a method, where two traits have one of the same name.
trait Token {
    fn peek(c: u8) -> bool;
    fn size(&self) -> usize;
}
trait Other {
    fn peek(c: u8) -> bool;
    fn size(&self) -> usize;
}
struct Lit;
fn token_peek(c: u8) -> bool {
    c > 3
}
fn other_size(x: &Lit) -> usize {
    fn_other_size(x) + 1
}
fn fn_other_size(_: &Lit) -> usize {
    40
}
fn ask(f: fn(u8) -> bool, c: u8) -> bool {
    f(c)
}
impl Token for Lit {
    fn peek(c: u8) -> bool {
        ask(token_peek, c) && token_peek(c - 1)
    }
    fn size(&self) -> usize {
        1
    }
}
impl Other for Lit {
    fn peek(c: u8) -> bool {
        !token_peek(c)
    }
    fn size(&self) -> usize {
        other_size(self)
    }
}
fn main() {
    println!("{} {} {}", <Lit as Token>::peek(5), <Lit as Token>::peek(4), <Lit as Other>::peek(5));
    println!("{} {}", Token::size(&Lit), Other::size(&Lit));
}
