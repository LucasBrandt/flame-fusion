use std::collections::*;
fn f() -> usize { println!("f"); 3 }
fn g(n: usize) -> Vec<u8> { Vec::with_capacity(n) }
fn main() {
  let v: Vec<i32> = Vec::with_capacity(f()); println!("{}", v.len());
  let s = String::with_capacity(f() * 2); println!("{}", s.len());
  let m: HashMap<i32, i32> = HashMap::with_capacity(f()); println!("{}", m.len());
  let v = vec![{ println!("elem"); 1 }; f()]; println!("{v:?}");
  let v = vec![{ println!("elem"); String::from("a") }; f()]; println!("{v:?}");
  let v = [{ println!("elem"); 7 }; 2]; println!("{v:?}");
  let v: Vec<usize> = vec![2, 5]; let w = vec![0; v[1]]; println!("{w:?} {}", g(v[0]).len());
  let (a, b) = (3usize, 4usize); let grid = vec![vec!['.'; a]; b]; println!("{grid:?}");
  let mut grid = vec![vec![0u8; a * b]; b + 1]; grid[1][2] = 7; println!("{grid:?}");
  let e: Vec<Vec<i32>> = vec![Vec::new(); 0]; println!("{e:?}");
  let q = std::panic::catch_unwind(|| { let (a, b) = (1usize, 2usize); let v: Vec<i32> = Vec::with_capacity(std::hint::black_box(a) - b); v.len() }); println!("{}", q.is_err());
  let x: Vec<fn(usize) -> Vec<i32>> = vec![Vec::with_capacity]; println!("{:?}", x[0](4)); println!("{:?}", [1usize, 2].map(Vec::<String>::with_capacity));
  println!("{:?}", "".repeat(usize::MAX)); println!("{:?}", "é".repeat(3));
}
