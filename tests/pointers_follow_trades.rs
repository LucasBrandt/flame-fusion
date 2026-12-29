// Pointers into a Vec or a String go on leading there when it is swapped, replaced or taken.
use std::mem;
struct Sh { v: Vec<u8> }
fn main() {
    let mut s = Sh { v: vec![1, 2, 3, 4, 5] }; let p = s.v.as_ptr(); let q = unsafe { p.add(3) };
    let mut w = mem::replace(&mut s.v, vec![9]); println!("{} {} {}", w.as_ptr() == p, s.v.as_ptr() == p, unsafe { *q }); unsafe { std::ptr::copy(q, w.as_mut_ptr(), 2); w.set_len(2); } println!("{:?} {:?}", w, s.v);
    let mut a = vec![1u16, 2]; let mut b = vec![3u16]; let (pa, pb) = (a.as_ptr(), b.as_ptr()); mem::swap(&mut a, &mut b); println!("{} {} {:?} {:?}", a.as_ptr() == pb, b.as_ptr() == pa, unsafe { *pa }, unsafe { *pb });
    let t = mem::take(&mut a); println!("{} {}", t.as_ptr() == pb, t.len()); let c = Some(t); let d = c.unwrap(); println!("{}", d.as_ptr() == pb); let bx: Box<[u16]> = d.into_boxed_slice(); println!("{}", bx.as_ptr() == pb);
    let mut st = String::from("héy"); let ps = st.as_ptr(); let old = mem::take(&mut st); println!("{} {}", old.as_ptr() == ps, unsafe { *ps }); let mut o = Some(vec![5u8]); let po = o.as_ref().unwrap().as_ptr(); let ta = o.take().unwrap(); println!("{} {}", ta.as_ptr() == po, unsafe { *po });
    let mut x = vec![vec![1u8, 2], vec![3]]; let px = x[0].as_ptr(); let y = mem::take(&mut x[0]); println!("{} {:?}", y.as_ptr() == px, x); let mut e = vec![7u8, 8]; let pe = e.as_ptr(); let f = e.split_off(1); println!("{} {:?}", e.as_ptr() == pe, f); e = vec![1]; println!("{}", e.len());
}
