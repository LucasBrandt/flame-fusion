// Types, traits, parameters and modules of the program's that go by the names of std's guards.
use std::any::{type_name, Any, TypeId};
use std::cell::RefCell;
use std::fmt::Debug;
use std::ops::{Deref, DerefMut};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ref {
    Kernel,
    User(u8),
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefMut;
#[derive(Debug, Clone, PartialEq)]
pub struct MutexGuard(pub i32);
#[derive(Debug)]
pub struct RwLockReadGuard<T> {
    pub v: T,
}
#[derive(Debug)]
pub struct RwLockWriteGuard<'a, 'b, T>(pub &'a T, pub &'b T);
pub struct PeekMut<const N: usize>;
pub struct Guard {
    v: Vec<i32>,
}
pub struct Drain;
pub struct Chars;
pub struct Iter<T>(T);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("drop Guard {:?}", self.v);
    }
}
impl<T> Drop for Iter<T> {
    fn drop(&mut self) {
        println!("drop {}", type_name::<Self>());
    }
}
impl Deref for Guard {
    type Target = Vec<i32>;
    fn deref(&self) -> &Vec<i32> {
        println!("deref");
        &self.v
    }
}
impl DerefMut for Guard {
    fn deref_mut(&mut self) -> &mut Vec<i32> {
        println!("deref_mut");
        &mut self.v
    }
}

mod inner {
    pub trait Ref {
        fn borrow(&self) -> String;
    }
    impl Ref for i32 {
        fn borrow(&self) -> String {
            format!("{}!", self)
        }
    }
    impl Ref for std::cell::Ref<'_, i32> {
        fn borrow(&self) -> String {
            format!("guard of {}", **self)
        }
    }
    impl Ref for super::Ref {
        fn borrow(&self) -> String {
            format!("own {:?}", self)
        }
    }
    pub mod deep {
        #[derive(Debug)]
        pub struct MutexGuard<'a>(pub &'a str);
        pub type RefMut = Option<super::super::RefMut>;
    }
}

fn name<T: ?Sized>(_: &T) -> &'static str {
    type_name::<T>()
}
fn param<Ref: Debug, MutexGuard: Debug + Clone>(r: Ref, m: &MutexGuard) -> String {
    format!("{:?} {:?} {}", r, m.clone(), type_name::<(Ref, MutexGuard)>())
}
fn same<A: Any, B: Any>() -> bool {
    TypeId::of::<A>() == TypeId::of::<B>()
}

fn main() {
    println!("{:?} {}", Ref::Kernel, type_name::<Ref>());
    println!("{} {} {}", type_name::<RefMut>(), type_name::<MutexGuard>(), type_name::<RwLockReadGuard<u8>>());
    println!("{} {}", type_name::<RwLockWriteGuard<i32>>(), type_name::<PeekMut<3>>());
    println!("{} {} {}", type_name::<Drain>(), type_name::<Iter<Chars>>(), type_name::<Guard>());
    println!("{}", type_name::<Option<Vec<Ref>>>());
    println!("{} {}", type_name::<dyn inner::Ref>(), type_name::<inner::deep::MutexGuard>());
    println!("{}", type_name::<inner::deep::RefMut>());
    let c = RefCell::new(1);
    println!("{} {}", name(&c.borrow()), name(&Ref::User(1)));
    println!("{}", name(&std::sync::Mutex::new(0u8).lock().unwrap()));
    println!("{}", name(&(MutexGuard(1), std::sync::RwLock::new(Ref::Kernel).read().unwrap())));
    println!("{} {}", inner::Ref::borrow(&c.borrow()), inner::Ref::borrow(&*c.borrow()));
    println!("{}", inner::Ref::borrow(&Ref::User(3)));
    println!("{}", param(Ref::User(2), &MutexGuard(5)));
    println!("{}", param(c.borrow(), &RefMut));
    println!("{} {}", same::<Ref, std::cell::Ref<'static, i32>>(), same::<MutexGuard, inner::deep::MutexGuard<'static>>());

    let mut g = Guard { v: vec![1, 2] };
    g.push(3);
    println!("{} {:?}", g.len(), g.iter().max());
    let all: Vec<Box<dyn Deref<Target = Vec<i32>>>> = vec![];
    println!("{}", all.len());
    let i = Iter(4);
    let mut r = Ref::Kernel;
    let q = r;
    if let Ref::Kernel = r {
        r = Ref::User(9);
    }
    println!("{:?} {:?} {}", q, r, i.0);
    let cell = RefCell::new(MutexGuard(7));
    {
        let mut b: std::cell::RefMut<MutexGuard> = cell.borrow_mut();
        b.0 += 1;
    }
    println!("{:?} {:?}", cell.borrow(), RwLockReadGuard { v: cell.borrow().clone() });
    println!("{:?}", RwLockWriteGuard(&1, &2));
    {
        #[derive(Debug, PartialEq)]
        struct Ref(i32);
        println!("{:?} {}", Ref(1), type_name::<Ref>());
        let c = RefCell::new(Ref(2));
        println!("{:?} {}", c.borrow(), name(&c.borrow()));
    }
    println!("{:?}", inner::deep::MutexGuard("x"));
}
