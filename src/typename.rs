// The names rustc has for types, as any::type_name and PhantomData print them.
use std::collections::HashMap;

use crate::ast::{is_slice, Ty};

fn std_home(name: &str) -> &str {
    match name.trim_start_matches("std::") {
        "String" => "alloc::string",
        "Vec" => "alloc::vec",
        "Rc" | "Weak" => "alloc::rc",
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

fn list(args: &[Ty], homes: &HashMap<String, String>) -> String {
    args.iter().map(|a| full_name(a, homes)).collect::<Vec<_>>().join(", ")
}

// `homes` has the full path of everything the program declares itself.
pub fn full_name(t: &Ty, homes: &HashMap<String, String>) -> String {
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
            let mut path = match homes.get(own) {
                Some(p) if home.is_empty() => p.clone(),
                _ if home.is_empty() => own.to_string(),
                _ => format!("{}::{}", home, if own == "FmtError" { "Error" } else { own.trim_start_matches("std::") }),
            };
            if own.len() < n.len() {
                path = format!("dyn {}", path);
            }
            if args.is_empty() { path } else { format!("{}<{}>", path, list(args, homes)) }
        }
        Ty::Ref(t) => format!("&{}", full_name(t, homes)),
        Ty::RefMut(t) => format!("&mut {}", full_name(t, homes)),
        Ty::Fn(args, r) if **r == crate::ast::unit() => format!("fn({})", list(args, homes)),
        Ty::Fn(args, r) => format!("fn({}) -> {}", list(args, homes), full_name(r, homes)),
        other => crate::infer::show(other),
    }
}
