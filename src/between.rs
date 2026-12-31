// Which of std's impls with a parameter there are: an `Add<&str>` for String, no `Add<char>`. Macros ask such questions
// on purpose, see src/facts.rs. What is not known here is `None`, and then a yes. PartialEq is in src/facts.rs, too.
// And which have those without one, by the table that rustc has filled in (src/having.rs).
use crate::ast::*;
use crate::facts::OPERATORS;
use crate::having::{HAVING, NAMES};
use crate::infer::*;
use crate::library::is_lib;
use crate::names::is_signed;
use crate::parser::AUTO;

const TEXTS: [&str; 5] = ["char", "&char", "String", "&str", "Cow<str>"];
// What leads to the text or path in it, for `AsRef` and the like.
const LEADS: [(&str, &str, &str); 14] = [
    // the type, its AsRef, its Borrow
    ("str", "str [u8] OsStr Path", ""),
    ("String", "str [u8] OsStr Path", "str"),
    ("Path", "Path OsStr", ""),
    ("PathBuf", "Path OsStr", "Path"),
    ("OsStr", "OsStr Path", ""),
    ("OsString", "OsStr Path", "OsStr"),
    ("Component", "OsStr Path", ""),
    ("Components", "OsStr Path", ""),
    ("CStr", "CStr", ""),
    ("CString", "CStr", "CStr"),
    ("Cow<OsStr>", "OsStr Path", "OsStr"),
    ("Cow<str>", "str", "str"),
    ("Cow<Path>", "Path", "Path"),
    ("Cow<CStr>", "CStr", "CStr"),
];


// What a list says after this name, if it has it.
fn after<'a>(list: &'a str, name: &str) -> Option<&'a str> {
    let word = format!(" {}", name);
    let mut from = 0;
    while let Some(at) = list[from..].find(&word) {
        let rest = &list[from + at + word.len()..];
        if rest.starts_with([' ', '*', '-', '?', '<']) {
            return rest.split(' ').next();
        }
        from += at + word.len();
    }
    None
}

fn number(name: &str) -> bool {
    is_int(name) || is_float(name)
}

// Every value of an `a` is a `b`: std has an `impl From<a> for b`.
fn widens(a: &str, b: &str) -> bool {
    let bits = |n: &str| n[1..].parse::<u32>().unwrap_or(16);
    match (a, b) {
        _ if a == b => true,
        ("bool", _) => number(b),
        ("char", _) => ["u32", "u64", "u128"].contains(&b),
        ("u8", "char") => true,
        ("usize" | "isize", _) => false,
        ("u8", "usize" | "isize") | ("u16", "usize") | ("i8" | "i16", "isize") => true,
        (_, "usize" | "isize") => false,
        ("f16" | "f32" | "f64" | "f128", _) => is_float(b) && bits(a) < bits(b),
        _ if !number(a) || !number(b) => false,
        // (Of a float, that is how many bits it has for digits.)
        _ if is_float(b) => bits(a) < match b { "f16" => 11, "f32" => 24, "f64" => 53, _ => 113 },
        _ if is_signed(a) == is_signed(b) => bits(a) < bits(b),
        _ => is_signed(b) && bits(a) < bits(b),
    }
}

// What only a Box, an Rc or a reference can hold, other than a slice.
fn is_plain_text(name: &str) -> bool {
    ["str", "Path", "OsStr", "CStr"].contains(&name)
}

impl Cx {
    // A type as it is written in Rust: a Box is one, and a slice no Vec.
    pub fn said(&self, t: &Ty) -> String {
        match self.root(t) {
            Ty::Ref(x) => format!("&{}", self.said(x)),
            Ty::RefMut(x) => format!("&mut {}", self.said(x)),
            Ty::Con(n, args) => {
                let shows = n == "Pin" || is_own(self.root(t)) && n != "also" || mark_of(n, args) == Mark::None;
                let list = || args.iter().map(|x| self.said(x)).collect::<Vec<_>>().join(", ");
                match n.trim_start_matches("std::") {
                    _ if !shows => self.said(&args[0]),
                    _ if is_slice(self.root(t)) => format!("[{}]", self.said(&args[0])),
                    n if args.is_empty() || n.starts_with('#') => n.to_string(),
                    "tuple" => format!("({})", list()),
                    n => format!("{}<{}>", n, list()),
                }
            }
            Ty::Fn(_, _) => "fn".to_string(),
            _ => "?".to_string(),
        }
    }

