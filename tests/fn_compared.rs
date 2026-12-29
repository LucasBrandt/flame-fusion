// Functions that Ruby has no name for are still the same function every time.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Op(fn(i32) -> Wrap);
#[derive(Clone, Copy, PartialEq, Debug)]
struct Wrap(i32);
struct Calc;
impl Calc {
    fn double(x: i32) -> Wrap { Wrap(x * 2) }
}
fn pick(double: bool) -> fn(i32) -> Wrap {
    if double { Calc::double } else { Wrap }
}
fn main() {
    println!("{}", Op(Wrap) == Op(pick(false)));
    println!("{}", Op(Calc::double) == Op(pick(false)));
    let all: Vec<fn(i32) -> Wrap> = vec![Wrap, Calc::double];
    println!("{} {:?}", all.contains(&pick(true)), all[1](4));
}
