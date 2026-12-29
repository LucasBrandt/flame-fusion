//# matchers = "0.2"
use matchers::Pattern;
use std::fmt::Write;
fn main() {
    let p = Pattern::new("aaaaab|a+c").unwrap();
    println!("{} {}", p.matches(&"aaaaab"), p.matches(&"aab"));
    let mut m = p.matcher();
    write!(m, "{}{}", "aa", 'c').unwrap();
    println!("{} {}", m.is_matched(), p.debug_matches(&5));
    println!("{}", Pattern::new("a(").is_err());
}
