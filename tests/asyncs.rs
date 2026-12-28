use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct CountWaker(AtomicUsize);
impl Wake for CountWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct Yield {
    left: u32,
    name: &'static str,
}
impl Future for Yield {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.left == 0 {
            return Poll::Ready(7);
        }
        println!("{} pending {}", self.name, self.left);
        self.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

async fn step(name: &'static str, n: u32) -> u32 {
    println!("start {}", name);
    let r = Yield { left: n, name }.await;
    println!("done {}", name);
    r + n
}

async fn fallible(ok: bool) -> Result<u32, String> {
    if !ok {
        return Err("nope".to_string());
    }
    Ok(step("fallible", 1).await)
}

async fn chain() -> Result<u32, String> {
    let a = fallible(true).await?;
    let b = fallible(false).await?;
    Ok(a + b)
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let counter = Arc::new(CountWaker(AtomicUsize::new(0)));
    let waker = Waker::from(counter.clone());
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            println!("woken {} times", counter.0.load(Ordering::SeqCst));
            return v;
        }
    }
}

type Task = Pin<Box<dyn Future<Output = ()>>>;

struct Executor {
    tasks: VecDeque<Task>,
}
impl Executor {
    fn spawn(&mut self, f: impl Future<Output = ()> + 'static) {
        self.tasks.push_back(Box::pin(f));
    }
    fn run(&mut self) {
        let mut cx = Context::from_waker(Waker::noop());
        while let Some(mut t) = self.tasks.pop_front() {
            if t.as_mut().poll(&mut cx).is_pending() {
                self.tasks.push_back(t);
            }
        }
    }
}

fn main() {
    println!("{}", block_on(step("one", 2)));
    println!("{:?}", block_on(chain()));
    let lazy = step("never polled", 1);
    println!("nothing printed yet");
    drop(lazy);
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut ex = Executor {
        tasks: VecDeque::new(),
    };
    for id in 0..3u32 {
        let log = log.clone();
        ex.spawn(async move {
            for round in 0..2 {
                log.borrow_mut().push((id, round));
                Yield {
                    left: id,
                    name: "task",
                }
                .await;
            }
        });
    }
    ex.run();
    println!("{:?}", log.borrow());
    let x = 5;
    let v = block_on(async {
        let a = async { x + 1 }.await;
        a * 2
    });
    println!("{}", v);
}
