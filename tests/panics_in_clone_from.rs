// `clone_from` where each clone and each drop may panic: what is in its place by then, and what is dropped.
#![allow(warnings)]
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::*,
    panic::*,
    rc::Rc,
};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn tick() {
    N.with(|n| {
        n.set(n.get() - 1);
        if n.get() == 0 {
            print!("!! ");
            panic!("tick")
        }
    })
}
#[derive(Debug)]
struct D(i32);
impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0);
        if !std::thread::panicking() {
            tick()
        }
    }
}
impl Clone for D {
    fn clone(&self) -> D {
        tick();
        print!("c{} ", self.0);
        D(self.0 + 100)
    }
}
#[derive(Debug)]
enum E {
    A(i32),
    B,
}
impl Drop for E {
    fn drop(&mut self) {
        print!("~{:?} ", self);
        if !std::thread::panicking() {
            tick()
        }
    }
}
impl Clone for E {
    fn clone(&self) -> E {
        tick();
        print!("c ");
        match self {
            E::A(n) => E::A(n + 100),
            E::B => E::A(0),
        }
    }
}
trait Tr: std::fmt::Debug {
    fn dup(&self) -> Box<dyn Tr>;
}
impl Tr for D {
    fn dup(&self) -> Box<dyn Tr> {
        Box::new(self.clone())
    }
}
impl Clone for Box<dyn Tr> {
    fn clone(&self) -> Self {
        (**self).dup()
    }
}
fn all<T: Clone + std::fmt::Debug>(name: &str, f: impl Fn(i32, i32) -> T) {
    for (n, m) in [(3, 1), (1, 3), (2, 2)] {
        for k in 1..60 {
            print!("{name} {n} {m} {k}: ");
            N.with(|x| x.set(0));
            let mut a = f(1, n);
            let b = f(10, m);
            N.with(|x| x.set(k));
            let r = catch_unwind(AssertUnwindSafe(|| a.clone_from(&b))).is_ok();
            let left = N.with(|x| x.replace(0));
            print!("{r} {a:?} | ");
            drop(a);
            print!("| ");
            drop(b);
            println!();
            if left > 0 {
                break;
            }
        }
    }
}
fn main() {
    set_hook(Box::new(|_| {}));
    all("vec", |a, n| (a..a + n).map(D).collect::<Vec<_>>());
    all("enums", |a, n| (a..a + n).map(E::A).collect::<Vec<_>>());
    all("linked", |a, n| (a..a + n).map(D).collect::<LinkedList<_>>());
    all("deque", |a, n| (a..a + n).map(D).collect::<VecDeque<_>>());
    all("boxed", |a, n| (a..a + n).map(D).collect::<Box<[_]>>());
    all("option", |a, n| if n < 3 { Some(E::A(a)) } else { None });
    all("options", |a, n| (a..a + n).map(|x| Some(D(x))).collect::<Vec<_>>());
    all("dyn", |a, n| (a..a + n).map(|x| Box::new(D(x)) as Box<dyn Tr>).collect::<Vec<_>>());
    all("cells", |a, n| (a..a + n).map(|x| RefCell::new(E::A(x))).collect::<Vec<_>>());
    all("nested", |a, n| vec![(a..a + n).map(D).collect::<Vec<_>>(); 1]);
    all("result", |a, n| if n < 3 { Ok(E::A(a)) } else { Err(D(a)) });
    all("heap", |a, n| (a..a + n).collect::<BinaryHeap<_>>());
    all("map", |a, n| (a..a + n).map(|x| (x, D(x))).collect::<BTreeMap<_, _>>());
    all("one", |a, n| E::A(a));
    all("struct", |a, n| D(a));
    all("tuple", |a, n| (D(a), E::A(a)));
}
