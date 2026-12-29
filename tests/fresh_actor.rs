use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Debug};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

trait Message: Send + 'static {
    type Reply: Send + Debug;
}
trait Handler<M: Message>: Actor {
    fn handle(&mut self, msg: M, ctx: &mut Context) -> M::Reply;
}
trait Actor: Send + Sized + 'static {
    fn started(&mut self, _ctx: &mut Context) {}
    fn stopped(self) -> String {
        std::any::type_name::<Self>().rsplit("::").next().unwrap().to_lowercase()
    }
}

#[derive(Default)]
struct Context {
    stop: bool,
    handled: usize,
}

trait Envelope<A: Actor>: Send {
    fn deliver(self: Box<Self>, actor: &mut A, ctx: &mut Context);
}
struct Packed<M: Message> {
    msg: M,
    reply: Option<Sender<M::Reply>>,
}
impl<A: Handler<M>, M: Message> Envelope<A> for Packed<M> {
    fn deliver(self: Box<Self>, actor: &mut A, ctx: &mut Context) {
        let Packed { msg, reply } = *self;
        let r = actor.handle(msg, ctx);
        if let Some(tx) = reply {
            let _ = tx.send(r);
        }
    }
}

struct Addr<A: Actor> {
    tx: Sender<Box<dyn Envelope<A>>>,
}
impl<A: Actor> Clone for Addr<A> {
    fn clone(&self) -> Self {
        Addr { tx: self.tx.clone() }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Gone;
impl fmt::Display for Gone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the actor is gone")
    }
}
impl<A: Actor> Addr<A> {
    fn tell<M: Message>(&self, msg: M) -> Result<(), Gone>
    where
        A: Handler<M>,
    {
        self.tx.send(Box::new(Packed { msg, reply: None })).map_err(|_| Gone)
    }
    fn ask<M: Message>(&self, msg: M) -> Result<M::Reply, Gone>
    where
        A: Handler<M>,
    {
        let (tx, rx) = channel();
        self.tx.send(Box::new(Packed { msg, reply: Some(tx) })).map_err(|_| Gone)?;
        rx.recv().map_err(|_| Gone)
    }
}

fn spawn<A: Actor>(mut actor: A) -> (Addr<A>, thread::JoinHandle<(String, usize)>) {
    let (tx, rx): (_, Receiver<Box<dyn Envelope<A>>>) = channel();
    let handle = thread::spawn(move || {
        let mut ctx = Context::default();
        actor.started(&mut ctx);
        for envelope in rx {
            ctx.handled += 1;
            envelope.deliver(&mut actor, &mut ctx);
            if ctx.stop {
                break;
            }
        }
        (actor.stopped(), ctx.handled)
    });
    (Addr { tx }, handle)
}

struct Add(i64);
struct Get;
struct Reset(Option<String>);
struct Stop;
impl Message for Add { type Reply = i64; }
impl Message for Get { type Reply = (i64, Vec<String>); }
impl Message for Reset { type Reply = Result<(), String>; }
impl Message for Stop { type Reply = (); }

struct Counter { total: i64, log: Vec<String> }
impl Actor for Counter {
    fn started(&mut self, ctx: &mut Context) {
        self.log.push(format!("started {}", ctx.handled));
    }
}
impl Handler<Add> for Counter {
    fn handle(&mut self, Add(n): Add, _: &mut Context) -> i64 {
        self.total += n;
        self.total
    }
}
impl Handler<Get> for Counter {
    fn handle(&mut self, _: Get, _: &mut Context) -> (i64, Vec<String>) {
        (self.total, std::mem::take(&mut self.log))
    }
}
impl Handler<Reset> for Counter {
    fn handle(&mut self, msg: Reset, ctx: &mut Context) -> Result<(), String> {
        let why = msg.0.ok_or_else(|| format!("no reason given (message {})", ctx.handled))?;
        self.log.push(why);
        self.total = 0;
        Ok(())
    }
}
impl Handler<Stop> for Counter {
    fn handle(&mut self, _: Stop, ctx: &mut Context) {
        ctx.stop = true;
    }
}

struct Stats(Arc<Mutex<BTreeMap<String, u32>>>);
impl Actor for Stats {
    fn stopped(self) -> String {
        let n = lock(&self.0).len();
        format!("stats of {n}")
    }
}
struct Word<'a>(std::borrow::Cow<'a, str>);
impl Message for Word<'static> { type Reply = u32; }
impl Handler<Word<'static>> for Stats {
    fn handle(&mut self, w: Word<'static>, _: &mut Context) -> u32 {
        let mut map = lock(&self.0);
        let n = map.entry(w.0.into_owned()).or_insert(0);
        *n += 1;
        *n
    }
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn main() {
    let (counter, h) = spawn(Counter { total: 0, log: vec![] });
    let clones: Vec<_> = (1..=4i64).map(|i| { let c = counter.clone(); thread::spawn(move || (0..10).for_each(|k| c.tell(Add(i * k)).unwrap())) }).collect();
    clones.into_iter().for_each(|t| t.join().unwrap());
    println!("{:?}", counter.ask(Get));
    println!("{:?} {:?}", counter.ask(Reset(None)), counter.ask(Reset(Some("because".into()))));
    println!("{:?} {:?}", counter.ask(Add(7)), counter.ask(Get).unwrap().1);
    println!("{:?}", counter.ask(Stop));
    println!("{:?}", h.join().unwrap());
    println!("{:?} {}", counter.tell(Add(1)), counter.ask(Get).unwrap_err());
    let shared = Arc::new(Mutex::new(BTreeMap::new()));
    let (stats, h) = spawn(Stats(Arc::clone(&shared)));
    let seen: HashMap<&str, u32> = "to be or not to be".split(' ').map(|w| (w, stats.ask(Word(w.into())).unwrap())).collect();
    let mut seen: Vec<_> = seen.into_iter().collect();
    seen.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{seen:?}");
    drop(stats);
    println!("{} {:?}", h.join().unwrap().0, lock(&shared));
}
