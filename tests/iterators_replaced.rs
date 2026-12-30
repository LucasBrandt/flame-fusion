// `*it = other`: from then on it is the other in every way, cloned, counted, collected, looked at.
fn main() {
    let v = vec![4u8, 5, 6]; let mut b = v.clone().into_iter(); let o = b.clone(); b.next(); let r = &mut b; *r = o.clone();
    let mut c = r.clone(); println!("{:?} {:?} {:?} {:?}", c.next(), c.next(), r.next(), r.len());
    let mut p = v.iter().map(|x| x + 1); let q = p.clone(); { let r = &mut p; *r = q.clone(); } let d = p.clone(); println!("{} {:?} {:?}", d.count(), p.next(), q.count());
    let mut k = v.iter().peekable(); let z = k.clone(); { let r = &mut k; r.next(); *r = z.clone(); r.peek(); } let mut e = k.clone(); println!("{:?} {:?} {:?} {:?}", e.next(), e.next(), k.next(), k.peek());
    let mut h = "abc".chars(); let g = h.clone(); { let r = &mut h; r.next(); *r = g.clone(); } let mut f = h.clone(); println!("{:?} {:?} {:?} {}", f.next(), f.next(), h.next(), h.as_str());
    let mut b = v.clone().into_iter(); { let r = &mut b; *r = vec![7u8, 8, 9].into_iter(); r.next(); } let l: Vec<u8> = b.by_ref().collect(); println!("{l:?} {:?} {}", b.next(), b.len());
    let mut b = v.iter(); { let r = &mut b; *r = v[1..].iter(); } println!("{:?} {:?} {:?}", b.as_slice(), b.clone().rev().collect::<Vec<_>>(), b.by_ref().take(1).collect::<Vec<_>>()); println!("{:?} {:?}", b.clone().max(), b.next_back());
    let mut m = 0..5; { let r = &mut m; *r = 2..4; } let n = m.clone(); println!("{:?} {:?} {}", m.next(), n, n.clone().count());
    let mut w = vec![String::from("x")].into_iter(); { let r = &mut w; *r = vec![String::from("y"), String::from("z")].into_iter(); } let u = w.clone(); println!("{:?} {:?}", w.next(), u.collect::<Vec<_>>()); println!("{:?}", w.collect::<String>());
    let mut x = v.iter().skip(1).chain(v.iter()); let y = x.clone(); { let r = &mut x; r.nth(2); *r = y.clone(); r.next(); } let t = x.clone(); println!("{} {:?} {:?}", t.count(), x.next(), x.size_hint());
    let mut h = "añb c".chars(); { let r = &mut h; *r = "xyzw".chars(); r.next(); } println!("{} {} {:?} {:?}", h.as_str(), h.clone().count(), h.clone().last(), h.clone().rev().collect::<String>());
    let mut i = "añb".char_indices(); { let r = &mut i; let s = r.clone(); r.next(); r.next(); *r = s; r.next(); } println!("{} {:?} {} {:?}", i.offset(), i.as_str(), i.clone().count(), i.next());
    let mut g = 0..9u8; { let r = &mut g; r.next(); *r = 3..5; } println!("{g:?}");
    let mut q = v.iter(); { let r = &mut q; *r = v[..2].iter(); } println!("{} {:?} {}", q.by_ref().count(), q.next(), q.len());
}
