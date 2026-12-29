// `where Self: Sized` keeps a method out of trait objects, and here the compiler from going on forever:
// a Wrapper's own boxed() needs the Wrapper of a Wrapper, and so on.
use std::sync::Arc;

trait Strategy {
    type Value;
    fn make(&self, seed: u32) -> Self::Value;
    fn boxed(self) -> Boxed<Self::Value>
    where
        Self: Sized + 'static,
    {
        Boxed(Arc::new(Wrapper(self)))
    }
}

struct Boxed<T>(Arc<dyn Strategy<Value = T>>);

struct Wrapper<S>(S);

impl<S: Strategy> Strategy for Wrapper<S> {
    type Value = S::Value;
    fn make(&self, seed: u32) -> S::Value {
        self.0.make(seed + 1)
    }
}

impl<T> Strategy for Boxed<T> {
    type Value = T;
    fn make(&self, seed: u32) -> T {
        self.0.make(seed * 2)
    }
}

struct Number;

impl Strategy for Number {
    type Value = String;
    fn make(&self, seed: u32) -> String {
        format!("n{seed}")
    }
}

fn main() {
    let once = Number.boxed();
    println!("{}", once.make(3));
    println!("{}", once.boxed().make(3));
}
