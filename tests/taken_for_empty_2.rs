#![allow(warnings)]
// The same as in taken_for_empty, over the ways through a function: conditions, assignments, panics.
struct S(&'static str);
impl Drop for S { fn drop(&mut self) { print!("{} ", self.0); } }
enum E { Two(S, S), One(S), No }
fn two() { let mut foo = E::No; let p: *mut _ = &mut foo; match foo { E::No => (), _ => return }
  unsafe { std::ptr::write(p, E::Two(S("a"), S("b"))); }
  match foo { E::Two(_x, _) => {} _ => {} } }
fn two_deep() { let mut foo = None; let p: *mut Option<E> = &mut foo; match foo { None => (), _ => return }
  unsafe { std::ptr::write(p, Some(E::Two(S("a"), S("b")))); }
  match foo { Some(E::Two(_x, _)) => {} _ => {} } }
fn cond(c: bool) { let mut foo = None; let p: *mut _ = &mut foo; match foo { None => (), _ => return }
  unsafe { std::ptr::write(p, Some(S("a"))); }
  if c { match foo { Some(_x) => {} _ => {} } } }
fn not_known(c: bool) { let mut foo = None; let p: *mut _ = &mut foo; if c { match foo { None => (), _ => return } }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  match foo { Some((_x, _)) => {} _ => {} } }
fn refill() { let mut foo = Some((S("a"), S("b"))); let p: *mut _ = &mut foo; 
  match foo { Some((_x, _)) => {} _ => {} }
  unsafe { std::ptr::write(p, Some((S("c"), S("d")))); } }
fn refill_struct() { let mut foo = (S("a"), S("b")); let p: *mut (S, S) = &mut foo; 
  drop(foo.0);
  unsafe { std::ptr::write(p, (S("c"), S("d"))); } }
fn borrowed() { let mut foo = None; let p: *mut _ = &mut foo; match foo { None => (), _ => return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  let q = &mut foo;
  match foo { Some((_x, _)) => {} _ => {} } }
fn iflet() { let mut foo = None; let p: *mut _ = &mut foo; if let Some(_) = foo { return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  if let Some((_x, _)) = foo { print!("in "); } }
fn assigned() { let mut foo = None; let p: *mut _ = &mut foo; if let Some(_) = foo { return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  foo = Some((S("c"), S("d"))); print!("after ");
  if let Some((_x, _)) = foo { print!("in "); } }
fn matches() { let mut foo = None; let p: *mut _ = &mut foo; if matches!(foo, Some(_)) { return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  if let Some((_x, _)) = foo { print!("in "); } }
fn is_some() { let mut foo = None; let p: *mut _ = &mut foo; if foo.is_some() { return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  if let Some((_x, _)) = foo { print!("in "); } }
fn drops_none() { let mut foo: Option<(S, S)> = None; let p: *mut _ = &mut foo; if let Some(_) = foo { return }
  unsafe { *p = Some((S("a"), S("b"))); *p = Some((S("c"), S("d"))); }
  if let Some((_x, _)) = foo { print!("in "); } }
fn panics() { let mut foo: Option<(S, S)> = None; let p: *mut _ = &mut foo; if let Some(_) = foo { return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  if let Some((_x, _)) = foo { print!("in "); panic!() } }
fn panics2() { let mut foo: Option<(S, S)> = None; print!("- "); let p: *mut _ = &mut foo; if let Some(_) = foo { return }
  unsafe { std::ptr::write(p, Some((S("a"), S("b")))); }
  if let Some((_x, _)) = foo { print!("in "); panic!() } }
fn main() {
  std::panic::set_hook(Box::new(|_| {}));
  let t = |n: &str, f: fn()| { print!("{n}: "); let r = std::panic::catch_unwind(f); println!("{}", r.is_err()); };
  t("two", two); t("two_deep", two_deep); t("cond t", || cond(true)); t("cond f", || cond(false)); t("not_known t", || not_known(true)); t("not_known f", || not_known(false));
  t("refill", refill); t("refill_struct", refill_struct); t("borrowed", borrowed); t("iflet", iflet); t("assigned", assigned);
  t("matches", matches); t("is_some", is_some); t("drops_none", drops_none); t("panics", panics); t("panics2", panics2);
}
