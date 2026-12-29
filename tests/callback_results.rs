#[derive(Debug, Clone, Copy)] struct Skip; #[derive(Debug, PartialEq)] enum Tk { Num(i32), Word(String), Flag, Sp } struct Lx { out: Vec<Result<Tk, String>> }
trait Cr<P> { fn construct<C>(self, c: C, l: &mut Lx) where C: Fn(P) -> Tk; }
impl<P> Cr<P> for P { fn construct<C: Fn(P) -> Tk>(self, c: C, l: &mut Lx) { l.out.push(Ok(c(self))) } }
impl Cr<()> for bool { fn construct<C: Fn(()) -> Tk>(self, c: C, l: &mut Lx) { if self { l.out.push(Ok(c(()))) } else { l.out.push(Err("no".into())) } } }
impl<P> Cr<P> for Option<P> { fn construct<C: Fn(P) -> Tk>(self, c: C, l: &mut Lx) { match self { Some(p) => l.out.push(Ok(c(p))), None => l.out.push(Err("none".into())) } } }
impl<P, E: ToString> Cr<P> for Result<P, E> { fn construct<C: Fn(P) -> Tk>(self, c: C, l: &mut Lx) { l.out.push(self.map(c).map_err(|e| e.to_string())) } }
impl Cr<()> for Skip { fn construct<C: Fn(()) -> Tk>(self, _: C, l: &mut Lx) { l.out.push(Err("skipped".into())) } }
fn skip(_: &mut Lx) -> Skip { Skip } fn num(s: &str) -> Result<i32, std::num::ParseIntError> { s.parse() }
fn main() { let mut l = Lx { out: vec![] }; skip(&mut l).construct(|()| Tk::Sp, &mut l); num("5").construct(Tk::Num, &mut l); num("x").construct(Tk::Num, &mut l); true.construct(|()| Tk::Flag, &mut l); false.construct(|()| Tk::Flag, &mut l); 7.construct(Tk::Num, &mut l); Some("w".to_string()).construct(Tk::Word, &mut l); None.construct(Tk::Num, &mut l); println!("{:?}", l.out); }
