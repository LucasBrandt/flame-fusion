// Which method is meant.
use super::*;
use crate::facts::{LISTS, OPERATORS};
use crate::select::reach;

// Methods of the library whose types, or whose Ruby, take more than their signature to find out.
pub(super) const AS_METHODS: [&str; 16] = [
    "parse", "try_into", "sum", "product", "collect", "cloned", "copied", "flatten", "transpose", "concat", "join", "connect", "unzip", "or_default", "is", "downcast_mut",
];

// Of std's traits for lending something as something else: what is wanted says which impl it is.
pub(super) fn lends_as(p: &Path) -> bool {
    p.canon.len() == 2 && matches!((p.canon[0].as_str(), p.canon[1].as_str()), ("AsRef", "as_ref") | ("AsMut", "as_mut") | ("Borrow", "borrow") | ("BorrowMut", "borrow_mut"))
}

// What Vec has itself; the rest of what std.rsi says about it is of slices.
pub(super) const OWN_TO_VEC: [&str; 50] = [
    "len", "is_empty", "push", "pop", "insert", "remove", "swap_remove", "truncate", "clear", "append", "drain", "retain", "dedup", "split_off",
    "resize", "capacity", "reserve", "as_slice", "extend_from_slice", "new", "with_capacity", "leak", "retain_mut", "dedup_by", "dedup_by_key",
    "pop_if", "resize_with", "extend_from_within", "splice", "extract_if", "push_mut", "insert_mut", "try_remove", "reserve_exact", "try_reserve",
    "try_reserve_exact", "shrink_to_fit", "shrink_to", "into_boxed_slice", "as_mut_slice", "set_len", "as_ptr", "as_mut_ptr", "into_flattened",
    "spare_capacity_mut", "into_parts", "into_raw_parts", "into_parts_with_allocator", "into_raw_parts_with_allocator", "allocator",
];

// What a VecDeque has like a Vec, in std.rsi only there.
const DEQUE_TOO: [&str; 12] = [
    "capacity", "shrink_to_fit", "shrink_to", "try_reserve", "try_reserve_exact", "resize", "resize_with", "retain_mut", "binary_search", "binary_search_by",
    "binary_search_by_key", "partition_point",
];

// Std's traits of which a type can have several, one for each argument.
pub(super) const OPEN_TO_ALL: [&str; 13] =
    ["PartialEq", "PartialOrd", "AsRef", "AsMut", "Extend", "FromIterator", "Sum", "Product", "Add", "Sub", "Mul", "Div", "Rem"];

// `std.rsi` files what slices can do under Vec. Is this one of those, as far as `&self` goes?
pub(super) fn for_slices(sig: &Sig) -> bool {
    !sig.user && sig.owner == "Vec" && sig.self_kind == SelfKind::Shared && sig.name != "capacity" && sig.name != "as_slice"
}

// Methods std.rsi has for every integer, but Rust only for some; or for none, yet.
pub(super) fn lacks(int: &str, name: &str) -> bool {
    let bytes = name.contains("ascii");
    let nowhere = ["widening_mul", "checked_div_exact", "is_utf8_char_boundary"].contains(&name);
    let unsigned = [
        "checked_signed_diff", "next_power_of_two", "checked_next_power_of_two", "is_power_of_two", "funnel_shl", "funnel_shr", "unchecked_funnel_shl", "unchecked_funnel_shr", "is_multiple_of",
        "bit_width", "div_ceil", "next_multiple_of", "checked_next_multiple_of", "carrying_add", "borrowing_sub", "carrying_mul", "carrying_mul_add",
    ];
    let signed = ["checked_isqrt", "saturating_neg", "unchecked_neg", "signum", "is_positive", "is_negative"];
    nowhere || bytes && int != "u8" || if is_int(int) && !is_signed(int) {
        name.ends_with("abs") || name.ends_with("_unsigned") || signed.contains(&name)
    } else {
        name.ends_with("_signed") || unsigned.contains(&name)
    }
}

// The trait that is meant where Rust itself calls a method, as `==` calls `eq`.
pub(super) fn std_trait_with(name: &str) -> &'static str {
    match name {
        "default" => "Default",
        "clone_from" => "Clone",
        "cmp" => "Ord",
        "eq" | "ne" => "PartialEq",
        "deref" => "Deref",
        "deref_mut" => "DerefMut",
        "from" => "From",
        "from_str" => "FromStr",
        "hash" => "Hash",
        "index_mut" => "IndexMut",
        "into" => "Into",
        "into_iter" => "IntoIterator",
        "try_from" => "TryFrom",
        "into_future" => "IntoFuture",
        _ => "",
    }
}

fn past_refs(key: &str) -> &str {
    let mut rest = key;
    while let Some(next) = rest.strip_prefix("&mut ").or(rest.strip_prefix('&')) {
        rest = next;
    }
    rest
}

// What a reference has if what it leads to does.
const OF_REFERENCES: [&str; 14] = ["clone", "to_string", "eq", "ne", "partial_cmp", "lt", "le", "gt", "ge", "cmp", "max", "min", "clamp", "as_ref"];

// The trait with which two values can be compared like that.
fn of_order(name: &str) -> &'static str {
    match name {
        "cmp" | "max" | "min" | "clamp" => "Ord",
        "partial_cmp" | "lt" | "le" | "gt" | "ge" => "PartialOrd",
        "eq" | "ne" => "PartialEq",
        _ => "",
    }
}

// Where std.rsi has this method if it is not under the name of the type itself.
fn filed_under(n: &str, name: &str) -> Option<&'static str> {
    match n {
        "String" if ["as_bytes", "as_str", "into_bytes", "into_boxed_str"].contains(&name) => Some("str"),
        "VecDeque" if DEQUE_TOO.contains(&name) => Some("Vec"),
        "Array" if ["as_slice", "as_mut_slice", "into_iter"].contains(&name) => Some("Vec"),
        _ => None,
    }
}

// What a number may be of which one would assume that it is an i32, or f64.
fn other_numbers(usual: &Ty) -> &'static [&'static str] {
    if is_con(usual, "f64") { &["f32"] } else { &["i64", "u8", "usize", "u32", "u64", "isize", "i8", "u16", "i16", "i128", "u128"] }
}

// Is it a method that std's traits give any type? Such a one takes a `&V` before `fn clone(self)` or `fn clone(&mut self)` of V itself does.
pub(super) fn std_may_have(name: &str) -> bool {
    const MORE: [&str; 10] = ["to_owned", "hash", "borrow", "borrow_mut", "as_mut", "type_id", "into", "try_into", "into_iter", "len"];
    OF_REFERENCES.contains(&name) || MORE.contains(&name)
}

// What `Iter` has in std.rsi for some of std's own.
fn not_every_iterators(name: &str) -> bool {
    name.starts_with("next_if") || name == "iter" || name != "as_ref" && of_some_iters(name).is_some()
}

// Has this trait of std's, or one that it implies, what every Iterator has by this name?
fn iterator_has(tr: &str, name: &str) -> bool {
    match name {
        "next_back" | "nth_back" | "rfind" | "rfold" | "try_rfold" => tr == "DoubleEndedIterator",
        "len" => tr == "ExactSizeIterator",
        _ if not_every_iterators(name) => false,
        _ => ["Iterator", "DoubleEndedIterator", "ExactSizeIterator", "FusedIterator"].contains(&tr),
    }
}

// What only some of std's iterators have, all of which are one `Iter` here, and which those are: see `Cx::iter_kinds`.
pub(super) const OF_SOME_ITERS: [(&str, &str); 17] = [
    ("as_str", "str::Chars str::CharIndices string::Drain"),
    ("offset", "str::CharIndices"),
    ("allocator", "vec::IntoIter"),
    ("as_slice", "slice::Iter slice::IterMut vec::IntoIter vec::Drain array::IntoIter"),
    ("as_mut_slice", "vec::IntoIter array::IntoIter"),
    ("into_slice", "slice::IterMut"),
    ("as_ref", "slice::Iter slice::IterMut vec::IntoIter vec::Drain string::Drain"),
    ("remainder", "slice::ChunksExact slice::RChunksExact"),
    ("into_remainder", "slice::ChunksExactMut slice::RChunksExactMut"),
    ("peek", "iter::Peekable"),
    ("peek_mut", "iter::Peekable"),
    ("next_if", "iter::Peekable"),
    ("next_if_eq", "iter::Peekable"),
    ("next_if_map", "iter::Peekable"),
    ("next_if_map_mut", "iter::Peekable"),
    ("into_string", ""),
    ("to_string", "char::ToUppercase char::ToLowercase char::EscapeDefault char::EscapeDebug char::EscapeUnicode \
     str::EscapeDefault str::EscapeDebug str::EscapeUnicode ascii::EscapeDefault slice::EscapeAscii"),
];

// Methods of std's that std.rsi does not have, for where a trait of the program's has one by that name; with what std's takes.
// HACKING.md says how to ask rustc for them.
const UNLEARNED: [(&str, &str, SelfKind); 1] = [
    ("Waker", "as_ref", SelfKind::Shared), // gives a LocalWaker, which only a nightly rustc lets anybody name
];

fn is_error(name: &str) -> bool {
    name.starts_with("dyn ") && name.ends_with("Error")
}

fn of_some_iters(name: &str) -> Option<&'static str> {
    OF_SOME_ITERS.iter().find(|(n, _)| *n == name).map(|(_, kinds)| *kinds)
}

// The trait of std's that a method of std.rsi belongs to: "" for what a type has by itself, "?" for what only we have.
fn trait_behind(s: &Sig) -> &'static str {
    let name = s.name.as_str();
    match (s.owner.as_str(), name) {
        ("Iter", _) if of_some_iters(name).is_some() => "",
        ("Iter", "iter" | "intersperse" | "is_partitioned") => "?",
        ("Range" | "tuple", "start_bound" | "end_bound") | ("tuple", "contains") => "RangeBounds",
        ("Iter", "len") => "ExactSizeIterator",
        ("Iter", "next_back" | "nth_back" | "rfold" | "rfind") => "DoubleEndedIterator",
        ("Iter", _) => "Iterator",
        ("Any", "itself" | "map_unchecked" | "get_mut" | "is" | "downcast" | "downcast_ref" | "downcast_mut" | "hash_slice" | "into_future") => "?",
        ("Any", _) if name.starts_with("fmt_") => "?",
        ("Any", "neg") => "Neg",
        ("Any", "not") => "Not",
        ("Any", _) if !op_trait(name).is_empty() => op_trait(name),
        ("Any", "borrow") => "Borrow",
        ("Any", "borrow_mut") => "BorrowMut",
        ("Any", "try_into") => "TryInto",
        ("Any", "max" | "min" | "clamp") => "Ord",
        ("Any", "assert_receiver_is_total_eq") => "Eq", // what `derive` asks of all there is
        ("Any", "type_id") => "Any",
        ("Any" | "Rc", "as_ref") => "AsRef",
        ("Any" | "Vec", "as_mut") => "AsMut",
        (_, "clone") => "Clone",
        (_, "into_iter") => "IntoIterator",
        (_, "to_string") => "ToString",
        (_, "to_owned" | "clone_into") => "ToOwned",
        ("Any", _) => std_trait_with(name),
        ("Layout", "extend") => "",
        (_, "extend") => "Extend",
        ("String" | "Vec", "write_str" | "write_char" | "write_fmt" | "write_all" | "flush") => "std::fmt::Write",
        _ => "",
    }
}

// What rustc tries first.
fn rank(kind: SelfKind) -> usize {
    match kind {
        SelfKind::Static => 0,
        SelfKind::Value => 1,
        SelfKind::Shared => 2,
        SelfKind::Mut => 3,
    }
}

// The methods of Iterator that take it as it is.
const BY_VALUE: [&str; 47] = [
    "count", "last", "step_by", "chain", "zip", "map", "for_each", "filter", "filter_map", "enumerate", "peekable", "skip_while", "take_while", "map_while", "skip", "take",
    "scan", "flat_map", "flatten", "fuse", "inspect", "collect", "partition", "fold", "reduce", "max_by_key", "max_by", "min_by_key", "min_by", "rev", "unzip", "copied",
    "cloned", "cycle", "sum", "product", "cmp", "partial_cmp", "eq", "ne", "lt", "le", "gt", "ge", "is_sorted", "is_sorted_by", "is_sorted_by_key",
];

// What rustc's search finds at one step.
pub(super) enum Step {
    Found(usize, Ty, bool, Option<Ty>), // see by_rule
    Nothing, // of the program's; and std has nothing by that name
    Unsure,
}

impl Cx {
    pub fn under(&self, key: &str, name: &str) -> Vec<usize> {
        match self.methods.get(&format!("{}::{}", key, name)) {
            Some(ids) if self.only_of.get() != "" && crate::parser::std_trait_of(name) == self.only_of.get() => {
                ids.iter().copied().filter(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == self.only_of.get()).collect()
            }
            Some(ids) if !self.only_named.borrow().is_empty() => {
                let of = self.only_named.borrow();
                ids.iter().copied().filter(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == *of).collect()
            }
            Some(ids) if self.is_sealed(key) => ids.iter().copied().filter(|i| self.may_be_promised(*i, key)).collect(),
            Some(ids) if *self.hides.borrow() == key => ids.iter().copied().filter(|i| !self.sigs[*i].user || !self.sigs[*i].trait_name.is_empty()).collect(),
            Some(ids) => ids.clone(),
            None if self.unread.contains(name) => std::panic::resume_unwind(Box::new(Missing(name.to_string()))),
            None => Vec::new(),
        }
    }

    // (See `seal`.)
    fn is_sealed(&self, key: &str) -> bool {
        self.sealing.borrow().as_ref().is_some_and(|(of, _)| of.iter().any(|n| past_refs(key) == past_refs(n)))
    }

    // Of what a T has beyond the promises of the program's traits: is this there for everybody, or by a trait of std's?
    fn may_be_promised(&self, id: usize, key: &str) -> bool {
        let s = &self.sigs[id];
        if s.user { !s.trait_name.is_empty() && !self.own_trait(&s.trait_name) || self.is_for_all(id) || self.is_for_refs(id, key) } else { !trait_behind(s).is_empty() }
    }

    // `key_of` for a type of which not all may be said yet: what `&f(x)` leads to is only what `f` was found to give.
    fn key_now(&self, t: &Ty) -> String {
        match t {
            Ty::Ref(x) => format!("&{}", self.key_now(self.root(x))),
            Ty::RefMut(x) => format!("&mut {}", self.key_now(self.root(x))),
            _ => key_of(t),
        }
    }

    pub(super) fn in_trait(&self, trait_name: &str, name: &str) -> Vec<usize> {
        let ids = self.under(trait_name, name);
        if !ids.is_empty() {
            return ids;
        }
        if let Some(t) = self.traits.get(trait_name) {
            for s in &t.supers {
                let found = self.in_trait(&con_name(s), name);
                if !found.is_empty() {
                    return found;
                }
            }
        }
        Vec::new()
    }

    // Does the function being checked see what only the module `home` sees?
    pub(super) fn sees(&self, seen_in: Option<usize>) -> bool {
        let Some(home) = seen_in else { return true };
        if !self.strict.get() || self.in_lib || self.scope_of.to == 0 {
            return true;
        }
        let mut m = self.scope_of.home;
        loop {
            let up = self.names.list[m].parent;
            if m == home || up == m {
                return m == home;
            }
            m = up;
        }
    }

    // `bytes.split(..)` only means BufRead::split where BufRead is imported.
    pub(super) fn can_call(&self, trait_name: &str) -> bool {
        if (self.std_first.get() || !self.only_of.get().is_empty()) && self.own_trait(trait_name) {
            return false;
        }
        if self.vouched.borrow().contains(trait_name) {
            return true;
        }
        if self.strict.get() && self.traits.contains_key(trait_name) {
            if self.trait_of == trait_name {
                return true;
            }
            return self.traits_here().contains(trait_name);
        }
        self.in_lib || !is_lib(trait_name) || self.in_scope.contains(trait_name)
    }

    fn traits_here(&self) -> Rc<HashSet<String>> {
        // Two blocks can each import a trait with the same method.
        let id = self.asked_at.get();
        if id == 0 || self.scope_of.to == 0 && !self.trait_blocks.contains_key(&id) {
            return self.traits_within(self.scope_of);
        }
        // Without an entry it is in no block that declares or imports anything.
        let home = self.trait_blocks.get(&id).copied().unwrap_or(self.scope_of.home);
        self.traits_within(Within { home, from: 0, to: 0 })
    }

    pub(super) fn traits_within(&self, scope: Within) -> Rc<HashSet<String>> {
        let known = self.scopes.borrow().get(&scope).cloned();
        known.unwrap_or_else(|| {
            let found = Rc::new(self.names.traits_at(&scope));
            self.scopes.borrow_mut().insert(scope, Rc::clone(&found));
            found
        })
    }

    // `impl Clone for Box<Mine>`, and this is one of these, or a Box or a Pin around it.
    pub fn clones_as_box(&self, t: &Ty) -> bool {
        let mut t = self.raw(t);
        while is_own(&t) || is_mark(&t, "Pin") {
            let inside = self.raw(&peel_one(&t));
            if is_held(&t) && self.fits(&con1("Box", inside.clone()), "Clone", &Vec::new()) || is_mark(&t, "Box") && self.fits(&t, "Clone", &Vec::new()) {
                return true;
            }
            t = inside;
        }
        false
    }

    // What a Box or an Arc has by itself: impls for it, and for every type.
    pub(super) fn lookup_own(&self, t: &Ty, name: &str) -> Vec<usize> {
        self.own_ones(t, name, false)
    }

    // `all` of them, or those from the first place that has any.
    fn own_ones(&self, t: &Ty, name: &str, all: bool) -> Vec<usize> {
        let mut out = Vec::new();
        for key in keys_of(t) {
            out.extend(self.under(&key, name).into_iter().filter(|id| {
                let s = &self.sigs[*id];
                let mut map = HashMap::new();
                s.user && !s.in_trait && self.can_call(&s.trait_name) && self.matches_here(s, t, &mut map) && self.bounds_hold(&s.bounds, &map)
            }));
            if !all && !out.is_empty() {
                return out;
            }
        }
        for tr in self.trait_methods.get(name).unwrap_or(&Vec::new()) {
            // (`implements` would look into the Box, and say yes to anything it does not know yet.)
            let has = self.own_trait(tr) && self.can_call(tr) && !out.iter().any(|i: &usize| self.sigs[*i].trait_name == *tr) && self.fits_inner(t, tr, &Vec::new());
            if has {
                out.extend(self.under(tr, name));
                if !all {
                    break;
                }
            }
        }
        out
    }

    // Every method called `name` that exists on exactly this type, best candidates first.
    // Only those that can be called as a method: `a.max(b)` is not some trait's `fn max() -> Self`.
    // `around` is what the thing is in: `self: Box<Self>` and `self: Rc<Self>` take only that.
    pub(super) fn with_self(&self, ids: Vec<usize>, around: &str) -> Vec<usize> {
        if ids.is_empty() {
            return ids;
        }
        let fits = |s: &Sig| s.self_kind != SelfKind::Static && (around == "Box" || !s.boxed) && s.recv.as_ref().is_none_or(|t| ["", around].contains(&right_around(t, &s.self_ty)));
        ids.into_iter().filter(|i| !self.sigs[*i].user || fits(&self.sigs[*i])).collect()
    }

