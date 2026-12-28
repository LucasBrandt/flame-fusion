use std::ops::BitAndAssign; #[derive(Clone, Copy, Debug)] #[repr(transparent)] struct R(usize);
impl R { fn and(&mut self, o: R) { self.0.bitand_assign(o.0); } }
fn main() {
    let mut data: Vec<R> = vec![R(7), R(5), R(3)]; let p = data.as_mut_ptr().cast::<std::mem::MaybeUninit<R>>(); let s: &[R] = unsafe { std::slice::from_raw_parts(p.cast::<R>(), 3) };
    let mut v = Vec::from(s); for (a, b) in v.iter_mut().zip([R(1), R(4), R(2)].iter()) { a.and(*b); } println!("{:?} {:?} {:?}", v, s, data);
    let mut c = s[1]; c.and(R(1)); let mut d = s.to_vec(); d[2].and(R(1)); let mut e = [s, s].concat(); e[5].and(R(0)); println!("{:?} {:?} {:?} {:?}", c, d, e, data);
}
