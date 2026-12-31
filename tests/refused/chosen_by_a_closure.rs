// refused: depends on whether an `impl Fn` has `Clone`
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