    // std.rsi knows methods that rustc would not find on this very type: they are unstable, those of some
    // other T, or of one kind of iterator. A trait of the program's that has one by that name comes first.
    pub(super) fn gives_way(&self, id: usize, t: &Ty) -> bool {
        let s = &self.sigs[id];
        let item = match t {
            Ty::Con(_, args) if !args.is_empty() => con_name(&self.shallow(&args[0])),
            _ => String::new(),
        };
        let name = s.name.as_str();
        match s.owner.as_str() {
            "Iter" => {
                name == "intersperse" || name.starts_with("next_if") || name != "as_ref" && of_some_iters(name).is_some()
            }
            "Vec" => {
                if name == "into_flattened" {
                    return item != "Array";
                }
                let bytes = name.contains("ascii") || name == "utf8_chunks";
                bytes && item != "u8" || ["write_all", "write_str", "flush"].contains(&name)
            }
            "Option" | "Result" => match name {
                "as_pin_ref" | "as_pin_mut" => true, // of a `Pin<&Option<T>>`
                "as_deref" => !self.leads_on(t, "Deref"),
                "as_deref_mut" => !self.leads_on(t, "DerefMut"),
                "unzip" => item != "tuple",
                "flatten" => item != s.owner,
                "transpose" => item != "Option" && item != "Result",
                _ => false,
            },
            "Int" | "UInt" => lacks(&key_of(t), name),
            "str" => name == "as_str" && is_con(t, "str"),
            "Layout" => name == "padding_needed_for",
            "Rc" => name == "downcast" && item != "dyn Any",
            n if n.starts_with("Atomic") => name == "fetch_not" && n != "AtomicBool",
            "LinkedList" => ["retain", "retain_mut"].contains(&name),
            _ => false,
        }
    }

    // Is what is in this Option or Result something that leads to something else?
    fn leads_on(&self, t: &Ty, tr: &str) -> bool {
        let Ty::Con(_, args) = t else { return true };
        let x = self.own(&args[0]);
        match &x {
            Ty::Ref(_) => tr == "Deref",
            Ty::RefMut(_) | Ty::Var(_) => true,
            _ if is_own(&x) => tr == "Deref" || !is_arc(&x),
            _ => match con_name(&x).as_str() {
                "Vec" => !is_slice(&x),
                "String" | "std::OsString" | "std::PathBuf" | "Ref" | "RefMut" | "PeekMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" => true,
                "Rc" | "Cow" | "std::CString" => tr == "Deref",
                n => self.is_user(n) && self.implements(&x, tr),
            },
        }
    }

    // What the program's own traits have by this name for a `t`.
    pub(super) fn from_own_traits(&self, t: &Ty, name: &str, direct: &[usize]) -> Vec<usize> {
        let direct: Vec<usize> = direct.iter().copied().filter(|i| self.own_trait(&self.sigs[*i].trait_name)).collect();
        if !direct.is_empty() {
            return direct;
        }
        let sealed = self.is_sealed(&key_of(t));
        for tr in self.trait_methods.get(name).into_iter().flatten() {
            if self.own_trait(tr) && self.can_call(tr) && self.implements(t, tr) && self.implements_here(t, tr) {
                let ids: Vec<usize> = self.under(tr, name).into_iter().filter(|i| self.sigs[*i].self_kind != SelfKind::Static && (!sealed || self.is_for_all(*i) || self.is_for_refs(*i, &key_of(t)))).collect();
                if !ids.is_empty() {
                    return ids;
                }
            }
        }
        Vec::new()
    }

    pub fn lookup(&self, t: &Ty, name: &str) -> Vec<usize> {
        let own = self.root(t);
        if is_own(&own) {
            let ids = self.lookup_own(&own, name);
            if !ids.is_empty() {
                return ids;
            }
            return self.lookup(&peel_one(&own), name);
        }
        let t = self.shallow(t);
        let mut key = self.key_now(&t);
        if let Ty::Var(v) = &t {
            key = match self.kinds[*v] {
                'i' => "i32".to_string(),
                'f' => "f64".to_string(),
                _ => return Vec::new(),
            };
        }
        let mut own = Vec::new();
        let mut from_traits = Vec::new();
        for id in self.under(&key, name) {
            let s = &self.sigs[id];
            if s.in_trait || self.dotted.get() && s.self_kind == SelfKind::Static {
                continue; // (`x.extend(..)` is never a function without a `self`)
            }
            if !self.can_call(&s.trait_name) {
                continue;
            }
            let mut map = HashMap::new();
            if self.matches_here(s, &t, &mut map) && self.is_chosen(&s.trait_name, &s.name, &s.bounds, &map) {
                if !s.trait_name.is_empty() {
                    from_traits.push(id)
                } else if if s.user { !self.std_first.get() && self.sees(self.defs[id].seen_in) } else { !self.named.contains_key(name) || self.has_shape(&t, name) } {
                    own.push(id)
                }
            }
        }
        // `impl Hashed for [u8]` and `impl Hashed for Vec<u8>`: a slice has the one, a Vec the other.
        for ids in [&mut own, &mut from_traits] {
            if ids.len() > 1 {
                let t = self.resolved(&t);
                if ids.iter().any(|i| !other_list(&self.sigs[*i].self_ty, &t)) {
                    ids.retain(|i| !other_list(&self.sigs[*i].self_ty, &t));
                }
            }
        }
        // An impl for Vec that leaves this one to the trait next to one for slices that does not.
        if !from_traits.is_empty() {
            let left = |i: &usize| other_list(&self.sigs[*i].self_ty, &self.resolved(&t)) && self.has_exact_impl(&t, &self.sigs[*i].trait_name);
            from_traits.retain(|i| !left(i));
        }
        // What a number can do by itself comes before a trait that calls something the same.
        let mine = !self.in_lib && self.trait_methods.get(name).is_some_and(|l| l.iter().any(|tr| self.own_trait(tr)));
        let contested = mine || !from_traits.is_empty();
        if own.is_empty() && contested && !self.is_sealed(&key) && name != "from" && name != "try_from" && (is_int(&key) || is_float(&key)) {
            if is_int(&key) && !is_signed(&key) {
                own = self.prelude("UInt", name);
            }
            if own.is_empty() {
                own = self.prelude(if is_int(&key) { "Int" } else { "Float" }, name);
            }
        }
        // And every kind of range has this one.
        if own.is_empty() && !from_traits.is_empty() && name == "contains" && is_range(&t) {
            own = self.prelude("Range", name);
        }
        // `impl From<Mine> for u32` comes on top of the conversions u32 already has.
        if (name == "from" || name == "try_from") && !self.is_user(&key) && !from_traits.is_empty() {
            if own.is_empty() {
                own = self.prelude(if is_int(&key) { "Int" } else { "Float" }, name);
                if own.is_empty() || !is_int(&key) && !is_float(&key) {
                    own = self.prelude("Any", name);
                }
            }
            from_traits.extend(own);
            return from_traits;
        }
        // `impl Extend<Mine> for String`: what is given says whose it is, see `pick`.
        if (name == "extend" || name == "from_iter") && !from_traits.is_empty() && own.iter().all(|i| !self.sigs[*i].user) && !self.is_user(&key) {
            return from_traits;
        }
        // std.rsi files slice methods under Vec, but rustc only finds those one deref later,
        // after any trait implemented for Vec itself.
        let sliced = (key == "Vec" || key == "Array") && !own.is_empty() && !self.sigs[own[0]].user && !OWN_TO_VEC.contains(&name) && !is_slice(&t);
        let sliced = sliced && self.sigs[own[0]].owner != "Array";
        if let (true, Some(first)) = (mine, own.first().or(from_traits.first())) {
            let s = &self.sigs[*first];
            let foreign = !s.user || !s.trait_name.is_empty() && !self.own_trait(&s.trait_name);
            if foreign && (own.is_empty() || sliced || self.gives_way(*first, &t)) {
                let mine = self.from_own_traits(&t, name, &from_traits);
                if !mine.is_empty() {
                    return mine;
                }
            }
        }
        if !own.is_empty() && !(sliced && !from_traits.is_empty()) {
            return own;
        }
        if !from_traits.is_empty() {
            return from_traits;
        }
        if key.starts_with("dyn ") {
            let ids = self.in_trait(&key[4..], name);
            if !ids.is_empty() {
                return ids;
            }
        }
        let for_any = if self.for_any.contains(name) || self.unread.contains(name) { blanket_keys(&t) } else { Vec::new() };
        for k in &for_any {
            for id in self.under(k, name) {
                let s = &self.sigs[id];
                if !self.can_call(&s.trait_name) || self.dotted.get() && s.self_kind == SelfKind::Static {
                    continue;
                }
                let mut map = HashMap::new();
                if self.matches(&s.self_ty, &t, &mut map) && self.is_chosen(&s.trait_name, &s.name, &s.bounds, &map) {
                    return vec![id];
                }
            }
        }
        let sealed = self.is_sealed(&key);
        if let Some(ts) = self.trait_methods.get(name) {
            for tr in ts.iter().filter(|tr| self.can_call(tr)) {
                if self.implements(&t, tr) && (!self.own_trait(tr) || self.implements_here(&t, tr)) {
                    let mut ids = self.under(tr, name);
                    ids.retain(|i| (!self.dotted.get() || self.sigs[*i].self_kind != SelfKind::Static) && (!sealed || self.is_for_all(*i) || self.is_for_refs(*i, &key)));
                    if !ids.is_empty() {
                        return ids;
                    }
                }
                // A method that takes `self` by value has to take the reference, not what it points at.
                if self.forwards(&t, tr) {
                    let ids: Vec<usize> = self.under(tr, name).into_iter().filter(|i| self.sigs[*i].self_kind == SelfKind::Value).collect();
                    if !ids.is_empty() {
                        return ids;
                    }
                }
            }
        }
        let fallback = match key.as_str() {
            "String" if !sealed => "str",
            "Array" | "VecDeque" | "LinkedList" => "Vec",
            _ if is_range(&t) => "Range",
            _ => {
                if sealed {
                    ""
                } else if is_int(&key) {
                    let plain = if is_signed(&key) { Vec::new() } else { self.prelude("UInt", name) };
                    if !plain.is_empty() {
                        return plain;
                    }
                    "Int"
                } else if is_float(&key) {
                    "Float"
                } else {
                    ""
                }
            }
        };
        if fallback.is_empty() {
            return Vec::new();
        }
        let ids = self.prelude(fallback, name);
        if ids.is_empty() && fallback == "Vec" {
            // The parts of std written in Rust have some methods for slices, too.
            return self.under("Vec", name).into_iter().filter(|i| is_slice(&self.sigs[*i].self_ty) && self.sigs[*i].trait_name.is_empty()).collect();
        }
        ids
    }

    // `impl<T, E> Option<Result<T, E>> { fn transpose(self) .. }`: std has some methods only for what holds the right
    // thing. For anything else, one that the program has added is meant.
    pub(super) fn has_shape(&self, t: &Ty, name: &str) -> bool {
        let (n, item) = match t {
            Ty::Con(n, a) if (n == "Option" || n == "Result") && !a.is_empty() => (n.as_str(), self.shallow(&a[0])),
            _ => return true,
        };
        let inner = match (name, n) {
            ("cloned" | "copied", _) => return is_borrow(&item) || matches!(item, Ty::Var(_)),
            ("transpose", "Option") | ("flatten", "Result") => "Result",
            ("transpose", _) | ("flatten", _) => "Option",
            _ => return true,
        };
        matches!(item, Ty::Var(_)) || is_con(&item, inner)
    }

    pub(super) fn prelude(&self, key: &str, name: &str) -> Vec<usize> {
        self.under(key, name).into_iter().filter(|i| !self.sigs[*i].user).collect()
    }

    // Several impls of one trait (From<A>, From<B>, Mul<f64>, Mul<V2>...): pick by argument.
    // Is something in `t` not known yet, other than which kind of number it is?
    fn is_vague(&self, t: &Ty) -> bool {
        match self.resolved(t) {
            Ty::Var(v) => self.kinds[v] == 'a',
            Ty::Con(_, args) => args.iter().any(|a| self.is_vague(a)),
            Ty::Ref(x) | Ty::RefMut(x) => self.is_vague(&x),
            other => has_var(&other),
        }
    }

    // By an impl of the program's of From or Into. Then that is what its TryFrom does, whatever other `impl TryFrom` there is.
    pub fn turns_into(&self, from: &Ty, to: &Ty) -> bool {
        let from = self.resolved(from);
        !matches!(from, Ty::Var(_)) && (!self.impls_for(to, "From", &vec![from.clone()]).is_empty() || !self.impls_for(&from, "Into", &vec![to.clone()]).is_empty())
    }

    pub(super) fn pick(&self, on: &Ty, ids: &Vec<usize>, args: &Vec<Ty>, line: usize) -> usize {
        if self.sigs[ids[0]].name == "from" && args.len() == 1 && self.is_itself(on, &args[0]) {
            return self.under("Any", "itself")[0];
        }
        if self.sigs[ids[0]].name == "try_from" && args.len() == 1 && (self.is_itself(on, &args[0]) || self.turns_into(&args[0], on)) {
            return self.under("Any", "try_from")[0];
        }
        // `impl PartialOrd<Bytes> for [u8]` does not stop slices from being compared with slices.
        let std = if line != 0 && !args.is_empty() { self.std_way(on, ids) } else { None };
        if ids.len() == 1 && std.is_none() || args.is_empty() {
            return ids[0];
        }
        // Of `From<i8>` and `From<i32>`, a plain 3 takes the i32.
        if let Ty::Var(v) = self.shallow(&args[0]) {
            if self.kinds[v] != 'a' && ids.len() > 1 {
                let plain = self.full(&args[0]);
                if let Some(id) = ids.iter().find(|i| self.sigs[**i].params.first().is_some_and(|p| *p == plain)) {
                    return *id;
                }
            }
        }
        // `extend<I: IntoIterator<Item = A>>` and the same for B differ in nothing but the bound.
        for (arg, strict) in [(self.own(&args[0]), true), (self.shallow(&args[0]), true), (self.own(&args[0]), false), (self.shallow(&args[0]), false)] {
            for id in ids {
                let s = &self.sigs[*id];
                let mut map = HashMap::new();
                self.matches(&s.self_ty, on, &mut map); // `T` may be settled by the type already
                if s.params.is_empty() || !self.matches(&s.params[0], &arg, &mut map) {
                    continue;
                }
                if strict && other_list(&strip(&s.params[0]), &self.resolved(&strip(&arg))) {
                    continue; // a slice, and there are `From<&Vec<A>>` and `From<&[A]>`
                }
                if !strict && std.is_some() && matches!(s.params[0], Ty::Param(_)) && !self.is_vague(&arg) {
                    continue; // `v.extend(&[1])` is std's, with an `impl Extend<Mine> for Vec<u8>` next to it
                }
                // `From<A>` and `From<Vec<A::Item>>`: a Vec is only an A if A's bounds say so.
                let p = self.renormalize(&subst(&s.params[0], &map));
                if !strict || self.matches(&p, &arg, &mut map) && self.bounds_hold(&s.bounds, &map) {
                    return *id;
                }
            }
        }
        let arg = self.shallow(&args[0]);
        if let (Some(id), false) = (std, self.is_vague(&args[0])) {
            return id;
        }
        let want = con_name(&self.full(&arg));
        for id in ids {
            let s = &self.sigs[*id];
            if !s.params.is_empty() {
                let have = con_name(&s.params[0]);
                let text = (have == "str" && want == "String") || (have == "String" && want == "str");
                if have == want || text {
                    return *id;
                }
            }
        }
        if self.beside_default(on, ids[0]).is_some() {
            return ids[0]; // that is seen to later
        }
        if line != 0 && ids.iter().all(|i| self.sigs[*i].user) && !has_var(&self.resolved(&arg)) && !has_var(&self.resolved(on)) {
            let name = &self.sigs[ids[0]].name;
            die(line, &format!("cannot tell which `{}` of `{}` takes a `{}`", name, show(&self.full(on)), show(&self.full(&arg))));
        }
        ids[0]
    }

    // `impl From<T> for T`, and `for Box<T>`, which is the same to Ruby: is `x` for `T::from(x)` a T already?
    pub(super) fn is_itself(&self, on: &Ty, x: &Ty) -> bool {
        let (on, x) = (self.resolved(&self.own(on)), self.resolved(&self.own(x)));
        if !self.is_user(&con_name(&on)) || has_var(&on) {
            return false;
        }
        let (on, x) = (self.full_own(&on), self.full_own(&x));
        on == x || matches!(&on, Ty::Con(n, of) if n == "Box" && of[0] == x)
    }

    // `V::from(x)` with `From<u8>` and `From<i32>`, and x some number that may turn out to be either: the
    // impls to choose from once that is known.
    pub(super) fn number_froms(&self, id: usize, arg: &Ty) -> Vec<usize> {
        let open = matches!(self.shallow(arg), Ty::Var(v) if self.kinds[v] != 'a');
        let s = &self.sigs[id];
        if !open || !s.user || s.trait_name != "From" {
            return Vec::new();
        }
        let numbers = |i: &usize| {
            let of = &self.sigs[*i];
            of.trait_name == "From" && of.self_ty == s.self_ty && of.generics.is_empty() && of.params.first().is_some_and(|p| self.matches(p, arg, &mut HashMap::new()))
        };
        let found: Vec<usize> = self.under(&key_of(&s.self_ty), "from").into_iter().filter(numbers).collect();
        if found.len() > 1 && found.contains(&id) { found } else { Vec::new() }
    }

    // Std's own version of a method that the program implements for one of std's types, with
    // another type for the argument.
    pub(super) fn std_way(&self, on: &Ty, ids: &Vec<usize>) -> Option<usize> {
        let key = key_of(&strip(&self.shallow(on)));
        let theirs = ids.iter().all(|i| self.sigs[*i].user && !self.sigs[*i].trait_args.is_empty() && !self.own_trait(&self.sigs[*i].trait_name));
        let name = self.sigs[ids[0]].name.clone();
        // Or what the compiler derived, next to an `impl PartialEq<Other>`.
        let derived = match name.as_str() {
            "eq" | "ne" => self.derives(&key, "PartialEq"),
            "partial_cmp" | "lt" | "le" | "gt" | "ge" => self.derives(&key, "PartialOrd"),
            _ => false,
        };
        if self.is_user(&key) && !derived || !theirs {
            return None;
        }
        let kind = if is_int(&key) { "Int" } else if is_float(&key) { "Float" } else { key.as_str() };
        self.prelude(kind, &name).first().copied().or(self.prelude("Any", &name).first().copied())
    }

    // What `*x` runs. A trait of the program's can have a function called `deref` as well.
    pub fn deref_callee(&mut self, t: &Ty, name: &str) -> Option<Callee> {
        let tr = if name == "deref" { "Deref" } else { "DerefMut" };
        let theirs = self.lookup_all(t, name).into_iter().any(|i| self.sigs[i].user && self.sigs[i].trait_name == tr);
        if theirs { self.callee_in(t, &con(tr), name) } else { None }
    }

    // For the code generator: the method `name` on `t`, once all types are known.
    pub fn callee(&mut self, t: &Ty, name: &str, args: &Vec<Ty>) -> Option<Callee> {
        let mut ids: Vec<usize> = self.lookup(t, name).into_iter().filter(|i| self.sigs[*i].user).collect();
        let tr = std_trait_with(name);
        if !tr.is_empty() && ids.iter().any(|i| self.sigs[*i].trait_name != tr) {
            // `"5".parse::<Id>()` is FromStr's, whatever else of Id's is called from_str.
            ids = self.lookup_all(t, name).into_iter().filter(|i| self.sigs[*i].user && self.sigs[*i].trait_name == tr).collect();
        }
        // Whoever asks here wants what a trait of std's says, and not a method of the type's own by that name.
        let tr = match name {
            "max" | "min" | "clamp" => "Ord",
            "partial_cmp" | "lt" | "le" | "gt" | "ge" => "PartialOrd",
            "extend" => "Extend",
            "finish" => "Hasher",
            "build_hasher" => "BuildHasher",
            "poll" => "Future",
            "start_bound" | "end_bound" => "RangeBounds",
            "sum" => "Sum",
            "product" => "Product",
            "from_iter" => "FromIterator",
            "next" => "Iterator",
            _ => "",
        };
        let from = |cx: &Cx, i: usize| cx.sigs[i].trait_name.rsplit("::").next() == Some(tr) && !cx.own_trait(&cx.sigs[i].trait_name);
        let adds = matches!(tr, "Sum" | "Product") && ids.is_empty(); // a number, which has std's as well
        if !tr.is_empty() && (adds || ids.iter().any(|i| !from(self, *i))) {
            let right: Vec<usize> = self.lookup_all(t, name).into_iter().filter(|i| self.sigs[*i].user && from(self, *i)).collect();
            if !right.is_empty() {
                ids = right;
            }
        }
        if ids.is_empty() {
            return None;
        }
        let id = self.pick(t, &ids, args, 0);
        let inst = self.inst(id, Some(t.clone()), &Vec::new());
        for (p, a) in inst.params.iter().zip(args) {
            self.unify(p, a);
        }
        self.solve_pending();
        Some(self.close(&inst.callee))
    }

