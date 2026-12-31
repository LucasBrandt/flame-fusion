// `$e;` with a macro call for e is that call, items and all; and of a file, `include!` takes the first expression.
macro_rules! two_items { () => { fn one() -> i32 { 1 } fn two() -> i32 { 2 } }; }
macro_rules! says { ($x:expr) => { println!("says {}", $x); }; }
macro_rules! value { ($x:expr) => { $x + 1 }; }
macro_rules! lets { ($i:ident) => { let $i = 5; println!("{}", $i) }; }
macro_rules! run { ($($e:expr)+) => { $($e;)+ }; }
macro_rules! last { ($e:expr) => { $e }; }
fn main() {
    run!(two_items!() says!(one() + two()) value!(2) lets!(q) lets!{r});
    let v = { last!(value!(3)) };
    #[allow(incomplete_include)]
    let i = include!("data/first_of_two.in") * 2;
    println!("{v} {i}");
}
