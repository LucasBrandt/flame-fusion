// Which of std's traits std's own types have, where neither an `impl` in `src/std` nor the program
// says. Macros ask such questions on purpose: `(&&&&probe).parser()` takes the first impl whose
// bounds hold, so a wrong yes is a wrong program. What nobody has asked about yet is a yes.
use crate::ast::*;
use crate::infer::*;
use crate::ast::is_slice;
use crate::names::is_signed;

pub const FORMATS: [&str; 6] = ["LowerHex", "UpperHex", "Binary", "Octal", "LowerExp", "UpperExp"];
pub const OPERATORS: [&str; 22] = [
    "Add", "Sub", "Mul", "Div", "Rem", "BitAnd", "BitOr", "BitXor", "Shl", "Shr", "AddAssign", "SubAssign", "MulAssign", "DivAssign",
    "RemAssign", "BitAndAssign", "BitOrAssign", "BitXorAssign", "ShlAssign", "ShrAssign", "Neg", "Not",
];
// What a type of the program's has only if there is an impl, which would have been found.
pub const GIVEN: [&str; 16] = [
    "From", "FromStr", "AsRef", "AsMut", "Display", "Deref", "DerefMut", "Index", "IndexMut", "Extend", "FromIterator", "Sum", "Product", "Drop", "Borrow", "Iterator",
];
pub const LISTS: [&str; 9] = ["Vec", "VecDeque", "LinkedList", "BinaryHeap", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "Array"];
// Errors that say nothing but that there was one.
pub const EMPTY_ERRORS: [&str; 7] = ["FmtError", "ParseBoolError", "CharTryFromError", "RecvError", "TryFromSliceError", "BorrowError", "BorrowMutError"];
// What of std's has a PartialEq with something other than itself, if what is in there has. `[]` is a slice.
const EQUALS: [(&str, &str); 18] = [
    ("str", "String Cow<str> Path PathBuf OsStr OsString"),
    ("&str", "String Cow<str> OsString"),
    ("String", "str &str Cow<str> Path PathBuf"),
    ("Cow<str>", "str &str String"),
    ("Path", "str String"),
    ("PathBuf", "str String"),
    ("OsStr", "str"),
    ("OsString", "str &str"),
    ("CStr", "CString &CStr Cow<CStr>"),
    ("CString", "CStr &CStr Cow<CStr>"),
    ("Cow<CStr>", "CStr CString &CStr"),
    ("Vec", "Vec [] &[] &mut [] Array &Array Cow<[]>"),
    ("[]", "[] Vec Array"),
    ("&[]", "Vec Array Cow<[]>"),
    ("&mut []", "Vec Array Cow<[]>"),
    ("Array", "Array [] &[] &mut []"),
    ("VecDeque", "Vec &[] &mut [] Array &Array &mut Array"),
    ("Cow<[]>", "Vec &[] &mut []"),
];
// What cannot be compared, not even with itself.
const NEVER_ALIKE: [&str; 15] = [
    "MaybeUninit", "UnsafeCell", "Mutex", "RwLock", "BinaryHeap", "Weak", "Thread", "Sender", "SyncSender", "Receiver", "JoinHandle", "Condvar", "Barrier", "Once", "Iter",
];
const PATHS: [&str; 8] = ["Path", "&Path", "PathBuf", "Cow<Path>", "OsStr", "&OsStr", "OsString", "Cow<OsStr>"];
const WHOLE: [&str; 5] = ["PathBuf", "OsString", "Path", "OsStr", "CStr"];

