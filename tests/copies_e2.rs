#[derive(Clone, Copy, Debug)] #[repr(C)] struct R(usize);
impl R { fn and(&mut self, o: R) { let p = &mut self.0 as *mut usize; unsafe { *p &= o.0; } } fn p(&self) -> *const usize { &self.0 } }
#[derive(Clone, Debug)] struct S { r: R, n: usize }
fn main() {
    let mut v = vec![R(7), R(5)]; v[0].and(R(3)); let mut w = v.clone(); w[0].and(R(1)); println!("{:?} {:?}", v, w);
    let mut a = R(15); a.and(R(7)); let mut b = a; b.and(R(1)); println!("{:?} {:?} {}", a, b, a.p() == b.p()); let mut c = a.clone(); c.and(R(2)); println!("{:?} {:?}", a, c);
    let mut s = S { r: a, n: 1 }; s.r.and(R(6)); let mut t = s.clone(); t.r.and(R(4)); println!("{:?} {:?} {:?}", s, t, a);
    let q = v.as_ptr(); let mut d = unsafe { std::slice::from_raw_parts(q, 2) }.to_vec(); d[1].and(R(4)); d[0].and(R(0)); println!("{:?} {:?}", d, v);
}
