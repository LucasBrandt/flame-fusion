// Associated types that only the bounds of an impl lead to, and through a projection.
trait Parser { type Out; fn run(&self) -> Self::Out; }
trait Show { type Text; fn text(self) -> Self::Text; }
impl Show for i32 { type Text = String; fn text(self) -> String { format!("int {}", self) } }
impl Show for bool { type Text = &'static str; fn text(self) -> &'static str { if self { "yes" } else { "no" } } }
struct Number(i32);
struct Flag(bool);
impl Parser for Number { type Out = i32; fn run(&self) -> i32 { self.0 } }
impl Parser for Flag { type Out = bool; fn run(&self) -> bool { self.0 } }
struct Shown<P>(P);
impl<O: Show, P: Parser<Out = O>> Parser for Shown<P> { type Out = Option<<O as Show>::Text>; fn run(&self) -> Self::Out { Some(self.0.run().text()) } }
struct Both<A, B>(A, B);
impl<X, Y, A: Parser<Out = X>, B: Parser<Out = Y>> Parser for Both<A, B> { type Out = (X, fn(Y) -> Y, Y); fn run(&self) -> Self::Out { (self.0.run(), |y| y, self.1.run()) } }
fn run<P: Parser>(p: P) -> P::Out { p.run() }
fn main() {
    println!("{:?} {:?}", run(Shown(Number(3))), run(Shown(Flag(true))));
    let (a, f, b) = run(Both(Shown(Number(1)), Flag(false)));
    println!("{:?} {}", a, f(b));
    let (c, g, d) = Both(Number(5), Shown(Flag(false))).run();
    println!("{} {:?}", c + 1, g(d).map(|s| s.len()));
}
