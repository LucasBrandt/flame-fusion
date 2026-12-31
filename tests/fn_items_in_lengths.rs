// Functions, closures and pointers to functions in constants that types are made of: what they give may be an `impl Trait` of a
// function further down, and that may need such a constant itself.
use std::mem::{align_of, align_of_val, size_of, size_of_val};

struct P<const N: usize>;

impl<const N: usize> P<N> {
    const TWICE: usize = N * 2;

    fn p(&self) {
        println!("{} {}", N, size_of::<[u8; N]>());
    }

    const fn n(&self) -> usize {
        N
    }
}

const fn sz<R>(_: fn() -> R) -> usize {
    size_of::<R>()
}

const fn al<R>(_: fn() -> R) -> usize {
    align_of::<R>()
}

const fn itself<F: Copy>(_: F) -> usize {
    size_of::<F>()
}

const fn both<F: Copy + Fn(A) -> R, A, R>(_: F) -> usize {
    size_of::<A>() * 100 + size_of::<R>()
}

const fn result<A, R>(_: fn(A) -> R) -> usize {
    size_of::<R>()
}

const fn through() -> usize {
    sz(late) + al(late)
}

const fn again<R>(f: fn() -> R) -> usize {
    sz(f) * 2
}

const fn of_none<R>() -> usize {
    sz(none::<R>)
}

fn none<R>() -> Option<R> {
    None
}

fn conv(x: u16) -> u64 {
    x as u64
}

fn pair<T: Copy>(t: T) -> impl Copy {
    (t, t)
}

fn plain() -> u32 {
    4
}

const A: usize = sz(late);
static B: [u8; sz(later) + 1] = [7; sz(later) + 1];
const C: usize = itself(plain as fn() -> u32);
const F: fn() -> u32 = plain;
const G: [fn() -> u32; 2] = [F, || 9];
const V: u16 = 9;

struct M(u8, u64);

struct W<T> {
    t: T,
}

impl<T> W<T> {
    const S: usize = sz(Self::make);

    fn make() -> Self {
        loop {}
    }

    const fn new(t: T) -> Self {
        W { t }
    }

    const fn size(&self) -> usize {
        size_of::<T>()
    }
}

const X: W<u16> = W::new(3);

#[derive(Clone, Copy)]
enum E {
    X = sz(late) as isize,
    Y,
    Z = sz(deep) as isize,
}

type Alias = [u16; sz(late)];

fn takes(a: [u8; sz(plain)]) -> usize {
    a.len()
}

trait HasLen {
    const LEN: usize;
}

impl HasLen for [u8; sz(plain)] {
    const LEN: usize = sz(later);
}

impl HasLen for [u8; sz(late)] {
    const LEN: usize = 100;
}

trait Shape {
    fn area(&self) -> u32;
}

struct Sq(u32, u32);

impl Shape for Sq {
    fn area(&self) -> u32 {
        self.0 * self.1
    }
}

fn shape() -> impl Shape {
    Sq(3, 4)
}

struct Buf {
    head: u8,
    b: [u8; sz(shape)],
}

mod m {
    pub fn late() -> impl Sized {
        [0u8; super::sz(inner)]
    }

    pub(super) fn inner() -> impl Sized {
        [0u8; super::sz(most)]
    }

    fn most() -> impl Sized {
        [1u32; 3]
    }
}

fn generic<T: Default>(_: T) -> usize {
    let a = [0u8; sz(m::late)];
    let b = [T::default(), T::default()];
    a.len() + b.len() + size_of_val(&b)
}

fn boxed() -> Option<Box<u8>> {
    None
}

fn text() -> &'static str {
    ""
}

fn main() {
    P::<{ sz(late) }>.p();
    P::<{ al(later) }>.p();
    P::<{ itself(plain) }>.p();
    P::<C>.p();
    P::<{ both(conv) }>.p();
    P::<{ both(|x: u8| x as u32) }>.p();
    P::<{ sz(|| 5u16) }>.p();
    P::<{ through() }>.p();
    P::<{ again(late) }>.p();
    P::<{ of_none::<u32>() }>.p();
    P::<{ sz(none::<u8>) }>.p();
    P::<{ result(pair::<u8>) }>.p();
    P::<{ result::<u16, _>(pair) }>.p();
    P::<A>.p();
    println!("{:?}", B);
    P::<{ sz(W::<u32>::make) }>.p();
    P::<{ W::<u16>::S }>.p();
    P::<{ W { t: 5u16 }.size() }>.p();
    P::<{ X.size() }>.p();
    P::<{ let w = W::new([1u8; 5]); w.size() + W::new(1u8).size() }>.p();
    P::<{ P::<3>.n() + P::<4>::TWICE }>.p();
    println!("{} {} {} {}", E::X as i32, E::Y as i32, E::Z as i32, size_of::<E>());
    println!("{}", size_of::<Alias>());
    println!("{} {}", takes([1; 4]), takes([0; sz(plain)]));
    println!("{} {}", <[u8; 4]>::LEN, <[u8; 2]>::LEN);
    P::<{ size_of_val(&V) }>.p();
    P::<{ size_of_val("abc") }>.p();
    P::<{ size_of_val(&[1u16, 2, 3]) }>.p();
    P::<{ align_of_val(&M(1, 2)) }>.p();
    P::<{ sz(F) + itself(F) + itself(G) + itself(&G) }>.p();
    P::<{ const F: fn() -> u64 = || 1; sz(F) }>.p();
    P::<{ let f = plain; itself(&f) + itself((f, 1u8)) }>.p();
    println!("{} {}", G[0](), G[1]());
    let b = Buf { head: 1, b: [2; sz(shape)] };
    println!("{} {} {:?} {}", shape().area(), b.head, b.b, size_of::<Buf>());
    P::<{ sz(m::late) }>.p();
    println!("{} {}", generic(1u8), generic(2u16));
    P::<{ sz(boxed) + sz(text) }>.p();
    println!("{}", M(1, 2).0 as u64 + M(1, 2).1);
    println!("{}", size_of_val(&later()));
    // An array of functions is Copy, also inside of what derives that.
    P::<{ W { t: W { t: [late, late] } }.size() }>.p();
    let copied = Twice(Twice([plain; 2], [plain; 2]), Twice([plain; 2], [plain; 2])).one();
    println!("{} {}", copied.one()[1](), copied.1[0]());
}

#[derive(Clone, Copy)]
struct Twice<T>(T, T);

impl<T: Copy> Twice<T> {
    fn one(&self) -> T {
        self.0
    }
}

fn late() -> impl Copy {
    0u16
}

fn later() -> impl Sized {
    (late(), 1u8)
}

fn deep() -> impl Sized {
    [late(); sz(later)]
}
