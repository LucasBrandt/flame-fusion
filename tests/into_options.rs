#[derive(Debug, Clone)] struct Opt<'a> { w: usize, s: &'a str }
impl<'a> From<usize> for Opt<'a> { fn from(w: usize) -> Self { Opt { w, s: "n" } } }
impl<'a> From<&'a Opt<'a>> for Opt<'a> { fn from(o: &'a Opt<'a>) -> Self { Opt { w: o.w, s: o.s } } }
fn fill<'a, O>(t: &str, o: O) -> String where O: Into<Opt<'a>> { let o = o.into(); format!("{}{}{}", t, o.w, o.s) }
fn deep<'a, O: Into<Opt<'a>>>(o: O) -> String { let o: Opt = o.into(); fill("d", &o) }
fn main() { println!("{} {} {}", fill("a", 10), fill("b", &Opt { w: 1, s: "x" }), fill("c", Opt { w: 2, s: "y" })); println!("{}", deep(7)); }
