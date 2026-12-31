// `Res::Err(x)` by an alias with a parameter that has a default: in an expression that default means nothing.
#[derive(Debug, PartialEq)]
struct Plain(u8);
#[derive(Debug, PartialEq)]
struct Rich(Vec<u8>);
trait FromKind { fn from_kind(k: u8) -> Self; }
impl FromKind for Plain { fn from_kind(k: u8) -> Self { Plain(k) } }
impl FromKind for Rich { fn from_kind(k: u8) -> Self { Rich(vec![k]) } }
fn make<E: FromKind>(k: u8) -> E { E::from_kind(k) }
#[derive(Debug, PartialEq)]
enum Fail<E> { Soft(E), Hard(E) }
type Res<O, E = Plain> = Result<O, Fail<E>>;
type Mine<O> = Res<O, Rich>;
fn a(n: u8) -> Mine<u8> {
    if n > 5 { Res::Err(Fail::Soft(make(n))) } else if n > 3 { Mine::Err(Fail::Hard(make(n))) } else { Res::Ok(n) }
}
struct Two<A, B = Plain>(A, B);
type Pair<B = Plain> = Two<u8, B>;
impl<A, B: FromKind + std::fmt::Debug> Two<A, B> {
    fn new(a: A) -> Self { Two(a, B::from_kind(1)) }
}
struct Tup<A, B = Plain>(A, Option<B>);
type Tp<B = Plain> = Tup<u8, B>;
struct Named<A, B = Plain> { a: A, b: Option<B> }
type Nm<B = Plain> = Named<u8, B>;
fn kind<B: FromKind + std::fmt::Debug>(_: &Option<B>) -> String { format!("{:?}", B::from_kind(7)) }
fn given(n: u8) -> Mine<u8> { Res::<u8, Rich>::Err(Fail::Soft(make(n))) }
fn main() {
    println!("{:?}", given(2));
    let t: Tup<u8, Rich> = Tup(1, None);
    println!("{} {}", t.0, kind(&t.1));
    let t: Tp<Rich> = Tup(1, None);
    println!("{} {}", t.0, kind(&t.1));
    let t: Tp = Tup(1, None);
    println!("{} {}", t.0, kind(&t.1));
    let t: Nm<Rich> = Nm { a: 1, b: None };
    println!("{} {}", t.a, kind(&t.b));
    let t = Nm::<Rich> { a: 1, b: None };
    println!("{} {}", t.a, kind(&t.b));
    let e = Res::<u8>::Err(Fail::Soft(make(4)));
    println!("{:?}", e);

    println!("{:?} {:?} {:?}", a(9), a(4), a(1));
    let p: Pair<Rich> = Pair::new(3);
    println!("{} {:?}", p.0, p.1);
    let p: Pair = Pair::new(3);
    println!("{} {:?}", p.0, p.1);
    let p: Two<u8, Rich> = Two::new(3);
    println!("{} {:?}", p.0, p.1);
    let p = <Pair>::new(3);
    println!("{} {:?}", p.0, p.1);
}
