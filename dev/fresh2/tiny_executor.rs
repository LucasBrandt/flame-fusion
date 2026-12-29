//! async/await without a runtime crate: executor, virtual clock, channel, join, select and mutex.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::future::{poll_fn, Future, IntoFuture};
use std::pin::{pin, Pin};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

type LocalFuture = Pin<Box<dyn Future<Output = ()>>>;

struct TaskWaker {
    id: usize,
    queue: Arc<Mutex<VecDeque<usize>>>,
    queued: AtomicBool,
    wakes: AtomicU32,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::Relaxed);
        if !self.queued.swap(true, Ordering::AcqRel) {
            self.queue.lock().unwrap().push_back(self.id);
        }
    }
}

#[derive(Default)]
struct Clock {
    now: Cell<u64>,
    seq: Cell<u64>,
    timers: RefCell<BTreeMap<(u64, u64), Waker>>,
}

struct Task {
    future: LocalFuture,
    waker: Arc<TaskWaker>,
}

#[derive(Clone, Default)]
struct Executor {
    tasks: Rc<RefCell<BTreeMap<usize, Task>>>,
    queue: Arc<Mutex<VecDeque<usize>>>,
    clock: Rc<Clock>,
    next_id: Rc<Cell<usize>>,
}

struct JoinHandle<T>(Rc<RefCell<(Option<T>, Option<Waker>)>>);

impl<T> Future for JoinHandle<T> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut slot = self.0.borrow_mut();
        match slot.0.take() {
            Some(v) => Poll::Ready(v),
            None => {
                slot.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

impl Executor {
    fn spawn<F>(&self, fut: F) -> JoinHandle<F::Output>
    where
        F: Future + 'static,
        F::Output: 'static,
    {
        let slot = Rc::new(RefCell::new((None, None::<Waker>)));
        let out = slot.clone();
        let id = self.next_id.replace(self.next_id.get() + 1);
        let future = Box::pin(async move {
            let v = fut.await;
            let mut s = out.borrow_mut();
            s.0 = Some(v);
            if let Some(w) = s.1.take() {
                w.wake();
            }
        });
        let waker = Arc::new(TaskWaker {
            id,
            queue: Arc::clone(&self.queue),
            queued: AtomicBool::new(false),
            wakes: AtomicU32::new(0),
        });
        waker.wake_by_ref();
        self.tasks.borrow_mut().insert(id, Task { future, waker });
        JoinHandle(slot)
    }

    fn sleep(&self, ms: u64) -> Sleep {
        Sleep { clock: self.clock.clone(), at: self.clock.now.get() + ms, key: None }
    }

    /// Runs until nothing can make progress; returns the number of polls and of tasks stuck.
    fn run(&self) -> (usize, usize) {
        let mut polls = 0;
        loop {
            let next = self.queue.lock().unwrap().pop_front();
            if let Some(id) = next {
                let Some(mut task) = self.tasks.borrow_mut().remove(&id) else { continue };
                task.waker.queued.store(false, Ordering::Release);
                let waker = Waker::from(task.waker.clone());
                polls += 1;
                if task.future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
                    self.tasks.borrow_mut().insert(id, task);
                }
                continue;
            }
            let first = self.clock.timers.borrow_mut().pop_first();
            match first {
                Some(((at, _), waker)) => {
                    self.clock.now.set(at);
                    waker.wake();
                }
                None => return (polls, self.tasks.borrow().len()),
            }
        }
    }
}

struct Sleep {
    clock: Rc<Clock>,
    at: u64,
    key: Option<(u64, u64)>,
}

impl Future for Sleep {
    type Output = u64;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        if self.clock.now.get() >= self.at {
            return Poll::Ready(self.clock.now.get());
        }
        let key = match self.key {
            Some(k) => k,
            None => {
                let seq = self.clock.seq.get();
                self.clock.seq.set(seq + 1);
                (self.at, seq)
            }
        };
        self.key = Some(key);
        self.clock.timers.borrow_mut().insert(key, cx.waker().clone());
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        if let Some(k) = self.key {
            self.clock.timers.borrow_mut().remove(&k);
        }
    }
}

struct Channel<T> {
    items: VecDeque<T>,
    cap: usize,
    receivers: Vec<Waker>,
    senders: VecDeque<Waker>,
    open: usize,
}

struct Sender<T>(Rc<RefCell<Channel<T>>>);
struct Receiver<T>(Rc<RefCell<Channel<T>>>);

fn channel<T>(cap: usize) -> (Sender<T>, Receiver<T>) {
    let c = Channel { items: VecDeque::new(), cap, receivers: vec![], senders: VecDeque::new(), open: 1 };
    let c = Rc::new(RefCell::new(c));
    (Sender(c.clone()), Receiver(c))
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.0.borrow_mut().open += 1;
        Sender(Rc::clone(&self.0))
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut c = self.0.borrow_mut();
        c.open -= 1;
        if c.open == 0 {
            c.receivers.drain(..).for_each(Waker::wake);
        }
    }
}

