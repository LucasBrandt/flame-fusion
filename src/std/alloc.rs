use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct AllocError;

impl std::error::Error for AllocError {}

impl fmt::Display for AllocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("memory allocation failed")
    }
}

pub unsafe trait Allocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError>;

    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let p = self.allocate(layout)?;
        unsafe { (p.as_ptr() as *mut u8).write_bytes(0, p.len()) }
        Ok(p)
    }

    unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout);

    unsafe fn grow(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() >= old_layout.size(), "`new_layout.size()` must be greater than or equal to `old_layout.size()`");
        let q = self.allocate(new_layout)?;
        unsafe {
            ptr::copy_nonoverlapping(p.as_ptr(), q.as_ptr() as *mut u8, old_layout.size());
            self.deallocate(p, old_layout);
        }
        Ok(q)
    }

    unsafe fn grow_zeroed(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() >= old_layout.size(), "`new_layout.size()` must be greater than or equal to `old_layout.size()`");
        let q = self.allocate_zeroed(new_layout)?;
        unsafe {
            ptr::copy_nonoverlapping(p.as_ptr(), q.as_ptr() as *mut u8, old_layout.size());
            self.deallocate(p, old_layout);
        }
        Ok(q)
    }

    unsafe fn shrink(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() <= old_layout.size(), "`new_layout.size()` must be smaller than or equal to `old_layout.size()`");
        let q = self.allocate(new_layout)?;
        unsafe {
            ptr::copy_nonoverlapping(p.as_ptr(), q.as_ptr() as *mut u8, new_layout.size());
            self.deallocate(p, old_layout);
        }
        Ok(q)
    }
}

macro_rules! through {
    ($($to:ty),*) => {
        $(unsafe impl<A: Allocator + ?Sized> Allocator for $to {
            fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).allocate(layout)
            }

            fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).allocate_zeroed(layout)
            }

            unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout) {
                (**self).deallocate(p, layout)
            }

            unsafe fn grow(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).grow(p, old_layout, new_layout)
            }

            unsafe fn grow_zeroed(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).grow_zeroed(p, old_layout, new_layout)
            }

            unsafe fn shrink(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).shrink(p, old_layout, new_layout)
            }
        })*
    };
}

through!(&A, &mut A, Box<A>, Rc<A>, Arc<A>);

macro_rules! of_ruby {
    ($($to:ident),*) => {
        $(unsafe impl Allocator for $to {
            #[rb("Rust.allocate($1)")]
            fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
            #[rb("Rust.dealloc($1)")]
            unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout);
            #[rb("Rust.allocate_zeroed($1)")]
            fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
            #[rb("Rust.regrow($1, $3)")]
            unsafe fn grow(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
            #[rb("Rust.regrow($1, $3)")]
            unsafe fn shrink(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
        })*
    };
}

of_ruby!(Global, System);

// ---- collections with an allocator of their own ----

// Gives memory back when it goes, also if what was in it panicked while it was dropped.
struct Held<'a, A: Allocator>(&'a A, NonNull<u8>, Layout);

impl<A: Allocator> Drop for Held<'_, A> {
    fn drop(&mut self) {
        if self.2.size() != 0 {
            unsafe { self.0.deallocate(self.1, self.2) }
        }
    }
}

// (An allocator is moved out of what a ManuallyDrop holds, which rustc would not have: here nothing else is done with that.)
// `Box<T, A>` for any A but Global.
pub struct BoxIn<T: ?Sized, A: Allocator> {
    at: NonNull<T>,
    full: bool, // `let x = *b;` leaves the memory
    alloc: A,
}

impl<T: Sized, A: Allocator> BoxIn<T, A> {
    pub fn try_new_in(x: T, alloc: A) -> Result<Self, AllocError> {
        let layout = Layout::new::<T>();
        let at: NonNull<T> = if layout.size() == 0 { NonNull::dangling() } else { alloc.allocate(layout)?.cast() };
        unsafe { at.as_ptr().write(x) }
        Ok(BoxIn { at, full: true, alloc })
    }

    pub fn new_in(x: T, alloc: A) -> Self {
        match BoxIn::try_new_in(x, alloc) {
            Ok(b) => b,
            Err(_) => handle_alloc_error(Layout::new::<T>()),
        }
    }

    pub fn take_out(&mut self) -> T {
        self.full = false;
        unsafe { self.at.as_ptr().read() }
    }

    pub fn into_inner(b: Self) -> T {
        let mut b = b;
        b.take_out()
    }
}

impl<T: ?Sized, A: Allocator> BoxIn<T, A> {
    pub fn allocator(b: &Self) -> &A {
        &b.alloc
    }

    pub fn as_ptr(b: &Self) -> *const T {
        b.at.as_ptr()
    }

