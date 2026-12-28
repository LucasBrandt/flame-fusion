struct N(i32);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let a = N(1);
    { let t = (&a, N(2)); println!("t {}", t.0.0); }
    let v = vec![N(3), N(4), N(5)];
    let mut it = v.into_iter().map(|n| { println!("map {}", n.0); n });
    let x = it.next();
    println!("got {}", x.is_some());
    drop(it);
    println!("--");
    let refs = [&a, &a];
    let mut z = refs.iter().zip(vec![N(7)].into_iter());
    z.next(); z.next();
    println!("end");
    let v2: Vec<(&N, N)> = vec![(&a, N(8))];
    drop(v2);
    let _o = Some((&a, 1));
    println!("fin");
}
