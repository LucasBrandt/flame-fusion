// Where in std a RefCell that somebody is changing is found in use, when it is cloned in passing.
use std::cell::RefCell; use std::collections::*; use std::panic::*; use std::rc::Rc; use std::borrow::Cow;
type R = RefCell<u32>;
fn t<X>(name: &str, f: impl FnOnce() -> X) { let r = catch_unwind(AssertUnwindSafe(|| { f(); })); println!("  {} {}", name, r.is_err()); }
fn main() {
    set_hook(Box::new(|i| { let l = i.location().unwrap(); let f = l.file(); println!("{}:{}:{}", f.rsplit("library/").next().unwrap(), l.line(), l.column()); }));
    let x: R = RefCell::new(1); let v: Vec<R> = vec![RefCell::new(1), RefCell::new(2)]; let _g = x.borrow_mut(); let _h = v[1].borrow_mut(); let rx = &x;
    t("clone", || x.clone()); t("vec", || v.clone());
    t("cloned collect", || v.iter().cloned().collect::<Vec<_>>());
    t("cloned count", || v.iter().cloned().count());
    t("cloned for", || for y in v.iter().cloned() { drop(y); });
    t("cloned next", || { let mut i = v.iter().cloned(); i.next(); i.next(); });
    t("cloned next_back", || v.iter().cloned().next_back());
    t("cloned nth", || v.iter().cloned().nth(1));
    t("cloned last", || v.iter().cloned().last());
    t("cloned fold", || v.iter().cloned().fold(0, |a, b| a + *b.borrow()));
    t("cloned map collect", || v.iter().cloned().map(|x| x.into_inner()).collect::<Vec<_>>());
    t("cloned for_each", || v.iter().cloned().for_each(drop));
    t("cloned sum", || v.iter().cloned().map(|x| x.into_inner()).sum::<u32>());
    t("cloned rev", || v.iter().cloned().rev().collect::<Vec<_>>());
    t("rev cloned", || v.iter().rev().cloned().collect::<Vec<_>>());
    t("filter cloned", || v.iter().filter(|_| true).cloned().collect::<Vec<_>>());
    t("cloned filter", || v.iter().cloned().filter(|_| true).collect::<Vec<_>>());
    t("cloned enumerate", || v.iter().cloned().enumerate().collect::<Vec<_>>());
    t("cloned skip", || v.iter().cloned().skip(1).collect::<Vec<_>>());
    t("cloned chain", || v.iter().cloned().chain(None).collect::<Vec<_>>());
    t("cloned zip", || v.iter().cloned().zip(0..2).collect::<Vec<_>>());
    t("cloned find", || v.iter().cloned().find(|_| false));
    t("cloned any", || v.iter().cloned().any(|_| false));
    t("cloned deque", || v.iter().cloned().collect::<VecDeque<_>>());
    t("cloned extend", || { let mut w = vec![]; w.extend(v.iter().cloned()); });
    t("vec!", || vec![x.clone(); 1]);
    t("vec! 2", || vec![Some(rx); 2]);
    t("fill", || { let mut w = [RefCell::new(1), RefCell::new(2)]; w.fill(RefCell::new(3)); });
    t("to_vec", || v.to_vec()); t("to_owned", || v[..].to_owned()); t("Vec::from", || Vec::from(&v[..])); t("extend_from_slice", || { let mut w = vec![]; w.extend_from_slice(&v); });
    t("clone_from cell", || { let mut w = RefCell::new(1); w.clone_from(&x); });
    t("clone_from_slice", || { let mut w = [RefCell::new(1), RefCell::new(5)]; w.clone_from_slice(&v); });
    t("Option cloned", || Some(&x).cloned()); t("get cloned", || v.get(1).cloned()); t("last cloned", || v.last().cloned());
    t("Result cloned", || Ok::<&R, ()>(&x).cloned());
    t("cow", || Cow::Borrowed(&x).into_owned()); t("cow to_mut", || { let mut c = Cow::Borrowed(&x); c.to_mut(); }); t("cow vec", || Cow::Borrowed(&v[..]).into_owned());
    let st = || { let x: R = RefCell::new(7); std::mem::forget(x.borrow_mut()); x };
    t("vec!", || vec![st(); 3]); t("vec! vec", || vec![vec![st()]; 3]); t("vec! opt", || vec![Some(st()); 3]);
    t("resize", || { let mut w = vec![]; w.resize(3, st()); }); t("fill", || { let mut w = [RefCell::new(1), RefCell::new(2)]; w.fill(st()); });
    t("repeat", || std::iter::repeat(st()).next()); t("repeat take", || std::iter::repeat(st()).take(2).collect::<Vec<_>>()); t("repeat_n", || std::iter::repeat_n(st(), 2).next()); t("repeat_n collect", || std::iter::repeat_n(st(), 2).collect::<Vec<_>>());
    t("make_mut", || { let mut a = Rc::new(st()); let _b = a.clone(); Rc::make_mut(&mut a); }); t("unwrap_or_clone", || { let a = Rc::new(st()); let _b = a.clone(); Rc::unwrap_or_clone(a) });
    t("Clone::clone", || Clone::clone(&st())); t("map clone", || [st()].iter().map(Clone::clone).collect::<Vec<_>>()); t("map RefCell::clone", || [st()].iter().map(RefCell::clone).count()); t("map |x|", || [st()].iter().map(|x| x.clone()).count());
    t("values cloned", || BTreeMap::from([(1, st())]).values().cloned().collect::<Vec<_>>()); t("deque iter cloned", || VecDeque::from([st()]).iter().cloned().collect::<Vec<_>>());
    t("iter cloned vec", || [vec![st()]].iter().cloned().count()); t("iter cloned opt", || [Some(st())].iter().cloned().count()); t("iter cloned tuple", || [(1, st())].iter().cloned().collect::<Vec<_>>());
    t("option cloned vec", || Some(&vec![st()]).cloned()); t("generic", || dup(&st())); t("generic vec", || dup(&vec![st()]));
    t("unzip", || [st()].iter().cloned().map(|x| (x, 1)).unzip::<_, _, Vec<_>, Vec<_>>()); t("partition", || [st()].iter().cloned().partition::<Vec<_>, _>(|_| true)); t("max_by_key", || [st()].iter().cloned().max_by_key(|_| 1)); t("position", || [st()].iter().cloned().position(|_| true)); t("peekable", || [st()].iter().cloned().peekable().peek().is_some()); t("all", || [st()].iter().cloned().all(|_| true)); t("reduce", || [st()].iter().cloned().reduce(|a, _| a)); t("flat_map", || [1].iter().flat_map(|_| [st()].iter().cloned().collect::<Vec<_>>()).count()); t("step_by", || [st()].iter().cloned().step_by(1).count()); t("set", || [Some(1)].iter().cloned().collect::<HashSet<_>>()); t("array map", || [&st()].map(|x| x.clone())); t("array each_ref", || [st()].each_ref().map(Clone::clone)); t("from_fn", || { let s = st(); std::array::from_fn::<_, 2, _>(|_| s.clone()) });
}
fn dup<T: Clone>(x: &T) -> T { x.clone() }
