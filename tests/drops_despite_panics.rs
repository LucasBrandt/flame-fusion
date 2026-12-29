// One destructor panics, and all others run nevertheless; or what was to put a list together again is forgotten.
use std::panic::{catch_unwind as c, AssertUnwindSafe as A}; use std::collections::*;
struct D(u32, bool);
impl Drop for D { fn drop(&mut self) { print!("[{}]", self.0); if self.1 && !std::thread::panicking() { panic!("boom {}", self.0); } } }
impl PartialEq for D { fn eq(&self, o: &D) -> bool { self.0 / 10 == o.0 / 10 } }
impl Clone for D { fn clone(&self) -> D { print!("<{}>", self.0); if self.1 { panic!("clone") } D(self.0 + 100, false) } }
fn list(bad: u32, n: u32) -> Vec<D> { (0..n).map(|i| D(i, i == bad)).collect() }
fn show<'a>(what: &str, v: impl IntoIterator<Item = &'a D>) { println!(" {}: {:?}", what, v.into_iter().map(|d| d.0).collect::<Vec<_>>()); }
macro_rules! t { ($name:literal, $v:ident = $make:expr, $e:expr) => { let mut $v = $make; let r = c(A(|| { $e; })); print!(" {}", r.is_err()); show($name, $v.iter()); for d in $v.iter_mut() { d.1 = false; } drop($v); println!(); } }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    t!("drain", v = list(4, 7), v.drain(2..=5));
    t!("drain one", v = list(4, 7), { let mut d = v.drain(1..=5); drop(d.next()); drop(d.next_back()); });
    t!("splice", v = list(3, 7), v.splice(2..5, [D(50, false), D(51, false)]));
    t!("retain", v = list(3, 6), v.retain(|d| d.0 % 2 == 0));
    t!("retain pred", v = list(9, 6), v.retain(|d| if d.0 == 3 { panic!() } else { d.0 % 2 == 0 }));
    t!("truncate", v = list(3, 6), v.truncate(1));
    t!("clear", v = list(3, 6), v.clear());
    t!("dedup", v = list(3, 12), v.dedup());
    t!("extend_from_within", v = list(1, 3), v.extend_from_within(..));
    t!("resize", v = list(1, 3), v.resize(5, D(1, true)));
    t!("resize down", v = list(1, 3), v.resize(0, D(9, false)));
    t!("vd truncate", v = VecDeque::from(list(3, 6)), v.truncate(1));
    t!("vd drain", v = VecDeque::from(list(3, 6)), v.drain(1..5));
    t!("vd retain", v = VecDeque::from(list(3, 6)), v.retain(|d| d.0 % 2 == 0));
    t!("vd clear", v = VecDeque::from(list(3, 6)), v.clear());
    t!("ll clear", v = LinkedList::from_iter(list(3, 6)), v.clear());
    let _ = c(|| { let v = list(1, 4); drop(v.into_iter()) }); println!(" into_iter");
    let _ = c(|| { let v = list(1, 4); let mut i = v.into_iter(); i.next(); }); println!(" into_iter next");
    let _ = c(|| { let v = list(1, 4); drop(v) }); println!(" vec");
    let _ = c(|| { let v = list(1, 4); let _x = D(77, false); let _y = v; }); println!(" scope");
    let _ = c(|| { let v = list(1, 4).into_boxed_slice(); drop(v) }); println!(" box");
    let _ = c(|| { let v = [D(0, false), D(1, true), D(2, false)]; drop(v) }); println!(" array");
    let _ = c(|| { let v = BTreeMap::from([(1, D(0, false)), (2, D(1, true)), (3, D(2, false))]); drop(v) }); println!(" btree");
    let _ = c(|| { let v = (D(0, false), D(1, true), D(2, false)); drop(v) }); println!(" tuple");
    let _ = c(|| { let v: Vec<D> = list(1, 4).into_iter().filter(|d| d.0 > 2).collect(); show("kept", &v); }); println!(" filter");
    let mut v = list(9, 5); std::mem::forget(v.drain(1..3)); show("forget drain", &v); drop(v);
    let mut v = list(9, 5); std::mem::forget(v.splice(1..3, [D(60, false)])); show("forget splice", &v); drop(v); println!();
}
