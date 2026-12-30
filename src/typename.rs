// The names rustc has for types, as any::type_name and PhantomData print them.
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::ast::{con, con1, is_slice, Ty};
use crate::types::HELD;

// Where everything the program declares lives, by the name it goes by in the compiler.
#[derive(Clone, Debug, Default)]
pub struct Homes {
    pub paths: HashMap<String, String>,
    pub lifetimes: HashMap<String, usize>, // how many lifetime parameters a type has
    pub spelled: HashMap<String, Vec<String>>, // for one with a `const C: char` or `const B: bool`, what each parameter is
}

impl Homes {
    // What std itself calls the types of src/std/*.rs; everything else keeps its name.
    fn public<'a>(&'a self, name: &'a str) -> &'a str {
        if name == crate::ast::NEVER {
            return "!";
        }
        match self.paths.get(name) {
            Some(p) if name.starts_with("std::") && p.starts_with("std::") => p,
            _ => name,
        }
    }

    // The path in front of what a method of this impl declares, for an impl in module `here`.
    pub fn of_impl(&self, here: &str, trait_ty: Option<&Ty>, self_ty: &Ty, generics: &[String]) -> String {
        let map: HashMap<String, Ty> = generics.iter().map(|g| (g.clone(), con("_"))).collect();
        let of = full_name(&crate::infer::subst_con(self_ty, &map), self);
        let beside = |t: &Ty| match t {
            Ty::Con(n, _) => self.paths.get(n).and_then(|p| p.rfind("::").map(|i| &p[..i] == here)).unwrap_or(false),
            _ => false,
        };
        match trait_ty {
            Some(tr) => {
                let named = full_name(&crate::infer::subst_con(tr, &map), self);
                if beside(self_ty) || beside(tr) { format!("<{} as {}>", of, named) } else { format!("{}::<impl {} for {}>", here, named, of) }
            }
            None if beside(self_ty) => of,
            None => format!("{}::<impl {}>", here, of),
        }
    }
}