    // `impl Borrow<str> for Name`, or `Borrow<[T]>`: such a thing can be joined.
    pub fn lends_text(&self, t: &Ty) -> Option<Ty> {
        if !self.is_user(&con_name(t)) {
            return None;
        }
        self.lookup_all(t, "borrow").into_iter().find_map(|i| {
            let s = &self.sigs[i];
            let mut map = HashMap::new();
            if !s.user || s.trait_name != "Borrow" || s.trait_args.len() != 1 || !self.matches(&s.self_ty, t, &mut map) {
                return None;
            }
            let lent = subst(&s.trait_args[0], &map);
            if ["str", "String", "Slice", "Vec", "Array"].contains(&con_name(&lent).as_str()) { Some(lent) } else { None }
        })
    }

    // Which `impl FromIterator<X> for ..` makes a `t` out of these items. More than one can fit as long
    // as not everything is known.
    pub(super) fn collectors(&self, t: &Ty, item: &Ty) -> Vec<usize> {
        let fits = |i: &usize| {
            let s = &self.sigs[*i];
            let mut map = HashMap::new();
            s.user && s.trait_name == "FromIterator" && s.trait_args.len() == 1 && self.matches(&s.self_ty, t, &mut map) && self.matches(&s.trait_args[0], item, &mut map)
        };
        let found: Vec<usize> = self.lookup_all(t, "from_iter").into_iter().filter(fits).collect();
        if found.len() < 2 {
            return found;
        }
        // `impl<T: Into<V>> FromIterator<T>` and `impl<K: Into<String>, T: Into<V>> FromIterator<(K, T)>`
        let vouched: Vec<usize> = found.iter().copied().filter(|i| {
            let s = &self.sigs[*i];
            let mut map = HashMap::new();
            self.matches(&s.self_ty, t, &mut map) && self.matches(&s.trait_args[0], item, &mut map) && self.bounds_hold(&s.bounds, &map)
        }).collect();
        if vouched.is_empty() { found } else { vouched }
    }

    pub fn from_iter(&mut self, t: &Ty, from: &Ty) -> Option<Callee> {
        let item = self.item_of(from)?;
        let found = self.collectors(t, &item);
        let inst = self.inst(*found.first()?, Some(t.clone()), &Vec::new());
        self.unify(&inst.params[0], from);
        self.solve_pending();
        Some(self.close(&inst.callee))
    }

    // A trait of the program's own. Std's are implemented for every Box, as far as they go.
    pub fn own_trait(&self, name: &str) -> bool {
        self.is_user_trait(name) && !is_lib(name)
    }

    // Where a method of a trait of the program's is declared, if it is called on a number of which nobody
    // knows yet what type it has.
    pub(super) fn of_number(&self, t: &Ty, sig: usize) -> Option<usize> {
        if !matches!(self.shallow(t), Ty::Var(v) if self.kinds[v] != 'a') || !self.own_trait(&self.sigs[sig].trait_name) {
            return None;
        }
        self.in_trait(&self.sigs[sig].trait_name, &self.sigs[sig].name).into_iter().find(|i| self.sigs[*i].in_trait)
    }

    // If only one type of number has the trait, then that is what it is.
    pub(super) fn ask_number(&mut self, c: &Callee) {
        let sig = self.sigs[c.sig].clone();
        self.pending.push(Pending::Bound(c.self_ty.clone(), Ty::Con(sig.trait_name.clone(), c.args[..sig.n_impl].to_vec())));
    }

    // `T: As<u8> + As<f32>`: the method of the bound that takes `first`, its first argument. If that does not
    // decide it, the call goes to the trait's declaration, and `close` finds the impl.
    pub(super) fn told_twice(&self, tag: &str, recv: &Ty, bound: &Ty, name: &str, first: Option<&Ty>) -> Option<(usize, Option<Ty>)> {
        let tr = con_name(bound);
        let mut told: Vec<(usize, Ty)> = Vec::new();
        for b in self.promises(tag) {
            if con_name(&b) == tr && !told.iter().any(|t| t.1 == b) {
                told.push((self.select(recv, &tr, &payload(&b), name)?, b));
            }
        }
        if told.len() < 2 {
            return None;
        }
        if let Some(t) = first {
            told.retain(|(id, b)| {
                let s = &self.sigs[*id];
                let given = if s.in_trait { s.generics.iter().cloned().zip(payload(b)).collect() } else { HashMap::new() };
                s.params.first().is_none_or(|p| self.matches(&subst(p, &given), t, &mut HashMap::new()))
            });
        }
        if let [(id, b)] = told.as_slice() {
            return Some((*id, Some(b.clone())));
        }
        self.in_trait(&tr, name).into_iter().find(|i| self.sigs[*i].in_trait).filter(|_| self.own_trait(&tr)).map(|id| (id, None))
    }

    // `impl Tr<A> for S` has a `name` of its own, and `impl Tr<B> for S` goes with the trait's: that one. Which it is
    // has to be left to `close` then, once it is clear what the trait's arguments are.
    pub(super) fn beside_default(&self, on: &Ty, id: usize) -> Option<usize> {
        let s = &self.sigs[id];
        if s.in_trait || !s.user || s.trait_args.is_empty() || !self.own_trait(&s.trait_name) {
            return None;
        }
        let decl = self.in_trait(&s.trait_name, &s.name).into_iter().find(|i| self.sigs[*i].in_trait && self.sigs[*i].has_body)?;
        let fits = |t: &Ty, bounds: &Vec<Generic>| {
            let mut map = HashMap::new();
            self.matches(t, on, &mut map) && self.bounds_hold(bounds, &map)
        };
        let all = self.impls.get(&s.trait_name)?.iter().filter(|i| i.user && fits(&i.self_ty, &i.bounds)).count();
        if all < 2 {
            return None;
        }
        let own = self.lookup_all(on, &s.name).into_iter().filter(|i| self.sigs[*i].trait_name == s.trait_name && !self.sigs[*i].in_trait && fits(&self.sigs[*i].self_ty, &self.sigs[*i].bounds)).count();
        if own < all { Some(decl) } else { None }
    }

    // `let n: u8 = x.as_()`, with `impl As<u8>` and `impl As<f32>`: only the result will tell which. Then
    // the call goes to the trait's declaration, and `close` finds the impl.
    pub(super) fn undecided(&mut self, res: &Res, args: &Vec<Expr>) -> Option<usize> {
        let s = self.sigs[res.callee.sig].clone();
        if s.in_trait || !s.user || !self.own_trait(&s.trait_name) || self.traits.get(&s.trait_name).map(|t| t.generics.is_empty()).unwrap_or(true) && !has_var(&self.resolved(&res.recv)) {
            return None;
        }
        let mut ids: Vec<usize> = self.lookup_all(&res.recv, &s.name).into_iter().filter(|i| self.sigs[*i].trait_name == s.trait_name && !self.sigs[*i].in_trait).collect();
        if res.bound.is_some() {
            return None;
        }
        if let Some(decl) = self.beside_default(&res.recv, res.callee.sig) {
            return Some(decl);
        }
        if ids.len() > 1 && !args.is_empty() {
            let t = self.infer(&args[0]);
            ids.retain(|i| self.matches(&self.sigs[*i].params[0], &t, &mut HashMap::new()));
            // Of `C<&[T]>` and `C<&Vec<T>>`, the one for just this.
            let t = self.resolved(&t);
            if ids.iter().any(|i| !other_list(&self.sigs[*i].params[0], &t)) {
                ids.retain(|i| !other_list(&self.sigs[*i].params[0], &t));
            }
        }
        if ids.len() < 2 {
            return None;
        }
        if res.bound.is_none() {
            // `(x - y).as_()` with `T: As<f64>`: nothing says any more that this is a T, but if some
            // parameter is of this type, rustc goes by what is known about that.
            let mut told: Vec<Ty> = Vec::new();
            for (tag, _) in &self.given {
                if self.env.get(tag).is_some_and(|t| self.resolved(t) == self.resolved(&res.recv)) {
                    for b in self.promises(tag) {
                        if con_name(&b) == s.trait_name && !told.contains(&b) {
                            told.push(b);
                        }
                    }
                }
            }
            if let [Ty::Con(_, want)] = told.as_slice() {
                let want: Vec<Ty> = want.iter().filter(|a| !is_binding(a)).cloned().collect();
                let fits = ids.iter().find(|i| self.args_fit(&s.trait_name, &self.sigs[**i].trait_args, &want, &res.recv, &mut HashMap::new()));
                if let Some(id) = fits {
                    return Some(*id);
                }
            }
        }
        self.in_trait(&s.trait_name, &s.name).into_iter().find(|i| self.sigs[*i].in_trait)
    }

    // Whether calling something of this type uses it up.
    pub fn is_once(&self, t: &Ty) -> bool {
        if let Some(tag) = self.tag_of(t) {
            return self.promises(&strip_tag(&tag)).iter().any(|b| is_mark(b, "FnOnce"));
        }
        match self.raw(t) {
            Ty::Con(n, _) if n == "once" => true,
            Ty::Con(n, args) if n == "Box" || n == "dynfn" => self.is_once(&args[0]),
            _ => false,
        }
    }

    pub fn edition(&self, id: usize) -> usize {
        self.editions.get(&id).copied().unwrap_or(2021)
    }

    // One particular method, on a type that is fully known.
    pub fn callee_at(&mut self, id: usize, t: &Ty) -> Callee {
        let i = self.inst(id, Some(t.clone()), &Vec::new());
        self.solve_pending();
        self.close(&i.callee)
    }

    pub fn is_user_trait(&self, name: &str) -> bool {
        self.traits.contains_key(name) && !self.std_traits.contains(name)
    }

    // The program's own impls of an operator for `t`. A method that happens to be called `mul` but
    // belongs to another trait is no operator.
    pub(super) fn operator(&self, t: &Ty, method: &str) -> Vec<usize> {
        let ours = |ids: Vec<usize>| ids.into_iter().filter(|i| self.sigs[*i].user && self.sigs[*i].trait_name == op_trait(method)).collect::<Vec<_>>();
        let found = self.lookup(t, method);
        // The type may have a `neg` of its own or of another trait next to that of its `impl Neg`, but `-x` never means that.
        if found.first().is_some_and(|i| self.sigs[*i].user && self.sigs[*i].trait_name != op_trait(method)) { ours(self.lookup_all(t, method)) } else { ours(found) }
    }

    // What `t` uses for one particular trait's method, whatever else shares the name.
    pub fn callee_in(&mut self, t: &Ty, of: &Ty, name: &str) -> Option<Callee> {
        let (tr, args) = (con_name(of), payload(of));
        let ids = self.lookup_all(t, name).into_iter().filter(|i| self.sigs[*i].trait_name == tr).collect::<Vec<_>>();
        // `impl Conv<u8> for S` and `impl Conv<u16> for S`
        let fits = |i: &&usize| !self.sigs[**i].in_trait && self.args_fit(&tr, &self.sigs[**i].trait_args, &args, t, &mut HashMap::new());
        // An impl that does not mention the method has the trait's own.
        let default = ids.iter().find(|i| self.sigs[**i].in_trait);
        let id = *ids.iter().find(fits).or(default).or(ids.first())?;
        let i = self.inst(id, Some(t.clone()), &Vec::new());
        if !args.is_empty() {
            self.settle_bound(&i.callee, of);
        }
        self.solve_pending(); // `impl<T, P: Parser<Value = T>>`: only that says what T is
        Some(self.close(&i.callee))
    }

    // The supertraits of `name<args>`, with what they are for.
    pub fn supers_of(&self, name: &str, args: &[Ty]) -> Vec<(String, Vec<Ty>)> {
        let Some(def) = self.traits.get(name) else { return Vec::new() };
        let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
        def.supers.iter().map(|s| (con_name(s), payload(&self.lower_in(s, &map)))).collect()
    }

    // Like lookup, but keeps every candidate: impls first, then trait defaults.
    pub fn lookup_all(&self, t: &Ty, name: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut others = Vec::new(); // for a slice, where this is a Vec, or the other way round
        let own = self.root(t);
        if is_own(&own) {
            out = self.own_ones(&own, name, true);
            for id in self.lookup_all(&peel_one(&own), name) {
                // What is in a Box may have a method of its own where the `impl<T> Tr for Box<T>` leaves it to the trait.
                let tr = &self.sigs[id].trait_name;
                if !self.own_trait(tr) || !self.fits(&own, tr, &Vec::new()) {
                    out.push(id);
                }
            }
            return out;
        }
        let any = self.for_any.contains(name) || self.unread.contains(name);
        for key in if any { [vec![self.key_now(t)], blanket_keys(t)].concat() } else { vec![self.key_now(t)] } {
            for id in self.under(&key, name) {
                let s = &self.sigs[id];
                let mut map = HashMap::new();
                if !s.in_trait && self.matches(&s.self_ty, t, &mut map) && self.is_chosen(&s.trait_name, &s.name, &s.bounds, &map) {
                    if !other_list(&s.self_ty, &self.resolved(t)) {
                        out.push(id);
                    } else if !self.has_exact_impl(t, &s.trait_name) {
                        others.push(id);
                    }
                }
            }
        }
        out.extend(others);
        if let Some(ts) = self.trait_methods.get(name) {
            for tr in ts {
                if self.implements(t, tr) {
                    out.extend(self.under(tr, name));
                }
            }
        }
        out
    }

    pub fn close(&self, c: &Callee) -> Callee {
        let mut out = self.closed(c);
        // In `impl<T> Tr for fn() -> T`, Self is a pointer, which owns nothing, whatever function it is this time.
        if is_mark(&self.sigs[out.sig].self_ty, "fnptr") && matches!(out.self_ty, Ty::Fn(_, _)) {
            out.self_ty = con1("fnptr", out.self_ty);
        }
        out
    }

    // The `max` of a `&Card` or a `Box<Card>` is that of every Ord, whatever Card has: std's impl for those has only a `cmp`.
    pub(super) fn orders_by_lt(&self, t: &Ty, name: &str) -> bool {
        ["max", "min", "clamp"].contains(&name) && (matches!(t, Ty::Ref(_) | Ty::RefMut(_)) || is_mark(t, "Box")) && self.only_ord(t, name)
    }

    fn only_ord(&self, t: &Ty, name: &str) -> bool {
        let ords = self.impls.get("Ord").into_iter().flatten().filter(|i| i.user);
        let of = con_name(&peel(t));
        self.is_user(&of) && self.under(&of, name).iter().any(|i| self.sigs[*i].trait_name == "Ord") && !ords.map(|i| &i.self_ty).any(|x| matches!(x, Ty::Ref(_) | Ty::RefMut(_)) || is_mark(x, "Box"))
    }

    fn closed(&self, c: &Callee) -> Callee {
        let mut out = Callee { sig: c.sig, args: c.args.iter().map(|a| self.exact(a)).collect(), self_ty: self.full_own(&c.self_ty) };
        let sig = &self.sigs[c.sig];
        if self.orders_by_lt(&out.self_ty, &sig.name) {
            return Callee { sig: self.under("Any", &sig.name)[0], args: Vec::new(), self_ty: out.self_ty };
        }
        if sig.in_trait && !self.own_trait(&sig.trait_name) {
            // (`take` of a `Box<R>` makes a `Take<Box<R>>`.)
            out.self_ty = if sig.self_kind == SelfKind::Value && moves_bytes(&sig.trait_name) { self.exact(&c.self_ty) } else { peel(&out.self_ty) };
        }
        if !sig.in_trait || is_dyn(&out.self_ty) {
            if !sig.user && sig.name == "clone_from" {
                out.self_ty = self.exact(&c.self_ty); // a Pin's is not that of what is in it
            }
            return out;
        }
        // Resolved to the trait's declaration while the type was still open. Now it is not.
        let ids = self.lookup_all(&out.self_ty, &sig.name);
        let roughly = |i: &&usize| self.sigs[**i].trait_args.iter().zip(&out.args).any(|(h, w)| other_list(h, w));
        let ids: Vec<usize> = ids.iter().filter(|i| !roughly(i)).chain(ids.iter().filter(|i| roughly(i))).copied().collect();
        for id in ids {
            let s = &self.sigs[id];
            if s.trait_name == sig.trait_name && !s.in_trait {
                let mut map = HashMap::new();
                self.matches(&s.self_ty, &out.self_ty, &mut map);
                if !self.args_fit(&s.trait_name, &s.trait_args, &out.args[..sig.n_impl].to_vec(), &out.self_ty, &mut map) {
                    continue;
                }
                let own = out.args[sig.n_impl..].to_vec();
                self.settle_map(&s.bounds, &mut map);
                let mut args: Vec<Ty> = Vec::new();
                for g in s.generics.iter().take(s.n_impl) {
                    // Of the I in `impl<I: Iterator> Mine for Peekable<I>` there is only what it iterates over.
                    let spent = |t: &Ty| matches!(t, Ty::Con(n, a) if n == "Iter" && matches!(a.first(), Some(Ty::Proj(of, name, _)) if name == "Item" && **of == Ty::Param(g.clone())));
                    if !map.contains_key(g) && spent(&s.self_ty) {
                        map.insert(g.clone(), peel(&out.self_ty));
                    }
                    // `impl<K, V, S: BuildHasher> Mine for HashMap<K, V, S>`: a type that names no hasher has std's.
                    let hashes = |t: &Ty| matches!(t, Ty::Con(n, a) if (n == "HashMap" && a.len() == 3 || n == "HashSet" && a.len() == 2) && a[a.len() - 1] == Ty::Param(g.clone()));
                    if !map.contains_key(g) && hashes(&s.self_ty) {
                        map.insert(g.clone(), con("std::RandomState"));
                    }
                    match map.get(g) {
                        Some(t) => args.push(t.clone()),
                        None => die(0, &format!("cannot tell what `{}` of this impl is for `{}`", g, show(&out.self_ty))),
                    }
                }
                args.extend(own);
                out.args = args;
                out.sig = id;
                break;
            }
        }
        out
    }

    // The method `name` of a value written as a type parameter: as rustc does, by value first, then
    // by reference. Gives the method, its receiver and the bound it came from.
    pub(super) fn by_bound(&self, t: &Ty, name: &str) -> Option<(usize, Ty, Ty)> {
        self.by_bound_to(t, name, SelfKind::Value)
    }

    // (See `promised_to`.)
    fn by_bound_to(&self, t: &Ty, name: &str, first: SelfKind) -> Option<(usize, Ty, Ty)> {
        let outer = if self.given.is_empty() { None } else { self.sealing.take() };
        let holding = self.holding.replace(false);
        let mut found = self.by_bound_now(t, name, first);
        if let Some((id, _, _)) = found.as_ref().filter(|_| !self.given.is_empty()) {
            let s = &self.sigs[*id];
            // `T: Add + Sum`, where Sum has an `add(&self)`: std's takes the T itself, and is found before that.
            // Or it has been settled that std's comes first, on the way to the T: `cell.borrow().borrow()`.
            if s.user && self.own_trait(&s.trait_name) && (self.std_first.get() || self.std_promise(t, name, first).is_some_and(|by| by < reach(s.self_kind, first))) {
                found = None;
            }
        }
        if outer.is_some() {
            self.sealing.replace(outer);
        }
        self.holding.set(holding);
        found
    }

