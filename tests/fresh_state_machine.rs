use std::collections::HashMap;
use std::fmt::{self, Display};
use std::hash::Hash;
use std::marker::PhantomData;
use std::time::Duration;

// A typestate connection, plus a table driven machine.
mod conn {
    use super::*;

    pub struct Closed;
    pub struct Handshake {
        pub attempts: u8,
    }
    pub struct Open {
        pub(super) sent: usize,
    }

    pub trait State {
        const NAME: &'static str;
        fn describe(&self) -> String {
            Self::NAME.to_lowercase()
        }
    }
    impl State for Closed {
        const NAME: &'static str = "CLOSED";
    }
    impl State for Handshake {
        const NAME: &'static str = "HANDSHAKE";
        fn describe(&self) -> String {
            format!("handshake #{}", self.attempts)
        }
    }
    impl State for Open {
        const NAME: &'static str = "OPEN";
    }

    #[must_use]
    pub struct Conn<S: State> {
        pub(super) host: String,
        pub(super) state: S,
        log: Vec<String>,
    }

    impl Conn<Closed> {
        pub fn new(host: impl Into<String>) -> Self {
            Conn { host: host.into(), state: Closed, log: Vec::new() }
        }
        pub fn dial(self) -> Conn<Handshake> {
            self.become_(Handshake { attempts: 1 })
        }
    }

    impl Conn<Handshake> {
        pub fn retry(mut self) -> Result<Self, Conn<Closed>> {
            self.state.attempts += 1;
            if self.state.attempts > 3 { Err(self.become_(Closed)) } else { Ok(self) }
        }
        pub fn accept(self) -> Conn<Open> {
            self.become_(Open { sent: 0 })
        }
    }

    impl Conn<Open> {
        pub fn send(&mut self, data: &[u8]) -> &mut Self {
            self.state.sent += data.len();
            self
        }
        pub fn close(self) -> (Conn<Closed>, usize) {
            let n = self.state.sent;
            (self.become_(Closed), n)
        }
    }

    impl<S: State> Conn<S> {
        fn become_<T: State>(mut self, state: T) -> Conn<T> {
            self.log.push(format!("{}->{}", S::NAME, T::NAME));
            Conn { host: self.host, state, log: self.log }
        }
        pub fn history(&self) -> impl Iterator<Item = &str> {
            self.log.iter().map(String::as_str)
        }
    }

    impl<S: State> Display for Conn<S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{} [{}]", self.host, self.state.describe())
        }
    }
}

use conn::{Conn, State};

type Guard<C> = fn(&C) -> bool;
type Action<C> = Box<dyn Fn(&mut C)>;

struct Transition<S, C> {
    to: S,
    guard: Option<Guard<C>>,
    action: Option<Action<C>>,
}

struct Machine<S, E, C> {
    state: S,
    context: C,
    table: HashMap<(S, E), Vec<Transition<S, C>>>,
    trace: Vec<S>,
}

#[derive(Debug, PartialEq)]
enum Rejected<S, E> {
    NoTransition(S, E),
    Guarded { state: S, tried: usize },
}

struct MachineBuilder<S, E, C> {
    table: HashMap<(S, E), Vec<Transition<S, C>>>,
    _marker: PhantomData<fn() -> C>,
}

impl<S: Copy + Eq + Hash, E: Copy + Eq + Hash, C> MachineBuilder<S, E, C> {
    fn new() -> Self {
        Self { table: HashMap::new(), _marker: PhantomData }
    }
    fn on(mut self, from: S, event: E, to: S) -> Self {
        self.table.entry((from, event)).or_default().push(Transition { to, guard: None, action: None });
        self
    }
    fn on_if(mut self, from: S, event: E, to: S, guard: Guard<C>) -> Self {
        self.table.entry((from, event)).or_default().push(Transition { to, guard: Some(guard), action: None });
        self
    }
    fn run<F>(mut self, from: S, event: E, f: F) -> Self
    where
        F: Fn(&mut C) + 'static,
    {
        if let Some(t) = self.table.get_mut(&(from, event)).and_then(|v| v.last_mut()) {
            t.action = Some(Box::new(f));
        }
        self
    }
    fn build(self, start: S, context: C) -> Machine<S, E, C> {
        Machine { state: start, context, table: self.table, trace: vec![start] }
    }
}

impl<S: Copy + Eq + Hash, E: Copy + Eq + Hash, C> Machine<S, E, C> {
    fn fire(&mut self, event: E) -> Result<S, Rejected<S, E>> {
        let options =
            self.table.get(&(self.state, event)).ok_or(Rejected::NoTransition(self.state, event))?;
        let chosen = options
            .iter()
            .find(|t| t.guard.map_or(true, |g| g(&self.context)))
            .ok_or(Rejected::Guarded { state: self.state, tried: options.len() })?;
        if let Some(action) = &chosen.action {
            action(&mut self.context);
        }
        self.state = chosen.to;
        self.trace.push(self.state);
        Ok(self.state)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Light {
    Red,
    Green,
    Yellow,
    Fault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Event {
    Tick,
    Error,
    Reset,
}

#[derive(Debug, Default)]
struct Ctx {
    elapsed: Duration,
    errors: u32,
}

fn main() {
    let c = Conn::new("example.org").dial();
    println!("{c}");
    let c = c.retry().ok().expect("second attempt");
    println!("{c}");
    let mut open = c.accept();
    open.send(b"hello").send(&[1, 2, 3]);
    println!("{open} sent {}", open.state.sent);
    let (closed, sent) = open.close();
    println!("{closed} {sent} {:?}", closed.history().collect::<Vec<_>>());
    let mut attempt = Conn::new(String::from("nowhere")).dial();
    let failed = loop {
        attempt = match attempt.retry() {
            Ok(next) => next,
            Err(closed) => break closed,
        };
    };
    println!("{failed} after {}", failed.history().last().unwrap());
    println!("{}", <conn::Open as State>::NAME);

    let mut m = MachineBuilder::<Light, Event, Ctx>::new()
        .on(Light::Red, Event::Tick, Light::Green)
        .run(Light::Red, Event::Tick, |c| c.elapsed += Duration::from_secs(30))
        .on(Light::Green, Event::Tick, Light::Yellow)
        .run(Light::Green, Event::Tick, |c| c.elapsed += Duration::from_millis(20_500))
        .on(Light::Yellow, Event::Tick, Light::Red)
        .on(Light::Green, Event::Error, Light::Fault)
        .run(Light::Green, Event::Error, |c| c.errors += 1)
        .on_if(Light::Fault, Event::Reset, Light::Red, |c| c.errors < 2)
        .build(Light::Red, Ctx::default());
    use Event::*;
    for (i, e) in [Tick, Tick, Tick, Reset, Tick, Error, Tick, Reset, Tick, Error, Reset].into_iter().enumerate() {
        match m.fire(e) {
            Ok(s) => println!("{i:2} {e:?} => {s:?}"),
            Err(Rejected::NoTransition(s, e)) => println!("{i:2} {e:?} ignored in {s:?}"),
            Err(r @ Rejected::Guarded { .. }) => println!("{i:2} {r:?}"),
        }
    }
    println!("{:?}", m.context);
    let mut counts: Vec<(Light, usize)> = m
        .trace
        .iter()
        .fold(HashMap::new(), |mut h: HashMap<Light, usize>, s| {
            *h.entry(*s).or_default() += 1;
            h
        })
        .into_iter()
        .collect();
    counts.sort_unstable();
    println!("{counts:?}");
}
