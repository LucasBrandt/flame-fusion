// A type and a function called macro_rules, which is an ordinary name.
macro_rules! kw { ($i:ident) => { #[allow(non_camel_case_types)] pub struct $i { pub n: u8 } #[doc(hidden)] #[allow(dead_code)] pub fn $i(n: u8) -> $i { $i { n } } const _: () = { impl Default for $i { fn default() -> Self { $i { n: 7 } } } }; }; }
mod parsing { kw!(macro_rules); pub fn go() -> u8 { let x: macro_rules = macro_rules(3); x.n + macro_rules::default().n } }
fn main() { println!("{}", parsing::go()); }
