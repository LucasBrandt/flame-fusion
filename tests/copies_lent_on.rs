// Copy structs handed on by functions that only read them, with closures and `into`, and unions read as something else.
#[derive(Clone, Copy, PartialEq, Debug)] #[repr(transparent)] struct V([u32; 4]);
#[derive(Clone, Copy)] #[repr(C)] union S { d: [u32; 4], q: [u64; 2], b: [u8; 16], i: [i16; 8] }
impl From<V> for S { fn from(v: V) -> S { S { d: v.0 } } }
impl From<S> for V { fn from(s: S) -> V { V(unsafe { s.d }) } }
fn map2<T: Into<S> + From<S>, F: Fn(u32, u32) -> u32>(a: T, b: T, f: F) -> T { let a: S = a.into(); let b: S = b.into(); let x = unsafe { a.d }; let y = unsafe { b.d }; S { d: [f(x[0], y[0]), f(x[1], y[1]), f(x[2], y[2]), f(x[3], y[3])] }.into() }
fn wide<T: Into<S> + From<S>>(a: T, f: impl Fn(u64) -> u64) -> T { let a: S = a.into(); let q = unsafe { a.q }; S { q: [f(q[0]), f(q[1])] }.into() }
impl std::ops::Add for V { type Output = V; fn add(self, o: V) -> V { map2(self, o, |x, y| x.wrapping_add(y)) } }
impl std::ops::AddAssign for V { fn add_assign(&mut self, o: V) { *self = *self + o } }
fn keep(v: V, out: &mut Vec<V>) { out.push(v) }
fn change(mut v: V) -> V { v.0[0] = 99; v }
fn closes(v: V) -> impl Fn() -> u32 { move || v.0[1] }
fn first(v: V, f: impl Fn() -> u32) -> u32 { v.0[0] + f() }
fn after(v: V, mut f: impl FnMut()) -> u32 { f(); v.0[0] }
fn main() {
    let mut a = V([1, 2, 3, u32::MAX]); let b = V([10, 20, 30, 1]); println!("{:?}", a + b); a += b; a += a; println!("{a:?}");
    println!("{:?} {:?}", wide(b, |x| x.rotate_left(32)), wide(b, |x| x << 8));
    let mut out = vec![]; keep(a, &mut out); a.0[0] = 7; let c = change(a); let g = closes(a); a.0[1] = 8; println!("{out:?} {a:?} {c:?} {} {}", g(), first(a, || 5));
    let p: *mut V = &mut a; println!("{} {}", after(a, || unsafe { (*p).0[0] = 1000 }), a.0[0]);
    let mut s = S { d: [0x04030201, 0xff, 0x80000000, 5] }; unsafe {
        println!("{:?} {:?} {:?}", s.b, s.i, s.q); s.b[0] = 77; println!("{:?}", s.d); let mut q = s.q; q[0] = 1; println!("{:?} {:?}", q, s.q); s.q = q; println!("{:?} {:?}", s.b, s.d);
        let t = s; s.d[1] = 9; println!("{:?} {:?}", t.d, s.d); let mut u = std::mem::replace(&mut s, S { q: [1, 2] }); u.i[7] = -1; println!("{:?} {:?} {:?}", u.i, u.d, s.b);
        let r = &mut s.d; r[2] = 6; println!("{:?} {:?}", s.q, std::mem::size_of_val(&s)); }
}
