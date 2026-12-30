// A struct laid over bytes with `&mut`: written through indices, get_mut, patterns, iterators and its own methods, it is the bytes that change.
use std::ops::AddAssign;
use std::slice;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
    a: u8,
    b: [u8; 2],
}

fn over(bytes: &mut [u8]) -> &mut [Pair] {
    let len = bytes.len() / 3;
    unsafe { slice::from_raw_parts_mut(bytes.as_mut_ptr() as *mut Pair, len) }
}
const P: Pair = Pair { a: 100, b: [101, 102] };

fn show(what: &str, v: &mut Vec<u8>, f: impl Fn(&mut [Pair])) {
    f(over(v));
    println!("{what}: {v:?}");
}

fn main() {
    let mut v: Vec<u8> = (0..12).collect();
    show("field", &mut v, |p| p[1].a = 50);
    show("inner", &mut v, |p| p[1].b[1] = 51);
    show("whole", &mut v, |p| p[0] = P);
    show("lent", &mut v, |p| { let r = &mut p[2]; r.a += 1; *r = Pair { a: r.b[0], b: [r.a, 9] }; });
    show("get_mut", &mut v, |p| { *p.get_mut(3).unwrap() = P; });
    show("get_mut field", &mut v, |p| { p.get_mut(1).unwrap().b[0] = 77; });
    show("first", &mut v, |p| { if let Some(x) = p.first_mut() { x.a = 1; } });
    show("last", &mut v, |p| { if let Some(x) = p.last_mut() { *x = Pair { a: 3, b: [4, 5] }; } });
    show("split", &mut v, |p| { let (l, r) = p.split_at_mut(2); l[1].a = r[0].a; r[1].b = l[0].b; std::mem::swap(&mut l[0], &mut r[1]); });
    show("swap", &mut v, |p| p.swap(0, 2));
    show("pattern", &mut v, |p| { if let [x, .., y] = p { x.a = 200; *y = *x; } });
    show("reverse", &mut v, |p| p.reverse());
    show("iter", &mut v, |p| for x in p.iter_mut().rev() { x.b[0] = x.a; });
    show("chunks", &mut v, |p| for c in p.chunks_mut(2) { c[1].a = 8; c[0] = c[1]; });
    show("fill", &mut v, |p| p[1..3].fill(P));
    show("copy", &mut v, |p| { let q = [P; 2]; p[2..].copy_from_slice(&q); });
    show("sort", &mut v, |p| { p[0].a = 254; p.sort_by_key(|x| x.a); });
    show("replace", &mut v, |p| { let old = std::mem::replace(&mut p[1], Pair { a: 0, b: [0, 1] }); p[0].b = [old.a, old.b[1]]; });
    show("split_first", &mut v, |p| { let (x, rest) = p.split_first_mut().unwrap(); x.a = 33; rest[0].b[1] = 34; });
    show("zip", &mut v, |p| { let q = [P; 3]; for (x, y) in p.iter_mut().zip(&q) { x.b = y.b; } });
    show("rotate", &mut v, |p| { p[3].a = 7; p.rotate_left(1); });
    show("sort_by", &mut v, |p| p.sort_by(|x, y| y.b.cmp(&x.b)));
    show("swap_with_slice", &mut v, |p| { let (l, r) = p.split_at_mut(2); l.swap_with_slice(r); });
    raw();
    named();
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Raw<const N: usize>([u8; N]);

fn raws(bytes: &mut [u8]) -> &mut [Raw<2>] {
    let data = bytes.as_mut_ptr();
    let len = bytes.len() / 2;
    unsafe { slice::from_raw_parts_mut(data as *mut Raw<2>, len) }
}

fn at(v: &mut Vec<u8>, i: usize) -> Option<&mut Raw<2>> {
    let p = v.as_mut_ptr();
    let data = unsafe { slice::from_raw_parts_mut(p.add(i), 2) };
    Some(&mut raws(data)[0])
}

fn raw() {
    let mut v = vec![1u8, 2, 3, 4, 5, 6];
    raws(&mut v)[1] = Raw([7, 8]);
    println!("{:?}", v);
    let r = at(&mut v, 1).unwrap();
    *r = Raw([9, 10]);
    println!("{:?}", v);
    for x in &mut raws(&mut v)[1..] {
        x.0[0] += 1;
    }
    for x in &mut raws(&mut v)[1..] {
        *x = Raw([x.0[1], x.0[0]]);
    }
    println!("{:?}", v);
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Named { len: u16, b: [u16; 2] }
impl Named {
    fn len(&self) -> usize { self.len as usize * 10 }
    fn sum(&self) -> u16 { self.len + self.b[0] + self.b[1] }
    fn bump(&mut self) { self.len += 1; self.b[1] = 9; }
    fn b_mut(&mut self) -> &mut u16 { &mut self.b[0] }
    fn tail(&mut self) -> &mut [u16] { &mut self.b[1..] }
    fn itself(&mut self) -> &mut Self { self.len += 2; self }
    fn all(&self) -> &[u16] { &self.b }
}
fn named() {
    let mut x = [1u32, 2, 3];
    let p = unsafe { &mut *(x.as_mut_ptr() as *mut Named) };
    p.len = 5;
    println!("{}", p.len());
    println!("{} {:?}", p.sum(), p.all());
    p.bump();
    *p.b_mut() = 77;
    p.tail()[0] += 30;
    p.itself().itself().b_mut().add_assign(1);
    println!("{:?} {}", p, p.len);
    let q = *p;
    p.len = 0;
    println!("{:?} {:?} {}", q, x, q == q);

    // An array that only points at things is read as a whole, and the things stay what they are.
    let seen = std::cell::Cell::new(1);
    let two = std::mem::ManuallyDrop::new([std::mem::MaybeUninit::new(Counts(&seen)), std::mem::MaybeUninit::new(Counts(&seen))]);
    let both = unsafe { std::ptr::read(&two as *const _ as *const [Counts; 2]) };
    drop(both);
    println!("{}", seen.get());
}

struct Counts<'a>(&'a std::cell::Cell<i32>);
impl Drop for Counts<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
