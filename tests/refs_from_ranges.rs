// `impl Trait for &T` in a program where a reference to a number has an address, for references the library makes.
trait Lend<X> {
    fn lend(&self) -> &X;
}

trait Number: Copy + PartialOrd {}
impl Number for i32 {}

impl<X: Number> Lend<X> for X {
    fn lend(&self) -> &X {
        self
    }
}

impl<X: Number> Lend<X> for &X {
    fn lend(&self) -> &X {
        *self
    }
}

fn pair<X: Number, P: Lend<X>, Q: Lend<X>>(p: P, q: Q) -> (X, X) {
    let (a, b) = (*p.lend(), *q.lend());
    if a < b { (a, b) } else { (b, a) }
}

fn ends<X: Number>(r: std::ops::RangeInclusive<X>) -> (X, X) {
    pair(r.start(), r.end())
}

fn place<T>(x: &T) -> usize {
    x as *const T as usize
}

fn main() {
    let v = vec![1, 2];
    println!("{}", place(&v[1]) - place(&v[0]));
    println!("{:?} {:?} {:?}", ends(0..=1), pair(3, 4), pair(&v[0], &v[1]));
    let r = 0..5;
    println!("{:?} {:?}", pair(&r.start, &r.end), pair(v.iter().max().unwrap(), v.last().unwrap()));
    println!("{:?}", pair(v.first().copied().unwrap(), v.get(1).unwrap()));
}
