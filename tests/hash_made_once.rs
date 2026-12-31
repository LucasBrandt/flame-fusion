// `made().hash(&mut h)` makes it once, however many parts of it go in.
mod made {
    use std::hash::{Hash,Hasher};
    fn t() -> (u8, &'static str) { println!("t"); (1, "a") }
    fn u() -> Vec<(u8, String)> { println!("u"); vec![] }
    pub fn main() { let mut h = std::collections::hash_map::DefaultHasher::new(); t().hash(&mut h); u().hash(&mut h); (t(), 5).hash(&mut h); println!("{}", h.finish() != 1); }
}

mod returned {
    use std::hash::{Hash,Hasher}; use std::str::FromStr; use std::error::Error;
    fn hs(n: u8) -> impl Hash { if n > 0 { let mut h = std::collections::hash_map::DefaultHasher::new(); hs(n - 1).hash(&mut h); println!("{}", h.finish() != 1); } (n, "a") }
    fn er(n: u8) -> impl Error { if n > 0 { println!("{} {}", er(n - 1), er(n - 1).source().is_none()); } u8::from_str("x").unwrap_err() }
    pub fn main() { hs(2); println!("--"); er(2); }
}

fn main() {
    made::main();
    returned::main();
}
