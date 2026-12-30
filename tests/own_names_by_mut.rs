// Whose method is `x.name()`, if std has one of that name too, for this type or for others, and the trait of the program's
// takes `&mut self`? Those that are the program's are printed. The names are those that were once taken for the wrong one,
// and what comes up most.
#![allow(warnings)]
use std::alloc::Layout;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::*;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader};
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::num::NonZeroU8;
use std::path::*;
use std::process::{Command, ExitStatus, Stdio};
use std::rc::Rc;
use std::sync::atomic::AtomicI32;
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::thread;
use std::time::*;

macro_rules! ask {
    ($t:ty = $v:expr; $($name:ident)*) => {
        print!("{}:", stringify!($t));
        $({
            trait Own {
                fn $name(&mut self) where Self: Sized {
                    print!(" {}", stringify!($name));
                }
            }
            impl Own for $t {}
            let mut x: $t = $v;
            let _ = x.$name();
        })*
        println!();
    };
}

fn main() {
    ask! { Vec<u8> = vec![1u8];
        deref deref_mut borrow borrow_mut clone to_string to_owned into_iter allocator into_flattened into_parts
        into_parts_with_allocator into_raw_parts into_raw_parts_with_allocator spare_capacity_mut }
    ask! { Vec<String> = vec![String::new()];
        deref deref_mut borrow borrow_mut clone to_string to_owned into_iter allocator into_flattened into_parts
        into_parts_with_allocator into_raw_parts into_raw_parts_with_allocator spare_capacity_mut }
    ask! { String = String::from("a");
        deref deref_mut borrow borrow_mut clone to_string to_owned into_iter as_bytes as_str into_boxed_str into_bytes write_char
        write_fmt write_str }
    ask! { &'static str = "a";
        as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter as_str }
    ask! { i32 = 5i32;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter unchecked_funnel_shl
        unchecked_funnel_shr }
    ask! { u8 = 5u8;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter is_utf8_char_boundary }
    ask! { u64 = 5u64;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { f64 = 1.5f64;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { char = 'a';
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { bool = true;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Option<i32> = Some(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter as_deref as_deref_mut as_pin_mut
        as_pin_ref }
    ask! { Result<i32, String> = Ok(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter as_deref as_deref_mut }
    ask! { HashMap<i32, i32> = HashMap::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { BTreeMap<i32, i32> = BTreeMap::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { HashSet<i32> = HashSet::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { BTreeSet<i32> = BTreeSet::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { VecDeque<i32> = VecDeque::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter capacity shrink_to_fit }
    ask! { LinkedList<i32> = LinkedList::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { BinaryHeap<i32> = BinaryHeap::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Rc<i32> = Rc::new(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter downcast }
    ask! { Arc<String> = Arc::new(String::new());
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Box<i32> = Box::new(1);
        as_ref deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Cell<i32> = Cell::new(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { RefCell<i32> = RefCell::new(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Mutex<i32> = Mutex::new(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { RwLock<i32> = RwLock::new(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { std::vec::IntoIter<i32> = vec![1].into_iter();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter allocator as_mut_slice as_slice
        is_partitioned iter }
    ask! { std::ops::Range<i32> = 0..3;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter count cycle end_bound enumerate fuse
        is_sorted last len max min peekable rev size_hint start_bound }
    ask! { PathBuf = PathBuf::from("a");
        as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter replace_name }
    ask! { &'static Path = Path::new("a");
        as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { OsString = OsString::from("a");
        as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { File = File::open("/dev/null").unwrap();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter move_to }
    ask! { fs::Metadata = fs::metadata("/").unwrap();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { OpenOptions = OpenOptions::new();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Duration = Duration::from_secs(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Instant = Instant::now();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { SystemTime = SystemTime::now();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Command = Command::new("a");
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter argv changes checked show streams }
    ask! { Stdio = Stdio::null();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { ExitStatus = ExitStatus::default();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Ipv4Addr = Ipv4Addr::LOCALHOST;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { SocketAddr = "1.2.3.4:5".parse::<SocketAddr>().unwrap();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { io::Error = io::Error::other("x");
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter is_interrupted }
    ask! { [i32; 3] = [1, 2, 3];
        as_ref deref deref_mut borrow borrow_mut clone to_string to_owned into_iter as_mut_slice as_slice }
    ask! { (i32, u8) = (1, 2);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Ordering = Ordering::Less;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { thread::Thread = thread::current();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { mpsc::Sender<i32> = mpsc::channel().0;
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { AtomicI32 = AtomicI32::new(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter fetch_not }
    ask! { NonZeroU8 = NonZeroU8::new(1).unwrap();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter abs cast_unsigned checked_abs
        checked_neg is_negative is_positive overflowing_abs overflowing_neg saturating_abs saturating_neg unsigned_abs wrapping_abs
        wrapping_neg }
    ask! { std::num::Wrapping<i32> = std::num::Wrapping(1);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Cow<'static, str> = Cow::Borrowed("a");
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { io::Cursor<Vec<u8>> = io::Cursor::new(vec![1]);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { BufReader<&'static [u8]> = BufReader::new(&b"a"[..]);
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter discard_buffer }
    ask! { std::process::Output = std::process::Output { status: ExitStatus::default(), stdout: vec![], stderr: vec![] };
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { Layout = Layout::new::<i32>();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter padding_needed_for }
    ask! { std::any::TypeId = std::any::TypeId::of::<i32>();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter }
    ask! { std::char::ToUppercase = 'a'.to_uppercase();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter is_partitioned iter }
    ask! { std::str::Chars<'static> = "ab".chars();
        as_ref as_mut deref deref_mut borrow borrow_mut clone to_string to_owned into_iter as_str is_partitioned iter len }
}
