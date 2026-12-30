// Written by hand, as such things are in the wild.
// A type-erased vector, an any-map keyed by function pointers, and a small vtable by hand.
use std::alloc::{alloc, dealloc, handle_alloc_error, realloc, Layout};
use std::marker::PhantomData;
use std::mem::{self, ManuallyDrop, MaybeUninit};
use std::ops::{Index, IndexMut};
use std::ptr::{self, NonNull};

struct BlobVec {
    item: Layout,
    data: NonNull<u8>,
    len: usize,
    cap: usize,
    drop: Option<unsafe fn(*mut u8)>,
}
impl BlobVec {
    fn new<T>() -> Self {
        unsafe fn drop_it<T>(p: *mut u8) {
            unsafe { p.cast::<T>().drop_in_place() }
        }
        BlobVec {
            item: Layout::new::<T>(),
            data: NonNull::new(ptr::without_provenance_mut(mem::align_of::<T>())).unwrap(),
            len: 0,
            cap: 0,
            drop: mem::needs_drop::<T>().then_some(drop_it::<T> as unsafe fn(*mut u8)),
        }
    }
    fn grow(&mut self) {
        let cap = (self.cap * 2).max(4);
        let new = Layout::from_size_align(self.item.size() * cap, self.item.align()).unwrap();
        let p = unsafe {
            if self.cap == 0 {
                alloc(new)
            } else {
                realloc(
                    self.data.as_ptr(),
                    Layout::from_size_align_unchecked(self.item.size() * self.cap, self.item.align()),
                    new.size(),
                )
            }
        };
        self.data = NonNull::new(p).unwrap_or_else(|| handle_alloc_error(new));
        self.cap = cap;
    }
    unsafe fn push<T>(&mut self, x: T) {
        debug_assert_eq!(self.item, Layout::new::<T>());
        if self.len == self.cap && self.item.size() > 0 {
            self.grow();
        }
        unsafe { self.at(self.len).cast::<T>().write(x) };
        self.len += 1;
    }
    unsafe fn push_bytes(&mut self, src: *const u8) {
        if self.len == self.cap {
            self.grow();
        }
        unsafe { ptr::copy_nonoverlapping(src, self.at(self.len), self.item.size()) };
        self.len += 1;
    }
    fn at(&self, i: usize) -> *mut u8 {
        unsafe { self.data.as_ptr().add(i * self.item.size()) }
    }
    unsafe fn get<T>(&self, i: usize) -> Option<&T> {
        (i < self.len).then(|| unsafe { &*self.at(i).cast::<T>() })
    }
    unsafe fn slice<T>(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.data.cast::<T>().as_ptr(), self.len) }
    }
    fn swap_remove(&mut self, i: usize) {
        assert!(i < self.len);
        let last = self.len - 1;
        unsafe {
            if i != last {
                ptr::swap_nonoverlapping(self.at(i), self.at(last), self.item.size());
            }
            self.len = last;
            if let Some(d) = self.drop {
                d(self.at(last));
            }
        }
    }
}
impl Drop for BlobVec {
    fn drop(&mut self) {
        if let Some(d) = self.drop {
            for i in 0..self.len {
                unsafe { d(self.at(i)) }
            }
        }
        if self.cap > 0 {
            unsafe {
                dealloc(
                    self.data.as_ptr(),
                    Layout::from_size_align_unchecked(self.item.size() * self.cap, self.item.align()),
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Noisy(&'static str, u32);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {} {}", self.0, self.1);
    }
}

#[repr(C)]
struct VTable {
    size: usize,
    drop: unsafe fn(*mut ()),
    call: unsafe fn(*const (), i32) -> i32,
}
struct Thunk<'a> {
    data: MaybeUninit<[usize; 3]>,
    table: &'static VTable,
    _m: PhantomData<&'a ()>,
}
impl<'a> Thunk<'a> {
    fn new<F: Fn(i32) -> i32 + 'a>(f: F) -> Self {
        unsafe fn call<F: Fn(i32) -> i32>(p: *const (), n: i32) -> i32 {
            unsafe { (*p.cast::<F>())(n) }
        }
        unsafe fn gone<F>(p: *mut ()) {
            unsafe { ptr::drop_in_place(p.cast::<F>()) }
        }
        struct Of<F>(PhantomData<F>);
        impl<F: Fn(i32) -> i32> Of<F> {
            const TABLE: VTable = VTable {
                size: mem::size_of::<F>(),
                drop: gone::<F>,
                call: call::<F>,
            };
        }
        assert!(mem::size_of::<F>() <= mem::size_of::<[usize; 3]>());
        let mut data = MaybeUninit::<[usize; 3]>::uninit();
        unsafe { data.as_mut_ptr().cast::<F>().write(f) };
        Thunk {
            data,
            table: &Of::<F>::TABLE,
            _m: PhantomData,
        }
    }
    fn call(&self, n: i32) -> i32 {
        unsafe { (self.table.call)(self.data.as_ptr().cast(), n) }
    }
}
impl Drop for Thunk<'_> {
    fn drop(&mut self) {
        unsafe { (self.table.drop)(self.data.as_mut_ptr().cast()) }
    }
}

struct Grid<T, const W: usize, const H: usize> {
    cells: [[ManuallyDrop<T>; W]; H],
}
impl<T: Default, const W: usize, const H: usize> Grid<T, W, H> {
    fn new() -> Self {
        Grid {
            cells: std::array::from_fn(|_| std::array::from_fn(|_| ManuallyDrop::new(T::default()))),
        }
    }
}
impl<T, const W: usize, const H: usize> Index<(usize, usize)> for Grid<T, W, H> {
    type Output = T;
    fn index(&self, (x, y): (usize, usize)) -> &T {
        unsafe { &*(self.cells.as_ptr().cast::<T>().add(y * W + x)) }
    }
}
impl<T, const W: usize, const H: usize> IndexMut<(usize, usize)> for Grid<T, W, H> {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut T {
        assert!(x < W && y < H);
        unsafe { &mut *(self.cells.as_mut_ptr().cast::<T>().add(y * W + x)) }
    }
}

fn main() {
    let mut v = BlobVec::new::<Noisy>();
    unsafe {
        for i in 0..6 {
            v.push(Noisy("n", i));
        }
        println!("{:?} {:?} cap {}", v.get::<Noisy>(2), v.get::<Noisy>(9), v.cap);
        v.swap_remove(1);
        println!("{:?}", v.slice::<Noisy>().iter().map(|n| n.1).collect::<Vec<_>>());
        let extra = ManuallyDrop::new(Noisy("bytes", 77));
        v.push_bytes((&raw const extra).cast());
        println!("{:?}", v.get::<Noisy>(5));
    }
    drop(v);
    let mut u = BlobVec::new::<[u16; 3]>();
    unsafe {
        u.push([1u16, 2, 3]);
        u.push([4u16, 5, 6]);
        u.push_bytes([7u8, 0, 8, 0, 9, 1].as_ptr());
        println!("{:?} {}", u.slice::<[u16; 3]>(), u.drop.is_none());
        *u.at(1).cast::<[u16; 3]>() = [0; 3];
        println!("{:?}", std::slice::from_raw_parts(u.at(0), 18));
    }
    let base = 100;
    let name = String::from("captured");
    let l = vec![
        Thunk::new(|n| n + 1),
        Thunk::new(move |n| n * base),
        Thunk::new(move |n| name.len() as i32 - n),
    ];
    for t in &l {
        println!("{} size {}", t.call(5), t.table.size);
    }
    let mut z = BlobVec::new::<()>();
    unsafe {
        z.push(());
        z.push(());
        println!("{} {}", z.slice::<()>().len(), z.cap);
    }
    let mut g = Grid::<String, 3, 2>::new();
    g[(1, 1)].push_str("mid");
    g[(2, 0)] = "corner".into();
    g[(1, 1)].push('!');
    println!(
        "{:?} {:?}",
        g.cells
            .iter()
            .map(|r| r.iter().map(|c| c.as_str()).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        g[(2, 0)]
    );
}
