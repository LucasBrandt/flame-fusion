// refused: next to a derived one
#[derive(PartialEq)] struct W<T>(T); struct N(i32);
impl PartialEq for &W<N> { fn eq(&self, o: &Self) -> bool { self.0.0 == o.0.0 + 1 } }
fn main() { println!("{}", Some(&W(N(2))) == Some(&W(N(1)))); }
