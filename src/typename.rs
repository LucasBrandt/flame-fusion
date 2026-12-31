// The names rustc has for types, as any::type_name and PhantomData print them.
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::ast::*;
use crate::infer::{has_inside, is_fine, name_in, subst, with_parts, Callee, Cx};
use crate::lifetimes::marked;
use crate::types::HELD;

// Where everything the program declares lives, by the name it goes by in the compiler.
#[derive(Clone, Debug, Default)]
pub struct Homes {
    pub paths: HashMap<String, String>,
    pub lifetimes: HashMap<String, usize>, // how many lifetime parameters a type has
    pub lasting: HashMap<String, Lasting>, // the traits that say themselves how long their objects last
    pub spelled: HashMap<String, Vec<String>>, // for one with a `const C: char` or `const B: bool`, what each parameter is
}

// `trait Tr<'a, 'b>: 'b`: the numbers of the lifetimes that it has to outlast.
#[derive(Clone, Debug, Default)]
pub struct Lasting {
    pub forever: bool, // `'static` is one of them
    pub by: Vec<usize>,
    pub above: Vec<Vec<String>>, // the lifetimes that it gives to the traits above it
}

impl Homes {
    // What std itself calls the types of src/std/*.rs; everything else keeps its name.
    fn public<'a>(&'a self, name: &'a str) -> &'a str {
        if name == crate::ast::NEVER || name == "Infallible" && !self.paths.contains_key(name) {
            return "!";
        }
        match self.paths.get(name) {
            Some(p) if name.starts_with("std::") && p.starts_with("std::") => p,
            _ => name,
        }
    }