impl<T> Sender<T> {
    async fn send(&self, value: T) {
        let mut value = Some(value);
        poll_fn(|cx| {
            let mut c = self.0.borrow_mut();
            if c.items.len() < c.cap {
                c.items.push_back(value.take().expect("polled after completion"));
                c.receivers.drain(..).for_each(|w| w.wake());
                Poll::Ready(())
            } else {
                c.senders.push_back(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}

impl<T> Receiver<T> {
    async fn recv(&mut self) -> Option<T> {
        poll_fn(|cx| {
            let mut c = self.0.borrow_mut();
            if let Some(v) = c.items.pop_front() {
                if let Some(w) = c.senders.pop_front() {
                    w.wake();
                }
                return Poll::Ready(Some(v));
            }
            if c.open == 0 {
                return Poll::Ready(None);
            }
            c.receivers.push(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
}

enum Either<A, B> {
    Left(A),
    Right(B),
}

async fn select<A: Future, B: Future>(a: A, b: B) -> Either<A::Output, B::Output> {
    let mut a = pin!(a);
    let mut b = pin!(b);
    poll_fn(move |cx| {
        if let Poll::Ready(v) = a.as_mut().poll(cx) {
            return Poll::Ready(Either::Left(v));
        }
        b.as_mut().poll(cx).map(Either::Right)
    })
    .await
}

async fn join_all<F: Future>(futures: impl IntoIterator<Item = F>) -> Vec<F::Output> {
    let mut slots: Vec<(Pin<Box<F>>, Option<F::Output>)> = futures.into_iter().map(|f| (Box::pin(f), None)).collect();
    poll_fn(|cx| {
        let mut pending = false;
        for (f, out) in slots.iter_mut().filter(|(_, o)| o.is_none()) {
            match f.as_mut().poll(cx) {
                Poll::Ready(v) => *out = Some(v),
                Poll::Pending => pending = true,
            }
        }
        if pending { Poll::Pending } else { Poll::Ready(()) }
    })
    .await;
    slots.into_iter().map(|(_, v)| v.unwrap()).collect()
}

struct Delay<'e> {
    ex: &'e Executor,
    ms: u64,
    label: &'static str,
}

impl<'e> IntoFuture for Delay<'e> {
    type Output = String;
    type IntoFuture = Pin<Box<dyn Future<Output = String> + 'e>>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move { format!("{}@{}", self.label, self.ex.sleep(self.ms).await) })
    }
}

async fn fetch(ex: Executor, id: u32) -> Result<u32, String> {
    ex.sleep(u64::from(id * 7 % 5) * 10).await;
    match id {
        3 => Err(format!("fetch {id} failed")),
        _ => Ok(id * id),
    }
}

async fn fetch_twice(ex: &Executor, a: u32, b: u32) -> Result<u32, String> {
    let x = fetch(ex.clone(), a).await?;
    let y = fetch(ex.clone(), b).await?;
    Ok(x + y)
}

fn main() {
    let ex = Executor::default();
    let log: Rc<RefCell<Vec<String>>> = Rc::default();

    let (tx, mut rx) = channel::<(char, u32)>(2);
    for (name, pace) in [('a', 30), ('b', 45)] {
        let (tx, ex2) = (tx.clone(), ex.clone());
        ex.spawn(async move {
            for i in 0..4 {
                ex2.sleep(pace).await;
                tx.send((name, i)).await;
            }
        });
    }
    drop(tx);
    let consumer = {
        let (ex, log) = (ex.clone(), Rc::clone(&log));
        ex.clone().spawn(async move {
            let mut total = 0;
            while let Some((who, n)) = rx.recv().await {
                log.borrow_mut().push(format!("{:>3} got {who}{n}", ex.clock.now.get()));
                ex.sleep(25).await;
                total += n;
            }
            total
        })
    };
    let main_task = ex.spawn({
        let ex = ex.clone();
        let log = log.clone();
        async move {
            let results = join_all((1..=5).map(|i| fetch(ex.clone(), i))).await;
            log.borrow_mut().push(format!("{:>3} joined {results:?}", ex.clock.now.get()));
            let all: Result<Vec<u32>, _> = results.into_iter().collect();
            log.borrow_mut().push(format!("    {all:?}"));
            for (work, limit) in [(50, 80), (90, 60)] {
                match select(ex.sleep(work), ex.sleep(limit)).await {
                    Either::Left(t) => log.borrow_mut().push(format!("{t:>3} finished")),
                    Either::Right(t) => log.borrow_mut().push(format!("{t:>3} timed out")),
                }
            }
            let s = Delay { ex: &ex, ms: 5, label: "delay" }.await;
            let pair = (fetch_twice(&ex, 1, 2).await, fetch_twice(&ex, 1, 3).await);
            format!("{s} {pair:?} total {}", consumer.await)
        }
    });
    let never = ex.spawn(std::future::pending::<u8>());
    let (polls, stuck) = ex.run();
    for l in log.borrow().iter() {
        println!("{l}");
    }
    println!("clock {}, {polls} polls, {stuck} stuck, timers left {}", ex.clock.now.get(), ex.clock.timers.borrow().len());
    println!("{:?}", main_task.0.borrow_mut().0.take());
    println!("never: {:?}", never.0.borrow().0);
    let wakes: Vec<u32> = ex.tasks.borrow().values().map(|t| t.waker.wakes.load(Ordering::Relaxed)).collect();
    println!("{wakes:?}");

    let mut cx = Context::from_waker(Waker::noop());
    let mut ready = pin!(async { 40 + std::future::ready(2).await });
    println!("{:?}", ready.as_mut().poll(&mut cx));
    let _ = ready.as_mut().poll(&mut cx);
}
