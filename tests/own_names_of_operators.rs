#![allow(warnings)]
use std::collections::*;
use std::error::Error;
use std::hash::*;
use std::io::IoSlice;
use std::ops::*;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct E(i32);
impl std::fmt::Display for E { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "E!") } }
impl Error for E {}

// What std's method gives is no Ours, and says nothing.
struct Ours;
impl Drop for Ours { fn drop(&mut self) { print!(" is ours"); } }

macro_rules! ask { ($([$($me:tt)+] $name:ident($($a:expr),*): $t:ty = $v:expr;)*) => {$({
    trait Own { fn $name($($me)+ $(, _: ask!(@any $a))*) -> Ours where Self: Sized { Ours } }
    impl Own for $t {}
    let mut x: $t = $v;
    print!("{} of {} by {}", stringify!($name), stringify!($t), stringify!($($me)+));
    let _ = x.$name($($a),*);
    println!();
})*}; (@any $a:expr) => { impl Sized } }

fn main() {
    let mut h = DefaultHasher::new();
    ask! {
        [&mut self] index(1): Vec<i32> = vec![1, 2];
        [&mut self] index(1): VecDeque<i32> = VecDeque::from([1, 2]);
        [&mut self] index(1): [i32; 2] = [1, 2];
        [&mut self] index(&1): HashMap<i32, i32> = HashMap::from([(1, 2)]);
        [&mut self] index(&1): BTreeMap<i32, i32> = BTreeMap::from([(1, 2)]);
        [&mut self] index(..): String = "ab".to_string();
        [&mut self] index(1): Rc<i32> = Rc::new(1);
        [&mut self] index_mut(1): BTreeMap<i32, i32> = BTreeMap::new();
        [&self] index_mut(1): Vec<i32> = vec![1, 2];
        [self] index(1): Vec<i32> = vec![1, 2];
        [&mut self] hash(&mut h): Vec<i32> = vec![1, 2];
        [&mut self] hash(&mut h): i32 = 1;
        [&mut self] hash(&mut h): f64 = 1.0;
        [&mut self] hash(&mut h): HashMap<i32, i32> = HashMap::new();
        [&mut self] hash(&mut h): BTreeMap<i32, i32> = BTreeMap::new();
        [&mut self] hash(&mut h): E = E(1);
        [self] hash(&mut h): E = E(1);
        [&self] add(1): i32 = 1;
        [&mut self] shl(1): u8 = 1;
        [&self] add("b"): String = "a".to_string();
        [&self] neg(): f64 = 1.0;
        [&self] not(): bool = true;
        [&mut self] sub(1): &'static i32 = &1;
        [&self] add_assign(1): i32 = 1;
        [&mut self] add_assign(1): &'static mut i32 = Box::leak(Box::new(1));
        [&mut self] bitand(&HashSet::new()): HashSet<i32> = HashSet::from([1]);
        [&mut self] sub(&BTreeSet::new()): BTreeSet<i32> = BTreeSet::from([1]);
        [&mut self] into_iter(): &'static [i32] = &[1, 2];
        [&mut self] into_iter(): &'static Vec<i32> = Box::leak(Box::new(vec![1]));
        [&mut self] into_iter(): Box<[u8]> = vec![1].into_boxed_slice();
        [self] into_iter(): Box<[i32]> = vec![1].into_boxed_slice();
        [self] downcast_ref(): Box<dyn std::any::Any> = Box::new(1);
        [&self] as_mut(): std::ptr::NonNull<i32> = std::ptr::NonNull::dangling();
        [&mut self] into_vec(): Box<[i32]> = vec![1].into_boxed_slice();
        [&mut self] into_string(): Box<str> = "ab".into();
        [&mut self] clone(): Box<str> = "ab".into();
        [&mut self] deref(): Box<i32> = Box::new(1);
        [&mut self] deref(): Arc<i32> = Arc::new(1);
        [&mut self] clone(): Arc<i32> = Arc::new(1);
        [&mut self] count(): Box<dyn Iterator<Item = i32>> = Box::new(1..4);
        [&mut self] to_string(): Box<dyn Error> = Box::new(E(1));
        [&mut self] upgrade(): std::sync::Weak<i32> = std::sync::Weak::new();
        [&mut self] upgrade(): std::rc::Weak<i32> = std::rc::Weak::new();
        [&mut self] source(): E = E(1);
        [&mut self] to_string(): E = E(1);
        [&mut self] clone(): IoSlice<'static> = IoSlice::new(b"ab");
        [&mut self] count(): std::str::Utf8Chunks<'static> = b"ab".utf8_chunks();
        [&mut self] to_string(): std::str::EscapeDebug<'static> = "a\n".escape_debug();
        [&mut self] to_string(): std::slice::EscapeAscii<'static> = b"a\n".escape_ascii();
    }
    trait Own { fn source(&mut self) -> &'static str { "ours" } fn to_string(&mut self) -> &'static str { "ours" } fn is(&mut self) -> &'static str { "ours" } fn downcast_ref(&mut self) -> &'static str { "ours" } }
    impl Own for dyn Error {}
    let (mut n, m) = (1, 2.0);
    { trait Own { fn add(&self, _: i32) -> &'static str { "ours" } fn mul(self, _: i32) -> &'static str where Self: Sized { "ours" } } impl Own for i32 {} println!("{}", n.add(4)); }
    { trait Own { fn sub(&mut self, _: f32) -> &'static str { "ours" } } impl Own for f32 {} println!("{}", m.sub(4.0)); }
    let e: &mut (dyn Error + 'static) = &mut E(2);
    println!("{} {} {} {:?}", (*e).source().is_none(), (*e).to_string(), (*e).is::<E>(), (*e).downcast_ref::<E>());
    println!("{}", e.source());
}
