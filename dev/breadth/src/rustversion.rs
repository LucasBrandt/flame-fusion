//# rustversion = "1"
#[rustversion::since(1.60)]
fn which() -> &'static str { "new" }
#[rustversion::before(1.60)]
fn which() -> &'static str { "old" }
#[rustversion::attr(not(nightly), derive(Debug))]
struct S;
fn main() {
    println!("{} {:?}", which(), S);
    println!("{}", rustversion::cfg!(all(stable, since(1.50))));
}
