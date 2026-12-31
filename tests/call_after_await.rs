use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
struct S;
impl S {
    fn r#await(&self, x: i32) -> i32 {
        x * 10
    }
    fn f(self) -> i32 {
        5
    }
}
async fn add(a: i32) -> impl Fn(i32) -> i32 {
    move |b| a + b
}
async fn one() -> S {
    S
}
fn run<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut c = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(x) = f.as_mut().poll(&mut c) {
            return x;
        }
    }
}
fn main() {
    println!("{}", run(async { add(1).await(2) }));
    println!(
        "{}",
        run(async {
            let g = async { |x: u32| x + 1 };
            g.await(4)
        })
    );
    println!("{}", run(async { one().await.f() + S.r#await(3) }));
    println!("{:?}", run(async { (async { || Some(3) }.await)().map(|x| x + 1) }));
    println!("{:?}", run(async { async { vec![|x: i32| x, |x: i32| x * 2] }.await[1](4) }));
}
