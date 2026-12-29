use std::{future::Future, pin::Pin, task::{Context, Poll, Waker}, cell::{Cell, RefCell}, rc::Rc};
async fn set(c: Rc<Cell<bool>>) { c.set(true); }
async fn push(l: Rc<RefCell<Vec<i32>>>) { set(Rc::new(Cell::new(false))).await; l.borrow_mut().push(1) }
async fn early(n: i32, c: Rc<Cell<bool>>) { if n > 1 { return; } c.set(false) }
fn main() { let c = Rc::new(Cell::new(false)); let l = Rc::new(RefCell::new(vec![])); let mut cx = Context::from_waker(Waker::noop());
  let (c2, l2) = (c.clone(), l.clone());
  let ts: Vec<Pin<Box<dyn Future<Output = ()>>>> = vec![Box::pin(set(c.clone())), Box::pin(push(l.clone())), Box::pin(early(1, c.clone())), Box::pin(early(2, c.clone())), Box::pin(async move { c2.set(true) }), Box::pin(async move { for i in 0..2 { l2.borrow_mut().push(i); } }), Box::pin(async { let _x = 5; })];
  for mut t in ts { let r = t.as_mut().poll(&mut cx); println!("{r:?}"); match r { Poll::Pending => println!("pending"), Poll::Ready(()) => println!("ready {:?} {:?}", c, l) } }
  let mut f = Box::pin(async { 5 }); println!("{:?}", f.as_mut().poll(&mut cx)); }