    // Of `&[Shape]` or `(u8, Shape)` it is that of Shape.
    fn path_of(&self, t: &Ty) -> Option<&String> {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => self.path_of(x),
            Ty::Con(n, args) if n == "tuple" => args.iter().find_map(|a| self.path_of(a)),
            Ty::Con(n, args) if n == "Array" || n == "*ptr" || is_slice(t) => self.path_of(&args[0]),
            Ty::Con(n, _) => self.paths.get(n.strip_prefix("dyn ").unwrap_or(n)),
            _ => None,
        }
    }

    // How many lifetimes the type of that name has.
    pub fn free_in(&self, name: &str) -> usize {
        let theirs = || if self.own_path(name).is_some() { 0 } else { find_home(name).map_or(0, |(_, n)| n) };
        self.lifetimes.get(name).copied().unwrap_or_else(theirs)
    }

    // Where a type is that std does not have. The program or a crate may call one what std calls one of its own.
    fn own_path(&self, name: &str) -> Option<&String> {
        self.paths.get(name).filter(|p| !name.starts_with("std::") && !p.starts_with("std::"))
    }

    // The path in front of what a method of this impl declares, for an impl in module `here`.
    pub fn of_impl(&self, here: &str, trait_ty: Option<&Ty>, self_ty: &Ty, generics: &[String]) -> String {
        let map: HashMap<String, Ty> = generics.iter().map(|g| (g.clone(), con("_"))).collect();
        let of = full_name(&crate::infer::subst_con(self_ty, &map), self);
        let beside = |t: &Ty| self.path_of(t).and_then(|p| p.rfind("::").map(|i| &p[..i] == here)).unwrap_or(false);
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
    ("alloc::collections::binary_heap", "BinaryHeap PeekMut'"),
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
    ("core::cell", "BorrowError BorrowMutError Cell Ref' RefCell RefMut' UnsafeCell"),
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
    ("core::hash::sip", "Sip24Rounds SipHasher"),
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
    ("std::sync::poison::mutex", "Mutex MutexGuard'"),
    ("std::sync::poison::rwlock", "RwLock RwLockReadGuard' RwLockWriteGuard'"),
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

// A type in here that rustc has a name for and Flame Fusion does not know it.
pub fn unknown(t: &Ty, homes: &Homes) -> Option<String> {
    match t {
        Ty::Con(n, args) if ["fnptr", "of~", "once", "dynfn", HELD].contains(&n.as_str()) => unknown(&args[0], homes),
        Ty::Con(n, args) if n == "object" => unknown(&args[1], homes),
        Ty::Con(n, _) if n == "atomic" => None,
        Ty::Con(n, _) if n == "=~" => None,
        Ty::Con(n, args) => {
            if let Some(name) = n.strip_prefix('=') {
                return args.iter().find_map(|a| unknown(a, homes)).filter(|_| !name.is_empty());
            }
            if n == "*ptr" {
                return unknown(&args[0], homes);
            }
            if n.starts_with("path~") {
                return None;
            }
            let plain = ["tuple", "()", "!", "str", "bool", "char", "[]", "Vec", "Array"];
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

// Could this be one of several types that all look the same here, as long as nobody looks closer? See `types::finer`.
pub fn is_vague(t: &Ty, homes: &Homes) -> bool {
    let deeper = |list: &[Ty]| list.iter().any(|a| is_vague(a, homes));
    match t {
        _ if is_fine() => false,
        Ty::Con(n, args) => match n.as_str() {
            "*ptr" | "fnptr" | "dynfn" | "Iter" | "Future" | "Ordering" | "closure" | "fnitem" => true,
            _ => n.starts_with("dyn ") && (homes.free_in(&n[4..]) > 0 || args.iter().any(|a| has_lives(a, homes))) || deeper(args),
        },
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => is_vague(x, homes),
        Ty::Fn(_, _) => true,
        _ => false,
    }
}

fn has_lives(t: &Ty, homes: &Homes) -> bool {
    has_inside(t, &|x| match x {
        Ty::Ref(_) | Ty::RefMut(_) => true,
        Ty::Con(n, _) => homes.free_in(n) > 0,
        _ => false,
    })
}

// With the functions, closures and futures in it already called what rustc calls them, as `Con("path~..", [])`.
pub fn with_paths(t: &Ty, cx: &Cx) -> Ty {
    let path = match t {
        Ty::Con(n, args) if n == "fnitem" && args.len() > 2 && !cx.mixes_code(t) => {
            let Ty::Con(_, how) = &args[2] else { unreachable!() };
            let (of, by) = (with_paths(&how[0], cx), with_paths(&how[1], cx));
            let sure = [&of, &by].iter().all(|t| unclear(t, true).or(unknown(t, &cx.homes)).is_none());
            sure.then(|| format!("<{} as {}>::{}", full_name(&of, &cx.homes), full_name(&by, &cx.homes), name_in(&how[2])))
        }
        Ty::Con(n, args) if ["fnitem", "closure", "Future"].contains(&n.as_str()) => args.get(1).and_then(|id| cx.path_of_code(id, n == "fnitem")),
        _ => None,
    };
    match path {
        Some(path) => con(&format!("path~{}", path)),
        None => with_parts(t, &|x| with_paths(x, cx)),
    }
}

impl Cx {
    // `[f, g]` is a list of pointers, though the type says that all are f.
    pub fn mixes_code(&self, t: &Ty) -> bool {
        has_inside(t, &|x| matches!(x, Ty::Con(id, _) if id.starts_with('@') && self.is_mixed(id)))
    }

    // A closure that stands for a function of std's says only what it takes and gives: another one may be the same function.
    pub fn only_written(&self, t: &Ty) -> Ty {
        match t {
            Ty::Con(n, args) if n == "closure" && args.get(1).is_some_and(|id| {
                name_in(id).strip_prefix("@c").and_then(|id| id.split_once('x')?.0.parse().ok()).is_some_and(|e: usize| self.not_written.contains(&e))
            }) => Ty::Con(n.clone(), vec![args[0].clone(), con("?")]),
            _ => with_parts(t, &|x| self.only_written(x)),
        }
    }

    fn is_mixed(&self, id: &str) -> bool {
        self.mixed_fns.contains(&id.to_string()) || matches!(self.closure_parts.get(id), Some(Err(why)) if why == "a closure")
    }

    fn path_of_code(&self, id: &Ty, item: bool) -> Option<String> {
        let Ty::Con(id, of) = id else { return None };
        if self.is_mixed(id) {
            return None;
        }
        if let Some(variant) = id.strip_prefix("@=") {
            let of = full_name(&with_paths(&of[0], self), &self.homes);
            return Some(if variant.is_empty() { format!("{}::{{{{constructor}}}}", of) } else { format!("{}::{}::{{{{constructor}}}}", of, variant) });
        }
        if let Some((expr, body)) = id.strip_prefix("@c").and_then(|id| id.split_once('x')) {
            let (expr, body): (usize, usize) = (expr.parse().ok()?, body.trim_end_matches('~').parse().ok()?);
            if self.not_written.contains(&expr) {
                return None;
            }
            let around = self.body_paths.get(&body)?.as_ref()?;
            let end = if id.ends_with('~') && !self.spending.contains(&expr) { "::{{call_once}}" } else { "" };
            return Some(format!("{}{}{}", around, "::{{closure}}".repeat(*self.depths.get(&expr)?), end));
        }
        let c = Callee { sig: id[1..].parse().ok()?, args: of[1..].to_vec(), self_ty: of[0].clone() };
        let path = self.path_of_fn(&self.close(&c), item)?;
        Some(if item { path } else { format!("{}::{{{{closure}}}}", path) }) // the future of an `async fn`
    }

    // The path of a function of the program's: what `type_name` says for the function itself, or, if that is not `item`, what
    // the names of the closures in it start with.
    pub fn path_of_fn(&self, c: &Callee, item: bool) -> Option<String> {
        let (sig, def) = (&self.sigs[c.sig], &self.defs[c.sig]);
        if !sig.user {
            return None;
        }
        let name = |t: &Ty| full_name(&with_paths(t, self), &self.homes);
        let args: HashMap<String, Ty> = sig.generics.iter().cloned().zip(c.args.iter().cloned()).collect();
        let mut own = vec!["'_".to_string(); def.early];
        for (g, t) in sig.generics.iter().zip(&c.args).skip(sig.n_impl).filter(|(g, _)| !g.starts_with("impl#ret")) {
            let kind = sig.bounds.iter().find(|b| b.name == *g).and_then(|b| b.const_ty.as_ref()).map(name);
            own.push(const_name(kind.as_deref(), t).unwrap_or_else(|| name(t)));
        }
        let own = if own.is_empty() { String::new() } else { format!("<{}>", own.join(", ")) };
        if sig.owner.is_empty() {
            return Some(format!("{}{}", self.homes.paths.get(&sig.name)?, own));
        }
        let of_trait = if sig.trait_name.is_empty() { None } else {
            let given = if sig.in_trait { c.args[..sig.n_impl].to_vec() } else { sig.trait_args.iter().map(|t| subst(t, &args)).collect() };
            Some(Ty::Con(sig.trait_name.clone(), given))
        };
        let me = with_paths(&c.self_ty, self);
        let around = match &of_trait {
            Some(tr) if item || sig.in_trait => format!("<{} as {}>", name(&me), name(tr)),
            tr => self.homes.of_impl(&def.home, tr.as_ref().map(|t| with_paths(t, self)).as_ref(), &me, &[]),
        };
        Some(format!("{}::{}{}", around, sig.name, own))
    }

    // How many closures and futures each closure and `async` block is in, itself included.
    pub fn note_depths(&mut self, body: &Block) {
        let mut found = Vec::new();
        walk_block(body, &mut |e| {
            if let ExprKind::Closure(_, _, _) | ExprKind::Async(_, _) = &e.kind {
                walk(e, &mut |x| if let ExprKind::Closure(_, _, _) | ExprKind::Async(_, _) = &x.kind { found.push(x.id) });
            }
        });
        let mut depths = HashMap::new();
        for id in found {
            *depths.entry(id).or_insert(0) += 1;
        }
        self.depths.extend(depths);
    }
}

// `Infallible` is another name for `!`.
pub fn with_nevers(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if args.is_empty() && (n == "Infallible" || n == NEVER) => Ty::Param("!".to_string()),
        _ => with_parts(t, &with_nevers),
    }
}

// Is there something in this type that the compiler cannot tell from another? Or, for `names`, that
// it has no name for?
pub fn unclear(t: &Ty, names: bool) -> Option<String> {
    let deeper = |list: &[Ty]| list.iter().find_map(|a| unclear(a, names));
    match t {
        Ty::Con(n, args) => match n.as_str() {
            "closure" | "fnitem" | "Future" if !names && args.get(1).is_some_and(|id| name_in(id).starts_with('@')) => None, // that says which one
            "Iter" if !names && args.len() < 3 => Some("an iterator".to_string()),
            "*ptr" if args.len() < 2 || !matches!(&args[1], Ty::Con(k, _) if k == "const" || k == "mut") => Some("a raw pointer (*const and *mut are one type here)".to_string()),
            "closure" => Some("a closure".to_string()),
            "fnitem" => Some("a function".to_string()),
            "object" => unclear(&args[1], names),
            "fnptr" | "dynfn" => match &args[0] {
                Ty::Fn(args, r) if !matches!(&**r, Ty::Con(n, how) if n == "of~" && how.get(2).is_some_and(|p| name_in(p) == "?")) => deeper(args).or(unclear(r, names)),
                Ty::Fn(_, _) => Some("a function type that was not written out".to_string()),
                other => unclear(other, names),
            }
            "Lazy" | "Iter" | "Future" if names => Some(format!("`{}`", crate::infer::show(t))),
            _ if names && n.starts_with("Atomic") => Some(format!("`{}`", n)),
            _ => deeper(args),
        },
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => unclear(x, names),
        Ty::Fn(_, _) => Some("a function".to_string()),
        _ => None,
    }
}

// A `const C: char` among the arguments of a type: here it is a number.
fn const_name(kind: Option<&str>, t: &Ty) -> Option<String> {
    let Ty::Con(n, _) = t else { return None };
    match kind {
        Some("bool") => Some((n != "#0").to_string()),
        Some("char") => Some(format!("{:?}", n[1..].parse().ok().and_then(char::from_u32).unwrap_or('?'))),
        _ => None,
    }
}

// `homes` has the full path of everything the program declares itself.
pub fn full_name(t: &Ty, homes: &Homes) -> String {
    match t {
        Ty::Con(n, args) if n == HELD => full_name(&con1("Box", args[0].clone()), homes),
        Ty::Con(n, args) if n == "fnptr" || n == "once" || n == "of~" => full_name(&args[0], homes),
        Ty::Con(n, args) if n == "object" => full_name(&args[1], homes),
        Ty::Con(n, _) if n == "atomic" => "core::sync::atomic::Ordering".to_string(),
        Ty::Con(n, args) if n == "dynfn" && args.len() > 1 => {
            let of = full_name(&args[0], homes);
            format!("dyn core::ops::function::{}{}", name_in(&args[1]), &of[of.find('(').unwrap()..])
        }
        Ty::Con(n, args) => {
            if is_slice(t) {
                return format!("[{}]", full_name(&args[0], homes));
            }
            match n.as_str() {
                "tuple" if args.len() == 1 => return format!("({},)", full_name(&args[0], homes)),
                "tuple" => return format!("({})", list(args, homes)),
                "*ptr" => return format!("*{} {}", args.get(1).map_or("mut", name_in), full_name(&args[0], homes)),
                "Array" => return format!("[{}; {}]", full_name(&args[0], homes), full_name(&args[1], homes)),
                _ => {}
            }
            if n == "also" {
                if let Ty::Tag(_, x) = &args[0] {
                    return full_name(&Ty::Tag("'+".to_string(), Box::new(Ty::Con(n.clone(), std::iter::once(&**x).chain(&args[1..]).cloned().collect()))), homes);
                }
                let more: Vec<String> = args[1..].iter().map(|a| full_name(a, homes).trim_start_matches("dyn ").to_string()).collect();
                return format!("{} + {}", full_name(&args[0], homes), more.join(" + "));
            }
            if args.is_empty() && crate::parser::AUTO.contains(&n.as_str()) && !homes.paths.contains_key(n) {
                return format!("dyn {}::{}", std_home(n), n);
            }
            if let Some(path) = n.strip_prefix("path~") {
                return path.to_string();
            }
            if let Some(count) = n.strip_prefix('#') {
                return count.to_string();
            }
            if let Some(name) = n.strip_prefix('=') {
                return format!("{} = {}", name, full_name(&args[0], homes));
            }
            if let Some(Ty::Con(_, places)) = args.last().filter(|a| matches!(a, Ty::Con(n, _) if n == "=~")) {
                let places: Vec<&str> = name_in(&places[0]).split(';').collect();
                return full_name(&marked(&Ty::Con(n.clone(), args[..args.len() - 1].to_vec()), "", &places), homes);
            }
            let own = n.strip_prefix("dyn ").unwrap_or(n);
            let own = homes.public(own);
            let home = std_home(own);
            let mut path = match homes.own_path(own).or(homes.paths.get(own).filter(|_| home.is_empty())) {
                Some(p) => p.clone(),
                _ if home.is_empty() => own.to_string(),
                _ => format!("{}::{}", home, if own == "FmtError" { "Error" } else { if own == "ArcWeak" { "Weak" } else { &own[own.rfind("::").map(|i| i + 2).unwrap_or(0)..] } }),
            };
            if n.starts_with("dyn ") {
                path = format!("dyn {}", path);
            }
            let free = homes.free_in(own);
            let mut all = vec!["'_".to_string(); free];
            let kinds = homes.spelled.get(own);
            all.extend(args.iter().enumerate().map(|(i, a)| {
                const_name(kinds.and_then(|k| k.get(i)).map(|k| k.as_str()), a).unwrap_or_else(|| full_name(a, homes))
            }));
            if all.is_empty() { path } else { format!("{}<{}>", path, all.join(", ")) }
        }
        Ty::Ref(t) => format!("&{}", full_name(t, homes)),
        Ty::RefMut(t) => format!("&mut {}", full_name(t, homes)),
        Ty::Tag(n, x) if n == "'_" => match &**x {
            Ty::RefMut(x) => format!("&'_ mut {}", full_name(x, homes)),
            Ty::Ref(x) => format!("&'_ {}", full_name(x, homes)),
            x => full_name(x, homes),
        },
        Ty::Tag(n, x) if n == "'+" => format!("({} + '_)", full_name(x, homes)),
        Ty::Fn(args, r) if matches!(&**r, Ty::Con(n, how) if n == "of~" && how.len() > 1) => {
            let Ty::Con(_, how) = &**r else { unreachable!() };
            let places: Vec<&str> = name_in(&how[2])[1..].split(';').collect();
            let args: Vec<Ty> = args.iter().enumerate().map(|(i, a)| marked(a, &i.to_string(), &places)).collect();
            let plain = full_name(&Ty::Fn(args.clone(), Box::new(marked(&how[0], "r", &places))), homes);
            let quals = name_in(&how[1]);
            let (quals, plain) = match quals.strip_suffix(" ...") {
                Some(quals) => (quals, plain.replacen(&format!("({})", list(&args, homes)), &format!("({}, ...)", list(&args, homes)), 1)),
                None => (quals, plain),
            };
            match quals.split_once("extern ") {
                Some((before, abi)) => format!("{}extern \"{}\" {}", before, abi, plain),
                None if quals.is_empty() => plain,
                None => format!("{} {}", quals, plain),
            }
        }
        Ty::Fn(args, r) if **r == crate::ast::unit() => format!("fn({})", list(args, homes)),
        Ty::Fn(args, r) => format!("fn({}) -> {}", list(args, homes), full_name(r, homes)),
        other => crate::infer::show(other),
    }
}
