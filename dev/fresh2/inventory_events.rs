//! Event sourced warehouse: aggregates, a typed event store, snapshots, projections, typestate orders.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fmt::{self, Debug, Display};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::rc::Rc;

/// FNV, so that nothing here depends on the random state of the default hasher.
#[derive(Clone)]
struct Fnv(u64);
impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf29ce484222325)
    }
}
impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100000001b3);
        }
    }
}
type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;

struct Id<T> {
    raw: NonZeroU32,
    _kind: PhantomData<T>,
}
impl<T> Id<T> {
    fn new(n: u32) -> Option<Self> {
        NonZeroU32::new(n).map(|raw| Id { raw, _kind: PhantomData })
    }
}
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, o: &Self) -> bool {
        self.raw == o.raw
    }
}
impl<T> Eq for Id<T> {}
impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.raw.get().hash(h)
    }
}
impl<T: Aggregate> Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", T::KIND, self.raw)
    }
}

trait Aggregate: Default + Clone + 'static {
    const KIND: &'static str;
    type Command: Debug;
    type Event: Clone + Debug;
    type Error: Error;

    fn handle(&self, cmd: Self::Command) -> Result<Vec<Self::Event>, Self::Error>;
    fn apply(&mut self, e: &Self::Event);
}

#[derive(Default, Clone, Debug, PartialEq)]
struct StockItem {
    sku: Cow<'static, str>,
    on_hand: u32,
    reserved: BTreeMap<u32, u32>,
    retired: bool,
}

#[derive(Debug)]
enum StockCommand {
    Register(String),
    Receive(u32),
    Reserve { order: u32, units: u32 },
    Ship { order: u32 },
    Release { order: u32 },
    Retire,
}

#[derive(Debug, Clone, PartialEq)]
enum StockEvent {
    Registered { sku: Rc<str> },
    Received { units: u32 },
    Reserved { order: u32, units: u32 },
    Shipped { order: u32, units: u32 },
    Released { order: u32 },
    RanLow { left: u32 },
    Retired,
}

#[derive(Debug, PartialEq, Eq)]
enum StockError {
    NotRegistered,
    AlreadyRegistered(String),
    NotEnough { wanted: u32, available: u32 },
    NoReservation(u32),
    StillHolding(u32),
}

impl Display for StockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use StockError as E;
        match self {
            E::NotRegistered => f.write_str("item is not registered"),
            E::AlreadyRegistered(sku) => write!(f, "already registered as {sku}"),
            E::NotEnough { wanted, available } => write!(f, "wanted {wanted}, only {available} available"),
            E::NoReservation(o) => write!(f, "order {o} has no reservation"),
            E::StillHolding(n) => write!(f, "still {n} unit{} in stock", if *n == 1 { "" } else { "s" }),
        }
    }
}
impl Error for StockError {}

impl StockItem {
    const LOW: u32 = 5;
    fn available(&self) -> u32 {
        self.on_hand - self.reserved.values().sum::<u32>()
    }
}

impl Aggregate for StockItem {
    const KIND: &'static str = "stock";
    type Command = StockCommand;
    type Event = StockEvent;
    type Error = StockError;

    fn handle(&self, cmd: StockCommand) -> Result<Vec<StockEvent>, StockError> {
        use StockCommand::*;
        let known = !self.sku.is_empty() && !self.retired;
        Ok(match cmd {
            Register(_) if known => return Err(StockError::AlreadyRegistered(self.sku.to_string())),
            Register(sku) => vec![StockEvent::Registered { sku: sku.into() }],
            _ if !known => Err(StockError::NotRegistered)?,
            Receive(0) => vec![],
            Receive(units) => vec![StockEvent::Received { units }],
            Reserve { order, units } => {
                let left = self
                    .available()
                    .checked_sub(units)
                    .ok_or(StockError::NotEnough { wanted: units, available: self.available() })?;
                let mut events = vec![StockEvent::Reserved { order, units }];
                if left < Self::LOW && self.available() >= Self::LOW {
                    events.push(StockEvent::RanLow { left });
                }
                events
            }
            Ship { order } => {
                let units = *self.reserved.get(&order).ok_or(StockError::NoReservation(order))?;
                vec![StockEvent::Shipped { order, units }]
            }
            Release { order } if self.reserved.contains_key(&order) => vec![StockEvent::Released { order }],
            Release { order } => return Err(StockError::NoReservation(order)),
            Retire if self.on_hand > 0 => return Err(StockError::StillHolding(self.on_hand)),
            Retire => vec![StockEvent::Retired],
        })
    }

