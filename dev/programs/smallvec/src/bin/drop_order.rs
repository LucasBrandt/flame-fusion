//! SmallVec with elements that own resources: who is dropped, and when.
use smallvec::{smallvec, SmallVec};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local!(static LIVE: Cell<i32> = const { Cell::new(0) });

#[derive(Debug)]
struct Handle {
    id: u32,
    log: Rc<RefCell<Vec<u32>>>,
}
impl Handle {
    fn new(id: u32, log: &Rc<RefCell<Vec<u32>>>) -> Self {
        LIVE.with(|l| l.set(l.get() + 1));
        Handle { id, log: Rc::clone(log) }
    }
}
impl Clone for Handle {
    fn clone(&self) -> Self {
        Handle::new(self.id + 100, &self.log)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        LIVE.with(|l| l.set(l.get() - 1));
        self.log.borrow_mut().push(self.id);
    }
}

fn ids(v: &[Handle]) -> Vec<u32> {
    v.iter().map(|h| h.id).collect()
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let step = |label: &str| {
        println!("{label:<22} dropped {:?}, live {}", log.borrow_mut().drain(..).collect::<Vec<_>>(), LIVE.get());
    };
    let make = |range: std::ops::Range<u32>| range.map(|i| Handle::new(i, &log)).collect::<SmallVec<Handle, 4>>();

    {
        let v = make(0..3);
        println!("inline {:?} spilled={}", ids(&v), v.spilled());
    }
    step("inline scope");
    {
        let v = make(0..6);
        println!("heap {:?} spilled={}", ids(&v), v.spilled());
    }
    step("heap scope");

    let mut v = make(0..7);
    v.truncate(5);
    step("truncate(5)");
    let taken = v.remove(1);
    step("remove(1) kept");
    drop(taken);
    step("drop(taken)");
    v.retain(|h| h.id != 3);
    step("retain");
    println!("left {:?}", ids(&v));
    v[0] = Handle::new(50, &log);
    step("assign v[0]");

    {
        let mut drain = v.drain(..2);
        println!("first drained: {:?}", drain.next().map(|h| h.id));
        step("partial drain");
    }
    step("drain finished");
    println!("left {:?}", ids(&v));

    let copy = v.clone();
    println!("clone {:?} of {:?}", ids(&copy), ids(&v));
    drop(copy);
    step("drop clone");
    v.clear();
    step("clear");

    let mut iter = make(10..16).into_iter();
    let picked = (iter.next().unwrap(), iter.next_back().unwrap());
    println!("ends {} and {}, {} between: {:?}", picked.0.id, picked.1.id, iter.len(), ids(iter.as_slice()));
    drop(iter);
    step("drop IntoIter");
    drop(picked);
    step("drop picked");

    let nested: SmallVec<SmallVec<Handle, 4>, 1> = smallvec![make(20..22), make(30..31)];
    println!("nested {:?}", nested.iter().map(|v| ids(v)).collect::<Vec<_>>());
    let flat: SmallVec<Handle, 1> = nested.into_iter().flatten().collect();
    step("flatten");
    let vec: Vec<Handle> = flat.into_vec();
    step("into_vec");
    let mut tail = SmallVec::<Handle, 4>::from(vec);
    let rest = tail.split_off(1);
    println!("split {:?} {:?}", ids(&tail), ids(&rest));
    drop((rest, tail));
    step("drop tuple");

    let filled: SmallVec<Handle, 2> = smallvec![Handle::new(1, &log); 3];
    println!("repeat {:?}", ids(&filled));
    drop(filled);
    step("drop repeat");

    let strong = Rc::strong_count(&log);
    println!("references to the log: {strong}");
    std::process::exit(if LIVE.get() == 0 { 0 } else { 1 });
}
