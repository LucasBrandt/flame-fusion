#[macro_export] macro_rules! caught {
    ($p:ident) => { { let c = move || { let _x = $p.1; }; size_of_val(&c) } };
}
#[macro_export] macro_rules! caught_body { ($b:expr) => { { let c = move || $b; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_block { ($b:block) => { { let c = move || $b; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_tts { ($($b:tt)*) => { { let c = move || { $($b)* }; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_bars { ($($b:tt)*) => { { let c = $($b)* { let _x = PAIR.1; }; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_head2 { ($p:ident, $($b:tt)*) => { { let c = move $($b)* { let _x = $p.1; }; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_head { ($p:ident, $($b:tt)*) => { { let c = $($b)* { let _x = $p.1; }; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_move { ($p:ident, $m:tt) => { { let c = $m || { let _x = $p.1; }; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_whole { ($c:expr) => { { let c = $c; size_of_val(&c) } }; }
#[macro_export] macro_rules! caught_async { ($p:ident) => { 0 }; }
#[macro_export] macro_rules! each { ($a:expr) => { $a.into_iter().map(kind).next().unwrap() } }
#[macro_export] macro_rules! each_named { ($a:expr, $m:ident) => { $a.$m().map(kind).next().unwrap() } }
#[macro_export] macro_rules! each_args { ($a:expr, $($m:tt)*) => { $a.into_iter $($m)* .map(kind).next().unwrap() } }
#[macro_export] macro_rules! tail { ($e:expr) => { { let _l = Loud("local"); $e } } }
#[macro_export] macro_rules! tail_own { ($e:expr) => { { let _l = Loud("local"); Loud("temporary").len() + $e } } }
#[macro_export] macro_rules! block_of { ($b:block) => { $b } }
#[macro_export] macro_rules! braces { ($($b:tt)*) => { { let _l = Loud("local"); $($b)* } } }
#[macro_export] macro_rules! iflet { ($e:expr) => { if let Some(_) = $e.nothing() { } else { println!("    else"); } } }
#[macro_export] macro_rules! iflet_else { ($e:expr, $b:block) => { if let Some(_) = $e.nothing() { } else $b } }
#[macro_export] macro_rules! iflet_if { ($i:tt $e:expr) => { $i let Some(_) = $e.nothing() { } else { println!("    else"); } } }
#[macro_export] macro_rules! iflet_tail { ($($e:tt)*) => { if let Some(_) = Loud("x").nothing() { } $($e)* } }
#[macro_export] macro_rules! whole { ($e:expr) => { $e } }
#[macro_export] macro_rules! panics { () => { panic!("{{}}") } }
#[macro_export] macro_rules! asserts { ($c:expr) => { assert!($c, "{{}}") } }
#[macro_export] macro_rules! unreaches { () => { unreachable!("{{}}") } }
#[macro_export] macro_rules! panics_text { ($t:expr) => { panic!($t) } }
#[macro_export] macro_rules! panics_lit { ($t:literal) => { panic!($t) } }
#[macro_export] macro_rules! panics_tt { ($($t:tt)*) => { panic!($($t)*) } }
#[macro_export] macro_rules! panics_named { ($p:ident) => { $p!("{{}}") } }
#[macro_export] macro_rules! panics_bang { ($($p:tt)*) => { $($p)*("{{}}") } }
#[macro_export] macro_rules! debug_asserts { () => { debug_assert!(false, "{{}}") } }
#[macro_export] macro_rules! core_panics { () => { core::panic!("{{}}") } }
#[macro_export] macro_rules! global { () => { ::thing::whose() } }
#[macro_export] macro_rules! global_use { () => { { use thing::whose; whose() } } }
#[macro_export] macro_rules! global_use_colons { () => { { use ::thing::whose; whose() } } }
#[macro_export] macro_rules! global_use_first { ($t:ident) => { { use $t::whose; whose() } } }
#[macro_export] macro_rules! global_path { ($($t:tt)*) => { $($t)*() } }
#[macro_export] macro_rules! tries { ($x:expr) => { $x.try_into() } }
#[macro_export] macro_rules! frag { ($e:expr) => { "expr" }; (_) => { "underscore" }; (const {}) => { "const" } }
#[macro_export] macro_rules! frag_pat { ($p:pat) => { "pat" }; ($($t:tt)*) => { "two" } }
#[macro_export] macro_rules! frag_def { ($d:tt) => { macro_rules! kind_of { ($d e:expr) => { "expr" }; (_) => { "underscore" }; (const {}) => { "const" } } } }
#[macro_export] macro_rules! frag_def_kind { ($d:tt $k:ident) => { macro_rules! kind_of_kind { ($d e:$k) => { "expr" }; (_) => { "underscore" }; (const {}) => { "const" } } } }
#[macro_export] macro_rules! define { ($p:ident) => { macro_rules! inner_caught { () => { { let c = move || { let _x = $p.1; }; size_of_val(&c) } } } } }
#[macro_export] macro_rules! define_each { () => { macro_rules! inner_each { () => { [1u8, 2].into_iter().map(kind).next().unwrap() } } } }
#[macro_export] macro_rules! define_panics { () => { macro_rules! inner_panics { () => { panic!("{{}}") } } } }
#[macro_export] macro_rules! via { ($m:ident) => { $m!() } }
#[macro_export] macro_rules! m_if { ($i:tt $($r:tt)*) => { $i $($r)* { println!("    then"); } else { println!("    else"); } } }
#[macro_export] macro_rules! m_if_id { ($i:ident $($r:tt)*) => { $i $($r)* } }
#[macro_export] macro_rules! m_if_seq { ($($r:tt)*) => { $($r)* else { println!("    else"); } } }
#[macro_export] macro_rules! m_if_both { ($i:tt $e:expr, $b:tt, $c:tt) => { $i let Some(_) = $e $b else $c } }
#[macro_export] macro_rules! m_if_end { ($e:expr, $c:tt) => { if let Some(_) = $e { } else $c } }
#[macro_export] macro_rules! m_twice { ($($r:tt)*) => { m_inner!($($r)*) } }
#[macro_export] macro_rules! m_seq { ($($r:tt)*) => { $($r)* } }
#[macro_export] macro_rules! m_tt { ($r:tt) => { $r } }
#[macro_export] macro_rules! m_closure_seq { ($p:ident, $($r:tt)*) => { { let c = $($r)* { let _x = $p.1; }; size_of_val(&c) } } }
#[macro_export] macro_rules! m_closure_expr { ($e:expr) => { { let c = move || $e; size_of_val(&c) } } }
#[macro_export] macro_rules! m_closure_expr_seq { ($($m:tt)*) => { { let c = move || $($m)*; size_of_val(&c) } } }
#[macro_export] macro_rules! m_closure_sum { ($p:ident, $($m:tt)*) => { { let c = move || $p.1 + $($m)*; size_of_val(&c) } } }
#[macro_export] macro_rules! m_closure_ret { ($p:ident, $t:ty) => { { let c = move || -> $t { $p.1 }; size_of_val(&c) } } }
#[macro_export] macro_rules! m_unsafe { ($b:tt) => { unsafe $b } }
#[macro_export] macro_rules! m_unsafe_seq { ($($b:tt)*) => { unsafe $($b)* } }
#[macro_export] macro_rules! m_label { ($b:tt) => { 'a: $b } }
#[macro_export] macro_rules! m_ret { ($t:ty, $($b:tt)*) => { (|| -> $t $($b)*)() } }
#[macro_export] macro_rules! m_fn { ($n:ident $b:tt) => { fn $n() -> usize $b } }
#[macro_export] macro_rules! m_fn_seq { ($n:ident $($b:tt)*) => { fn $n() -> usize { let _l = Loud("local"); $($b)* } } }
#[macro_export] macro_rules! m_define { ($n:ident $($b:tt)*) => { macro_rules! $n { () => { $($b)* } } } }
#[macro_export] macro_rules! m_define_tt { ($n:ident $b:tt) => { macro_rules! $n { () => $b } } }
#[macro_export] macro_rules! m_define_all { ($($b:tt)*) => { $($b)* } }
#[macro_export] macro_rules! m_define_kind { ($d:tt $k:tt) => { macro_rules! kind_tt { ($d e:$k) => { "expr" }; (_) => { "underscore" } } } }
#[macro_export] macro_rules! m_define_kinds { ($d:tt $($k:tt)*) => { macro_rules! kind_seq { ($d e:$($k)*) => { "expr" }; (_) => { "underscore" } } } }
#[macro_export] macro_rules! m_panic { ($p:tt) => { $p!("{{}}") } }
#[macro_export] macro_rules! m_panic_args { ($a:tt) => { panic! $a } }
#[macro_export] macro_rules! m_panic_seq { ($($a:tt)*) => { panic! $($a)* } }
#[macro_export] macro_rules! m_word { (async) => { "async" }; (dyn) => { "dyn" }; (try) => { "try" }; (gen) => { "gen" }; ($i:ident) => { "a name" }; ($($t:tt)*) => { "tokens" } }
#[macro_export] macro_rules! m_show { ($($t:tt)*) => { stringify!($($t)* async dyn await try gen) } }
#[macro_export] macro_rules! m_lits { ($($t:tt)*) => { [$(stringify!($t)),*].len() } }
#[macro_export] macro_rules! p_type { () => { <::thing::Unit>::new() } }
#[macro_export] macro_rules! p_type2 { () => { { type T = ::thing::Unit; T::new() } } }
#[macro_export] macro_rules! p_pat { ($e:expr) => { match $e { ::thing::K => "the crate", _ => "the module" } } }
#[macro_export] macro_rules! p_group { () => { { use thing::{whose, other as o, deep::whose as w}; [whose(), o(), w()] } } }
#[macro_export] macro_rules! p_braces { () => { { use {thing::whose, std::mem::size_of_val}; let _ = size_of_val(&1); whose() } } }
#[macro_export] macro_rules! p_groups { () => { { use ::{thing::whose, std::mem::size_of_val}; let _ = size_of_val(&1); whose() } } }
#[macro_export] macro_rules! p_glob { () => { { use thing::deep::*; whose() } } }
#[macro_export] macro_rules! p_std { () => { { use std::cmp::max; use ::std::cmp::min; max(1, 2) + min(3, 4) + ::std::mem::replace(&mut 5, 6) } } }
#[macro_export] macro_rules! p_only { () => { ::only_here::f() } }
#[macro_export] macro_rules! p_path { ($p:path) => { $p() } }
#[macro_export] macro_rules! p_tt { ($c:tt $n:tt) => { $c $n ::whose() } }
#[macro_export] macro_rules! p_ident { ($n:ident) => { ::$n::whose() } }
#[macro_export] macro_rules! p_colons { ($c:tt) => { $c thing::whose() } }
#[macro_export] macro_rules! p_item { ($n:ident) => { mod $n { use thing::whose; pub fn go() -> &'static str { whose() } pub fn full() -> &'static str { ::thing::whose() } } } }
#[macro_export] macro_rules! p_define { ($n:ident) => { macro_rules! $n { () => { ::thing::whose() } } } }
#[macro_export] macro_rules! p_define_tts { ($n:ident $($b:tt)*) => { macro_rules! $n { () => { $($b)* } } } }
#[macro_export] macro_rules! t_expr { ($a:expr) => { $a.into_iter().map(kind).next().unwrap() } }
#[macro_export] macro_rules! t_nested { ($a:expr) => { $crate::t_nested!(@ $a, into_iter) }; (@ $a:expr, $m:ident) => { $a.$m().map(kind).next().unwrap() } }
#[macro_export] macro_rules! block { ($k:tt) => { { let p = (Loud("a"), Loud("b")); let f = $k move { let _x = &p.1; }; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! block_id { ($k:ident) => { { let p = (Loud("a"), Loud("b")); let f = $k move { let _x = &p.1; }; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! block_seq { ($($k:tt)*) => { { let p = (Loud("a"), Loud("b")); let f = $($k)* { let _x = &p.1; }; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! body { ($p:ident $b:tt) => { { let f = move || $b; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! body_seq { ($p:ident $($b:tt)*) => { { let f = move || $($b)*; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! whole_of { ($($b:tt)*) => { { let f = $($b)*; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! use_it { ($p:ident) => { { let _x = &$p.1; } } }
#[macro_export] macro_rules! use_if { ($p:ident) => { if true { let _x = &$p.1; } } }
#[macro_export] macro_rules! call_in { ($p:ident $c:ident) => { { let f = move || $c!($p); println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! call_seq { ($p:ident $($c:tt)*) => { { let f = move || $($c)*; println!("  made"); drop(f); println!("  end"); } } }
#[macro_export] macro_rules! lead_seq { ($p:ident $($c:tt)*) => { { let f = $($c)* $crate::use_it!($p); println!("  made"); drop(f); println!("  end"); } } }
