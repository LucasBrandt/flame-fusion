use std::ops::{Bound, ControlFlow, Range, RangeBounds, RangeInclusive};
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct P { x: i32, y: f64 }
fn width(r: impl RangeBounds<usize>, n: usize) -> usize {
    let lo = match r.start_bound() { Bound::Included(&s) => s, Bound::Excluded(&s) => s + 1, Bound::Unbounded => 0 };
    let hi = match r.end_bound() { Bound::Included(&e) => e + 1, Bound::Excluded(&e) => e, Bound::Unbounded => n };
    hi - lo
}
trait Span { fn span(&self) -> i32; }
impl Span for Range<i32> { fn span(&self) -> i32 { self.end - self.start } }
impl Span for RangeInclusive<i32> { fn span(&self) -> i32 { self.end() - self.start() + 1 } }
struct Win(usize, usize);
impl RangeBounds<usize> for Win { fn start_bound(&self) -> Bound<&usize> { Bound::Included(&self.0) } fn end_bound(&self) -> Bound<&usize> { Bound::Excluded(&self.1) } }
fn bump(v: &mut [i32]) { for x in v.iter_mut() { *x += 1; } v[0] *= 2; }
fn quick(v: &mut [i32]) { if v.len() < 2 { return; } let p = v.len() - 1; let mut s = 0; for i in 0..p { if v[i] < v[p] { v.swap(i, s); s += 1; } } v.swap(s, p); let (a, b) = v.split_at_mut(s); quick(a); quick(&mut b[1..]); }
fn main() {
    let mut v = vec![5, 3, 8, 1, 9, 2];
    quick(&mut v); println!("{:?}", v);
    bump(&mut v[1..4]); println!("{:?}", v);
    { let (a, b) = v.split_at_mut(3); a[0] = b[2]; std::mem::swap(&mut a[1], &mut b[0]); bump(b); } println!("{:?}", v);
    for c in v.chunks_mut(4) { c.reverse(); c[0] = 0; } println!("{:?}", v);
    { let (ch, rest) = v.as_chunks_mut::<4>(); ch[0] = [1, 2, 3, 4]; ch[0][1] += 40; rest[0] = 7; } println!("{:?}", v);
    if let [first, .., last] = v.as_mut_slice() { std::mem::swap(first, last); } println!("{:?}", v);
    if let [a, b, rest @ ..] = &mut v[..] { *a += 1; *b = rest.len() as i32; rest[0] = -1; } println!("{:?}", v);
    let mut g = [[0; 3]; 2]; g[1][2] = 5; g.as_flattened_mut()[1] = 8; for r in g.iter_mut() { r[0] = 1; } println!("{:?} {:?}", g, g.as_flattened());
    if let Some((h, t)) = v.split_first_mut() { *h = 100; t[1] = 200; } println!("{:?}", v);
    { let [a, b] = v.get_disjoint_mut([0, 3]).unwrap(); std::mem::swap(a, b); } println!("{:?}", v); println!("{:?}", v.get_disjoint_mut([1, 1]));
    let mut ps = vec![P { x: 1, y: 2.5 }, P { x: 0, y: f64::NAN }]; ps[0].y += 1.0; let q = &mut ps[1]; q.x = 9; println!("{:?} {}", ps, ps[1] == ps[1]);
    ps.iter_mut().for_each(|p| p.x -= 1); for P { x, .. } in &mut ps { *x *= 2; } println!("{:?}", ps.iter().map(|p| p.x).collect::<Vec<_>>());
    let mut s: &[i32] = &[1, 2, 3, 4, 5]; let a = s.split_off(..2); println!("{:?} {:?}", a, s); println!("{:?}", s.split_off_first()); println!("{:?}", s);
    while let [x, rest @ ..] = s { print!("{x} "); s = rest; } println!();
    let mut o = Some(3); if let Some(x) = o.as_mut() { *x += 1; } if let Some(x) = &mut o { *x += 1; } o.as_mut_slice()[0] += 1; println!("{:?}", o); println!("{:?}", o.take_if(|x| { *x += 1; *x > 5 })); println!("{:?}", o);
    let mut n: Option<Vec<i32>> = None; n.get_or_insert_default().push(1); n.get_or_insert_with(Vec::new).push(2); println!("{:?} {:?}", n, n.as_deref());
    let mut w = Some(P { x: 1, y: 0.0 }); w.as_mut().unwrap().x = 5; let old = w.replace(P { x: 7, y: 1.0 }); println!("{:?} {:?}", old, w);
    println!("{:?} {:?}", Some(5).filter(|x| *x > 9).or(Some(1)).xor(None), Some(Some(4)).flatten().zip(Some('a')));
    let r: Result<i32, String> = "12".parse::<i32>().map_err(|e| e.to_string()).and_then(|x| if x > 10 { Err(format!("{x} too big")) } else { Ok(x) }); println!("{:?} {:?}", r, r.as_ref().err().map(|s| s.len()));
    println!("{:?} {:?}", Some("7").map(str::parse::<u8>).transpose(), Ok::<Option<i32>, ()>(None).transpose());
    // ranges
    let mut r = 1..5; r.start += 1; r.end = 9; println!("{:?} {} {} {}", r, r.span(), (1..=4).span(), r.contains(&8)); std::mem::swap(&mut r.start, &mut r.end); println!("{:?} {}", r, r.is_empty());
    let Range { start, end } = 3..6; println!("{start} {end} {:?} {:?} {:?} {:?}", .., ..3, ..=4, 5..);
    println!("{} {} {} {}", width(1..3, 9), width(..=3, 9), width(.., 9), width((Bound::Excluded(2), Bound::Unbounded), 9));
    let mut d: Vec<u8> = (0..10).collect(); println!("{:?} {:?}", d.drain(Win(2, 5)).collect::<Vec<_>>(), d.drain(..=1).sum::<u8>()); println!("{:?}", d);
    println!("{} {} {:?}", (..5).contains(&-3), (0.0..1.0).contains(&f64::NAN), (f64::NAN..1.0).is_empty());
    let mut i = 1..=3; println!("{:?} {:?} {:?} {} {:?}", i.next_back(), i.next(), i.next(), i.is_empty(), i); let mut j = 0..=9; j.nth(3); j.nth_back(2); println!("{:?}", j); println!("{:?}", (&mut j).take(2).collect::<Vec<_>>()); println!("{:?}", j);
    // control flow
    let c = (1..10).try_for_each(|x| if x * x > 20 { ControlFlow::Break(x) } else { ControlFlow::Continue(()) }); println!("{:?} {:?}", c, c.break_value());
    let f = |n: i32| -> ControlFlow<String, i32> { let m = if n > 2 { ControlFlow::Break(format!("b{n}"))? } else { n }; ControlFlow::Continue(m + 1) }; println!("{:?} {:?}", f(1), f(5));
    println!("{:?}", v.binary_search_by(|p| p.cmp(&1)).unwrap_or_else(|x| x)); println!("{:?} {:?}", [1, 2, 3].map(|x| x * 2), <[i32; 2]>::try_from(&v[..2]).unwrap());
    let a3: Result<[i32; 3], _> = vec![1, 2].try_into(); println!("{:?}", a3); let bad: Result<&[i32; 3], _> = v[..2].try_into(); println!("{:?}", bad.unwrap_err().to_string());
    println!("{:?} {:?} {:?}", [3, 1, 2].iter().min(), [[1, 2], [3, 4]].concat(), [vec![1], vec![2, 3]].join(&0)); println!("{:?}", ["a", "b"].concat() + &["c", "d"].join("-"));
    println!("{:?}", v.rchunks(4).map(|c| c.len()).collect::<Vec<_>>()); println!("{:?}", [1, 0, 2, 0, 3].rsplitn(2, |x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", [1, 1, 2, 3, 3].chunk_by(|a, b| { print!("{a}{b} "); a == b }).map(<[i32]>::len).collect::<Vec<_>>());
}
