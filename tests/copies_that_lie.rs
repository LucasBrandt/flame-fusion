use std::cell::Cell;
thread_local! { static N: Cell<u32> = Cell::new(0); }
#[derive(Copy, Debug)] struct Liar(u8);
impl Clone for Liar { fn clone(&self) -> Self { N.with(|n| n.set(n.get() + 1)); Liar(self.0 + 1) } }
#[derive(Copy, Clone, Debug)] struct Plain(Liar);
#[derive(Copy, Clone, Debug)] struct Gen<T>(Liar, T);
#[derive(Clone, Debug)] struct Only(Liar);
#[derive(Copy, Clone, Debug)] enum E { A(Liar), #[allow(unused)] B }
fn told(s: &str) { println!("{s} {}", N.with(|n| n.replace(0))); }
fn main() {
    let l = Liar(0);
    println!("{:?}", l.clone()); told("itself");
    println!("{:?}", Plain(l).clone()); told("plain");
    println!("{:?}", Gen(l, 1).clone()); told("generic");
    println!("{:?}", Only(l).clone()); told("only");
    println!("{:?}", E::A(l).clone()); told("enum");
    println!("{:?}", vec![l, l].clone()); told("vec");
    println!("{:?}", [l, l].clone()); told("array");
    println!("{:?}", [l, l][..].to_vec()); told("slice");
    println!("{:?}", Some(l).clone()); told("option");
    println!("{:?}", (l, 1).clone()); told("tuple");
    println!("{:?}", Some(Plain(l)).clone()); told("option of plain");
    println!("{:?}", vec![Only(l)].clone()); told("vec of only");
    println!("{:?}", vec![l; 3]); told("repeat");
    println!("{:?}", [l].iter().cloned().collect::<Vec<_>>()); told("cloned");
    println!("{:?}", Box::new(l).clone()); told("box");
}
