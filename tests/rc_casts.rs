use std::rc::Rc; use std::cell::RefCell;
type H = Rc<dyn Fn(i32)>;
struct Sub<'a> { bus: &'a RefCell<Vec<(u32, H)>>, id: u32 }
impl Drop for Sub<'_> { fn drop(&mut self) { self.bus.borrow_mut().retain(|(i, _)| *i != self.id); } }
fn main() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let bus = RefCell::new(Vec::new());
    { let s = seen.clone(); bus.borrow_mut().push((1, Rc::new(move |x| s.borrow_mut().push(x)) as H)); }
    println!("{}", Rc::strong_count(&seen));
    { let seen = Rc::clone(&seen); bus.borrow_mut().push((2, Rc::new(move |x| seen.borrow_mut().push(x)) as H));
      let _s = Sub { bus: &bus, id: 2 }; 
      println!("{}", Rc::strong_count(&seen0(&bus)));}
    println!("{}", Rc::strong_count(&seen));
    let hs: Vec<H> = bus.borrow().iter().map(|(_, h)| Rc::clone(h)).collect();
    for h in &hs { h(3); }
    drop(hs);
    println!("{} {:?}", Rc::strong_count(&seen), seen);
    bus.borrow_mut().clear();
    println!("{}", Rc::strong_count(&seen));
}
fn seen0(b: &RefCell<Vec<(u32, H)>>) -> H { b.borrow()[0].1.clone() }
