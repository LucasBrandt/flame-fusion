#![allow(warnings)]
use std::{borrow::Cow, cell::*, collections::*, cmp::Reverse, mem::ManuallyDrop, ops::*, panic::*, sync::OnceLock, task::Poll};
fn go(n: &str, f: impl FnOnce()) { eprintln!("{n}"); let _ = catch_unwind(AssertUnwindSafe(f)); }
fn main() {
    { let x: Vec<RefCell<i32>> = vec![RefCell::new(1)]; { let y = &x; let _g = (x[0]).borrow_mut(); go("vec", || { let _z = y.clone(); }); } }
    { let x: VecDeque<RefCell<i32>> = VecDeque::from([RefCell::new(1)]); { let y = &x; let _g = (x[0]).borrow_mut(); go("deque", || { let _z = y.clone(); }); } }
    { let x: LinkedList<RefCell<i32>> = LinkedList::from([RefCell::new(1)]); { let y = &x; let _g = (x.front().unwrap()).borrow_mut(); go("list", || { let _z = y.clone(); }); } }
    { let x: Option<RefCell<i32>> = Some(RefCell::new(1)); { let y = &x; let _g = (x.as_ref().unwrap()).borrow_mut(); go("opt", || { let _z = y.clone(); }); } }
    { let x: Result<RefCell<i32>, i32> = Ok(RefCell::new(1)); { let y = &x; let _g = (x.as_ref().unwrap()).borrow_mut(); go("ok", || { let _z = y.clone(); }); } }
    { let x: Result<i32, RefCell<i32>> = Err(RefCell::new(1)); { let y = &x; let _g = (x.as_ref().unwrap_err()).borrow_mut(); go("err", || { let _z = y.clone(); }); } }
    { let x: Box<RefCell<i32>> = Box::new(RefCell::new(1)); { let y = &x; let _g = (x).borrow_mut(); go("bx", || { let _z = y.clone(); }); } }
    { let x: [RefCell<i32>; 1] = [RefCell::new(1)]; { let y = &x; let _g = (x[0]).borrow_mut(); go("arr1", || { let _z = y.clone(); }); } }
    { let x: [RefCell<i32>; 3] = [RefCell::new(1), RefCell::new(1), RefCell::new(1)]; { let y = &x; let _g = (x[1]).borrow_mut(); go("arr3", || { let _z = y.clone(); }); } }
    { let x: (RefCell<i32>,) = (RefCell::new(1),); { let y = &x; let _g = (x.0).borrow_mut(); go("tup1", || { let _z = y.clone(); }); } }
    { let x: (i32, RefCell<i32>) = (1, RefCell::new(1)); { let y = &x; let _g = (x.1).borrow_mut(); go("tup2", || { let _z = y.clone(); }); } }
    { let x: (RefCell<i32>, i32) = (RefCell::new(1), 1); { let y = &x; let _g = (x.0).borrow_mut(); go("tup20", || { let _z = y.clone(); }); } }
    { let x: (i32, RefCell<i32>, i32) = (1, RefCell::new(1), 1); { let y = &x; let _g = (x.1).borrow_mut(); go("tup3", || { let _z = y.clone(); }); } }
    { let x: HashMap<i32, RefCell<i32>> = HashMap::from([(1, RefCell::new(1))]); { let y = &x; let _g = (x[&1]).borrow_mut(); go("hash", || { let _z = y.clone(); }); } }
    { let x: BTreeMap<i32, RefCell<i32>> = BTreeMap::from([(1, RefCell::new(1))]); { let y = &x; let _g = (x[&1]).borrow_mut(); go("btree", || { let _z = y.clone(); }); } }
    { let x: BinaryHeap<RefCell<i32>> = BinaryHeap::from([RefCell::new(1)]); { let y = &x; let _g = (x.peek().unwrap()).borrow_mut(); go("heap", || { let _z = y.clone(); }); } }
    { let x: Box<[RefCell<i32>]> = vec![RefCell::new(1)].into_boxed_slice(); { let y = &x; let _g = (x[0]).borrow_mut(); go("bslice", || { let _z = y.clone(); }); } }
    { let x: ManuallyDrop<RefCell<i32>> = ManuallyDrop::new(RefCell::new(1)); { let y = &x; let _g = (x).borrow_mut(); go("md", || { let _z = y.clone(); }); } }
    { let x: Reverse<RefCell<i32>> = Reverse(RefCell::new(1)); { let y = &x; let _g = (x.0).borrow_mut(); go("rev", || { let _z = y.clone(); }); } }
    { let x: Poll<RefCell<i32>> = Poll::Ready(RefCell::new(1)); { let y = &x; let _g = ((match &x { Poll::Ready(c) => c, _ => loop {} })).borrow_mut(); go("poll", || { let _z = y.clone(); }); } }
    { let x: OnceCell<RefCell<i32>> = OnceCell::from(RefCell::new(1)); { let y = &x; let _g = (x.get().unwrap()).borrow_mut(); go("once", || { let _z = y.clone(); }); } }
    { let x: Range<RefCell<i32>> = RefCell::new(1)..RefCell::new(1); { let y = &x; let _g = (x.end).borrow_mut(); go("range", || { let _z = y.clone(); }); } }
    { let x: Vec<Vec<RefCell<i32>>> = vec![vec![RefCell::new(1)]]; { let y = &x; let _g = (x[0][0]).borrow_mut(); go("vecvec", || { let _z = y.clone(); }); } }
    { let x: Option<Box<RefCell<i32>>> = Some(Box::new(RefCell::new(1))); { let y = &x; let _g = (x.as_ref().unwrap()).borrow_mut(); go("optbox", || { let _z = y.clone(); }); } }
    { let x: Cow<'static, RefCell<i32>> = Cow::Owned(RefCell::new(1)); { let y = &x; let _g = (x).borrow_mut(); go("cow", || { let _z = y.clone(); }); } }
    { let x: OnceLock<RefCell<i32>> = OnceLock::from(RefCell::new(1)); { let y = &x; let _g = (x.get().unwrap()).borrow_mut(); go("oncel", || { let _z = y.clone(); }); } }
    { let x: AssertUnwindSafe<RefCell<i32>> = AssertUnwindSafe(RefCell::new(1)); { let y = &x; let _g = (x.0).borrow_mut(); go("unwinds", || { let _z = y.clone(); }); } }
    { let x: Bound<RefCell<i32>> = Bound::Included(RefCell::new(1)); { let y = &x; let _g = ((match &x { Bound::Included(c) => c, _ => loop {} })).borrow_mut(); go("bound", || { let _z = y.clone(); }); } }
    { let x: ControlFlow<RefCell<i32>, i32> = ControlFlow::Break(RefCell::new(1)); { let y = &x; let _g = ((match &x { ControlFlow::Break(c) => c, _ => loop {} })).borrow_mut(); go("cf", || { let _z = y.clone(); }); } }
}
