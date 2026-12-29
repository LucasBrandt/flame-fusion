use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::mem::{self, ManuallyDrop};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

thread_local!(static LOG: RefCell<Vec<String>> = RefCell::default());

fn log(s: impl Into<String>) {
    LOG.with_borrow_mut(|l| l.push(s.into()));
}
fn flush(title: &str) {
    println!("{title}: {}", LOG.take().join(" "));
}

struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        log(self.0);
    }
}

/// An object pool whose guards give their object back.
struct Pool<T> {
    free: RefCell<Vec<T>>,
    make: Box<dyn Fn(usize) -> T>,
    made: Cell<usize>,
}
struct Lease<'p, T> {
    item: Option<T>,
    pool: &'p Pool<T>,
}
impl<T> Pool<T> {
    fn new(make: impl Fn(usize) -> T + 'static) -> Self {
        Pool { free: RefCell::new(vec![]), make: Box::new(make), made: Cell::new(0) }
    }
    fn lease(&self) -> Lease<'_, T> {
        let item = self.free.borrow_mut().pop().unwrap_or_else(|| {
            self.made.set(self.made.get() + 1);
            (self.make)(self.made.get())
        });
        Lease { item: Some(item), pool: self }
    }
}
impl<T> Lease<'_, T> {
    fn keep(mut self) -> T {
        self.item.take().expect("present until dropped")
    }
}
impl<T> Drop for Lease<'_, T> {
    fn drop(&mut self) {
        if let Some(item) = self.item.take() {
            self.pool.free.borrow_mut().push(item);
        }
    }
}
impl<T> Deref for Lease<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.item.as_ref().unwrap()
    }
}
impl<T> DerefMut for Lease<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.item.as_mut().unwrap()
    }
}

struct Defer<F: FnOnce()>(ManuallyDrop<F>);
impl<F: FnOnce()> Defer<F> {
    fn new(f: F) -> Self {
        Defer(ManuallyDrop::new(f))
    }
    fn cancel(mut self) {
        // SAFETY: self is forgotten right after, so the closure is dropped once.
        unsafe { ManuallyDrop::drop(&mut self.0) };
        mem::forget(self);
    }
}
impl<F: FnOnce()> Drop for Defer<F> {
    fn drop(&mut self) {
        // SAFETY: drop runs once and nothing uses the closure afterwards.
        let f = unsafe { ManuallyDrop::take(&mut self.0) };
        f();
    }
}

struct Transaction<'a> {
    data: &'a mut BTreeMap<&'static str, i32>,
    undo: Vec<(&'static str, Option<i32>)>,
    committed: bool,
}
impl<'a> Transaction<'a> {
    fn begin(data: &'a mut BTreeMap<&'static str, i32>) -> Self {
        Transaction { data, undo: vec![], committed: false }
    }
    fn set(&mut self, k: &'static str, v: i32) -> Result<&mut Self, String> {
        if v < 0 {
            return Err(format!("{k} would be {v}"));
        }
        let old = self.data.insert(k, v);
        self.undo.push((k, old));
        Ok(self)
    }
    fn commit(mut self) {
        self.committed = true;
    }
}
impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.committed {
            for (k, old) in self.undo.drain(..).rev() {
                match old {
                    Some(v) => self.data.insert(k, v),
                    None => self.data.remove(k),
                };
            }
        }
    }
}

fn transfer(data: &mut BTreeMap<&'static str, i32>, amount: i32) -> Result<(), String> {
    let (a, b) = (data["a"], *data.get("b").unwrap_or(&0));
    let mut t = Transaction::begin(data);
    t.set("b", b + amount)?.set("a", a - amount)?;
    t.commit();
    Ok(())
}

struct Pair {
    second: Loud,
    first: Loud,
}
enum Holder {
    One(Loud),
    Two(Loud, Loud),
    Empty,
}

fn early(n: i32) -> Option<Loud> {
    let _a = Loud("a");
    let b = Loud("b");
    if n == 0 {
        return None;
    }
    let _c = Loud("c");
    if n == 1 { Some(b) } else { None }
}

