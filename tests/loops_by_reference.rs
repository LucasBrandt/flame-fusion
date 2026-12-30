#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn main() {
    for ref x in [D(1), D(2)] { } println!("a");
    for ref x in [D(3), D(4)] { print!("{x:?} "); } println!("b");
    for (ref x) in vec![D(5), D(6)].into_iter().enumerate() { } println!("c");
    for x in vec![D(7), D(8)] { } println!("d"); for _ in vec![D(9), D(10)] { } println!("e"); for (_, ref x) in vec![(D(11), D(12))] { } println!("f"); for (_, _) in vec![(D(13), D(14))] { print!("in "); } println!("g");
    for D(x) in vec![D(15), D(16)] { print!("{x} "); } println!("h"); for D(_) in vec![D(17), D(18)] { } println!("i"); for ref mut x in vec![D(19), D(20)] { x.0 += 100; } println!("j");
    let f = |ref x: D| {}; f(D(21)); println!("k"); let f = |_: D| print!("k2 "); f(D(22)); println!("l"); let f = |(ref a, _): (D, D)| print!("m2 "); f((D(23), D(24))); println!("m");
    fn g(ref x: D) {} g(D(25)); println!("n"); fn h(ref x: D, (_, y): (D, D)) { print!("{x:?} "); } h(D(26), (D(27), D(28))); println!("o");
}
