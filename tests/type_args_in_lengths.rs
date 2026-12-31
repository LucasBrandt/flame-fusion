// What the type parameters of a const fn stand for in a constant that a type is made of: exactly what the checker says, and
// not what the value looks like.
use std::mem::{align_of, size_of};

struct S<const N: usize>;

impl<const N: usize> S<N> {
    fn p(&self) {
        println!("{} {}", N, size_of::<[u8; N]>());
    }
}

const fn sz<T: Copy>(_: T) -> usize {
    size_of::<T>()
}

const fn behind<T>(_: &T) -> usize {
    size_of::<T>()
}

const fn item<T>(_: &[T]) -> usize {
    size_of::<T>()
}

const fn three<T>(_: &[T]) -> usize {
    size_of::<[T; 3]>()
}

const fn all<T: Copy, const N: usize>(_: [T; N]) -> usize {
    size_of::<T>() * N
}

const fn option<T: Copy>(_: Option<T>) -> usize {
    size_of::<Option<T>>() + align_of::<T>()
}

const fn same<T: Copy>(x: T) -> T {
    x
}

const fn pick<T: Copy>(a: &[T], i: usize) -> T {
    a[i]
}

const fn count<const N: usize>(_: &S<N>) -> usize {
    N
}

trait Kind {
    const V: usize;
}

impl Kind for u8 {
    const V: usize = 3;
}

impl Kind for &u8 {
    const V: usize = 4;
}

impl<A: Kind> Kind for W<A> {
    const V: usize = A::V * 10;
}

const fn kind<T: Kind + Copy>(_: T) -> usize {
    T::V
}

const fn kind_behind<T: Kind + Copy>(_: &T) -> usize {
    T::V
}

const fn deeper<T: Kind + Copy>(x: T) -> usize {
    kind(x) + sz(x) + sz(&x) + sz([x, x])
}

// Called like type parameters above.
#[allow(dead_code)]
struct T(u64, u64);

const N: u8 = 200;

#[derive(Clone, Copy)]
struct W<A>(#[allow(dead_code)] A, #[allow(dead_code)] A);

#[derive(Clone, Copy)]
#[allow(dead_code)]
enum Either<A, B> {
    Left(A),
    Right(B),
}

const R: &u8 = &5;
const NONE: &[u8] = &[];
const EITHER: Either<u8, u32> = Either::Left(1);

struct Fields {
    a: [u8; sz(R)],
    b: [u8; sz(W(1u8, 2))],
}

fn main() {
    S::<{ sz(5u8) }>.p();
    S::<{ sz(&5u8) }>.p();
    S::<{ sz(R) }>.p();
    S::<{ sz(5) }>.p();
    S::<{ sz(5.0) }>.p();
    S::<{ sz('a') + sz(true) }>.p();
    S::<{ sz("abc") }>.p();
    S::<{ sz((1u8, 2u32)) }>.p();
    S::<{ sz([1u8, 2, 3]) }>.p();
    S::<{ sz(W(1u16, 2)) }>.p();
    S::<{ sz(EITHER) }>.p();
    S::<{ sz(Some(5u8)) }>.p();
    S::<{ sz(N) }>.p();
    S::<{ sz(same(&5u8)) }>.p();
    S::<{ same(5) }>.p();
    S::<{ let x = &7u16; sz(x) + sz(*x) }>.p();
    S::<{ behind(&5u8) + behind(&R) }>.p();
    S::<{ item(NONE) }>.p();
    S::<{ item(&[(1u8, 2u8)]) }>.p();
    S::<{ three(&["a", "b"]) }>.p();
    S::<{ three::<(u8, char)>(&[]) }>.p();
    S::<{ all([&1u8, &2]) }>.p();
    S::<{ all([1u8, 2]) }>.p();
    S::<{ option(Some(5u8)) }>.p();
    S::<{ option(None::<u32>) }>.p();
    S::<{ option(Some(&N)) }>.p();
    S::<{ pick(&[1, 2, 3], 1) }>.p();
    S::<{ count(&S::<7>) }>.p();
    S::<{ kind(1u8) }>.p();
    S::<{ kind(&1u8) }>.p();
    S::<{ kind(W(1u8, 2)) }>.p();
    S::<{ kind(W(R, R)) }>.p();
    S::<{ kind_behind(&1u8) + kind_behind(&&1u8) * 100 }>.p();
    S::<{ deeper(1u8) }>.p();
    S::<{ deeper(R) }>.p();
    S::<{ deeper(W(1u8, 1)) }>.p();
    let f = Fields { a: [1; 8], b: [2; 2] };
    println!("{:?} {:?} {}", f.a, f.b, size_of::<Fields>());
    println!("{:?}", [N; sz(W(1u8, 2))]);
    println!("{}", T(1, 2).0 + T(1, 2).1);
}
