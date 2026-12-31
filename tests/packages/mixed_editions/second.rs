use std::mem::size_of_val;
use std::panic::{catch_unwind, AssertUnwindSafe};
#[allow(dead_code)] pub struct Loud(pub &'static str);
impl Loud { fn len(&self) -> usize { self.0.len() } fn nothing(&self) -> Option<&u8> { None } }
impl Drop for Loud { fn drop(&mut self) { println!("    drop {}", self.0); } }
pub trait Kind { fn kind(self) -> &'static str; }
impl Kind for u8 { fn kind(self) -> &'static str { "value" } }
impl<'a> Kind for &'a u8 { fn kind(self) -> &'static str { "reference" } }
fn kind<T: Kind>(x: T) -> &'static str { x.kind() }
fn said<R>(f: impl FnOnce() -> R) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(_) => "no panic".to_string(),
        Err(e) => match e.downcast::<String>() {
            Ok(s) => format!("String {}", s),
            Err(e) => match e.downcast::<&'static str>() { Ok(s) => format!("str {}", s), Err(_) => "other".to_string() },
        },
    }
}
#[allow(warnings)]
fn with2015() {
    use ::m2015::*;
    m_fn!(whole { let _l = Loud("local"); Loud("temporary").len() });
    m_fn_seq!(part Loud("temporary").len());
    println!("  m2015");
    println!("  if"); m_if!(if let Some(_) = Loud("a").nothing());
    println!("  if id"); m_if_id!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  if seq"); m_if_seq!(if let Some(_) = Loud("a").nothing() { });
    println!("  if both"); m_if_both!(if Loud("a").nothing(), { }, { println!("    else"); });
    println!("  if end"); m_if_end!(Loud("a").nothing(), { println!("    else"); });
    println!("  if all"); m_seq!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  fns {} {}", whole(), part());
    println!("  seq {}", m_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  tt {}", m_tt!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe {}", m_unsafe!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe seq {}", m_unsafe_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  label {}", m_label!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  ret {}", m_ret!(usize, { let _l = Loud("local"); Loud("temporary").len() }));
    let p = ([1u8; 3], 2u8);
    println!("  closures {} {} {} {} {} {}", m_closure_seq!(p, move ||), m_closure_expr!(p.1), m_closure_expr!({ p.1 }), m_closure_expr_seq!(p.1), m_closure_sum!(p, p.1), m_closure_ret!(p, u8));
    m_define!(each_in [1u8, 2].into_iter().map(kind).next().unwrap());
    m_define!(caught_in { let c = move || { let _x = p.1; }; size_of_val(&c) });
    m_define!(tail_in { let _l = Loud("local"); Loud("temporary").len() });
    m_define_tt!(each_tt { [1u8, 2].into_iter().map(kind).next().unwrap() });
    m_define_all!(macro_rules! each_all { () => { [1u8, 2].into_iter().map(kind).next().unwrap() } });
    println!("  defined {} {} {} {}", each_in!(), each_tt!(), each_all!(), said(|| ()));
    println!("  defined tail {}", tail_in!());
    m_define!(panic_in panic!("{{}}"));
    println!("  defined panic {}", said(|| panic_in!()));
    m_define_kind!($ expr); m_define_kinds!($ expr);
    println!("  kinds {} {}", kind_tt!(_), kind_seq!(_));
    println!("  panics {}, {}, {}", said(|| m_panic!(panic)), said(|| m_panic_args!(("{{}}"))), said(|| m_panic_seq!(("{{}}"))));
    println!("  words {} {} {} {} {}", m_word!(async), m_word!(dyn), m_word!(try), m_word!(gen), m_word!(other));
    println!("  shown {}", m_show!(async dyn await try gen));
    println!("  lits {}", m_lits!(c"x" b"y"));
}
#[allow(warnings)]
fn with2018() {
    use ::m2018::*;
    m_fn!(whole { let _l = Loud("local"); Loud("temporary").len() });
    m_fn_seq!(part Loud("temporary").len());
    println!("  m2018");
    println!("  if"); m_if!(if let Some(_) = Loud("a").nothing());
    println!("  if id"); m_if_id!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  if seq"); m_if_seq!(if let Some(_) = Loud("a").nothing() { });
    println!("  if both"); m_if_both!(if Loud("a").nothing(), { }, { println!("    else"); });
    println!("  if end"); m_if_end!(Loud("a").nothing(), { println!("    else"); });
    println!("  if all"); m_seq!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  fns {} {}", whole(), part());
    println!("  seq {}", m_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  tt {}", m_tt!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe {}", m_unsafe!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe seq {}", m_unsafe_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  label {}", m_label!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  ret {}", m_ret!(usize, { let _l = Loud("local"); Loud("temporary").len() }));
    let p = ([1u8; 3], 2u8);
    println!("  closures {} {} {} {} {} {}", m_closure_seq!(p, move ||), m_closure_expr!(p.1), m_closure_expr!({ p.1 }), m_closure_expr_seq!(p.1), m_closure_sum!(p, p.1), m_closure_ret!(p, u8));
    m_define!(each_in [1u8, 2].into_iter().map(kind).next().unwrap());
    m_define!(caught_in { let c = move || { let _x = p.1; }; size_of_val(&c) });
    m_define!(tail_in { let _l = Loud("local"); Loud("temporary").len() });
    m_define_tt!(each_tt { [1u8, 2].into_iter().map(kind).next().unwrap() });
    m_define_all!(macro_rules! each_all { () => { [1u8, 2].into_iter().map(kind).next().unwrap() } });
    println!("  defined {} {} {} {}", each_in!(), each_tt!(), each_all!(), said(|| ()));
    println!("  defined tail {}", tail_in!());
    m_define!(panic_in panic!("{{}}"));
    println!("  defined panic {}", said(|| panic_in!()));
    m_define_kind!($ expr); m_define_kinds!($ expr);
    println!("  kinds {} {}", kind_tt!(_), kind_seq!(_));
    println!("  panics {}, {}, {}", said(|| m_panic!(panic)), said(|| m_panic_args!(("{{}}"))), said(|| m_panic_seq!(("{{}}"))));
    println!("  words {} {} {} {} {}", m_word!(async), m_word!(dyn), m_word!(try), m_word!(gen), m_word!(other));
    println!("  shown {}", m_show!(async dyn await try gen));
    println!("  lits {}", m_lits!(c"x" b"y"));
}
#[allow(warnings)]
fn with2021() {
    use ::m2021::*;
    m_fn!(whole { let _l = Loud("local"); Loud("temporary").len() });
    m_fn_seq!(part Loud("temporary").len());
    println!("  m2021");
    println!("  if"); m_if!(if let Some(_) = Loud("a").nothing());
    println!("  if id"); m_if_id!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  if seq"); m_if_seq!(if let Some(_) = Loud("a").nothing() { });
    println!("  if both"); m_if_both!(if Loud("a").nothing(), { }, { println!("    else"); });
    println!("  if end"); m_if_end!(Loud("a").nothing(), { println!("    else"); });
    println!("  if all"); m_seq!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  fns {} {}", whole(), part());
    println!("  seq {}", m_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  tt {}", m_tt!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe {}", m_unsafe!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe seq {}", m_unsafe_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  label {}", m_label!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  ret {}", m_ret!(usize, { let _l = Loud("local"); Loud("temporary").len() }));
    let p = ([1u8; 3], 2u8);
    println!("  closures {} {} {} {} {} {}", m_closure_seq!(p, move ||), m_closure_expr!(p.1), m_closure_expr!({ p.1 }), m_closure_expr_seq!(p.1), m_closure_sum!(p, p.1), m_closure_ret!(p, u8));
    m_define!(each_in [1u8, 2].into_iter().map(kind).next().unwrap());
    m_define!(caught_in { let c = move || { let _x = p.1; }; size_of_val(&c) });
    m_define!(tail_in { let _l = Loud("local"); Loud("temporary").len() });
    m_define_tt!(each_tt { [1u8, 2].into_iter().map(kind).next().unwrap() });
    m_define_all!(macro_rules! each_all { () => { [1u8, 2].into_iter().map(kind).next().unwrap() } });
    println!("  defined {} {} {} {}", each_in!(), each_tt!(), each_all!(), said(|| ()));
    println!("  defined tail {}", tail_in!());
    m_define!(panic_in panic!("{{}}"));
    println!("  defined panic {}", said(|| panic_in!()));
    m_define_kind!($ expr); m_define_kinds!($ expr);
    println!("  kinds {} {}", kind_tt!(_), kind_seq!(_));
    println!("  panics {}, {}, {}", said(|| m_panic!(panic)), said(|| m_panic_args!(("{{}}"))), said(|| m_panic_seq!(("{{}}"))));
    println!("  words {} {} {} {} {}", m_word!(async), m_word!(dyn), m_word!(try), m_word!(gen), m_word!(other));
    println!("  shown {}", m_show!(async dyn await try gen));
    println!("  lits {}", m_lits!(c"x" b"y"));
}
#[allow(warnings)]
fn with2024() {
    use ::m2024::*;
    m_fn!(whole { let _l = Loud("local"); Loud("temporary").len() });
    m_fn_seq!(part Loud("temporary").len());
    println!("  m2024");
    println!("  if"); m_if!(if let Some(_) = Loud("a").nothing());
    println!("  if id"); m_if_id!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  if seq"); m_if_seq!(if let Some(_) = Loud("a").nothing() { });
    println!("  if both"); m_if_both!(if Loud("a").nothing(), { }, { println!("    else"); });
    println!("  if end"); m_if_end!(Loud("a").nothing(), { println!("    else"); });
    println!("  if all"); m_seq!(if let Some(_) = Loud("a").nothing() { } else { println!("    else"); });
    println!("  fns {} {}", whole(), part());
    println!("  seq {}", m_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  tt {}", m_tt!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe {}", m_unsafe!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  unsafe seq {}", m_unsafe_seq!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  label {}", m_label!({ let _l = Loud("local"); Loud("temporary").len() }));
    println!("  ret {}", m_ret!(usize, { let _l = Loud("local"); Loud("temporary").len() }));
    let p = ([1u8; 3], 2u8);
    println!("  closures {} {} {} {} {} {}", m_closure_seq!(p, move ||), m_closure_expr!(p.1), m_closure_expr!({ p.1 }), m_closure_expr_seq!(p.1), m_closure_sum!(p, p.1), m_closure_ret!(p, u8));
    m_define!(each_in [1u8, 2].into_iter().map(kind).next().unwrap());
    m_define!(caught_in { let c = move || { let _x = p.1; }; size_of_val(&c) });
    m_define!(tail_in { let _l = Loud("local"); Loud("temporary").len() });
    m_define_tt!(each_tt { [1u8, 2].into_iter().map(kind).next().unwrap() });
    m_define_all!(macro_rules! each_all { () => { [1u8, 2].into_iter().map(kind).next().unwrap() } });
    println!("  defined {} {} {} {}", each_in!(), each_tt!(), each_all!(), said(|| ()));
    println!("  defined tail {}", tail_in!());
    m_define!(panic_in panic!("{{}}"));
    println!("  defined panic {}", said(|| panic_in!()));
    m_define_kind!($ expr); m_define_kinds!($ expr);
    println!("  kinds {} {}", kind_tt!(_), kind_seq!(_));
    println!("  panics {}, {}, {}", said(|| m_panic!(panic)), said(|| m_panic_args!(("{{}}"))), said(|| m_panic_seq!(("{{}}"))));
    println!("  words {} {} {} {} {}", m_word!(async), m_word!(dyn), m_word!(try), m_word!(gen), m_word!(other));
    println!("  shown {}", m_show!(async dyn await try gen));
    println!("  lits {}", m_lits!(c"x" b"y"));
}
#[allow(warnings)]
fn own() {
    println!("  into_iter {} {}", IntoIterator::into_iter(vec![1u8, 2].into_boxed_slice()).map(kind).next().unwrap(), IntoIterator::into_iter([1u8, 2]).map(kind).next().unwrap());
    struct S;
    impl S { fn try_into(&self) -> &'static str { "own try_into" } }
    impl std::convert::TryFrom<S> for u8 { type Error = (); fn try_from(_: S) -> Result<u8, ()> { Ok(1) } }
    trait Shown { fn shown(self) -> String; }
    impl Shown for &'static str { fn shown(self) -> String { self.to_string() } }
    impl Shown for Result<u8, ()> { fn shown(self) -> String { "std's".to_string() } }
    println!("  {}", S.try_into().shown());
}
pub fn run() {
    std::panic::set_hook(Box::new(|_| ()));
    own();
    with2015(); with2018(); with2021(); with2024();
    let _ = std::panic::take_hook();
}
