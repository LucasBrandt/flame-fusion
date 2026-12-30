trait Kind { type Id; }
#[derive(Debug, Clone)]
struct Name<X>(X);
impl Kind for Name<u8> { type Id = u8; }
struct Other;
impl Kind for Other { type Id = u8; }
impl<T: Kind> PartialEq<T> for Name<T::Id> { fn eq(&self, _: &T) -> bool { println!("asked"); true } }
trait Build: Sized { type Out; fn make(f: fn(Self::Out) -> i32) -> Self; fn both(f: fn(Self::Out) -> i32, me: Self) -> Self { let _ = f; me } }
#[derive(Debug)]
struct Foo(i32);
#[derive(Debug)]
struct Bar(i32);
impl Build for Foo { type Out = i32; fn make(f: fn(i32) -> i32) -> Self { Foo(f(1)) } }
impl Build for Bar { type Out = &'static str; fn make(f: fn(&'static str) -> i32) -> Self { Bar(f("four")) } }
fn main() {
    println!("{}", Name(1u8) == Other);
    println!("{}", Name(1u8) == Name(2u8));
    println!("{}", vec![Name(1u8)] == vec![Name(2u8)]);
    println!("{}", Some(Name(1u8)) == Some(Name(2u8)));
    let a: Foo = Build::make(|x| x + 1);
    let b: Bar = Build::make(|s: &'static str| s.len() as i32);
    println!("{:?} {:?} {:?}", a, b, <Foo as Build>::both(|x| x, Foo(3)));
    fn g(x: i32) -> i32 { x * 9 }
    let c: Foo = Build::make(g);
    println!("{:?}", c);
}
