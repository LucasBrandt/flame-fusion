//# tower-layer = "0.3"
use tower_layer::{layer_fn, Identity, Layer, Stack};
#[derive(Debug)]
struct Log<S> { inner: S, target: &'static str }
struct LogLayer { target: &'static str }
impl<S> Layer<S> for LogLayer {
    type Service = Log<S>;
    fn layer(&self, inner: S) -> Log<S> { Log { inner, target: self.target } }
}
fn main() {
    let s = Stack::new(LogLayer { target: "in" }, LogLayer { target: "out" });
    println!("{:?}", s.layer(5));
    println!("{:?} {}", (LogLayer { target: "a" }, layer_fn(|x: i32| x + 1)).layer(1), Identity::new().layer('x'));
}