    // How soon the method is found that one of std's traits has by this name, if that was promised.
    pub(super) fn std_promise(&self, t: &Ty, name: &str, first: SelfKind) -> Option<usize> {
        let (kind, of): (SelfKind, &[&str]) = match name {
            "clone" => (SelfKind::Shared, &["Clone", "Copy"]),
            "clone_from" => (SelfKind::Mut, &["Clone", "Copy"]),
            "to_string" => (SelfKind::Shared, &["Display", "ToString"]),
            "to_owned" => (SelfKind::Shared, &["Clone", "Copy", "ToOwned"]),
            "eq" | "ne" => (SelfKind::Shared, &["PartialEq", "Eq", "PartialOrd", "Ord"]),
            "partial_cmp" | "lt" | "le" | "gt" | "ge" => (SelfKind::Shared, &["PartialOrd", "Ord"]),
            "cmp" => (SelfKind::Shared, &["Ord"]),
            "max" | "min" | "clamp" => (SelfKind::Value, &["Ord"]),
            "into" => (SelfKind::Value, &["Into"]),
            "try_into" => (SelfKind::Value, &["TryInto"]),
            "into_iter" => (SelfKind::Value, &["IntoIterator"]),
            "as_ref" => (SelfKind::Shared, &["AsRef"]),
            "as_mut" => (SelfKind::Mut, &["AsMut"]),
            "hash" => (SelfKind::Shared, &["Hash"]),
            "borrow" => (SelfKind::Shared, &["Borrow", "BorrowMut"]),
            "borrow_mut" => (SelfKind::Mut, &["BorrowMut"]),
            "type_id" => (SelfKind::Shared, &["Any"]),
            "deref" => (SelfKind::Shared, &["Deref", "DerefMut"]),
            "deref_mut" => (SelfKind::Mut, &["DerefMut"]),
            "index" => (SelfKind::Shared, &["Index", "IndexMut"]),
            "index_mut" => (SelfKind::Mut, &["IndexMut"]),
            _ if name.ends_with("_assign") => (SelfKind::Mut, &[]),
            _ => (SelfKind::Value, &[]),
        };
        let op = if of.is_empty() { op_trait(name) } else { "" };
        let iter = self.under("Iter", name).first().map(|i| self.sigs[*i].self_kind);
        if of.is_empty() && op.is_empty() && iter.is_none() {
            return None;
        }
        let promises = self.promises(&strip_tag(&self.known_as(t)?));
        let by_iter = iter.filter(|_| promises.iter().any(|b| iterator_has(&con_name(b), name)));
        let here = |tr: &str| self.std_in_scope(match (tr, name) {
            ("Display", _) => "ToString",
            ("Copy", _) => "Clone",
            ("BorrowMut", "borrow") => "Borrow",
            ("DerefMut", "deref") => "Deref",
            ("IndexMut", "index") => "Index",
            _ => tr,
        });
        // `impl<T> Borrow<T> for T`: some are there for everybody.
        let always = ["into", "try_into", "borrow", "borrow_mut", "type_id"].contains(&name) && here(of[0]);
        let by_name = Some(kind).filter(|_| always || promises.iter().any(|b| matches!(b, Ty::Con(tr, _) if (of.contains(&tr.as_str()) || tr == op && !op.is_empty()) && here(tr))));
        // Much of that a `&T` or `&mut T` has as well, which comes before what takes a T.
        let lifted = match first {
            SelfKind::Shared => by_name.is_some() && OF_REFERENCES.contains(&name),
            SelfKind::Mut => by_iter.is_some() || by_name.is_some() && name != "clone" && OF_REFERENCES.contains(&name),
            _ => false,
        };
        let lifted = lifted || always && first != SelfKind::Value;
        let by = reach(by_name.or(by_iter)?, first);
        Some(if lifted { by.min(1) } else { by })
    }

    fn by_bound_now(&self, t: &Ty, name: &str, first: SelfKind) -> Option<(usize, Ty, Ty)> {
        let (tag, own) = match self.known_as(t) {
            Some(tag) => (tag, self.raw(t)),
            None if !self.given.is_empty() => {
                let inside = unboxed(&self.raw(t))?; // a `Box<T>` leads to a T, which may be a Box itself
                (self.known_as(&inside)?, self.raw(&inside))
            }
            None => return None,
        };
        let cur = if is_own(&own) { own } else { self.shallow(t) };
        if let Some((id, b)) = self.promised_to(&tag, &cur, name, first) {
            return Some((id, cur, b));
        }
        // `impl<T: AsRef<U>> AsRef<U> for &T` is std's, and calls the one that T has.
        let mut inner = if name == "as_ref" || name == "as_mut" { cur.clone() } else { unit() };
        while let Ty::Ref(x) | Ty::RefMut(x) = inner {
            inner = self.shallow(&x);
            if let Some((id, b)) = self.promised(&tag, &inner, name).filter(|(id, _)| self.sigs[*id].user) {
                return Some((id, inner, b));
            }
        }
        for (key, by) in [(format!("&{}", tag), ref_to(cur.clone())), (format!("&mut {}", tag), mut_to(cur))] {
            if let Some((id, b)) = self.promised(&key, &by, name) {
                return Some((id, by, b));
            }
        }
        None
    }

    // What std has by this name for exactly this type, as far as std.rsi knows.
    fn theirs(&self, t: &Ty, name: &str) -> Vec<usize> {
        let n = con_name(t);
        let mut keys = vec![key_of(t)];
        if is_arc(t) {
            keys.push(unshared(&keys[0]).to_string());
        }
        if !is_borrow(t) && !is_own(t) {
            // Where else std.rsi has something that this type has itself.
            let more = |has: bool, key: &str| has.then_some(key.to_string());
            keys.extend(more(is_int(&n) && !is_signed(&n), "UInt"));
            keys.extend(more(is_int(&n), "Int"));
            keys.extend(more(is_float(&n), "Float"));
            keys.extend(more(is_range(t), "Range"));
            keys.extend(filed_under(&n, name).map(|key| key.to_string()));
            keys.extend(more(self.iterates(t), "Iter"));
        }
        if matches!(t, Ty::RefMut(x) if self.iterates(x)) || is_own(t) && !is_arc(t) && self.iterates(&peel_one(t)) {
            keys.push("Iter".to_string());
        }
        keys.push("Any".to_string());
        let has = |id: &usize| {
            let s = &self.sigs[*id];
            if s.owner == "NonNull" && name == "as_mut" {
                return false; // (std's takes a `&mut self`, but for a call it is the pointer that matters, and not where that is)
            }
            if let (true, Some(kinds)) = (is_con(t, "Iter") && !is_own(t), of_some_iters(name)) {
                // (One of which nobody knows the kind is an `impl Iterator`, which has nothing but that.)
                return payload(t).get(2).is_some_and(|k| kinds.split(' ').any(|n| n == con_name(k)));
            }
            let list = s.owner == "Vec" && is_con(t, "Vec") && (is_slice(t) && OWN_TO_VEC.contains(&name) && !["len", "is_empty", "as_ptr", "as_mut_ptr"].contains(&name) || !is_slice(t) && !OWN_TO_VEC.contains(&name));
            let by = if s.trait_name.is_empty() { trait_behind(s) } else { s.trait_name.as_str() };
            match by {
                "?" => n == "dyn Any" && if is_own(t) { name == "downcast" } else { ["downcast_ref", "downcast_mut", "is"].contains(&name) },
                "" => !list && !self.gives_way(*id, t) && self.has_shape(t, name),
                "Any" if n == "dyn Any" && !is_own(t) => false, // that is its own: see `elsewhere`
                tr => self.std_in_scope(tr) && self.std_has(t, tr) && (self.given.is_empty() || self.is_promised_inside(t, tr)),
            }
        };
        let plain = if is_arc(t) { peel_one(t) } else { t.clone() };
        let fits = |id: &usize| {
            let s = &self.sigs[*id];
            let mut map = HashMap::new();
            matches!(s.owner.as_str(), "Any" | "Iter" | "Int" | "UInt" | "Float" | "Range" | "str") || s.owner == "Vec" && !is_con(t, "Vec") || self.matches(&s.self_ty, &plain, &mut map) && self.bounds_hold(&s.bounds, &map)
        };
        let mut found: Vec<usize> = keys.iter().flat_map(|k| self.prelude(k, name)).filter(|id| fits(id) && has(id)).collect();
        if found.is_empty() {
            found = self.beside(t, name);
        }
        found
    }

    // An `Rc<T>` or `Vec<T>` has an Ord only if the T has one, and that has to be promised.
    fn is_promised_inside(&self, t: &Ty, tr: &str) -> bool {
        let of = match tr {
            "ToString" => "Display",
            "ToOwned" => "Clone",
            "Clone" | "Display" | "PartialEq" | "PartialOrd" | "Ord" | "Hash" | "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator" => tr,
            _ => return true,
        };
        if let (Some(tag), true) = (self.known_as(t), self.is_written_as_param(t)) {
            let promised = self.is_promised(&tag, &self.raw(t), of);
            if promised || !tag.starts_with('=') {
                return promised;
            }
        }
        match self.raw(t) {
            Ty::Ref(_) if of == "Clone" => true,
            Ty::Ref(x) | Ty::RefMut(x) => self.is_promised_inside(&x, tr),
            Ty::Con(n, _) if of == "Clone" && ["Rc", "Weak", "Iter"].contains(&n.as_str()) => true,
            Ty::Con(n, _) if n.starts_with("dyn ") || n == "PhantomData" => true,
            Ty::Con(n, _) if of.ends_with("Iterator") && n != "Box" => true, // (what a `Map<..>` holds need not be one)
            Ty::Con(_, of) => of.iter().all(|x| self.is_promised_inside(x, tr)),
            _ => true,
        }
    }

    // What std has for this type that std.rsi does not file under it: with a method of that name in a trait of the program's, it
    // matters. The search that comes after this one knows it if it is `Elsewhere`, and nobody if it is `Unlearned`.
    fn beside(&self, t: &Ty, name: &str) -> Vec<usize> {
        let (what, kind) = if let Some(kind) = self.elsewhere(t, name) { ("Elsewhere", kind) } else if let Some(kind) = self.unlearned(t, name) { ("Unlearned", kind) } else { return Vec::new() };
        self.under(what, match kind {
            SelfKind::Value if name == "into_iter" => name, // (a trait's: until 2024, a boxed slice lets the program's go first)
            SelfKind::Value => "std_by_value",
            SelfKind::Shared => "std_by_ref",
            _ => "std_by_mut",
        })
    }

    fn unlearned(&self, t: &Ty, name: &str) -> Option<SelfKind> {
        if name == "assert_receiver_is_total_eq" {
            return Some(SelfKind::Shared).filter(|_| self.implements(t, "Eq")); // what `derive` asks of all there is
        }
        if is_borrow(t) || is_own(t) {
            return None;
        }
        let n = con_name(t);
        let n = if is_error(&n) { "dyn Error" } else { n.trim_start_matches("std::") };
        let (_, _, kind) = UNLEARNED.iter().find(|(of, m, _)| *m == name && *of == n)?;
        Some(*kind)
    }

    fn elsewhere(&self, t: &Ty, name: &str) -> Option<SelfKind> {
        let within = if is_own(t) { peel_one(t) } else { unborrowed(t).clone() };
        let within = self.shallow(&within);
        let n = con_name(&within);
        let n = n.trim_start_matches("std::");
        let an_error = is_error(n);
        if let "deref" | "deref_mut" | "index" | "index_mut" = name {
            let tr = if name == "index" { "Index" } else { std_trait_with(name) };
            let kind = if name.ends_with("_mut") { SelfKind::Mut } else { SelfKind::Shared };
            // (Of a T, or what is lent of one, only what was promised.)
            let sealed = tr.starts_with("Index") && self.sealing.borrow().as_ref().is_some_and(|(_, tag)| !self.is_promised(tag, &within, tr)) && self.is_sealed(&key_of(&within));
            return Some(kind).filter(|_| self.std_in_scope(tr) && self.std_has(t, tr) && !sealed);
        }
        let by_value = if is_borrow(t) {
            name == "into_iter" && !self.iterates(&within) && (is_slice(&within) || LISTS.contains(&n) || ["Option", "Result", "Receiver"].contains(&n))
        } else if is_own(t) {
            let of_boxes: &[&str] = match n {
                "MaybeUninit" => &["assume_init"],
                _ if is_arc(t) => &[],
                "str" => &["into_string", "into_boxed_bytes"],
                "Vec" if is_slice(&within) => &["into_vec", "into_iter"],
                "Path" => &["into_path_buf"],
                "OsStr" => &["into_os_string"],
                "CStr" => &["into_c_string"],
                _ if an_error => &["downcast"],
                _ => &[],
            };
            of_boxes.contains(&name)
        } else {
            // What a trait object can do is its own, as if it were no trait's.
            return match name {
                "source" | "description" | "is" | "downcast_ref" if an_error => Some(SelfKind::Shared),
                "downcast_mut" if an_error => Some(SelfKind::Mut),
                "type_id" if n == "dyn Any" => Some(SelfKind::Shared),
                "as_mut" if n == "NonNull" => Some(SelfKind::Mut),
                _ => None,
            };
        };
        Some(SelfKind::Value).filter(|_| by_value)
    }

    // `2.pow(3)`, and nobody knows yet what type the 2 has: then rustc does not see what every number can do by itself, and it is the
    // `pow` of a trait of the program's, if a number of that kind has one.
    fn trait_of_open_number(&self, t: &Ty, name: &str) -> Option<usize> {
        let Ty::Var(v) = self.shallow(t) else { return None };
        let all: &[&str] = match self.kinds[v] {
            'i' => &["i32", "i64", "u32", "u64", "usize", "u8", "u16", "i8", "i16", "i128", "u128", "isize"],
            'f' => &["f64", "f32"],
            _ => return None,
        };
        if is_own(&self.raw(t)) || !self.theirs(&con(all[0]), name).first().is_some_and(|i| self.is_inherent(*i)) {
            return None;
        }
        let own = self.trait_methods.get(name)?.iter().filter(|tr| self.own_trait(tr) && self.can_call(tr));
        own.flat_map(|tr| all.iter().map(move |n| (tr, n))).find_map(|(tr, n)| self.select(&con(n), tr, &Vec::new(), name).filter(|i| self.sigs[*i].self_kind != SelfKind::Static))
    }

    // Is it std's for a number of which nobody knows yet what type it has, whichever of them has the trait of the program's?
    fn is_every_numbers(&self, kind: char, name: &str) -> bool {
        let usual = con(if kind == 'i' { "i32" } else { "f64" });
        let Some(id) = self.theirs(&usual, name).into_iter().find(|i| self.sigs[*i].self_kind != SelfKind::Static) else { return false };
        let least = rank(self.sigs[id].self_kind);
        let later = |i: &usize| rank(self.sigs[*i].self_kind) > least || rank(self.sigs[*i].self_kind) == least && self.is_inherent(id);
        self.trait_methods.get(name).is_none_or(|l| l.iter().filter(|tr| self.own_trait(tr) && self.can_call(tr)).all(|tr| self.under(tr, name).iter().all(later)))
    }

    // Is it what a Pin has itself? The search does not see one, only what is pinned.
    fn is_pins(&self, t: &Ty, name: &str) -> bool {
        // How the Pin is reached: a `&mut` to one goes straight to what takes a `&mut self`.
        let (mut pin, mut by) = (self.raw(t), Some(SelfKind::Value));
        while let Ty::Ref(x) | Ty::RefMut(x) = &pin {
            by = if by != Some(SelfKind::Value) { None } else if let Ty::Ref(_) = &pin { Some(SelfKind::Shared) } else { Some(SelfKind::Mut) };
            pin = self.raw(x);
        }
        let held = match &pin {
            Ty::Con(n, of) if n == "Pin" => self.raw(&of[0]),
            _ => return false,
        };
        let mine: Vec<&String> = self.trait_methods.get(name).into_iter().flatten().filter(|tr| self.own_trait(tr) && self.can_call(tr)).collect();
        let with = |tr: &String, fits: &dyn Fn(&Ty) -> bool| self.impls.get(tr).is_some_and(|l| l.iter().any(|i| fits(&i.self_ty)));
        let for_it = |p: &Ty| is_mark(p, "Pin") && self.matches(p, &pin, &mut HashMap::new());
        let for_all = |tr: &String| with(tr, &|p| matches!(p, Ty::Param(_)));
        let kind = match (name, matches!(held, Ty::Ref(_))) {
            ("as_pin_ref" | "as_pin_mut", _) if !is_con(&self.shallow(unborrowed(&held)), "Option") => return false,
            ("get_ref" | "map_unchecked" | "as_pin_ref", true) | ("as_pin_mut", false) | ("get_mut" | "get_unchecked_mut" | "map_unchecked_mut" | "into_ref", false) => SelfKind::Value,
            ("as_ref", _) => SelfKind::Shared,
            ("as_mut" | "set", false) => SelfKind::Mut,
            _ => return false,
        };
        // A trait may be there for the Pin, too, and comes first if its method asks for less; and one for all is there for every
        // reference on the way.
        if mine.iter().any(|tr| for_all(tr) || with(tr, &for_it)) {
            finer(APART);
        }
        let less = |tr: &String| self.under(tr, name).iter().any(|i| rank(self.sigs[*i].self_kind) < rank(kind));
        by == Some(kind) || !mine.iter().any(|tr| for_all(tr) && (by != Some(SelfKind::Value) || less(tr)) || with(tr, &for_it) && less(tr))
    }

    // What std's type `t`, of which not all need be known, has by this name itself, and not by some trait: for a path like `Rc::new`.
    pub(super) fn std_own(&self, t: &Ty, name: &str) -> Vec<usize> {
        if !std_trait_with(name).is_empty() || name == "from_iter" {
            return Vec::new();
        }
        let own = self.raw(t);
        let t = if is_own(&own) { own } else { self.shallow(t) };
        let n = unshared(&key_of(&t)).to_string();
        let mut kinds = if is_int(&n) { vec!["Int", "UInt"] } else if is_float(&n) { vec!["Float"] } else if is_slice(&t) { Vec::new() } else { vec![n.as_str()] };
        kinds.extend(filed_under(&n, name).filter(|_| !is_slice(&t)));
        // (`Vec::last` is not a slice's `last`: no path goes on to what the type leads to.)
        let slices = ["Vec", "Array"].contains(&n.as_str()) && !is_slice(&t) && !OWN_TO_VEC.contains(&name);
        kinds.iter().flat_map(|k| self.prelude(k, name)).filter(|i| self.is_inherent(*i) && !self.gives_way(*i, &t) && !(slices && self.sigs[*i].owner == "Vec")).collect()
    }

    pub fn iterates(&self, t: &Ty) -> bool {
        is_con(t, "Iter") || self.has_impl(t, "Iterator") || is_range(t) && self.item_of(t).is_some()
    }

    // Is this trait of std's in scope, be it one that only std.rsi knows?
    fn std_in_scope(&self, tr: &str) -> bool {
        const EVERYWHERE: [&str; 15] = [
            "AsRef", "AsMut", "Into", "TryInto", "Clone", "PartialEq", "PartialOrd", "Ord", "Iterator", "IntoIterator", "Extend", "ToOwned", "ToString",
            "ExactSizeIterator", "DoubleEndedIterator",
        ];
        // The prelude has TryInto since 2021, that of the crate, whoever wrote the call.
        let since = tr != "TryInto" || self.names.crates[self.names.list[self.scope_of.home].krate].edition >= 2021;
        EVERYWHERE.contains(&tr) && since || self.traits_here().contains(tr)
    }

