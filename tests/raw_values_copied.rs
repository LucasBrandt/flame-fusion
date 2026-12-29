// Copies of MaybeUninit, unions and what holds them.
use std::mem::{MaybeUninit, ManuallyDrop};
#[derive(Clone, Copy, Debug, PartialEq)] struct H { n: u8 }
#[derive(Clone, Copy)] union U { a: u32, b: [u8; 4] }
#[derive(Clone, Copy)] struct W { m: MaybeUninit<H>, u: U }
fn main() { unsafe {
    let mut a = MaybeUninit::new(H { n: 1 }); let b = a; a.write(H { n: 2 }); println!("{:?} {:?}", a.assume_init(), b.assume_init());
    let mut x = U { a: 1 }; let y = x; x.b[1] = 1; println!("{} {}", x.a, y.a); let mut l = [x, y]; let z = l[1]; l[1].a = 9; println!("{} {}", z.a, l[1].a); l[0] = l[1]; l[1].a = 10; println!("{} {}", l[0].a, l[1].a);
    let mut w = W { m: MaybeUninit::new(H { n: 1 }), u: U { a: 1 } }; let v = w; w.m.write(H { n: 3 }); w.u.a = 4; println!("{:?} {} {:?} {}", w.m.assume_init(), w.u.a, v.m.assume_init(), v.u.a);
    let mut n = MaybeUninit::new(1u8); let k = n; *n.as_mut_ptr() = 5; println!("{} {}", n.assume_init(), k.assume_init());
    let mut d = ManuallyDrop::new(H { n: 1 }); let e = d; d.n = 6; println!("{} {}", d.n, e.n); let arr = [MaybeUninit::new(H { n: 1 }); 2]; let mut br = arr; br[0].write(H { n: 8 }); println!("{:?} {:?} {:?}", arr[0].assume_init(), br[0].assume_init(), br[1].assume_init());
    let o = Some(a); let mut p = o; if let Some(q) = &mut p { q.write(H { n: 7 }); } println!("{:?} {:?}", o.unwrap().assume_init(), p.unwrap().assume_init());
} }
