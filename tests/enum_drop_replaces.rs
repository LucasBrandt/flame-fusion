use std::mem;
#[derive(Debug)] enum Ast { Empty, Rep(Box<Ast>), Cat(Vec<Ast>), Lit(char) }
impl Ast { fn leaf(&self) -> bool { match self { Ast::Empty | Ast::Lit(_) => true, Ast::Rep(x) => matches!(**x, Ast::Empty), Ast::Cat(v) => v.is_empty() } } }
impl Drop for Ast { fn drop(&mut self) {
    if self.leaf() { println!("leaf {:?}", self); return; }
    let mut stack = vec![mem::replace(self, Ast::Empty)]; let mut n = 0;
    while let Some(mut a) = stack.pop() { n += 1; match a { Ast::Empty | Ast::Lit(_) => {} Ast::Rep(ref mut x) => stack.push(mem::replace(&mut **x, Ast::Empty)), Ast::Cat(ref mut v) => stack.extend(v.drain(..)) } }
    println!("dropped {n}");
} }
struct H { a: Ast, b: Option<Ast> }
enum G<T: std::fmt::Debug> { A(T), B } impl<T: std::fmt::Debug> Drop for G<T> { fn drop(&mut self) { if let G::A(x) = self { println!("G {:?}", x); std::mem::forget(mem::replace(self, G::B)); } } }
struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("L {}", self.0); } } impl std::fmt::Debug for L { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("l") } }
fn main() {
    { let _a = Ast::Cat(vec![Ast::Rep(Box::new(Ast::Cat(vec![Ast::Lit('a'), Ast::Lit('b')]))), Ast::Empty]); println!("made"); }
    let mut h = H { a: Ast::Cat(vec![]), b: Some(Ast::Rep(Box::new(Ast::Empty))) }; h.a = Ast::Lit('z'); println!("assigned"); h.b = None; println!("{:?}", h.a);
    let v = vec![Ast::Cat(vec![Ast::Lit('q')]), Ast::Empty]; drop(v);
    let g = G::A(L("x")); drop(g); let _g = G::A(5); let mut k = Some(G::A("s")); k.take(); println!("end");
}
