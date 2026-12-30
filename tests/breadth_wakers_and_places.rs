// A Waker is laid out as its RawWaker; references to values of enums that come out of a chain of iterators have a place, too.
use std::task::{Context, RawWaker, RawWakerVTable, Waker};
static LOG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn note(n: usize) { LOG.fetch_add(n, std::sync::atomic::Ordering::SeqCst); }
unsafe fn dup(p: *const ()) -> RawWaker { note(1); RawWaker::new(p, &TABLE) }
unsafe fn wake(_: *const ()) { note(10) }
unsafe fn by_ref(_: *const ()) { note(100) }
unsafe fn gone(_: *const ()) { note(1000) }
static TABLE: RawWakerVTable = RawWakerVTable::new(dup, wake, by_ref, gone);
fn shared() -> &'static Waker {
    struct Fixed(RawWaker);
    unsafe impl Sync for Fixed {}
    static ONE: Fixed = Fixed(RawWaker::new(std::ptr::null(), &TABLE));
    unsafe { &*(&ONE.0 as *const RawWaker as *const Waker) }
}
#[derive(Clone)] enum G { L(String), T(Box<(i32, String)>), N(Inner), U }
#[derive(Clone)] enum Inner { V(Vec<u8>) }
struct P { inner: Vec<(G, char)>, last: Option<Box<G>> }
impl P { fn iter(&self) -> Box<dyn DoubleEndedIterator<Item = &G> + '_> { Box::new(self.inner.iter().map(|(t, _)| t).chain(self.last.as_deref())) } }
fn main() {
    let cx = Context::from_waker(shared());
    cx.waker().wake_by_ref();
    let w = cx.waker().clone();
    w.wake();
    println!("{}", LOG.load(std::sync::atomic::Ordering::SeqCst));
    let list = vec![(G::L("a".into()), ','), (G::T(Box::new((1, "x".into()))), ','), (G::N(Inner::V(vec![1])), ',')];
    let p = P { inner: list, last: Some(Box::new(G::L("a".into()))) };
    let last = p.iter().last().unwrap();
    for g in p.iter() {
        println!("{}", std::ptr::eq(g, last));
    }
    let q = p.inner[2].0.clone();
    println!("{} {}", std::ptr::eq(&q, &p.inner[2].0), std::ptr::eq(&p.inner[2].0, p.iter().nth(2).unwrap()));
    let largest = p.iter().max_by_key(|g| match g { G::L(s) => s.len(), G::T(b) => b.0 as usize + 4, G::N(Inner::V(v)) => v.len(), G::U => 0 }).unwrap();
    println!("{:?}", p.iter().map(|g| std::ptr::eq(g, largest)).collect::<Vec<_>>());
    // Bytes of a text, one of them by a reference that may change.
    let s = String::from("us");
    if let [first, rest @ ..] = s.as_bytes() { println!("{} {:?}", first.is_ascii_alphabetic(), rest); }
}
