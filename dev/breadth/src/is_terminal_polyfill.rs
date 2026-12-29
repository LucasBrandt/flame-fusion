//# is_terminal_polyfill = "1"
use is_terminal_polyfill::IsTerminal;
fn main() {
    let f = std::fs::File::open("/dev/null").unwrap();
    println!("{}", f.is_terminal());
}