    // Has std an `impl tr<to> for t`? The program's own have been looked for.
    pub fn between(&self, t: &Ty, tr: &str, to: &Ty) -> Option<bool> {
        if has_blank(to) || has_var(&self.resolved(to)) || has_var(&self.resolved(t)) {
            return None;
        }
        let (a, b) = (self.said(t), self.said(to));
        if a.contains('?') || b.contains('?') {
            return None;
        }
        // What is in a list, or behind a Box.
        let inside = |t: &Ty| match self.root(t) {
            Ty::Con(_, args) => args.first().cloned(),
            _ => None,
        };
        let item = || inside(t).map(|x| self.said(&x)).unwrap_or_default();
        let head = a.split('<').next().unwrap_or("");
        let from = |t: &Ty, of: &Ty| self.fits(t, "From", &vec![of.clone()]);
        if OPERATORS.contains(&tr) {
            return Some(self.computes(&a, tr, &b));
        }
        match tr {
            "From" => self.made_from(t, to, &a, &b),
            "Into" => Some(from(to, t)),
            "TryInto" => Some(self.fits(to, "TryFrom", &vec![t.clone()])),
            "TryFrom" => {
                let pair = (a.as_str(), b.as_str());
                let tried = is_int(&a) && is_int(&b) || matches!(pair, ("u8" | "u16", "char") | ("char", "u16" | "u32"));
                // A list that has the right length, or part of one.
                let array = |t: &Ty, by: &str| match self.root(t) {
                    Ty::Con(n, args) if n == "Array" => {
                        let of = self.said(&args[0]);
                        by.is_empty() && b == format!("Vec<{}>", of) || b == format!("{}[{}]", by, of) && !by.is_empty() || by.is_empty() && b.ends_with(&format!("[{}]", of)) && b.starts_with('&') && self.fits(&args[0], "Copy", &Vec::new())
                    }
                    _ => false,
                };
                let array = match self.root(t) {
                    Ty::Ref(x) => array(x, "&"),
                    Ty::RefMut(x) => array(x, "&mut "),
                    _ => array(t, ""),
                };
                let kept = ["Box", "Rc", "Arc"].contains(&head) && inside(t).is_some_and(|x| is_con(&x, "Array")) && inside(t).and_then(|x| inside(&x)).is_some_and(|x| {
                    b == format!("{}<[{}]>", head, self.said(&x)) || head == "Box" && b == format!("Vec<{}>", self.said(&x))
                });
                let hides = head == "NonZero" && (b == item() || b.starts_with("NonZero<"));
                let text = a == "String" && ["Vec<u8>", "CString"].contains(&b.as_str());
                Some(hides || text || tried || a == "bool" && is_int(&b) || array || kept || from(t, to))
            }
            "AsRef" | "AsMut" | "Borrow" | "BorrowMut" => {
                let mutable = tr.ends_with("Mut");
                if let (Ty::Ref(x), "AsRef") | (Ty::RefMut(x), "AsRef" | "AsMut") = (self.root(t), tr) {
                    return Some(self.fits(x, tr, &vec![to.clone()]));
                }
                let borrow = tr.starts_with("Borrow");
                if borrow && a == b {
                    return Some(true);
                }
                if let (Ty::Ref(x), "Borrow") | (Ty::RefMut(x), "Borrow" | "BorrowMut") = (self.root(t), tr) {
                    return Some(self.said(x) == b);
                }
                if let Some((n, refs, borrows)) = LEADS.iter().find(|(n, _, _)| *n == a) {
                    let has = if borrow { borrows } else { refs };
                    let cow = n.starts_with("Cow");
                    let mutable_too = matches!((*n, b.as_str()), ("str" | "String", "str")) || borrow && cow == mutable;
                    return Some(has.split(' ').any(|h| h == b) && (!mutable || mutable_too && !cow));
                }
                Some(match head {
                    "Vec" => b == format!("[{}]", item()) || !borrow && a == b,
                    "Array" => b == format!("[{}]", item()),
                    _ if a.starts_with('[') => !borrow && a == b,
                    "Box" => b == item(),
                    "Rc" | "Arc" | "Cow" => !mutable && b == item(),
                    "Pin" => return None,
                    _ => false,
                })
            }
            "FromIterator" => Some(match head {
                "Vec" | "VecDeque" | "LinkedList" => b == item(),
                "BinaryHeap" | "BTreeSet" | "HashSet" => b == item(),
                "HashMap" | "BTreeMap" => format!("{}<{}>", head, b.trim_start_matches('(').trim_end_matches(')')) == a && b.starts_with('('),
                "String" => TEXTS.contains(&b.as_str()) || b == "Box<str>",
                "()" => b == "()",
                "Box" if item() == "str" => TEXTS.contains(&b.as_str()) || b == "Box<str>",
                "Cow" if item() == "str" => ["char", "&str", "String"].contains(&b.as_str()),
                "Box" | "Rc" | "Arc" | "Cow" => format!("[{}]", b) == item(),
                "Option" | "Result" => self.is_carried(t, tr, to),
                _ if a.starts_with('(') => self.by_parts(t, to, &|x, y| self.fits(x, "Default", &Vec::new()) && self.fits(x, "Extend", &vec![y.clone()])),
                _ => false,
            }),
            "Extend" => {
                // A list of numbers takes what leads to numbers, too.
                let list = |b: &str| b == item() || b.strip_prefix('&') == Some(item().as_str()) && inside(t).is_some_and(|x| self.fits(&x, "Copy", &Vec::new()));
                Some(match head {
                    "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" | "BTreeSet" | "HashSet" => list(&b),
                    "String" => TEXTS.contains(&b.as_str()) || b == "Box<str>",
                    "()" => b == "()",
                    "HashMap" | "BTreeMap" => match (self.root(t), self.root(to)) {
                        (Ty::Con(_, of), Ty::Con(n, pair)) if n == "tuple" && pair.len() == 2 => {
                            let lent = |x: &Ty| matches!(self.root(x), Ty::Ref(_));
                            let bare = |x: &Ty| match self.root(x) { Ty::Ref(x) => self.said(x), _ => String::new() };
                            let taken = (0..2).all(|i| self.said(&of[i]) == self.said(&pair[i]));
                            taken || (0..2).all(|i| lent(&pair[i]) && bare(&pair[i]) == self.said(&of[i]) && self.fits(&of[i], "Copy", &Vec::new()))
                        }
                        _ => false,
                    },
 
                    _ if a.starts_with('(') => self.by_parts(t, to, &|x, y| self.fits(x, "Extend", &vec![y.clone()])),
                    _ => false,
                })
            }
            "Sum" | "Product" => Some(match head {
                n if number(n) => b.strip_prefix('&').unwrap_or(&b) == a,
                "Option" | "Result" => self.is_carried(t, tr, to),
                _ => false,
            }),
            "Index" | "IndexMut" => {
                let ranges = ["Range<usize>", "RangeInclusive<usize>", "RangeFrom<usize>", "RangeTo<usize>", "RangeToInclusive<usize>", "RangeFull"].contains(&b.as_str());
                Some(match head {
                    "Vec" | "Array" => ranges || b == "usize" || b.starts_with("(Bound<usize>"),
                    _ if a.starts_with('[') => ranges || b == "usize" || b.starts_with("(Bound<usize>"),
                    "String" | "str" => ranges || b.starts_with("(Bound<usize>"),
                    "VecDeque" => b == "usize",
                    "OsString" => b == "RangeFull",
                    "CString" => b == "RangeFull" && tr == "Index",
                    "CStr" => b == "RangeFrom<usize>" && tr == "Index",
                    "HashMap" | "BTreeMap" => tr == "Index" && match (self.root(t), self.root(to)) {
                        (Ty::Con(_, of), Ty::Ref(q)) => self.fits(&of[0], "Borrow", &vec![*q.clone()]),
                        _ => false,
                    },
                    _ => false,
                })
            }
            _ => None,
        }
    }

