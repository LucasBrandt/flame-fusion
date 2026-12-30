trait S { fn s(&self) -> &'static str; } impl S for Option<&[i32]> { fn s(&self) -> &'static str { "so" } } impl S for Option<&Vec<i32>> { fn s(&self) -> &'static str { "sov" } }
fn main() { let v = vec![1i32]; println!("{}", Some(&v).s()); let o = Some(&v); println!("{}", o.s()); let o: Option<&Vec<i32>> = Some(&v); println!("{}", o.s()); println!("{}", Some(&v[..]).s()); }
