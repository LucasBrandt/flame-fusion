// In which order the closures of adapters and consumers, the iterators and their items are dropped, also if any of them panics: each
// line is one run, with a panic at the nth step.
#![allow(unused, for_loops_over_fallibles)]
use std::collections::*; use std::cell::Cell;
thread_local! { static LEFT: Cell<i32> = Cell::new(-1); }
fn tick() { LEFT.with(|l| { let n = l.get(); l.set(n - 1); if n == 0 { panic!() } }) }
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct K(u32, D);
impl PartialEq for K { fn eq(&self, o: &K) -> bool { self.0 == o.0 } } impl Eq for K {}
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> std::cmp::Ordering { tick(); self.0.cmp(&o.0) } }
trait V { fn v(&self) -> u32; }
impl V for u32 { fn v(&self) -> u32 { *self } }
impl V for D { fn v(&self) -> u32 { self.0 } }
impl<T: V> V for &T { fn v(&self) -> u32 { (**self).v() } }
struct Own { n: u32, d: u32 }
impl Drop for Own { fn drop(&mut self) { print!("~own{} ", self.d); } }
impl Iterator for Own { type Item = u32; fn next(&mut self) -> Option<u32> { tick(); if self.n == 0 { None } else { self.n -= 1; Some(self.n) } } fn size_hint(&self) -> (usize, Option<usize>) { (self.n as usize, Some(self.n as usize)) }  }
impl DoubleEndedIterator for Own { fn next_back(&mut self) -> Option<u32> { self.next() }  }
impl ExactSizeIterator for Own {}
struct Gives { n: u32, d: u32 }
impl Drop for Gives { fn drop(&mut self) { print!("~gives{} ", self.d); } }
impl Iterator for Gives { type Item = D; fn next(&mut self) -> Option<D> { tick(); if self.n == 0 { None } else { self.n -= 1; Some(D(self.n + 20)) } } fn size_hint(&self) -> (usize, Option<usize>) { (self.n as usize, Some(self.n as usize)) } }
impl DoubleEndedIterator for Gives { fn next_back(&mut self) -> Option<D> { self.next() } }
impl ExactSizeIterator for Gives {}
fn own(d: u32) -> Own { Own { n: 3, d } }
fn gives(d: u32) -> Gives { Gives { n: 3, d } }
fn t(what: &str, f: fn()) {
    for n in 0..60 {
        LEFT.with(|l| l.set(n)); print!("{what} {n}: ");
        let ok = std::panic::catch_unwind(f).is_ok();
        let left = LEFT.with(|l| l.replace(-1));
        println!("{}", if ok { "" } else { "!" });
        if left >= 0 { break; }
    }
}
fn dynamic<T: 'static, I: Iterator<Item = T> + 'static>(it: I) -> Box<dyn Iterator<Item = T>> { Box::new(it) }
fn eat<I: Iterator, F: FnMut(I::Item)>(it: I, f: F) { it.for_each(f) }
fn main() { std::panic::set_hook(Box::new(|_| print!("! ")));
    t("own.for_each", || { let d0 = D(0); own(9).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.max_by", || { let d0 = D(0); own(9).max_by(move |a, x| { tick(); let _ = &d0; a.v().cmp(&x.v()) }); });
    t("own.mapD.for_each", || { let d2 = D(2); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d2; D(x.v() + 40) }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("gives.map.for_each", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.map.Vec", || { let d1 = D(1); [D(21), D(22), D(23)].into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).collect::<Vec<_>>(); });
    t("own.map.rev.max_by_keyD", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).rev().max_by_key(move |x| { tick(); let _ = &d0; K(x.v(), D(x.v() + 70)) }).is_some(); });
    t("arr.filter.for_each", || { let d1 = D(1); let d0 = D(0); [D(21), D(22), D(23)].into_iter().filter(move |x| { tick(); let _ = &d1; x.v() % 2 == 1 }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.filter.String", || { let d1 = D(1); vec![D(21), D(22), D(23)].into_iter().filter(move |x| { tick(); let _ = &d1; x.v() % 2 == 1 }).map(|x| x.v().to_string()).collect::<String>(); });
    t("own.filter.by_ref.Vec", || { let d1 = D(1); own(9).filter(move |x| { tick(); let _ = &d1; x.v() % 2 == 1 }).by_ref().collect::<Vec<_>>(); });
    t("vec.filter_map.for_each", || { let d1 = D(1); let d0 = D(0); vec![D(21), D(22), D(23)].into_iter().filter_map(move |x| { tick(); let _ = &d1; if x.v() % 2 == 1 { Some(x.v()) } else { None } }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.filter_map.all", || { let d1 = D(1); let d0 = D(0); own(9).filter_map(move |x| { tick(); let _ = &d1; if x.v() % 2 == 1 { Some(x.v()) } else { None } }).all(move |x| { tick(); let _ = &d0; true }); });
    t("own.filter_map.filter.HashMap", || { let d1 = D(1); let d2 = D(2); own(9).filter_map(move |x| { tick(); let _ = &d1; if x.v() % 2 == 1 { Some(x.v()) } else { None } }).filter(move |x| { tick(); let _ = &d2; x.v() % 2 == 1 }).map(|x| (x.v() / 1000, x)).collect::<HashMap<_, _>>().len(); });
    t("range.inspect.for_each", || { let d1 = D(1); let d0 = D(0); (0..3u32).inspect(move |x| { tick(); let _ = &d1; }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.inspect.is_sorted_by_key", || { let d1 = D(1); let d0 = D(0); [D(21), D(22), D(23)].into_iter().inspect(move |x| { tick(); let _ = &d1; }).is_sorted_by_key(move |x| { tick(); let _ = &d0; x.v() }); });
    t("own.inspect.flat_deep.extendS", || { let d1 = D(1); let d2 = D(2); let mut v = String::new(); v.extend(own(9).inspect(move |x| { tick(); let _ = &d1; }).flat_map(move |x| { tick(); let _ = &d2; let e = D(52); Own { n: 2, d: x.v() }.map(move |y| { tick(); let _ = &e; y }) }).map(|x| x.v().to_string())); });
    t("slice.mapD.for_each", || { let d1 = D(1); let d0 = D(0); [0u32, 1, 2].iter().map(move |x| { tick(); let _ = &d1; D(x.v() + 40) }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.mapD.max", || { let d1 = D(1); vec![D(21), D(22), D(23)].into_iter().map(move |x| { tick(); let _ = &d1; D(x.v() + 40) }).map(|x| x.v()).max(); });
    t("own.mapD.chain.find", || { let d1 = D(1); let d2 = D(2); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; D(x.v() + 40) }).map(|x| x.v()).chain(own(7).map(move |x| { tick(); let _ = &d2; x })).find(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("vecu.keep.for_each", || { let d1 = D(1); let d0 = D(0); vec![0u32, 1, 2].into_iter().filter_map(move |x| { tick(); let _ = &d1; Some(x) }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.keep.letfor", || { let d1 = D(1); let d0 = D(0); { let g = move |x| { tick(); let _ = &d0; }; own(9).filter_map(move |x| { tick(); let _ = &d1; Some(x) }).for_each(g); } });
    t("own.keep.startedb.is_sorted_by", || { let d1 = D(1); let d0 = D(0); { let mut p = own(9).filter_map(move |x| { tick(); let _ = &d1; Some(x) }); p.next_back(); p }.is_sorted_by(move |a, b| { tick(); let _ = &d0; true }); });
    t("dyn.take_while.for_each", || { let d1 = D(1); let d0 = D(0); (Box::new(own(9)) as Box<dyn Iterator<Item = u32>>).take_while(move |x| { tick(); let _ = &d1; x.v() % 3 != 1 }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.take_while.fold", || { let d1 = D(1); let d0 = D(0); [D(21), D(22), D(23)].into_iter().take_while(move |x| { tick(); let _ = &d1; x.v() % 3 != 1 }).fold(D(60), move |a, x| { tick(); let _ = &d0; a }); });
    t("own.take_while.scan.drop", || { let d1 = D(1); let d2 = D(2); drop(own(9).take_while(move |x| { tick(); let _ = &d1; x.v() % 3 != 1 }).scan(D(32), move |s, x| { tick(); let _ = &d2; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } })); });
    t("empty.skip_while.for_each", || { let d1 = D(1); let d0 = D(0); std::iter::empty::<u32>().skip_while(move |x| { tick(); let _ = &d1; x.v() % 3 == 2 }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.skip_while.last", || { let d1 = D(1); vec![D(21), D(22), D(23)].into_iter().skip_while(move |x| { tick(); let _ = &d1; x.v() % 3 == 2 }).last(); });
    t("deque.map_while.for_each", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map_while(move |x| { tick(); let _ = &d1; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.map_while.HashMap", || { let d1 = D(1); own(9).map_while(move |x| { tick(); let _ = &d1; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).map(|x| (x.v() / 1000, x)).collect::<HashMap<_, _>>().len(); });
    t("own.map_while.cloned.letfor", || { let d1 = D(1); let d0 = D(0); { let g = move |x| { tick(); let _ = &d0; }; own(9).map_while(move |x| { tick(); let _ = &d1; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).map(|x| x.v()).collect::<Vec<_>>().iter().cloned().for_each(g); } });
    t("opt.scan.for_each", || { let d1 = D(1); let d0 = D(0); Some(D(21)).into_iter().scan(D(31), move |s, x| { tick(); let _ = &d1; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.scan.unzip", || { let d1 = D(1); [D(21), D(22), D(23)].into_iter().scan(D(31), move |s, x| { tick(); let _ = &d1; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).map(|x| (x.v(), x)).unzip::<_, _, Vec<_>, Vec<_>>(); });
    t("own.scan.take_while.then", || { let d1 = D(1); let d2 = D(2); own(9).scan(D(31), move |s, x| { tick(); let _ = &d1; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).take_while(move |x| { tick(); let _ = &d2; x.v() % 3 != 1 }).for_each(drop); print!("after "); });
    t("once.flat_map.for_each", || { let d1 = D(1); let d0 = D(0); std::iter::once(D(21)).flat_map(move |x| { tick(); let _ = &d1; Own { n: 1, d: x.v() } }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.flat_map.try_for_each", || { let d1 = D(1); let d0 = D(0); vec![D(21), D(22), D(23)].into_iter().flat_map(move |x| { tick(); let _ = &d1; Own { n: 1, d: x.v() } }).try_for_each(move |x| { tick(); let _ = &d0; Some(()) }); });
    t("own.flat_map.take9.min_by_key", || { let d1 = D(1); let d0 = D(0); own(9).flat_map(move |x| { tick(); let _ = &d1; Own { n: 1, d: x.v() } }).take(9).min_by_key(move |x| { tick(); let _ = &d0; x.v() }); });
    t("set.flat_vec.for_each", || { let d1 = D(1); let d0 = D(0); BTreeSet::from([1u32, 2, 3]).into_iter().flat_map(move |x| { tick(); let _ = &d1; vec![x] }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.flat_vec.eq", || { let d1 = D(1); let d0 = D(0); own(9).flat_map(move |x| { tick(); let _ = &d1; vec![x] }).map(|x| x.v()).eq(own(6).map(move |x| { tick(); let _ = &d0; x })); });
    t("own.flat_vec.cycle.sum", || { let d1 = D(1); let d2 = D(2); own(9).flat_map(move |x| { tick(); let _ = &d1; vec![x] }).map(|x| x.v()).chain(std::iter::once_with(move || { let _ = &d2; 5u32 })).map(|x| x.v()).sum::<u32>(); });
    t("map.flat_deep.for_each", || { let d1 = D(1); let d0 = D(0); BTreeMap::from([(1u32, D(21)), (2, D(22))]).into_values().flat_map(move |x| { tick(); let _ = &d1; let e = D(51); Own { n: 2, d: x.v() }.map(move |y| { tick(); let _ = &e; y }) }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.flat_deep.inspect.Rc", || { let d1 = D(1); let d2 = D(2); own(9).flat_map(move |x| { tick(); let _ = &d1; let e = D(51); Own { n: 2, d: x.v() }.map(move |y| { tick(); let _ = &e; y }) }).inspect(move |x| { tick(); let _ = &d2; }).collect::<std::rc::Rc<[_]>>(); });
    t("from_fn.flatten.for_each", || { let d1 = D(1); let d0 = D(0); { let d = D(8); let mut n = 3; std::iter::from_fn(move || { tick(); let _ = &d; if n == 0 { None } else { n -= 1; Some(n) } }) }.map(move |x| { tick(); let _ = &d1; Some(x) }).flatten().for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.flatten.then", || { let d1 = D(1); vec![D(21), D(22), D(23)].into_iter().map(move |x| { tick(); let _ = &d1; Some(x) }).flatten().for_each(drop); print!("after "); });
    t("own.flatten.enumerate.extend", || { let d1 = D(1); let mut v = vec![]; v.extend(own(9).map(move |x| { tick(); let _ = &d1; Some(x) }).flatten().enumerate().map(|(i, x)| x)); });
    t("succ.enumerate.for_each", || { let d0 = D(0); { let d = D(8); std::iter::successors(Some(1u32), move |n| { tick(); let _ = &d; if *n > 3 { None } else { Some(n + 1) } }) }.enumerate().map(|(i, x)| x).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.enumerate.partition", || { let d0 = D(0); own(9).enumerate().map(|(i, x)| x).partition::<Vec<_>, _>(move |x| { tick(); let _ = &d0; x.v() % 2 == 0 }); });
    t("own.enumerate.zip.all", || { let d2 = D(2); let d0 = D(0); own(9).enumerate().map(|(i, x)| x).zip(own(7).map(move |x| { tick(); let _ = &d2; x })).map(|(a, b)| a).all(move |x| { tick(); let _ = &d0; true }); });
    t("arr.rev.BoxS", || { [D(21), D(22), D(23)].into_iter().rev().collect::<Box<[_]>>(); });
    t("own.rev.map.try_for_each", || { let d2 = D(2); let d0 = D(0); own(9).rev().map(move |x| { tick(); let _ = &d2; x.v() + 1 }).try_for_each(move |x| { tick(); let _ = &d0; Some(()) }); });
    t("drain.take.for_each", || { let d0 = D(0); vec![D(21), D(22), D(23)].drain(..).take(2).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.take.extendS", || { let mut v = String::new(); v.extend(vec![D(21), D(22), D(23)].into_iter().take(2).map(|x| x.v().to_string())); });
    t("own.take.flat_vec.nth", || { let d2 = D(2); own(9).take(2).flat_map(move |x| { tick(); let _ = &d2; vec![x] }).nth(1); });
    t("oncew.take9.for_each", || { let d0 = D(0); { let d = D(8); std::iter::once_with(move || { tick(); let _ = &d; 1u32 }) }.take(9).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.take9.position", || { let d0 = D(0); own(9).take(9).position(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("own.take9.peekable.min", || { own(9).take(9).peekable().map(|x| x.v()).min(); });
    t("own.skip.for_each", || { let d0 = D(0); own(9).skip(1).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.skip.nth", || { [D(21), D(22), D(23)].into_iter().skip(1).nth(1); });
    t("own.skip.started.mutfor", || { let d0 = D(0); { let mut it = { let mut p = own(9).skip(1); p.next(); p }; it.by_ref().for_each(move |x| { tick(); let _ = &d0; }); print!("| "); } });
    t("gives.skip9.for_each", || { let d0 = D(0); gives(9).skip(9).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.skip9.rfind", || { let d0 = D(0); vec![D(21), D(22), D(23)].into_iter().skip(9).rfind(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("own.skip9.map_while.pass", || { let d2 = D(2); let d0 = D(0); eat(own(9).skip(9).map_while(move |x| { tick(); let _ = &d2; if x.v() % 3 == 1 { None } else { Some(x.v()) } }), move |x| { tick(); let _ = &d0; }); });
    t("arr.step_by.for_each", || { let d0 = D(0); [D(21), D(22), D(23)].into_iter().step_by(2).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.step_by.maxkey0", || { let d0 = D(0); own(9).step_by(2).max_by_key(move |x| { let _ = &d0; x.v() }); });
    t("own.step_by.skip9.max_by", || { let d0 = D(0); own(9).step_by(2).skip(9).max_by(move |a, x| { tick(); let _ = &d0; a.v().cmp(&x.v()) }); });
    t("vec.fuse.for_each", || { let d0 = D(0); vec![D(21), D(22), D(23)].into_iter().fuse().for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.fuse.min_by_key", || { let d0 = D(0); [D(21), D(22), D(23)].into_iter().fuse().min_by_key(move |x| { tick(); let _ = &d0; x.v() }); });
    t("own.fuse.dyn.last", || { dynamic(own(9).fuse()).last(); });
    t("range.peekable.for_each", || { let d0 = D(0); (0..3u32).peekable().for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.peekable.VecDeque", || { vec![D(21), D(22), D(23)].into_iter().peekable().collect::<VecDeque<_>>(); });
    t("own.peekable.keep.BoxS", || { let d2 = D(2); own(9).peekable().filter_map(move |x| { tick(); let _ = &d2; Some(x) }).collect::<Box<[_]>>(); });
    t("slice.chain.for_each", || { let d1 = D(1); let d0 = D(0); [0u32, 1, 2].iter().map(|x| x.v()).chain(own(7).map(move |x| { tick(); let _ = &d1; x })).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.chain.Result", || { let d1 = D(1); own(9).map(|x| x.v()).chain(own(7).map(move |x| { tick(); let _ = &d1; x })).map(|x| if x.v() == 2 { Err(1) } else { Ok(x) }).collect::<Result<Vec<_>, i32>>().is_ok(); });
    t("own.chain.take.Result", || { let d1 = D(1); own(9).map(|x| x.v()).chain(own(7).map(move |x| { tick(); let _ = &d1; x })).take(2).map(|x| if x.v() == 2 { Err(1) } else { Ok(x) }).collect::<Result<Vec<_>, i32>>().is_ok(); });
    t("vecu.chain2.for_each", || { let d1 = D(1); let d0 = D(0); vec![0u32, 1, 2].into_iter().map(|x| x.v()).chain({ let e = D(51); (0..2u32).filter(move |x| { tick(); let _ = (&d1, &e); true }) }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.chain2.find", || { let d1 = D(1); let d0 = D(0); [D(21), D(22), D(23)].into_iter().map(|x| x.v()).chain({ let e = D(51); (0..2u32).filter(move |x| { tick(); let _ = (&d1, &e); true }) }).find(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("own.chain2.intoref.any", || { let d1 = D(1); let d0 = D(0); own(9).map(|x| x.v()).chain({ let e = D(51); (0..2u32).filter(move |x| { tick(); let _ = (&d1, &e); true }) }).any(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("dyn.zip.for_each", || { let d1 = D(1); let d0 = D(0); (Box::new(own(9)) as Box<dyn Iterator<Item = u32>>).zip(own(7).map(move |x| { tick(); let _ = &d1; x })).map(|(a, b)| a).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.zip.for", || { let d1 = D(1); for x in vec![D(21), D(22), D(23)].into_iter().zip(own(7).map(move |x| { tick(); let _ = &d1; x })).map(|(a, b)| a) { tick(); if x.v() == 1 { break; } } });
    t("own.zip.filter_map.try_fold", || { let d1 = D(1); let d2 = D(2); let d0 = D(0); own(9).zip(own(7).map(move |x| { tick(); let _ = &d1; x })).map(|(a, b)| a).filter_map(move |x| { tick(); let _ = &d2; if x.v() % 2 == 1 { Some(x.v()) } else { None } }).try_fold(D(60), move |a, x| { tick(); let _ = &d0; if x.v() == 1 { None } else { Some(a) } }).is_some(); });
    t("empty.by_ref.for_each", || { let d0 = D(0); std::iter::empty::<u32>().by_ref().for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.by_ref.min", || { own(9).by_ref().map(|x| x.v()).min(); });
    t("own.by_ref.flatten.next", || { let d2 = D(2); own(9).by_ref().map(move |x| { tick(); let _ = &d2; Some(x) }).flatten().next(); });
    t("deque.intoref.for_each", || { let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.intoref.mutg", || { let d0 = D(0); { let mut g = move |x| { tick(); let _ = &d0; }; [D(21), D(22), D(23)].into_iter().for_each(&mut g); print!("| "); } });
    t("own.intoref.chain2.max", || { let d2 = D(2); own(9).map(|x| x.v()).chain({ let e = D(52); (0..2u32).filter(move |x| { tick(); let _ = (&d2, &e); true }) }).map(|x| x.v()).max(); });
    t("opt.cycle.for_each", || { let d1 = D(1); let d0 = D(0); Some(D(21)).into_iter().map(|x| x.v()).chain(std::iter::once_with(move || { let _ = &d1; 5u32 })).for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.cycle.reduce", || { let d1 = D(1); let d0 = D(0); vec![D(21), D(22), D(23)].into_iter().map(|x| x.v()).chain(std::iter::once_with(move || { let _ = &d1; 5u32 })).reduce(move |a, x| { tick(); let _ = &d0; a }); });
    t("once.box.for_each", || { let d0 = D(0); Box::new(std::iter::once(D(21))).for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.box.sum", || { Box::new(own(9)).map(|x| x.v()).sum::<u32>(); });
    t("own.box.flat_map.maxkey0", || { let d2 = D(2); let d0 = D(0); Box::new(own(9)).flat_map(move |x| { tick(); let _ = &d2; Own { n: 1, d: x.v() } }).max_by_key(move |x| { let _ = &d0; x.v() }); });
    t("set.dyn.for_each", || { let d0 = D(0); dynamic(BTreeSet::from([1u32, 2, 3]).into_iter()).for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.dyn.BTreeSet", || { dynamic([D(21), D(22), D(23)].into_iter()).map(|x| x.v()).collect::<BTreeSet<_>>(); });
    t("own.dyn.fuse.reduce", || { let d0 = D(0); dynamic(own(9)).fuse().reduce(move |a, x| { tick(); let _ = &d0; a }); });
    t("map.cloned.for_each", || { let d0 = D(0); BTreeMap::from([(1u32, D(21)), (2, D(22))]).into_values().map(|x| x.v()).collect::<Vec<_>>().iter().cloned().for_each(move |x| { tick(); let _ = &d0; }) });
    t("vec.cloned.any", || { let d0 = D(0); vec![D(21), D(22), D(23)].into_iter().map(|x| x.v()).collect::<Vec<_>>().iter().cloned().any(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("from_fn.peeked.for_each", || { let d0 = D(0); { let mut p = { let d = D(8); let mut n = 3; std::iter::from_fn(move || { tick(); let _ = &d; if n == 0 { None } else { n -= 1; Some(n) } }) }.peekable(); p.peek(); p }.for_each(move |x| { tick(); let _ = &d0; }) });
    t("own.peeked.is_sorted_by", || { let d0 = D(0); { let mut p = own(9).peekable(); p.peek(); p }.is_sorted_by(move |a, b| { tick(); let _ = &d0; true }); });
    t("own.peeked.skip_while.List", || { let d2 = D(2); { let mut p = own(9).peekable(); p.peek(); p }.skip_while(move |x| { tick(); let _ = &d2; x.v() % 3 == 2 }).collect::<LinkedList<_>>(); });
    t("succ.started.for_each", || { let d0 = D(0); { let mut p = { let d = D(8); std::iter::successors(Some(1u32), move |n| { tick(); let _ = &d; if *n > 3 { None } else { Some(n + 1) } }) }; p.next(); p }.for_each(move |x| { tick(); let _ = &d0; }) });
    t("arr.started.cmp", || { { let mut p = [D(21), D(22), D(23)].into_iter(); p.next(); p }.map(|x| x.v()).cmp([1u32, 2]); });
    t("own.started.skip.String", || { { let mut p = own(9); p.next(); p }.skip(1).map(|x| x.v().to_string()).collect::<String>(); });
    t("vec.startedb.mutfor", || { let d0 = D(0); { let mut it = { let mut p = vec![D(21), D(22), D(23)].into_iter(); p.next_back(); p }; it.by_ref().for_each(move |x| { tick(); let _ = &d0; }); print!("| "); } });
    t("own.startedb.box.unzip", || { Box::new({ let mut p = own(9); p.next_back(); p }).map(|x| (x.v(), x)).unzip::<_, _, Vec<_>, Vec<_>>(); });
    t("own.map.for_each", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).for_each(move |x| { tick(); let _ = &d0; }) });
    t("gives.map.fold", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).fold(D(60), move |a, x| { tick(); let _ = &d0; a }); });
    t("deque.map.reduce", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).reduce(move |a, x| { tick(); let _ = &d0; a }); });
    t("own.map.max_by", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).max_by(move |a, x| { tick(); let _ = &d0; a.v().cmp(&x.v()) }); });
    t("gives.map.min_by_key", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).min_by_key(move |x| { tick(); let _ = &d0; x.v() }); });
    t("deque.map.max_by_keyD", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).max_by_key(move |x| { tick(); let _ = &d0; K(x.v(), D(x.v() + 70)) }).is_some(); });
    t("own.map.partition", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).partition::<Vec<_>, _>(move |x| { tick(); let _ = &d0; x.v() % 2 == 0 }); });
    t("gives.map.count", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).count(); });
    t("deque.map.last", || { let d1 = D(1); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).last(); });
    t("own.map.sum", || { let d1 = D(1); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v()).sum::<u32>(); });
    t("gives.map.Vec", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).collect::<Vec<_>>(); });
    t("deque.map.VecDeque", || { let d1 = D(1); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).collect::<VecDeque<_>>(); });
    t("own.map.List", || { let d1 = D(1); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).collect::<LinkedList<_>>(); });
    t("gives.map.BoxS", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).collect::<Box<[_]>>(); });
    t("deque.map.Rc", || { let d1 = D(1); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).collect::<std::rc::Rc<[_]>>(); });
    t("own.map.HashMap", || { let d1 = D(1); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| (x.v() / 1000, x)).collect::<HashMap<_, _>>().len(); });
    t("gives.map.BTreeSet", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v()).collect::<BTreeSet<_>>(); });
    t("deque.map.String", || { let d1 = D(1); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v().to_string()).collect::<String>(); });
    t("own.map.Result", || { let d1 = D(1); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| if x.v() == 2 { Err(1) } else { Ok(x) }).collect::<Result<Vec<_>, i32>>().is_ok(); });
    t("gives.map.extend", || { let d1 = D(1); let mut v = vec![]; v.extend(gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 })); });
    t("deque.map.extendS", || { let d1 = D(1); let mut v = String::new(); v.extend(VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v().to_string())); });
    t("own.map.extendM", || { let d1 = D(1); let mut v = BTreeMap::new(); v.extend(own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| (x.v(), x))); });
    t("gives.map.unzip", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| (x.v(), x)).unzip::<_, _, Vec<_>, Vec<_>>(); });
    t("deque.map.any", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).any(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("own.map.all", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).all(move |x| { tick(); let _ = &d0; true }); });
    t("gives.map.find", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).find(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("deque.map.find_map", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).find_map(move |x| { tick(); let _ = &d0; None::<u32> }); });
    t("own.map.position", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).position(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("gives.map.try_fold", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).try_fold(D(60), move |a, x| { tick(); let _ = &d0; if x.v() == 1 { None } else { Some(a) } }).is_some(); });
    t("deque.map.try_for_each", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).try_for_each(move |x| { tick(); let _ = &d0; Some(()) }); });
    t("own.map.is_sorted_by", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).is_sorted_by(move |a, b| { tick(); let _ = &d0; true }); });
    t("gives.map.is_sorted_by_key", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).is_sorted_by_key(move |x| { tick(); let _ = &d0; x.v() }); });
    t("deque.map.for", || { let d1 = D(1); for x in VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }) { tick(); if x.v() == 1 { break; } } });
    t("own.map.next", || { let d1 = D(1); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).next(); });
    t("gives.map.nth", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).nth(1); });
    t("deque.map.drop", || { let d1 = D(1); drop(VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 })); });
    t("own.map.eq", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v()).eq(own(6).map(move |x| { tick(); let _ = &d0; x })); });
    t("gives.map.cmp", || { let d1 = D(1); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v()).cmp([1u32, 2]); });
    t("deque.map.max", || { let d1 = D(1); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v()).max(); });
    t("own.map.min", || { let d1 = D(1); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).map(|x| x.v()).min(); });
    t("gives.map.rfold", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).rfold(D(60), move |a, x| { tick(); let _ = &d0; a }); });
    t("deque.map.rfind", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).rfind(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("own.map.revfor", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).rev().for_each(move |x| { tick(); let _ = &d0; }); });
    t("gives.map.rposition", || { let d1 = D(1); let d0 = D(0); gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).rposition(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("deque.map.mutfor", || { let d1 = D(1); let d0 = D(0); { let mut it = VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }); it.by_ref().for_each(move |x| { tick(); let _ = &d0; }); print!("| "); } });
    t("own.map.letfor", || { let d1 = D(1); let d0 = D(0); { let g = move |x| { tick(); let _ = &d0; }; own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).for_each(g); } });
    t("gives.map.mutg", || { let d1 = D(1); let d0 = D(0); { let mut g = move |x| { tick(); let _ = &d0; }; gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).for_each(&mut g); print!("| "); } });
    t("deque.map.boxg", || { let d1 = D(1); let d0 = D(0); { let g: Box<dyn FnMut(_)> = Box::new(move |x| { tick(); let _ = &d0; }); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).for_each(g); } });
    t("own.map.maxkey0", || { let d1 = D(1); let d0 = D(0); own(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }).max_by_key(move |x| { let _ = &d0; x.v() }); });
    t("gives.map.pass", || { let d1 = D(1); let d0 = D(0); eat(gives(9).map(move |x| { tick(); let _ = &d1; x.v() + 1 }), move |x| { tick(); let _ = &d0; }); });
    t("deque.map.then", || { let d1 = D(1); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).for_each(drop); print!("after "); });
    t("empty.fuse.peeked.fold", || { let d0 = D(0); { let mut p = std::iter::empty::<u32>().fuse().peekable(); p.peek(); p }.fold(D(60), move |a, x| { tick(); let _ = &d0; a }); });
    t("from_fn.enumerate.filter_map.Vec", || { let d2 = D(2); { let d = D(8); let mut n = 3; std::iter::from_fn(move || { tick(); let _ = &d; if n == 0 { None } else { n -= 1; Some(n) } }) }.enumerate().map(|(i, x)| x).filter_map(move |x| { tick(); let _ = &d2; if x.v() % 2 == 1 { Some(x.v()) } else { None } }).collect::<Vec<_>>(); });
    t("vec.peekable.box.HashMap", || { Box::new(vec![D(21), D(22), D(23)].into_iter().peekable()).map(|x| (x.v() / 1000, x)).collect::<HashMap<_, _>>().len(); });
    t("set.started.keep.eq", || { let d2 = D(2); let d0 = D(0); { let mut p = BTreeSet::from([1u32, 2, 3]).into_iter(); p.next(); p }.filter_map(move |x| { tick(); let _ = &d2; Some(x) }).map(|x| x.v()).eq(own(6).map(move |x| { tick(); let _ = &d0; x })); });
    t("dyn.flat_deep.find_map", || { let d2 = D(2); let d0 = D(0); (Box::new(own(9)) as Box<dyn Iterator<Item = u32>>).flat_map(move |x| { tick(); let _ = &d2; let e = D(52); Own { n: 2, d: x.v() }.map(move |y| { tick(); let _ = &e; y }) }).find_map(move |x| { tick(); let _ = &d0; None::<u32> }); });
    t("empty.flat_map.chain.Vec", || { let d1 = D(1); let d2 = D(2); std::iter::empty::<u32>().flat_map(move |x| { tick(); let _ = &d1; Own { n: 1, d: x.v() } }).map(|x| x.v()).chain(own(7).map(move |x| { tick(); let _ = &d2; x })).collect::<Vec<_>>(); });
    t("arr.skip_while.intoref.last", || { let d1 = D(1); [D(21), D(22), D(23)].into_iter().skip_while(move |x| { tick(); let _ = &d1; x.v() % 3 == 2 }).last(); });
    t("range.BoxS", || { (0..3u32).collect::<Box<[_]>>(); });
    t("vecu.scan.scan.Result", || { let d1 = D(1); let d2 = D(2); vec![0u32, 1, 2].into_iter().scan(D(31), move |s, x| { tick(); let _ = &d1; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).scan(D(32), move |s, x| { tick(); let _ = &d2; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).map(|x| if x.v() == 2 { Err(1) } else { Ok(x) }).collect::<Result<Vec<_>, i32>>().is_ok(); });
    t("vecu.flat_map.flat_vec.all", || { let d1 = D(1); let d2 = D(2); let d0 = D(0); vec![0u32, 1, 2].into_iter().flat_map(move |x| { tick(); let _ = &d1; Own { n: 1, d: x.v() } }).flat_map(move |x| { tick(); let _ = &d2; vec![x] }).all(move |x| { tick(); let _ = &d0; true }); });
    t("deque.map.peekable.find_map", || { let d1 = D(1); let d0 = D(0); VecDeque::from([D(21), D(22), D(23)]).into_iter().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).peekable().find_map(move |x| { tick(); let _ = &d0; None::<u32> }); });
    t("opt.skip.max", || { Some(D(21)).into_iter().skip(1).map(|x| x.v()).max(); });
    t("opt.inspect.skip.unzip", || { let d1 = D(1); Some(D(21)).into_iter().inspect(move |x| { tick(); let _ = &d1; }).skip(1).map(|x| (x.v(), x)).unzip::<_, _, Vec<_>, Vec<_>>(); });
    t("deque.box.skip9.VecDeque", || { Box::new(VecDeque::from([D(21), D(22), D(23)]).into_iter()).skip(9).collect::<VecDeque<_>>(); });
    t("succ.box.flat_map.max_by", || { let d2 = D(2); let d0 = D(0); Box::new({ let d = D(8); std::iter::successors(Some(1u32), move |n| { tick(); let _ = &d; if *n > 3 { None } else { Some(n + 1) } }) }).flat_map(move |x| { tick(); let _ = &d2; Own { n: 1, d: x.v() } }).max_by(move |a, x| { tick(); let _ = &d0; a.v().cmp(&x.v()) }); });
    t("empty.map.fuse.find", || { let d1 = D(1); let d0 = D(0); std::iter::empty::<u32>().map(move |x| { tick(); let _ = &d1; x.v() + 1 }).fuse().find(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("own.startedb.zip.any", || { let d2 = D(2); let d0 = D(0); { let mut p = own(9); p.next_back(); p }.zip(own(7).map(move |x| { tick(); let _ = &d2; x })).map(|(a, b)| a).any(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("set.intoref.reduce", || { let d0 = D(0); BTreeSet::from([1u32, 2, 3]).into_iter().reduce(move |a, x| { tick(); let _ = &d0; a }); });
    t("slice.flat_vec.take_while.maxkey0", || { let d1 = D(1); let d2 = D(2); let d0 = D(0); [0u32, 1, 2].iter().flat_map(move |x| { tick(); let _ = &d1; vec![x] }).take_while(move |x| { tick(); let _ = &d2; x.v() % 3 != 1 }).max_by_key(move |x| { let _ = &d0; x.v() }); });
    t("dyn.cycle.fuse.for", || { let d1 = D(1); for x in (Box::new(own(9)) as Box<dyn Iterator<Item = u32>>).map(|x| x.v()).chain(std::iter::once_with(move || { let _ = &d1; 5u32 })).fuse() { tick(); if x.v() == 1 { break; } } });
    t("once.peeked.rev.pass", || { let d0 = D(0); eat({ let mut p = std::iter::once(D(21)).peekable(); p.peek(); p }.rev(), move |x| { tick(); let _ = &d0; }); });
    t("from_fn.keep.peekable.Result", || { let d1 = D(1); { let d = D(8); let mut n = 3; std::iter::from_fn(move || { tick(); let _ = &d; if n == 0 { None } else { n -= 1; Some(n) } }) }.filter_map(move |x| { tick(); let _ = &d1; Some(x) }).peekable().map(|x| if x.v() == 2 { Err(1) } else { Ok(x) }).collect::<Result<Vec<_>, i32>>().is_ok(); });
    t("gives.by_ref.mapD.BoxS", || { let d2 = D(2); gives(9).by_ref().map(move |x| { tick(); let _ = &d2; D(x.v() + 40) }).collect::<Box<[_]>>(); });
    t("opt.cloned.peekable.sum", || { Some(D(21)).into_iter().map(|x| x.v()).collect::<Vec<_>>().iter().cloned().peekable().map(|x| x.v()).sum::<u32>(); });
    t("opt.take.started.max_by_keyD", || { let d0 = D(0); { let mut p = Some(D(21)).into_iter().take(2); p.next(); p }.max_by_key(move |x| { tick(); let _ = &d0; K(x.v(), D(x.v() + 70)) }).is_some(); });
    t("deque.skip9.skip.VecDeque", || { VecDeque::from([D(21), D(22), D(23)]).into_iter().skip(9).skip(1).collect::<VecDeque<_>>(); });
    t("arr.map_while.skip.is_sorted_by", || { let d1 = D(1); let d0 = D(0); [D(21), D(22), D(23)].into_iter().map_while(move |x| { tick(); let _ = &d1; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).skip(1).is_sorted_by(move |a, b| { tick(); let _ = &d0; true }); });
    t("slice.filter_map.mapD.max", || { let d1 = D(1); let d2 = D(2); [0u32, 1, 2].iter().filter_map(move |x| { tick(); let _ = &d1; if x.v() % 2 == 1 { Some(x.v()) } else { None } }).map(move |x| { tick(); let _ = &d2; D(x.v() + 40) }).map(|x| x.v()).max(); });
    t("drain.chain2.filter.HashMap", || { let d1 = D(1); let d2 = D(2); vec![D(21), D(22), D(23)].drain(..).map(|x| x.v()).chain({ let e = D(51); (0..2u32).filter(move |x| { tick(); let _ = (&d1, &e); true }) }).filter(move |x| { tick(); let _ = &d2; x.v() % 2 == 1 }).map(|x| (x.v() / 1000, x)).collect::<HashMap<_, _>>().len(); });
    t("once.rev.cycle.rfind", || { let d2 = D(2); let d0 = D(0); std::iter::once(D(21)).rev().map(|x| x.v()).chain(std::iter::once_with(move || { let _ = &d2; 5u32 })).rfind(move |x| { tick(); let _ = &d0; x.v() == 1 }); });
    t("gives.dyn.step_by.BoxS", || { dynamic(gives(9)).step_by(2).collect::<Box<[_]>>(); });
    t("range.skip_while.zip.partition", || { let d1 = D(1); let d2 = D(2); let d0 = D(0); (0..3u32).skip_while(move |x| { tick(); let _ = &d1; x.v() % 3 == 2 }).zip(own(7).map(move |x| { tick(); let _ = &d2; x })).map(|(a, b)| a).partition::<Vec<_>, _>(move |x| { tick(); let _ = &d0; x.v() % 2 == 0 }); });
    t("slice.by_ref.peekable.sum", || { [0u32, 1, 2].iter().by_ref().peekable().map(|x| x.v()).sum::<u32>(); });
    t("gives.zip.take9.sum", || { let d1 = D(1); gives(9).zip(own(7).map(move |x| { tick(); let _ = &d1; x })).map(|(a, b)| a).take(9).map(|x| x.v()).sum::<u32>(); });
    t("from_fn.scan.peeked.try_for_each", || { let d1 = D(1); let d0 = D(0); { let mut p = { let d = D(8); let mut n = 3; std::iter::from_fn(move || { tick(); let _ = &d; if n == 0 { None } else { n -= 1; Some(n) } }) }.scan(D(31), move |s, x| { tick(); let _ = &d1; s.0 += 0; if x.v() % 3 == 1 { None } else { Some(x.v()) } }).peekable(); p.peek(); p }.try_for_each(move |x| { tick(); let _ = &d0; Some(()) }); });
    t("succ.skip9.box.String", || { Box::new({ let d = D(8); std::iter::successors(Some(1u32), move |n| { tick(); let _ = &d; if *n > 3 { None } else { Some(n + 1) } }) }.skip(9)).map(|x| x.v().to_string()).collect::<String>(); });
    t("deque.box.chain2.sum", || { let d2 = D(2); Box::new(VecDeque::from([D(21), D(22), D(23)]).into_iter()).map(|x| x.v()).chain({ let e = D(52); (0..2u32).filter(move |x| { tick(); let _ = (&d2, &e); true }) }).map(|x| x.v()).sum::<u32>(); });
}
