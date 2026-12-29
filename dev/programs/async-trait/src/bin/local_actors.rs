//! #[async_trait(?Send)] with Rc state, a round-robin executor and associated types.
use async_trait::async_trait;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::{poll_fn, Future};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

#[derive(Default)]
struct LocalExecutor {
    queue: VecDeque<(usize, Pin<Box<dyn Future<Output = ()>>>)>,
    polls: Vec<u32>,
}

impl LocalExecutor {
    fn spawn(&mut self, task: impl Future<Output = ()> + 'static) {
        self.queue.push_back((self.polls.len(), Box::pin(task)));
        self.polls.push(0);
    }

    /// Runs until all tasks finish; returns how many are stuck after `limit` rounds.
    fn run(&mut self, limit: u32) -> usize {
        let mut cx = Context::from_waker(Waker::noop());
        while let Some((id, mut task)) = self.queue.pop_front() {
            self.polls[id] += 1;
            match task.as_mut().poll(&mut cx) {
                Poll::Pending if self.polls[id] < limit => self.queue.push_back((id, task)),
                Poll::Pending => return self.queue.len() + 1,
                Poll::Ready(()) => {}
            }
        }
        0
    }
}

async fn yield_now() {
    let mut polls = 0..2;
    poll_fn(|_| if polls.next() == Some(0) { Poll::Pending } else { Poll::Ready(()) }).await
}

struct Channel<T>(Rc<RefCell<VecDeque<T>>>, Rc<Cell<bool>>);
impl<T> Channel<T> {
    fn share(&self) -> Self { Channel(self.0.clone(), self.1.clone()) }
}

#[async_trait(?Send)]
trait Actor {
    type Message;
    const NAME: &'static str;
    async fn receive(&mut self, message: Self::Message);
    async fn stopped(self: Box<Self>) -> String {
        format!("{} stopped", Self::NAME)
    }
}

struct Summer { total: Rc<Cell<i64>> }
struct Printer<'l> { log: Rc<RefCell<Vec<String>>>, prefix: &'l str }

#[async_trait(?Send)]
impl Actor for Summer {
    type Message = i64;
    const NAME: &'static str = "summer";
    async fn receive(&mut self, n: i64) {
        self.total.set(self.total.get() + n);
        yield_now().await;
        println!("summer: +{n} = {}", self.total.get());
    }
}

#[async_trait(?Send)]
impl<'l> Actor for Printer<'l> {
    type Message = (u8, String);
    const NAME: &'static str = "printer";
    async fn receive(&mut self, (times, text): (u8, String)) {
        for i in 0..times {
            println!("printer: {text} {i}");
            self.log.borrow_mut().push(format!("{}{text}#{i}", self.prefix));
            yield_now().await;
        }
    }
    async fn stopped(self: Box<Self>) -> String {
        format!("{} kept {} lines", Self::NAME, self.log.borrow().len())
    }
}

async fn drive<A: Actor>(mut actor: A, inbox: Channel<A::Message>) {
    loop {
        let message = inbox.0.borrow_mut().pop_front();
        match message {
            Some(m) => actor.receive(m).await,
            None if inbox.1.get() => return println!("{}", Box::new(actor).stopped().await),
            None => yield_now().await,
        }
    }
}

fn main() {
    let (total, log) = (Rc::new(Cell::new(0)), Rc::new(RefCell::new(vec![])));
    let (numbers, lines) = (Channel(Rc::default(), Rc::default()), Channel(Rc::default(), Rc::default()));
    let mut executor = LocalExecutor::default();
    executor.spawn(drive(Summer { total: total.clone() }, numbers.share()));
    executor.spawn(drive(Printer { log: log.clone(), prefix: "> " }, lines.share()));
    executor.spawn(async move {
        for n in 1..=3 {
            numbers.0.borrow_mut().push_back(n * 10);
            lines.0.borrow_mut().push_back((n as u8, format!("job{n}")));
            yield_now().await;
        }
        numbers.1.set(true); // `lines` is never closed: its actor waits forever
    });
    let stuck = executor.run(25);
    println!("total={} log={:?} polls={:?} stuck={stuck}", total.get(), log.borrow(), executor.polls);
    std::process::exit(stuck as i32);
}
