// Programs whose `#[global_allocator]` does more than hand everything on to another one: it counts, keeps a list, or gives
// out odd addresses. Ruby allocates its own way, so in these all that allocates is Vec and Box, by way of src/std/heap.rs, which
// ask that allocator when std's do, and the program's own calls of `alloc`. Whatever else of std's might allocate is refused:
// only what is listed here is known not to.
use crate::ast::*;
use crate::infer::{Callee, Cx, Sig};
use crate::types::*;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Mutex;

// The name of the program's allocator, a static, if it is one of these.
static GIVEN: Mutex<String> = Mutex::new(String::new());

pub fn given() -> String {
    GIVEN.lock().unwrap().clone()
}

pub fn set_given(name: &str) {
    *GIVEN.lock().unwrap() = name.to_string();
}

const WHY: &str = "a global allocator that does more than hand everything on to another one would have to see every allocation of std's, and Ruby makes them its own way";

// Whatever such a program is refused for may have to do with that.
pub fn explained(msg: &str) -> String {
    if given().is_empty() { msg.to_string() } else { format!("{}: {}", WHY, msg) }
}

fn refuse(line: usize, what: &str) -> ! {
    die(line, what)
}

// What std itself allocates before `main` was looked at on a Mac.
pub fn refuse_elsewhere(line: usize) {
    if std::env::consts::OS != "macos" {
        die(line, WHY);
    }
}

// What a function of an allocator may call besides its own kind without anybody noticing.
const UNNOTICED: [&str; 14] = ["size", "align", "is_null", "cast", "get", "as_ptr", "from_size_align_unchecked", "null_mut", "null", "max", "min", "eq", "unwrap_unchecked", "pad_to_align"];

fn allocates(name: &str) -> bool {
    ["alloc", "free", "calloc", "memalign"].iter().any(|w| name.contains(w))
}

// Does this do nothing but ask another allocator, or one written in C?
fn passes_on(body: &Block) -> bool {
    let mut only = true;
    walk_block(body, &mut |e| only = only && match &e.kind {
        ExprKind::Method(_, m, _, _) => allocates(m) || UNNOTICED.contains(&m.as_str()),
        ExprKind::Call(f, _) => matches!(&f.kind, ExprKind::Path(p) if p.canon.last().is_some_and(|n| allocates(n) || UNNOTICED.contains(&n.rsplit("::").next().unwrap())) || p.canon.last().is_some_and(|n| n == "Some")),
        ExprKind::Assign(_, _, _) | ExprKind::Format(_) | ExprKind::Macro(_, _) | ExprKind::Await(_) | ExprKind::Async(_, _) | ExprKind::Closure(_, _, _) | ExprKind::Loop(_, _) | ExprKind::While(_, _, _) => false,
        _ => true,
    });
    only
}

// Ruby allocates its own way. A global allocator that hands everything on to another one can stay where it is and
// is not asked. Does this program have one that does more?
pub fn has_say(p: &Program) -> bool {
    if p.allocator.is_none() {
        return false;
    }
    let (mut todo, mut done) = (Vec::new(), HashSet::new());
    for im in p.impls.iter().filter(|im| im.trait_ty.as_ref().is_some_and(|t| con_name(t) == "GlobalAlloc")) {
        todo.extend(im.fns.iter().map(Rc::clone));
    }
    // And whatever of the program's may be called from there, by name: what a method belongs to is not known yet.
    while let Some(f) = todo.pop() {
        let Some(body) = &f.body else { continue };
        if !passes_on(body) {
            return true;
        }
        let mut names = HashSet::new();
        walk_block(body, &mut |e| match &e.kind {
            ExprKind::Method(_, m, _, _) => { names.insert(m.clone()); }
            // (`layout` by itself is a variable.)
            ExprKind::Call(f, _) => if let ExprKind::Path(p) = &f.kind {
                names.insert(p.canon.last().unwrap().rsplit("::").next().unwrap().to_string());
            },
            _ => {}
        });
        names.retain(|n| done.insert(n.clone()));
        let all = p.fns.iter().chain(p.impls.iter().flat_map(|im| im.fns.iter())).chain(p.traits.iter().flat_map(|t| t.fns.iter()));
        todo.extend(all.filter(|f| !crate::library::is_lib_line(f.line) && names.contains(f.name.rsplit("::").next().unwrap())).map(Rc::clone));
    }
    false
}

