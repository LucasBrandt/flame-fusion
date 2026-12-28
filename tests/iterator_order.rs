// laziness, side effect order, state machines
use std::collections::*;
use std::ops::{Bound, ControlFlow, RangeBounds};
fn say<T: std::fmt::Debug>(t: T) -> T { print!("<{t:?}>"); t }
struct Loud(i32);
impl Iterator for Loud { type Item = i32; fn next(&mut self) -> Option<i32> { print!("n"); if self.0 > 0 { self.0 -= 1; Some(self.0) } else { None } } fn size_hint(&self) -> (usize, Option<usize>) { (self.0 as usize, Some(self.0 as usize)) } }
fn width<R: RangeBounds<usize>>(r: R) -> (Bound<usize>, Bound<usize>) { (r.start_bound().cloned(), r.end_bound().cloned()) }
fn main() {
    let v: Vec<i32> = Loud(3).collect(); println!(" {v:?}");
    let v: Vec<i32> = Loud(3).map(say).filter(|x| x % 2 == 0).collect(); println!(" {v:?}");
    println!(" {:?}", Loud(5).zip(Loud(2)).count());
    println!(" {:?}", Loud(5).chain(Loud(2)).last());
    println!(" {:?}", Loud(5).skip(2).step_by(2).collect::<Vec<_>>());
    println!(" {:?}", Loud(5).take(2).collect::<Vec<_>>());
    println!(" {:?}", Loud(5).peekable().size_hint());
    println!(" {:?}", Loud(5).take_while(|x| *x > 2).map(say).sum::<i32>());
    println!(" {:?}", Loud(5).skip_while(|x| *x > 2).map(say).max());
    println!(" {:?}", Loud(4).map_while(|x| (x != 1).then_some(x)).collect::<VecDeque<_>>());
    println!(" {:?}", Loud(4).scan(0, |a, x| { *a += x; if *a > 5 { None } else { Some(*a) } }).collect::<HashSet<_>>().len());
    println!(" {:?}", Loud(3).flat_map(|x| Loud(x)).collect::<Vec<_>>());
    println!(" {:?}", Loud(5).try_fold(0i32, |a, x| if x == 2 { ControlFlow::Break(a) } else { ControlFlow::Continue(a + x) }));
    println!(" {:?}", Loud(5).inspect(|x| print!("[{x}]")).find(|x| *x == 3));
    println!(" {:?}", Loud(5).position(|x| x == 3));
    println!(" {:?} {:?}", Loud(3).eq(Loud(3)), Loud(3).lt(Loud(4)));
    println!(" {:?}", Loud(3).cmp(vec![2, 1]));
    println!(" {:?}", Loud(5).partition::<Vec<_>, _>(|x| x % 2 == 0));
    println!(" {:?}", Loud(4).reduce(|a, b| say(a - b)));
    println!(" {:?} {:?}", Loud(4).min_by_key(|x| say(-x)), Loud(3).max_by(|a, b| say(*a).cmp(&say(*b))));
    println!(" {:?}", Loud(3).unzip_pairs());
    println!(" {:?}", Loud(4).is_sorted_by(|a, b| a >= b));
    let mut it = Loud(6).fuse(); it.nth(1); println!(" {:?} {:?}", it.next(), it.by_ref().take(1).collect::<Vec<_>>()); println!("{:?}", it.collect::<Vec<_>>());
    let mut p = Loud(3).peekable(); p.peek(); p.peek(); print!("|"); println!(" {:?} {:?}", p.next_if_eq(&2), p.next_if(|x| *x == 9));
    let mut a = [1, 2, 3, 4, 5, 6]; a.iter_mut().rev().step_by(2).for_each(|x| *x = 0); println!("{a:?}");
    println!("{:?}", a.iter().rev().skip(1).rev().step_by(2).rev().collect::<Vec<_>>());
    println!("{:?}", (0..10).rev().step_by(3).chain(20..22).rev().collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", width(1..3), width(..=4), width((Bound::Excluded(1), Bound::Unbounded)));
    let mut r = 0..10; r.next(); r.next_back(); r.nth(2); println!("{r:?} {:?} {}", r.len(), r.contains(&5));
    let mut r = 0..=3; while let Some(x) = r.next() { print!("{x}"); } println!(" {:?} {}", r, r.is_empty());
    let mut r = 250u8..=255; println!("{:?} {:?} {:?}", r.nth(4), r.next(), r.next());
    println!("{:?} {:?}", ('a'..='e').rev().collect::<String>(), ('\u{D7FE}'..'\u{E001}').count());
    println!("{:?}", (1..=3).flat_map(|x| (0..x).map(move |y| (x, y))).filter(|(x, y)| x != y).collect::<Vec<_>>());
    let mut c = [1, 2, 3].iter().cycle().skip(2); println!("{:?} {:?}", c.next(), c.nth(3));
    println!("{:?}", [3, 1, 2].iter().max_by_key(|x| **x % 2)); println!("{:?}", [3, 1, 2].iter().min_by_key(|x| **x % 2));
    println!("{:?}", ["a", "b"].iter().zip(1..).map(|(a, b)| format!("{a}{b}")).collect::<Vec<_>>().concat());
    println!("{:?}", (0..5).map(|x| x * x).rposition(|x| x == 4)); println!("{:?}", (0..5).try_for_each(|x| if x < 3 { Ok(()) } else { Err(x) }));
    println!("{:?}", std::iter::from_fn({ let mut c = 0; move || { c += 1; (c < 4).then_some(c) } }).collect::<Vec<_>>());
    println!("{:?}", [1.5, 0.5].iter().cloned().fold(f64::NAN, f64::min)); println!("{:?}", [[1, 2], [3, 4]].iter().flatten().copied().rev().product::<i32>());
    println!("{:?}", vec!["x"; 3].join("-")); println!("{:?}", (1..=4).array_sum());
    println!("{:?}", "a,b;c".split([',', ';']).rev().map(str::to_uppercase).collect::<Vec<_>>());
    let (mut e, mut o) = (vec![], vec![]); for (i, x) in (10..15).enumerate() { if i % 2 == 0 { &mut e } else { &mut o }.push(x) } println!("{e:?} {o:?}");
}
trait U: Iterator<Item = i32> + Sized { fn unzip_pairs(self) -> (Vec<i32>, BTreeSet<i32>) { self.map(|x| (x, -x)).unzip() } }
impl<T: Iterator<Item = i32>> U for T {}
trait S { fn array_sum(self) -> i32; }
impl<I: IntoIterator<Item = i32>> S for I { fn array_sum(self) -> i32 { self.into_iter().sum() } }
