// low
struct D; impl Drop for D { fn drop(&mut self) { println!("d"); } }
fn main() { let _d = D; let k = 3; let o = Some(|x: i32| x + k); let p = o; println!("{}", o.map(|f| f(1)).unwrap()); println!("{}", p.map(|f| f(2)).unwrap()); let q = o; let r = q; println!("{} {}", q.is_some(), r.unwrap()(5)); println!("{}", std::mem::size_of_val(&o) > 0);
 let a = [|x: i32| x * 2; 2]; let b = a; println!("{} {}", a[0](4), b[1](5)); let t = (|x: i32| x - 1, 5); let u = t; println!("{} {}", (t.0)(3), (u.0)(4)); fn dup<F: Fn(i32) -> i32 + Copy>(f: F) -> (F, F) { (f, f) } let (m, n) = dup(|x| x + k); println!("{} {}", m(1), n(2)); }