// The operators of std's types; rustc has been asked for each of them. References have theirs in `fact_of_ref`.
fn operates(name: &str, parts: &Vec<Ty>, trait_name: &str) -> bool {
    let op = trait_name.trim_end_matches("Assign");
    let sums = ["Add", "Sub", "Mul", "Div", "Rem"].contains(&op);
    let shifts = op == "Shl" || op == "Shr";
    let signed = |n: &str| is_float(n) || is_signed(n);
    let of = parts.first().map(con_name).unwrap_or_default();
    match name {
        n if is_float(n) => sums || op == "Neg",
        n if is_int(n) => op != "Neg" || signed(n),
        "bool" => !sums && !shifts && op != "Neg",
        "String" => op == "Add",
        "Cow" => op == "Add" && of == "str",
        "NonZero" => op == "BitOr" || op == "Neg" && signed(&of),
        "Wrapping" => true,
        "Saturating" => !shifts && (op != "Neg" || signed(&of)),
        "Duration" => sums && op != "Rem",
        "Instant" | "SystemTime" => op == "Add" || op == "Sub",
        "Ipv4Addr" | "Ipv6Addr" => ["BitAnd", "BitOr", "Not"].contains(&op),
        _ => name.starts_with('#') || name == "_",
    }
}

fn number(name: &str) -> bool {
    is_int(name) || is_float(name)
}

impl Cx {
    // `None` if there is nothing to say.
    pub fn fact(&self, t: &Ty, trait_name: &str, args: &Vec<Ty>) -> Option<bool> {
        // `K: Borrow<_>`: with something, surely.
        if args.iter().any(|a| has_blank(a) || has_var(&self.resolved(a))) {
            return None;
        }
        if let Ty::Ref(x) | Ty::RefMut(x) = t {
            return self.fact_of_ref(t, &self.shallow(x), trait_name, args);
        }
        let name = con_name(t);
        let name = name.trim_start_matches("std::");
        let parts = match t {
            Ty::Con(_, args) => args.clone(),
            Ty::Fn(_, _) if ["Default", "Display", "FromStr", "From"].contains(&trait_name) || OPERATORS.contains(&trait_name) || FORMATS.contains(&trait_name) => return Some(false),
            _ => return None,
        };
        let all = || Some(parts.iter().all(|x| con_name(x).starts_with('#') || self.fits(x, trait_name, &Vec::new())));
        if self.is_user(&con_name(t)) {
            if trait_name == "From" {
                return Some(args.is_empty() || show(&self.full(&args[0])) == show(&self.full(t)));
            }
            if trait_name == "Borrow" {
                return if args.is_empty() || show(&self.full(&args[0])) == show(&self.full(t)) { None } else { Some(false) };
            }
            return if GIVEN.contains(&trait_name) || OPERATORS.contains(&trait_name) || FORMATS.contains(&trait_name) { Some(false) } else { None };
        }
        if OPERATORS.contains(&trait_name) {
            return Some(operates(name, &parts, trait_name));
        }
        if name == "Wrapping" || name == "Saturating" {
            return if ["Default", "Display"].contains(&trait_name) || FORMATS.contains(&trait_name) { all() } else { None };
        }
        if FORMATS.contains(&trait_name) {
            let wide = is_int(name) || name == "NonZero";
            return Some(if trait_name.ends_with("Exp") { number(name) || wide } else { wide });
        }
        match trait_name {
            "PartialEq" | "Eq" | "Hash" | "PartialOrd" | "Ord" => {
                let never = NEVER_ALIKE.contains(&name) || name.starts_with("Atomic");
                let hash = ["HashMap", "HashSet", "Cell", "RefCell", "OnceCell", "OnceLock"].contains(&name);
                let order = ["HashMap", "HashSet", "OnceCell", "OnceLock", "Range", "RangeInclusive", "RangeFrom", "Layout"].contains(&name);
                if never || trait_name == "Hash" && hash || trait_name.ends_with("Ord") && order { Some(false) } else { None }
            }
            "Clone" if name == "MaybeUninit" => Some(self.fits(&parts[0], "Copy", &Vec::new())),
            "Clone" if ["UnsafeCell", "Mutex", "RwLock"].contains(&name) || name.starts_with("Atomic") => Some(false),
            "Default" => match name {
                "Array" => match con_name(&parts[1]).trim_start_matches('#').parse::<usize>() {
                    Ok(n) => Some(n == 0 || n <= 32 && self.fits(&parts[0], trait_name, &Vec::new())),
                    Err(_) => None,
                },
                "tuple" => Some(parts.len() <= 12 && all() == Some(true)),
                "Cell" | "RefCell" | "Mutex" | "RwLock" | "UnsafeCell" | "Reverse" | "ManuallyDrop" | "Pin" | "Rc" | "Range" | "AssertUnwindSafe" => {
                    if parts.iter().any(|x| is_slice(x) || is_mark(x, "str")) { Some(true) } else { all() }
                }
                "Result" | "Ordering" | "NonZero" | "Instant" | "SystemTime" | "TypeId" | "NonNull" | "*ptr" | "RangeInclusive" | "RangeFrom" | "Guard" | "ErrorKind" | "ThreadId" => Some(false),
                n if n.ends_with("Error") && n != "FmtError" => Some(false),
                _ => None,
            },
            "Display" => match name {
                "Rc" | "Cow" | "Pin" | "Guard" => all(),
                "Option" | "Result" | "tuple" | "()" | "Cell" | "RefCell" | "Mutex" | "RwLock" | "OnceCell" | "OnceLock" | "UnsafeCell" | "PhantomData" | "Duration" | "Instant" | "SystemTime"
                | "Layout" | "Thread" | "Sender" | "SyncSender" | "Receiver" | "JoinHandle" | "Ordering" | "TypeId" | "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo" | "RangeFull" | "NonNull" | "*ptr" | "Iter" | "Reverse" | "ManuallyDrop" | "MaybeUninit" | "Weak" => Some(false),
                n if LISTS.contains(&n) || WHOLE.contains(&n) || is_slice(t) || n.starts_with("Atomic") => Some(false),
                _ => None,
            },
            "FromStr" => Some(number(name) || ["bool", "char", "String", "NonZero", "PathBuf", "OsString"].contains(&name)),
            "From" if !args.is_empty() => self.comes_from(name, &parts, &self.shallow(&args[0])),
            _ => None,
        }
    }