// The owners in std.rsi whose functions never allocate, unless what they give says so or they are among LOUD.
const QUIET: [&str; 65] = [
    "Any", "Option", "Result", "Ordering", "Int", "UInt", "Float", "f32", "f64", "char", "bool", "str", "Vec", "Array", "array", "slice", "ptr", "mem", "cmp", "convert", "hint", "iter",
    "Iter", "Cell", "UnsafeCell", "RefCell", "OnceCell", "atomic", "Atomic_", "AtomicPtr", "NonNull", "PtrTo", "Pointer_", "MaybeUninit", "ManuallyDrop", "Layout", "alloc", "System", "Range",
    "RangeInclusive", "RangeFrom", "RangeTo", "RangeToInclusive", "RangeFull", "Bound", "ControlFlow", "Poll", "tuple", "fmt", "Formatter", "DebugStruct", "DebugTuple", "DebugList", "DebugSet", "DebugMap",
    "PhantomData", "*ptr", "any", "ascii", "Utf8Error", "ParseIntError", "()", "Guard", "Ref", "RefMut",
];

const LOUD: [&str; 12] = [
    "sort", "sort_by", "sort_by_key", "sort_by_cached_key", "extend", "unzip", "partition", "collect", "collect_into", "try_collect", "from_iter", "append",
];

// What only a Vec has, and not every slice. Those of a `std::VecIn` are in src/std/alloc.rs.
pub const OF_LISTS: [&str; 45] = [
    "append", "capacity", "clear", "dedup", "dedup_by", "dedup_by_key", "drain", "extend", "extend_from_slice", "extend_from_within", "extract_if", "insert", "insert_mut", "into_boxed_slice", "leak", "pop",
    "pop_if", "push", "push_mut", "remove", "reserve", "reserve_exact", "resize", "resize_with", "retain", "retain_mut", "set_len", "shrink_to", "shrink_to_fit", "spare_capacity_mut", "splice", "split_off",
    "swap_remove", "truncate", "try_reserve", "try_reserve_exact", "into_raw_parts", "into_parts", "into_flattened", "try_remove", "into_vec", "write", "write_all", "flush", "peek_mut",
];

// Types with memory of their own, other than Vec.
const OWNERS: [&str; 24] = [
    "String", "Box", "kept box", "Rc", "Arc", "Weak", "ArcWeak", "VecDeque", "LinkedList", "BinaryHeap", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "Mutex", "RwLock", "Condvar", "Sender", "SyncSender", "Receiver",
    "JoinHandle", "Thread", "Future", "LocalKey",
];

pub fn without_size(t: &Ty) -> bool {
    is_dyn(t) || is_con(t, "str") || is_mark(t, "dynfn") || matches!(t, Ty::Fn(_, _))
}

// Which type in here has memory that Ruby allocates? `[T]` is a Vec as well, but nobody has one that is not behind a pointer.
fn owner_in(t: &Ty, behind: bool, lists: bool) -> Option<String> {
    match t {
        Ty::Con(n, _) if OWNERS.contains(&n.as_str()) => Some(n.trim_start_matches("kept ").to_string()),
        Ty::Con(n, args) if n == "std::BoxIn" && !is_slice(&args[0]) && without_size(&args[0]) => Some("Box of something without a size".to_string()),
        Ty::Con(n, _) if n == "Vec" && lists && !behind => Some("Vec".to_string()),
        Ty::Con(n, args) => {
            let points = ["std::BoxIn", "*ptr", "NonNull", "AtomicPtr", "Iter", "PhantomData", "UnsafeCell", "Cell", "ManuallyDrop", "MaybeUninit"].contains(&n.as_str());
            args.iter().find_map(|a| owner_in(a, points, lists))
        }
        Ty::Ref(x) | Ty::RefMut(x) => owner_in(x, true, lists),
        _ => None,
    }
}

