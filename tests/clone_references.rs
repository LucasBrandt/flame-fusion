use std::cell::{Cell, RefCell};
#[derive(Clone)] struct A<'a>(&'a Cell<i32>, u8);
#[derive(Clone)] struct B<'a> { r: Option<&'a RefCell<Vec<i32>>>, v: Vec<&'a Cell<i32>>, own: Cell<i32> }
#[derive(Clone)] enum E<'a> { X(&'a Cell<i32>), Y { c: (u8, &'a Cell<i32>) } }
#[derive(Clone, Copy)] struct C<'a>(&'a Cell<i32>);
#[derive(Clone)] struct G<T>(T);
fn main() {
    let c = Cell::new(1); let r = RefCell::new(vec![1]);
    let a = A(&c, 1); let a2 = a.clone(); a2.0.set(5); println!("{} {}", c.get(), a2.1);
    let b = B { r: Some(&r), v: vec![&c], own: Cell::new(3) }; let b2 = b.clone();
    b2.r.unwrap().borrow_mut().push(2); b2.v[0].set(6); b2.own.set(4); println!("{:?} {} {}", r.borrow(), c.get(), b.own.get());
    let e = E::X(&c); if let E::X(x) = e.clone() { x.set(7) } println!("{}", c.get());
    let e = E::Y { c: (1, &c) }; if let E::Y { c: (_, x) } = e.clone() { x.set(8) } println!("{}", c.get());
    let d = C(&c); let d2 = d; let d3 = d.clone(); d2.0.set(9); println!("{}", c.get()); d3.0.set(10); println!("{}", c.get());
    let g = G(&c); g.clone().0.set(11); println!("{}", c.get());
    let l = vec![&c, &c]; l.clone()[1].set(12); println!("{}", c.get());
    let o = Some((1, &c)); o.clone().unwrap().1.set(13); println!("{}", c.get());
    println!("{}", std::ptr::eq(a.0, a2.0));
}
