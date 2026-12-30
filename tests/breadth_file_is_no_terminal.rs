mod poly {
    pub trait IsTerminal { fn is_terminal(&self) -> bool; }
    impl IsTerminal for std::fs::File { fn is_terminal(&self) -> bool { std::io::IsTerminal::is_terminal(self) } }
}
fn main() {
    use poly::IsTerminal;
    let f = std::fs::File::open("/dev/null").unwrap();
    println!("{} {}", f.is_terminal(), std::io::IsTerminal::is_terminal(&f));
}
