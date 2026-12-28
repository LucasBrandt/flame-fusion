// What `{:?}` shows of std's own types.
use std::borrow::Cow;
use std::cell::*;
use std::collections::*;
use std::marker::PhantomData;
use std::rc::{Rc, Weak};
use std::sync::{atomic::*, Arc, Mutex, OnceLock, RwLock};

#[derive(Debug, Default, Clone, PartialEq)]
struct Tagged<T> {
    tag: PhantomData<T>,
    n: u8,
}

mod units {
    #[derive(Debug, Default)]
    pub struct Meters;
}

impl<T> Tagged<T> {
    fn new() -> Self {
        Tagged { tag: PhantomData, n: 1 }
    }
}

fn main() {
    let a = Tagged::<Vec<i32>>::new();
    println!("{a:?} {:?} {}", Tagged::<String>::default(), a == a.clone());
    println!("{:?}", PhantomData::<(&str, &mut [u8], [i32; 3], HashMap<char, f32>, fn(u8) -> String)>);
    println!("{:?} {}", Tagged::<Option<units::Meters>>::new(), std::any::type_name::<Tagged<units::Meters>>());
    println!("{:?} {:?} {:#?}", Cell::new(1), RefCell::new("x"), Rc::new(Cell::new(2)));
    println!("{:?} {:?}", Arc::new(Mutex::new(1)), RwLock::new(Some(2)));
    println!("{:?} {:?} {:?}", AtomicI32::new(4), AtomicBool::new(true), Rc::downgrade(&Rc::new(1)));
    println!("{:?} {:?} {:?}", OnceCell::<i32>::new(), OnceLock::from(3), Weak::<i32>::new());
    println!("{:?} {:?}", Cow::Borrowed("x"), Cow::<str>::Owned("y".into()));
    println!("{:?} {:?} {:?}", Ordering::SeqCst, std::cmp::Reverse(3), std::ops::Bound::Included(4));
    println!("{:?} {:?}", std::ops::ControlFlow::<i32, ()>::Break(3), std::num::FpCategory::Normal);
    println!("{:?} {:?}", BinaryHeap::from([1]), LinkedList::from([1, 2]));
    println!("{:?} {:?} {:?}", RefCell::new(1).borrow(), Mutex::new(1).lock().unwrap(), Some(&mut 3));
    println!("{:?} {:?}", std::mem::ManuallyDrop::new(3), std::alloc::Layout::new::<u32>());
    let mut m = HashMap::from([(1, 2)]);
    print!("{:?} ", m.entry(1));
    println!("{:?}", m.entry(5));
    let mut x = 5;
    let r = &mut x;
    println!("{r:?} {:?} {:?}", Some(&r), (1, &mut 'c'));
}
