// `Rc<Arc<T>>`: two counts, and what asks for an Arc looks through the Rc.
#![allow(clippy::all)]
use std::rc::{self, Rc};
use std::sync::{Arc, Weak};
fn f<T: std::fmt::Debug + ?Sized>(a: &Arc<T>) -> usize {
    print!("{a:?} ");
    Arc::strong_count(a)
}
fn g<T: std::fmt::Debug>(a: &Rc<T>) -> usize {
    print!("{a:?} ");
    Rc::strong_count(a)
}
struct H<T> {
    a: Arc<T>,
}
fn made() {
    let r: Rc<Arc<i32>> = Arc::new(1).into();
    println!("{} {}", Rc::strong_count(&r), Arc::strong_count(&r));
    let q = r.clone();
    println!("{} {}", Rc::strong_count(&r), Arc::strong_count(&r));
    let z: Arc<i32> = (*q).clone();
    println!("{} {} {}", Rc::strong_count(&r), Arc::strong_count(&r), z);
    let r: Rc<Rc<i32>> = Rc::new(1).into();
    let q = r.clone();
    println!("{} {}", Rc::strong_count(&r), Rc::strong_count(&*r));
    drop(q);
    let r: Arc<Arc<i32>> = Arc::from(Arc::new(1));
    let q = r.clone();
    println!("{} {}", Arc::strong_count(&r), Arc::strong_count(&*r));
    drop(q);
    let r: Rc<i32> = Rc::from(Rc::new(1));
    let q = r.clone();
    println!("{}", Rc::strong_count(&r));
    drop(q);
    let r: Rc<i32> = Rc::new(1).into();
    println!("{}", Rc::strong_count(&r));
    let mut o: Option<Option<i32>> = Some(1).into();
    println!("{o:?}");
    let o2: Option<Option<i32>> = Some(Some(1)).into();
    println!("{o2:?}");
    let o3: Option<Rc<i32>> = Rc::new(4).into();
    println!("{o3:?}");
    let b: Rc<Box<i32>> = Box::new(4).into();
    println!("{b:?}");
}
fn conv<T, U: From<T>>(t: T) -> U {
    U::from(t)
}
fn more() {
    use std::cell::*;
    use std::task::Poll;
    let a: RefCell<RefCell<i32>> = RefCell::new(1).into();
    println!("{a:?}");
    let c: Cell<Option<i32>> = Some(1).into();
    println!("{c:?}");
    let p: Poll<Poll<i32>> = Poll::Ready(2).into();
    println!("{p:?}");
    let r: Rc<Arc<str>> = Arc::<str>::from("x").into();
    println!("{} {}", r, Arc::strong_count(&r));
    let r: Rc<Rc<i32>> = conv(Rc::new(3));
    println!("{} {}", Rc::strong_count(&r.clone()), Rc::strong_count(&*r));
    println!("{:?}", conv::<Option<i32>, Option<Option<i32>>>(None));
    println!("{:?}", Some(Some(3)).map(Option::<Option<i32>>::from));
    let v: Vec<Rc<Rc<i32>>> = vec![Rc::new(1)].into_iter().map(Rc::from).collect();
    println!("{} {}", Rc::strong_count(&v[0].clone()), Rc::strong_count(&*v[0]));
    let o: OnceCell<OnceCell<i32>> = OnceCell::from(OnceCell::from(1));
    println!("{o:?}");
    let z: Vec<Rc<Arc<i32>>> = vec![Arc::new(2)].into_iter().map(Into::into).collect();
    println!("{}", Arc::strong_count(&*z[0].clone()));
    let y: Option<&i32> = (&Some(4)).into();
    println!("{y:?}");
    let r: Rc<Vec<i32>> = vec![1].into();
    println!("{r:?}");
    let r: Arc<[i32]> = vec![1].into();
    println!("{r:?}");
    let r: Option<Rc<Rc<i32>>> = Some(Rc::new(1).into());
    println!("{r:?} {}", Rc::strong_count(&*r.clone().unwrap()));
}
fn main() {
    let r: Rc<Arc<i32>> = Rc::new(Arc::new(1));
    let q = r.clone();
    let a: &Arc<i32> = &r;
    println!("{}", Arc::strong_count(a));
    println!("{}", Arc::strong_count(&*r));
    println!("{}", Arc::strong_count(&r));
    let b = Arc::clone(&r);
    println!("{} {}", Rc::strong_count(&r), Arc::strong_count(&b));
    let w = Arc::downgrade(&r);
    println!("{} {}", Rc::weak_count(&r), Arc::weak_count(&b));
    println!("{}", Arc::ptr_eq(&r, &b));
    println!("{} {}", f(&r), g(&r));
    let h = H { a: Arc::clone(&r) };
    println!("{} {}", h.a, f(&r));
    let x: Arc<Rc<String>> = Arc::new(Rc::new("a".into()));
    println!("{} {} {}", g(&x), f(&x), Rc::strong_count(&Rc::clone(&x)));
    let z: Rc<Rc<i32>> = Rc::new(Rc::new(2));
    let y = z.clone();
    println!("{} {} {}", Rc::strong_count(&z), g(&z), g::<i32>(&z));
    let c: Rc<i32> = Rc::clone(&z);
    println!("{c} {}", Rc::strong_count(&*z));
    let v: Vec<Rc<Arc<i32>>> = vec![r.clone()];
    println!("{}", Arc::strong_count(&v[0]));
    let o: Option<Weak<i32>> = v.first().map(|x| Arc::downgrade(x));
    println!("{:?}", o.map(|w| w.upgrade()));
    let m: Rc<Arc<str>> = Rc::new(Arc::from("s"));
    println!("{} {}", f(&m), Arc::clone(&m));
    drop((q, y, w));
    made();
    more();
}
