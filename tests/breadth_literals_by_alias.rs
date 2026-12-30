// `type Flip<A, B> = Pair<B, A>`: what a literal through an alias says about the types.
#[derive(Debug)] struct Pair<A, B> { a: A, b: B }
type Flip<A, B> = Pair<B, A>;
type Half<B> = Pair<u8, B>;
trait Has { type P<T>; } struct W; impl Has for W { type P<T> = Pair<T, T>; }
type Of<T> = <W as Has>::P<T>;
fn size<T>(_: &T) -> usize { std::mem::size_of::<T>() }
fn main() {
    let x = Flip::<u16, u64> { a: 1, b: 2 };
    let y = Half::<u64> { a: 1, b: 2 };
    let z = Of::<u8> { a: 1, b: 2 };
    println!("{} {} {}", size(&x.a), size(&y.b), size(&z));
    match (Half { a: 200, b: 1.5 }) { Half { a, b } => println!("{} {b}", a.wrapping_add(100)) }
    println!("{x:?} {y:?} {z:?}");
}