    fn apply(&mut self, e: &StockEvent) {
        match e {
            StockEvent::Registered { sku } => *self = StockItem { sku: Cow::Owned(sku.to_uppercase()), ..Self::default() },
            StockEvent::Received { units } => self.on_hand += units,
            &StockEvent::Reserved { order, units } => *self.reserved.entry(order).or_default() += units,
            StockEvent::Shipped { order, units } => {
                self.reserved.remove(order);
                self.on_hand -= units;
            }
            StockEvent::Released { order } => {
                self.reserved.remove(order);
            }
            StockEvent::RanLow { .. } => {}
            StockEvent::Retired => self.retired = true,
        }
    }
}

struct Stream<A: Aggregate> {
    events: Vec<A::Event>,
    snapshot: Option<(usize, A)>,
}

struct Store<A: Aggregate> {
    streams: FnvMap<Id<A>, Stream<A>>,
    subscribers: Vec<Box<dyn FnMut(Id<A>, &A::Event)>>,
    replayed: usize,
}

#[derive(Debug)]
enum StoreError<E> {
    Domain(E),
    Conflict { expected: usize, actual: usize },
}
impl<E: Display> Display for StoreError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(e) => write!(f, "rejected: {e}"),
            Self::Conflict { expected, actual } => write!(f, "version conflict: expected {expected}, is {actual}"),
        }
    }
}
impl<E: Error + 'static> Error for StoreError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Domain(e) => Some(e),
            _ => None,
        }
    }
}
impl<E> From<E> for StoreError<E> {
    fn from(e: E) -> Self {
        StoreError::Domain(e)
    }
}

impl<A: Aggregate> Store<A> {
    const SNAPSHOT_EVERY: usize = 4;

    fn new() -> Self {
        Store { streams: FnvMap::default(), subscribers: vec![], replayed: 0 }
    }

    fn load(&mut self, id: Id<A>) -> (usize, A) {
        let Some(s) = self.streams.get(&id) else { return (0, A::default()) };
        let (from, mut state) = s.snapshot.clone().unwrap_or_default();
        for e in &s.events[from..] {
            state.apply(e);
            self.replayed += 1;
        }
        (s.events.len(), state)
    }

    fn execute(&mut self, id: Id<A>, expected: Option<usize>, cmd: A::Command) -> Result<usize, StoreError<A::Error>> {
        let (version, mut state) = self.load(id);
        if let Some(expected) = expected.filter(|&e| e != version) {
            return Err(StoreError::Conflict { expected, actual: version });
        }
        let events = state.handle(cmd)?;
        let stream = self.streams.entry(id).or_insert_with(|| Stream { events: vec![], snapshot: None });
        for e in events {
            state.apply(&e);
            for s in self.subscribers.iter_mut() {
                s(id, &e);
            }
            stream.events.push(e);
        }
        let n = stream.events.len();
        if n >= stream.snapshot.as_ref().map_or(0, |s| s.0) + Self::SNAPSHOT_EVERY {
            stream.snapshot = Some((n, state));
        }
        Ok(n)
    }
}

// --- typestate: an order can only be shipped once it is paid
struct Draft;
struct Paid {
    reference: String,
}
struct Shipped {
    parcels: usize,
}

#[must_use]
struct Order<S> {
    number: u32,
    lines: Vec<(Id<StockItem>, u32)>,
    state: S,
}

