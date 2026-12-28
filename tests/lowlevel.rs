use std::cell::RefCell;
use std::panic::catch_unwind;
static mut COUNTER: u32 = 0;
static NAMES: [&str; 2] = ["x", "y"];
unsafe fn bump(by: u32) -> u32 {
    COUNTER += by;
    COUNTER
}
fn swap_raw(a: *mut i32, b: *mut i32) {
    unsafe {
        let t = *a;
        *a = *b;
        *b = t;
    }
}
struct RawList {
    head: *mut RawNode,
    len: usize,
}
struct RawNode {
    val: i32,
    next: *mut RawNode,
}
impl RawList {
    fn new() -> Self {
        RawList {
            head: std::ptr::null_mut(),
            len: 0,
        }
    }
    fn push(&mut self, val: i32) {
        let n = Box::into_raw(Box::new(RawNode { val, next: self.head }));
        self.head = n;
        self.len += 1;
    }
    fn pop(&mut self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }
        unsafe {
            let b = Box::from_raw(self.head);
            self.head = b.next;
            self.len -= 1;
            Some(b.val)
        }
    }
    fn sum(&self) -> i32 {
        let mut p = self.head;
        let mut t = 0;
        unsafe {
            while !p.is_null() {
                t += (*p).val;
                p = (*p).next;
            }
        }
        t
    }
}
fn quicksort<T: PartialOrd + Copy>(v: &mut [T]) {
    if v.len() <= 1 {
        return;
    }
    let p = v[v.len() - 1];
    let mut i = 0;
    for j in 0..v.len() - 1 {
        if v[j] <= p {
            v.swap(i, j);
            i += 1;
        }
    }
    let n = v.len() - 1;
    v.swap(i, n);
    let (l, r) = v.split_at_mut(i);
    quicksort(l);
    quicksort(&mut r[1..]);
}
fn merge_sort(v: &mut Vec<i32>) {
    let n = v.len();
    if n < 2 {
        return;
    }
    let mut r = v.split_off(n / 2);
    merge_sort(v);
    merge_sort(&mut r);
    let l = std::mem::take(v);
    let (mut i, mut j) = (0, 0);
    while i < l.len() && j < r.len() {
        if l[i] <= r[j] {
            v.push(l[i]);
            i += 1
        } else {
            v.push(r[j]);
            j += 1
        }
    }
    v.extend_from_slice(&l[i..]);
    v.extend_from_slice(&r[j..]);
}
fn fails<F: FnOnce() -> R + std::panic::UnwindSafe, R>(f: F) -> bool {
    catch_unwind(f).is_err()
}
fn main() {
    unsafe {
        bump(2);
        println!("{}", bump(3));
    }
    println!("{}", NAMES[1]);
    let (mut a, mut b) = (1, 2);
    swap_raw(&mut a, &mut b);
    println!("{} {}", a, b);
    let mut l = RawList::new();
    for i in 1..=3 {
        l.push(i);
    }
    let t = l.sum();
    println!("{} {:?}", t, l.pop());
    println!("{}", l.len);
    println!("{:?}", l.pop());
    println!("{:?}", l.pop());
    println!("{:?}", l.pop());
    let mut arr = [10, 20, 30];
    let p = arr.as_mut_ptr();
    unsafe {
        *p.add(1) = 99;
        println!("{} {:?}", *p.add(2), arr);
    }
    let x = 7;
    let px = &x as *const i32;
    println!("{}", unsafe { *px });
    let mut v = [5, 3, 9, 1, 7];
    quicksort(&mut v);
    println!("{:?}", v);
    let mut f = vec![2.5, -1.0, 9.75];
    quicksort(&mut f);
    println!("{:?}", f);
    let mut m = vec![4, 1, 3, 9, 2];
    merge_sort(&mut m);
    println!("{:?}", m);
    let mut w = vec![6, 5, 4, 3, 2, 1];
    w[1..4].sort();
    println!("{:?}", w);
    w[2..].reverse();
    println!("{:?}", w);
    for c in w.chunks_mut(4) {
        c[0] = 0;
    }
    println!("{:?}", w);
    let s = &mut w[1..3];
    s[0] += 100;
    s.iter_mut().for_each(|x| *x *= 2);
    println!("{:?}", w);
    w[..2].copy_from_slice(&[8, 8]);
    w[3..].fill(1);
    println!("{:?}", w);
    let c = RefCell::new(1);
    println!("{}", c.try_borrow().is_ok());
    println!("{}", {
        let _g = c.borrow_mut();
        c.try_borrow().is_ok()
    });
    let r = RefCell::new(vec![1]);
    println!(
        "{}",
        fails(std::panic::AssertUnwindSafe(|| {
            let _a = r.borrow();
            r.borrow_mut().push(2);
        }))
    );
    println!(
        "{}",
        fails(std::panic::AssertUnwindSafe(|| {
            let mut a = r.borrow_mut();
            a.push(r.borrow().len() as i32);
        }))
    );
    r.borrow_mut().push(5);
    println!("{:?}", r);
    let (min, neg, z, n) = (
        std::hint::black_box(i32::MIN),
        std::hint::black_box(-1),
        std::hint::black_box(0),
        std::hint::black_box(40u32),
    );
    println!(
        "{} {} {} {} {} {}",
        fails(move || -min),
        fails(move || min / neg),
        fails(move || min % neg),
        fails(move || 1 / z),
        fails(move || 1i32 << n),
        fails(move || min.abs())
    );
    println!(
        "{:?} {:?} {} {}",
        min.checked_neg(),
        5i32.overflowing_sub(i32::MIN),
        min.wrapping_abs(),
        (min as i64).abs()
    );
    println!("{:?}", 1.5f64.to_bits());
}
