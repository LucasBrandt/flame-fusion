// The same for closures that functions return, adapters and lists of closures.
use std::cell::RefCell; use std::sync::RwLock;
struct H<F: Fn() -> i32> { f: F }
fn mk<'a>(c: &'a RefCell<i32>) -> impl Fn() -> i32 + 'a { let g = c.borrow(); move || *g }
fn main() {
    let c = RefCell::new(1); let w = RwLock::new(3);
    let v = vec![c.borrow(), c.borrow()]; let mut it = v.into_iter(); println!("{}", it.next().unwrap()); println!("{}", c.try_borrow_mut().is_err()); drop(it); println!("{}", c.try_borrow_mut().is_ok());
    { let h = H { f: mk(&c) }; println!("{} {}", (h.f)(), c.try_borrow_mut().is_err()); } println!("{}", c.try_borrow_mut().is_ok());
    { let g = w.write().unwrap(); let s: i32 = (1..4).map(move |x| x * *g).sum(); println!("{s}"); } println!("{}", w.try_read().is_ok());
    { let g = w.read().unwrap(); let mut i = (1..4).map(move |x| x * *g); println!("{:?} {}", i.next(), w.try_write().is_err()); } println!("{}", w.try_write().is_ok());
    let o = Some(c.borrow_mut()); println!("{}", o.map(|g| *g + 1).unwrap()); println!("{}", c.try_borrow_mut().is_ok());
    let mut fs: Vec<Box<dyn Fn() -> i32 + '_>> = Vec::new(); for _ in 0..2 { let g = c.borrow(); fs.push(Box::new(move || *g)); } println!("{}", fs.iter().map(|f| f()).sum::<i32>()); fs.pop(); println!("{}", c.try_borrow_mut().is_err()); fs.clear(); println!("{}", c.try_borrow_mut().is_ok());
}