    pub fn as_mut_ptr(b: &mut Self) -> *mut T {
        b.at.as_ptr()
    }

    pub unsafe fn from_raw_in(p: *mut T, alloc: A) -> Self {
        BoxIn { at: NonNull::new_unchecked(p), full: true, alloc }
    }

    pub fn into_raw(b: Self) -> *mut T {
        let b = ManuallyDrop::new(b);
        b.at.as_ptr()
    }

    pub unsafe fn from_non_null_in(p: NonNull<T>, alloc: A) -> Self {
        BoxIn { at: p, full: true, alloc }
    }

    pub fn into_raw_with_allocator(b: Self) -> (*mut T, A) {
        let b = ManuallyDrop::new(b);
        (b.at.as_ptr(), b.alloc)
    }

    pub fn into_non_null_with_allocator(b: Self) -> (NonNull<T>, A) {
        let b = ManuallyDrop::new(b);
        (b.at, b.alloc)
    }

    pub fn leak<'a>(b: Self) -> &'a mut T {
        unsafe { &mut *BoxIn::into_raw(b) }
    }
}

impl<T, const N: usize, A: Allocator> BoxIn<[T; N], A> {
    pub fn into_slice(self) -> BoxIn<[T], A> {
        let b = ManuallyDrop::new(self);
        let at: *mut [T] = b.at.as_ptr();
        BoxIn { at: unsafe { NonNull::new_unchecked(at) }, full: true, alloc: b.alloc }
    }
}

impl<T, A: Allocator> BoxIn<[T], A> {
    pub fn into_vec(self) -> VecIn<T, A> {
        let b = ManuallyDrop::new(self);
        let n = b.at.len();
        VecIn { at: b.at.cast(), cap: if Layout::new::<T>().size() == 0 { 0 } else { n }, len: n, alloc: b.alloc }
    }
}

impl<T: ?Sized, A: Allocator> Deref for BoxIn<T, A> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { self.at.as_ref() }
    }
}

impl<T: ?Sized, A: Allocator> DerefMut for BoxIn<T, A> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.at.as_mut() }
    }
}

impl<T: ?Sized, A: Allocator> Drop for BoxIn<T, A> {
    fn drop(&mut self) {
        let _held = Held(&self.alloc, self.at.cast(), Layout::for_value(unsafe { self.at.as_ref() }));
        if self.full {
            unsafe { ptr::drop_in_place(self.at.as_ptr()) }
        }
    }
}

impl<T: fmt::Debug + ?Sized, A: Allocator> fmt::Debug for BoxIn<T, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

impl<T: fmt::Display + ?Sized, A: Allocator> fmt::Display for BoxIn<T, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&**self, f)
    }
}

impl<T: Clone + Sized, A: Allocator + Clone> Clone for BoxIn<T, A> {
    fn clone(&self) -> Self {
        BoxIn::new_in((**self).clone(), self.alloc.clone())
    }

    fn clone_from(&mut self, from: &Self) {
        (**self).clone_from(&**from);
    }
}

impl<T: Clone, A: Allocator + Clone> Clone for BoxIn<[T], A> {
    fn clone(&self) -> Self {
        let mut v = VecIn::with_capacity_in((**self).len(), self.alloc.clone());
        v.extend_from_slice(&**self);
        v.into_boxed_slice()
    }

    fn clone_from(&mut self, from: &Self) {
        if (**self).len() == (**from).len() {
            (**self).clone_from_slice(&**from);
        } else {
            *self = from.clone();
        }
    }
}

impl<T: PartialEq + ?Sized, A: Allocator> PartialEq for BoxIn<T, A> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

// `Vec<T, A>`, which asks for memory when std's does.
pub struct VecIn<T, A: Allocator> {
    at: NonNull<T>,
    cap: usize,
    len: usize,
    alloc: A,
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

impl<T, A: Allocator> VecIn<T, A> {
    pub fn new_in(alloc: A) -> Self {
        VecIn { at: NonNull::dangling(), cap: 0, len: 0, alloc }
    }

    pub fn with_capacity_in(n: usize, alloc: A) -> Self {
        let mut v = VecIn::new_in(alloc);
        v.resize_to(n);
        v
    }

    pub fn with_capacity_zeroed_in(n: usize, alloc: A) -> Self {
        let mut v = VecIn::new_in(alloc);
        let layout = v.layout(n);
        if layout.size() != 0 {
            match v.alloc.allocate_zeroed(layout) {
                Ok(p) => v.at = p.cast(),
                Err(_) => handle_alloc_error(layout),
            }
            v.cap = n;
        }
        v
    }

    pub unsafe fn from_raw_parts_in(p: *mut T, len: usize, cap: usize, alloc: A) -> Self {
        VecIn { at: NonNull::new_unchecked(p), cap, len, alloc }
    }

