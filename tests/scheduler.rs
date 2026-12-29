// A cooperative scheduler, a priority queue, an event system with Rc<RefCell>, and a state machine.
use std::cell::{Cell, RefCell};
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, BTreeSet, HashMap, VecDeque};
use std::fmt;
use std::rc::{Rc, Weak};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Priority { Low = 1, Normal = 5, High = 10 }

#[derive(Debug, PartialEq)]
enum Step { Yield, Sleep(u64), Wait(TaskId), Done(Result<i32, String>) }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct TaskId(usize);

trait Task {
    fn step(&mut self, ctx: &mut Context<'_>) -> Step;
    fn name(&self) -> String { String::from("anonymous") }
}
struct Context<'a> { now: u64, log: &'a mut Vec<String>, results: &'a HashMap<TaskId, Result<i32, String>>, spawn: Vec<(Priority, Box<dyn Task>)> }

struct FnTask<F>(&'static str, F);
impl<F: FnMut(&mut Context<'_>) -> Step> Task for FnTask<F> {
    fn step(&mut self, ctx: &mut Context<'_>) -> Step { (self.1)(ctx) }
    fn name(&self) -> String { self.0.to_string() }
}
struct Slot { id: TaskId, prio: Priority, task: Option<Box<dyn Task>>, runs: u32 }
#[derive(PartialEq, Eq)]
struct Ready { prio: Priority, seq: u64, id: TaskId }
impl Ord for Ready { fn cmp(&self, o: &Self) -> Ordering { self.prio.cmp(&o.prio).then_with(|| o.seq.cmp(&self.seq)) } }
impl PartialOrd for Ready { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

#[derive(Default)]
struct Scheduler { slots: Vec<Slot>, ready: BinaryHeap<Ready>, sleeping: BinaryHeap<Reverse<(u64, TaskId)>>, waiting: HashMap<TaskId, Vec<TaskId>>, results: HashMap<TaskId, Result<i32, String>>, now: u64, seq: u64, log: Vec<String> }
impl Scheduler {
    fn spawn(&mut self, prio: Priority, task: impl Task + 'static) -> TaskId { self.spawn_boxed(prio, Box::new(task)) }
    fn spawn_boxed(&mut self, prio: Priority, task: Box<dyn Task>) -> TaskId {
        let id = TaskId(self.slots.len());
        self.slots.push(Slot { id, prio, task: Some(task), runs: 0 });
        self.enqueue(id);
        id
    }
    fn enqueue(&mut self, id: TaskId) { self.seq += 1; self.ready.push(Ready { prio: self.slots[id.0].prio, seq: self.seq, id }); }
    fn run(&mut self) -> Result<u64, Vec<String>> {
        loop {
            while let Some(&Reverse((at, id))) = self.sleeping.peek() {
                if at > self.now { break; }
                self.sleeping.pop();
                self.enqueue(id);
            }
            let Some(Ready { id, .. }) = self.ready.pop() else {
                match self.sleeping.peek() {
                    Some(Reverse((at, _))) => { self.now = *at; continue; }
                    None if self.waiting.is_empty() => return Ok(self.now),
                    None => {
                        let mut stuck: Vec<_> = self.waiting.values().flatten().map(|t| self.slots[t.0].task.as_ref().map(|t| t.name()).unwrap_or_default()).collect();
                        stuck.sort();
                        return Err(stuck);
                    }
                }
            };
            let slot = &mut self.slots[id.0];
            slot.runs += 1;
            let mut ctx = Context { now: self.now, log: &mut self.log, results: &self.results, spawn: vec![] };
            let step = slot.task.as_mut().expect("task is gone").step(&mut ctx);
            let spawned = ctx.spawn;
            self.now += 1;
            match step {
                Step::Yield => self.enqueue(id),
                Step::Sleep(n) => self.sleeping.push(Reverse((self.now + n, id))),
                Step::Wait(on) if self.results.contains_key(&on) => self.enqueue(id),
                Step::Wait(on) => self.waiting.entry(on).or_default().push(id),
                Step::Done(r) => {
                    let name = slot.task.take().map(|t| t.name()).unwrap();
                    self.log.push(format!("{:>3} {name} -> {r:?} after {} runs", self.now, slot.runs));
                    self.results.insert(id, r);
                    for w in self.waiting.remove(&id).into_iter().flatten() { self.enqueue(w); }
                }
            }
            for (p, t) in spawned { self.spawn_boxed(p, t); }
        }
    }
}

// ---- events
type Handler = Rc<dyn Fn(&Event, &Bus)>;
#[derive(Debug, Clone)]
enum Event { Click { x: i32, y: i32 }, Key(char), Tick }
impl Event { fn kind(&self) -> &'static str { match self { Event::Click { .. } => "click", Event::Key(_) => "key", Event::Tick => "tick" } } }
#[derive(Default)]
struct Bus { handlers: RefCell<HashMap<&'static str, Vec<(u32, Handler)>>>, next: Cell<u32>, queue: RefCell<VecDeque<Event>>, depth: Cell<usize> }
struct Subscription<'b> { bus: &'b Bus, kind: &'static str, id: u32 }
impl Drop for Subscription<'_> { fn drop(&mut self) { let mut h = self.bus.handlers.borrow_mut(); let v = h.get_mut(self.kind).unwrap(); v.retain(|(id, _)| *id != self.id); println!("unsubscribed {} #{} ({} left)", self.kind, self.id, v.len()); } }
impl Bus {
    fn on(&self, kind: &'static str, f: impl Fn(&Event, &Bus) + 'static) -> Subscription<'_> {
        let id = self.next.replace(self.next.get() + 1);
        self.handlers.borrow_mut().entry(kind).or_default().push((id, Rc::new(f)));
        Subscription { bus: self, kind, id }
    }
    fn emit(&self, e: Event) {
        self.queue.borrow_mut().push_back(e);
        if self.depth.get() > 0 { return; }
        self.depth.set(1);
        while let Some(e) = { let next = self.queue.borrow_mut().pop_front(); next } {
            let hs: Vec<Handler> = self.handlers.borrow().get(e.kind()).map(|v| v.iter().map(|(_, h)| Rc::clone(h)).collect()).unwrap_or_default();
            for h in &hs { h(&e, self); }
        }
        self.depth.set(0);
    }
}

// ---- widgets with parents
struct Widget { name: String, parent: RefCell<Weak<Widget>>, children: RefCell<Vec<Rc<Widget>>>, hits: Cell<u32> }
impl Widget {
    fn new(name: impl Into<String>, children: Vec<Rc<Widget>>) -> Rc<Widget> {
        let w = Rc::new(Widget { name: name.into(), parent: RefCell::new(Weak::new()), children: RefCell::new(children), hits: Cell::new(0) });
        for c in w.children.borrow().iter() { *c.parent.borrow_mut() = Rc::downgrade(&w); }
        w
    }
    fn path(&self) -> String { match self.parent.borrow().upgrade() { Some(p) => p.path() + "/" + &self.name, None => self.name.clone() } }
    fn bubble(self: &Rc<Self>) -> u32 { self.hits.set(self.hits.get() + 1); self.parent.borrow().upgrade().map_or(0, |p| p.bubble()) + 1 }
}
impl fmt::Debug for Widget { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_struct(&self.name).field("hits", &self.hits.get()).field("children", &self.children.borrow()).finish() } }
impl Drop for Widget { fn drop(&mut self) { println!("drop {}", self.name); } }

fn main() {
    let mut s = Scheduler::default();
    let mut n = 0;
    let worker = s.spawn(Priority::Low, FnTask("worker", move |ctx: &mut Context<'_>| { n += 1; ctx.log.push(format!("{:>3} worker {n}", ctx.now)); if n < 3 { Step::Sleep(n as u64 * 4) } else { Step::Done(Ok(n * 100)) } }));
    s.spawn(Priority::High, FnTask("boss", move |ctx: &mut Context| match ctx.results.get(&worker) {
        None => { ctx.log.push(format!("{:>3} boss waits", ctx.now)); Step::Wait(worker) }
        Some(Ok(v)) if *v > 1000 => Step::Done(Ok(*v)),
        Some(Ok(v)) => { let v = *v; ctx.spawn.push((Priority::Normal, Box::new(FnTask("child", move |_: &mut Context| Step::Done(Err(format!("only {v}"))))))); Step::Done(Ok(v / 7)) }
        Some(Err(e)) => Step::Done(Err(e.clone())),
    }));
    let mut fibs = (0..).scan((0u32, 1u32), |st, _| { let r = st.0; *st = (st.1, st.0 + st.1); Some(r) });
    s.spawn(Priority::Normal, FnTask("fib", move |ctx: &mut Context| { let f = fibs.next().unwrap(); if f > 10 { Step::Done(Ok(f as i32)) } else { ctx.log.push(format!("fib {f}")); Step::Yield } }));
    println!("{:?}", s.run());
    println!("{}", s.log.join("\n"));
    s.spawn(Priority::Low, FnTask("stuck", |_: &mut Context| Step::Wait(TaskId(99))));
    println!("{:?} {:?}", s.run(), s.slots.iter().map(|s| (s.id.0, s.runs, s.prio as i32)).collect::<BTreeSet<_>>());

    let bus = Bus::default();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let _a = bus.on("click", { let seen = seen.clone(); move |e, bus| { if let Event::Click { x, y } = *e { seen.borrow_mut().push(format!("click {}", x + y)); if x > 0 { bus.emit(Event::Click { x: x - 1, y }); bus.emit(Event::Key('k')); } } } });
    {
        let seen = Rc::clone(&seen);
        let _b = bus.on("key", move |e, _| seen.borrow_mut().push(format!("{e:?}")));
        let _c = bus.on("click", |e, _| if let Event::Click { x: 0, .. } = e { println!("at the edge: {e:?}") });
        bus.emit(Event::Click { x: 2, y: 5 });
    }
    bus.emit(Event::Key('q'));
    bus.emit(Event::Tick);
    println!("{:?} rc={}", seen.borrow(), Rc::strong_count(&seen));

    let leaf = Widget::new("ok", vec![]);
    let root = Widget::new("window", vec![Widget::new("panel", vec![leaf.clone(), Widget::new("cancel", vec![])]), Widget::new(String::from("status"), Vec::new())]);
    println!("{} {}", leaf.path(), leaf.bubble());
    println!("{root:?}\n{:#?}", root.children.borrow()[0]);
    drop(root);
    println!("{} {} {}", leaf.path(), leaf.bubble(), leaf.hits.get());
}
