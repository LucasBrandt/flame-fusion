// refused: whether what a function returns as an `impl Fn` can be cloned decides which method this is
struct Wrap<T>(T);
trait Yes {
    fn is(&self) -> &'static str {
        "yes"
    }
}
trait No {
    fn is(&self) -> &'static str {
        "no"
    }
}
impl<T: Clone> Yes for Wrap<T> {}
impl<T> No for &Wrap<T> {}

fn opaque() -> impl Fn() -> i32 {
    || 1
}

fn main() {
    println!("{}", (&Wrap(opaque())).is());
}
