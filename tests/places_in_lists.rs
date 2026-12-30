#[derive(Debug, Clone)] struct P { a: u8, b: String }
fn adr<T>(x: &T) -> usize { x as *const T as usize }
macro_rules! t { ($v:ident, $S:expr, $($e:expr),* $(,)?) => { $( { println!("{} {}", stringify!($e), adr($e).wrapping_sub($v.as_ptr() as usize) as isize / $S); } )* } }
macro_rules! all { ($v:ident, $S:expr) => {
 t!($v, $S, $v.get(1).unwrap(), $v.first().unwrap(), $v.last().unwrap(), $v.iter().nth(2).unwrap(), $v.iter().next_back().unwrap(), $v.windows(2).nth(1).unwrap().first().unwrap(), &$v.windows(2).nth(2).unwrap()[1],
  &$v.chunks(2).nth(1).unwrap()[1], $v.chunks_exact(2).nth(1).unwrap().last().unwrap(), &$v.rchunks(3).next().unwrap()[0], &$v.split_at(2).1[0], $v.split_first().unwrap().0, &$v.split_first().unwrap().1[1], $v.split_last().unwrap().0,
  &$v[1..][1], $v[1..3].last().unwrap(), $v.get(1..).unwrap().first().unwrap(), &$v.first_chunk::<2>().unwrap()[1], &$v.last_chunk::<2>().unwrap()[1], $v.iter().skip(1).step_by(2).nth(1).unwrap(), $v.iter().rev().nth(1).unwrap(), $v.iter().enumerate().nth(3).unwrap().1,
  $v.iter().zip(0..).nth(2).unwrap().0, $v.iter().chain(&$v).nth(5).unwrap(), *$v.iter().peekable().peek().unwrap(), &$v.iter().as_slice()[2], &$v.as_slice()[3], &(&$v[..])[3], $v.iter().collect::<Vec<_>>()[2], $v.iter().min_by_key(|_| 1).unwrap(), $v.iter().max_by_key(|_| 1).unwrap(),
  $v.iter().fold(&$v[0], |_, y| y), $v.iter().reduce(|_, y| y).unwrap(), $v.iter().filter(|_| true).last().unwrap(), $v.chunk_by(|_, _| false).nth(2).unwrap().first().unwrap(), &$v.split(|_| false).next().unwrap()[1], $v.iter().partition::<Vec<_>, _>(|_| true).0[3], unsafe { $v.get_unchecked(3) });
 let mut it = $v.iter(); it.next(); t!($v, $S, &it.as_slice()[0], it.clone().next().unwrap(), it.next().unwrap());
 for x in &$v { print!("{} ", (x as *const _ as *const u8 as usize - $v.as_ptr() as usize) / $S as usize); } println!();
 if let [a, .., d] = &$v[..] { t!($v, $S, a, d); } if let [_, r @ ..] = &$v[..] { t!($v, $S, &r[1]); }
 let mut m = $v.clone(); let base = m.as_ptr() as usize; let f = |x: usize| (x - base) / $S as usize; println!("{} {} {} {}", f(m.get_mut(2).unwrap() as *mut _ as usize), f(m.iter_mut().nth(1).unwrap() as *mut _ as usize), f(&mut m[3] as *mut _ as usize), f(m.last_mut().unwrap() as *mut _ as usize));
 let (a, b) = m.split_at_mut(1); println!("{} {}", f(&mut a[0] as *mut _ as usize), f(&mut b[1] as *mut _ as usize)); println!("{}", f(m.chunks_mut(3).nth(1).unwrap().first_mut().unwrap() as *mut _ as usize)); println!("{}", f(m.iter_mut().rev().next().unwrap() as *mut _ as usize));
} }
fn main() {
  let v: Vec<P> = (0..4).map(|i| P { a: i, b: String::new() }).collect(); all!(v, 32); println!("{v:?}");
  let n: Vec<u32> = vec![1, 2, 3, 4]; all!(n, 4); println!("{n:?}");
  let s: Vec<String> = vec!["a".into(), "b".into(), "c".into(), "d".into()]; all!(s, 24); println!("{s:?}");
  let a = [[1u8; 4]; 4]; all!(a, 4); println!("{a:?}");
  let o = [Some(1u32), None, Some(3), None]; all!(o, 8); println!("{o:?}");
}