fn main() {
    {
        let _x = Loud("x");
        let _ = Loud("ignored");
        let _y = Loud("y");
        let p = Pair { first: Loud("first"), second: Loud("second") };
        let Pair { first, .. } = p;
        log("moved");
        drop(first);
    }
    flush("scope");
    for n in 0..3 {
        let r = early(n);
        log("|");
        drop(r);
        flush("early");
    }
    let mut v = vec![Loud("1"), Loud("2"), Loud("3"), Loud("4")];
    v.truncate(3);
    v[0] = Loud("one");
    let removed = v.remove(1);
    log("-");
    v.insert(0, removed);
    v.retain(|l| l.0 != "3");
    v.extend([Loud("5")]);
    let taken: Vec<Loud> = v.drain(1..).collect();
    log("drained");
    drop(v);
    drop(taken);
    flush("vec");

    let mut h = Holder::Two(Loud("l"), Loud("r"));
    if let Holder::Two(l, _) = &mut h {
        *l = Loud("l2");
    }
    h = match h {
        Holder::Two(_, r) => Holder::One(r),
        other => other,
    };
    log("matched");
    if let Holder::One(ref o) = h {
        log(o.0.to_uppercase());
    }
    h = Holder::Empty;
    log(if matches!(h, Holder::Empty) { "empty" } else { "full" });
    flush("enum");

    let shared = Rc::new(Loud("shared"));
    let mut q: VecDeque<Rc<Loud>> = std::iter::repeat_n(shared, 3).collect();
    while let Some(r) = q.pop_front() {
        log(Rc::strong_count(&r).to_string());
        if let Ok(inner) = Rc::try_unwrap(r) {
            log("unwrapped");
            mem::forget(inner);
        }
    }
    flush("rc");

    let pool = Pool::new(|n| format!("buffer{n}"));
    {
        let mut a = pool.lease();
        let b = pool.lease();
        a.push('!');
        println!("{} {}", *a, b.len());
    }
    let again = pool.lease();
    println!("{} made {} free {}", *again, pool.made.get(), pool.free.borrow().len());
    let kept = again.keep();
    println!("{kept} free {}", pool.free.borrow().len());

    {
        let _d1 = Defer::new(|| log("deferred1"));
        let d2 = Defer::new(|| log("deferred2"));
        let guard = Loud("captured");
        let d3 = Defer::new(move || log(guard.0));
        d2.cancel();
        d3.cancel();
        log("body");
    }
    flush("defer");

    let mut accounts = BTreeMap::from([("a", 10)]);
    println!("{:?} {accounts:?}", transfer(&mut accounts, 4));
    println!("{:?} {accounts:?}", transfer(&mut accounts, 40));

    let cell = OnceCell::new();
    cell.get_or_init(|| Loud("once"));
    log(cell.set(Loud("twice")).is_err().to_string());
    let slot = Cell::new(Some(Loud("c1")));
    let old = slot.replace(Some(Loud("c2")));
    drop(slot);
    log("then");
    drop((old, cell));
    flush("cells");

    let r = std::panic::catch_unwind(|| {
        let _a = Loud("outer");
        let _v = [Loud("v1"), Loud("v2")];
        std::panic::resume_unwind(Box::new("quiet"));
    });
    println!("{:?}", r.unwrap_err().downcast_ref::<&str>());
    flush("unwind");
    let mut o = Some(Loud("o1"));
    let t = o.take();
    o.get_or_insert_with(|| Loud("o2")).0 = "o3";
    let s = mem::replace(&mut o, None).map(|l| l.0.len());
    log(format!("{s:?}"));
    match &t {
        Some(l) if l.0 == "nope" => log("never"),
        Some(_) | None => log("arm"),
    }
    drop(t);
    log(format!("{}", { let l = Loud("temp"); l.0.len() } + Loud("tail").0.len()));
    flush("options");
}
