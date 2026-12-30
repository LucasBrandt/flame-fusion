trait C<F> { fn c(&self, _: F) -> &'static str; } struct N;
impl C<&[i32]> for N { fn c(&self, _: &[i32]) -> &'static str { "&[i32]" } } impl C<&Vec<i32>> for N { fn c(&self, _: &Vec<i32>) -> &'static str { "&vec i32" } }
fn via<T>(t: T) -> &'static str where N: C<T> { N.c(t) }
fn main() { let v = vec![1i32]; println!("{} {}", via(&v), via(&v[..])); println!("{} {}", N.c(&v), N.c(&v[..])); }
