// What closures take along, and when that is dropped: what dev/fuzz closures found.
#![allow(warnings)]
use std::{cell::{Cell, RefCell}, fmt::Debug, panic, rc::Rc};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn t(s: &str) { print!("{s};"); N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!!"); panic!("tick") } }) }
fn show<T: Debug>(x: T) { print!("{x:?} "); t("") }
#[derive(Debug, PartialEq)] struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
impl Clone for D { fn clone(&self) -> D { t("cl"); D(self.0 + 100) } }
#[derive(Debug, Clone, Copy, PartialEq)] struct P { x: i32, y: (i32, i32), z: [i32; 2] }
#[derive(Debug, Clone)] struct T { a: i32, d: D, p: P }
#[derive(Debug, Clone)] struct S { n: i32, d: D, p: P, v: Vec<i32>, t: (i32, D), s: String, o: Option<D>, b: Box<T>, _n: i32 }
#[derive(Debug)] struct L { d: D, n: i32, p: P } impl Drop for L { fn drop(&mut self) { print!("~L{} ", self.n); } }
#[derive(Debug, Clone)] enum E { One(D, i32), Two { d: D, n: i32 } }
#[derive(Debug, Clone)] enum U { Only(D, i32) }
fn mp(n: i32) -> P { P { x: n, y: (n + 1, n + 2), z: [n + 3, n + 4] } }
fn mt(n: i32) -> T { T { a: n, d: D(n + 1), p: mp(n + 2) } }
fn ms(n: i32) -> S { S { n, d: D(n + 1), p: mp(n + 2), v: vec![n, n + 1], t: (n + 3, D(n + 4)), s: format!("s{n}"), o: Some(D(n + 5)), b: Box::new(mt(n + 6)), _n: -n } }
struct H<F> { f: F, d: D }
impl<F: Fn(i32) -> R, R> H<F> { fn go(&self) -> R { (self.f)(self.d.0) } }
struct HB<'a, R> { d: D, f: Box<dyn FnMut(i32) -> R + 'a>, e: D }
impl<R> HB<'_, R> { fn go(&mut self) -> R { self.d.0 += 1; (self.f)(self.d.0) } }
fn by_ref<R>(f: &dyn Fn(i32) -> R) -> R { t("br"); f(1) }
fn by_mut<R>(f: &mut dyn FnMut(i32) -> R) -> R { t("bm"); f(1) }
fn gen_ref<R>(f: impl Fn(i32) -> R) -> R { let _d = D(900); f(2); f(3) }
fn gen_mut<R, F: FnMut(i32) -> R>(mut f: F) -> R { let _d = D(901); f(2); f(3) }
fn gen_once<R, F: FnOnce(i32) -> R>(f: F) -> R { let _d = D(902); f(4) }
fn boxed<'a, R>(f: impl FnMut(i32) -> R + 'a) -> Box<dyn FnMut(i32) -> R + 'a> { t("bx"); Box::new(f) }
fn wrap<R>(f: impl Fn(i32) -> R) -> impl Fn(i32) -> R { let d = D(903); move |a| { let _x = &d; f(a + 1) } }
fn f0() { let mut v72 = ms(630); let mut f75 = |mut a: i32| { let mut f74 = |_a: i32| v72.s; v72.t.1.0 += 3;}; }
fn f1() { let mut v88 = ms(720); let mut f91h = H { f: move |a: i32| { let _x = v88.t.1; v88.b.p }, d: D(910) }; let H { f, d } = f91h; show(f(3)); }
fn f2() { let mut w18: Vec<Box<dyn Fn(i32) -> Option<D>>> = vec![]; for i in 0..1 { let mut q = ( D(1501)); w18.push(Box::new(move |a: i32| { show(q.0.clone()); let z = [ 1].map(|q| q + i); Some(D(140)) })); } t("end"); }
fn f3() { let mut v33 = ms(300); let mut f37 = move |_: i32| { let P { x, y: ( _), z: [ ..] } = v33.b.p;}; show(gen_mut(&mut f37)); }
fn f4() { let mut v59 = ms(490); let mut f64 = |_: i32| { show(&v59.d); v59.t.1 }; }
fn f5() { let mut v1 = ms(10); show(None::<i32>.map(|a: i32|  v1.t.1)); }
fn f6() { show(Some(4).is_some_and(|x| true).then(move || { let a = 1; {   } })); }
fn f7() { let mut v71 = (500, D(5001)); let mut v72 = String::from("x510"); let mut f74 = move |mut a: i32| { let mut f73: Vec<Box<dyn FnMut(i32) -> ()>> = vec![Box::new(move |a: i32| { show(v72.clone());  })]; show(&v71.1);}; show(f74(5)); }
fn f8() { show(Some(4).is_some_and(|x| true).then(|| { let a = 1; {   } })); }
fn f9() { let mut v40 = D(370); show(std::iter::repeat_with(move || { { show(&v40);} }).take(2).collect::<Vec<_>>()); }
fn f10() { show(Some(3).is_some_and(|x| true).then(move || { let a = 1; {   } })); }
fn f11() { let mut v93o = mt(880); let mut v93 = &mut v93o; let mut f = |_: i32| v93.p.y.1 *= 4; show([1,].into_iter().map(&mut f).collect::<Vec<_>>()); }
fn f12() { let mut v59 = ms(460); let mut e = None; e.get_or_insert_with(move || { let a = 1; { if a % 2 == 0 { } else { if let Some(d) = &mut v59.o { } }  } }); }
fn f13() { let mut v58 = ms(430); show(std::iter::repeat_with(move || v58.b.d.0).take(2).collect::<Vec<_>>()); }
fn f14() { let mut v63 = Some(D(360)); show(std::iter::repeat_with(move || { show(&v63);  }).take(2).collect::<Vec<_>>()); }
fn f15() { let mut v5 = D(50); show(std::iter::repeat_with(move || { { show(&v5);} }).take(2).collect::<Vec<_>>()); }
fn f16() { let mut v4 = 50; let mut f = move |mut a: i32| { if a % 2 == 0 { } else { v4 = 4; }  }; show([1,].into_iter().map(&mut f).collect::<Vec<_>>()); }
fn f17() { let mut f = |mut a: i32| a = a; show([1,].into_iter().map(&mut f).collect::<Vec<_>>()); }
fn f18() { let mut v38 = (300, D(3001)); show(panic::catch_unwind(panic::AssertUnwindSafe(move || { show(&v38.1);  })).is_ok()); }
fn f19() { let mut v92o = mt(690); let mut v92 = &mut v92o; let v93 = 700; t("k"); let mut f = |a: i32| { v92.d.0 *= 2;  }; show([1, 2].into_iter().map(&mut f).collect::<Vec<_>>()); show(&v93); t("end"); }
fn f20() { let v14 = ms(120); let mut f20 = |_: i32| { if v14.b.p.x % 2 == 0 {  } else {  } v14.o }; }
fn f21() { let mut v53 = ms(420); let f55 = move |mut a: i32| { show(&v53.b.a); v53.s }; let f55c = f55.clone(); show(f55c(2)); }
fn f22() { let mut v16 = Rc::new(D(110)); let mut v17 = ms(120); let mut f19 = move |mut a: i32| { let mut f18 = Some(move |_: i32| { show(&v16); v17.b.d }); show(f18.take().unwrap()(1));}; show(gen_once(f19)); }
fn f23() { let mut v108 = mp(870); let mut v109 = E::One(D(880), 5); let v110 = U::Only(D(890), 6); let f112 = move |_: i32| { show(&v110); let _r111 = &v109; let P { .. } = v108;}; let f112c = f112.clone(); }
fn f24() { let mut v29 = ms(240); let mut v30 = mt(250); let mut f34 = |a: i32| { v30.p.y.0 -= v29.b.d.0; v29.o }; }
fn f25() { let mut v69 = ms(540); let mut f72h = H { d: D(911), f: move |_: i32| { let mut f71h = H { d: D(911), f: move |mut a: i32| v69.o }; let H { .. } = f71h; show(&v69.t);} }; let H { f, d } = f72h; show(f(3)); }
fn f26() { let mut v63 = D(570); let mut v65 = E::One(D(590), 5); let mut f72h = H { d: D(911), f: move |mut a: i32| { let _r71 = &v65; v63 } };  show((f72h.f)(2)); }
fn f27() { let mut v110 = ms(1030); let mut f112 = |_a: i32| { v110.o.replace(D(77)); v110.s }; }
fn f28() { let mut v7 = ms(60); show(gen_once(move |_: i32| { if v7.b.p.x % 2 == 0 { } else { v7.d.0 *= 3; }})); }
fn f29() { let mut v91 = ms(700); let mut v93 = E::One(D(720), 5); let mut f99 = Some(move |mut a: i32| { v93 = E::One(D(780), 5); v91.o }); show(f99.take().unwrap()(1)); }
fn f30() { let v94 = ms(630); let mut f96 = |_a: i32| { let P { x, y: ( _), z: [ ..] } = v94.b.p; let (a, b) = v94.t;};  show(f96(8)); }
fn f31() { let mut v54 = E::One(D(440), 5); let mut v56 = ms(460); let mut f63 = move |mut a: i32| { let _ = v56.p.x; let mut f61 = move |a: i32| show(&v54); v56.o;}; }
fn f32() { let v104 = (840, D(8401)); let mut f105 = |_a: i32| { let (a, b) = v104;}; show(f105(6)); }
fn f33() { let mut v78o = ms(740); let mut v78 = &v78o; drop(v78); t("end"); }
fn f34() { let mut v67 = ms(510); let mut f69 = |a: i32| { v67.b.p.x *= 4; v67.o }; let _x = v67.b.p.z; }
fn f35() { let mut v21o = mt(200); let mut v21 = &v21o; let mut f28 = move |a: i32| { drop(v21);};   show(f28(7)); }
fn f36() { let mut v67 = (540, D(5401)); let mut f70 = Some(|a: i32| { let (a, b) = v67;}); show(f70.take().unwrap()(1)); }
fn f37() { let mut v14 = ms(160); let mut f18 = |_a: i32| { v14.d.0 += 3; v14.s }; }
fn f38() { let mut v91 = (680, D(6801)); let mut f94 = |_: i32| { let (a, b) = v91;}; show(f94(6)); }
fn f39() { let mut v83 = ms(600); let f87 = move |a: i32| { match v83.o { Some(_) => t("some"), None => {} } v83.t.1 }; let f87c = f87.clone(); }
fn all(name: &str, f: fn()) { for n in 0..40 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  panic::set_hook(Box::new(|_| {}));
  all("f0", f0);
  all("f1", f1);
  all("f2", f2);
  all("f3", f3);
  all("f4", f4);
  all("f5", f5);
  all("f6", f6);
  all("f7", f7);
  all("f8", f8);
  all("f9", f9);
  all("f10", f10);
  all("f11", f11);
  all("f12", f12);
  all("f13", f13);
  all("f14", f14);
  all("f15", f15);
  all("f16", f16);
  all("f17", f17);
  all("f18", f18);
  all("f19", f19);
  all("f20", f20);
  all("f21", f21);
  all("f22", f22);
  all("f23", f23);
  all("f24", f24);
  all("f25", f25);
  all("f26", f26);
  all("f27", f27);
  all("f28", f28);
  all("f29", f29);
  all("f30", f30);
  all("f31", f31);
  all("f32", f32);
  all("f33", f33);
  all("f34", f34);
  all("f35", f35);
  all("f36", f36);
  all("f37", f37);
  all("f38", f38);
  all("f39", f39);
}