// Where rustc's library declares what goes by these names here; some are told apart by the public
// module. A quote after a name is for a lifetime. What is missing has no name: see `unknown`.
#[rustfmt::skip]
const HOMES: [(&str, &str); 125] = [
    ("alloc::alloc", "Global"),
    ("alloc::borrow", "Cow' ToOwned"),
    ("alloc::boxed", "Box"),
    ("alloc::collections", "TryReserveError"),
    ("alloc::collections::binary_heap", "BinaryHeap"),
    ("alloc::collections::btree::map", "BTreeMap"),
    ("alloc::collections::btree::set", "BTreeSet"),
    ("alloc::collections::linked_list", "LinkedList"),
    ("alloc::collections::vec_deque", "VecDeque"),
    ("alloc::ffi::c_str", "CString FromVecWithNulError IntoStringError NulError"),
    ("alloc::io::buf_read", "BufRead"),
    ("alloc::io::buffered", "IntoInnerError"),
    ("alloc::io::buffered::bufreader", "BufReader"),
    ("alloc::io::buffered::bufwriter", "BufWriter WriterPanicked"),
    ("alloc::io::buffered::linewriter", "LineWriter"),
    ("alloc::io::read", "Read"),
    ("alloc::io::util", "io::Bytes io::Lines io::Split"),
    ("alloc::rcs::arc", "Arc ArcWeak"),
    ("alloc::rcs::rc", "Rc Weak"),
    ("alloc::string", "FromUtf16Error FromUtf8Error String ToString"),
    ("alloc::task", "Wake"),
    ("alloc::vec", "Vec"),
    ("core::alloc", "AllocError Allocator"),
    ("core::alloc::global", "GlobalAlloc"),
    ("core::alloc::layout", "Layout LayoutError"),
    ("core::any", "Any TypeId"),
    ("core::array", "TryFromSliceError"),
    ("core::borrow", "Borrow BorrowMut"),
    ("core::cell", "BorrowError BorrowMutError Cell RefCell UnsafeCell"),
    ("core::cell::lazy", "LazyCell"),
    ("core::cell::once", "OnceCell"),
    ("core::char::convert", "CharTryFromError ParseCharError"),
    ("core::clone", "Clone"),
    ("core::cmp", "Eq Ord Ordering PartialEq PartialOrd Reverse"),
    ("core::convert", "AsMut AsRef From Into TryFrom TryInto"),
    ("core::default", "Default"),
    ("core::error", "Error"),
    ("core::ffi::c_str", "CStr FromBytesUntilNulError FromBytesWithNulError"),
    ("core::fmt", "Alignment Arguments' Binary Debug Display FmtError Formatter' LowerExp LowerHex Octal Pointer UpperExp UpperHex fmt::Write"),
    ("core::fmt::num_buffer", "NumBuffer"),
    ("core::future::future", "Future"),
    ("core::future::into_future", "IntoFuture"),
    ("core::future::pending", "Pending"),
    ("core::future::poll_fn", "PollFn"),
    ("core::future::ready", "Ready"),
    ("core::hash", "BuildHasher BuildHasherDefault Hash Hasher"),
    ("core::hash::sip", "SipHasher"),
    ("core::io::cursor", "io::Cursor"),
    ("core::io::error", "ErrorKind io::Error"),
    ("core::io::io_slice", "IoSlice' IoSliceMut'"),
    ("core::io::seek", "Seek SeekFrom"),
    ("core::io::util", "Sink io::Chain io::Empty io::Repeat io::Take"),
    ("core::io::write", "io::Write"),
    ("core::iter::traits::accum", "Product Sum"),
    ("core::iter::traits::collect", "Extend FromIterator IntoIterator"),
    ("core::iter::traits::double_ended", "DoubleEndedIterator"),
    ("core::iter::traits::exact_size", "ExactSizeIterator"),
    ("core::iter::traits::iterator", "Iterator"),
    ("core::marker", "Copy PhantomData PhantomPinned Send Sync Unpin"),
    ("core::mem", "Discriminant"),
    ("core::mem::drop_guard", "DropGuard"),
    ("core::mem::manually_drop", "ManuallyDrop"),
    ("core::mem::maybe_uninit", "MaybeUninit"),
    ("core::net::ip_addr", "IpAddr Ipv4Addr Ipv6Addr"),
    ("core::net::parser", "AddrParseError"),
    ("core::net::socket_addr", "SocketAddr SocketAddrV4 SocketAddrV6"),
    ("core::num", "FpCategory"),
    ("core::num::error", "IntErrorKind ParseIntError TryFromIntError"),
    ("core::num::float_parse", "ParseFloatError"),
    ("core::num::nonzero", "NonZero"),
    ("core::num::saturating", "Saturating"),
    ("core::num::wrapping", "Wrapping"),
    ("core::ops::arith", "Add AddAssign Div DivAssign Mul MulAssign Neg Rem RemAssign Sub SubAssign"),
    ("core::ops::bit", "BitAnd BitOr BitXor Not Shl Shr"),
    ("core::ops::control_flow", "ControlFlow"),
    ("core::ops::deref", "Deref DerefMut"),
    ("core::ops::drop", "Drop"),
    ("core::ops::index", "Index IndexMut"),
    ("core::ops::range", "Bound Range RangeBounds RangeFrom RangeFull RangeInclusive RangeTo RangeToInclusive"),
    ("core::option", "Option"),
    ("core::panic::location", "Location'"),
    ("core::panic::unwind_safe", "AssertUnwindSafe RefUnwindSafe UnwindSafe"),
    ("core::pin", "Pin"),
    ("core::sync::sync_view", "SyncView"),
    ("core::ptr::non_null", "NonNull"),
    ("core::result", "Result"),
    ("core::slice", "GetDisjointMutError"),
    ("core::str::error", "ParseBoolError Utf8Error"),
    ("core::str::traits", "FromStr"),
    ("core::task::poll", "Poll"),
    ("core::task::wake", "Context' RawWaker RawWakerVTable Waker"),
    ("core::time", "Duration TryFromFloatSecsError"),
    ("std::alloc", "System"),
    ("std::backtrace", "Backtrace BacktraceStatus"),
    ("std::collections::hash::map", "HashMap"),
    ("std::collections::hash::set", "HashSet"),
    ("std::env", "Args ArgsOs JoinPathsError SplitPaths' VarError Vars VarsOs"),
    ("std::ffi::os_str", "OsStr OsString"),
    ("std::fs", "DirBuilder DirEntry File FileTimes FileType Metadata OpenOptions Permissions ReadDir fs::TryLockError"),
    ("std::hash::random", "DefaultHasher RandomState"),
    ("std::io::pipe", "PipeReader PipeWriter"),
    ("std::io::stdio", "Stderr StderrLock' Stdin StdinLock' Stdout StdoutLock'"),
    ("std::net", "Shutdown"),
    ("std::net::socket_addr", "ToSocketAddrs"),
    ("std::net::tcp", "Incoming' TcpListener TcpStream"),
    ("std::net::udp", "UdpSocket"),
    ("std::panic", "PanicHookInfo'"),
    ("std::path", "Ancestors' Component' Components' Path PathBuf Prefix' PrefixComponent' StripPrefixError path::Display' path::Iter'"),
    ("std::process", "Child ChildStderr ChildStdin ChildStdout Command CommandArgs' CommandEnvs' ExitCode ExitStatus Output Stdio Termination"),
    ("std::sync", "WaitTimeoutResult"),
    ("std::sync::barrier", "Barrier BarrierWaitResult"),
    ("std::sync::lazy_lock", "LazyLock"),
    ("std::sync::mpsc", "Receiver RecvError RecvTimeoutError SendError Sender SyncSender TryRecvError TrySendError"),
    ("std::sync::once", "Once OnceState"),
    ("std::sync::once_lock", "OnceLock"),
    ("std::sync::poison", "PoisonError sync::TryLockError"),
    ("std::sync::poison::condvar", "Condvar"),
    ("std::sync::poison::mutex", "Mutex"),
    ("std::sync::poison::rwlock", "RwLock"),
    ("std::thread::id", "ThreadId"),
    ("std::thread::join_handle", "JoinHandle"),
    ("std::thread::local", "AccessError LocalKey"),
    ("std::thread::scoped", "Scope'' ScopedJoinHandle'"),
    ("std::thread::thread", "Thread"),
    ("std::time", "Instant SystemTime SystemTimeError"),
];

