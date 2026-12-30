// For programs whose `#[global_allocator]` does more than pass requests on. There every `Vec<T>` is a `std::VecIn<T, Given>`,
// every Box a `std::BoxIn<T, Given>`, and `Given` asks the program's allocator whatever std would ask it, in the same order.
// src/heap.rs refuses whatever else allocates.
use std::alloc::{AllocError, Allocator, BoxIn, VecIn};
use std::num::NonZero;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

pub unsafe trait GlobalAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8;
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout);

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = self.alloc(layout);
        if !p.is_null() {
            p.write_bytes(0, layout.size());
        }
        p
    }

    unsafe fn realloc(&self, p: *mut u8, layout: Layout, n: usize) -> *mut u8 {
        let q = self.alloc(Layout::from_size_align_unchecked(n, layout.align()));
        if !q.is_null() {
            ptr::copy_nonoverlapping(p, q, if layout.size() < n { layout.size() } else { n });
            self.dealloc(p, layout);
        }
        q
    }
}

unsafe impl GlobalAlloc for System {
    #[rb("Rust.alloc($1, Rust::T::U8)")]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8;
    #[rb("Rust.dealloc($1)")]
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout);
    #[rb("Rust.alloc_zeroed($1, Rust::T::U8)")]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8;
    #[rb("Rust.realloc($1, $3)")]
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, n: usize) -> *mut u8;
}

// (`GIVEN` is the program's static.)
pub unsafe fn alloc(layout: Layout) -> *mut u8 {
    GIVEN.alloc(layout)
}

pub unsafe fn dealloc(p: *mut u8, layout: Layout) {
    GIVEN.dealloc(p, layout)
}

pub unsafe fn alloc_zeroed(layout: Layout) -> *mut u8 {
    GIVEN.alloc_zeroed(layout)
}

pub unsafe fn realloc(p: *mut u8, layout: Layout, n: usize) -> *mut u8 {
    GIVEN.realloc(p, layout, n)
}

#[derive(Copy, Clone, Default, Debug)]
pub struct Given;

impl Given {
    fn got(p: *mut u8, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if p.is_null() { Err(AllocError) } else { Ok(unsafe { NonNull::new_unchecked(ptr::slice_from_raw_parts_mut(p, layout.size())) }) }
    }

    fn none(layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Ok(unsafe { NonNull::new_unchecked(ptr::slice_from_raw_parts_mut(ptr::without_provenance_mut::<u8>(layout.align()), 0)) })
    }
}

unsafe impl Allocator for Given {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 { Given::none(layout) } else { Given::got(unsafe { GIVEN.alloc(layout) }, layout) }
    }

    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 { Given::none(layout) } else { Given::got(unsafe { GIVEN.alloc_zeroed(layout) }, layout) }
    }

    unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout) {
        if layout.size() != 0 {
            GIVEN.dealloc(p.as_ptr(), layout)
        }
    }

    // (std's go to `alloc` instead if the alignment changes, or there was nothing: a Vec never asks for that.)
    unsafe fn grow(&self, p: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Given::got(GIVEN.realloc(p.as_ptr(), old, new.size()), new)
    }

    unsafe fn shrink(&self, p: NonNull<u8>, old: Layout, new: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Given::got(GIVEN.realloc(p.as_ptr(), old, new.size()), new)
    }
}

impl<T> BoxIn<T, Given> {
    pub fn new(x: T) -> Self {
        BoxIn::new_in(x, Given)
    }
}

impl<T: ?Sized> BoxIn<T, Given> {
    pub unsafe fn from_raw(p: *mut T) -> Self {
        BoxIn::from_raw_in(p, Given)
    }
}

impl<T> VecIn<T, Given> {
    pub const fn new() -> Self {
        VecIn::new_in(Given)
    }

    pub fn with_capacity(n: usize) -> Self {
        VecIn::with_capacity_in(n, Given)
    }

    pub unsafe fn from_raw_parts(p: *mut T, len: usize, cap: usize) -> Self {
        VecIn::from_raw_parts_in(p, len, cap, Given)
    }
}

impl<T> Default for VecIn<T, Given> {
    fn default() -> Self {
        VecIn::new()
    }
}

impl<T: Default> Default for BoxIn<T, Given> {
    fn default() -> Self {
        BoxIn::new(T::default())
    }
}

impl<T: Clone> From<&[T]> for VecIn<T, Given> {
    fn from(items: &[T]) -> Self {
        copied(items)
    }
}

impl From<&str> for VecIn<u8, Given> {
    fn from(text: &str) -> Self {
        copied(text.as_bytes())
    }
}

impl<T: Clone> From<&[T]> for BoxIn<[T], Given> {
    fn from(items: &[T]) -> Self {
        copied(items).into_boxed_slice()
    }
}

impl<T, const N: usize> From<[T; N]> for VecIn<T, Given> {
    fn from(items: [T; N]) -> Self {
        Room::new().filled(items)
    }
}

impl<T, A: Allocator> From<BoxIn<[T], A>> for VecIn<T, A> {
    fn from(items: BoxIn<[T], A>) -> Self {
        items.into_vec()
    }
}

impl<T, A: Allocator> From<VecIn<T, A>> for BoxIn<[T], A> {
    fn from(items: VecIn<T, A>) -> Self {
        items.into_boxed_slice()
    }
}