    // Has this the trait, which has no parameter? What the program says itself has been looked for.
    pub fn having(&self, t: &Ty, tr: &str) -> Option<bool> {
        let none = Vec::new();
        let tr = if tr.ends_with("fmt::Pointer") { "Pointer" } else { tr };
        if tr == "ToString" {
            return Some(self.fits(t, "Display", &none));
        }
        if tr == "ToOwned" {
            return Some(match self.root(t) {
                x if is_slice(x) => self.fits(&payload(x)[0], "Clone", &none),
                x => is_plain_text(&self.said(x)) || self.fits(x, "Clone", &none),
            });
        }
        let (_, row) = HAVING.iter().find(|(n, _)| *n == tr)?;
        let auto = AUTO.contains(&tr);
        let has = |x: &Ty, tr: &str| self.has_with_itself(x, tr);
        let (name, parts) = match self.root(t) {
            Ty::Ref(x) => return match tr {
                "Send" => Some(has(x, "Sync")),
                "Sync" => Some(has(x, tr)),
                "UnwindSafe" | "RefUnwindSafe" => Some(has(x, "RefUnwindSafe")),
                "Unpin" | "Clone" | "Copy" | "Deref" | "Pointer" => Some(true),
                "Error" | "Debug" | "Display" | "Hash" | "Eq" | "Ord" | "PartialEq" | "PartialOrd" => Some(has(x, tr)),
                "DerefMut" => Some(false),
                "Neg" | "Not" => Some(matches!(self.root(x), Ty::Con(n, _) if is_int(n) || is_float(n) || n == "bool") && has(x, tr)),
                "IntoIterator" => self.lent_items(x, true),
                _ => None,
            },
            Ty::RefMut(x) => return match tr {
                "Send" | "Sync" | "RefUnwindSafe" => Some(has(x, tr)),
                "Unpin" | "Deref" | "DerefMut" | "Pointer" => Some(true),
                "UnwindSafe" | "Clone" | "Copy" | "Error" | "Neg" | "Not" => Some(false),
                "Debug" | "Display" | "Hash" | "Eq" | "Ord" | "PartialEq" | "PartialOrd" => Some(has(x, tr)),
                "IntoIterator" => self.lent_items(x, false),
                _ => None,
            },
            Ty::Con(n, args) => (n.trim_start_matches("std::"), args),
            // (Of functions, a pointer to one has the most, and what it is, only a finer look says.)
            Ty::Fn(_, _) if ["Display", "Default", "Error", "Neg", "Not", "IntoIterator", "Deref", "DerefMut"].contains(&tr) => return Some(false),
            Ty::Fn(_, _) => {
                if self.sealed.get() {
                    finer(if auto { APART } else { NAMED });
                }
                return None;
            }
            _ => return None,
        };
        if !is_own(self.root(t)) && self.is_user(&con_name(t)) && !is_lib(&con_name(t)) {
            return match tr {
                _ if auto => Some(self.parts_of(t).iter().all(|x| has(x, tr))),
                "IntoIterator" => Some(self.iterates(t)),
                "Pointer" => Some(false),
                _ => None,
            };
        }
        let inner = parts.first();
        let whole = inner.is_some_and(|x| is_slice(self.root(x)) || is_plain_text(&self.said(x)));
        match (name, tr) {
            _ if name.starts_with("dyn ") => return None,
            // (A closure that is used up is no `dyn FnOnce`.)
            ("once", _) if ["closure", "fnitem", "fnptr", "given"].iter().any(|m| parts.first().is_some_and(|x| is_mark(x, m))) => return None,
            ("dynfn" | "once", _) => return Some(auto && self.is_marked(t, tr)),
            ("closure" | "fnitem", _) if !auto && tr != "Clone" && tr != "Copy" => return Some(false),
            // What an `impl Fn()` that a function returns has is not kept, and one answer or the other would be made up.
            ("closure", _) if self.deciding.get() && parts.get(1).is_some_and(|p| is_con(p, "?")) => {
                die(0, &format!("a method depends on whether an `impl Fn` has `{}`, and Flame Fusion cannot tell", tr))
            }
            ("closure" | "fnitem" | "given", _) => return None,
            ("atomic", _) if !auto => return Some(["Clone", "Copy", "Debug", "PartialEq", "Eq", "Hash"].contains(&tr)),
            ("Iter", "Clone") if parts.get(2).is_some_and(|k| ["Drain", "IterMut", "ChunksMut", "ChunksExactMut", "ExtractIf", "SplitMut", "ValuesMut"].iter().any(|m| con_name(k).ends_with(&format!("::{}", m)))) => return Some(false),
            ("Iter", "Default") if parts.get(2).is_some_and(|k| ["str::", "string::"].iter().any(|m| con_name(k).starts_with(m))) => return Some(false),
            ("Pin", "Deref" | "Clone" | "Copy" | "Display" | "Debug" | "Pointer" | "DerefMut") => return inner.map(|x| has(x, tr)),
            ("Pin", "Send" | "Sync" | "Unpin" | "UnwindSafe" | "RefUnwindSafe") => return inner.map(|x| has(x, tr)),
            ("Cow", "Clone" | "Deref") => return Some(true),
            ("Cow", "Default") => return Some(whole),
            ("Cow", "Copy" | "DerefMut" | "Neg" | "Not" | "IntoIterator" | "Pointer") => return Some(false),
            ("Cow", _) if !auto => return inner.map(|x| has(x, tr)),
            // Of what only a Box can hold, that makes another one.
            ("Box", "Clone") if whole => return inner.map(|x| has(x, "ToOwned")),
            ("Box" | "Rc" | "Arc", "Default") if whole => return Some(!["Path"].contains(&self.said(inner?).as_str()) && (name == "Box" || self.said(inner?) != "OsStr")),
            ("Box", "Error") if is_dyn(inner?) => return Some(false),
            ("Box", "IntoIterator") => return Some(is_slice(self.root(inner?)) || has(inner?, "Iterator")),
            // `Cell::get` is what they compare.
            ("Cell", "Clone" | "PartialEq" | "Eq" | "PartialOrd" | "Ord") | ("MaybeUninit", "Clone") if !has(inner?, "Copy") => return Some(false),
            ("Pin", "Neg" | "Not" | "FromStr" | "Default") => return Some(tr == "Default" && has(inner?, tr)),
            ("NonZero" | "Saturating", "Neg") => return inner.map(|x| has(x, tr)),
            ("tuple", _) if !auto && parts.len() > 12 && !["Clone", "Copy"].contains(&tr) => return Some(false),
            (_, "IntoIterator") if self.iterates(t) => return Some(true),
            _ => {}
        }
        let kind = match name {
            _ if is_slice(self.root(t)) => "[]",
            n if is_float(n) => "f64",
            n if is_int(n) => if is_signed(n) { "i32" } else { "u32" },
            n if n.starts_with("Atomic") && n != "AtomicPtr" => "Atomic",
            n => n,
        };
        let all = |tr: &str| parts.iter().filter(|x| !con_name(x).starts_with(['#', '['])).all(|x| has(x, tr));
        match after(row, kind) {
            Some("") => Some(true),
            Some("-") => Some(false),
            Some("*") => Some(all(tr)),
            Some("?") => None,
            Some("<both") => Some(if tr.ends_with("Safe") { all("UnwindSafe") && all("RefUnwindSafe") } else { all("Send") && all("Sync") }),
            Some(other) => Some(all(&other[1..])),
            None => after(NAMES, kind).map(|_| row.starts_with('+')),
        }
    }

