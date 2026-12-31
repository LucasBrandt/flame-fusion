// `$a * $b` keeps its operands whole on the way through a procedural macro, unless that takes them out of their stream:
// what is left of the group then is for other macros only, and the parser takes no notice of it.
#![allow(dead_code, unused)]
use same::same;
macro_rules! flat { ($m:ident $a:expr, $b:expr) => { same::$m!($a * $b) } }
macro_rules! deep { ($m:ident $a:expr, $b:expr) => { same::$m!(($a * $b)) } }
macro_rules! deeper { ($m:ident $a:expr, $b:expr) => { same::$m!((($a * $b))) } }
macro_rules! on { ($m:ident $n:ident $a:expr, $b:expr) => { #[same::$m] fn $n() -> i32 { $a * $b } } }
on!(attr f1 1 + 2, 4 - 1);
on!(attr_iter f2 1 + 2, 4 - 1);
on!(attr_walk f3 1 + 2, 4 - 1);
macro_rules! all { ($($m:ident)*) => { $(println!("{} {} {} {}", stringify!($m), flat!($m 1 + 2, 4 - 1), deep!($m 1 + 2, 4 - 1), deeper!($m 1 + 2, 4 - 1));)* } }

macro_rules! two { ($a:expr, $b:expr) => {
    #[same::attr_walk] #[same::attr] fn walked() { println!("{}", $a * $b); }
    #[same::attr] #[same::attr_iter] fn iterated() { println!("{}", $a * $b); }
    same! { fn signs() { println!("{} {} {} {:?} {}", -$a, !$a, $a as i64 * 2, vec![$a; 2], [1, 2, 3][$b - 3]); } }
} }
two!(1 + 2, 4 - 1);

// Types of several tokens, where a constant could be as well.
macro_rules! of_type { ($m:ident $n:ident $t:ty) => { same::$m! { fn $n() {
    println!("{:?} {:?} {}", None.into_iter().collect::<Vec<$t>>(), std::iter::empty::<$t>().next(), std::mem::size_of::<$t>());
} } } }
of_type!(same t1 Vec<i32>);
of_type!(id t2 [u8; 3]);
of_type!(cloned t3 (u8, u16));
of_type!(iter t4 std::num::NonZeroU8);
of_type!(outer t5 &'static str);
fn number<const N: usize>() -> usize { N }

trait T { fn t() -> i32; }
macro_rules! items { ($t:ty, $p:path, $e:expr, $b:block, $s:stmt) => { same! {
    impl $p for $t { fn t() -> i32 { 5 } }
    fn fragments() { $s; println!("{} {} {} {}", <$t as $p>::t(), <$t>::t(), number::<$e>(), number::<$b>()); }
} } }
items!(Vec<i32>, crate::T, 3, { 1 + 2 }, let _a = 1);

struct Refs(String);
struct Entry;
macro_rules! fields {
    ($($name:ident: $field:expr $(=> $ret:ty)?),* $(,)*) => {
        $(same! {
            fn $name(&self) -> Result<fields!(@ret $($ret)?), String> {
                Some($field.to_string()).ok_or_else(|| $field.to_string())$(?.chars().map(|c| Ok(c)).collect::<$ret>())?
            }
            fields!(@set $name => $field, $($ret)?);
        })*
    };
    (@ret) => { String };
    (@ret $ret:ty) => { $ret };
    (@set $name:ident => $field:literal, ) => { same! { fn text(&self, item: Refs) { println!("{} {}", $field, item.0); } } };
    (@set $name:ident => $field:literal, $ty:ty) => { };
}
impl Entry { fields! { title: "title", } }

macro_rules! told { ($a:tt $($r:tt)*) => { stringify!($a) } }
macro_rules! double { ($a:expr) => { $a * 2 } }
macro_rules! nested { ($a:expr) => {
    println!("{} {} {}", same::text!($a), same::shown!($a * 2), same!(same::shown!($a * 2)));
    println!("{} {} {}", same!(stringify!($a * 2)), same::iter!(2 * same::id!($a)), same!(2 * same::id!($a)));
    println!("{} {} {}", same::iter!(told!($a * 2)), same!(double!($a)), same!(told!($a * 2)));
    println!("{} {}", same!({ $a } + 1), same!(if $a == 3 { $a } else { 0 }));
} }

fn main() {
    all!(id cloned iter outer same text);
    println!("{} {}", same::own!(1 + 2), same::own!(1 + 2 * 4));
    println!("{} {} {}", f1(), f2(), f3());
    walked(); iterated(); signs();
    t1(); t2(); t3(); t4(); t5(); fragments();
    println!("{:?}", Entry.title());
    Entry.text(Refs("a".into()));
    nested!(1 + 2);
}
