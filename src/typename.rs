// The names rustc has for types, as any::type_name and PhantomData print them.
use std::collections::HashMap;

use crate::ast::{con, is_slice, Ty};
use crate::infer::con_name;

// Where everything the program declares lives, by the name it goes by in the compiler.
#[derive(Clone, Debug, Default)]
pub struct Homes {
    pub paths: HashMap<String, String>,
    pub lifetimes: HashMap<String, usize>, // how many lifetime parameters a type has
}

impl Homes {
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

fn std_home(name: &str) -> &str {
    match name.trim_start_matches("std::") {
        "String" => "alloc::string",
        "Vec" => "alloc::vec",
        "Rc" | "Weak" => "alloc::rcs::rc",
        "Arc" | "ArcWeak" => "alloc::rcs::arc",
        "Box" => "alloc::boxed",
        "Mutex" => "std::sync::poison::mutex",
        "RwLock" => "std::sync::poison::rwlock",
        "Condvar" => "std::sync::poison::condvar",
        "OnceLock" => "std::sync::once_lock",
        "NonNull" => "core::ptr::non_null",
        "MaybeUninit" => "core::mem::maybe_uninit",
        "Cow" => "alloc::borrow",
        "VecDeque" => "alloc::collections::vec_deque",
        "LinkedList" => "alloc::collections::linked_list",
        "BinaryHeap" => "alloc::collections::binary_heap",
        "BTreeMap" => "alloc::collections::btree::map",
        "BTreeSet" => "alloc::collections::btree::set",
        "HashMap" => "std::collections::hash::map",
        "HashSet" => "std::collections::hash::set",
        "Option" => "core::option",
        "Result" => "core::result",
        "Ordering" | "Reverse" => "core::cmp",
        "Cell" | "RefCell" | "UnsafeCell" => "core::cell",
        "OnceCell" => "core::cell::once",
        "Range" | "RangeFrom" | "RangeTo" | "RangeFull" | "RangeInclusive" | "RangeToInclusive" | "Bound" => "core::ops::range",
        "ControlFlow" => "core::ops::control_flow",
        "PhantomData" => "core::marker",
        "ManuallyDrop" => "core::mem::manually_drop",
        "Duration" => "core::time",
        "Wrapping" => "core::num::wrapping",
        "Saturating" => "core::num::saturating",
        "NonZero" => "core::num::nonzero",
        "ParseIntError" | "TryFromIntError" => "core::num::error",
        "FmtError" => "core::fmt",
        _ => "",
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
            if let Some(count) = n.strip_prefix('#') {
                return count.to_string();
            }
            let own = n.strip_prefix("dyn ").unwrap_or(n);
            let home = std_home(own);
            let mut path = match homes.paths.get(own) {
                Some(p) if home.is_empty() => p.clone(),
                _ if home.is_empty() => own.to_string(),
                _ => format!("{}::{}", home, if own == "FmtError" { "Error" } else { if own == "ArcWeak" { "Weak" } else { own.trim_start_matches("std::") } }),
            };
            if own.len() < n.len() {
                path = format!("dyn {}", path);
            }
            let free = homes.lifetimes.get(own).copied().unwrap_or(if own == "Cow" { 1 } else { 0 });
            let mut all = vec!["'_".to_string(); free];
            all.extend(args.iter().map(|a| full_name(a, homes)));
            if all.is_empty() { path } else { format!("{}<{}>", path, all.join(", ")) }
        }
        Ty::Ref(t) => format!("&{}", full_name(t, homes)),
        Ty::RefMut(t) => format!("&mut {}", full_name(t, homes)),
        Ty::Fn(args, r) if **r == crate::ast::unit() => format!("fn({})", list(args, homes)),
        Ty::Fn(args, r) => format!("fn({}) -> {}", list(args, homes), full_name(r, homes)),
        other => crate::infer::show(other),
    }
}
