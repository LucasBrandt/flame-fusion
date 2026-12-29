// A literal turned into a type of the program's: the only From for a number says which number it is.
#[derive(Debug, PartialEq)]
enum Ref<'a> { Named(&'a str), Number(usize) }
impl<'a> From<&'a str> for Ref<'a> { fn from(x: &'a str) -> Ref<'a> { Ref::Named(x) } }
impl From<usize> for Ref<'static> { fn from(x: usize) -> Ref<'static> { Ref::Number(x) } }
struct C<'a> { cap: Ref<'a> }
enum F { A(char), B(f64) , S(String)}
impl From<char> for F { fn from(x: char) -> F { F::A(x) } }
impl From<String> for F { fn from(x: String) -> F { F::S(x) } }
impl From<f64> for F { fn from(x: f64) -> F { F::B(x) } }
fn main() {
    let c = C { cap: 0.into() };
    println!("{:?}", c.cap);
    let d: Ref = "a".into(); let e: Ref = 5.into();
    println!("{:?} {:?}", d, e);
    let f: F = 1.5.into();
    match f { F::A(c) => println!("{c}"), F::B(x) => println!("b {x}"), F::S(s) => println!("{s}") }
}