// And in the fields of the program's own types? (`seen` has the names of those that were looked at.)
fn owner_below(cx: &Cx, t: &Ty, seen: &mut HashSet<String>) -> Option<String> {
    let Ty::Con(n, args) = t else { return None };
    if let Some(found) = args.iter().find_map(|a| owner_below(cx, a, seen)) {
        return Some(found);
    }
    if n.starts_with("std::") || !cx.is_user(n) || !seen.insert(show(t)) {
        return None;
    }
    let mut types = Vec::new();
    if let Some(s) = cx.structs.get(n) {
        types = cx.fields_of(&s.generics, args, &s.fields);
    } else if let Some(e) = cx.enums.get(n) {
        types = e.variants.iter().flat_map(|v| cx.fields_of(&e.generics, args, &v.fields)).collect();
    }
    types.iter().find_map(|t| owner_in(t, false, false).or_else(|| owner_below(cx, t, seen)))
}

// Everything in this function has been given its type: is there anything that allocates without asking?
pub fn check(cx: &Cx, of: &Callee, body: &Block, testing: bool) {
    // (Methods that Ruby calls by name are compiled for every type. Nobody has a String to call this one with.)
    let sig = &cx.sigs[of.sig];
    if owner_in(&cx.exact(&of.self_ty), true, false).is_some() || sig.params.iter().any(|p| owner_in(&cx.concrete(p), true, false).is_some()) {
        return;
    }
    let mut seen = HashSet::new();
    walk_block(body, &mut |e| {
        if let ExprKind::Format(_) = &e.kind {
            return; // whoever wants the text has said so around it
        }
        let call = matches!(&e.kind, ExprKind::Call(_, _) | ExprKind::Method(_, _, _, _) | ExprKind::Macro(_, _));
        let t = cx.exact(&cx.types[e.id]);
        if let Some(n) = owner_in(&t, false, call).or_else(|| owner_below(cx, &t, &mut seen)) {
            refuse(e.line, &format!("a {} would have to ask it", n));
        }
        match &e.kind {
            ExprKind::Macro(name, _) if testing && ["println", "print", "eprintln", "eprint", "dbg"].contains(&name.as_str()) => refuse(e.line, "a test prints something, which std keeps in memory"),
            ExprKind::Macro(name, _) if name == "format" || name == "dbg" => refuse(e.line, &format!("`{}!` would have to ask it", name)),
            _ => {}
        }
        let sig = match (cx.res.get(&e.id), cx.calls.get(&e.id)) {
            (Some(r), _) => r.callee.sig,
            (_, Some(c)) => c.sig,
            _ => return,
        };
        check_call(&cx.sigs[sig], e.line);
        if let (Some(c), "std::BoxIn", true) = (cx.calls.get(&e.id), cx.sigs[sig].owner.as_str(), cx.sigs[sig].name.starts_with("new")) {
            let t = cx.exact(&c.args[0]);
            if is_slice(&t) {
                refuse(e.line, "an array in a Box that becomes one of a slice is not supported");
            }
            if is_mark(&t, "closure") && cx.layout_of(&t).map_or(true, |l| l.size == 0) {
                refuse(e.line, "a closure that holds nothing, in a Box, is not supported");
            }
        }
        // A `Box<dyn Tr>` is still one of Ruby's.
        if let Some(n) = cx.sigs[sig].params.iter().find_map(|p| owner_in(p, false, false)) {
            refuse(e.line, &format!("a {} would have to ask it", n));
        }
    });
}

fn check_call(sig: &Sig, line: usize) {
    let quiet = sig.user && (sig.rb.is_empty() || sig.rb.starts_with("Rust.ffi(") || sig.rb.starts_with("Rust::CHeap.") || sig.rb.starts_with("Rust::ThreadEnd.")) || ["std::process::abort", "std::process::exit", "std::heap::told", "panicking"].contains(&sig.name.as_str()) || ["std::System", "std::heap::GlobalAlloc", "std::Allocator"].contains(&sig.owner.as_str()) || sig.owner.starts_with("Atomic") || QUIET.contains(&sig.owner.as_str()) && !LOUD.contains(&sig.name.as_str());
    if !quiet {
        refuse(line, &format!("nobody has looked whether `{}` of {} asks it", sig.name, if sig.owner.is_empty() { "std" } else { &sig.owner }));
    }
}