// `items.to_vec()`
pub fn copied<T: Clone>(items: &[T]) -> VecIn<T, Given> {
    let mut v = VecIn::with_capacity(items.len());
    v.extend_from_slice(items);
    v
}

// `vec![a, b]` has room for its items before it knows them.
pub struct Room<T, const N: usize>(VecIn<T, Given>);

impl<T, const N: usize> Room<T, N> {
    pub fn new() -> Self {
        Room(VecIn::with_capacity(N))
    }

    pub fn filled(self, items: [T; N]) -> VecIn<T, Given> {
        let mut v = self.0;
        for x in items {
            v.push(x);
        }
        v
    }
}

// `vec![x; n]`
pub fn repeated<T: Clone>(x: T, n: usize) -> VecIn<T, Given> {
    let mut v = if x.is_zero() { VecIn::with_capacity_zeroed_in(n, Given) } else { VecIn::with_capacity(n) };
    v.resize(n, x);
    v
}

// What std knows to be nothing but zeros: then it asks for memory that is.
trait IsZero {
    fn is_zero(&self) -> bool;
}

impl<T> IsZero for T {
    fn is_zero(&self) -> bool {
        false
    }
}

macro_rules! zeros {
    ($($t:ty),*) => {
        $(impl IsZero for $t {
            fn is_zero(&self) -> bool {
                *self == 0
            }
        }

        impl IsZero for Option<$t> {
            fn is_zero(&self) -> bool {
                self.is_none()
            }
        }

        impl IsZero for Option<NonZero<$t>> {
            fn is_zero(&self) -> bool {
                self.is_none()
            }
        })*
    };
}

zeros!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

macro_rules! zero {
    ($($t:ty: $x:ident => $is:expr,)*) => {
        $(impl IsZero for $t {
            fn is_zero(&self) -> bool {
                let $x = self;
                $is
            }
        })*
    };
}

zero! {
    (): _x => true,
    bool: x => !*x,
    char: x => *x == '\0',
    f32: x => x.to_bits() == 0,
    f64: x => x.to_bits() == 0,
    Option<bool>: x => *x == Some(false),
    Option<Option<bool>>: x => *x == Some(Some(false)),
    Option<Option<Option<bool>>>: x => *x == Some(Some(Some(false))),
}

impl<T, const N: usize> IsZero for [T; N] {
    fn is_zero(&self) -> bool {
        N == 0 || N <= 16 && self.iter().all(|x| x.is_zero())
    }
}

impl<T: ?Sized> IsZero for Option<&T> {
    fn is_zero(&self) -> bool {
        self.is_none()
    }
}

impl<T: ?Sized, A: Allocator> IsZero for Option<BoxIn<T, A>> {
    fn is_zero(&self) -> bool {
        self.is_none()
    }
}

macro_rules! zero_tuples {
    ($(($($t:ident $i:tt),*))*) => {
        $(impl<$($t),*> IsZero for ($($t,)*) {
            fn is_zero(&self) -> bool {
                $(self.$i.is_zero())&&*
            }
        })*
    };
}

zero_tuples!((A 0) (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) (A 0, B 1, C 2, D 3, E 4, F 5));
zero_tuples!((A 0, B 1, C 2, D 3, E 4, F 5, G 6) (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7));

// What std itself allocates on a Mac: before `main`, and when something is first printed.

static OUT: AtomicPtr<u8> = AtomicPtr::new(ptr::null_mut());
static ERR: AtomicBool = AtomicBool::new(false);

unsafe fn ask(size: usize, align: usize) -> *mut u8 {
    let layout = Layout::from_size_align_unchecked(size, align);
    let p = GIVEN.alloc(layout);
    if p.is_null() {
        handle_alloc_error(layout)
    }
    p
}

#[rb("Rust::Heap.told($1, $2, $3, $4)")]
fn told(ask: fn(usize, usize) -> *mut u8, change: fn(*mut u8, usize, usize, usize) -> *mut u8, prints: fn(bool), last: fn());

// Has a panic ask, too (runtime/heap.rb). In a test this comes first.
pub fn listen() {
    told(|size, align| unsafe { ask(size, align) }, |p, size, align, n| unsafe { change(p, size, align, n) }, prints, end);
}

unsafe fn change(p: *mut u8, size: usize, align: usize, n: usize) -> *mut u8 {
    let layout = Layout::from_size_align_unchecked(size, align);
    if n == 0 {
        GIVEN.dealloc(p, layout);
        return p;
    }
    GIVEN.realloc(p, layout, n)
}

// After `main`, whatever it came to.
fn end() {
    let p = OUT.load(Ordering::Relaxed);
    if !p.is_null() {
        unsafe { GIVEN.dealloc(p, Layout::from_size_align_unchecked(1024, 1)) }
    }
}

pub fn begin() {
    listen();
    unsafe {
        ask(4, 1);
        ask(64, 8);
        ask(544, 8);
    }
}

pub fn prints(error: bool) {
    if error && !ERR.swap(true, Ordering::Relaxed) {
        unsafe { ask(64, 8); }
    }
    if !error && OUT.load(Ordering::Relaxed).is_null() {
        unsafe {
            OUT.store(ask(1024, 1), Ordering::Relaxed);
            ask(64, 8);
        }
    }
}
