#![allow(warnings)]
// What gets into a variable through a raw pointer while rustc takes that part of it for empty is not dropped, or only some of it: a pattern
// has asked which variant is in there, or a part has moved away (see src/leaks.rs, and rust-lang/rust#90752).
use std::ptr;
struct S(&'static str);
impl Drop for S { fn drop(&mut self) { print!("~{} ", self.0); } }
enum E { Two(S, S), Deep(Option<(S, S)>), No }
type O = Option<(S, S)>;
fn two(a: &'static str, b: &'static str) -> O { Some((S(a), S(b))) }
impl E {
    fn me(mut self) { let p: *mut E = &mut self; if let E::Deep(Some(_)) = self { return } unsafe { ptr::write(p, E::Deep(two("a", "b"))) } if let E::Deep(Some((_x, _))) = self { print!("in "); } }
}
trait Mine { fn mine(self); }
impl Mine for O { fn mine(mut self) { let p = &raw mut self; if let Some(_) = self { return } unsafe { ptr::write(p, two("a", "b")) } if let Some((_x, _)) = self { print!("in "); } } }
fn param(mut o: O) { let p = &raw mut o; let None = o else { return }; unsafe { ptr::write(p, two("a", "b")) } if let Some((_, _x)) = o { print!("in "); } }
fn boxed() { let mut o: Box<O> = Box::new(None); let p: *mut O = &mut *o; match *o { None => {} _ => return } unsafe { ptr::write(p, two("a", "b")) } if let Some((_x, _)) = *o { print!("in "); } }
fn boxed_assign() { let mut o: Box<O> = Box::new(None); let p: *mut O = &mut *o; match *o { None => {} _ => return } unsafe { ptr::write(p, two("a", "b")) } *o = two("c", "d"); print!("new "); if let Some((_x, _)) = *o { print!("in "); } }
fn closure() { let mut o: O = None; let f = move || { let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, two("a", "b")) } if let Some((_x, _)) = o { print!("in "); } }; f(); }
fn by_ref_closure() { let mut o: O = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, two("a", "b")) } let f = || { if let Some((_x, _)) = o { print!("in "); } }; f(); print!("out "); }
fn closure_mut() { let mut o: O = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, two("a", "b")) } { let mut f = || { o.as_mut().unwrap().0.0 = "z"; }; f(); } if let Some((_x, _)) = o { print!("in "); } }
fn generic<T, U>(t: T, u: U) { let mut o: Option<(T, U)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some((t, u))) } if let Some((_x, _)) = o { print!("in "); } }
trait Num: Copy {} impl Num for i32 {}
fn generic_copy<T: Num, U>(t: T, u: U) { let mut o: Option<(T, U)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some((t, u))) } if let Some((_x, _)) = o { print!("in "); } }
fn generic_ref<T, U>(t: &T, u: U) { let mut o: Option<(&T, U)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some((t, u))) } if let Some((_x, _)) = o { print!("in "); } }
fn generic_tuple<T, U>(t: T, u: U) { let mut o: Option<((T, i32), U)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some(((t, 1), u))) } if let Some((_x, _)) = o { print!("in "); } }
struct W { a: O, b: E, c: S }
fn field() { let mut w = W { a: None, b: E::No, c: S("c") }; let p = &raw mut w.a; if let Some(_) = w.a { return } unsafe { ptr::write(p, two("a", "b")) } if let Some((_x, _)) = w.a { print!("in "); } }
fn field2() { let mut w = W { a: None, b: E::No, c: S("c") }; let p = &raw mut w; if let W { a: None, b: E::No, .. } = w { } else { return } unsafe { ptr::write(p, W { a: two("a", "b"), b: E::Two(S("d"), S("e")), c: S("f") }) } if let W { a: Some((_x, _)), b: E::Two(_, _y), .. } = w { print!("in "); } }
fn unwinding() { struct G; impl Drop for G { fn drop(&mut self) { print!("G["); param(None); print!("] "); } } let _g = G; panic!() }
fn labels() { 'a: for i in 0..3 { let mut o: O = None; let p = &raw mut o; loop { if let Some(_) = o { continue 'a } unsafe { ptr::write(p, two("a", "b")) } if i == 1 { break } if i == 2 { break 'a } if let Some((_x, _)) = o { print!("in "); continue 'a } break; } print!("{i} "); } }
fn nonnull() { let mut o: O = None; let p = ptr::NonNull::from(&mut o); if let Some(_) = o { return } unsafe { p.write(two("a", "b")) } if let Some((_x, _)) = o { print!("in "); } }
fn result() { let mut o: Result<(S, S), S> = Err(S("e")); let p = &raw mut o; if let Ok(_) = o { return } unsafe { ptr::write(p, Ok((S("a"), S("b")))) } match o { Ok((_x, _)) => print!("in "), Err(_e) => {} } }
fn swapped() { let mut o: O = None; let mut q = two("c", "d"); let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::swap(p, &mut q) } if let Some((_x, _)) = o { print!("in "); } }
fn unsized_order(c: bool) { let mut o: [O; 2] = [None, None]; let p = &raw mut o; if let [None, _] = o { } else { return } unsafe { ptr::write(p, [two("a", "b"), two("c", "d")]) } if c { if let [Some((_x, _)), Some((_, _y))] = o { print!("in "); } } }
fn plain() { struct N(i32); let mut o: Option<((N, S), S)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some(((N(1), S("a")), S("b")))) } if let Some(((_n, _), _)) = o { print!("in "); } }
fn plain2() { struct N(i32); let mut o: Option<(N, S)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some((N(1), S("a")))) } if let Some((_n, _)) = o { print!("in "); } }
fn copied() { let mut o: Option<(i32, S)> = None; let p = &raw mut o; if let Some(_) = o { return } unsafe { ptr::write(p, Some((1, S("a")))) } if let Some((_n, _)) = o { print!("in "); } }
fn never(t: i32) { let mut v: O = None; let p = &raw mut v; match v { Some((ref _a, _)) => {} Some((_, _b)) => {} _ => { unsafe { ptr::write(p, two("a", "b")) } if t == 0 { if let Some(ref _a) = v { return } } } } }
fn never_2() { let mut v: O = None; let p = &raw mut v; if let None = v { unsafe { ptr::write(p, two("a", "b")) } return } loop { return } let Some((_a, _)) = v else { return }; }
fn konst() { let mut v: O = None; let p = &raw mut v; if let Some(_) = v { return } unsafe { ptr::write(p, two("a", "b")) } if false { if let Some((_a, _)) = v { print!("in "); } } }
fn konst_2() { const NO: bool = false; let mut v: O = None; let p = &raw mut v; if let Some(_) = v { return } unsafe { ptr::write(p, two("a", "b")) } if NO { if let Some((_a, _)) = v { print!("in "); } } }
fn konst_3() { let mut v: O = None; let p = &raw mut v; if let Some(_) = v { return } unsafe { ptr::write(p, two("a", "b")) } if cfg!(windows) { if let Some((_a, _)) = v { print!("in "); } } }
fn konst_4() { let mut v: O = None; let p = &raw mut v; if let Some(_) = v { return } unsafe { ptr::write(p, two("a", "b")) } while true { return } if let Some((_a, _)) = v { print!("in "); } }
fn konst_5() { let mut v: O = None; let p = &raw mut v; if let Some(_) = v { return } unsafe { ptr::write(p, two("a", "b")) } if true { print!("t "); } else { if let Some((_a, _)) = v { print!("in "); } } }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let t = |n: &str, f: fn()| { print!("{n}: "); let r = std::panic::catch_unwind(f); println!("{}", r.is_err()); };
    t("me", || E::No.me()); t("mine", || None.mine()); t("param", || param(None)); t("param some", || param(two("x", "y"))); t("boxed", boxed); t("boxed_assign", boxed_assign); t("closure", closure);
    t("by_ref_closure", by_ref_closure); t("closure_mut", closure_mut); t("generic", || generic(S("a"), S("b"))); t("generic i32", || generic(1, S("b"))); t("generic String", || generic(String::new(), S("b"))); t("generic_copy", || generic_copy(1, S("b"))); t("generic_ref", || generic_ref(&1, S("b"))); t("generic_tuple", || generic_tuple(1, S("b"))); t("field", field); t("field2", field2); t("unwinding", unwinding); t("labels", labels);
    t("nonnull", nonnull); t("result", result); t("swapped", swapped); t("unsized_order t", || unsized_order(true)); t("unsized_order f", || unsized_order(false)); t("plain", plain); t("konst", konst); t("konst_2", konst_2); t("konst_3", konst_3); t("konst_4", konst_4); t("konst_5", konst_5); t("never", || never(0)); t("never 1", || never(1)); t("never_2", never_2); t("plain2", plain2); t("copied", copied);
}
