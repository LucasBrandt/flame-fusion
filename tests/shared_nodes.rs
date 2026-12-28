use std::cell::{Cell, RefCell}; use std::rc::Rc; use std::collections::{HashMap, BTreeMap, VecDeque};
struct Node<'a> { v: Cell<i32>, next: Cell<Option<&'a Node<'a>>>, kids: RefCell<Vec<&'a Node<'a>>> }
#[derive(Clone, Copy)] struct Ctx<'a> { arena: &'a RefCell<Vec<i32>>, depth: usize }
impl<'a> Ctx<'a> { fn deeper(self) -> Ctx<'a> { Ctx { depth: self.depth + 1, ..self } } fn add(&self) { self.arena.borrow_mut().push(self.depth as i32); } }
struct It<'a> { c: &'a Cell<i32> } impl<'a> Copy for It<'a> {} impl<'a> Clone for It<'a> { fn clone(&self) -> Self { *self } }
#[derive(Clone)] struct Loud(i32); 
fn main() {
    let a = Node { v: Cell::new(1), next: Cell::new(None), kids: RefCell::new(vec![]) };
    let b = Node { v: Cell::new(2), next: Cell::new(Some(&a)), kids: RefCell::new(vec![&a, &a]) };
    b.next.get().unwrap().v.set(10); println!("{}", a.v.get());
    for k in b.kids.borrow().iter().copied() { k.v.set(k.v.get() + 1); } println!("{}", a.v.get());
    let ks = b.kids.borrow().clone(); ks[0].v.set(20); println!("{}", a.v.get());
    let ks = b.kids.borrow().to_vec(); ks[1].v.set(21); println!("{}", a.v.get());
    let ks: Vec<&Node> = b.kids.borrow().iter().cloned().collect(); ks[1].v.set(22); println!("{}", a.v.get());
    let mut w = vec![&a; 2]; w[1].v.set(23); w.resize(4, &b); w[3].v.set(24); w[2..].fill(&a); w[3].v.set(25); w.extend_from_slice(&ks); w[5].v.set(26); println!("{} {}", a.v.get(), b.v.get());
    let arr = [&a; 3]; let arr2 = arr; arr2[2].v.set(27); println!("{}", a.v.get());
    let t = (1, &a); let u = t; u.1.v.set(28); println!("{}", a.v.get());
    let r = RefCell::new(vec![]); let c = Ctx { arena: &r, depth: 0 }; let d = c; d.deeper().add(); c.deeper().deeper().add(); d.add(); println!("{:?}", r.borrow());
    let i = It { c: &a.v }; let j = i; j.c.set(29); i.clone().c.set(i.c.get() + 1); println!("{}", a.v.get());
    let rc = Rc::new(Loud(1)); let v = vec![&rc]; let v2 = v.clone(); println!("{} {}", Rc::strong_count(&rc), v2.len());
    let m: HashMap<i32, &Node> = [(1, &a)].into(); m.clone()[&1].v.set(31); println!("{}", a.v.get());
    let m: BTreeMap<i32, Vec<&Node>> = [(1, vec![&a])].into(); m.clone()[&1][0].v.set(32); println!("{}", a.v.get());
    let q: VecDeque<&Node> = VecDeque::from(vec![&a]); q.clone()[0].v.set(33); println!("{}", a.v.get());
    let o = b.next.clone(); o.get().unwrap().v.set(34); println!("{}", a.v.get());
    std::iter::repeat(&a).take(2).for_each(|n| n.v.set(n.v.get() + 1)); println!("{}", a.v.get());
    let o: Option<&&Node> = ks.first(); o.copied().unwrap().v.set(40); println!("{}", a.v.get());
    let x = &a; let y = x.clone_ref(); y.v.set(41); println!("{}", a.v.get());
}
impl<'a> Node<'a> { fn clone_ref(&self) -> &Self { self } }
