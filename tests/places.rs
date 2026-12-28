// Which place is this? Addresses of locals, fields, elements and what Rust promises about them.
use std::alloc::{alloc, dealloc, Layout};
use std::cell::{Cell, RefCell, UnsafeCell};
use std::collections::HashMap;
use std::mem::{offset_of, size_of};
use std::ptr::{self, addr_of, addr_of_mut};
use std::rc::Rc;

static mut HEAP: [u8; 64] = [0; 64];
static mut NEXT: usize = 0;
static TABLE: [i32; 3] = [1, 2, 3];
static ANSWER: i32 = 42;
unsafe fn static_alloc<T>(x: T) -> &'static mut T {
    let at = (NEXT + std::mem::align_of::<T>() - 1) / std::mem::align_of::<T>() * std::mem::align_of::<T>();
    NEXT = at + size_of::<T>();
    let p = (addr_of_mut!(HEAP) as *mut u8).add(at) as *mut T;
    p.write(x);
    &mut *p
}
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
struct Point { x: i32, y: i32 }
#[repr(C)]
#[derive(Debug)]
struct Shape { id: u8, at: Point, tail: [u16; 3], next: Option<Box<Shape>> }
#[repr(C)]
struct Node { id: u32, name: String, link: *mut Node }
macro_rules! container_of { ($p:expr, $t:ty, $f:ident) => { ($p as *const u8).sub(offset_of!($t, $f)) as *const $t } }

fn same<T>(a: &T, b: &T) -> bool { ptr::eq(a, b) }
fn address_of<T>(x: &T) -> usize { x as *const T as usize }
fn swap_all(a: &mut [i32], b: *mut i32) { for x in a.iter_mut() { unsafe { ptr::swap(x, b) } } }
struct Tracker<'a> { seen: Vec<*const i32>, last: Option<&'a i32> }
impl<'a> Tracker<'a> {
    fn see(&mut self, x: &'a i32) -> bool { let new = !self.seen.contains(&(x as *const i32)); self.seen.push(x); self.last = Some(x); new }
}
fn main() {
    let five = 5;
    let other_five = 5;
    let five_ref = &five;
    let same_five_ref = &five;
    let other_five_ref = &other_five;
    assert!(five_ref == same_five_ref && five_ref == other_five_ref);
    println!("{} {}", ptr::eq(five_ref, same_five_ref), ptr::eq(five_ref, other_five_ref));
    println!("{} {}", same(&five, five_ref), same(&five, &other_five));
    println!("{} {}", address_of(&five) == address_of(five_ref), address_of(&five) == address_of(&other_five));
    println!("{}", format!("{:p}", five_ref) == format!("{:p}", &five as *const i32));
    println!("{}", format!("{:p}", five_ref) == format!("{:p}", other_five_ref));
    {
        let five = five;
        println!("{} {}", ptr::eq(&five, five_ref), five);
    }
    let v = vec![7, 7, 7];
    let mut t = Tracker { seen: vec![], last: None };
    println!("{} {} {} {:?}", t.see(&v[0]), t.see(&v[1]), t.see(&v[0]), t.last);
    println!("{:?}", v.iter().map(|x| (address_of(x) - address_of(&v[0])) / size_of::<i32>()).collect::<Vec<_>>());
    println!("{} {}", v.iter().position(|x| ptr::eq(x, &v[2])).unwrap(), v.first().map(|x| ptr::eq(x, v.as_ptr())).unwrap());

    let mut s = Shape { id: 1, at: Point { x: 2, y: 3 }, tail: [4, 5, 6], next: None };
    let base = addr_of!(s) as usize;
    println!("{} {} {}", addr_of!(s.at.y) as usize - base, addr_of!(s.tail[2]) as usize - base, addr_of!(s.next) as usize - base);
    let at = &s.at;
    println!("{} {}", address_of(at) - base, ptr::eq(at, addr_of!(s.at)));
    let y = addr_of_mut!(s.at.y);
    unsafe {
        *y += 10;
        *y.sub(1) = 20;
        let whole = container_of!(y, Shape, at) as *const u8;
        println!("{:?} {}", s.at, whole as usize - base);
        let p = addr_of!(s.at);
        println!("{:?} {}", *(p as *const [i32; 2]), (*p).x);
    }
    let mut a = [1, 2, 3];
    let mut b = 100;
    swap_all(&mut a, &mut b);
    println!("{:?} {}", a, b);
    let (l, r) = a.split_at_mut(1);
    println!("{}", unsafe { r.as_ptr().offset_from(l.as_ptr()) });
    let mut grid = [[0u8; 4]; 3];
    let flat = grid.as_mut_ptr() as *mut u8;
    for i in 0..12 { unsafe { *flat.add(i) = i as u8 * 2 } }
    println!("{:?} {}", grid, address_of(&grid[2][1]) - address_of(&grid));

    println!("{} {}", ptr::eq(&TABLE[1], &TABLE[1]), ptr::eq(&ANSWER, &ANSWER));
    unsafe {
        let p = static_alloc(Point { x: 1, y: 2 });
        let q = static_alloc(7u8);
        let r = static_alloc(1u64 << 40);
        p.x += 5; *q += 1; *r += 1;
        println!("{:?} {} {} {}", p, q, r, NEXT);
        let raw = alloc(Layout::new::<Node>()) as *mut Node;
        (*raw).id = 9;
        addr_of_mut!((*raw).name).write(String::from("node"));
        (*raw).link = raw;
        (*raw).name.push('!');
        println!("{} {} {}", (*raw).id, (*(*raw).link).name, (*raw).link == raw);
        ptr::drop_in_place(raw);
        dealloc(raw as *mut u8, Layout::new::<Node>());
    }
    let c = Cell::new(3);
    let p = c.as_ptr();
    unsafe { *p += 1 };
    let u = UnsafeCell::new(vec![1]);
    unsafe { (*u.get()).push(2); }
    let rc = Rc::new(RefCell::new(0));
    let rc2 = Rc::clone(&rc);
    *rc.borrow_mut() += 1;
    println!("{} {:?} {} {}", c.get(), u.into_inner(), Rc::as_ptr(&rc) == Rc::as_ptr(&rc2), Rc::ptr_eq(&rc, &Rc::new(RefCell::new(1))));
    let raw = Rc::into_raw(rc2);
    println!("{} {}", unsafe { *(*raw).borrow() }, Rc::strong_count(&rc));
    let back = unsafe { Rc::from_raw(raw) };
    println!("{} {}", Rc::ptr_eq(&back, &rc), Rc::strong_count(&back));
    let mut names: HashMap<*const i32, &str> = HashMap::new();
    names.insert(&five, "five");
    names.insert(&other_five, "other");
    println!("{:?} {:?} {}", names.get(&(five_ref as *const i32)), names[&(other_five_ref as *const i32)], names.len());
    let bx = Box::new(Point { x: 1, y: 1 });
    let addr = &*bx as *const Point;
    let moved = bx;
    println!("{} {}", ptr::eq(addr, &*moved), unsafe { (*addr).x });
    let n = ptr::null::<i32>();
    println!("{:?} {} {:p} {:?}", n, n.is_null(), n, unsafe { n.as_ref() });
    let hidden: Option<ptr::NonNull<i32>> = ptr::NonNull::new(ptr::null_mut());
    println!("{:?} {}", hidden, size_of::<Option<ptr::NonNull<i32>>>());
}
