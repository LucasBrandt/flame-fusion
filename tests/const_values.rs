#[derive(Clone, Copy, Debug)] struct B(i32); impl B { const NONE: B = B(0); const L: [i32; 2] = [1, 2]; fn set(&mut self, n: i32) { self.0 = n; } }
const Z: B = B(1); const A: [B; 2] = [B(1), B(2)]; const V: Vec<i32> = Vec::new(); const O: Option<B> = Some(B(3)); static ST: B = B(4);
#[derive(Debug)] struct H { b: B, a: [i32; 2] }
fn take(mut b: B) -> B { b.0 += 1; b }
fn main() {
    let mut v = vec![B::NONE; 2]; v[1].0 = 5; v[0].0 = 6; println!("{:?} {:?}", v, B::NONE); let mut a = [Z; 3]; a[2].set(9); println!("{:?} {:?}", a, Z);
    let mut x = Z; x.0 = 7; let mut y = A; y[0].0 = 8; println!("{:?} {:?} {:?} {:?}", x, Z, y, A); println!("{:?} {:?}", take(Z), Z);
    let mut h = H { b: Z, a: B::L }; h.b.0 = 10; h.a[0] = 11; println!("{:?} {:?} {:?}", h, Z, B::L); let mut l = vec![Z, Z]; l[0].0 = 12; l.push(Z); l[2].0 = 13; println!("{:?} {:?}", l, Z);
    let mut w = V; w.push(1); println!("{:?} {:?}", w, V); let mut o = O; if let Some(b) = &mut o { b.0 = 14; } println!("{:?} {:?}", o, O); let mut s = ST; s.0 = 15; println!("{:?} {}", s, ST.0);
    let mut t = (Z, 1); t.0.0 = 16; let mut c = if x.0 > 0 { Z } else { B(0) }; c.0 = 17; println!("{:?} {:?} {:?}", t, c, Z); Z.clone().set(3); let mut q = Some(Z); q.as_mut().unwrap().0 = 18; println!("{:?} {:?}", q, Z);
    let f = || Z; let mut g = f(); g.0 = 19; let mut k = std::mem::replace(&mut g, Z); k.0 = 20; g.0 = 21; println!("{:?} {:?} {:?}", g, k, Z); let mut z = Box::new(Z); z.0 = 22; println!("{:?} {:?}", z, Z);
}
