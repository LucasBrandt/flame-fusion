// What a chain of conditions has taken is dropped if the rest of it does not hold.
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
#[derive(Debug)] enum E { A(i32, D, D), B(D, D, D), N }
struct S { a: D, b: Option<D>, c: D }
fn ms(n: i32) -> S { S { a: D(n), b: if n % 2 == 0 { Some(D(n + 1)) } else { None }, c: D(n + 2) } }
fn no(x: i32) -> bool { print!("no{x} "); false } fn yes(x: i32) -> bool { print!("yes{x} "); true }
pub fn run() {
    if let S { a, b: Some(b), .. } = ms(10) && no(a.0 + b.0) { print!("in "); } else { print!("else "); } println!("1");
    if let S { a, b: Some(b), .. } = ms(11) && no(a.0 + b.0) { print!("in "); } else { print!("else "); } println!("2");
    if let S { a, b: Some(b), .. } = ms(20) && yes(a.0 + b.0) { print!("in "); } else { print!("else "); } println!("3");
    if let S { a, b, .. } = ms(30) && let Some(D(n)) = b && no(n) { print!("in "); } println!("4");
    let s = ms(40); if let Some(b) = s.b && let c = s.c && no(b.0 + c.0) { } else { print!("else "); } println!("5 {:?}", s.a);
    if let x = D(50) && let y = D(51) && no(x.0) { } else { print!("else "); } println!("6");
    if let x = D(52) && let y @ D(_) = D(53) && yes(x.0) { print!("in "); } println!("7");
    let mut v = vec![D(60), D(61), D(62), D(63)]; while let Some(x) = v.pop() && let k = x.0 && k != 61 { print!("{k} "); } println!("8 {v:?}");
    match E::A(1, D(70), D(71)) { E::A(.., mut x) if x.0 > 70 => { x.0 += 1; } E::B(a, .., c) => {} _ => {} } println!("9");
    match E::B(D(80), D(81), D(82)) { E::A(.., x) => {} E::B(a, .., c) if a.0 == 1 => {} E::B(.., b, c) => { print!("{b:?} "); } E::N | E::B(..) => {} } println!("10");
    let E::B(a, .., c) = E::B(D(90), D(91), D(92)) else { return }; println!("11");
    if yes(1) && let Some(q) = Some(D(100)) && let Some(r) = None::<D> { print!("in "); } else if let Some(z) = Some(D(101)) && no(3) { } else { print!("else "); } println!("12");
    let z = Some(3); let w = z; drop(w); let Some(x) = z else { return }; println!("{z:?} {x}"); let o @ (Some(_) | None) = z else { return }; drop(o); println!("{z:?}");
    let r = match a { _ => { let y = 1; { y + 1 } } }; println!("{r}");
    println!("end");
}
