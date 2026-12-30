use std::future::Future;
use std::mem::ManuallyDrop;
use std::pin::Pin;
enum M<F, G> {
    In { f: F, g: G },
    Done,
}
struct Guard<T> {
    target: *mut T,
    value: ManuallyDrop<T>,
}
impl<T> Drop for Guard<T> {
    fn drop(&mut self) {
        unsafe {
            self.target.write(std::ptr::read(&*self.value));
        }
    }
}
impl<F: Future, G: FnOnce(F::Output) -> R, R> M<F, G> {
    fn done(&mut self) -> bool {
        let p = self as *mut Self;
        let _g = Guard {
            target: p,
            value: ManuallyDrop::new(M::Done),
        };
        matches!(self, M::In { .. })
    }
    fn back(&mut self, f: F, g: G) {
        let p = self as *mut Self;
        let _g = Guard {
            target: p,
            value: ManuallyDrop::new(M::In { f, g }),
        };
    }
}
impl<F, G> Drop for M<F, G> {
    fn drop(&mut self) {
        println!(
            "{}",
            if let M::In { .. } = self {
                "in"
            } else {
                "done"
            }
        );
    }
}
fn id(x: i32) -> i32 {
    x
}
fn main() {
    let f: Pin<Box<dyn Future<Output = i32> + Send>> = Box::pin(async { 1 });
    let mut m = M::In {
        f,
        g: id as fn(i32) -> i32,
    };
    println!("{}", m.done());
    println!("{}", m.done());
    m.back(Box::pin(async { 2 }), id);
    println!("{}", m.done());
}