impl Order<Draft> {
    fn new(number: u32) -> Self {
        Order { number, lines: Vec::new(), state: Draft }
    }
    fn line(mut self, id: Id<StockItem>, units: u32) -> Self {
        match self.lines.iter_mut().find(|l| l.0 == id) {
            Some(l) => l.1 += units,
            None => self.lines.push((id, units)),
        }
        self
    }
    /// Reserves everything or nothing.
    fn pay(self, store: &mut Store<StockItem>, reference: &str) -> Result<Order<Paid>, (Self, Box<dyn Error>)> {
        for (i, &(id, units)) in self.lines.iter().enumerate() {
            if let Err(e) = store.execute(id, None, StockCommand::Reserve { order: self.number, units }) {
                for (id, _) in &self.lines[..i] {
                    store.execute(*id, None, StockCommand::Release { order: self.number }).expect("was just reserved");
                }
                return Err((self, e.into()));
            }
        }
        Ok(Order { number: self.number, lines: self.lines, state: Paid { reference: reference.to_string() } })
    }
}
impl Order<Paid> {
    fn ship(self, store: &mut Store<StockItem>) -> Result<Order<Shipped>, StoreError<StockError>> {
        let Order { number, lines, state: Paid { reference } } = self;
        println!("  shipping {number} ({reference})");
        let parcels = lines.iter().map(|&(id, _)| store.execute(id, None, StockCommand::Ship { order: number })).collect::<Result<Vec<_>, _>>()?.len();
        Ok(Order { number, lines, state: Shipped { parcels } })
    }
}
impl<S> Order<S> {
    fn units(&self) -> u32 {
        self.lines.iter().map(|l| l.1).sum()
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut store: Store<StockItem> = Store::new();
    let journal: Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    let j = Rc::downgrade(&journal);
    store.subscribers.push(Box::new(move |id, e| {
        if let Some(j) = j.upgrade() {
            j.borrow_mut().push(format!("{id:?} {e:?}"));
        }
    }));
    let mut alarms = 0;
    store.subscribers.push(Box::new(move |id, e| {
        if let StockEvent::RanLow { left } = e {
            alarms += 1;
            println!("  alarm {alarms}: {id:?} is down to {left}");
        }
    }));

    let ids: Vec<Id<StockItem>> = (0..4).filter_map(Id::new).collect();
    let &[bolts, nuts, gears] = ids.as_slice() else { panic!("three ids") };
    println!("{ids:?} option is free: {}", size_of::<Option<Id<StockItem>>>() == size_of::<u32>());
    for (id, sku, n) in [(bolts, "bolt-m8", 40), (nuts, "nut-m8", 12), (gears, "gear", 2)] {
        store.execute(id, Some(0), StockCommand::Register(sku.into()))?;
        store.execute(id, Some(1), StockCommand::Receive(n))?;
    }

    let first = Order::new(501).line(bolts, 10).line(nuts, 4).line(nuts, 5);
    println!("order of {} units", first.units());
    let first = first.pay(&mut store, "visa-1").map_err(|(_, e)| e)?;
    let second = Order::new(502).line(bolts, 5).line(gears, 1).line(nuts, 4);
    let second = match second.pay(&mut store, "visa-2") {
        Ok(_) => unreachable!(),
        Err((order, why)) => {
            println!("502: {why}; cause {:?}", why.source().map(ToString::to_string));
            println!("available: {:?}", ids.iter().map(|&i| store.load(i).1.available()).collect::<Vec<_>>());
            store.execute(nuts, None, StockCommand::Receive(20))?;
            order.pay(&mut store, "visa-2b").map_err(|e| e.1)?
        }
    };
    let done = [first.ship(&mut store)?, second.ship(&mut store)?];
    println!("{:?}", done.iter().map(|o| (o.number, o.state.parcels, o.units())).collect::<Vec<_>>());

    for (id, expected, cmd) in [
        (nuts, None, StockCommand::Ship { order: 9 }),
        (nuts, Some(3), StockCommand::Receive(1)),
        (gears, None, StockCommand::Retire),
        (gears, None, StockCommand::Register("cog".to_string())),
        (gears, None, StockCommand::Reserve { order: 1, units: 1 }),
        (gears, None, StockCommand::Ship { order: 1 }),
        (gears, None, StockCommand::Receive(0)),
        (gears, None, StockCommand::Retire),
        (gears, None, StockCommand::Receive(5)),
        (gears, None, StockCommand::Register("cog".to_string())),
        (Id::new(77).unwrap(), None, StockCommand::Release { order: 1 }),
    ] {
        let what = format!("{cmd:?}");
        match store.execute(id, expected, cmd) {
            Ok(v) => println!("{id:?} {what} -> version {v}"),
            Err(e) => println!("{id:?} {what} -> {e}"),
        }
    }
    let (v, state) = store.load(nuts);
    println!("v{v} {state:?}");
    let replay = store.streams[&nuts].events.iter().fold(StockItem::default(), |mut s, e| { s.apply(e); s });
    println!("snapshot agrees with replay: {}, {} events replayed", replay == state, store.replayed);
    for (i, l) in journal.borrow().iter().enumerate().filter(|(i, _)| i % 4 == 0) {
        println!("{i:>3} {l}");
    }
    let mut h = Fnv::default();
    "warehouse".hash(&mut h);
    h.write_u32(7);
    (1u8, 'x', [2u16, 3], Some("y"), true).hash(&mut h);
    println!("{:016x}", h.finish());
    drop(journal);
    store.execute(bolts, None, StockCommand::Reserve { order: 3, units: 26 })?;
    println!("not reached");
    Ok(())
}
