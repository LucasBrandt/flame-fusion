// Bytes as structs and back, columns in one allocation, an arena of chunks, sorts by pointer.
#![allow(dangerous_implicit_autorefs, static_mut_refs)]
use std::{
    alloc::{self, Layout},
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt::Debug,
    marker::PhantomData,
    mem::{self, MaybeUninit},
    ops::Range,
    ptr::{self, NonNull},
    slice,
};
unsafe trait Pod: Copy + 'static {}
macro_rules! pod { ($($t:ty)*) => { $(unsafe impl Pod for $t {})* } }
pod!(u8 i8 u16 i16 u32 i32 u64 i64 f32 f64 usize);
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Vertex {
    pos: [f32; 3],
    color: [u8; 4],
    id: u32,
}
unsafe impl Pod for Vertex {}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct FileHeader {
    magic: [u8; 4],
    version: u16,
    flags: u16,
    count: u32,
    offset: u32,
}
unsafe impl Pod for FileHeader {}
#[derive(Debug, PartialEq)]
enum CastErr {
    Align,
    Size,
}
fn cast_slice<A: Pod, B: Pod>(a: &[A]) -> Result<&[B], CastErr> {
    let bytes = mem::size_of_val(a);
    if a.as_ptr().align_offset(mem::align_of::<B>()) != 0 {
        return Err(CastErr::Align);
    }
    if bytes % mem::size_of::<B>() != 0 {
        return Err(CastErr::Size);
    }
    Ok(unsafe { slice::from_raw_parts(a.as_ptr().cast(), bytes / mem::size_of::<B>()) })
}
fn cast_slice_mut<A: Pod, B: Pod>(a: &mut [A]) -> Result<&mut [B], CastErr> {
    let bytes = mem::size_of_val(a);
    if bytes % mem::size_of::<B>() != 0 {
        return Err(CastErr::Size);
    }
    Ok(unsafe { slice::from_raw_parts_mut(a.as_mut_ptr().cast(), bytes / mem::size_of::<B>()) })
}
fn bytes_of<T: Pod>(t: &T) -> &[u8] {
    unsafe { slice::from_raw_parts((t as *const T).cast(), mem::size_of::<T>()) }
}
fn read<T: Pod>(b: &[u8], at: usize) -> Option<T> {
    b.get(at..at + mem::size_of::<T>())
        .map(|b| unsafe { b.as_ptr().cast::<T>().read_unaligned() })
}
struct Soa<A, B, C> {
    p: *mut u8,
    len: usize,
    cap: usize,
    _m: PhantomData<(A, B, C)>,
}
impl<A, B, C> Soa<A, B, C> {
    fn new() -> Self {
        Soa {
            p: ptr::null_mut(),
            len: 0,
            cap: 0,
            _m: PhantomData,
        }
    }
    fn layout(cap: usize) -> (Layout, usize, usize) {
        let a = Layout::array::<A>(cap).unwrap();
        let (ab, b) = a.extend(Layout::array::<B>(cap).unwrap()).unwrap();
        let (abc, c) = ab.extend(Layout::array::<C>(cap).unwrap()).unwrap();
        (abc.pad_to_align(), b, c)
    }
    fn parts(&self) -> (*mut A, *mut B, *mut C) {
        let (_, b, c) = Self::layout(self.cap);
        unsafe { (self.p.cast(), self.p.add(b).cast(), self.p.add(c).cast()) }
    }
    fn push(&mut self, a: A, b: B, c: C) {
        if self.len == self.cap {
            let old = (self.p, self.cap, self.parts_or_null());
            self.cap = (self.cap * 2).max(2);
            self.p = unsafe { alloc::alloc(Self::layout(self.cap).0) };
            let new = self.parts();
            if old.1 > 0 {
                unsafe {
                    ptr::copy_nonoverlapping(old.2 .0, new.0, self.len);
                    ptr::copy_nonoverlapping(old.2 .1, new.1, self.len);
                    ptr::copy_nonoverlapping(old.2 .2, new.2, self.len);
                    alloc::dealloc(old.0, Self::layout(old.1).0);
                }
            }
        }
        let p = self.parts();
        unsafe {
            p.0.add(self.len).write(a);
            p.1.add(self.len).write(b);
            p.2.add(self.len).write(c);
        }
        self.len += 1;
    }
    fn parts_or_null(&self) -> (*mut A, *mut B, *mut C) {
        if self.cap == 0 {
            (ptr::null_mut(), ptr::null_mut(), ptr::null_mut())
        } else {
            self.parts()
        }
    }
    fn firsts(&self) -> &[A] {
        unsafe { slice::from_raw_parts(self.parts().0, self.len) }
    }
    fn seconds(&mut self) -> &mut [B] {
        unsafe { slice::from_raw_parts_mut(self.parts().1, self.len) }
    }
    fn thirds(&self) -> &[C] {
        unsafe { slice::from_raw_parts(self.parts().2, self.len) }
    }
}
impl<A, B, C> Drop for Soa<A, B, C> {
    fn drop(&mut self) {
        if self.cap > 0 {
            let p = self.parts();
            unsafe {
                for i in 0..self.len {
                    p.0.add(i).drop_in_place();
                    p.1.add(i).drop_in_place();
                    p.2.add(i).drop_in_place();
                }
                alloc::dealloc(self.p, Self::layout(self.cap).0);
            }
        }
    }
}
struct TypedArena<T> {
    chunks: RefCell<Vec<*mut [MaybeUninit<T>]>>,
    next: Cell<*mut T>,
    end: Cell<*mut T>,
}
impl<T> TypedArena<T> {
    fn new() -> Self {
        TypedArena {
            chunks: RefCell::new(vec![]),
            next: Cell::new(ptr::null_mut()),
            end: Cell::new(ptr::null_mut()),
        }
    }
    fn alloc(&self, x: T) -> &mut T {
        if self.next.get() == self.end.get() {
            let mut c = self.chunks.borrow_mut();
            let n = c.last().map_or(2, |c| c.len() * 2);
            let b: Box<[MaybeUninit<T>]> = Box::new_uninit_slice(n);
            let b = Box::into_raw(b);
            c.push(b);
            let r = unsafe { (*b).as_mut_ptr_range() };
            self.next.set(r.start.cast());
            self.end.set(r.end.cast());
        }
        unsafe {
            let p = self.next.get();
            p.write(x);
            self.next.set(p.add(1));
            &mut *p
        }
    }
    fn count(&self) -> usize {
        let c = self.chunks.borrow();
        c.iter().map(|c| c.len()).sum::<usize>() - unsafe { self.end.get().offset_from(self.next.get()) } as usize
    }
}
impl<T> Drop for TypedArena<T> {
    fn drop(&mut self) {
        let last = self.next.get();
        for c in self.chunks.get_mut() {
            let r: Range<*mut T> = {
                let r = unsafe { (**c).as_mut_ptr_range() };
                r.start.cast()..r.end.cast()
            };
            let end = if r.contains(&last) { last } else { r.end };
            let mut p = r.start;
            while p != end {
                unsafe {
                    p.drop_in_place();
                    p = p.add(1);
                }
            }
            drop(unsafe { Box::from_raw(*c) });
        }
    }
}
struct TreeNode<'a> {
    v: i32,
    kids: Cell<Option<&'a TreeNode<'a>>>,
    sib: Cell<Option<&'a TreeNode<'a>>>,
}
impl<'a> TreeNode<'a> {
    fn add(&self, k: &'a TreeNode<'a>) {
        k.sib.set(self.kids.replace(Some(k)));
    }
    fn sum(&self) -> i32 {
        let mut n = self.v;
        let mut k = self.kids.get();
        while let Some(x) = k {
            n += x.sum();
            k = x.sib.get();
        }
        n
    }
}
struct Loud(i32);
impl Drop for Loud {
    fn drop(&mut self) {
        print!("~{} ", self.0);
    }
}
fn merge_sort<T>(v: &mut [T], less: &mut impl FnMut(&T, &T) -> bool) {
    let n = v.len();
    if n < 2 {
        return;
    }
    let mid = n / 2;
    merge_sort(&mut v[..mid], less);
    merge_sort(&mut v[mid..], less);
    let mut buf: Vec<T> = Vec::with_capacity(mid);
    unsafe {
        let p = v.as_mut_ptr();
        ptr::copy_nonoverlapping(p, buf.as_mut_ptr(), mid);
        struct Hole<T> {
            start: *mut T,
            end: *mut T,
            dest: *mut T,
        }
        impl<T> Drop for Hole<T> {
            fn drop(&mut self) {
                unsafe {
                    let n = self.end.offset_from(self.start) as usize;
                    ptr::copy_nonoverlapping(self.start, self.dest, n);
                }
            }
        }
        let mut h = Hole {
            start: buf.as_mut_ptr(),
            end: buf.as_mut_ptr().add(mid),
            dest: p,
        };
        let mut right = p.add(mid);
        let end = p.add(n);
        while h.start < h.end && right < end {
            let take = if less(&*right, &*h.start) {
                let x = right;
                right = right.add(1);
                x
            } else {
                let x = h.start;
                h.start = h.start.add(1);
                x
            };
            ptr::copy_nonoverlapping(take, h.dest, 1);
            h.dest = h.dest.add(1);
        }
    }
}
fn heap_sort(v: &mut [u64]) {
    let p = v.as_mut_ptr();
    let sift = |mut i: usize, n: usize| unsafe {
        let x = p.add(i).read();
        loop {
            let mut k = 2 * i + 1;
            if k >= n {
                break;
            }
            if k + 1 < n && *p.add(k) < *p.add(k + 1) {
                k += 1;
            }
            if x >= *p.add(k) {
                break;
            }
            p.add(i).write(*p.add(k));
            i = k;
        }
        p.add(i).write(x);
    };
    let n = v.len();
    for i in (0..n / 2).rev() {
        sift(i, n);
    }
    for e in (1..n).rev() {
        unsafe {
            p.swap(p.add(e));
        }
        sift(0, e);
    }
}
static mut COUNTER: [u32; 4] = [0; 4];
static TABLE: [fn(u32) -> u32; 3] = [|x| x + 1, |x| x * 2, |x| x ^ 0xff];
struct Shared<T>(*mut T);
unsafe impl<T> Send for Shared<T> {}
unsafe impl<T> Sync for Shared<T> {}
impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(self.0)
    }
}
impl<T> Shared<T> {
    fn get(&self) -> *mut T {
        self.0
    }
}
fn main() {
    let vs = [
        Vertex {
            pos: [1.0, 2.0, 3.0],
            color: [255, 0, 9, 128],
            id: 7,
        },
        Vertex::default(),
    ];
    let b: &[u8] = cast_slice(&vs).unwrap();
    println!("{} {:?}", b.len(), &b[..20]);
    let w: &[u32] = cast_slice(b).unwrap();
    println!("{:x?}", w);
    let back: &[Vertex] = cast_slice(w).unwrap();
    println!("{}", back == vs);
    println!(
        "{:?} {:?}",
        cast_slice::<u8, u32>(&b[1..5]).err(),
        cast_slice::<u8, u32>(&b[..7]).err()
    );
    let mut m = [1.5f32, -2.0, 0.25];
    for x in cast_slice_mut::<_, u32>(&mut m).unwrap() {
        *x ^= 1 << 31;
    }
    println!("{:?}", m);
    for x in cast_slice_mut::<_, [u8; 2]>(&mut m[1..]).unwrap() {
        x.swap(0, 1);
    }
    println!("{:x?}", m.map(f32::to_bits));
    let mut file = Vec::new();
    let h = FileHeader {
        magic: *b"VRNL",
        version: 3,
        flags: 0x8001,
        count: 2,
        offset: 16,
    };
    file.extend_from_slice(bytes_of(&h));
    for i in 0..h.count {
        file.extend_from_slice(bytes_of(&(i as u64 * 1_000_000_007)));
    }
    let r: FileHeader = read(&file, 0).unwrap();
    println!(
        "{:?} {:?} {:?}",
        r,
        (0..3).map(|i| read::<u64>(&file, r.offset as usize + i * 8)).collect::<Vec<_>>(),
        read::<[u16; 2]>(&file, 5)
    );
    let mut s: Soa<String, u8, f64> = Soa::new();
    for i in 0..5 {
        s.push(format!("n{i}"), i * 3, i as f64 / 2.0);
    }
    s.seconds().reverse();
    s.seconds()[0] += 100;
    println!("{:?} {:?} {:?} {}", s.firsts().to_vec(), s.seconds().to_vec(), s.thirds(), s.cap);
    {
        let a: &'static TypedArena<TreeNode> = Box::leak(Box::new(TypedArena::new()));
        let root = &*a.alloc(TreeNode {
            v: 1,
            kids: Cell::new(None),
            sib: Cell::new(None),
        });
        for i in 2..6 {
            let k = &*a.alloc(TreeNode {
                v: i,
                kids: Cell::new(None),
                sib: Cell::new(None),
            });
            if i % 2 == 0 {
                root.add(k)
            } else {
                root.kids.get().unwrap().add(k)
            }
        }
        println!("{} {} {}", root.sum(), a.count(), a.chunks.borrow().len());
        let l = TypedArena::new();
        let xs: Vec<&mut Loud> = (0..4).map(|i| l.alloc(Loud(i))).collect();
        for x in xs {
            x.0 *= 10;
        }
        println!("{}", l.count());
    }
    println!();
    let mut words: Vec<String> = "the quick brown fox jumps over the lazy dog again"
        .split(' ')
        .map(String::from)
        .collect();
    merge_sort(&mut words, &mut |a, b| a.len() < b.len());
    println!("{:?}", words);
    let mut n = 0;
    merge_sort(&mut words, &mut |a, b| {
        n += 1;
        a > b
    });
    println!("{:?} {}", words, n);
    let mut l: Vec<u64> = (0..12).map(|i| (i * 7919 + 13) % 101).collect();
    heap_sort(&mut l);
    println!("{:?}", l);
    unsafe {
        for i in 0..10 {
            COUNTER[i % 4] += i as u32;
        }
        let p = &raw mut COUNTER;
        (*p)[0] *= 2;
        println!("{:?} {}", *p, (*p).iter().sum::<u32>());
    }
    println!("{:?}", TABLE.iter().fold(3, |x, f| f(x)));
    let mut grid = vec![0u32; 12];
    let sh = Shared(grid.as_mut_ptr());
    std::thread::scope(|s| {
        for t in 0..3 {
            let sh = sh.clone();
            s.spawn(move || {
                for i in 0..4 {
                    unsafe {
                        *sh.get().add(t * 4 + i) = (t * 10 + i) as u32;
                    }
                }
            });
        }
    });
    println!("{:?}", grid);
    let mut m: HashMap<NonNull<u8>, usize> = HashMap::new();
    let buf = [0u8; 3];
    for (i, x) in buf.iter().enumerate() {
        m.insert(NonNull::from(x), i);
    }
    println!(
        "{:?} {}",
        m.get(&NonNull::from(&buf[2])),
        mem::size_of::<Option<NonNull<u8>>>() == mem::size_of::<usize>()
    );
}
