// Which of std's traits std's own types have, where neither an `impl` in `src/std` nor the program
// says. Macros ask such questions on purpose: `(&&&&probe).parser()` takes the first impl whose
// bounds hold, so a wrong yes is a wrong program. What nobody has asked about yet is a yes.
use crate::ast::*;
use crate::infer::*;
use crate::ast::is_slice;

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
const WHOLE: [&str; 5] = ["PathBuf", "OsString", "Path", "OsStr", "CStr"];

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
        if name == "Wrapping" || name == "Saturating" {
            return if ["Default", "Display"].contains(&trait_name) || FORMATS.contains(&trait_name) { all() } else { None };
        }
        if FORMATS.contains(&trait_name) {
            let wide = is_int(name) || name == "NonZero";
            return Some(if trait_name.ends_with("Exp") { number(name) || wide } else { wide });
        }
        if OPERATORS.contains(&trait_name) {
            if LISTS.contains(&name) || ["Option", "Result", "tuple", "()", "char", "str"].contains(&name) {
                return Some(name.ends_with("Set") && ["Sub", "BitAnd", "BitOr", "BitXor"].contains(&trait_name) && !args.is_empty());
            }
            return None;
        }
        match trait_name {
            "PartialEq" | "Eq" | "Hash" | "PartialOrd" | "Ord" => {
                let never = ["MaybeUninit", "UnsafeCell", "Mutex", "RwLock", "BinaryHeap", "Weak"].contains(&name) || name.starts_with("Atomic");
                let hash = ["HashMap", "HashSet", "Cell", "RefCell", "OnceCell", "OnceLock"].contains(&name);
                let order = ["HashMap", "HashSet", "OnceCell", "OnceLock", "Range", "RangeInclusive", "RangeFrom"].contains(&name);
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
                | "Ordering" | "TypeId" | "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo" | "RangeFull" | "NonNull" | "*ptr" | "Iter" | "Reverse" | "ManuallyDrop" | "MaybeUninit" | "Weak" => Some(false),
                n if LISTS.contains(&n) || WHOLE.contains(&n) || is_slice(t) => Some(false),
                _ => None,
            },
            "FromStr" => Some(number(name) || ["bool", "char", "String", "NonZero", "PathBuf", "OsString"].contains(&name)),
            "From" if !args.is_empty() => self.comes_from(name, &parts, &self.shallow(&args[0])),
            _ => None,
        }
    }

    // `&T` has some of what T has. Here both look alike, so whoever asks about others gets a yes.
    fn fact_of_ref(&self, t: &Ty, x: &Ty, trait_name: &str, args: &Vec<Ty>) -> Option<bool> {
        let shared = matches!(t, Ty::Ref(_));
        match trait_name {
            "Default" => Some(is_mark(x, "str") && shared || is_slice(x) || ["OsStr", "std::OsStr", "CStr", "std::CStr"].contains(&con_name(x).as_str()) && shared),
            "FromStr" => Some(false),
            "Debug" | "Display" | "Hash" | "Eq" | "Ord" => Some(self.fits(x, trait_name, &Vec::new())),
            "PartialEq" | "PartialOrd" => match args.first().map(|a| self.shallow(a)) {
                None => Some(self.fits(x, trait_name, &Vec::new())),
                Some(Ty::Ref(y)) | Some(Ty::RefMut(y)) => Some(self.fits(x, trait_name, &vec![*y])),
                _ => None, // a `&str` can be compared with a String
            },
            t if FORMATS.contains(&t) => Some(self.fits(x, trait_name, &Vec::new())),
            "From" if !args.is_empty() => Some(show(&self.full(&args[0])) == show(&self.full(t))),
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