    pub fn into_boxed_slice(self) -> BoxIn<[T], A> {
        let mut v = self;
        v.shrink_to_fit();
        let v = ManuallyDrop::new(v);
        unsafe { BoxIn::from_raw_in(ptr::slice_from_raw_parts_mut(v.at.as_ptr(), v.len), v.alloc) }
    }

    pub fn leak<'a>(self) -> &'a mut [T] {
        let v = ManuallyDrop::new(self);
        unsafe { std::slice::from_raw_parts_mut(v.at.as_ptr(), v.len) }
    }

    pub unsafe fn set_len(&mut self, n: usize) {
        self.len = n;
    }

    // The last one is `x` itself.
    pub fn resize(&mut self, n: usize, x: T) where T: Clone {
        if n <= self.len {
            self.truncate(n);
            return;
        }
        self.reserve(n - self.len);
        while self.len + 1 < n {
            self.push(x.clone());
        }
        self.push(x);
    }

    fn resize_to(&mut self, n: usize) {
        let each = Layout::new::<T>().size();
        if each == 0 || n == self.cap {
            return;
        }
        let (old, new) = (self.layout(self.cap), self.layout(n));
        let got = unsafe {
            if self.cap == 0 {
                self.alloc.allocate(new)
            } else if n == 0 {
                self.alloc.deallocate(self.at.cast(), old);
                self.at = NonNull::dangling();
                self.cap = 0;
                return;
            } else if n > self.cap {
                self.alloc.grow(self.at.cast(), old, new)
            } else {
                self.alloc.shrink(self.at.cast(), old, new)
            }
        };
        match got {
            Ok(p) => self.at = p.cast(),
            Err(_) => handle_alloc_error(new),
        }
        self.cap = n;
    }

    fn layout(&self, n: usize) -> Layout {
        match Layout::array::<T>(n) {
            Ok(l) => l,
            Err(_) => panic!("capacity overflow"),
        }
    }

    pub fn reserve(&mut self, more: usize) {
        if more > self.capacity() - self.len {
            let each = Layout::new::<T>().size();
            let least = if each == 1 { 8 } else if each <= 1024 { 4 } else { 1 };
            self.resize_to((self.cap * 2).max(self.len + more).max(least));
        }
    }

    pub fn reserve_exact(&mut self, more: usize) {
        if more > self.capacity() - self.len {
            self.resize_to(self.len + more);
        }
    }

    pub fn shrink_to_fit(&mut self) {
        if self.cap > self.len {
            self.resize_to(self.len);
        }
    }

    pub fn capacity(&self) -> usize {
        if Layout::new::<T>().size() == 0 { usize::MAX } else { self.cap }
    }

    pub fn push(&mut self, x: T) {
        self.reserve(1);
        unsafe { self.at.as_ptr().add(self.len).write(x) }
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(unsafe { self.at.as_ptr().add(self.len).read() })
    }

    pub fn insert(&mut self, i: usize, x: T) {
        let len = self.len;
        if i > len {
            panic!("insertion index (is {i}) should be <= len (is {len})");
        }
        self.reserve(1);
        unsafe {
            let p = self.at.as_ptr().add(i);
            ptr::copy(p, p.add(1), len - i);
            p.write(x);
        }
        self.len += 1;
    }

    pub fn remove(&mut self, i: usize) -> T {
        let len = self.len;
        if i >= len {
            panic!("removal index (is {i}) should be < len (is {len})");
        }
        unsafe {
            let p = self.at.as_ptr().add(i);
            let x = p.read();
            ptr::copy(p.add(1), p, len - i - 1);
            self.len -= 1;
            x
        }
    }

    pub fn truncate(&mut self, n: usize) {
        while self.len > n {
            let gone = self.len - n;
            self.len = n;
            unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.at.as_ptr().add(n), gone)) }
        }
    }

    pub fn clear(&mut self) {
        self.truncate(0)
    }

    pub fn extend_from_slice(&mut self, items: &[T]) where T: Clone {
        self.reserve(items.len());
        for x in items {
            self.push(x.clone());
        }
    }

    pub fn allocator(&self) -> &A {
        &self.alloc
    }

    pub fn as_ptr(&self) -> *const T {
        self.at.as_ptr()
    }

    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.at.as_ptr()
    }

    pub fn as_slice(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.at.as_ptr(), self.len) }
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.at.as_ptr(), self.len) }
    }
}

impl<T, A: Allocator> Deref for VecIn<T, A> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T, A: Allocator> DerefMut for VecIn<T, A> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T, A: Allocator> Drop for VecIn<T, A> {
    fn drop(&mut self) {
        let _held = Held(&self.alloc, self.at.cast(), self.layout(self.cap));
        unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.at.as_ptr(), self.len)) }
    }
}