    // Does this type of std's have this trait? `fits` says yes to whatever nobody has asked about.
    pub(super) fn std_has(&self, t: &Ty, tr: &str) -> bool {
        let n = con_name(t);
        let n = n.trim_start_matches("std::");
        let texts = ["str", "String", "OsStr", "OsString", "Path", "PathBuf", "CStr", "CString"];
        match (t, tr) {
            (Ty::Ref(_) | Ty::RefMut(_), "Extend" | "AsMut" | "AsRef") => false, // (what it leads to has been asked by now)
            (_, "AsRef" | "AsMut") if self.is_user(&n) => self.implements(t, tr),
            (_, "AsRef") => is_own(t) || texts.contains(&n) || ["Vec", "Array", "Rc", "Cow", "Box"].contains(&n),
            (_, "AsMut") => is_own(t) && !is_arc(t) || ["str", "String", "Vec", "Array", "Box"].contains(&n),
            (Ty::Ref(_) | Ty::RefMut(_), "Clone" | "ToOwned") => matches!(t, Ty::Ref(_)),
            (_, "Clone" | "Deref") if is_arc(t) => true,
            (_, "Deref" | "DerefMut") if is_own(t) => !is_arc(t),
            (_, "Iterator") if is_own(t) => !is_arc(t) && self.iterates(&peel_one(t)),
            (_, "Clone") if is_own(t) && (is_slice(t) || ["str", "OsStr", "Path", "CStr"].contains(&n)) => true,
            (_, "ToString") if n.starts_with("dyn ") && n.ends_with("Error") => true,
            (_, "Clone") if is_slice(t) || is_dyn(t) || ["str", "OsStr", "Path", "CStr"].contains(&n) => false,
            (_, "ToString") => self.implements(t, "Display"),
            (_, "ToOwned") => self.implements(t, "Clone") || is_slice(t) || texts.contains(&n),
            (_, "IntoIterator") => LISTS.contains(&n) || ["Option", "Result", "Receiver"].contains(&n) || self.iterates(t) || self.item_of(t).is_some(),
            (_, "Extend") => n == "String" || LISTS.contains(&n) && n != "Array" && !is_slice(t),
            (_, "Index" | "IndexMut") if is_own(t) => false,
            (_, "Index") if !self.is_user(&n) => ["Vec", "Array", "VecDeque", "HashMap", "BTreeMap", "String", "str", "OsString"].contains(&n),
            (_, "IndexMut") if !self.is_user(&n) => ["Vec", "Array", "VecDeque", "String", "str"].contains(&n),
            (_, "ExactSizeIterator") if is_range(t) => {
                let most: &[&str] = if n == "Range" { &["u8", "i8", "u16", "i16", "u32", "i32", "usize", "isize"] } else { &["u8", "i8", "u16", "i16"] };
                n != "RangeFrom" && self.item_of(t).is_some_and(|x| most.contains(&con_name(&x).as_str()))
            }
            (_, "ExactSizeIterator" | "DoubleEndedIterator") if self.is_user(&con_name(&strip(t))) => self.has_impl(&strip(t), tr),
            (_, "ExactSizeIterator" | "DoubleEndedIterator") if n == "Iter" => {
                let kind = payload(t).get(2).map(con_name).unwrap_or_default();
                let (of, which) = kind.split_once("::").unwrap_or_default();
                match (tr, of) {
                    ("DoubleEndedIterator", _) => !of.starts_with("hash_"),
                    (_, "str") => which == "Bytes",
                    (_, "string") => false,
                    (_, "slice") => !which.contains("Split"),
                    (_, "iter") => ![
                        "Filter", "FilterMap", "FlatMap", "Flatten", "Scan", "TakeWhile", "SkipWhile", "MapWhile", "Successors", "FromFn", "Cycle", "Repeat", "RepeatWith", "Chain",
                    ].contains(&which),
                    _ => true,
                }
            }
            (Ty::RefMut(_), _) if OPERATORS.contains(&tr) => self.has_impl(t, tr), // (`&i32` can be added to, and `&mut i32` not)
            (Ty::Ref(x), _) if OPERATORS.contains(&tr) && self.usual_number(x).map_or(is_float(&con_name(&self.shallow(x))), |n| is_con(&n, "f64")) => self.implements(&con("f64"), tr),
            (Ty::Ref(x), _) if OPERATORS.contains(&tr) && (is_borrow(&self.shallow(x)) || is_own(&self.raw(x)) || self.is_user(&con_name(&self.shallow(x)))) => self.has_impl(t, tr),
            (_, _) if is_own(t) && OPERATORS.contains(&tr) => false,
            (_, "Into" | "TryInto" | "Borrow" | "BorrowMut" | "Any") => true,
            _ => self.implements(t, tr),
        }
    }

    // The program's methods called `name` for exactly this type, inherent ones first; None if std has one, too.
    // If it is `contested`, std's are among them.
    pub(super) fn ours(&self, t: &Ty, name: &str) -> Option<Vec<usize>> {
        let of = if self.given.is_empty() || self.unsealed.get() || !matches!(self.stem(t), Ty::Ref(_) | Ty::RefMut(_)) { None } else { self.sealed_in(t).map(|x| self.seal_of(x)) };
        if of.is_none() {
            return self.ours_now(t, name, false);
        }
        // In a `&T` there is a T, whatever that is: only what every reference has, or this one was promised.
        let outer = self.sealing.replace(of);
        let found = self.ours_now(t, name, true);
        self.sealing.replace(outer);
        found
    }

    fn ours_now(&self, t: &Ty, name: &str, sealed: bool) -> Option<Vec<usize>> {
        let own = self.root(t);
        let mut out = Vec::new();
        let contested = self.contested.get();
        if !self.given.is_empty() && self.is_only_a_param(t) {
            // Of a T there is what was promised, and what is there for everybody; not what the type at hand has.
            if let Some((id, _, _)) = self.by_bound(t, name) {
                return Some(vec![id]);
            }
            let any = !contested && self.under("Any", name).iter().chain(&self.under("Iter", name)).next().is_some();
            if any || self.has_promised(t, name) {
                return None;
            }
            let mut ids = self.lookup_all(&self.shallow(t), name);
            ids.retain(|i| self.is_for_all(*i) && self.can_call(&self.sigs[*i].trait_name));
            ids.truncate(1);
            return Some(ids);
        }
        if sealed {
            if let Some((id, _, _)) = self.by_bound(t, name) {
                return Some(vec![id]);
            }
        }
        if is_own(&own) {
            out = self.own_ones(&own, name, true);
            if contested {
                out.extend(self.theirs(own, name));
            }
        } else {
            let cur = self.shallow(t);
            let n = con_name(&cur);
            let number = if is_int(&n) { "Int" } else if is_float(&n) { "Float" } else { "" };
            if matches!(&cur, Ty::Var(_)) || !contested && !number.is_empty() && !self.under(number, name).is_empty() {
                return None;
            }
            let mut elsewhere = Vec::new();
            for id in self.lookup_all(&cur, name) {
                if sealed && !self.may_be_promised(id, &key_of(&cur)) {
                    continue;
                }
                let s = &self.sigs[id];
                let by_std = !s.trait_name.is_empty() && !self.own_trait(&s.trait_name) && !is_lib(&s.trait_name);
                // (A `NonZero<u8>` has no more than a u8.)
                let too_much = is_con(&cur, "std::NonZero") && payload(&cur).first().is_some_and(|x| lacks(&con_name(x), name) || name.ends_with("neg") && !is_signed(&con_name(x)));
                if contested && (!s.user && !(s.in_trait && self.is_user(&n)) || by_std && !self.std_in_scope(&s.trait_name) || too_much && is_lib(&s.owner)) {
                    continue;
                }
                // A trait's own version only counts where there is no other.
                let again = s.in_trait && out.iter().any(|i: &usize| self.sigs[*i].trait_name == s.trait_name);
                // What Vec has, a slice need not have, and what a slice has is a step further for a Vec.
                let sized = other_list(&cur, &s.self_ty);
                if sized && for_slices(s) {
                    return None;
                }
                if sized {
                    elsewhere.push(s.trait_name.clone());
                }
                let again = again || s.in_trait && elsewhere.contains(&s.trait_name) && !self.has_exact_impl(&cur, &s.trait_name);
                if self.can_call(&s.trait_name) && !again && !sized && (!s.user || self.sees(self.defs[id].seen_in)) {
                    out.push(id);
                }
            }
            // (A `&T` has a `clone` whatever T is. But an `add` or `max` it has only if that was promised, and not because T is an i32 this time.)
            let promised = |t: &Ty| self.std_promise(t, name, SelfKind::Value).is_some();
            if contested && (!sealed || ["clone", "to_owned", "deref", "deref_mut"].contains(&name) || promised(t) || self.sealed_in(t).is_some_and(promised)) {
                out.extend(self.theirs(&cur, name));
            }
        }
        if out.iter().any(|i| !self.sigs[*i].user && !contested || self.sigs[*i].recv.is_some()) {
            return None;
        }
        // (Where a trait of std's and one of the program's would do, rustc takes neither. So std's was a guess of ours.)
        out.sort_by_key(|i| if self.is_inherent(*i) { 0 } else if self.sigs[*i].user { 1 } else { 2 });
        Some(out)
    }

    // What takes the place that a search has got to without more ado: if it came there from a `&T`, that is `&self`.
    fn lent_by(&self, chain: &[Ty]) -> SelfKind {
        match chain.iter().rev().nth(1).map(|t| self.root(t)) {
            Some(Ty::Ref(_)) => SelfKind::Shared,
            Some(Ty::RefMut(_)) => SelfKind::Mut,
            _ => SelfKind::Value,
        }
    }

    // `impl<T: Shape> Shown for T`
    pub(super) fn is_for_all(&self, id: usize) -> bool {
        let s = &self.sigs[id];
        let all = |t: &Ty| matches!(t, Ty::Param(_));
        !s.user || all(&s.self_ty) && !s.in_trait || s.in_trait && self.impls.get(&s.trait_name).is_some_and(|l| l.iter().any(|i| all(&i.self_ty)))
    }

    // `impl<U: Show> Name for &U`, in a `&T` that a search has got to: whatever that T is, if it has what U needs.
    fn is_for_refs(&self, id: usize, key: &str) -> bool {
        let sealing = self.sealing.borrow();
        let Some((of, tag)) = sealing.as_ref() else { return false };
        let Some(outside) = of.iter().find_map(|n| key.strip_suffix(n.as_str())).filter(|o| !o.is_empty()) else { return false };
        let s = &self.sigs[id];
        let promises = self.promises(tag);
        let fits = |t: &Ty, bounds: &Vec<Generic>| {
            let (mut t, mut left) = (t, outside);
            loop {
                (t, left) = match (t, left.strip_prefix("&mut "), left.strip_prefix('&')) {
                    (Ty::RefMut(x), Some(rest), _) | (Ty::Ref(x), None, Some(rest)) => (&**x, rest),
                    _ => break,
                };
            }
            let has = |b: &Ty| {
                let n = con_name(b);
                n.ends_with("Sized") || promises.iter().any(|p| con_name(p) == n) || !left.is_empty() && !self.own_trait(&n)
            };
            left.len() < outside.len() && matches!(t, Ty::Param(_)) && crate::select::bounds_in(bounds).iter().all(|(of, b)| of != t || has(b))
        };
        if s.in_trait { self.impls.get(&s.trait_name).is_some_and(|l| l.iter().any(|i| fits(&i.self_ty, &i.bounds))) } else { fits(&s.self_ty, &s.bounds) }
    }

    fn is_inherent(&self, id: usize) -> bool {
        let s = &self.sigs[id];
        s.trait_name.is_empty() && (s.user || ["", "?"].contains(&trait_behind(s)))
    }

    // Whose method is `x.name()`, if a trait of the program's has one of a name that std knows as well? The program's is
    // found here, or else `std_first` says that it is std's. If that is not clear, the search goes on without this.
    fn search_contested(&mut self, ty: &Ty, name: &str, line: usize) -> Option<Res> {
        let mine = !self.in_lib && self.trait_methods.get(name).is_some_and(|l| l.iter().any(|tr| self.own_trait(tr) && self.can_call(tr)));
        let mine = mine || !self.in_lib && self.after_std.contains(name);
        if !mine || !self.known_to_std(name) {
            return None;
        }
        self.contested.set(true);
        let mut chain = vec![self.tagged(ty)];
        if let Ty::Con(n, of) = self.shallow(ty) {
            if let Some(kind) = of.get(2).map(con_name).filter(|k| n == "Iter" && k.starts_with("&mut ")) {
                let kind = if kind.len() > 5 { vec![con(&kind[5..])] } else { Vec::new() };
                let plain = if kind.is_empty() { 1 } else { 2 };
                chain = vec![mut_to(Ty::Con(n, of[..plain].iter().cloned().chain(kind).collect()))]; // `it.by_ref()`
            }
        }
        let mut found = None;
        let mut in_pin = false;
        loop {
            let place = chain[chain.len() - 1].clone();
            let cur = self.shallow(&place);
            if !self.known(&cur) {
                break;
            }
            if let Some(id) = self.trait_of_open_number(&place, name) {
                found = Some(self.found(id, cur, chain.clone(), false));
                break;
            }
            if self.is_pins(&place, name) || matches!(cur, Ty::Var(v) if self.kinds[v] != 'a' && !is_own(&self.raw(&place)) && self.is_every_numbers(self.kinds[v], name)) {
                self.std_first.set(true);
                break;
            }
            if self.steps_past_pin(&mut chain, name, &mut in_pin) {
                continue;
            }
            if let Some(mut way) = if self.given.is_empty() { None } else { self.way_by_promises(&place, name) } {
                chain.pop();
                chain.append(&mut way);
                continue;
            }
            match self.by_rule(&place, name) {
                Step::Unsure => break,
                Step::Nothing => match self.next_step(&cur) {
                    Some(next) => chain.push(next),
                    None => break,
                },
                Step::Found(id, _, _, _) if self.sigs[id].owner == "Unlearned" => {
                    die(line, &format!("`{}` of `{}` is std's method here, not that of the program's trait, and Flame Fusion has not learned it yet", name, show(&self.full(&cur))));
                }
                Step::Found(id, _, _, _) if !self.sigs[id].user || is_lib(&self.sigs[id].trait_name) => {
                    self.std_first.set(true);
                    break;
                }
                Step::Found(id, recv, inside, bound) => {
                    self.settle_number(&cur, &recv);
                    if inside {
                        chain.push(self.deref_step(&self.tagged(&place)).filter(|_| bound.is_some()).unwrap_or(recv.clone()));
                    }
                    let mut res = self.found(id, recv, chain.clone(), false);
                    res.bound = bound;
                    found = Some(res);
                    break;
                }
            }
        }
        self.contested.set(false);
        found
    }

    // Is it the program's method, or std's although the program has one?
    pub(super) fn is_contested_by(&mut self, ty: &Ty, name: &str, line: usize) -> (bool, bool) {
        let outer = (self.dotted.replace(true), self.std_first.replace(false));
        let found = self.search_contested(ty, name, line).is_some();
        self.dotted.set(outer.0);
        (found, self.std_first.replace(outer.1))
    }

    fn known_to_std(&self, name: &str) -> bool {
        // (std.rsi has no `deref`, `index` or `fmt`; whoever checks a call knows them.)
        !std_trait_with(name).is_empty() || !op_trait(name).is_empty() || name == "fmt" || UNLEARNED.iter().any(|(_, m, _)| *m == name) || self.std_names.borrow_mut().entry(name.to_string()).or_insert_with(|| self.sigs.iter().any(|s| s.name == name && (!s.user || is_lib(&s.owner) || is_lib(&s.trait_name)))).to_owned()
    }

    // One step of rustc's own search, for where several methods of the program have this name: what takes
    // `t` as it is, then what takes `&t`, then what takes `&mut t`. Gives the method, its Self, and
    // whether that is behind one more reference; and the bound that promised it, if it is a type parameter's.
    pub(super) fn by_rule(&self, t: &Ty, name: &str) -> Step {
        let count = self.named.get(name).copied().unwrap_or(0);
        let elsewhere = !self.contested.get() && (count < 2 || !self.under("Any", name).is_empty() || !self.under("Iter", name).is_empty());
        if elsewhere || self.is_written_as_param(t) {
            return Step::Unsure;
        }
        let holds = !self.given.is_empty() && !self.unsealed.get() && self.sealed_in(t).is_none() && has_tag(&self.filled(t));
        let holding = self.holding.replace(holds);
        let outer = self.sealed.replace(true);
        // Methods are filed by what a type is called, down to what it is a reference to.
        let found = if has_var(t) { self.by_rule_now(&self.filled(t), name) } else { self.by_rule_now(t, name) };
        self.sealed.set(outer);
        self.holding.set(holding);
        found
    }

    pub(super) fn is_written_as_param(&self, t: &Ty) -> bool {
        self.known_as(t).is_some_and(|tag| !tag.starts_with('&'))
    }

    // The same, but not for the `End<T>` of `where End<T>: Clone`: that has all that an `End` has.
    pub(super) fn is_only_a_param(&self, t: &Ty) -> bool {
        self.known_as(t).is_some_and(|tag| !tag.starts_with('&') && !tag.starts_with('='))
    }

    // For a number of which nobody knows yet what it is.
    fn usual_number(&self, t: &Ty) -> Option<Ty> {
        match self.own(t) {
            Ty::Var(v) if self.kinds[v] == 'i' => Some(con("i32")),
            Ty::Var(v) if self.kinds[v] == 'f' => Some(con("f64")),
            _ => None,
        }
    }

    fn is_same_trait(&self, one: usize, other: usize) -> bool {
        let (s, o) = (&self.sigs[one], &self.sigs[other]);
        s.self_kind == o.self_kind && if s.user { o.user && s.trait_name == o.trait_name } else { !o.user }
    }

    // `2.5.sort()`, where two traits have a `sort` for floats: what comes first for any of them.
    fn by_every_number(&self, number: &Ty, usual: &Ty, name: &str) -> Step {
        let mut best: Option<(usize, usize, Ty, Ty)> = None;
        for n in [con_name(usual).as_str()].iter().chain(other_numbers(usual)) {
            match self.by_rule_now(&con(n), name) {
                Step::Nothing => {}
                Step::Found(id, recv, false, None) => {
                    let first = rank(self.sigs[id].self_kind) + is_borrow(&recv) as usize * 3;
                    if best.as_ref().is_none_or(|b| first < b.0) {
                        best = Some((first, id, recv, con(n)));
                    }
                }
                _ => return Step::Unsure,
            }
        }
        let Some((_, id, recv, n)) = best else { return Step::Nothing };
        // If only one kind of number has it, that is what this one is. `settle_number` says so to the others.
        let tr = &self.sigs[id].trait_name;
        let single = self.sigs[id].user && self.own_trait(tr) && [con_name(usual).as_str()].iter().chain(other_numbers(usual)).filter(|n| self.implements(&con(n), tr)).count() == 1;
        let number = if single { n } else { number.clone() };
        let recv = match recv {
            Ty::Ref(_) => ref_to(number),
            Ty::RefMut(_) => mut_to(number),
            _ => number,
        };
        Step::Found(id, recv, false, None)
    }

    fn settle_number(&mut self, number: &Ty, recv: &Ty) {
        if let (Ty::Var(v), Ty::Con(n, _)) = (number, unborrowed(recv)) {
            if self.kinds[*v] != 'a' && (is_int(n) || is_float(n)) {
                self.unify(number, &con(n));
            }
        }
    }

