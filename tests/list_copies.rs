use std::rc::Rc; use std::collections::VecDeque; use std::borrow::Cow;
#[derive(Clone, Copy, Debug)] struct B(i32);
#[derive(Clone, Copy, Debug)] #[repr(C)] struct R(i32);
impl std::ops::BitAndAssign for B { fn bitand_assign(&mut self, o: B) { self.0 &= o.0 } }
fn main() {
    let a = [B(7), B(6)]; let s: &[B] = &a;
    let mut v = Vec::from(s); for x in v.iter_mut() { *x &= B(3); } println!("{:?} {:?}", v, a);
    let mut w = Vec::from(a); w[0].0 = 9; println!("{:?} {:?}", w, a);
    let mut b: Box<[B]> = s.into(); b[0].0 = 1; let mut b2: Box<[B]> = Box::from(s); b2[1].0 = 2; println!("{:?} {:?} {:?}", b, b2, a);
    let r: Rc<[B]> = Rc::from(s); let mut r2: Rc<[B]> = s.into(); Rc::get_mut(&mut r2).unwrap()[0].0 = 4; println!("{:?} {:?} {:?}", r, r2, a);
    let mut v: Vec<B> = s.into(); v[0].0 = 3; let mut o = s.to_owned(); o[0].0 = 2; println!("{:?} {:?} {:?}", v, o, a);
    let mut c: [B; 2] = s.try_into().unwrap(); c[0].0 = 8; println!("{:?} {:?}", c, a); let mut c = <[B; 2]>::try_from(s).unwrap(); c[1].0 = 8; println!("{:?} {:?}", c, a);
    let mut cow = Cow::Borrowed(s); cow.to_mut()[0].0 = 5; println!("{:?} {:?}", cow, a); let mut z = [s, s].concat(); z[2].0 = 0; println!("{:?} {:?}", z, a);
    let mut e: Vec<B> = Vec::new(); e.extend(s); e[0].0 = 11; e.extend_from_slice(s); e[2].0 = 12; e.extend(s.iter().copied()); e[4].0 = 13; println!("{:?} {:?}", e, a);
    let mut q: VecDeque<B> = VecDeque::from(a); q[0].0 = 14; println!("{:?} {:?}", q, a); let mut j = [&s[..1], &s[1..]].join(&B(0)); j[0].0 = 15; println!("{:?} {:?}", j, a);
    let mut f = [B(0); 2]; f.copy_from_slice(s); f[0].0 = 16; println!("{:?} {:?}", f, a); let (x, y) = s.split_at(1); let mut g = [x, y].concat(); g[1].0 = 17; println!("{:?} {:?}", g, a);
    let l = s.last().copied(); let mut l = l.unwrap(); l.0 = 18; let mut m = *s.iter().max_by_key(|b| b.0).unwrap(); m.0 = 19; println!("{:?} {:?} {:?}", l, m, a);
    let mut t: Vec<B> = s.iter().map(|b| *b).collect(); t[0].0 = 20; let mut u: Vec<B> = s.iter().filter(|b| b.0 > 6).cloned().collect(); u[0].0 = 21; println!("{:?} {:?} {:?}", t, u, a);
}