fn std_home(name: &str) -> &'static str {
    find_home(name).map(|(home, _)| home).unwrap_or("")
}

// The module, and how many lifetimes the type has.
fn find_home(name: &str) -> Option<(&'static str, usize)> {
    let name = name.trim_start_matches("std::");
    let last = &name[name.rfind("::").map(|i| i + 2).unwrap_or(0)..];
    let table = BY_NAME.get_or_init(|| {
        let mut table = HashMap::new();
        for (home, names) in HOMES {
            for n in names.split(' ') {
                let plain = n.trim_end_matches('\'');
                table.entry(plain).or_insert((home, n.len() - plain.len()));
            }
        }
        table
    });
    table.get(name).or(table.get(last)).copied()
}

// HOMES, turned around.
static BY_NAME: OnceLock<HashMap<&'static str, (&'static str, usize)>> = OnceLock::new();

// A type in here that rustc has a name for and Verneuil does not know it.
pub fn unknown(t: &Ty, homes: &Homes) -> Option<String> {
    match t {
        Ty::Con(n, args) if n == "fnptr" || n == HELD => unknown(&args[0], homes),
        Ty::Con(n, args) => {
            if let Some(name) = n.strip_prefix('=') {
                return args.iter().find_map(|a| unknown(a, homes)).filter(|_| !name.is_empty());
            }
            let plain = ["tuple", "*ptr", "()", "!", "str", "bool", "char", "[]", "Vec", "Array"];
            let own = homes.public(n.strip_prefix("dyn ").unwrap_or(n));
            let named = plain.contains(&own) || own.starts_with('#') || own == "also" || crate::infer::is_int(own) || crate::infer::is_float(own);
            if !named && !homes.paths.contains_key(own) && find_home(own).is_none() { Some(format!("`{}`", own)) } else { args.iter().find_map(|a| unknown(a, homes)) }
        }
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => unknown(x, homes),
        Ty::Fn(args, r) => args.iter().find_map(|a| unknown(a, homes)).or(unknown(r, homes)),
        _ => None,
    }
}

fn list(args: &[Ty], homes: &Homes) -> String {
    args.iter().map(|a| full_name(a, homes)).collect::<Vec<_>>().join(", ")
}

