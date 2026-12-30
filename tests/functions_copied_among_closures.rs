// Where closures that change have to be copied for real, a function that goes by the same type is still just a function.
#[derive(Clone)]
struct Twice<F>(F);

impl<F: FnMut(i32) -> i32> Twice<F> {
    fn go(&mut self, x: i32) -> i32 {
        let y = (self.0)(x);
        (self.0)(y)
    }
}

fn double(x: i32) -> i32 {
    x * 2
}

fn same<F: Fn(i32) -> i32 + Copy>(f: F) -> (F, F) {
    let g = f;
    (f, g)
}

fn main() {
    let mut n = 0;
    let mut count = Twice(move |x| {
        n += 1;
        x + n
    });
    let mut other = count.clone();
    println!("{} {} {}", count.go(1), count.go(1), other.go(1));
    let mut plain = Twice(double);
    let mut again = plain.clone();
    println!("{} {}", plain.go(3), again.go(4));
    let (f, g) = same(double);
    let list = [f, g, f];
    println!("{:?}", list.iter().map(|f| f(5)).collect::<Vec<_>>());
    let by = double as fn(i32) -> i32;
    let (p, q) = same(by);
    println!("{} {}", p(1), q(2));
}
