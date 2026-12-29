trait F<T> { fn foo(&self) -> T; } struct B; impl F<usize> for B { fn foo(&self) -> usize { 5 } }
fn foo<T>(x: &dyn F<T>) -> T { x.foo() } fn main() { println!("{}", foo(&B)); }
