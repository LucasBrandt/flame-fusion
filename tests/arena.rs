// Arenas, type-erased vtables, intrusive headers and a small slab allocator.
use std::alloc::{alloc, dealloc, Layout};
use std::cell::{Cell, UnsafeCell};
use std::fmt::Debug;
use std::mem::{align_of, size_of, MaybeUninit};
use std::ptr::{self, NonNull};

struct Bump { start: *mut u8, cap: usize, used: Cell<usize>, drops: UnsafeCell<Vec<(*mut u8, unsafe fn(*mut u8))>> }
unsafe fn drop_it<T>(p: *mut u8) { ptr::drop_in_place(p as *mut T) }
impl Bump {
    fn new(cap: usize) -> Bump { Bump { start: unsafe { alloc(Layout::from_size_align(cap, 16).unwrap()) }, cap, used: Cell::new(0), drops: UnsafeCell::new(Vec::new()) } }
    fn alloc<T>(&self, x: T) -> &mut T {
        let at = (self.used.get() + align_of::<T>() - 1) & !(align_of::<T>() - 1);
        assert!(at + size_of::<T>() <= self.cap, "arena full");
        self.used.set(at + size_of::<T>());
        unsafe {
            let p = self.start.add(at) as *mut T;
            p.write(x);
            if std::mem::needs_drop::<T>() { (*self.drops.get()).push((p as *mut u8, drop_it::<T>)); }
            &mut *p
        }
    }
}
impl Drop for Bump {
    fn drop(&mut self) {
        for (p, f) in self.drops.get_mut().drain(..).rev() { unsafe { f(p) } }
        unsafe { dealloc(self.start, Layout::from_size_align(self.cap, 16).unwrap()) }
    }
}
struct Loud(i32);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }

#[repr(C)]
struct VTable { name: fn(*const ()) -> String, grow: unsafe fn(*mut ()), drop: unsafe fn(*mut ()), size: usize }
struct AnyAnimal { data: *mut (), vtable: &'static VTable }
trait Animal { const NAME: &'static str; fn grow(&mut self); fn weight(&self) -> u32; }
struct Dog { w: u32, name: String }
struct Ant(u32);
impl Animal for Dog { const NAME: &'static str = "dog"; fn grow(&mut self) { self.w += 1; self.name.push('!'); } fn weight(&self) -> u32 { self.w + self.name.len() as u32 } }
impl Animal for Ant { const NAME: &'static str = "ant"; fn grow(&mut self) { self.0 *= 2; } fn weight(&self) -> u32 { self.0 } }
fn name_of<T: Animal>(p: *const ()) -> String { let x = unsafe { &*(p as *const T) }; format!("{}:{}", T::NAME, x.weight()) }
unsafe fn grow_of<T: Animal>(p: *mut ()) { (*(p as *mut T)).grow() }
unsafe fn drop_of<T>(p: *mut ()) { drop(Box::from_raw(p as *mut T)) }
struct HasVTable<T>(std::marker::PhantomData<T>);
impl<T: Animal> HasVTable<T> { const V: VTable = VTable { name: name_of::<T>, grow: grow_of::<T>, drop: drop_of::<T>, size: size_of::<T>() }; }
impl AnyAnimal { fn new<T: Animal + 'static>(x: T) -> Self { AnyAnimal { data: Box::into_raw(Box::new(x)) as *mut (), vtable: &HasVTable::<T>::V } } }
impl Drop for AnyAnimal { fn drop(&mut self) { println!("bye {}", (self.vtable.name)(self.data)); unsafe { (self.vtable.drop)(self.data) } } }

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct Header { kind: u16, len: u16 }
#[repr(C)]
#[derive(Debug)]
struct IntObj { head: Header, value: i64 }
#[repr(C)]
#[derive(Debug)]
struct PairObj { head: Header, a: u8, b: u8 }
unsafe fn describe(h: *const Header) -> String {
    match (*h).kind {
        1 => format!("int {}", (*(h as *const IntObj)).value),
        2 => { let p = &*(h as *const PairObj); format!("pair {} {}", p.a, p.b) }
        k => format!("? {k}"),
    }
}

struct Slab<T, const N: usize> { cells: [MaybeUninit<T>; N], free: Vec<usize> }
impl<T: Debug, const N: usize> Slab<T, N> {
    fn new() -> Self { Slab { cells: [const { MaybeUninit::uninit() }; N], free: (0..N).rev().collect() } }
    fn put(&mut self, x: T) -> Option<usize> { let i = self.free.pop()?; self.cells[i].write(x); Some(i) }
    fn take(&mut self, i: usize) -> T { self.free.push(i); unsafe { self.cells[i].assume_init_read() } }
    fn see(&self, i: usize) -> &T { unsafe { self.cells[i].assume_init_ref() } }
}
fn main() {
    let arena = Bump::new(256);
    let a = arena.alloc(1u8);
    let b = arena.alloc(7u64);
    let s = arena.alloc(String::from("hi"));
    *b += *a as u64;
    s.push_str(" there");
    let l = arena.alloc(Loud(1));
    l.0 += 10;
    let arr = arena.alloc([1i16, 2, 3]);
    arr[1] = 9;
    arena.alloc(Loud(2));
    println!("{} {} {} {} {:?} {}", a, b, s, l.0, arr, arena.used.get());
    drop(arena);

    let mut zoo = vec![AnyAnimal::new(Dog { w: 3, name: "Rex".into() }), AnyAnimal::new(Ant(4))];
    for z in &mut zoo { unsafe { (z.vtable.grow)(z.data) } }
    for z in &zoo { println!("{} {}", (z.vtable.name)(z.data), z.vtable.size); }
    zoo.remove(0);
    println!("--");
    drop(zoo);

    let int = Box::new(IntObj { head: Header { kind: 1, len: 8 }, value: -5 });
    let pair = PairObj { head: Header { kind: 2, len: 2 }, a: 3, b: 4 };
    let objs: [*const Header; 2] = [Box::into_raw(int) as *const Header, &pair as *const PairObj as *const Header];
    for o in objs { println!("{} {:?}", unsafe { describe(o) }, unsafe { *o }); }
    unsafe { println!("{:?}", Box::from_raw(objs[0] as *mut IntObj)); }

    let mut slab: Slab<String, 3> = Slab::new();
    let i = slab.put("one".to_string()).unwrap();
    let j = slab.put("two".to_string()).unwrap();
    println!("{} {}", slab.see(i), slab.see(j));
    println!("{}", slab.take(i));
    println!("{:?} {:?} {:?}", slab.put("x".into()), slab.put("y".into()), slab.put("z".into()));
    let p = NonNull::from(slab.see(j));
    println!("{}", unsafe { p.as_ref() });
    for k in 0..3 { slab.take(k); }
}
