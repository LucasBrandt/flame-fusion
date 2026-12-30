// `-x` and `!x` take the x, whoever writes them: with the operator, by the name of the method, or for any T.
use std::ops::{Neg, Not};

#[derive(Debug)]
struct D(i32);

impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Neg for D {
    type Output = D;
    fn neg(self) -> D {
        D(-self.0)
    }
}

impl Not for D {
    type Output = i32;
    fn not(self) -> i32 {
        self.0 + 1000
    }
}

impl Neg for &D {
    type Output = D;
    fn neg(self) -> D {
        D(self.0 * -10)
    }
}

fn minus<T: Neg>(x: T) -> T::Output {
    -x
}

fn named<T: Neg + Not>(x: T, y: T) -> (<T as Neg>::Output, <T as Not>::Output) {
    (x.neg(), Not::not(y))
}

fn main() {
    let a = -D(1);
    println!("{:?}", a);
    println!("{}", !D(2));
    println!("{:?}", minus(D(3)));
    let b = named(D(4), D(5));
    println!("{:?}", b);
    let c = D(6);
    println!("{:?} {:?} {:?}", -&c, (&c).neg(), minus(&c));
    let _ = c.neg();
    println!("{} {} {:?}", 5i32.neg(), true.not(), Neg::neg(1.5));
    let all: Vec<D> = vec![D(7), D(8)].into_iter().map(Neg::neg).collect();
    println!("{:?}", all);
    let some: Vec<i32> = vec![D(9)].into_iter().map(D::not).collect();
    println!("{:?}", some);
}