    fn by_rule_now(&self, t: &Ty, name: &str) -> Step {
        let cur = if is_own(&self.raw(t)) { self.raw(t) } else { self.shallow(t) };
        if !self.contested.get() && is_range(&self.unreferenced(t)) && !self.prelude("Range", name).is_empty() {
            return Step::Unsure; // std.rsi has it once for all kinds of range
        }
        if let (Ty::Var(_), Some(usual)) = (&cur, self.usual_number(&cur)) {
            return self.by_every_number(&cur, &usual, name);
        }
        let Some(here) = self.ours(&cur, name) else { return Step::Unsure };
        let of = |list: &Vec<usize>, kind: SelfKind| list.iter().copied().find(|i| self.sigs[*i].self_kind == kind && !self.sigs[*i].boxed);
        let inherent = |i: &usize| self.is_inherent(*i);
        let whole = of(&here, SelfKind::Value);
        if whole.is_some_and(|i| inherent(&i)) {
            return Step::Found(whole.unwrap(), cur, false, None);
        }
        if is_mark(&cur, "Box") {
            // Here is where what is in the Box has its methods with a `self: Box<Self>`, and the Box itself has not.
            let inside = peel_one(&cur);
            let number = self.usual_number(&inside);
            let Some(its) = self.ours(number.as_ref().unwrap_or(&inside), name) else { return Step::Unsure };
            if let Some(id) = its.into_iter().find(|i| self.sigs[*i].boxed).filter(|i| inherent(i) || whole.is_none()) {
                return if self.is_written_as_param(&inside) { Step::Unsure } else { Step::Found(id, inside, false, None) };
            }
        }
        if let Ty::Ref(x) | Ty::RefMut(x) = &cur {
            let kind = if let Ty::Ref(_) = &cur { SelfKind::Shared } else { SelfKind::Mut };
            if self.is_written_as_param(x) {
                self.sealed.set(false);
                let promised = self.by_bound_to(x, name, kind);
                self.sealed.set(true);
                // (Before what there is for all references, as `into`: to rustc it is T's own.)
                if let Some((id, recv, bound)) = promised.filter(|(id, _, _)| self.sigs[*id].self_kind == kind) {
                    let plain = matches!(recv, Ty::Ref(_) | Ty::RefMut(_)) == matches!(self.shallow(x), Ty::Ref(_) | Ty::RefMut(_));
                    return if plain && self.sigs[id].user { Step::Found(id, recv, true, Some(bound)) } else { Step::Unsure };
                }
            }
            // Of a number nobody knows which it is, and any may have the method.
            let number = self.usual_number(x);
            let Some(inner) = self.ours(number.as_ref().unwrap_or(x), name) else { return Step::Unsure };
            if let Some(usual) = &number {
                let one = of(&inner, kind);
                let same = |i: usize| one.is_some_and(|one| self.is_same_trait(one, i));
                if other_numbers(usual).iter().any(|n| self.ours(&con(n), name).is_none_or(|l| of(&l, kind).is_some_and(|i| !same(i)))) {
                    return Step::Unsure;
                }
            }
            if let Some(id) = of(&inner, kind).filter(|i| inherent(i) || whole.is_none()) {
                return Step::Found(id, if is_own(&self.raw(x)) { self.raw(x) } else { self.shallow(x) }, true, None);
            }
        }
        if let Some(id) = whole {
            return Step::Found(id, cur, false, None);
        }
        for (by, kind) in [(ref_to(cur.clone()), SelfKind::Shared), (mut_to(cur.clone()), SelfKind::Mut)] {
            let Some(whole) = self.ours(&by, name) else { return Step::Unsure };
            let (a, b) = (of(&here, kind), of(&whole, SelfKind::Value));
            match (a, b) {
                (Some(id), other) if inherent(&id) || !other.is_some_and(|i| inherent(&i)) => return Step::Found(id, cur, false, None),
                (_, Some(id)) => return Step::Found(id, by, false, None),
                _ => {}
            }
        }
        // Nothing for the Box itself: then for what is in it, which in Ruby is the same thing.
        let inside = if is_own(&cur) { peel_one(&cur) } else { return Step::Nothing };
        if self.is_written_as_param(&inside) { Step::Unsure } else { self.by_rule_now(&inside, name) }
    }

    pub(super) fn probe(&self, t: &Ty, name: &str) -> Option<(usize, Ty, Option<Ty>)> {
        if let Some((id, recv, bound)) = self.by_bound(t, name) {
            return Some((id, recv, Some(bound)));
        }
        let ids = self.lookup(t, name);
        if ids.is_empty() { None } else { Some((ids[0], self.shallow(t), None)) }
    }

    // Is all that is known of `t` that it is a T, or an `impl Clone`?
    pub(super) fn is_only_bounds(&self, t: &Ty) -> bool {
        self.tag_of(t).is_some_and(|tag| {
            let name = tag.trim_start_matches("&mut ").trim_start_matches('&');
            name.starts_with("impl~") && !name.contains("::") || matches!(self.env.get(name), Some(Ty::Tag(n, _)) if n == name)
        })
    }

    // Are the methods that the type itself has not what `x.name()` is about, for an x of type `t`?
    pub(super) fn passes_own(&self, t: &Ty, name: &str) -> bool {
        // Hardly ever, and this is asked of every call: the names first.
        let takes = ["into", "try_into", "into_iter", "into_future", "clamp", "max", "min"].contains(&name) || BY_VALUE.contains(&name);
        if !takes && self.tag_of(t).is_none() {
            return false;
        }
        let of = self.shallow(&strip(&self.shallow(t)));
        let ids = self.methods.get(&format!("{}::{}", key_of(&of), name));
        let own: Vec<usize> = ids.into_iter().flatten().copied().filter(|i| self.sigs[*i].user && self.sigs[*i].trait_name.is_empty()).collect();
        if own.is_empty() {
            return false;
        }
        if self.is_only_bounds(t) {
            // (With `T: Deref<Target = S>`, a `&S` or a `Box<S>` leads to what S has.)
            let own = self.own(t);
            return !((is_borrow(&own) || is_own(&own)) && self.tag_of(t).is_some_and(|tag| self.promises(&tag).iter().any(|b| is_con(b, "Deref"))));
        }
        // What takes an x comes before what takes an `&x`: `x.into()` is Into's, though x has an `fn into(&self)`.
        let by_value = !is_borrow(&self.shallow(t)) && !own.iter().any(|i| self.sigs[*i].self_kind == SelfKind::Value);
        by_value && match name {
            "into" => true,
            "try_into" => self.std_in_scope("TryInto"),
            "into_iter" => self.implements(&of, "IntoIterator") || self.implements(&of, "Iterator"),
            "into_future" => self.implements(&of, "Future"),
            "clamp" => self.implements(&of, "Ord"),
            "max" | "min" => self.implements(&of, "Ord") || self.implements(&of, "Iterator"),
            _ => BY_VALUE.contains(&name) && self.implements(&of, "Iterator"),
        }
    }

    // As rustc does it, a trait that is not in scope has no methods. Should that lead nowhere (what
    // macros write has scopes of its own), then any will do.
    pub(super) fn find_method(&mut self, ty: &Ty, name: &str, line: usize) -> Res {
        let mut promised = HashSet::new();
        for b in self.tag_of(ty).map(|tag| self.promises(&strip_tag(&tag))).unwrap_or_default() {
            if let Ty::Con(n, args) = &b {
                promised.extend(self.supers_of(n, args).into_iter().map(|(n, _)| n));
                promised.insert(n.clone());
            }
        }
        self.vouched.replace(promised);
        self.dotted.set(true);
        let found = self.search_everywhere(ty, name, line);
        let found = if self.stays_outside(&found.chain, found.callee.sig, name) { self.not_passed_on(found, name) } else { found };
        self.std_first.set(false);
        self.dotted.set(false);
        self.vouched.borrow_mut().clear();
        found
    }

    pub(super) fn stays_outside(&self, chain: &[Ty], sig: usize, name: &str) -> bool {
        let s = &self.sigs[sig];
        if !s.user || s.in_trait || s.trait_name != "Iterator" && s.trait_name != "DoubleEndedIterator" || is_borrow(&s.self_ty) || ["next", "nth", "size_hint", "next_back", "nth_back"].contains(&name) {
            return false;
        }
        s.self_kind == SelfKind::Value && is_borrow(&self.shallow(&chain[0])) || name != "last" && chain.iter().any(|t| is_mark(&self.raw(t), "Box"))
    }

    // A Box of an iterator, and a `&mut` to one, are iterators themselves, and only hand on some of what the one inside does its
    // own way: `(&mut it).count()` goes by `next`, whatever `it.count()` does.
    fn not_passed_on(&self, res: Res, name: &str) -> Res {
        let Some(sig) = self.prelude("Iter", name).first().copied() else { return res };
        let mut chain = res.chain;
        while let Some(x) = unboxed(&self.raw(&chain[chain.len() - 1])).or(self.deref_step(&chain[chain.len() - 1]).filter(|_| is_borrow(&self.shallow(&chain[chain.len() - 1])))) {
            chain.push(x);
        }
        let item = self.item_of(&chain[chain.len() - 1]).unwrap_or(unit());
        self.found(sig, con1("Iter", item), chain, true)
    }

    pub(super) fn search_everywhere(&mut self, ty: &Ty, name: &str, line: usize) -> Res {
        if self.for_boxed_pins.contains(name) {
            finer(APART);
        }
        if let Some(found) = self.search_contested(ty, name, line) {
            return found;
        }
        if let Some((chain, place)) = if name == "set" { self.pinned_place(ty) } else { None } {
            return self.found(self.under("Pin", name)[0], place, chain, false);
        }
        if let Some(found) = self.search_method(ty, name, line) {
            return found;
        }
        if self.strict.replace(false) {
            let found = self.search_method(ty, name, line);
            self.strict.set(true);
            if let Some(found) = found {
                return found;
            }
        }
        die(line, &format!("no method `{}` on `{}`, or Flame Fusion has not learned it yet", name, show(&self.full(ty))))
    }

    // What `t` leads to by `T: Deref<Target = U>`, or an `impl Deref<Target: Shape>`: all that is known of that is what was promised.
    pub(super) fn promised_target(&mut self, t: &Ty) -> Option<Ty> {
        let tag = self.tag_of(t).filter(|tag| !tag.starts_with('&'))?;
        let promises = self.promises(&tag);
        let (_, args) = promises.iter().find_map(|b| if let Ty::Con(n, args) = b { Some((n, args)).filter(|_| n == "Deref" || n == "DerefMut") } else { None })?;
        let said = args.iter().find(|a| is_con(a, "=Target")).map(|a| payload(a)[0].clone());
        let leads = if self.known(t) { self.project(t, "Target", None) } else { None };
        if let Some(said) = said {
            if let Some(real) = leads {
                if self.tag_of(&said).is_none() {
                    return Some(real);
                }
                self.unify(&said, &real);
            }
            return Some(said);
        }
        if let Some(real) = leads {
            return Some(self.with_tag(&tag, "Target", real));
        }
        let open = self.fresh();
        if let Ty::Var(v) = &open {
            self.opaque.insert(*v, format!("{}::Target", tag));
        }
        Some(open)
    }

    // The same for `x.field` and `x[i]`, for which a Box is what is in it.
    pub(super) fn led_by_bounds(&mut self, t: &Ty) -> Option<Ty> {
        let mut t = self.tagged(t);
        while let Some(x) = if is_mark(&t, "Box") { unmark(&t) } else { None } {
            t = self.tagged(&x);
        }
        if self.tag_of(&t).is_some_and(|tag| self.promises(&tag).iter().any(|b| is_con(b, "Index") || is_con(b, "IndexMut"))) { None } else { self.promised_target(&t) }
    }

    // The same for what comes out of an `impl IntoIterator<Item = T>`, or goes into an `impl Extend<T>`, that nobody knows more about yet.
    pub(super) fn promised_item(&mut self, t: &Ty, by: &str) -> Option<Ty> {
        let tag = self.tag_of(t).filter(|tag| !tag.starts_with('&'))?;
        let promises = self.promises(&tag);
        let args = promises.iter().find_map(|b| if let Ty::Con(n, args) = b { Some(args).filter(|_| n == by || by == "Iterator" && n.ends_with(by) && n != "IntoIterator") } else { None })?;
        let item = args.first().map(|a| if is_con(a, "=Item") { payload(a)[0].clone() } else { a.clone() });
        Some(item.unwrap_or(self.fresh()))
    }

    // `x.name()` for an x of a type parameter that has no such method, but leads to something that was promised to have one: the way there.
    pub(super) fn way_by_promises(&mut self, place: &Ty, name: &str) -> Option<Vec<Ty>> {
        let mut at = place.clone();
        let mut way = Vec::new();
        while way.len() < 100 { // (`T: Deref<Target = T>` leads nowhere)
            let raw = self.raw(&at);
            let next = match (&at, &raw) {
                (Ty::Var(v), _) if self.bound_to(*v).is_some() => self.tagged(&at),
                (Ty::Tag(_, _) | Ty::Var(_), _) => {
                    if self.has_promised(&at, name) {
                        return if way.iter().any(|t| self.tag_of(t).is_some_and(|tag| !tag.starts_with('&'))) { way.push(at); Some(way) } else { None };
                    }
                    let next = self.promised_target(&at)?;
                    // A method that only the type itself has, whichever it is, is not what a T has.
                    let own = self.shallow(&at);
                    let of_std = match name { "clone" => "Clone", "to_string" => "Display", _ => "" };
                    let has = |cx: &Cx, t: &Ty| !cx.lookup(t, name).is_empty() || !cx.under("Iter", name).is_empty() && cx.has_impl(t, "Iterator") || !of_std.is_empty() && !cx.lacks(t, of_std);
                    if self.tag_of(&next).is_none() && self.is_user(&con_name(&own)) && has(self, &own) && has(self, &self.own(&next)) {
                        way.push(at);
                        way.push(next);
                        return Some(way);
                    }
                    way.push(at);
                    next
                }
                (_, Ty::Ref(x) | Ty::RefMut(x)) => {
                    if self.has_promised(&at, name) {
                        return None;
                    }
                    way.push(at);
                    *x.clone()
                }
                _ if is_mark(&raw, "Box") => peel_one(&raw),
                _ => return None,
            };
            at = next;
        }
        None
    }

    pub(super) fn has_promised(&self, t: &Ty, name: &str) -> bool {
        if self.by_bound(t, name).is_some() || self.promised_by_std(t, name).is_some() || self.std_promise(t, name, SelfKind::Value).is_some() {
            return true;
        }
        let Some(tag) = self.tag_of(t) else { return false };
        let tr = if name == "clone" { "Clone" } else { std_trait_with(name) };
        self.promises(&strip_tag(&tag)).iter().any(|b| is_con(b, tr) || name == "clone" && is_con(b, "Copy") || iterator_has(&con_name(b), name) && !self.under("Iter", name).is_empty())
    }

    // The next step from this place, which is known to be a `cur`. A T leads to what was promised, and a `&T` to a T.
    fn step_on(&mut self, place: &Ty, cur: &Ty, sealed: bool) -> Option<Ty> {
        if sealed {
            return self.promised_target(place);
        }
        if !self.given.is_empty() && self.sealed_in(place).is_some() {
            if let Ty::Ref(x) | Ty::RefMut(x) = self.stem(place) {
                return Some(self.tagged(x));
            }
        }
        self.next_step(cur)
    }

    // What a search looks at after `t`: what it leads to; and a slice comes after an array, though none leads to it.
    fn next_step(&mut self, t: &Ty) -> Option<Ty> {
        self.step_into(t).or_else(|| match con_name(t).as_str() {
            "String" => Some(con("str")), // `impl Width for str`, called on a String
            "Array" => self.item_of(t).map(slice_of),
            "Vec" if !is_slice(t) => self.item_of(t).map(slice_of),
            _ => None,
        })
    }

    // `foo(42).into()`, where foo returns an `impl Into<X>`: that is enough, whatever else it is.
    fn promised_by_std(&self, t: &Ty, name: &str) -> Option<usize> {
        let has: &[&str] = match name {
            "into" => &["Into"],
            "try_into" => &["TryInto"],
            "to_string" => &["Display", "ToString"],
            "partial_cmp" | "lt" | "le" | "gt" | "ge" => &["PartialOrd", "Ord"],
            "cmp" | "max" | "min" | "clamp" => &["Ord"],
            "hash" => &["Hash"],
            "as_ref" => &["AsRef"],
            "as_mut" => &["AsMut"],
            "borrow" => &["Borrow", "BorrowMut"],
            "borrow_mut" => &["BorrowMut"],
            _ => return None,
        };
        if self.promises(&self.tag_of(t)?).iter().any(|b| has.contains(&con_name(b).as_str())) { self.under("Any", name).first().copied() } else { None }
    }

    // `items(vec![1, 2]).into_iter()`: what comes out of `items` has to be known now, so the numbers in there are
    // what they are if nobody says anything else. Should somebody still do so, `unify` stops.
    pub(super) fn reveal_with_usual(&mut self, t: &Ty, line: usize) -> bool {
        let mut numbers = Vec::new();
        for p in &self.pending {
            if let Pending::Reveal(c, _, v) = p {
                if self.shallow(v) == *t {
                    c.args.iter().for_each(|a| self.numbers_in(a, &mut numbers));
                }
            }
        }
        for n in &numbers {
            self.unify(n, &self.full(n));
            self.assumed = line;
        }
        self.solve_pending();
        if !self.known(t) {
            self.compare_alike(Some(&self.shallow(t)));
        }
        self.known(t)
    }