    // Is this trait object Send? Mostly nobody can tell, and its type says so only on a finer look.
    pub fn is_marked(&self, t: &Ty, tr: &str) -> bool {
        if !tells_apart() {
            if self.sealed.get() {
                finer(APART);
            }
            return true;
        }
        if let Ty::Con(n, args) = self.root(t) {
            if n == "also" {
                return args[1..].iter().any(|a| con_name(a) == tr) || self.is_marked(&args[0], tr);
            } else if n == "once" || n == "dynfn" {
                return self.is_marked(&args[0], tr);
            }
        }
        let name = con_name(&self.shallow(t));
        name.starts_with("dyn ") && self.trait_reaches(&name[4..], tr)
    }

    // What `Pin<Box<T>>` and `Pin<&T>` are compared by.
    pub fn pinned(&self, t: &Ty) -> Option<Ty> {
        match self.root(t) {
            Ty::Con(n, args) if n == "Pin" => Some(match self.root(&args[0]) {
                Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                other => peel_one(other),
            }),
            _ => None,
        }
    }

    // `for x in &list`.
    fn lent_items(&self, t: &Ty, shared: bool) -> Option<bool> {
        let name = con_name(self.root(t));
        let both = ["Vec", "Array", "VecDeque", "LinkedList", "HashMap", "BTreeMap", "Option", "Result"].contains(&name.as_str());
        let only_shared = ["BinaryHeap", "HashSet", "BTreeSet", "Receiver", "std::Path", "std::PathBuf"].contains(&name.as_str());
        Some(both && !is_own(self.root(t)) || only_shared && shared || !shared && self.iterates(t))
    }

