struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let d = D(1);
    let n = 5;
    let o = Some(|x: i32| x + n);
    let p = o;
    println!("{:?} {:?}", o.map(|f| f(1)), p.map(|f| f(2)));
    let q = Some(move || d.0);
    if let Some(f) = &q { println!("{}", f()); }
    if let Some(f) = &q { println!("{}", f()); }
    let z = o.unwrap()(3) + o.unwrap()(4);
    println!("{z}");
    let v = vec![(); 1<<20];
    println!("{}", v.len());
    let mut u: Vec<()> = Vec::new(); u.resize(1<<20, ()); println!("{:?} {}", u.pop(), u.len());
}
