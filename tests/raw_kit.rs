// More of what people write with raw pointers.
use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::any::{Any, TypeId};
use std::cell::{Cell, UnsafeCell};
use std::marker::{PhantomData, PhantomPinned};
use std::mem::{self, ManuallyDrop, MaybeUninit};
use std::ops::{Deref, DerefMut, Index};
use std::pin::Pin;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering::*};

struct Loud(u32);
static LIVE: AtomicUsize = AtomicUsize::new(0);
impl Loud { fn new(x: u32) -> Loud { LIVE.fetch_add(1, SeqCst); Loud(x) } }
impl Drop for Loud { fn drop(&mut self) { LIVE.fetch_sub(1, SeqCst); print!("~{} ", self.0); } }

// ---- a small vector: inline until it spills ----
union Store<T, const N: usize> { inline: ManuallyDrop<[MaybeUninit<T>; N]>, heap: (*mut T, usize) }
struct SmallVec<T, const N: usize> { cap: usize, data: Store<T, N> }
impl<T, const N: usize> SmallVec<T, N> {
    fn new() -> Self { SmallVec { cap: 0, data: Store { inline: ManuallyDrop::new(unsafe { MaybeUninit::uninit().assume_init() }) } } }
    fn spilled(&self) -> bool { self.cap > N }
    fn parts(&self) -> (*const T, usize) { unsafe { if self.spilled() { (self.data.heap.0, self.data.heap.1) } else { (self.data.inline.as_ptr() as *const T, self.cap) } } }
    fn push(&mut self, x: T) {
        unsafe {
            let (p, len) = self.parts();
            if !self.spilled() {
                if len < N { ((*self.data.inline).as_mut_ptr() as *mut T).add(len).write(x); self.cap += 1; return; }
                let new = alloc(Layout::array::<T>(N * 2 + 2).unwrap()) as *mut T;
                ptr::copy_nonoverlapping(p, new, len);
                self.data.heap = (new, len);
                self.cap = N * 2 + 2;
            }
            let (p, len) = self.data.heap;
            assert!(len < self.cap, "full");
            p.add(len).write(x);
            self.data.heap.1 = len + 1;
        }
    }
}
impl<T, const N: usize> Deref for SmallVec<T, N> { type Target = [T]; fn deref(&self) -> &[T] { let (p, n) = self.parts(); unsafe { std::slice::from_raw_parts(p, n) } } }
impl<T, const N: usize> Drop for SmallVec<T, N> {
    fn drop(&mut self) {
        unsafe {
            let (p, n) = self.parts();
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(p as *mut T, n));
            if self.spilled() { dealloc(p as *mut u8, Layout::array::<T>(self.cap).unwrap()); }
        }
    }
}
// ---- Rc with weak counts ----
struct Inner<T> { strong: Cell<usize>, weak: Cell<usize>, value: ManuallyDrop<T> }
struct MyRc<T> { p: NonNull<Inner<T>>, _own: PhantomData<Inner<T>> }
struct MyWeak<T> { p: NonNull<Inner<T>> }
impl<T> MyRc<T> {
    fn new(value: T) -> Self { MyRc { p: unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(Inner { strong: Cell::new(1), weak: Cell::new(1), value: ManuallyDrop::new(value) }))) }, _own: PhantomData } }
    fn inner(&self) -> &Inner<T> { unsafe { self.p.as_ref() } }
    fn downgrade(&self) -> MyWeak<T> { self.inner().weak.set(self.inner().weak.get() + 1); MyWeak { p: self.p } }
    fn ptr_eq(a: &Self, b: &Self) -> bool { a.p == b.p }
}
impl<T> Clone for MyRc<T> { fn clone(&self) -> Self { self.inner().strong.set(self.inner().strong.get() + 1); MyRc { p: self.p, _own: PhantomData } } }
impl<T> Deref for MyRc<T> { type Target = T; fn deref(&self) -> &T { &self.inner().value } }
impl<T> Drop for MyRc<T> {
    fn drop(&mut self) {
        let i = self.inner();
        i.strong.set(i.strong.get() - 1);
        if i.strong.get() == 0 { unsafe { ManuallyDrop::drop(&mut (*self.p.as_ptr()).value); } drop(MyWeak { p: self.p }); }
    }
}
impl<T> MyWeak<T> { fn upgrade(&self) -> Option<MyRc<T>> { let i = unsafe { self.p.as_ref() }; if i.strong.get() == 0 { None } else { i.strong.set(i.strong.get() + 1); Some(MyRc { p: self.p, _own: PhantomData }) } } }
impl<T> Drop for MyWeak<T> { fn drop(&mut self) { unsafe { let i = self.p.as_ref(); i.weak.set(i.weak.get() - 1); if i.weak.get() == 0 { dealloc(self.p.as_ptr() as *mut u8, Layout::new::<Inner<T>>()); print!("[freed] "); } } } }
// ---- a RefCell ----
struct Guarded<T> { busy: Cell<bool>, value: UnsafeCell<T> }
struct Hold<'a, T> { of: &'a Guarded<T> }
impl<T> Guarded<T> { fn new(x: T) -> Self { Guarded { busy: Cell::new(false), value: UnsafeCell::new(x) } } fn hold(&self) -> Option<Hold<'_, T>> { if self.busy.replace(true) { None } else { Some(Hold { of: self }) } } }
impl<T> Deref for Hold<'_, T> { type Target = T; fn deref(&self) -> &T { unsafe { &*self.of.value.get() } } }
impl<T> DerefMut for Hold<'_, T> { fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.of.value.get() } } }
impl<T> Drop for Hold<'_, T> { fn drop(&mut self) { self.of.busy.set(false) } }
// ---- a pool whose free cells are a list ----
union Cell2 { next: Option<NonNull<Cell2>>, value: ManuallyDrop<String> }
struct Pool { cells: Box<[Cell2]>, free: Option<NonNull<Cell2>> }
impl Pool {
    fn new(n: usize) -> Pool {
        let mut cells: Box<[Cell2]> = (0..n).map(|_| Cell2 { next: None }).collect();
        let mut free = None;
        for c in cells.iter_mut().rev() { c.next = free; free = Some(NonNull::from(c)); }
        Pool { cells, free }
    }
    fn get(&mut self, s: &str) -> Option<NonNull<String>> {
        let c = self.free?;
        unsafe { self.free = (*c.as_ptr()).next; (*c.as_ptr()).value = ManuallyDrop::new(s.to_string()); }
        Some(c.cast())
    }
    fn put(&mut self, p: NonNull<String>) { unsafe { ptr::drop_in_place(p.as_ptr()); let c: NonNull<Cell2> = p.cast(); (*c.as_ptr()).next = self.free; self.free = Some(c); } }
    fn slot(&self, p: NonNull<String>) -> usize { (p.as_ptr() as usize - self.cells.as_ptr() as usize) / mem::size_of::<Cell2>() }
}
// ---- header and payload in one allocation ----
#[repr(C)]
struct Head { len: usize, tag: u8 }
struct Text { p: NonNull<Head> }
impl Text {
    fn layout(n: usize) -> (Layout, usize) { let (l, at) = Layout::new::<Head>().extend(Layout::array::<u8>(n).unwrap()).unwrap(); (l.pad_to_align(), at) }
    fn new(s: &str) -> Text { unsafe { let (l, at) = Text::layout(s.len()); let p = alloc(l); if p.is_null() { handle_alloc_error(l) } (p as *mut Head).write(Head { len: s.len(), tag: 7 }); ptr::copy_nonoverlapping(s.as_ptr(), p.add(at), s.len()); Text { p: NonNull::new_unchecked(p as *mut Head) } } }
    fn as_str(&self) -> &str { unsafe { let n = self.p.as_ref().len; let (_, at) = Text::layout(n); std::str::from_utf8_unchecked(std::slice::from_raw_parts((self.p.as_ptr() as *const u8).add(at), n)) } }
}
impl Drop for Text { fn drop(&mut self) { unsafe { let (l, _) = Text::layout(self.p.as_ref().len); dealloc(self.p.as_ptr() as *mut u8, l) } } }
// ---- pinned and self-referential ----
struct Selfish { text: String, me: *const String, _pin: PhantomPinned }
impl Selfish {
    fn new(s: &str) -> Pin<Box<Selfish>> { let mut b = Box::pin(Selfish { text: s.to_string(), me: ptr::null(), _pin: PhantomPinned }); let me: *const String = &b.text; unsafe { b.as_mut().get_unchecked_mut().me = me; } b }
    fn text(self: Pin<&Self>) -> &str { unsafe { &*self.me } }
}
// ---- a lock-free stack ----
struct Stack<T> { head: AtomicPtr<Link<T>> }
struct Link<T> { value: T, next: *mut Link<T> }
impl<T> Stack<T> {
    fn push(&self, value: T) { let n = Box::into_raw(Box::new(Link { value, next: ptr::null_mut() })); loop { let old = self.head.load(Acquire); unsafe { (*n).next = old; } if self.head.compare_exchange(old, n, AcqRel, Acquire).is_ok() { break; } } }
    fn pop(&self) -> Option<T> { loop { let old = self.head.load(Acquire); if old.is_null() { return None; } let next = unsafe { (*old).next }; if self.head.compare_exchange_weak(old, next, AcqRel, Acquire).is_ok() { return Some(unsafe { Box::from_raw(old) }.value); } } }
}
// ---- pointers with a bit to spare ----
#[repr(align(8))] struct Aligned(u32);
fn tag(p: *mut Aligned, bit: usize) -> *mut Aligned { p.map_addr(|a| a | bit) }
fn untag(p: *mut Aligned) -> (*mut Aligned, usize) { ((p as usize & !7) as *mut Aligned, p as usize & 7) }
fn split_at_mut<T>(s: &mut [T], mid: usize) -> (&mut [T], &mut [T]) { let len = s.len(); let p = s.as_mut_ptr(); assert!(mid <= len); unsafe { (std::slice::from_raw_parts_mut(p, mid), std::slice::from_raw_parts_mut(p.add(mid), len - mid)) } }
struct Matrix { data: *mut f64, rows: usize, cols: usize }
impl Index<(usize, usize)> for Matrix { type Output = f64; fn index(&self, (r, c): (usize, usize)) -> &f64 { assert!(r < self.rows && c < self.cols); unsafe { &*self.data.add(r * self.cols + c) } } }
trait Shape { fn area(&self) -> f64; fn scale(&mut self, k: f64); }
struct Sq(f64);
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } fn scale(&mut self, k: f64) { self.0 *= k } }
fn main() {
    let mut sv: SmallVec<Loud, 2> = SmallVec::new();
    for i in 0..5 { sv.push(Loud::new(i)); if i == 1 || i == 4 { println!("{} {} {:?}", sv.spilled(), sv.len(), sv.iter().map(|l| l.0).collect::<Vec<_>>()); } }
    println!("{} live", LIVE.load(SeqCst));
    drop(sv);
    println!("{} live", LIVE.load(SeqCst));

    let a = MyRc::new(Loud::new(50));
    let w = a.downgrade();
    let b = a.clone();
    println!("{} {} {}", MyRc::ptr_eq(&a, &b), b.0, w.upgrade().map(|r| r.0 + 1).unwrap());
    drop(a);
    drop(b);
    println!("{}", w.upgrade().is_none());
    drop(w);
    println!();

    let g = Guarded::new(vec![1]);
    { let mut h = g.hold().unwrap(); h.push(2); println!("{:?} {}", *h, g.hold().is_none()); }
    println!("{}", g.hold().unwrap().len());

    let mut pool = Pool::new(3);
    let (x, y) = (pool.get("one").unwrap(), pool.get("two").unwrap());
    println!("{} {} {} {}", unsafe { x.as_ref() }, unsafe { y.as_ref() }, pool.slot(x), pool.slot(y));
    pool.put(x);
    let z = pool.get("three").unwrap();
    println!("{} {} {}", pool.slot(z), unsafe { &*z.as_ptr() }, x == z);
    println!("{} {}", pool.get("four").is_some(), pool.get("five").is_none());

    let t = Text::new("payload");
    println!("{} {} {:?}", t.as_str(), unsafe { t.p.as_ref().tag }, Text::layout(7));
    let s = Selfish::new("pinned");
    println!("{} {}", s.as_ref().text(), ptr::eq(s.me, &s.text));
    let st = Stack { head: AtomicPtr::new(ptr::null_mut()) };
    for i in 0..3 { st.push(format!("n{i}")); }
    println!("{:?} {:?} {:?} {:?}", st.pop(), st.pop(), st.pop(), st.pop());

    let mut al = Aligned(77);
    let p = tag(&mut al, 5);
    let (q, bits) = untag(p);
    unsafe { (*q).0 += 1; println!("{} {} {}", bits, (*q).0, al.0); }
    let mut nums = [1, 2, 3, 4, 5];
    let (l, r) = split_at_mut(&mut nums, 2);
    l[0] = r[2]; r[0] = 30; mem::swap(&mut l[1], &mut r[1]);
    println!("{:?}", nums);
    let mut backing = vec![1.0, 2.0, 3.0, 4.0];
    let m = Matrix { data: backing.as_mut_ptr(), rows: 2, cols: 2 };
    println!("{} {}", m[(1, 0)], m[(0, 1)]);

    let shape: Box<dyn Shape> = Box::new(Sq(3.0));
    let raw: *mut dyn Shape = Box::into_raw(shape);
    unsafe { (*raw).scale(2.0); println!("{}", (*raw).area()); let thin = raw as *mut Sq; (*thin).0 = 1.5; drop({ let b = Box::from_raw(raw); println!("{}", b.area()); b }); }
    let anys: Vec<Box<dyn Any>> = vec![Box::new(5i32), Box::new("str"), Box::new(Sq(2.0))];
    for a in &anys { if a.is::<i32>() { let p = &**a as *const dyn Any as *const i32; println!("i32 {}", unsafe { *p }); } else if (**a).type_id() == TypeId::of::<Sq>() { println!("sq {}", unsafe { &*(&**a as *const dyn Any as *const Sq) }.area()); } else { println!("other"); } }
    let mut arr: [MaybeUninit<Loud>; 3] = [const { MaybeUninit::uninit() }; 3];
    for i in 0..2 { arr[i].write(Loud::new(90 + i as u32)); }
    for x in &mut arr[..2] { unsafe { x.assume_init_drop() } }
    println!();
    let mut over = [1, 2, 3, 4, 5, 6];
    unsafe { ptr::copy(over.as_ptr(), over.as_mut_ptr().add(2), 4); }
    println!("{:?} {}", over, LIVE.load(SeqCst));
}
