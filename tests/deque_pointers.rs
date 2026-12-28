use std::collections::VecDeque;
fn main() {
 let mut d: VecDeque<i32> = VecDeque::with_capacity(8); d.extend(1..5); let p1 = &d[0] as *const i32; d.push_front(9); d.push_front(8); println!("{}", unsafe { *p1 } ); println!("{} {}", std::ptr::eq(p1, &d[2]), std::ptr::eq(p1, &d[0]));
 let (a, b) = d.as_slices(); println!("{a:?} {b:?}"); let (pa, pb) = (a.as_ptr(), b.as_ptr()); unsafe { println!("{} {} {}", *pa, *pa.add(1), *pb.add(1)); println!("{} {}", pa.offset_from(pb), std::slice::from_raw_parts(pb, 4).len()); println!("{:?} {:?}", std::slice::from_raw_parts(pb, 4), std::slice::from_raw_parts(pa, 2)); }
 let q = d.iter().map(|x| x as *const i32).collect::<Vec<_>>(); println!("{}", q[1] as usize - q[0] as usize); println!("{}", (q[0] as usize).wrapping_sub(q[2] as usize) / 4); d.rotate_left(2); println!("{:?}", d); d.make_contiguous(); println!("{}", d.as_slices().1.len()); let v = Vec::from(d); println!("{v:?} {}", std::ptr::eq(v.as_ptr(), pb));
 let mut e = VecDeque::with_capacity(4); e.push_back(1u8); e.push_back(2); e.pop_front(); let p = &mut e[0] as *mut u8; e.push_back(3); unsafe { *p = 7; } println!("{e:?} {}", unsafe { *p.add(1) });
}
