// A `&dyn Tr` leads to where the number is, and AtomicU32::as_ptr into the atomic.
use std::any::Any;
use std::fmt::Debug;
trait Tr {
    fn go(&self) -> i32;
}
impl Tr for i32 {
    fn go(&self) -> i32 {
        *self
    }
}
impl Tr for E {
    fn go(&self) -> i32 {
        9
    }
}
impl Tr for S {
    fn go(&self) -> i32 {
        self.0
    }
}
#[derive(Debug, Clone, Copy)]
enum E {
    A,
    B(i32),
}
#[derive(Debug)]
struct S(i32);
fn thin(d: &dyn Tr) -> usize {
    d as *const dyn Tr as *const () as usize
}
fn thin2(d: &dyn Debug) -> usize {
    d as *const dyn Debug as *const u8 as usize
}
fn thin3(d: &dyn Any) -> usize {
    d as *const dyn Any as *const u8 as usize
}
fn main() {
    atomics::main();
    let (i, e, s, o) = (5, E::B(1), S(3), Some(4));
    let f = E::A;
    let a = |p: *const u8| p as usize;
    println!(
        "{} {} {}",
        thin(&i) == a(&raw const i as *const u8),
        thin(&e) == a(&raw const e as *const u8),
        thin(&s) == a(&raw const s as *const u8)
    );
    println!(
        "{} {} {} {}",
        thin2(&i) == a(&raw const i as *const u8),
        thin2(&e) == a(&raw const e as *const u8),
        thin2(&s) == a(&raw const s as *const u8),
        thin2(&o) == a(&raw const o as *const u8)
    );
    println!(
        "{} {} {}",
        thin3(&i) == a(&raw const i as *const u8),
        thin3(&e) == a(&raw const e as *const u8),
        thin3(&s) == a(&raw const s as *const u8)
    );
    println!("{} {}", thin(&f) == thin(&e), thin(&e) == thin2(&e));
    let l: Vec<&dyn Tr> = vec![&i, &e, &s, &f];
    println!("{:?}", l.iter().map(|x| x.go()).collect::<Vec<_>>());
    println!("{}", std::ptr::addr_eq(l[0], &i));
    println!(
        "{:?}",
        l.iter().position(|x| std::ptr::addr_eq(*x as *const dyn Tr, &e))
    );
    let b: Box<dyn Tr> = Box::new(7);
    println!("{}", thin(&*b) == thin(b.as_ref()));
    let r = &i;
    println!("{}", thin(r) == a(&raw const i as *const u8));
}
mod atomics {
    use std::sync::atomic::*;
    pub fn main() {
        let a = AtomicU32::new(5);
        unsafe {
            *a.as_ptr() += 1;
        }
        println!("{:?}", a);
        let p = a.as_ptr();
        unsafe {
            p.write(9);
            println!("{} {}", *p, a.load(Ordering::SeqCst));
        }
        a.store(3, Ordering::SeqCst);
        println!("{}", unsafe { *p });
        println!("{}", p as usize == &a as *const _ as usize);
        let b = AtomicBool::new(true);
        unsafe {
            *b.as_ptr() = false;
        }
        println!("{:?}", b);
        let mut n = 7u64;
        let c = unsafe { AtomicU64::from_ptr(&mut n) };
        c.fetch_add(1, Ordering::SeqCst);
        println!("{:?} {}", c, unsafe { *c.as_ptr() });
        println!("{n}");
        let mut x = 1;
        let d = AtomicPtr::new(&mut x);
        unsafe {
            let q = d.as_ptr();
            **q = 4;
        }
        println!("{}", x);
    }
}