    // Does `t` have a `PartialEq<to>`, or a PartialOrd? None if the two are one type, and it is not said here. An impl of
    // the program's would have been found.
    pub fn compared(&self, t: &Ty, to: &Ty, trait_name: &str) -> Option<bool> {
        let (t, to) = (self.own(t), self.own(to));
        let equal = trait_name == "PartialEq";
        match (&t, &to) {
            (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => return Some(self.fits(x, trait_name, &vec![*y.clone()])),
            (Ty::Ref(x), Ty::RefMut(y)) | (Ty::RefMut(x), Ty::Ref(y)) => return Some(equal && self.fits(x, trait_name, &vec![*y.clone()])),
            _ => {}
        }
        let ((a, of), (b, with)) = (self.as_std_says(&t), self.as_std_says(&to));
        if let (Some(x), Some(y), true) = (&of, &with, a.starts_with("Cow<") && b.starts_with("Cow<") && equal) {
            return Some(self.fits(x, trait_name, &vec![y.clone()]));
        }
        if a != b && PATHS.contains(&a.as_str()) && PATHS.contains(&b.as_str()) {
            return Some(a.trim_start_matches('&') != b.trim_start_matches('&') && !(a.starts_with("Cow<") && b.starts_with("Cow<")));
        }
        let ordered = a.starts_with("OsStr") && b == "str";
        let known = EQUALS.iter().any(|(n, others)| *n == a && others.replace("&mut ", "&mut_").split(' ').any(|m| m.replace('_', " ") == b));
        if let (Some(x), Some(y), true) = (of, with, known && equal) {
            let length = |t: &Ty| payload(t).get(1).map(con_name);
            return Some((a != b || a != "Array" || length(&t) == length(&to)) && self.fits(&x, trait_name, &vec![y]));
        }
        if known && (equal || a != b) {
            return Some(equal || ordered);
        }
        let plainly = |t: &Ty| show(&identity(&unnamed(&self.exact(t))));
        if plainly(&t) == plainly(&to) { None } else { Some(false) }
    }

    // The name of a type of std's as `EQUALS` has it, and what is in it.
    fn as_std_says(&self, t: &Ty) -> (String, Option<Ty>) {
        let (by, t) = match t {
            Ty::Ref(x) => ("&", self.own(x)),
            Ty::RefMut(x) => ("&mut ", self.own(x)),
            _ => ("", t.clone()),
        };
        let name = |t: &Ty| if is_slice(t) { "[]".to_string() } else if is_own(t) || is_borrow(t) { "?".to_string() } else { con_name(t).trim_start_matches("std::").to_string() };
        let item = |t: &Ty| payload(t).first().cloned();
        match (name(&t).as_str(), item(&t)) {
            ("Cow", Some(of)) => {
                let of = self.own(&of);
                (format!("{}Cow<{}>", by, name(&of)), if is_slice(&of) { item(&of) } else { Some(of) })
            }
            (n, of) => (format!("{}{}", by, n), of),
        }
    }

    // `&T` has some of what T has. Here both look alike, so whoever asks about others gets a yes.
    fn fact_of_ref(&self, t: &Ty, x: &Ty, trait_name: &str, args: &Vec<Ty>) -> Option<bool> {
        let shared = matches!(t, Ty::Ref(_));
        match trait_name {
            "Default" => Some(is_mark(x, "str") && shared || is_slice(x) || ["OsStr", "std::OsStr", "CStr", "std::CStr"].contains(&con_name(x).as_str()) && shared),
            "FromStr" => Some(false),
            "Debug" | "Display" | "Hash" | "Eq" | "Ord" => Some(self.fits(x, trait_name, &Vec::new())),
            "PartialEq" | "PartialOrd" => Some(self.has_with_itself(x, trait_name)),
            t if FORMATS.contains(&t) => Some(self.fits(x, trait_name, &Vec::new())),
            "From" if !args.is_empty() => Some(show(&self.full(&args[0])) == show(&self.full(t))),
            _ if OPERATORS.contains(&trait_name) => match x {
                Ty::Con(n, parts) if !self.is_user(n) => {
                    let name = n.trim_start_matches("std::");
                    let sets = name.ends_with("Set") && ["Sub", "BitAnd", "BitOr", "BitXor"].contains(&trait_name);
                    let only_owned = ["String", "Cow", "Duration", "Instant", "SystemTime"].contains(&name) || name == "NonZero" && trait_name != "Neg";
                    Some(shared && (sets || !trait_name.ends_with("Assign") && !only_owned && operates(name, parts, trait_name)))
                }
                _ => None,
            },
            _ => None,
        }
    }

    // Whether std turns a `from` into a `name<parts>`.
    fn comes_from(&self, name: &str, parts: &Vec<Ty>, from: &Ty) -> Option<bool> {
        let other = con_name(from);
        let other = other.trim_start_matches("std::");
        if matches!(from, Ty::Var(_)) || con_name(from) == "_" {
            return None;
        }
        let by_ref = matches!(from, Ty::Ref(_) | Ty::RefMut(_));
        if name == other && !by_ref {
            return None; // itself, or the same with other parts
        }
        let text = ["str", "String"].contains(&other);
        let os = text || WHOLE.contains(&other);
        Some(match name {
            "bool" | "()" | "Ordering" | "Duration" | "Instant" => false,
            "char" => other == "u8" && !by_ref,
            n if number(n) => !by_ref && (["bool", "char", "NonZero", "Wrapping", "IpAddr", "Ipv4Addr", "Ipv6Addr"].contains(&other) && !is_float(n) || other == "bool" || number(other)),
            "String" => by_ref && text || !by_ref && ["char", "Cow", "str"].contains(&other),
            "OsString" | "PathBuf" => os || other == "Cow",
            "Vec" => return if ["OsStr", "OsString", "Path", "PathBuf"].contains(&other) || number(other) || self.is_user(&con_name(from)) { Some(false) } else { None },
            "NonZero" | "tuple" => return None,
            "Option" => show(&self.full(&parts[0])) == show(&self.full(from)) || by_ref && other == "Option",
            _ => return None,
        })
    }
}