    // `T: AsRef<OsStr>` where T is a str, and the program has an `AsRef` of its own for that: the one
    // that was promised is std's.
    pub(super) fn promised_as_ref(&mut self, ty: &Ty, name: &str) -> Option<Res> {
        let tr = if name == "as_ref" { "AsRef" } else { "AsMut" };
        let mut chain = vec![self.tagged(ty)];
        while let Ty::Ref(x) | Ty::RefMut(x) = self.shallow(&chain[chain.len() - 1]) {
            let next = self.tagged(&x);
            chain.push(next);
        }
        let want = chain.iter().filter_map(|t| self.tag_of(t)).find_map(|tag| {
            self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if n == tr && a.len() == 1 => Some(a),
                _ => None,
            })
        })?;
        let last = chain[chain.len() - 1].clone();
        let t = self.shallow(&last);
        let contested = self.trait_methods.contains_key(name);
        let none = Vec::new();
        let ours = self.impls.get(tr).or(Some(&none).filter(|_| contested))?.iter().any(|i| {
            let mut map = HashMap::new();
            self.matches(&i.self_ty, &t, &mut map) && self.args_fit(tr, &i.args, &want, &t, &mut map)
        });
        let chain: Vec<Ty> = chain.iter().map(|t| self.shallow(t)).collect();
        let id = if ours { self.select(&t, tr, &want, name)? } else { self.under("Any", name)[0] };
        let mut res = self.found(id, t, chain, false);
        res.bound = if ours { Some(Ty::Con(tr.to_string(), want)) } else { None };
        Some(res)
    }

    // `K: Borrow<Q>` where K and Q are one type: everything lends itself, whatever else it has a `Borrow` for.
    pub(super) fn lends_itself(&mut self, ty: &Ty, name: &str) -> Option<Res> {
        let mut chain = vec![self.tagged(ty)];
        while let Ty::Ref(x) | Ty::RefMut(x) = self.shallow(&chain[chain.len() - 1]) {
            let next = self.tagged(&x);
            chain.push(next);
        }
        let want = chain.iter().filter_map(|t| self.tag_of(t)).find_map(|tag| {
            self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if (n == "BorrowMut" || n == "Borrow" && name == "borrow") && a.len() == 1 => Some(a[0].clone()),
                _ => None,
            })
        })?;
        let last = self.shallow(&chain[chain.len() - 1]);
        if !self.is_user(&con_name(&last)) || strip(&self.full(&want)) != strip(&self.full(&last)) {
            return None;
        }
        let chain: Vec<Ty> = chain.iter().map(|t| self.shallow(t)).collect();
        let id = self.under("Any", name)[0];
        Some(self.found(id, last, chain, false))
    }

    // What a Box, Rc or Cow, or a reference to one, gives as `as_ref()`, before what is in it is asked;
    // and the types on the way there.
    pub(super) fn pointed_at(&self, ty: &Ty, name: &str) -> Option<(Vec<Ty>, Ty)> {
        let (tr, all) = if name == "as_mut" { ("AsMut", 1) } else { ("AsRef", 4) };
        let mut t = self.own(ty);
        let mut chain = vec![self.shallow(ty)];
        while let Ty::Ref(x) | Ty::RefMut(x) = &t {
            t = self.own(x);
            chain.push(self.shallow(&t));
        }
        let pinned = is_mark(&t, "Pin");
        if pinned {
            t = self.own(&peel_one(&t)); // the same, though Pin's own
        }
        match &t {
            Ty::Con(n, a) if ["Box", "Rc", "Arc", "Cow"][..all].contains(&n.as_str()) && !self.is_user(n) => {
                let user = !pinned && self.impls.get(tr).is_some_and(|l| l.iter().any(|i| self.matches(&i.self_ty, &t, &mut HashMap::new())));
                if user { None } else { Some((chain, if matches!(self.stem(&a[0]), Ty::Tag(_, _)) { self.tagged(&a[0]) } else { self.own(&a[0]) })) }
            }
            _ => None,
        }
    }

    // `pin.set(x)` is Pin's own for whatever can be changed through it, and whatever methods that has itself: what is
    // pinned, and the types on the way there. None if something ahead of the Pin has a `set`, or there is no such Pin.
    fn pinned_place(&self, ty: &Ty) -> Option<(Vec<Ty>, Ty)> {
        let mut t = self.raw(ty);
        let mut chain = vec![self.shallow(ty)];
        let mut last = false;
        loop {
            let next = match &t {
                Ty::Con(n, of) if n == "Pin" && !last => {
                    (t, last) = (self.raw(&of[0]), true);
                    continue;
                }
                Ty::Ref(_) if last => return None,
                Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                Ty::Con(n, of) if n == "Box" && !of.is_empty() && !self.is_user(n) => {
                    t = self.raw(&of[0]);
                    if last { break } else { continue }
                }
                _ if last && !self.implements(&t, "DerefMut") || !last && !self.lookup(&self.shallow(&t), "set").is_empty() => return None,
                _ => self.deref_step(&t)?,
            };
            chain.push(self.shallow(&next));
            t = self.raw(&next);
            if last {
                break;
            }
        }
        let place = self.shallow(&t);
        Some((chain, place))
    }

    // What is in the SyncView that `ty` leads to, and the types on the way there.
    fn viewed(&self, ty: &Ty, pinned: bool) -> Option<(Vec<Ty>, Ty)> {
        let mut t = self.raw(ty);
        let mut chain = vec![self.shallow(ty)];
        loop {
            t = match &t {
                Ty::Ref(x) | Ty::RefMut(x) => self.raw(x),
                Ty::Con(n, of) if n == "Pin" && pinned => self.raw(&of[0]),
                Ty::Con(n, of) if n == "SyncView" && !of.is_empty() => return Some((chain, self.shallow(&of[0]))),
                _ => return None,
            };
            chain.push(self.shallow(&t));
        }
    }

    // A `Pin<&mut T>` leads to the T, whatever a `&mut T` has, and so does a `Pin<Box<T>>`, where that is the same thing
    // in Ruby; an AssertUnwindSafe leads to what is in it.
    fn past_pin(&self, place: &Ty, name: &str) -> Option<(Ty, bool)> {
        if !self.named.contains_key(name) {
            return None;
        }
        let own = self.raw(place);
        let pin = is_mark(&own, "Pin");
        if pin && !is_own(&own) && self.for_pins.contains(name) {
            finer(APART); // or that would be a method of what is in the Pin
        }
        if !pin && !is_mark(&own, "AssertUnwindSafe") || is_own(&own) && self.lookup_own(&own, name).iter().any(|i| self.defs[*i].pins == 0) {
            return None;
        }
        let inside = self.tagged(&peel_one(&own));
        if self.lookup(&inside, name).iter().any(|i| !self.sigs[*i].user || self.sigs[*i].recv.is_some() || self.sigs[*i].boxed) {
            return None;
        }
        if pin && is_mark(&inside, "Box") { Some((self.tagged(&peel_one(&inside)), true)) } else if pin { Some((self.deref_step(&inside)?, false)) } else { Some((inside, true)) }
    }

    // Goes on from a Pin to what is pinned, if that is where to look for this method.
    fn steps_past_pin(&self, chain: &mut Vec<Ty>, name: &str, in_pin: &mut bool) -> bool {
        let place = chain[chain.len() - 1].clone();
        // A `self: Pin<&mut Self>` that is found right in a Pin takes that very Pin, and its Self may be a Pin itself.
        if *in_pin && self.lookup_own(&place, name).iter().any(|i| self.defs[*i].pins > 0) {
            return false;
        }
        let Some((next, same)) = self.past_pin(&place, name) else { return false };
        *in_pin = is_mark(&self.raw(&place), "Pin");
        if same {
            chain.pop();
        }
        chain.push(next);
        true
    }

    // From a `Pin<&mut Pin<P>>` to what is pinned in there.
    fn pinned_twice(&self, ty: &Ty) -> Option<Vec<Ty>> {
        let mut chain = vec![self.shallow(ty)];
        let mut t = self.raw(ty);
        for _ in 0..2 {
            if !is_mark(&t, "Pin") {
                return None;
            }
            let pointer = self.raw(&peel_one(&t));
            t = if is_mark(&pointer, "Box") { peel_one(&pointer) } else { self.deref_step(&pointer)? };
            if !is_mark(&pointer, "Box") {
                chain.push(self.shallow(&t));
            }
            t = self.raw(&t);
        }
        Some(chain)
    }

    pub(super) fn search_method(&mut self, ty: &Ty, name: &str, line: usize) -> Option<Res> {
        let outer = (self.sealing.take(), self.holding.replace(false));
        let mut found = self.search_for(ty, name, line);
        if found.is_none() && !self.given.is_empty() && !self.unsealed.replace(true) {
            // What was promised may say more than is known here.
            found = self.search_for(ty, name, line);
            self.unsealed.set(false);
            // But not that a T has a method of the program's: which one is meant is not known then.
            found = found.filter(|r| {
                let s = &self.sigs[r.callee.sig];
                self.in_lib || !s.user || !s.trait_name.is_empty() && !self.own_trait(&s.trait_name)
            });
        }
        self.sealing.replace(outer.0);
        self.holding.set(outer.1);
        found
    }

    // Is this place a T, of which there is only what was promised? Then what the type at hand has besides is not to be found (see `under`).
    fn seal(&self, place: &Ty) -> bool {
        let sealed = if self.unsealed.get() { None } else { self.sealed_in(place) };
        self.sealing.replace(sealed.map(|t| self.seal_of(t)));
        self.holding.set(sealed.is_none() && !self.unsealed.get() && !self.given.is_empty() && has_tag(&self.filled(place)));
        sealed.is_some() && !matches!(self.stem(place), Ty::Ref(_) | Ty::RefMut(_))
    }

    fn seal_of(&self, t: &Ty) -> ([String; 2], String) {
        ([key_of(&self.raw(t)), key_of(&self.shallow(t))], self.tag_of(t).unwrap_or_default())
    }

    // `r.read(buf)` with an `R: Read` that is a `&mut File`: the File is what can read (see `forwards`).
    fn by_forwarding(&self, place: &Ty, name: &str) -> Option<(usize, Vec<Ty>, Ty)> {
        let bounds = self.promises(&self.tag_of(place)?);
        let bound = bounds.into_iter().find(|b| !self.under(&con_name(b), name).is_empty() && self.forwards(place, &con_name(b)))?;
        let mut inside = Vec::new();
        let mut t = self.own(place);
        while let (Ty::RefMut(x), true) = (&t, self.forwards(&t, &con_name(&bound))) {
            inside.push(self.tagged(x));
            t = self.own(x);
        }
        let last = self.shallow(inside.last()?);
        let id = self.select(&last, &con_name(&bound), &payload(&bound), name)?;
        Some((id, inside, bound))
    }

    // Is this method there for a `t`? In a `Box<T>` or `Vec<T>` there is a T, whatever that is: an impl for a `Box<Card>` is not for that.
    fn matches_here(&self, s: &Sig, t: &Ty, map: &mut HashMap<String, Ty>) -> bool {
        if !s.user || !self.holding.get() {
            return self.matches(&s.self_ty, t, map);
        }
        let outer = self.sealed.replace(true);
        let fits = self.matches(&s.self_ty, t, map);
        self.sealed.set(outer);
        fits
    }

    fn implements_here(&self, t: &Ty, tr: &str) -> bool {
        if !self.holding.get() || is_dyn(&strip(&self.shallow(t))) {
            return true;
        }
        let outer = self.sealed.replace(true);
        let has = self.impls.get(tr).is_some_and(|l| l.iter().any(|i| self.matches(&i.self_ty, t, &mut HashMap::new())));
        self.sealed.set(outer);
        has
    }

    // The T in `T` or `&T`.
    pub(super) fn sealed_in<'a>(&'a self, place: &'a Ty) -> Option<&'a Ty> {
        let mut t = self.stem(place);
        while let Ty::Ref(x) | Ty::RefMut(x) = t {
            t = self.stem(x);
        }
        Some(t).filter(|t| match t {
            Ty::Tag(n, _) if n.contains("::") => !n.contains('~') || n.starts_with("impl~"),
            Ty::Tag(_, _) => self.is_only_bounds(t),
            _ => false,
        })
    }

    fn search_for(&mut self, ty: &Ty, name: &str, line: usize) -> Option<Res> {
        if let Some(mut way) = if self.given.is_empty() || !self.known(&strip_ref(&self.shallow(ty))) { None } else { self.way_by_promises(ty, name) } {
            let last = way.pop()?;
            let mut res = self.search_method(&last, name, line)?;
            way.append(&mut res.chain);
            res.chain = way;
            return Some(res);
        }
        let start = self.shallow(ty);
        let lent = self.raw(ty);
        if name == "clone_from" {
            // A Pin has the usual one, whatever is in it, and so has a ManuallyDrop.
            let (mut chain, mut whole) = (vec![start.clone()], lent.clone());
            while matches!(whole, Ty::RefMut(_)) || self.lacks(&whole, "Clone") {
                let Some(next) = self.deref_step(&whole) else { break };
                whole = self.raw(&next);
                chain.push(whole.clone());
            }
            let own_boxes = || self.is_user(&con_name(&peel(&whole))) && self.clones_as_box(&whole);
            if is_mark(&whole, "Pin") || !is_borrow(&whole) && (is_con(&peel(&whole), "ManuallyDrop") || own_boxes()) {
                return Some(self.found(self.under("Any", name)[0], whole, chain, false));
            }
        }
        if self.orders_by_lt(&lent, name) {
            return Some(self.found(self.under("Any", name)[0], lent, vec![start], false));
        }
        if let "into_inner" | "as_ref" | "as_mut" | "as_pin_ref" | "as_pin_mut" = name {
            if let Some((mut chain, inner)) = self.viewed(ty, name.starts_with("as_pin")) {
                chain.dedup();
                let id = self.under("Any", if name == "into_inner" { "get_mut" } else if name.ends_with("ref") { "as_ref" } else { "as_mut" })[0];
                return Some(self.found(id, inner, chain, false));
            }
        }
        if let ("as_deref_mut", Some(chain)) = (name, self.pinned_twice(ty)) {
            let id = self.under("Any", "as_mut")[0];
            let inner = chain[chain.len() - 1].clone();
            return Some(self.found(id, inner, chain, false));
        }
        if ["get_ref", "get_mut", "get_unchecked_mut", "into_ref", "as_ref", "as_mut"].contains(&name) && self.has_pins_own(ty, name) {
            // Pin's own, whatever it is a Pin of and whatever methods that has: the reference inside.
            let mut chain = vec![start];
            let mut t = self.raw(ty);
            while let Ty::Ref(x) | Ty::RefMut(x) = &t {
                t = self.raw(x);
                chain.push(self.shallow(&t));
            }
            let pointer = self.raw(&peel_one(&t));
            if is_mark(&pointer, "Box") {
                let there = self.shallow(&peel_one(&pointer));
                chain.push(there.clone());
                chain.dedup();
                return Some(self.found(self.under("Any", name)[0], there, chain, false));
            }
            let to = self.shallow(&t);
            if let (Ty::Ref(x) | Ty::RefMut(x), "as_ref") = (&to, name) {
                let whole = self.raw(x);
                let there = if is_mark(&whole, "SyncView") { whole } else { self.shallow(x) };
                chain.push(there.clone()); // what is there now, and not the place
                return Some(self.found(self.under("Any", name)[0], there, chain, false));
            }
            return Some(self.found(self.under("Any", "get_mut")[0], to, chain, false));
        }
        if name == "clone_from" {
            // A `&T` that takes the place of another, and not what the two lead to.
            let to = if let Ty::RefMut(x) = &start { self.shallow(x) } else { start.clone() };
            if let Ty::Ref(_) = &to {
                let chain = if self.is_mut(&start) { vec![start, to.clone()] } else { vec![start] };
                return Some(self.found(self.under("Any", name)[0], to, chain, false));
            }
        }
        // (An `impl Clone for Box<dyn Tr>` is a method like any other.)
        let place = self.raw(ty);
        let whole = self.raw(unborrowed(&place));
        let cloned_by_own = name == "clone" && is_mark(&whole, "Box") && self.impls.contains_key("Clone") && self.lookup_own(&whole, name).iter().any(|i| self.sigs[*i].trait_name == "Clone");
        let known = if self.given.is_empty() { None } else { self.known_as(&strip_ref(&self.tagged(ty))) };
        // (A `Box<T>` has no Clone if the T has none. Then a trait's `clone` of the T is the next to be found.)
        let of_boxed = known.is_none() && !self.given.is_empty() && name == "clone" && is_mark(&whole, "Box") && {
            let mut inside = peel_one(&whole);
            while is_mark(&self.raw(&inside), "Box") && self.tag_of(&inside).is_none() {
                inside = peel_one(&self.raw(&inside));
            }
            self.is_only_a_param(&inside) && self.std_promise(&inside, name, SelfKind::Value).is_none() && self.by_bound(&inside, name).is_some()
        };
        // Nor has a `Ref<T>` one.
        let of_guarded = !of_boxed && known.is_none() && !self.given.is_empty() && !matches!(place, Ty::Ref(_)) && is_guard(&con_name(&whole)) && {
            let inside = self.deref_step(&self.tagged(unborrowed(&place)));
            inside.is_some_and(|x| self.is_only_a_param(&x) && self.by_bound(&x, name).is_some())
        };
        let of_boxed = of_boxed || of_guarded;
        // (A `&T` can be cloned itself. A `&mut T` cannot, and what T has comes next.)
        let promised = known.is_some() && {
            let mut at = self.tagged(ty);
            while let (Ty::RefMut(x), false) = (self.shallow(&at), self.is_written_as_param(&at)) {
                at = self.tagged(&x);
            }
            self.by_bound(ty, name).is_some() || self.by_bound(&at, name).is_some()
        };
        if (name == "clone" || name == "to_owned") && !cloned_by_own && !of_boxed && !promised {
            // `x.clone()` copies one level of reference, no more; the reference itself if what it leads to has
            // no Clone, or if all that is known about x is that it is a T.
            let mut chain = vec![start.clone()];
            let itself = |x: &Ty| {
                if !self.given.is_empty() && self.is_only_a_param(x) && self.std_promise(x, "clone", SelfKind::Value).is_none() {
                    return true;
                }
                let whole = self.raw(x);
                let boxed = is_mark(&whole, "Box") || is_mark(&whole, "Pin") && is_mark(&peel_one(&whole), "Box");
                let x = self.shallow(x);
                if let (Ty::Ref(_), false) = (&x, boxed) {
                    return self.known_as(ty).is_some_and(|t| !t.starts_with('&') && !t.starts_with('='));
                }
                if let (Ty::RefMut(_), false) = (&x, boxed) {
                    return true;
                }
                let n = con_name(&x);
                // (A `Box<[T]>` has a Clone, a `[T]` has none.)
                is_mark(&whole, "AssertUnwindSafe") || !boxed && (["str", "std::OsStr", "std::Path"].contains(&n.as_str()) || is_slice(&x)) || (n.starts_with("dyn ") || self.is_user(&n) && !self.implements(&x, "Clone")) && !self.clones_as_box(&whole)
                    || self.known_as(ty).is_some_and(|t| !t.starts_with('&') && !t.starts_with('='))
            };
            let mut t = match &start {
                Ty::Ref(x) if name == "clone" && (is_mark(&place, "Pin") || itself(x)) => start.clone(), // (of a `Pin<&T>`, only the reference)
                Ty::Ref(x) | Ty::RefMut(x) => {
                    chain.push(self.shallow(x));
                    self.shallow(x)
                }
                other => other.clone(),
            };
            // What has no Clone itself but leads to something, as `lazy_static!` makes them, is looked through.
            let through = |cx: &Cx, t: &Ty| cx.is_user(&con_name(t)) && !cx.implements(t, "Clone") && cx.deref_step(t).is_some();
            while self.is_mut(&t) || name == "clone" && !matches!(&t, Ty::Ref(_)) && !matches!(&start, Ty::Ref(_)) && through(self, &t) {
                t = self.shallow(&self.deref_step(&t).unwrap());
                chain.push(t.clone());
            }
            let in_box = matches!(&start, Ty::Ref(x) if self.clones_as_box(x));
            while !in_box && self.lacks(&t, "Clone") {
                if matches!(&start, Ty::Ref(_)) && chain.len() == 2 && name == "clone" {
                    // All there is to clone is the reference.
                    t = start.clone();
                    chain.truncate(1);
                    break;
                }
                let Some(next) = self.deref_step(&t) else { break };
                t = self.shallow(&next);
                chain.push(t.clone());
            }
            // The `to_owned` of a `Box<str>` gives a `Box<str>`.
            let of = chain.len() - 1;
            let kept = if name == "to_owned" { self.raw(if of == 0 { ty } else { unborrowed(&place) }) } else { unit() };
            if of < 2 && is_mark(&kept, "Box") {
                return Some(self.found(self.under("Any", name)[0], kept, chain, false));
            }
            let mut ids = self.lookup(&t, name);
            if known.is_some() {
                ids.retain(|i| ["", "Clone", "ToOwned"].contains(&self.sigs[*i].trait_name.as_str()) && !(self.sigs[*i].user && self.sigs[*i].trait_name.is_empty()));
            }
            if name == "clone" && is_mark(&whole, "Box") && ids.iter().any(|i| self.sigs[*i].user && self.sigs[*i].trait_name != "Clone") && self.implements(&t, "Clone") {
                // The Box's own Clone comes before a `clone` that is not Clone's of what is in it.
                ids.retain(|i| {
                    let s = &self.sigs[*i];
                    !s.user || !s.trait_name.is_empty() && !(self.own_trait(&s.trait_name) && s.self_kind != SelfKind::Value)
                });
            }
            if known.is_none() && !self.given.is_empty() && has_tag(&self.filled(&whole)) {
                let outer = self.holding.replace(true);
                ids.retain(|i| {
                    let s = &self.sigs[*i];
                    !self.own_trait(&s.trait_name) || if s.in_trait { self.implements_here(&whole, &s.trait_name) } else { self.matches_here(s, &whole, &mut HashMap::new()) }
                });
                self.holding.set(outer);
            }
            let sig = if ids.is_empty() { self.under("Any", name)[0] } else { ids[0] };
            return Some(self.found(sig, t, chain, false));
        }
        if name == "borrow" || name == "borrow_mut" {
            if let Some(res) = self.lends_itself(ty, name) {
                return Some(res);
            }
        }
        // `T: AsRef<str> + Shown`, where Shown has an `as_ref(self)`: that is the one of a T, and not of a `&T`.
        let of_param = !self.given.is_empty() && (name == "as_ref" || name == "as_mut") && self.trait_methods.contains_key(name) && {
            let (mut at, mut first) = (self.tagged(ty), SelfKind::Value);
            while let Ty::Ref(x) | Ty::RefMut(x) = &at {
                first = if let Ty::Ref(_) = &at { SelfKind::Shared } else { SelfKind::Mut };
                at = self.tagged(x);
            }
            self.is_written_as_param(&at) && self.by_bound_to(&at, name, first).is_some_and(|(id, _, _)| self.own_trait(&self.sigs[id].trait_name))
        };
        if !of_param && (name == "as_ref" || name == "as_mut" && !self.given.is_empty()) {
            if let Some(res) = self.promised_as_ref(ty, name) {
                return Some(res);
            }
        }
        if !of_param && (name == "as_ref" || name == "as_mut") {
            if let Some((mut chain, inner)) = self.pointed_at(ty, name) {
                let inner = self.shallow(&inner);
                if name == "as_ref" {
                    chain.push(inner.clone());
                }
                let id = self.under("Any", name)[0];
                return Some(self.found(id, inner, chain, false));
            }
            // What has neither AsRef nor a method of that name leads to something that has.
            let tr = if name == "as_ref" { "AsRef" } else { "AsMut" };
            let mut chain = vec![start.clone()];
            let mut t = start.clone();
            while let Ty::Ref(x) | Ty::RefMut(x) = &t {
                t = self.shallow(x);
                chain.push(t.clone());
            }
            let refs = chain.len();
            while self.is_user(&con_name(&t)) && !is_own(&self.raw(&t)) && !self.impls.get(tr).is_some_and(|l| l.iter().any(|i| i.could_be(name_in(&t)))) && self.lookup(&t, name).iter().all(|i| !self.sigs[*i].user) {
                let Some(next) = self.deref_step(&t) else { break };
                if self.pointed_at(&next, name).is_some() || self.has_pins_own(&next, name) {
                    // A Box or Pin in there has that itself, whatever it holds.
                    let mut res = self.search_method(&next, name, line)?;
                    chain.append(&mut res.chain);
                    res.chain = chain;
                    return Some(res);
                }
                t = self.shallow(&next);
                chain.push(t.clone());
            }
            // A Guard or the like has neither, but what it leads to may be a Box or Pin.
            let mut beyond = chain.clone();
            let mut next = t.clone();
            while is_guard(&con_name(&next)) || ["ManuallyDrop", "Lazy"].contains(&con_name(&next).as_str()) {
                next = self.deref_step(&next)?;
                if self.pointed_at(&next, name).is_some() || self.has_pins_own(&next, name) {
                    let mut res = self.search_method(&next, name, line)?;
                    beyond.append(&mut res.chain);
                    res.chain = beyond;
                    return Some(res);
                }
                next = self.shallow(&next);
                beyond.push(next.clone());
            }
            if chain.len() > refs {
                let ids = self.lookup(&t, name);
                let sig = if ids.is_empty() { self.under("Any", name)[0] } else { ids[0] };
                return Some(self.found(sig, t, chain, false));
            }
        }
        let mut chain = vec![self.tagged(ty)];
        let mut nearer_than = false;
        // By rustc's rule there was nothing at some step. Should that lead nowhere, once more without the rule.
        let (mut skipped, mut doubt) = (false, false);
        let mut in_pin = false;
        loop {
            let mut cur = self.shallow(&chain[chain.len() - 1]);
            if let (Ty::Con(n, args), Some(tag)) = (&cur, self.tag_of(&chain[chain.len() - 1])) {
                if n == "Iter" {
                    let mut args = args.clone();
                    args[0] = self.with_tag(&tag, "Item", args[0].clone());
                    cur = Ty::Con(n.clone(), args);
                }
            }
            if !self.known(&cur) {
                self.solve_pending();
                for p in std::mem::take(&mut self.pending) {
                    match p {
                        Pending::AsRef(a, b) if self.shallow(&a) == cur => self.unify(&a, &strip(&b)),
                        other => self.pending.push(other),
                    }
                }
                self.assume_iters();
                if matches!(&cur, Ty::Var(v) if self.nevers.contains_key(v)) {
                    self.unify(&cur, &con(NEVER));
                }
                let place = chain[chain.len() - 1].clone();
                if let (false, Some((id, recv, bound))) = (self.known(&cur), self.by_bound_to(&place, name, self.lent_by(&chain))) {
                    let mut res = self.found(id, recv, chain, false);
                    res.bound = Some(bound);
                    return Some(res);
                }
                if let Some(mut way) = if self.known(&cur) || self.given.is_empty() { None } else { self.way_by_promises(&place, name) } {
                    chain.pop();
                    chain.append(&mut way);
                    continue;
                }
                if let (false, Some(id)) = (self.known(&cur), self.promised_by_std(&place, name)) {
                    return Some(self.found(id, cur, chain, false));
                }
                if !self.known(&cur) && !self.settle_object(&cur) && !self.reveal_with_usual(&cur, line) {
                    let by = if name == "extend" { "Extend" } else { "IntoIterator" };
                    let iterated = if self.under("Iter", name).is_empty() { None } else { self.promised_item(&cur, "Iterator") };
                    if let Some(item) = iterated {
                        return Some(self.found(self.under("Iter", name)[0], con1("Iter", item), chain, true));
                    }
                    let ranged = if ["contains", "start_bound", "end_bound"].contains(&name) { self.promised_item(&cur, "RangeBounds") } else { None };
                    if let Some(item) = ranged {
                        return Some(self.found(self.under("Range", name)[0], con1("Range", item), chain, false));
                    }
                    if let (Some(item), "into_iter" | "extend") = (self.promised_item(&cur, by), name) {
                        let like = if name == "extend" { "Vec" } else { "Iter" };
                        return Some(self.found(self.under(like, name)[0], con1(like, item), chain, name == "into_iter"));
                    }
                    if let Some(next) = self.promised_target(&cur) {
                        chain.push(next);
                        continue;
                    }
                    die(line, &format!("cannot infer the receiver type of `.{}()`; add an annotation", name));
                }
                continue;
            }
            if name == "into_iter" || name == "iter" {
                // Iterating a borrowed collection yields borrowed items.
                if let Ty::Ref(x) | Ty::RefMut(x) = &cur {
                    let inner = self.shallow(x);
                    let builtin = ["Vec", "Array", "VecDeque", "LinkedList", "HashMap", "BTreeMap", "HashSet", "BTreeSet", "Option"];
                    let promised = !self.given.is_empty() && matches!(self.tagged(&chain[chain.len() - 1]), Ty::Ref(x) | Ty::RefMut(x) if self.by_bound_to(&x, name, SelfKind::Shared).is_some());
                    if !promised && name == "into_iter" && builtin.contains(&con_name(&inner).as_str()) && self.deref_step(&inner).is_none() {
                        let is_mut = self.is_mut(&cur);
                        let ids = self.lookup(&inner, if is_mut { "iter_mut" } else { "iter" });
                        chain.push(inner.clone());
                        return Some(self.found(ids[0], inner, chain, false));
                    }
                }
            }
            let place = chain[chain.len() - 1].clone();
            let sealed = !self.given.is_empty() && self.seal(&place);
            if sealed && is_borrow(&cur) {
                if let Some((id, inside, bound)) = self.by_forwarding(&place, name) {
                    chain.extend(inside);
                    let mut res = self.found(id, self.shallow(&chain[chain.len() - 1]), chain, false);
                    res.bound = Some(bound);
                    return Some(res);
                }
            }
            if self.steps_past_pin(&mut chain, name, &mut in_pin) {
                continue;
            }
            if let Some(mut way) = if self.given.is_empty() { None } else { self.way_by_promises(&place, name) } {
                chain.pop();
                chain.append(&mut way);
                continue;
            }
            let step = if doubt { Step::Unsure } else { self.by_rule(&place, name) };
            if let Step::Nothing = step {
                if let Some(next) = self.step_on(&place, &cur, sealed) {
                    skipped = true;
                    chain.push(next);
                    continue;
                }
            }
            if let Step::Found(id, recv, inside, bound) = step {
                self.settle_number(&cur, &recv);
                if inside {
                    // (With its tag, if it is a type parameter's.)
                    chain.push(self.deref_step(&self.tagged(&place)).filter(|_| bound.is_some()).unwrap_or(recv.clone()));
                }
                let mut res = self.found(id, recv, chain, false);
                res.bound = bound;
                return Some(res);
            }
            if let Some(kind) = match &cur {
                _ if sealed => None, // (a T, whatever it is)
                Ty::Ref(_) => Some(SelfKind::Shared),
                Ty::RefMut(_) => Some(SelfKind::Mut),
                _ => None,
            } {
                // For `r: &mut R`, `r.gen()` takes `&mut self` of R before it would borrow r again.
                // With `impl<T: RngCore> Rng for T`, both would do.
                let inner = self.deref_step(&self.tagged(&place)).unwrap();
                let taken = match (self.probe(&place, name), self.tagged(&place)) {
                    // Written as a type parameter, it is no reference as far as the caller can tell. Nor in a Box.
                    (Some(_), Ty::Tag(_, _)) => true,
                    (Some(_), t) if unboxed(&t).is_some_and(|x| self.is_written_as_param(&x)) => true,
                    // `impl Write for &mut [u8]`: a slice finds Vec's methods here, and should not.
                    (Some(c), _) => self.sigs[c.0].self_kind == SelfKind::Value || is_slice(&self.shallow(&inner)) && is_borrow(&self.sigs[c.0].self_ty),
                    (None, _) => false,
                };
                // Nor does `impl Put for Vec<u8>` give a slice what `Put` has for everybody.
                let taken = taken || self.probe(&inner, name).is_some_and(|c| self.only_for_vecs(c.0, &self.shallow(&inner)));
                if let (Some((id, recv, bound)), false) = (self.probe(&inner, name), taken) {
                    if self.sigs[id].user && self.sigs[id].self_kind == kind && self.sigs[id].recv.is_none() && recv == self.shallow(&inner) {
                        chain.push(inner);
                        let mut res = self.found(id, recv, chain, false);
                        res.bound = bound;
                        return Some(res);
                    }
                }
            }
            if let Some((id, recv, bound)) = if self.given.is_empty() { None } else { self.by_bound_to(&place, name, self.lent_by(&chain)) } {
                let mut res = self.found(id, recv, chain, false);
                res.bound = Some(bound);
                return Some(res);
            }
            let mut own = self.raw(&place);
            let mut arc = None;
            let mut around = if chain.len() > 1 && is_con(&self.shallow(&chain[chain.len() - 2]), "Rc") { "Rc" } else { "" };
            if is_mark(&own, "Pin") && is_mark(&self.raw(&peel_one(&own)), "Box") {
                around = "Box"; // `self: Pin<Box<Self>>`
            }
            while is_own(&own) {
                let mut ids = self.with_self(self.lookup_own(&own, name), around);
                if sealed {
                    ids.retain(|i| self.may_be_promised(*i, ""));
                }
                if !ids.is_empty() {
                    return Some(self.found(ids[0], own, chain, false));
                }
                if is_arc(&own) {
                    arc = Some(own.clone());
                } else {
                    around = if is_mark(&own, "Box") { "Box" } else { "" };
                }
                own = self.raw(&peel_one(&own));
            }
            let mut ids = self.with_self(self.lookup(&cur, name), around);
            if ids.is_empty() && self.deref_step(&cur).is_none() {
                self.lenient.set(true);
                ids = self.with_self(self.lookup(&cur, name), around);
                self.lenient.set(false);
            }
            let is_method = |id: &usize| self.sigs[*id].self_kind != SelfKind::Static;
            if !ids.is_empty() && !ids.iter().any(is_method) && !self.trait_methods.contains_key(name) && self.deref_step(&cur).is_some() {
                // `Rc::as_ptr(&x)` is no method: `x.as_ptr()` is one of what is in the Rc.
                ids.clear();
            }
            if let (Ty::Ref(x) | Ty::RefMut(x), Some(id)) = (&cur, ids.first()) {
                // `(&x).f()` where both X and &X have an `f(&self)`: X's needs no further borrow.
                // And X's own `f(&self)` comes before a trait's `f(self)` for &X.
                let by_value = self.sigs[*id].self_kind == SelfKind::Value;
                if self.sigs[*id].user && (!by_value || !self.sigs[*id].trait_name.is_empty()) && !nearer_than && !sealed {
                    let nearer = match self.by_bound(x, name) {
                        Some((id, _, _)) => Some(id),
                        None => self.with_self(self.lookup(x, name), "").first().copied(),
                    };
                    // What Vec has, a slice need not have.
                    let nearer = nearer.filter(|i| !is_slice(&self.shallow(x)) || is_slice(&self.sigs[*i].self_ty) || !is_con(&self.sigs[*i].self_ty, "Vec") || for_slices(&self.sigs[*i]));
                    let nearer = nearer.filter(|i| !by_value || self.sigs[*i].trait_name.is_empty());
                    let nearer = nearer.filter(|i| !self.only_for_vecs(*i, &self.shallow(x)));
                    let kind = nearer.map(|i| self.sigs[i].self_kind);
                    if kind == Some(SelfKind::Shared) || (kind == Some(SelfKind::Mut) && matches!(cur, Ty::RefMut(_))) {
                        chain.push(*x.clone());
                        nearer_than = true;
                        continue;
                    }
                }
            }
            if let (Some(id), false) = (ids.first(), self.in_lib || !self.trait_methods.contains_key(name)) {
                // Called on the thing itself, a `&self` of any trait is tried before a `&mut self`, and `self` before both.
                let lent = matches!(&cur, Ty::Ref(_) | Ty::RefMut(_)) || chain.len() > 1 && matches!(self.shallow(&chain[chain.len() - 2]), Ty::Ref(_) | Ty::RefMut(_));
                // `Rc::strong_count(&x)` is no method at all.
                let rank = |i: usize| match self.sigs[i].self_kind {
                    SelfKind::Static => 3,
                    SelfKind::Mut => 2,
                    SelfKind::Shared => 1,
                    _ => 0,
                };
                if !self.sigs[*id].user && (!lent || rank(*id) == 3) && rank(*id) > 0 {
                    let mine = self.from_own_traits(&cur, name, &[]);
                    if !mine.is_empty() && rank(mine[0]) < rank(*id) {
                        ids = mine;
                    }
                }
            }
            if !ids.is_empty() {
                return Some(self.found(ids[0], arc.unwrap_or(cur), chain, false));
            }
            match &cur {
                Ty::RefMut(_) if self.only_by_mut(&cur) && !self.prelude("Iter", name).is_empty() => {
                    let item = self.item_of(&cur).unwrap_or(unit());
                    let sig = self.prelude("Iter", name)[0];
                    return Some(self.found(sig, con1("Iter", item), chain, true));
                }
                Ty::Ref(_) | Ty::RefMut(_) => {}
                _ => {
                    let mut ways = vec![ref_to(cur.clone()), mut_to(cur.clone())];
                    if let (Ty::Con(n, args), false) = (&cur, is_slice(&cur)) {
                        if n == "Vec" || n == "Array" {
                            ways.push(mut_to(slice_of(args[0].clone())));
                        }
                    }
                    for by in ways {
                        let ids = self.with_self(self.lookup(&by, name), "");
                        if !ids.is_empty() && self.sigs[ids[0]].user && self.sigs[ids[0]].self_kind == SelfKind::Value {
                            return Some(self.found(ids[0], by, chain, false));
                        }
                    }
                    let iterable = (is_range(&cur) && self.item_of(&cur).is_some()) || self.has_impl(&cur, "Iterator") || con_name(&cur).starts_with("dyn ") && self.item_of(&cur).is_some() || is_con(&cur, "Receiver") && name == "into_iter";
                    // `r.max(&w)` and `r.eq(&w)`, where `r` is a `&W`: an iterator would have to be W itself, or a `&mut W`.
                    let compares = !of_order(name).is_empty() && self.lent_by(&chain) == SelfKind::Shared && self.is_user(&con_name(&cur)) && !self.lacks(&cur, of_order(name));
                    if iterable && !compares && !(self.is_user(&con_name(&cur)) && not_every_iterators(name)) && !self.prelude("Iter", name).is_empty() {
                        self.wrapped_items(&cur); // `Either::Right(iter::empty())` has the items of the left
                        if name == "into_iter" && self.iterates_itself(&cur) {
                            // (`(&mut it).into_iter()` is the `&mut`.)
                            let n = if chain.len() > 1 && matches!(self.shallow(&chain[chain.len() - 2]), Ty::RefMut(_)) { chain.len() - 1 } else { chain.len() };
                            chain.truncate(n);
                            let t = self.own(&chain[n - 1]);
                            return Some(self.found(self.under("Any", "into_iter_itself")[0], t, chain, false));
                        }
                        let item = self.item_of(&cur).unwrap();
                        let sig = self.prelude("Iter", name)[0];
                        return Some(self.found(sig, con1("Iter", item), chain, true));
                    }
                }
            }
            match self.step_on(&place, &cur, sealed) {
                Some(next) => chain.push(next),
                None if skipped => {
                    (skipped, doubt) = (false, true);
                    chain.truncate(1);
                }
                None => break,
            }
        }
        let raw = self.under("PtrTo", name);
        // (`r.add(1)`, where `r` is a `&mut i32` and Add in scope, adds to the number.)
        let adds = !op_trait(name).is_empty() && !is_mark(&self.raw(ty), "*ptr") && self.traits_here().contains(op_trait(name));
        if self.is_mut(&start) && !raw.is_empty() && !adds {
            return Some(self.found(raw[0], start.clone(), vec![start], false));
        }
        let any = self.under("Any", name);
        if !any.is_empty() {
            let by_ref = self.sigs[any[0]].self_kind != SelfKind::Value;
            let mut chain = vec![start.clone()];
            let t = match &start {
                Ty::Ref(x) | Ty::RefMut(x) if by_ref => {
                    chain.push(self.shallow(x));
                    self.shallow(x)
                }
                other => other.clone(),
            };
            // What the type itself cannot do, what it points to might.
            let needs = match name {
                "to_string" => "Display",
                "hash" => "Hash",
                _ => of_order(name),
            };
            let mut t = t;
            // (There is an `add` for `&i32`, and none for `&mut i32` or an `Rc<i32>`.)
            let holds = |t: &Ty| matches!(t, Ty::Con(n, _) if is_guard(n) || ["Rc", "Lazy", "ManuallyDrop"].contains(&n.as_str()));
            let op = op_trait(name);
            let passes = |cx: &Cx, t: &Ty| !op.is_empty() && !cx.has_impl(t, op) && match t {
                Ty::RefMut(_) => true,
                Ty::Ref(x) => is_borrow(&cx.shallow(x)) || is_own(&cx.raw(x)) || holds(&cx.shallow(x)) || cx.lacks(&cx.shallow(x), op),
                t => holds(t) || cx.lacks(t, op),
            };
            while !needs.is_empty() && self.lacks(&t, needs) || needs.is_empty() && passes(self, &t) {
                let Some(next) = self.deref_step(&t) else { break };
                t = self.shallow(&next);
                chain.push(t.clone());
            }
            return Some(self.found(any[0], t, chain, false));
        }
        None
    }

    // A type of the program's own without this trait?
    pub(super) fn lacks(&self, t: &Ty, trait_name: &str) -> bool {
        let n = con_name(t);
        let single = is_guard(&n) || ["Lazy", "Mutex", "RwLock", "Condvar", "Barrier", "Once", "UnsafeCell", "JoinHandle", "Receiver"].contains(&n.as_str());
        if trait_name == "Clone" && !self.is_user(&n) && !is_own(&self.raw(t)) && (single || n.starts_with("Atomic")) {
            return true;
        }
        if is_guard(&n) && ["Ord", "PartialOrd", "PartialEq", "Hash"].contains(&trait_name) {
            return true; // `cell.borrow().max(3)` is about what is in there
        }
        self.is_user(&con_name(t)) && !is_own(&self.raw(t)) && !self.implements(t, trait_name)
    }

    pub fn is_mut(&self, t: &Ty) -> bool {
        matches!(self.bare(t), Ty::RefMut(_))
    }

    pub(super) fn found(&self, sig: usize, mut recv: Ty, mut chain: Vec<Ty>, to_iter: bool) -> Res {
        let s = &self.sigs[sig];
        if s.in_trait && s.self_kind == SelfKind::Value && moves_bytes(&s.trait_name) {
            // A `&mut R` reads, too: `r.lines()` takes that, and not what it leads to.
            if let Some(k) = chain.iter().rposition(|t| self.is_mut(t)) {
                chain.truncate(k + 1);
                recv = chain[k].clone();
            }
        }
        Res { callee: Callee { sig, args: Vec::new(), self_ty: recv.clone() }, recv, chain, to_iter, bound: None }
    }
}

// What the Self in the type of a `self` is in: "Rc" for `Box<Rc<Self>>`. An impl may write it out: `own`.
fn right_around(t: &Ty, own: &Ty) -> &'static str {
    let (here, inside) = match t {
        _ if t == own => return "",
        Ty::Ref(x) | Ty::RefMut(x) => ("", *x.clone()),
        Ty::Con(n, args) if n == "Rc" => ("Rc", args[0].clone()),
        _ => match unmark(t) {
            Some(x) => (if is_mark(t, "Box") { "Box" } else { "" }, x),
            None => return "",
        },
    };
    match right_around(&inside, own) {
        "" => here,
        inner => inner,
    }
}
