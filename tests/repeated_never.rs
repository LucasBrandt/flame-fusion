struct D; impl Drop for D { fn drop(&mut self) { println!("d"); } }
fn say() -> i32 { println!("say"); 1 } trait T { const N: usize; const X: i32; } impl T for u8 { const N: usize = 0; const X: i32 = 3; }
fn g<A: T>() -> usize { let a = [const { if A::N == 0 { panic!("x") } else { 1 } }; 0]; let b: [i32; 0] = a; b.len() }
fn main() { let a: [i32; 0] = [const { panic!() }; 0]; println!("{}", a.len()); let b = [say(); 0]; println!("{}", b.len()); let c = [D; 0]; println!("{}", c.len()); println!("{}", g::<u8>()); let v = vec![say(); 0]; println!("{}", v.len()); }