    // An `Option<Vec<T>>` can be collected from what gives an `Option<T>`, and a `Result<i32, E>` be the sum of such.
    fn is_carried(&self, t: &Ty, tr: &str, to: &Ty) -> bool {
        match (self.root(t), self.root(to)) {
            (Ty::Con(n, xs), Ty::Con(m, ys)) => n == m && (xs.len() < 2 || self.said(&xs[1]) == self.said(&ys[1])) && self.fits(&xs[0], tr, &vec![ys[0].clone()]),
            _ => false,
        }
    }

    // Does this hold for each part of two tuples?
    fn by_parts(&self, t: &Ty, to: &Ty, holds: &dyn Fn(&Ty, &Ty) -> bool) -> bool {
        match (self.root(t), self.root(to)) {
            (Ty::Con(n, xs), Ty::Con(m, ys)) => n == "tuple" && m == "tuple" && xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| holds(x, y)),
            _ => false,
        }
    }

    // `a + b` and the like.
    fn computes(&self, a: &str, tr: &str, b: &str) -> bool {
        let assigns = tr.ends_with("Assign");
        let op = tr.trim_end_matches("Assign");
        if ["Neg", "Not"].contains(&op) {
            return true;
        }
        if assigns && a.starts_with('&') {
            return false;
        }
        let (x, y) = (a.strip_prefix('&').unwrap_or(a), b.strip_prefix('&').unwrap_or(b));
        let bits = ["BitAnd", "BitOr", "BitXor"].contains(&op);
        if op == "Shl" || op == "Shr" {
            return is_int(x) && is_int(y) || !number(x) && x != "bool" && x == "Wrapping" && y == "usize";
        }
        if number(x) || x == "bool" {
            let same = x == y && if bits { !is_float(x) } else { x != "bool" };
            return same || !assigns && op == "Mul" && a == "u32" && b == "Duration";
        }
        let set = a.starts_with("&HashSet<") || a.starts_with("&BTreeSet<");
        if set {
            return a == b && (bits || op == "Sub");
        }
        op == "Add" && matches!((a, b), ("String" | "Cow<str>", "&str") | ("Cow<str>", "Cow<str>"))
    }

    fn made_from(&self, t: &Ty, from: &Ty, a: &str, b: &str) -> Option<bool> {
        if a == b {
            return Some(true);
        }
        if number(a) && (number(b) || ["bool", "char"].contains(&b)) || a == "char" && (number(b) || b == "bool") {
            return Some(widens(b, a));
        }
        let (t, from) = (self.root(t), self.root(from));
        let first = |t: &Ty| match t {
            Ty::Con(_, args) => args.first().cloned().unwrap_or(unit()),
            _ => unit(),
        };
        let x = first(t);
        let item = self.said(&x);
        let clones = |t: &Ty| self.fits(t, "Clone", &Vec::new());
        // `&str`, `&[T]` and the like, and who owns one.
        let owner = |b: &str| match b {
            "str" => "String".to_string(),
            "Path" => "PathBuf".to_string(),
            "OsStr" => "OsString".to_string(),
            "CStr" => "CString".to_string(),
            _ => format!("Vec<{}>", b.trim_start_matches('[').trim_end_matches(']')),
        };
        let lent = b.strip_prefix("&mut ").or(b.strip_prefix('&'));
        let whole = |t: &Ty| is_slice(t) || is_plain_text(&self.said(t));
        let array = |of: &str| b.starts_with(&format!("Array<{},", of)) && matches!(from, Ty::Con(_, _));
        let parts = |t: &Ty| is_slice(t).then(|| first(self.root(t))); // of a slice
        Some(match a.split('<').next().unwrap_or("") {
            "()" | "Ordering" | "bool" | "str" => false,
            n if number(n) || n == "char" => b == "!" || b == format!("NonZero<{}>", n) || [("u32", "Ipv4Addr"), ("u128", "Ipv6Addr")].contains(&(n, b)),
            "String" => ["char", "&str", "&mut str", "&String", "Box<str>", "Cow<str>"].contains(&b),
            // (The lender has to be cloned for that.)
            "Box" | "Rc" | "Arc" if whole(&x) => {
                let kept = lent == Some(&item) || b == owner(&item) || b == format!("Cow<{}>", item) || !a.starts_with("Box") && b == format!("Box<{}>", item);
                let bytes = item == "[u8]" && b == a.replace("[u8]", "str");
                kept && parts(&x).is_none_or(|p| lent.is_none() || clones(&p)) || bytes || parts(&x).is_some_and(|p| array(&self.said(&p)))
            }
            "Pin" => item.starts_with("Box<") && b == item,
            n if n.starts_with("Atomic") => n[6..].to_lowercase() == b,
            "Box" if item.starts_with("dyn ") && item.ends_with("Error") => {
                b == a || ["String", "&str", "Cow<str>"].contains(&b) || !is_dyn(&peel_one(from)) && self.fits(from, "Error", &Vec::new())
            }
            "Box" => b == item,
            "Rc" | "Arc" => b == item || b == format!("Box<{}>", item),
            "Vec" => {
                let of = lent.unwrap_or(b);
                let list = of == format!("[{}]", item) || of.starts_with(&format!("Array<{},", item));
                let same = ["VecDeque", "BinaryHeap"].iter().any(|n| b == format!("{}<{}>", n, item)) || ["Box", "Cow"].iter().any(|n| b == format!("{}<[{}]>", n, item));
                list && (lent.is_some() || of != format!("[{}]", item)) && (lent.is_none() || clones(&x)) || same || item == "u8" && ["&str", "String", "CString"].contains(&b)
            }
            "VecDeque" | "BinaryHeap" => b == format!("Vec<{}>", item) || array(&item),
            "LinkedList" | "HashSet" | "BTreeSet" => array(&item),
            "HashMap" | "BTreeMap" => b.starts_with(&format!("Array<({}),", a.split_once('<').unwrap().1.trim_end_matches('>'))),
            "Cow" if whole(&x) => {
                let borrowed = |o: &str| b == format!("&{}", o) || b == o || b.strip_prefix('&') == Some(o);
                b != item && (b == format!("&{}", item) || borrowed(&owner(&item)) || parts(&x).is_some_and(|p| b.starts_with(&format!("&Array<{},", self.said(&p)))))
            }
            "Option" => b == item || match (self.root(&x), from) {
                (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => self.said(y) == format!("Option<{}>", self.said(x)),
                _ => false,
            },
            "Cell" | "RefCell" | "Mutex" | "RwLock" | "UnsafeCell" | "OnceCell" | "OnceLock" | "Poll" => b == item,
            "PathBuf" | "OsString" => match from {
                Ty::Ref(y) => self.fits(y, "AsRef", &vec![con("std::OsStr")]),
                _ => {
                    let own = if a == "PathBuf" { "Path" } else { "OsStr" };
                    ["String", "OsString", "PathBuf"].contains(&b) || b == format!("Box<{}>", own) || b == format!("Cow<{}>", own)
                }
            },
            "Result" | "Reverse" => false,
            _ if matches!(t, Ty::Ref(_) | Ty::RefMut(_)) => false,
            // `(1, 2)` and `[1, 2]`.
            "Array" | "tuple" if ["Array", "tuple"].contains(&con_name(from).as_str()) => {
                let (list, parts) = if con_name(t) == "Array" { (t, from) } else { (from, t) };
                match (list, parts) {
                    (Ty::Con(_, of), Ty::Con(n, parts)) => n == "tuple" && con_name(&of[1]) == format!("#{}", parts.len()) && parts.iter().all(|p| self.said(p) == self.said(&of[0])),
                    _ => false,
                }
            }
            "Array" => false,
            "NonZero" => b.strip_prefix("NonZero<").is_some_and(|y| widens(y.trim_end_matches('>'), &item)),
            _ => false,
        })
    }
}