// Is there something in this type that the compiler cannot tell from another? Or, for `names`, that
// it has no name for?
pub fn unclear(t: &Ty, names: bool) -> Option<String> {
    let deeper = |list: &[Ty]| list.iter().find_map(|a| unclear(a, names));
    match t {
        Ty::Con(n, args) => match n.as_str() {
            "*ptr" => Some("a raw pointer (*const and *mut are one type here)".to_string()),
            "closure" => Some("a closure".to_string()),
            "fnitem" => Some("a function".to_string()),
            "dynfn" => Some("a `dyn Fn`".to_string()),
            "Guard" | "Lazy" | "Iter" | "Future" if names => Some(format!("`{}`", crate::infer::show(t))),
            _ if names && n.starts_with("Atomic") => Some(format!("`{}`", n)),
            _ => deeper(args),
        },
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => unclear(x, names),
        Ty::Fn(args, r) => deeper(args).or(unclear(r, names)),
        _ => None,
    }
}

// `homes` has the full path of everything the program declares itself.
pub fn full_name(t: &Ty, homes: &Homes) -> String {
    match t {
        Ty::Con(n, args) if n == "fnptr" => full_name(&args[0], homes),
        Ty::Con(n, args) if n == HELD => full_name(&con1("Box", args[0].clone()), homes),
        Ty::Con(n, args) => {
            if is_slice(t) {
                return format!("[{}]", full_name(&args[0], homes));
            }
            match n.as_str() {
                "tuple" if args.len() == 1 => return format!("({},)", full_name(&args[0], homes)),
                "tuple" => return format!("({})", list(args, homes)),
                "*ptr" => return format!("*mut {}", full_name(&args[0], homes)),
                "Array" => return format!("[{}; {}]", full_name(&args[0], homes), full_name(&args[1], homes)),
                _ => {}
            }
            if n == "also" {
                let more: Vec<String> = args[1..].iter().map(|a| full_name(a, homes).trim_start_matches("dyn ").to_string()).collect();
                return format!("{} + {}", full_name(&args[0], homes), more.join(" + "));
            }
            if args.is_empty() && crate::parser::AUTO.contains(&n.as_str()) && !homes.paths.contains_key(n) {
                return format!("dyn {}::{}", std_home(n), n);
            }
            if let Some(count) = n.strip_prefix('#') {
                return count.to_string();
            }
            if let Some(name) = n.strip_prefix('=') {
                return format!("{} = {}", name, full_name(&args[0], homes));
            }
            let own = n.strip_prefix("dyn ").unwrap_or(n);
            let own = homes.public(own);
            let home = std_home(own);
            let mut path = match homes.paths.get(own) {
                // A type of the program's may have the name of one of std's.
                Some(p) if home.is_empty() || !own.starts_with("std::") && !p.starts_with("std::") => p.clone(),
                _ if home.is_empty() => own.to_string(),
                _ => format!("{}::{}", home, if own == "FmtError" { "Error" } else { if own == "ArcWeak" { "Weak" } else { &own[own.rfind("::").map(|i| i + 2).unwrap_or(0)..] } }),
            };
            if n.starts_with("dyn ") {
                path = format!("dyn {}", path);
            }
            let free = homes.lifetimes.get(own).copied().unwrap_or(find_home(own).map(|(_, n)| n).unwrap_or(0));
            let mut all = vec!["'_".to_string(); free];
            let kinds = homes.spelled.get(own);
            all.extend(args.iter().enumerate().map(|(i, a)| match (kinds.and_then(|k| k.get(i)).map(|k| k.as_str()), a) {
                (Some("bool"), Ty::Con(n, _)) => (n != "#0").to_string(),
                (Some("char"), Ty::Con(n, _)) => format!("{:?}", n[1..].parse().ok().and_then(char::from_u32).unwrap_or('?')),
                _ => full_name(a, homes),
            }));
            if all.is_empty() { path } else { format!("{}<{}>", path, all.join(", ")) }
        }
        Ty::Ref(t) => format!("&{}", full_name(t, homes)),
        Ty::RefMut(t) => format!("&mut {}", full_name(t, homes)),
        Ty::Fn(args, r) if **r == crate::ast::unit() => format!("fn({})", list(args, homes)),
        Ty::Fn(args, r) => format!("fn({}) -> {}", list(args, homes), full_name(r, homes)),
        other => crate::infer::show(other),
    }
}