impl<T, A: Allocator> Extend<T> for VecIn<T, A> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        let mut items = items.into_iter();
        while let Some(x) = items.next() {
            if self.len == self.capacity() {
                self.reserve(items.size_hint().0.saturating_add(1));
            }
            self.push(x);
        }
    }
}

impl<T: fmt::Debug, A: Allocator> fmt::Debug for VecIn<T, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), f)
    }
}

impl<T: Clone, A: Allocator + Clone> Clone for VecIn<T, A> {
    fn clone(&self) -> Self {
        let mut v = VecIn::with_capacity_in(self.len, self.alloc.clone());
        v.extend_from_slice(self.as_slice());
        v
    }

    fn clone_from(&mut self, from: &Self) {
        self.truncate(from.len);
        let (first, rest) = from.as_slice().split_at(self.len);
        self.as_mut_slice().clone_from_slice(first);
        self.extend_from_slice(rest);
    }
}

impl<T: PartialEq, A: Allocator, B: Allocator> PartialEq<VecIn<T, B>> for VecIn<T, A> {
    fn eq(&self, other: &VecIn<T, B>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

macro_rules! like_slices {
    ($($to:ty: $(($($more:tt)*))? $x:ident => $all:expr;)*) => {
        $(impl<T: PartialEq, A: Allocator $(, $($more)*)?> PartialEq<$to> for VecIn<T, A> {
            fn eq(&self, other: &$to) -> bool {
                let $x = other;
                self.as_slice() == $all
            }
        }

        impl<T: PartialEq, A: Allocator $(, $($more)*)?> PartialEq<VecIn<T, A>> for $to {
            fn eq(&self, other: &VecIn<T, A>) -> bool {
                let $x = self;
                $all == other.as_slice()
            }
        })*
    };
}

like_slices! {
    [T]: x => x;
    &[T]: x => *x;
    &mut [T]: x => &**x;
    [T; N]: (const N: usize) x => &x[..];
    &[T; N]: (const N: usize) x => &x[..];
}

impl<T: Eq, A: Allocator> Eq for VecIn<T, A> {}

impl<T: Eq + ?Sized, A: Allocator> Eq for BoxIn<T, A> {}

macro_rules! by_what_is_in_it {
    ($($of:ident $(+ $sized:ident)?, $inside:ident;)*) => {
        $(impl<T: PartialOrd $(+ ?$sized)?, A: Allocator> PartialOrd for $of<T, A> {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                self.$inside().partial_cmp(other.$inside())
            }
        }

        impl<T: Ord $(+ ?$sized)?, A: Allocator> Ord for $of<T, A> {
            fn cmp(&self, other: &Self) -> Ordering {
                self.$inside().cmp(other.$inside())
            }
        }

        impl<T: Hash $(+ ?$sized)?, A: Allocator> Hash for $of<T, A> {
            fn hash<H: Hasher>(&self, state: &mut H) {
                self.$inside().hash(state)
            }
        })*
    };
}

by_what_is_in_it! {
    VecIn, as_slice;
    BoxIn + Sized, deref;
}

impl<T, A: Allocator> AsRef<[T]> for VecIn<T, A> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}

// (What is left of the items goes before the memory, as with std's.)
pub struct VecInIter<T, A: Allocator> {
    at: usize,
    of: VecIn<T, A>,
}

impl<T, A: Allocator> Iterator for VecInIter<T, A> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.at == self.of.len {
            return None;
        }
        self.at += 1;
        Some(unsafe { self.of.at.as_ptr().add(self.at - 1).read() })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.of.len - self.at, Some(self.of.len - self.at))
    }
}

impl<T, A: Allocator> DoubleEndedIterator for VecInIter<T, A> {
    fn next_back(&mut self) -> Option<T> {
        if self.at == self.of.len { None } else { self.of.pop() }
    }
}

impl<T, A: Allocator> ExactSizeIterator for VecInIter<T, A> {}

impl<T, A: Allocator> Drop for VecInIter<T, A> {
    fn drop(&mut self) {
        let (from, to) = (self.at, self.of.len);
        self.of.len = 0;
        unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.of.at.as_ptr().add(from), to - from)) }
    }
}

impl<T, A: Allocator> IntoIterator for VecIn<T, A> {
    type Item = T;
    type IntoIter = VecInIter<T, A>;
    fn into_iter(self) -> VecInIter<T, A> {
        VecInIter { at: 0, of: self }
    }
}

impl<'a, T, A: Allocator> IntoIterator for &'a VecIn<T, A> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> std::slice::Iter<'a, T> {
        self.as_slice().iter()
    }
}

impl<'a, T, A: Allocator> IntoIterator for &'a mut VecIn<T, A> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> std::slice::IterMut<'a, T> {
        self.as_mut_slice().iter_mut()
    }
}
