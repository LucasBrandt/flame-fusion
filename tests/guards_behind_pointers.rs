// Raw pointers to std's guards, guards and locks in each other, and what moves them about behind the compiler's back.
use std::cell::{Cell, Ref, RefCell, RefMut, UnsafeCell};
use std::collections::binary_heap::PeekMut;
use std::collections::BinaryHeap;
use std::mem::{self, ManuallyDrop, MaybeUninit};
use std::ptr;
use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

fn lk<T>(t: T) -> &'static T {
    Box::leak(Box::new(t))
}
struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn put<'a>(to: &mut RefMut<'a, String>, x: RefMut<'a, String>) {
    *to = x;
}

fn main() {
    // One lock in another's guard.
    let x: Cell<RwLockWriteGuard<'_, MutexGuard<'_, String>>> = Cell::new(lk(RwLock::new(lk(Mutex::new(String::from("ab"))).lock().unwrap())).write().unwrap());
    println!("a {}", x.into_inner().len());
    let c = lk(RefCell::new(lk(RefCell::new(5)).borrow_mut()));
    **c.borrow_mut() += 1;
    println!("b {}", c.borrow());
    let r = lk(RwLock::new(lk(RwLock::new(vec![1, 2])).read().unwrap()));
    println!("c {:?}", r.read().unwrap());
    let d = lk(RefCell::new(lk(RefCell::new(RefCell::new(7))).borrow()));
    d.borrow().replace(8);
    println!("d {:?} {}", d.borrow().borrow(), d.try_borrow_mut().is_ok());

    // Pointers to a guard, and to what it leads to.
    let cell = RefCell::new(10);
    let mut g: RefMut<i32> = cell.borrow_mut();
    let p: *mut RefMut<i32> = &mut g;
    unsafe {
        **p += 1;
        println!("e {} {}", *(*p), cell.try_borrow().is_err());
        ptr::drop_in_place(p);
        println!("f {}", cell.try_borrow().is_ok());
        ptr::write(p, cell.borrow_mut());
        println!("g {}", cell.try_borrow().is_ok());
    }
    let q: *mut i32 = &mut *g;
    unsafe { *q *= 2 };
    println!("h {}", g);
    drop(g);
    println!("i {:?}", cell);

    // Taken out of a Box as a pointer and put back.
    let m = Mutex::new(Loud("in a mutex"));
    let raw: *mut MutexGuard<Loud> = Box::into_raw(Box::new(m.lock().unwrap()));
    println!("j {} {}", m.try_lock().is_err(), unsafe { (**raw).0 });
    let back = unsafe { Box::from_raw(raw) };
    drop(back);
    println!("k {}", m.try_lock().is_ok());

    // Read out of a place, longer lived than it was, or never dropped.
    let g = ManuallyDrop::new(cell.borrow());
    let h: Ref<i32> = unsafe { ptr::read(&*g) };
    println!("l {} {}", h, cell.try_borrow_mut().is_err());
    drop(h);
    println!("m {}", cell.try_borrow_mut().is_ok());
    let s: MutexGuard<'static, Loud> = unsafe { mem::transmute::<MutexGuard<'_, Loud>, MutexGuard<'static, Loud>>(m.lock().unwrap()) };
    println!("n {}", s.0);
    drop(s);
    let mut u: MaybeUninit<RwLockReadGuard<'_, i32>> = MaybeUninit::uninit();
    let rw = RwLock::new(3);
    u.write(rw.read().unwrap());
    println!("o {}", unsafe { **u.as_ptr() });
    unsafe { u.assume_init_drop() };
    println!("p {}", rw.try_write().is_ok());
    let uc = UnsafeCell::new(rw.write().unwrap());
    unsafe { **uc.get() = 4 };
    println!("q {}", uc.into_inner());
    println!("r {:?}", rw.try_read().map(|g| *g).ok());

    // Another one in its place, and compared by address.
    let (a, b) = (RefCell::new(String::from("a")), RefCell::new(String::from("b")));
    {
        let (mut y, mut x) = (a.borrow_mut(), b.borrow_mut());
        x.push('1');
        y.push('2');
        println!("s {} {}", x, y);
        println!("t {} {}", ptr::eq(&x, &y), ptr::eq(&*x, &*x));
    }
    println!("u {:?} {:?}", a, b);
    let mut g = a.borrow_mut();
    put(&mut g, b.borrow_mut());
    g.push('3');
    println!("u {} {} {}", g, a.try_borrow().is_ok(), b.try_borrow().is_ok());
    unsafe { *(&mut g as *mut RefMut<String>) = a.borrow_mut() };
    println!("u {} {} {}", g, a.try_borrow().is_ok(), b.try_borrow().is_ok());
    let mut list = vec![cell.borrow(), cell.borrow()];
    list[1] = Ref::map(b.borrow(), |_| &5);
    list.swap(0, 1);
    println!("u {:?} {}", list, b.try_borrow_mut().is_err());
    unsafe { list.set_len(1) };
    drop(list);
    println!("u {} {}", b.try_borrow_mut().is_ok(), cell.try_borrow_mut().is_ok());
    let mut heap = BinaryHeap::from([1, 5, 3]);
    {
        let mut top: PeekMut<i32> = heap.peek_mut().unwrap();
        let p: *mut PeekMut<i32> = &mut top;
        unsafe { **p = 0 };
    }
    println!("v {:?} {}", heap.peek(), mem::size_of::<Ref<i32>>());
    let two = RefCell::new((1, String::from("z")));
    let (l, r) = Ref::map_split(two.borrow(), |t| (&t.0, &t.1));
    let (pl, pr): (*const Ref<i32>, *const Ref<String>) = (&l, &r);
    println!("w {} {}", unsafe { **pl }, unsafe { &**pr });
    println!("x {}", two.try_borrow_mut().is_err());
}
