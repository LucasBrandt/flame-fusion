// An enum's eq by address again: fields, items, Boxes, through generics and patterns.
#[derive(Debug, Clone, Copy)]
enum S { A, B(i32) }
impl PartialEq for S { fn eq(&self, o: &Self) -> bool { std::ptr::eq(self, o) } }
struct H { s: S, l: Vec<S> }
fn gen<T: PartialEq>(a: &T, b: &T) -> bool { a == b }
fn gen2<T: PartialEq>(a: &T, b: &T) -> bool { a != b }
fn main() {
    more();
    let h = H { s: S::A, l: vec![S::A, S::A, S::B(1)] };
    println!("{} {}", h.s == h.s, h.s == h.l[0]);
    println!("{} {} {}", h.l[0] == h.l[0], h.l[0] == h.l[1], h.l[2] != h.l[2]);
    let r = &h.s; let q = &h.l[1];
    println!("{} {} {}", *r == *r, r == q, *r != h.s);
    println!("{} {}", gen(r, r), gen2(r, q));
    let b = Box::new(S::A);
    println!("{} {}", *b == *b, b == b);
    let mut m = S::B(2); let n = m; println!("{} {}", m == m, m == n); m = S::A; println!("{}", m == m);
    for x in &h.l { print!("{} ", x == &h.l[1]); }
    println!();
    match (&h.l[0], &h.l[0]) { (x, y) if x == y => println!("same"), _ => println!("other") }
}

fn more() {
    let b = Box::new(S::A);
    let c = Box::new(S::A);
    let r = &b;
    let bb = Box::new(Box::new(S::A));
    println!("{} {} {}", b != c, r == r, r == &c);
    println!("{}", **bb == **bb);
}
