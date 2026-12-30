// The default of what std has one for.
use std::cell::*; use std::rc::*; use std::sync::*; use std::collections::*; use std::num::*; use std::cmp::Reverse; use std::fmt::Debug; use std::time::Duration; use std::borrow::Cow;
#[derive(Default, Debug)] struct U; #[derive(Default, Debug)] enum K { #[default] A, #[allow(dead_code)] B(i32) }
fn d<T: Default + Debug>() -> String { format!("{:?}", T::default()) }
fn main() {
    println!("{}", d::<OnceCell<i32>>());
    println!("{}", d::<OnceLock<i32>>());
    println!("{}", d::<Wrapping<i32>>());
    println!("{}", d::<Saturating<i32>>());
    println!("{}", d::<Reverse<i32>>());
    println!("{}", d::<Rc<str>>());
    println!("{}", d::<Rc<[u8]>>());
    println!("{}", d::<Box<[u8]>>());
    println!("{}", d::<Box<str>>());
    println!("{}", d::<Arc<str>>());
    println!("{}", d::<Duration>());
    println!("{}", d::<Cow<'static, str>>());
    println!("{}", d::<(u8, String, (char, bool))>());
    println!("{}", d::<[Option<U>; 3]>());
    println!("{}", d::<LinkedList<K>>());
    println!("{}", d::<VecDeque<K>>());
    println!("{}", d::<std::ops::Range<u8>>());
    println!("{}", d::<std::marker::PhantomData<u8>>());
    println!("{}", d::<std::sync::atomic::AtomicU8>());
    println!("{}", d::<std::path::PathBuf>());
    println!("{}", d::<std::ffi::OsString>());
    println!("{}", d::<Mutex<K>>());
    println!("{}", d::<RwLock<K>>());
    println!("{}", d::<Condvar>());
    println!("{}", d::<std::sync::Weak<u8>>());
    println!("{}", d::<&[u8]>());
    println!("{}", d::<&str>());
    println!("{}", d::<Box<K>>());
    println!("{}", d::<Rc<RefCell<Vec<K>>>>());
    println!("{}", d::<std::pin::Pin<Box<u8>>>());
    println!("{}", d::<std::process::ExitCode>().is_empty());
    println!("{}", d::<std::mem::ManuallyDrop<u8>>());
    println!("{}", d::<std::ffi::CString>());
    println!("{}", d::<BinaryHeap<u8>>());
    println!("{}", d::<BTreeSet<u8>>());
    println!("{}", d::<HashSet<u8>>());
}
