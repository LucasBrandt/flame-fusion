struct D(&'static str); impl Drop for D { fn drop(&mut self) { print!("drop{} ", self.0); } }
struct P(D, u32); fn p(s: &'static str) -> P { P(D(s), 1) } struct G(D, u32); impl Drop for G { fn drop(&mut self) { print!("G "); } } fn g(s: &'static str) -> G { G(D(s), 1) }
fn main() {
    { _ = p("s").0; print!("body "); } println!(); { _ = g("t").0; print!("body "); } println!(); { p("u").0; print!("body "); } println!(); { let _ = p("v").0.0; print!("body "); } println!();
    { let _ = p("a").1; print!("body "); } println!();
    { let _ = p("b").0; print!("body "); } println!();
    { let _ = g("c").1; print!("body "); } println!();
    { let _ = g("d").0; print!("body "); } println!();
    { let _v = g("e").1; print!("body "); } println!();
    { let _v = p("f").0; print!("body "); } println!();
    { let _ = (p("h").1, 7); print!("body "); } println!();
    { let _ = &p("i").1; print!("body "); } println!();
    { let _ = (p("j"), 7).0; print!("body "); } println!();
    { let _ = [p("k")][0].1; print!("body "); } println!();
    loop { let _ = g("l").1 else { break }; print!("body "); break } println!();
    { _ = g("m").1; print!("body "); } println!();
    { let w = g("n"); let _ = { let w = w; w }.1; print!("body "); } println!();
    { let w = p("o"); let _ = w.1; print!("body "); } println!();
    { let (_, x) = (g("q").1, 3); print!("body {x} "); } println!();
    { match g("r").1 { _ => print!("body ") } } println!();
}
