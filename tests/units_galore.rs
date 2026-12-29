// Lists of more units than there is memory.
use std::collections::VecDeque;
fn main() {
    std::panic::set_hook(Box::new(|p| println!("{:?}", p.payload().downcast_ref::<String>().cloned().or(p.payload().downcast_ref::<&str>().map(|s| s.to_string())))));
    let full = || { let mut v = Vec::<()>::with_capacity(usize::MAX); unsafe { v.set_len(usize::MAX); } v };
    let mut v = full(); println!("{}", v.len()); for _ in v.drain(usize::MAX - 1..) {} println!("{}", v.len() == usize::MAX - 1); for _ in v.drain(usize::MAX - 3..=usize::MAX - 3) {} println!("{} {:?}", usize::MAX - v.len(), v.pop()); v.truncate(5); println!("{:?}", v); v.push(()); println!("{:?} {}", v.iter().count(), v.is_empty());
    let r = std::panic::catch_unwind(|| { let mut v = full(); v.drain(0..=usize::MAX); }); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| { let mut v = VecDeque::from(full()); println!("{}", v.len()); let mut w = vec![()].into(); v.append(&mut w); }); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| { let v = vec![[(); usize::MAX]; 2]; let _ = v.into_flattened(); }); println!("{}", r.is_err()); println!("{}", vec![[(); usize::MAX / 2]; 2].into_flattened().len());
    let r = std::panic::catch_unwind(|| { let mut v = full(); v.push(()); }); println!("{}", r.is_err()); let v = full(); println!("{:?} {:?} {:?}", v.get(7), v.get(usize::MAX), v.first()); println!("{}", v[..10].len()); println!("{}", v.chunks(usize::MAX / 2).count()); 
    let s: &mut [()] = &mut [(); usize::MAX]; println!("{}", s.len()); let mut t = s; println!("{:?}", t.split_off_mut(usize::MAX..) == Some(&mut [])); println!("{}", t.len()); println!("{:?}", t.split_off_mut(..usize::MAX).map(|x| x.len())); println!("{} {}", t.len(), t == &mut []);
    let a = full(); let b = full(); println!("{}", a.len() == b.len()); let (x, y) = a.split_at(3); println!("{} {}", x.len(), y.len()); let mut c = vec![(); 3]; c.extend_from_slice(&[(), ()]); println!("{:?}", c); c.resize(9, ()); println!("{}", c.len()); c.clear(); println!("{:?}", c);
}
