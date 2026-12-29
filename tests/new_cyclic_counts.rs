use std::cell::RefCell;
use std::rc::{Rc, Weak};
struct G {
    me: Weak<G>,
    n: i32,
}
fn main() {
    let w;
    {
        let g = Rc::new_cyclic(|m| G { me: m.clone(), n: 3 });
        println!("{}", g.me.upgrade().map(|x| x.n).unwrap_or(0));
        w = g.me.clone();
        println!("{}", w.upgrade().is_some());
    }
    println!("{}", w.upgrade().is_none());
}
