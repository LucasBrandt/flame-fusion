use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::expand::{place_of, Place};
use crate::infer::{is_con, is_fine, is_unit, raw_to, subst_con, FMT_TRAITS};
use crate::bridge::{main_of, read_header, Bridge, Export};
use crate::lexer::{lex, raw_name, says_dyn, Tok, KIND, T};
use crate::crates::{cfg_true, Attrs, Crate};
use crate::facts::{FORMATS, GIVEN, OPERATORS};
use crate::lifetimes::{bound_by, Lives};
use crate::library::{file_names, is_lib_line, library_of, mentions};
use crate::macros::{given_as, hidden, is_hidden, may_start, punct, Body, MacroDef, Pattern, Proc};
use crate::prelude::{parse_std, words, Late};
use crate::tokens::tokens_text;
use crate::typename::Lasting;
use crate::names::named_field;
use crate::modules::{PRELUDE_VALUES, group_end, item_at, off_inside, visibility, Modules};
use crate::unicode::{goes_on, normalized};

// `global_asm!("nop")`: without a label, nobody can get there. At its opening bracket.
pub fn does_nothing(toks: &[Tok], at: usize) -> bool {
    let texts = toks[at + 1..].iter().take_while(|t| t.kind == T::Str || t.text == ",").filter(|t| t.kind == T::Str);
    let mut lines = texts.clone().flat_map(|t| t.text.lines()).map(|l| l.split("//").next().unwrap_or("").trim()).filter(|l| !l.is_empty());
    texts.clone().count() > 0 && lines.all(|l| l.starts_with(|c: char| c.is_ascii_lowercase()) && !l.contains([':', ';']))
}

// An operand of an `asm!`: a register, a number or somewhere to go.
#[derive(Clone, Default)]
struct AsmOperand {
    name: String,
    how: String, // in, inout, const, ..
    from: Vec<Tok>,
    to: Vec<Tok>,
    wide: bool, // a vreg
    used: bool,
    written: bool,
}

pub struct Parser {
    pub toks: Vec<Tok>,
    pub pos: usize,
    pub next_id: usize,
    pub macro_list: Vec<Rc<MacroDef>>,
    pub macros: HashMap<String, usize>, // the ones in textual scope
    pub lent_macros: HashMap<(usize, String), usize>, // by crate: what `#[macro_use] extern crate` gives it
    pub macro_log: Vec<(String, Option<usize>)>,
    pub marks: usize,
    pub local_marks: HashMap<usize, usize>, // of local_inner_macros ones: their crate
    pub mark_parents: HashMap<usize, usize>, // of macros that macros wrote: whose expansion that was
    pub call: Tok, // the name in the macro call being expanded
    pub bridge: Bridge,
    pub rich_fns: bool, // may there be a module in a function, an exported macro, or the name of a file?
    pub byte: usize, // the last `b'x'`: which expression that is
    pub waiting: usize, // attributes nobody knows yet: a macro, or read by one
    pub patient: bool, // they may still turn out to be macros, so leave what they are on alone
    pub places: Vec<Place>, // where the files of each module are
    pub place: usize, // that of the module at hand
    pub included: HashSet<String>, // files that came by `include!`
    pub ahead: Vec<(String, Vec<Tok>)>, // files of modules in functions, which are parsed only once we get there
    pub exports: Vec<Export>, // if this is a macro crate
    pub helpers: HashSet<String>, // attributes that derive macros read
    exporting: Vec<(String, String)>, // the functions of the impl at hand that the linker sees
    skipped: usize, // how many items `#[cfg]` took out of the last list
    pub dry: bool, // only measuring: declare nothing
    pub plain: bool, // no item is declared in the block at hand, nor in the blocks in it; false for whatever puts other tokens in
    borrows: usize, // how many `x.borrow()` there have been
    pub sources: Vec<(usize, Vec<Tok>)>, // crates read and declared, dependencies first
    pub unresolved: Vec<(String, usize)>, // item macros the last walk could not find
    pub mods: Modules,
    pub names: Rc<Modules>, // the same, once everything is parsed
    pub cur: usize,
    open_mods: Vec<(usize, usize, usize)>, // the modules around this item: where to return to, which macros to keep, and their place
    no_struct: bool,
    defining: String, // the struct whose fields are being read: what `Self` is in their array lengths
    params: Vec<String>, // the type parameters in scope, which hide items of the same name
    closures: usize,
    calls: usize, // of macros so far
    pub written: Vec<Written>, // the closures of this function up to here
    within: Vec<(usize, usize)>, // those that what comes next came out of: how many tokens are left after each, and its number
    given: String, // see src/heap.rs
    pub low: bool, // the program looks at memory: keep what is normally erased from types
    saw_unsized: bool,
    self_sized: bool, // `where Self: Sized` came by
    wheres: Vec<Ty>, // bounds of a `where` that has no parameter to go with
    saw_fn: String, // the last of Fn, FnMut and FnOnce among some bounds
    target_changes: bool, // `type Target = dyn FnMut()` in the impl at hand
    about: Vec<(Ty, Ty)>, // what `Tr<Item: Show>` says besides, about `?it`, which is whatever has the bound
    pub looks_low: bool,
    lives: Lives,
    impl_args: Option<Vec<Generic>>, // `impl Trait` arguments met while reading a signature
    impl_rets: Option<Vec<Generic>>, // and those in what it returns, if the trait is the program's
    ret_at: usize, // where that starts
    spelled: (usize, &'static [&'static str]), // the closure last made out of one of std's trait functions, and its methods
    is_const: bool,     // the qualifiers just read included `const`
    impl_trait: String, // the trait of the impl being read
    binds: Vec<(String, usize)>, // the variables of this function so far, with their patterns' ids
    labels: Vec<(String, String)>, // of the loops and blocks around what is being read, as written, and a name that no other around it has
    impl_self: String, // the type of the impl around, if it has no parameters
    outer_self: String, // the same in an item inside of a method, where `Self(1)` is the only way to say it
    impl_assoc: Option<(Ty, Vec<String>)>, // the same with its arguments, and the types it names
    vague: String, // the last thing in a type that rustc's names tell apart and `Ty` does not
    of_impl: String, // how the full path of the next method starts
    pub late: Vec<Late>, // of std.rsi: see prelude.rs
    pub patterns: HashMap<usize, Rc<Pattern>>, // of the macros used so far, by macro and rule
    pub forks: Vec<bool>, // see match_rule
    pub stmt_at: usize, // where the last expression that is a statement began
    pub halves: Vec<usize>, // where `split` has made two out of one, while measuring
    pub fork: usize,
    pub blank_end: usize, // the input of the macro at hand ends with so many `$v:vis` that were empty
    pub blank_had: (usize, usize), // how many of the BLANKs at a place have been matched
    pub bodies: HashMap<usize, Rc<Body>>,
    pub source: String, // all of std.rsi
    pub std_fns: HashSet<String>, // its functions: "thread::spawn"
    pub words: HashSet<String>, // every name in the source
    pub prog: Program,
}

// The traits that say nothing about what a trait object does.
pub const AUTO: [&str; 5] = ["Send", "Sync", "Unpin", "UnwindSafe", "RefUnwindSafe"];

fn boxed(e: Expr) -> Box<Expr> {
    Box::new(e)
}

pub fn parent_dir(path: &str) -> String {
    match path.rfind('/') {
        Some(i) => path[..i].to_string(),
        None => ".".to_string(),
    }
}

// What the compiler derives itself.
pub const DERIVES: [&str; 9] = ["Debug", "Clone", "Copy", "PartialEq", "Eq", "Hash", "PartialOrd", "Ord", "Default"];

// The PartialOrd that rustc derives for a type without type parameters asks its Ord, if it knows by then that this is derived, too:
// in the same `derive` or one before. Any other goes through the fields.
fn by_cmp(both: bool, generics: &[Generic], derives: &mut Vec<String>) {
    if both && generics.iter().all(|g| g.const_ty.is_some()) {
        derives.push(BY_CMP.to_string());
    }
}

pub const BY_CMP: &str = "PartialOrd by Ord";

// Names that only matter to a program that cares how values lie in memory.
const LOW: [&str; 57] = [
    "read_volatile", "write_volatile", "read_unaligned", "write_unaligned",
    "size_of", "size_of_val", "align_of", "align_of_val", "min_align_of", "min_align_of_val", "offset_of", "transmute", "transmute_copy", "MaybeUninit",
    "alloc", "dealloc", "realloc", "alloc_zeroed", "NonNull", "addr_of", "addr_of_mut", "from_raw_parts", "from_raw_parts_mut", "from_raw_parts_in",
    "as_ptr", "as_mut_ptr", "as_ptr_range", "as_mut_ptr_range", "spare_capacity_mut", "set_len", "new_uninit", "increment_strong_count", "decrement_strong_count", "into_non_null", "new_zeroed_slice", "new_uninit_slice", "new_zeroed",
    "type_name", "type_name_of_val", "TypeId", "align_to", "align_to_mut", "element_offset", "subslice_range", "substr_range",
    "uninitialized", "conjure_zst", "from_ref", "from_mut", "slice_from_raw_parts", "slice_from_raw_parts_mut", "copy_nonoverlapping", "swap_nonoverlapping", "as_mut_vec", "CStr", "CString", "file_as_c_str",
];

// Those of them that are functions and nothing else, so that a program may well have its own.
const LOW_FNS: [&str; 11] = [
    "size_of", "size_of_val", "align_of", "align_of_val", "min_align_of", "min_align_of_val", "transmute", "transmute_copy", "type_name", "type_name_of_val", "offset_of",
];

// May an item start with this word? (Or `thread_local!`, or `pub`, which one of the others comes after.)
fn starts_item(word: &str) -> bool {
    match word {
        "const" | "unsafe" | "async" | "extern" | "safe" | "default" | "union" | "fn" | "struct" | "enum" | "trait" | "mod" | "static" | "type" | "impl" | "use" | "macro_rules" | "thread_local" => true,
        _ => false,
    }
}

// Names that mean pointer arithmetic, but only if there are any pointers.
const RAW: [&str; 24] = [
    "add", "sub", "offset", "offset_from", "read", "write", "cast", "swap", "replace", "as_ref", "as_mut", "eq", "addr", "copy_to", "copy_from", "copy",
    "is_aligned", "align_offset", "drop_in_place", "write_bytes", "as_ref_unchecked", "as_mut_unchecked", "cast_mut", "cast_const",
];

// What stands for the value of a static that C has: `?extern static environ`.
pub const FOREIGN: &str = "?extern static ";

// Not one of the words that `is_low` is looking for.
fn is_dull(word: &str) -> bool {
    !(["use", "ptr", "union", "raw", "into_raw", "from_raw", "take", "map", "from_parts", "System", "Global"].contains(&word)
        || ["wrapping_", "byte_", "into_raw_", "into_parts", "size_of", "align_of"].iter().any(|w| word.starts_with(w))
        || RAW.contains(&word)
        || LOW.contains(&word))
}

// Does this program look at memory? If its raw pointers only link things together, they can stay
// ordinary Ruby references.
pub fn is_low(toks: &[Tok]) -> bool {
    let at = |i: usize, text: &str| i < toks.len() && toks[i].text == text;
    let mut pointers = false;
    let mut raw = false;
    // Names the program gives to functions of its own: those are std's only after `mem::` or in a `use`.
    let mut own: HashSet<&str> = HashSet::new();
    let mut named: Vec<&str> = Vec::new();
    let mut in_use = false;
    // Most words mean nothing here, wherever they are but after `ptr::`.
    let mut dull: HashSet<&str> = HashSet::new();
    let mut after_ptr = 0;
    for i in 0..toks.len() {
        let word = toks[i].text.as_str();
        let kind = toks[i].kind;
        if kind == T::Ident && i != after_ptr {
            if dull.contains(word) {
                continue;
            }
            if is_dull(word) {
                dull.insert(word);
                continue;
            }
        }
        match kind {
            T::Punct => match word {
                "*" => if at(i + 1, "const") || at(i + 1, "mut") {
                    pointers = true;
                    raw = raw || at(i + 2, "(") && at(i + 3, ")"); // a null one may be read and written
                },
                ";" => in_use = false,
                "..." => if i > 0 && at(i - 1, ":") {
                    return true; // a VaList
                },
                _ => {}
            },
            T::Ident => {
                if word == "use" {
                    in_use = true;
                }
                if word == "ptr" && at(i + 1, "::") {
                    after_ptr = i + 2;
                }
                pointers = pointers || (word == "ptr" && at(i + 1, "::"));
                raw = raw || RAW.contains(&word) || word.starts_with("wrapping_") || word.starts_with("byte_");
                let union = word == "union" && !(i > 0 && at(i - 1, "fn")) && toks[i + 1].kind == T::Ident && !at(i + 1, "as");
                let path = i > 1 && at(i - 1, "::") && at(i - 2, "ptr") && !["null", "null_mut"].contains(&word);
                let borrow = word == "raw" && i > 0 && at(i - 1, "&") && (at(i + 1, "const") || at(i + 1, "mut"));
                // A Box can be a pointer and back without anyone minding; a count has to come along.
                let counted = (word == "into_raw" || word == "from_raw") && i > 1 && (at(i - 1, ".") || (!at(i - 2, "Box") && !at(i - 2, ">")));
                let boxed = (word == "take" || word == "map") && i > 1 && at(i - 1, "::") && at(i - 2, "Box");
                let parts = match word {
                    "from_parts" | "System" | "Global" => true,
                    "allocator" => i > 0 && at(i - 1, ".") && at(i + 1, "("),
                    _ => word.starts_with("into_") && (word.starts_with("into_raw_") || word.starts_with("into_parts")),
                };
                if union || path || borrow || counted || boxed || parts {
                    return true;
                }
                if word.starts_with("size_of") || word.starts_with("align_of") || LOW.contains(&word) {
                    if !LOW_FNS.contains(&word) || in_use || i > 1 && at(i - 1, "::") && !["self", "Self", "crate", "super"].contains(&toks[i - 2].text.as_str()) {
                        return true;
                    }
                    if i > 0 && at(i - 1, "fn") {
                        own.insert(word);
                    } else {
                        named.push(word);
                    }
                }
            }
            // `{:p}`, but these lines are in a program too.
            T::Str => {
                if toks[i].suffix == "c" || (word.contains("p}") && (word.contains(&format!("{}p}}", ':')) || word.contains(&format!("{}#p}}", ':')))) {
                    return true;
                }
            }
            _ => {}
        }
    }
    (pointers && raw) || named.iter().any(|w| !own.contains(w))
}

// Functions of std's traits that are no more than these methods, one after the other. Which type
// `From::from` makes only shows in what becomes of it, just as with `into`.
fn by_method(p: &Path) -> &'static [&'static str] {
    let at = usize::from(p.canon.len() == 3 && ["ops", "iter", "convert", "future", "pin", "borrow"].contains(&p.canon[0].as_str()));
    // (`<P as Iterator>::max(p)`: without its trait, `max` is Ord's, which takes two.)
    let larger = p.canon.len() == 2 + at && p.canon[at] == "Iterator" && ["max", "min"].contains(&p.canon[at + 1].as_str());
    if p.owner.is_some() && !larger || p.canon.len() != 2 + at || !p.owner_gens.is_empty() {
        return &[];
    }
    match (p.canon[at].as_str(), p.canon[at + 1].as_str()) {
        ("FromIterator", "from_iter") => &["into_iter", "collect"],
        ("Sum", "sum") => &["sum"],
        ("Product", "product") => &["product"],
        _ if !p.gens.is_empty() => &[],
        ("From", "from") | ("Into", "into") => &["into"],
        ("Iterator", "max") => &["max"],
        ("Iterator", "min") => &["min"],
        ("Deref", "deref") => &["deref"],
        ("DerefMut", "deref_mut") => &["deref_mut"],
        ("IntoFuture", "into_future") => &["into_future"],
        ("ToOwned", "to_owned") => &["to_owned"],
        ("Pin", "as_ref") => &["as_ref"],
        ("Pin", "as_mut") => &["as_mut"],
        _ => &[],
    }
}

// The trait that a method is of which stands for one of the calls above.
pub fn std_trait_of(name: &str) -> &'static str {
    match name {
        "into_iter" => "IntoIterator",
        "collect" | "sum" | "product" | "max" | "min" => "Iterator",
        "into" => "Into",
        "try_into" => "TryInto",
        "deref" => "Deref",
        "deref_mut" => "DerefMut",
        "into_future" => "IntoFuture",
        "to_owned" => "ToOwned",
        "as_ref" => "AsRef",
        "as_mut" => "AsMut",
        "borrow" => "Borrow",
        "borrow_mut" => "BorrowMut",
        _ => "",
    }
}

// Is there more to assigning to this than Ruby's `a, b = x` does?
fn takes_apart(e: &Expr, top: bool, mods: &Modules, at: usize) -> bool {
    match &e.kind {
        ExprKind::Tuple(items) => !top || items.iter().any(|x| takes_apart(x, false, mods, at)),
        ExprKind::Path(p) if names_unit(p, mods, at) => true,
        ExprKind::Array(_, _) | ExprKind::Struct(_, _, _) | ExprKind::Range(None, None, false) => true,
        ExprKind::Path(p) => !top && p.segs[0] == "_", // it has to go before the others arrive
        ExprKind::Call(f, _) => matches!(&f.kind, ExprKind::Path(_)),
        _ => false,
    }
}

// Is this place none, but a unit struct or a variant? `S = f();` is `let S = f();`
fn names_unit(p: &Path, mods: &Modules, at: usize) -> bool {
    let last = &p.segs[p.segs.len() - 1];
    if !last.starts_with(|c: char| c.is_uppercase()) {
        return false;
    }
    if p.owner.is_some() || p.segs[0] == "Self" {
        return true;
    }
    match mods.known_value(at, &p.segs) {
        Some(k) if k.len() == 1 => mods.is_type(&k[0]) && !mods.no_value.contains(&k[0]),
        Some(_) => true,
        None => p.segs.len() > 1 && p.segs[p.segs.len() - 2].starts_with(|c: char| c.is_uppercase()),
    }
}

// What the linker calls this function, if it gets to see it.
fn exported(attrs: &Attrs, name: &str) -> Option<String> {
    attrs.text("export_name").or(if attrs.has("no_mangle") { Some(name.to_string()) } else { None })
}

pub fn parse_crates(crates: Vec<Crate>, std: &mut Parser, bridge: Bridge) -> Parser {
    let mut p = Parser::over(Vec::new(), std.next_id);
    p.bridge = bridge;
    p.bridge.rewind();
    p.low = std.low;
    p.meet(std);
    p.mods.mixed = crates.iter().any(|c| c.edition != crates[0].edition);
    p.mods.crates = crates;
    let main = p.mods.crates.len() - 1;
    p.mods.main = main;
    p.mods.crates.push(Crate { name: "std".to_string(), edition: 2021, cfgs: if p.low { ["low".to_string()].into_iter().collect() } else { HashSet::new() }, ..Crate::default() });
    for name in file_names() {
        add_file(&name);
    }
    for k in 0..main + 2 {
        let path = if k == main { String::new() } else { p.mods.crates[k].name.clone() };
        let root = p.mods.list.len();
        p.mods.krate = k;
        p.mods.add(root, false, &path);
        p.mods.crates[k].root = root;
    }
    // Everything is read and declared before anything is parsed, so that paths can be resolved.
    p.declare_crate(main, None);
    let mut wanted = Vec::new();
    for toks in p.sources.iter().map(|s| &s.1).chain(p.ahead.iter().map(|a| &a.1)) {
        mentions(toks, &mut wanted);
        words(toks, &mut p.words);
        p.looks_low = p.looks_low || is_low(toks);
    }
    if p.looks_low && !p.low && !p.lower(std) {
        return p;
    }
    let lib = library_of(wanted, main + 1);
    words(&lib, &mut p.words);
    p.declare_crate(main + 1, Some(lib));
    // The library first: the rest may use its types in constants.
    p.mods.complete();
    let mut sources = std::mem::take(&mut p.sources);
    sources.rotate_right(1);
    for (k, toks) in sources {
        p.parse_crate(k, toks);
    }
    p.mods.krate = main;
    if !p.given.is_empty() {
        // `std::heap::begin();` comes first in `main`, and `std::heap::listen();` in a test.
        let testing = p.testing();
        for k in 0..p.prog.fns.len() {
            let mut f = (*p.prog.fns[k]).clone();
            if !(if testing { p.prog.tests.iter().any(|t| t.name == f.name) } else { f.name == "main" }) {
                continue;
            }
            let first = p.call_of(f.line, &[if testing { "std::heap::listen" } else { "std::heap::begin" }], Vec::new());
            if let Some(b) = &mut f.body {
                b.stmts.insert(0, Stmt::Expr(first));
            }
            p.prog.fns[k] = Rc::new(f);
        }
    }
    // `use app::run as main;`
    if !p.prog.fns.iter().any(|f| f.name == "main") {
        if let Some(path) = p.mods.known(p.mods.crates[main].root, &vec!["main".to_string()]) {
            let name = &path[path.len() - 1];
            if let Some(f) = p.prog.fns.iter().find(|f| f.name == *name).cloned() {
                let mut f = (*f).clone();
                f.name = "main".to_string();
                f.foreign = false;
                p.prog.fns.push(Rc::new(f));
            }
        }
    }
    p.prog.homes = p.mods.homes.clone();
    // `use app::run as main;`
    let root = p.mods.crates[main].root;
    if !p.mods.list[root].items.contains_key("main") {
        let to = p.mods.resolve_value(root, &vec!["main".to_string()]);
        if let Some(f) = p.prog.fns.iter().find(|f| to.len() == 1 && f.name == to[0]) {
            let mut f = (**f).clone();
            f.name = "main".to_string();
            f.foreign = false;
            p.prog.fns.push(Rc::new(f));
        }
    }
    let aliases: HashMap<String, AliasDef> = p.prog.aliases.iter().map(|a| (a.name.clone(), a.clone())).collect();
    for (k, link) in std::mem::take(&mut p.prog.externs) {
        let mut f = (*p.prog.fns[k]).clone();
        // A struct itself, and not a pointer to one: `Gen::by_value` has the layout to put there.
        let own = |name: String| if p.prog.structs.iter().any(|s| s.name == name) || p.prog.enums.iter().any(|e| e.name == name) { "by_value".to_string() } else { name };
        let kinds: Vec<String> = f.params.iter().map(|x| format!(":{}", own(ffi_name(x.ty.as_ref().unwrap(), &aliases)))).collect();
        let slots: Vec<String> = (1..=kinds.len()).map(|i| format!("${}", i)).collect();
        // C calls back: runtime/memory.rb knows how.
        p.looks_low = p.looks_low || kinds.iter().any(|k| k.starts_with(":\"fn "));
        if let Some(path) = p.prog.exports.get(&link) {
            // The program links to itself.
            let line = f.line;
            let mut args = Vec::new();
            for (i, x) in f.params.iter_mut().enumerate() {
                let name = format!("a{}", i + 1);
                x.pat = Pat { id: p.next_id, line, kind: PatKind::Bind(name.clone(), false, RefKind::Move, None) };
                let own = Path { segs: vec![name.clone()], canon: vec![name], gens: Vec::new(), owner_gens: Vec::new(), owner: None };
                args.push(Expr { id: p.next_id + 1, line, kind: ExprKind::Path(own) });
                p.next_id += 2;
            }
            let to = Expr { id: p.next_id, line, kind: ExprKind::Path(path.clone()) };
            let call = Expr { id: p.next_id + 1, line, kind: ExprKind::Call(Box::new(to), args) };
            p.next_id += 2;
            f.body = Some(Block { stmts: Vec::new(), tail: Some(Box::new(call)) });
            p.prog.fns[k] = Rc::new(f);
            continue;
        }
        let ret = if is_unit(&f.ret) || f.ret == Ty::Param("!".to_string()) { "void".to_string() } else { own(ffi_name(&f.ret, &aliases)) };
        f.rb = format!("Rust.ffi(\"{}\", [{}], :{}).call({})", link, kinds.join(", "), ret, slots.join(", "));
        if link == "__error" || link == "__errno_location" {
            f.rb = "Rust::LastError.place".to_string(); // where errno is
        }
        // Memory of C's that only the program knows is like any other of its own, and what copies bytes needs no C for it.
        let pointers = f.params.iter().filter(|x| matches!(x.ty.as_ref(), Some(Ty::Con(n, _)) if n == "*ptr")).count();
        if ["malloc", "calloc", "realloc", "free", "posix_memalign", "aligned_alloc", "memcpy", "memmove", "memset", "memcmp"].contains(&link.as_str()) && pointers == kinds.iter().filter(|k| *k == ":ptr").count() {
            f.rb = format!("Rust::CHeap.{}({})", link, slots.join(", "));
        }
        if ["pthread_key_create", "pthread_key_delete", "pthread_setspecific", "pthread_getspecific", "_tlv_atexit", "__cxa_thread_atexit_impl"].contains(&link.as_str()) {
            f.rb = format!("Rust::ThreadEnd.{}({})", link.trim_start_matches('_'), slots.join(", "));
        }
        if p.low && ret == "ptr" {
            f.rb.push_str(".cast($Lr)");
        }
        p.prog.fns[k] = Rc::new(f);
    }
    // `impl Alias<T> { .. }` is about the type behind the alias, and so is `self: Alias<Self>`.
    let behind = |t: &Ty, own: &Vec<Generic>| {
        let mut t = t.clone();
        while let Ty::Con(name, args) = &t {
            let a = match aliases.get(name) {
                Some(a) if !own.iter().any(|g| g.name == *name) => a,
                _ => break,
            };
            let mut map = HashMap::new();
            for (k, g) in a.generics.iter().enumerate() {
                // `type Request<T = Body> = http::Request<T>`
                let left = g.default.as_ref().map(|d| subst_con(d, &map));
                if let Some(t) = args.get(k).cloned().or(left) {
                    map.insert(g.name.clone(), t);
                }
            }
            t = subst_con(&a.ty, &map);
        }
        t
    };
    let taken = |f: &mut Rc<FnDef>| {
        if let Some(t @ Ty::Con(n, _)) = &f.self_ty {
            if aliases.contains_key(n) {
                let (self_kind, self_ty, pins) = taken_as(behind(t, &f.generics));
                *f = Rc::new(FnDef { self_kind, self_ty, pins, ..(**f).clone() });
            }
        }
    };
    for im in p.prog.impls.iter_mut() {
        im.self_ty = behind(&im.self_ty, &im.generics);
        im.fns.iter_mut().for_each(taken);
    }
    for t in p.prog.traits.iter_mut() {
        t.fns.iter_mut().for_each(taken);
    }
    p.names = Rc::new(std::mem::take(&mut p.mods));
    p
}

// `format_args!("a{}", format_args!("b{}", x))` is `format_args!("ab{}", x)` to rustc, however the inner one was to be printed.
fn merged(pieces: Vec<Piece>) -> Vec<Piece> {
    let inner = |p: &Piece| match &bare(p.arg.as_ref()?).kind {
        ExprKind::Macro(name, args) if name == "format_args" => match &args[0].kind {
            ExprKind::Format(inner) => Some(inner.clone()),
            _ => None,
        },
        _ => None,
    };
    if !pieces.iter().any(|p| inner(p).is_some()) {
        return pieces;
    }
    let id = |p: &Piece| p.arg.as_ref().map(|a| a.id);
    let once = |p: &Piece| pieces.iter().filter(|q| id(q) == id(p)).count() == 1;
    let shows = |p: &Piece| !p.spec.ends_with(['x', 'X', 'o', 'b', 'e', 'E', 'p']) && p.spec_args.iter().all(|a| matches!(a.kind, ExprKind::Path(_) | ExprKind::Int(_, _)));
    let mut out = Vec::new();
    let mut lit = String::new();
    for p in &pieces {
        lit.push_str(&p.lit);
        let parts = inner(p).filter(|_| once(p) && shows(p)).unwrap_or_else(|| vec![Piece { lit: String::new(), ..p.clone() }]);
        for q in parts {
            lit.push_str(&q.lit);
            if q.arg.is_some() {
                out.push(Piece { lit: std::mem::take(&mut lit), ..q });
            }
        }
    }
    if !lit.is_empty() {
        out.push(Piece { lit, arg: None, spec: String::new(), spec_args: Vec::new() });
    }
    out
}

// Something that Ruby would print as a text that is always the same one.
pub fn fixed_text(e: &Expr) -> bool {
    match &bare(e).kind {
        ExprKind::Str(_) | ExprKind::Int(_, _) => true,
        ExprKind::Macro(name, _) => name == "format_args",
        _ => false,
    }
}

// Without the `&` before it.
fn bare(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Ref(_, x) => bare(x),
        _ => e,
    }
}

// `self: T`: which kind of `self` that is, its type if that says more, and how many Pins it is in.
fn taken_as(mut t: Ty) -> (SelfKind, Option<Ty>, usize) {
    let mut pins = 0;
    while let Ty::Con(n, args) = &t {
        if n != "Pin" || args.is_empty() {
            break;
        }
        pins += 1;
        t = args[0].clone();
    }
    match &t {
        Ty::RefMut(_) => (SelfKind::Mut, None, pins),
        Ty::Ref(x) if matches!(&**x, Ty::Con(n, _) if n == "Rc" || n == "Arc") => (SelfKind::Shared, Some(t.clone()), pins),
        Ty::Ref(_) => (SelfKind::Shared, None, pins),
        Ty::Con(n, _) if n != "Self" => (SelfKind::Value, Some(t.clone()), pins),
        _ => (SelfKind::Value, None, pins),
    }
}

// Cuts a crate into its items, each with an end of its own. A module is its head, its items, and `}`.
fn pieces(toks: Vec<Tok>) -> Vec<Vec<Tok>> {
    let mut ends = Vec::new();
    let mut i = 0;
    let last = toks.len() - 1;
    while i < last {
        let mut at = i;
        while toks[at].text == "#" && toks[at].kind == T::Punct {
            at = group_end(&toks, if toks[at + 1].text == "!" { at + 2 } else { at + 1 });
        }
        at = visibility(&toks, at).1;
        i = match item_at(&toks, at) {
            Some(it) if it.kind == "mod" && toks[it.name + 1].text == "{" => it.name + 2,
            Some(it) => it.end,
            None => {
                // A macro call, or a lone bracket or semicolon.
                let mut k = at;
                while k < last && (toks[k].kind == T::Ident || toks[k].text == "::" || toks[k].text == "!") {
                    k += 1;
                }
                if k > at && k < last { group_end(&toks, k) } else { k + 1 }
            }
        };
        i = i.min(last);
        ends.push(i);
    }
    let mut out = Vec::new();
    let mut toks = toks;
    // From the end on: that takes every token along only once.
    while let Some(end) = ends.pop() {
        toks.truncate(end);
        let mut piece = toks.split_off(ends.last().copied().unwrap_or(0));
        let line = piece[piece.len() - 1].line;
        piece.push(Tok { kind: T::Eof, text: String::new(), line, gap: true, ..Tok::default() });
        out.push(piece);
    }
    out.reverse();
    out
}

// `struct Command { subcommands: Vec<Self> }`: whoever looks at a field has another Self in mind.
fn name_self(mut fields: Vec<FieldDef>, name: &str, generics: &[Generic]) -> Vec<FieldDef> {
    let own = Ty::Con(name.to_string(), generics.iter().map(|g| con(&g.name)).collect());
    let map = HashMap::from([("Self".to_string(), own)]);
    for f in fields.iter_mut() {
        f.ty = crate::infer::subst_con(&f.ty, &map);
    }
    fields
}

fn ref_kind(by_ref: bool, is_mut: bool) -> RefKind {
    if !by_ref {
        return RefKind::Move;
    }
    if is_mut { RefKind::Mut } else { RefKind::Ref }
}

fn iter_ty(module: &str, name: &str, args: &Vec<Ty>) -> Option<Ty> {
    let item = iter_item(module, name, args)?;
    // Some of these have a Default that has to know what it wraps, and all can say what that is where they are asked for.
    let adapts = module == "iter" && ["Fuse", "Rev", "Enumerate", "Cloned", "Copied", "Flatten", "Chain", "Peekable", "Skip", "Take", "Cycle"].contains(&name);
    let kind = con(&format!("{}::{}", module, name)); // see `Cx::iter_kinds`
    let how = match (module, name) {
        _ if adapts => Ty::Con(name.to_lowercase(), args.clone()),
        ("iter", "Map" | "Filter" | "FilterMap") if is_con(&args[0], "Iter") && crate::types::one_at_most(&args[0], &|_| false) == Some(true) => con("one"),
        ("array", "IntoIter") if args.len() > 1 => Ty::Con("many".to_string(), vec![args[1].clone()]),
        _ => con("_"),
    };
    Some(Ty::Con("Iter".to_string(), vec![item, how, kind]))
}

// Every std iterator is one `Iter` type here. This is what the one called `name` in `module` yields.
pub fn iter_item(module: &str, name: &str, args: &Vec<Ty>) -> Option<Ty> {
    let shared = |t: &Ty| Ty::Ref(Box::new(t.clone()));
    let unique = |t: &Ty| Ty::RefMut(Box::new(t.clone()));
    let list = |t: &Ty| con1("Vec", t.clone());
    let project = |t: &Ty, what: &str| Ty::Proj(Box::new(t.clone()), what.to_string(), None);
    let string = || Ty::Ref(Box::new(con("str")));
    match module {
        "str" | "string" | "char" => {
            return Some(match name {
                "Chars" | "Drain" | "IntoChars" | "EscapeDebug" | "EscapeDefault" | "EscapeUnicode" | "ToUppercase" | "ToLowercase" => con("char"),
                "CharIndices" => tuple(vec![con("usize"), con("char")]),
                "Bytes" => con("u8"),
                "EncodeUtf16" => con("u16"),
                "Utf8Chunks" => con("Utf8Chunk"),
                "MatchIndices" | "RMatchIndices" => tuple(vec![con("usize"), string()]),
                "Lines" | "LinesAny" | "Split" | "RSplit" | "SplitN" | "RSplitN" | "SplitTerminator" | "RSplitTerminator" => string(),
                "SplitInclusive" | "SplitWhitespace" | "SplitAsciiWhitespace" | "Matches" | "RMatches" => string(),
                _ => return None,
            });
        }
        "ascii" if name == "EscapeDefault" => return Some(con("u8")),
        _ => {}
    }
    if args.is_empty() {
        return if module == "slice" && name == "EscapeAscii" { Some(con("u8")) } else { None };
    }
    let first = &args[0];
    let last = &args[args.len() - 1];
    if ["hash_map", "btree_map"].contains(&module) && args.len() > 1 {
        return Some(match name {
            "Iter" | "Range" => tuple(vec![shared(first), shared(&args[1])]),
            "IterMut" | "RangeMut" => tuple(vec![shared(first), unique(&args[1])]),
            "IntoIter" | "Drain" | "ExtractIf" => tuple(vec![first.clone(), args[1].clone()]),
            "Keys" => shared(first),
            "Values" => shared(&args[1]),
            "ValuesMut" => unique(&args[1]),
            "IntoKeys" => first.clone(),
            "IntoValues" => args[1].clone(),
            _ => return None,
        });
    }
    let item = project(first, "Item");
    Some(match (module, name) {
        ("iter", "Map") => project(last, "Output"),
        ("iter", "FilterMap" | "MapWhile" | "Scan") => project(&project(last, "Output"), "Item"),
        ("iter", "Filter" | "Inspect" | "Skip" | "SkipWhile" | "Take" | "TakeWhile" | "StepBy" | "Rev" | "Peekable" | "Fuse" | "Chain" | "Cycle") => item,
        ("iter", "Cloned" | "Copied") => project(&item, "Target"),
        ("iter", "Enumerate") => tuple(vec![con("usize"), item]),
        ("iter", "Zip") => tuple(vec![item, project(last, "Item")]),
        ("iter", "FlatMap") => project(&args[1], "Item"),
        ("iter", "Flatten") => project(&item, "Item"),
        ("iter", "Once" | "Empty" | "Repeat" | "RepeatN" | "Successors") => first.clone(),
        ("iter", "FromFn") => project(&project(first, "Output"), "Item"),
        ("iter", "RepeatWith" | "OnceWith") => project(first, "Output"),
        ("slice", "Windows" | "Chunks" | "ChunksExact" | "RChunks" | "RChunksExact" | "ChunkBy") => shared(&list(first)),
        ("slice", "Split" | "RSplit" | "SplitN" | "RSplitN" | "SplitInclusive") => shared(&list(first)),
        ("slice", "ChunksMut" | "ChunksExactMut" | "RChunksMut" | "RChunksExactMut" | "ChunkByMut") => unique(&list(first)),
        ("slice", "SplitMut" | "RSplitMut" | "SplitNMut" | "RSplitNMut" | "SplitInclusiveMut") => unique(&list(first)),
        ("slice", "ArrayWindows") => shared(&Ty::Con("Array".to_string(), args.clone())),
        ("vec", "Splice") => item,
        ("mpsc", "Iter" | "TryIter" | "IntoIter") => first.clone(),
        ("slice" | "vec" | "array" | "option" | "result" | "hash_set" | "btree_set" | "linked_list" | "vec_deque" | "binary_heap", _) => match name {
            "Iter" | "Range" | "Union" | "Intersection" | "Difference" | "SymmetricDifference" => shared(first),
            "IterMut" => unique(first),
            "IntoIter" | "Drain" | "ExtractIf" | "IntoIterSorted" => first.clone(),
            _ => return None,
        },
        _ => return None,
    })
}

pub fn is_binding(t: &Ty) -> bool {
    match t {
        Ty::Con(n, _) => n.starts_with('='),
        _ => false,
    }
}

// The operator behind a method of std's operator traits.
fn operator_of(tr: &str, name: &str) -> Option<&'static str> {
    Some(match (tr, name) {
        ("Add", "add") => "+",
        ("Sub", "sub") => "-",
        ("Mul", "mul") => "*",
        ("Div", "div") => "/",
        ("Rem", "rem") => "%",
        ("BitAnd", "bitand") => "&",
        ("BitOr", "bitor") => "|",
        ("BitXor", "bitxor") => "^",
        ("Shl", "shl") => "<<",
        ("Shr", "shr") => ">>",
        ("AddAssign", "add_assign") => "+=",
        ("SubAssign", "sub_assign") => "-=",
        ("MulAssign", "mul_assign") => "*=",
        ("DivAssign", "div_assign") => "/=",
        ("RemAssign", "rem_assign") => "%=",
        ("BitAndAssign", "bitand_assign") => "&=",
        ("BitOrAssign", "bitor_assign") => "|=",
        ("BitXorAssign", "bitxor_assign") => "^=",
        ("ShlAssign", "shl_assign") => "<<=",
        ("ShrAssign", "shr_assign") => ">>=",
        ("PartialEq", "eq") => "==",
        ("PartialEq", "ne") => "!=",
        ("PartialOrd", "lt") => "<",
        ("PartialOrd", "le") => "<=",
        ("PartialOrd", "gt") => ">",
        ("PartialOrd", "ge") => ">=",
        ("Neg", "neg") => "neg",
        ("Not", "not") => "!",
        _ => return None,
    })
}

fn binary_prec(op: &str) -> usize {
    match op {
        "*" | "/" | "%" => 10,
        "+" | "-" => 9,
        "<<" | ">>" => 8,
        "&" => 7,
        "^" => 6,
        "|" => 5,
        "==" | "!=" | "<" | ">" | "<=" | ">=" => 4,
        "&&" => 3,
        "||" => 2,
        _ => 0,
    }
}

fn block_like(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::If(_, _, _) | ExprKind::Match(_, _) | ExprKind::Block(_) | ExprKind::Labeled(_, _) => true,
        ExprKind::While(_, _, _) | ExprKind::Loop(_, _) | ExprKind::For(_, _, _, _) => true,
        _ => false,
    }
}

// `Into::into`, `std::convert::Into::<T>::into` and `<X as Into<T>>::into`
pub fn by_name(p: &Path, trait_name: &str, method: &str) -> bool {
    let n = p.canon.len();
    n > 1 && p.canon[n - 2] == trait_name && p.canon[n - 1] == method
}

impl Parser {
    pub fn over(toks: Vec<Tok>, next_id: usize) -> Parser {
        Parser {
            toks,
            pos: 0,
            next_id,
            macro_list: Vec::new(),
            macros: HashMap::new(),
            lent_macros: HashMap::new(),
            macro_log: Vec::new(),
            marks: 0,
            exporting: Vec::new(),
            local_marks: HashMap::new(),
            mark_parents: HashMap::new(),
            skipped: 0,
            dry: false,
            plain: false,
            borrows: 0,
            sources: Vec::new(),
            unresolved: Vec::new(),
            call: Tok { col: 1, ..Tok::default() },
            bridge: Bridge::default(),
            rich_fns: false,
            byte: 0,
            waiting: 0,
            patient: false,
            places: Vec::new(),
            place: 0,
            included: HashSet::new(),
            ahead: Vec::new(),
            exports: Vec::new(),
            helpers: HashSet::new(),
            mods: Modules::default(),
            names: Rc::new(Modules::default()),
            cur: 0,
            open_mods: Vec::new(),
            no_struct: false,
            defining: String::new(),
            params: Vec::new(),
            closures: 0,
            calls: 0,
            written: Vec::new(),
            within: Vec::new(),
            low: false,
            given: crate::heap::given(),
            saw_unsized: false,
            self_sized: false,
            wheres: Vec::new(),
            saw_fn: String::new(),
            target_changes: false,
            about: Vec::new(),
            looks_low: false,
            lives: Lives { fine: is_fine(), ..Lives::default() },
            impl_args: None,
            impl_rets: None,
            ret_at: 0,
            spelled: (0, &[]),
            is_const: false,
            impl_trait: String::new(),
            labels: Vec::new(),
            binds: Vec::new(),
            impl_self: String::new(),
            outer_self: String::new(),
            impl_assoc: None,
            vague: String::new(),
            of_impl: String::new(),
            late: Vec::new(),
            patterns: HashMap::new(),
            forks: Vec::new(),
            stmt_at: 0,
            halves: Vec::new(),
            fork: 0,
            blank_end: 0,
            blank_had: (0, 0),
            bodies: HashMap::new(),
            source: String::new(),
            std_fns: HashSet::new(),
            words: HashSet::new(),
            prog: Program::default(),
        }
    }

    // Reads a crate and declares its items. Happens in the middle of reading another crate, as soon
    // as that one mentions it, so that its macros are ready.
    // Learns which names std has.
    fn meet(&mut self, std: &Parser) {
        let mut names = HashSet::new();
        for s in &std.prog.structs {
            names.insert(s.name.clone());
        }
        for e in &std.prog.enums {
            names.insert(e.name.clone());
            self.mods.variants.insert(e.name.clone(), e.variants.iter().map(|v| v.name.clone()).collect());
        }
        for t in &std.prog.traits {
            names.insert(t.name.clone());
        }
        for i in &std.prog.impls {
            if let Ty::Con(n, _) = &i.self_ty {
                names.insert(n.clone());
            }
        }
        for n in ["Iterator", "Array", "tuple", "Box", "Arc", "ArcWeak", "Guard", "Lazy", "Cow", "ManuallyDrop", "Pin", "Future", "Layout", "ThreadId", "Copy", "Clone", "Debug", "Display", "Ord", "Error", "Add", "Mul", "Ref", "RefMut", "PeekMut", "MutexGuard", "RwLockReadGuard", "RwLockWriteGuard", "Weak", "Result", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator", "FusedIterator", "Fn", "FnMut", "FnOnce", "AsyncFn", "AsyncFnMut", "AsyncFnOnce", "Send", "Sync", "Unpin", "UnwindSafe", "RefUnwindSafe", "Any", "AsRef", "Deref", "Into", "ScopedJoinHandle", "Some", "None"] {
            names.insert(n.to_string());
        }
        // What the program calls like one of these is something else, too.
        for n in OPERATORS.iter().chain(&GIVEN).chain(&FORMATS).chain(&["PartialEq", "Eq", "PartialOrd", "Hash", "Hasher", "BuildHasher", "Default", "TryFrom", "TryInto", "ToOwned", "ToString", "BorrowMut", "RangeBounds", "IntoFuture", "AssertUnwindSafe", "SyncView"]) {
            names.insert(n.to_string());
        }
        for n in ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64", "bool", "char", "str"] {
            names.insert(n.to_string()); // `struct u64;` is another type, wherever it can be seen
        }
        names.extend(PRELUDE_VALUES.iter().map(|n| n.to_string()));
        // For `use std::ops::Bound::*;`
        for e in &std.prog.enums {
            self.mods.variants.insert(e.name.clone(), e.variants.iter().map(|v| v.name.clone()).collect());
        }
        self.mods.taken.extend(names.iter().cloned());
        self.mods.std = names;
        self.mods.std_fns = std.std_fns.clone();
    }

    // Goes on as a program that looks at memory. So far nothing was parsed, only declared, and that comes out the
    // same unless the program has a name that std has just for such programs: then false, and it has to start over.
    fn lower(&mut self, std: &mut Parser) -> bool {
        let known = std::mem::take(&mut self.mods.std);
        let own = self.mods.taken.clone();
        let source = std::mem::take(&mut std.source);
        *std = parse_std(source, true);
        self.meet(std);
        self.next_id = std.next_id;
        let end = self.mods.crates.len() - 1;
        self.mods.crates[end].cfgs.insert("low".to_string());
        self.low = !self.mods.std.iter().any(|n| own.contains(n) && !known.contains(n));
        self.low
    }

    pub fn declare_crate(&mut self, k: usize, given: Option<Vec<Tok>>) {
        self.mods.crates[k].loaded = true;
        if !self.mods.crates[k].blocked.is_empty() {
            die(0, &self.mods.crates[k].blocked);
        }
        let root = self.mods.crates[k].root;
        if self.mods.crates[k].proc_macro && k != self.mods.main {
            for (index, e) in read_header(&self.mods.crates[k].path).into_iter().enumerate() {
                let proc = Some(Proc { index, kind: e.kind, helpers: e.helpers });
                self.macro_list.push(Rc::new(MacroDef { name: e.name.clone(), rules: Vec::new(), krate: k, local: false, proc, since: 0 }));
                self.mods.list[root].macros.insert(e.name.clone(), self.macro_list.len() - 1);
                self.mods.list[root].exports.insert(e.name);
            }
            return;
        }
        let saved = (self.mods.krate, self.cur);
        let macros = std::mem::take(&mut self.macros);
        let log = std::mem::take(&mut self.macro_log);
        let unresolved = std::mem::take(&mut self.unresolved);
        let (waiting, patient) = (self.waiting, self.patient);
        self.mods.krate = k;
        self.cur = root;
        let mut toks = self.load_crate(k, given);
        if self.mods.crates[k].proc_macro && !self.mods.crates[k].test {
            let end = toks.pop().unwrap();
            toks.extend(lex(&main_of(&self.exports), k, end.line));
        }
        self.mods.scan(&toks, 0, toks.len() - 1, root);
        self.sources.push((k, toks));
        self.macros = macros;
        self.macro_log = log;
        self.unresolved = unresolved;
        self.waiting = waiting;
        self.patient = patient;
        self.mods.krate = saved.0;
        self.cur = saved.1;
    }

    fn parse_crate(&mut self, k: usize, toks: Vec<Tok>) {
        self.mods.krate = k;
        self.cur = self.mods.crates[k].root;
        self.macros.clear();
        self.macro_log.clear();
        self.mods.unread = false;
        self.places.push(Place::next_to(&self.mods.crates[k].path));
        self.place = self.places.len() - 1;
        // One item at a time: every macro call in it moves all the tokens that come after.
        for piece in pieces(toks) {
            self.plain = false;
            self.toks = piece;
            self.pos = 0;
            self.run();
        }
    }

    // The attributes at `pos`, which moves past them.
    pub fn attrs(&mut self) -> Attrs {
        let mut out = Attrs::default();
        if self.is("#") {
            self.pos = out.read(&self.toks, self.pos, &self.mods.crates[self.mods.krate].cfgs);
        }
        out
    }

    // Skips one field, variant, parameter or argument that a cfg turned off, and its comma.
    // `types` says whether `<` opens a bracket here.
    fn skip_part(&mut self, types: bool) {
        let mut angles = 0;
        while self.kind() != T::Eof && !self.is(")") && !self.is("]") && !self.is("}") {
            if angles <= 0 && self.eat(",") {
                return;
            }
            let generic = types || angles > 0 || (self.pos > 0 && self.toks[self.pos - 1].text == "::");
            if self.is("(") || self.is("[") || self.is("{") {
                self.skip_group();
                continue;
            }
            if generic && (self.is("<") || self.is("<-")) {
                angles += 1;
            } else if generic && self.is(">") {
                angles -= 1;
            } else if generic && self.is(">>") {
                angles -= 2;
            }
            self.pos += 1;
        }
    }

    // Skips a statement that a cfg turned off.
    fn skip_stmt(&mut self) {
        let at = visibility(&self.toks, self.pos).1;
        if let Some(it) = item_at(&self.toks, at) {
            self.pos = it.end;
            return;
        }
        if let Some(end) = crate::macros::whole_operand(&self.toks, at) {
            self.pos = end;
            return;
        }
        // `mac! { .. }` ends where its braces do, and what comes next is a statement of its own.
        let mut bang = self.pos;
        while self.toks[bang].kind == T::Ident && self.toks[bang + 1].text == "::" || self.toks[bang].text == "::" {
            bang += 1;
        }
        if self.toks[bang].kind == T::Ident && self.toks[bang + 1].text == "!" && self.toks[bang + 2].text == "{" {
            let end = group_end(&self.toks, bang + 2);
            if ![".", "?"].contains(&self.toks[end].text.as_str()) {
                self.pos = end;
                return;
            }
        }
        let blocky = ["{", "if", "match", "loop", "while", "for", "unsafe"].contains(&self.toks[self.pos].text.as_str()) || self.kind() == T::Life;
        let mut blocks = 0; // how many are still to come: `if match x { .. } && y { .. }` has two
        while !self.is("}") {
            if self.eat(";") {
                return;
            }
            let word = self.toks[self.pos].text.as_str();
            if self.kind() == T::Ident && (["if", "match", "loop", "while", "for", "unsafe"].contains(&word) || word == "else" && !self.is_at(1, "if")) {
                blocks += 1;
            }
            if self.is("(") || self.is("[") || self.is("{") {
                let brace = self.is("{");
                self.skip_group();
                if brace {
                    blocks -= 1;
                }
                if brace && blocky && blocks <= 0 && !self.is("else") && !self.is(".") && !self.is("?") {
                    return;
                }
                continue;
            }
            self.pos += 1;
        }
    }

    // The same for what is only seen in some module: gives which, unless it is seen from further away. Std's
    // files are not that careful: there `pub(crate)` is for what the real one does not have, so that no program sees it.
    fn secret(&mut self) -> Option<usize> {
        let start = self.pos;
        let (vis, at) = visibility(&self.toks, start);
        self.pos = at;
        if vis > 1 {
            return None;
        }
        if vis == 1 {
            return self.mods.seen_in(&self.toks, start, at, self.cur);
        }
        let mut home = self.cur;
        while self.mods.list[home].is_block {
            home = self.mods.list[home].parent;
        }
        Some(home)
    }

    fn visibility(&mut self) -> bool {
        let (vis, at) = visibility(&self.toks, self.pos);
        self.pos = at;
        vis == 2
    }

    fn edition(&self, at: usize) -> usize {
        self.mods.edition_of(&self.toks[at])
    }

    // That of the block whose bracket was the last word; `unsafe` and a label are part of it.
    fn edition_of_block(&self) -> usize {
        let at = self.pos - 1;
        if !self.mods.mixed || at < 2 {
            return self.edition(at);
        }
        let labeled = self.toks[at - 1].text == ":" && self.toks[at - 2].kind == T::Life;
        self.edition_from(if labeled { at - 2 } else if self.toks[at - 1].text == "unsafe" { at - 1 } else { at }, at)
    }

    // That of the macro call whose bracket comes next.
    fn edition_of_call(&self) -> usize {
        let mut name = self.pos - 2;
        while self.mods.mixed && name > 1 && self.toks[name - 1].text == "::" {
            name -= if self.toks[name - 2].kind == T::Ident { 2 } else { 1 };
        }
        // The path, and what is in brackets.
        self.edition_with(name, self.pos, self.pos)
    }

    // Is this a macro crate, for others to use?
    pub fn serves(&self) -> bool {
        let mods = if self.mods.crates.is_empty() { &*self.names } else { &self.mods };
        mods.crates[mods.krate].proc_macro && !self.testing()
    }

    pub fn testing(&self) -> bool {
        let mods = if self.mods.crates.is_empty() { &*self.names } else { &self.mods }; // while parsing, and after
        mods.crates[mods.krate].test
    }

    pub fn run(&mut self) {
        while self.toks[self.pos].kind != T::Eof {
            self.item();
        }
    }

    fn canon(&self, segs: &Vec<String>) -> Vec<String> {
        if segs[0] == "Self" || self.dry || self.params.contains(&segs[0]) {
            return segs.clone();
        }
        let canon = self.mods.resolve(self.cur, segs);
        if self.mods.clashes.get() && canon[0].ends_with('?') {
            die(self.line(), &format!("`{}` is ambiguous: two glob imports bring something of that name", segs[0]));
        }
        self.with_given(canon)
    }

    fn canon_value(&self, segs: &Vec<String>) -> Vec<String> {
        if segs[0] == "Self" && segs.len() == 1 && !self.outer_self.is_empty() {
            return vec![self.outer_self.clone()];
        }
        if segs[0] == "Self" || self.dry {
            return segs.clone();
        }
        // `Packed(x)` is a variant that `use` brought in, even where a type parameter is called Packed as well.
        if self.params.contains(&segs[0]) && (segs.len() > 1 || self.params.contains(&format!("const {}", segs[0]))) {
            return segs.clone();
        }
        self.with_given(self.mods.resolve_value(self.cur, segs))
    }

    // In a program whose allocator wants to be asked, Vec and Box are those of src/std/heap.rs.
    fn with_given(&self, segs: Vec<String>) -> Vec<String> {
        if self.given.is_empty() {
            return segs;
        }
        if self.mods.krate + 1 == self.mods.crates.len() {
            return if segs.len() == 1 && segs[0] == "GIVEN" { vec![self.given.clone()] } else { segs };
        }
        let at = (segs.len() > 1 && ["vec", "boxed", "alloc"].contains(&segs[0].as_str())) as usize;
        let new = match segs[at].as_str() {
            "Vec" => "std::VecIn",
            "Box" => "std::BoxIn",
            "IntoIter" if segs[0] == "vec" => "std::VecInIter",
            "Global" => "std::Given",
            "GlobalAlloc" => "std::heap::GlobalAlloc",
            "alloc" | "dealloc" | "alloc_zeroed" | "realloc" if at == 1 && segs.len() == 2 => return vec![format!("std::heap::{}", segs[1])],
            _ => return segs,
        };
        let mut out = vec![new.to_string()];
        out.extend(segs.into_iter().skip(at + 1));
        out
    }

    fn in_dependency(&self) -> bool {
        self.mods.krate != self.mods.main
    }

    fn define(&mut self, name: &str) -> String {
        self.define_as(name, false)
    }

    // Functions, constants and statics: a type of the same name is something else.
    fn define_value(&mut self, name: &str) -> String {
        self.define_as(name, true)
    }

    fn define_as(&mut self, name: &str, value: bool) -> String {
        if name == "_" {
            // `const _: () = ...;`, as many as you like.
            self.next_id += 1;
            return format!("_n{}", self.next_id); // Ruby has `_1` to `_9` for itself
        }
        let canon = self.mods.define(self.cur, name, value);
        if self.in_dependency() {
            self.prog.foreign.insert(canon.clone());
        }
        canon
    }

    fn path_of(&self, segs: Vec<String>, name: String) -> Path {
        let mut canon = self.canon_value(&segs);
        if !self.defining.is_empty() && segs[0] == "Self" && segs.len() > 1 {
            canon[0] = self.defining.clone();
        }
        let mut segs = segs;
        if segs.len() == 1 {
            // `let f = || 1; { fn f() {} f() }`: the block's own comes before variables from outside of it.
            let bind = if self.mods.list[self.cur].is_block { self.binds.iter().rfind(|b| b.0 == name) } else { None };
            let hides = bind.is_some_and(|b| self.mods.block_of(self.cur, &name).is_some_and(|since| b.1 < since));
            segs[0] = if hides { format!("::{}", name) } else { name };
        }
        Path { segs, canon, gens: Vec::new(), owner_gens: Vec::new(), owner: None }
    }

    // A local's name, tagged with the macro expansion that wrote it.
    fn hygienic(&self, at: usize) -> String {
        let t = &self.toks[at];
        if t.mark > 0 && t.text != "self" && t.text != "_" { self.marked(&t.text, t.mark) } else { t.text.clone() }
    }

    // `x#3#7`: what expansion 7 calls x or, if it has none, expansion 3, or else whoever wrote that macro.
    fn marked(&self, name: &str, mark: usize) -> String {
        match self.mark_parents.get(&mark) {
            Some(outer) => format!("{}#{}", self.marked(name, *outer), mark),
            None => format!("{}#{}", name, mark),
        }
    }

    pub fn line(&self) -> usize {
        self.toks[self.pos].line
    }

    pub fn is(&self, s: &str) -> bool {
        let t = &self.toks[self.pos];
        t.text == s && (t.kind == T::Punct || t.kind == T::Ident)
    }

    // What `is` compares with, for whoever asks several times.
    fn here(&self) -> &str {
        let t = &self.toks[self.pos];
        if t.kind == T::Punct || t.kind == T::Ident { &t.text } else { "" }
    }

    fn kind_at(&self, n: usize) -> T {
        if self.pos + n < self.toks.len() { self.toks[self.pos + n].kind } else { T::Eof }
    }

    fn is_at(&self, n: usize, s: &str) -> bool {
        self.pos + n < self.toks.len() && self.toks[self.pos + n].text == s && self.toks[self.pos + n].kind != T::Str
    }

    pub fn eat(&mut self, s: &str) -> bool {
        let t = &self.toks[self.pos]; // (as in `is`, which is a call less: this is asked a million times)
        if t.text != s || t.kind != T::Punct && t.kind != T::Ident {
            return false;
        }
        self.pos += 1;
        true
    }

    pub fn expect(&mut self, s: &str) {
        if !self.eat(s) {
            let msg = format!("expected `{}`, found `{}`", s, self.toks[self.pos].text);
            die(self.line(), &msg);
        }
    }

    fn kind(&self) -> T {
        self.toks[self.pos].kind
    }

    pub fn ident(&mut self) -> String {
        if self.kind() != T::Ident {
            let msg = format!("expected identifier, found `{}`", self.toks[self.pos].text);
            die(self.line(), &msg);
        }
        self.advance()
    }

    // `_1` is what the second field of a tuple is called here: a field that somebody named like that is `r#_1`.
    fn field_name(&mut self) -> String {
        named_field(self.ident())
    }

    fn advance(&mut self) -> String {
        self.pos += 1;
        self.toks[self.pos - 1].text.clone()
    }

    fn mk(&mut self, line: usize, kind: ExprKind) -> Expr {
        if let ExprKind::Method(_, name, _, _) = &kind {
            if name == "borrow" || name == "borrow_mut" {
                self.borrows += 1;
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        Expr { id, line, kind }
    }

    // Which one of `written` this will be.
    fn closure_starts(&mut self) -> usize {
        let left = self.toks.len() - self.pos;
        let calls = self.within.iter().filter(|w| w.0 < left).map(|w| w.1).collect();
        self.written.push(Written { calls, ..Written::default() });
        self.written.len() - 1
    }

    fn closure_ends(&mut self, at: usize, id: usize) {
        let inside = self.written.len() - at - 1;
        let it = &mut self.written[at];
        (it.id, it.inside) = (id, inside);
    }

    // A macro is called here, and `after` tokens come behind what it turns into.
    pub fn note_call(&mut self, after: usize) {
        let left = self.toks.len() - self.pos;
        self.within.retain(|w| w.0 < left);
        self.calls += 1;
        self.within.push((after, self.calls));
    }

    fn note_edition(&mut self, id: usize, edition: usize) {
        if edition != 2021 {
            self.prog.editions.insert(id, edition);
        }
    }

    fn pat_with(&mut self, line: usize, kind: PatKind, gens: Vec<Ty>) -> Pat {
        let p = self.mkpat(line, kind);
        if !gens.is_empty() {
            self.prog.pat_gens.insert(p.id, gens);
        }
        p
    }

    fn mkpat(&mut self, line: usize, kind: PatKind) -> Pat {
        if let PatKind::Bind(name, _, _, _) = &kind {
            self.binds.push((name.clone(), self.next_id));
        }
        self.next_id += 1;
        Pat { id: self.next_id - 1, line, kind }
    }

    // ---- items ----

    fn at_item(&self) -> bool {
        if self.kind() != T::Ident {
            return self.is("#") || (self.is("::") && self.mods.thread_local_at(&self.toks, self.pos, self.cur).is_some());
        }
        let t = self.toks[self.pos].text.as_str();
        match t {
            "fn" | "struct" | "enum" | "impl" | "trait" | "use" | "mod" | "pub" | "static" | "type" => true,
            "const" => !self.is_at(1, "{"),
            "union" => self.toks[self.pos + 1].kind == T::Ident && !self.is_at(1, "as"), // `union as u8`
            "macro_rules" | "thread_local" => self.is_at(1, "!"),
            "unsafe" | "async" | "extern" => {
                let next = self.toks[self.pos + 1].text.as_str();
                ["fn", "impl", "trait", "unsafe", "extern", "crate"].contains(&next) || (self.is("extern") && next == "{") || self.toks[self.pos + 1].kind == T::Str
            }
            _ => self.is_at(1, "::") && self.mods.thread_local_at(&self.toks, self.pos, self.cur).is_some(),
        }
    }

    fn item(&mut self) {
        if self.is("}") {
            if let Some((cur, mark, place)) = self.open_mods.pop() {
                self.pos += 1;
                self.place = place;
                self.forget_macros(mark);
                self.cur = cur;
                return;
            }
        }
        if self.is("::") || self.is_at(1, "::") {
            self.pos = self.mods.thread_local_at(&self.toks, self.pos, self.cur).unwrap_or(self.pos);
        }
        let outer = self.params.len();
        self.item_here();
        self.params.truncate(outer);
    }

    // The function that starts here is a test: does anybody want to run it?
    fn wanted_test(&self) -> bool {
        let krate = &self.mods.crates[self.mods.krate];
        if !krate.test || krate.only.is_empty() {
            return krate.test;
        }
        let mut at = self.pos;
        while at + 1 < self.toks.len() && self.toks[at].text != "fn" {
            at += 1;
        }
        krate.only.contains(&self.test_path(&self.toks[at + 1].text))
    }

    fn test_path(&self, name: &str) -> String {
        let module = self.mods.said_path(self.cur);
        if module.is_empty() { name.to_string() } else { format!("{}::{}", module, name) }
    }

    fn item_here(&mut self) {
        let outer = std::mem::replace(&mut self.outer_self, self.impl_self.clone());
        self.item_as_such();
        self.outer_self = outer;
    }

    fn item_as_such(&mut self) {
        let attrs = self.attrs();
        if attrs.off || (attrs.has("test") && !self.wanted_test()) || off_inside(&self.toks, self.pos, &self.mods.crates[self.mods.krate].cfgs) {
            self.skip_stmt();
            return;
        }
        if attrs.has("global_allocator") {
            self.prog.allocator = Some(self.line()); // see `Gen::check_allocator`
        }
        let mut early = false;
        if let Some(section) = attrs.text("link_section") {
            // What the linker has the system call before `main`.
            let named = |list: &[&str]| list.iter().any(|w| section.contains(w));
            early = named(&["init_array", "mod_init_func", ".CRT$XC"]);
            if named(&["fini_array", "mod_term_func", ".CRT$X"]) && !early || early && !(self.is("static") || self.is_at(1, "static")) {
                die(self.line(), "a function that runs after `main` would have to be started by the linker, and there is none");
            }
        }
        let rb = attrs.text("rb").unwrap_or_default();
        let mut derives: Vec<String> = Vec::new();
        let mut cloned_at = (0, 0);
        let mut ordered = false;
        let mut by_ord = false;
        for a in attrs.list.iter().filter(|a| a.name == "derive") {
            ordered = ordered || a.args.iter().any(|t| t.text == "Ord");
            by_ord = by_ord || ordered && a.args.iter().any(|t| t.text == "PartialOrd");
            for (i, t) in a.args.iter().enumerate() {
                if t.kind == T::Ident && a.args[i + 1].text != "::" {
                    if !DERIVES.contains(&t.text.as_str()) {
                        if self.in_dependency() {
                            continue; // whoever needs the impl will not find it
                        }
                        die(t.line, &format!("cannot find derive macro `{}` in this scope; if it is a procedural macro, Flame Fusion cannot run those yet", t.text));
                    }
                    if t.text == "Clone" {
                        cloned_at = (t.line, t.col);
                    }
                    derives.push(t.text.clone());
                }
            }
        }
        let mut repr: Vec<String> = Vec::new();
        for a in attrs.list.iter().filter(|a| a.name == "repr") {
            for (i, t) in a.args.iter().enumerate() {
                if t.kind == T::Ident {
                    let arg = if a.args[i + 1].text == "(" { format!("({})", a.args[i + 2].text) } else { String::new() };
                    repr.push(format!("{}{}", t.text, arg));
                }
            }
        }
        self.visibility();
        let line = self.line();
        if self.is("macro_rules") && self.is_at(1, "!") {
            self.macro_def();
            return;
        }
        let is_async = if self.is_at(1, "crate") { false } else { self.qualifiers() };
        if self.is("{") {
            // extern "C" { fn abs(x: i32) -> i32; }
            self.pos += 1;
            while !self.eat("}") {
                let attrs = self.attrs();
                self.visibility();
                if attrs.off {
                    self.skip_stmt();
                    continue;
                }
                let _ = self.eat("safe") || self.eat("unsafe");
                if self.is("static") {
                    let mut c = self.const_def();
                    let link = attrs.text("link_name").unwrap_or(c.name.clone());
                    c.name = self.define_value(&c.name);
                    c.value = Some(self.mk(c.line, ExprKind::Macro(format!("{}{}", FOREIGN, link), Vec::new())));
                    self.prog.consts.push(c);
                    continue;
                }
                let c_name = attrs.text("link_name");
                let mut f = self.fn_def(false);
                f.tracked = attrs.has("track_caller") && !f.is_async; // of an async fn it is the future that panics
                f.rest = None; // whoever calls it hands on what there is: see `Gen::with_more`
                let link = c_name.unwrap_or(f.name.clone());
                self.prog.externs.push((self.prog.fns.len(), link));
                f.name = self.define_value(&f.name);
                self.prog.fns.push(Rc::new(f));
            }
            return;
        }
        if self.is("fn") {
            let named = (self.toks[self.pos + 1].line, self.toks[self.pos + 1].col);
            let mut f = self.fn_def(is_async);
            f.rb = rb;
            f.tracked = attrs.has("track_caller") && !f.is_async; // of an async fn it is the future that panics
            f.at = attrs.text("at").or(attrs.word("at")).unwrap_or_default();
            let plain = f.name.clone();
            f.name = self.define_value(&f.name);
            if let Some(link) = exported(&attrs, &plain) {
                let segs = vec![f.name.clone()];
                self.prog.exports.insert(link, Path { segs: segs.clone(), canon: segs, gens: Vec::new(), owner_gens: Vec::new(), owner: None });
            }
            if attrs.has("test") {
                self.prog.tests.push(TestDef {
                    path: self.test_path(&plain),
                    name: f.name.clone(),
                    ignore: if attrs.has("ignore") { Some(attrs.text("ignore").unwrap_or_default()) } else { None },
                    panics: if attrs.has("should_panic") { Some(attrs.text("should_panic").unwrap_or_default()) } else { None },
                    at: named,
                });
            }
            self.prog.fns.push(Rc::new(f));
        } else if self.is("struct") || (self.is("union") && self.kind() == T::Ident) {
            let is_union = self.is("union");
            self.pos += 1;
            let name = self.ident();
            let name = self.define(&name);
            let mut generics = self.generics();
            self.where_clause(&mut generics);
            let outer = std::mem::replace(&mut self.defining, name.clone());
            let (shape, fields) = self.shape_fields();
            self.defining = outer;
            self.where_clause(&mut generics);
            self.eat(";");
            let fields = name_self(fields, &name, &generics);
            self.note_consts(&name, &generics);
            by_cmp(by_ord, &generics, &mut derives);
            self.prog.structs.push(StructDef { name, generics, shape, fields, derives, cloned_at, repr, is_union });
        } else if self.eat("enum") {
            let name = self.ident();
            let name = self.define(&name);
            let mut generics = self.generics();
            self.where_clause(&mut generics);
            self.expect("{");
            let mut variants = Vec::new();
            while !self.eat("}") {
                let attrs = self.attrs();
                if attrs.off {
                    self.skip_part(true);
                    continue;
                }
                let is_default = attrs.has("default");
                self.visibility();
                let vname = self.ident();
                let (shape, fields) = self.shape_fields();
                let fields = name_self(fields, &name, &generics);
                let discr = if self.eat("=") { Some(self.expr()) } else { None };
                variants.push(Variant { name: vname, shape, fields, discr, is_default });
                self.eat(",");
            }
            self.note_consts(&name, &generics);
            by_cmp(by_ord, &generics, &mut derives);
            self.prog.enums.push(EnumDef { name, generics, variants, derives, cloned_at, repr, open: attrs.has("non_exhaustive") });
        } else if self.eat("impl") {
            self.impl_def(line);
        } else if self.eat("trait") {
            let name = self.ident();
            let name = self.define(&name);
            let mut generics = self.generics();
            let (declared, start) = (std::mem::take(&mut self.lives.declared), self.pos);
            let (supers, said) = if self.eat(":") { self.bounds_about() } else { Default::default() };
            self.where_clause(&mut generics);
            if self.lives.fine {
                self.note_lasting(&name, &declared, start);
            }
            let of = self.mods.homes.paths.get(&name).cloned().unwrap_or_default();
            let body = self.impl_body(&of, true);
            self.prog.traits.push(TraitDef { name, generics, supers, about: said, assoc: body.decls, fns: body.fns, consts: body.consts });
        } else if self.is("const") || self.is("static") {
            let mut c = self.const_def();
            if c.name == "_" && self.in_dependency() {
                return; // an assertion that only ever mattered to rustc
            }
            c.name = self.define_value(&c.name);
            if attrs.has("global_allocator") {
                self.prog.global = c.name.clone();
            }
            if early {
                if !self.prog.early.is_empty() || !attrs.has("used") || !matches!(&c.ty, Ty::Con(n, f) if n == "fnptr" && matches!(&f[0], Ty::Fn(a, _) if a.is_empty())) {
                    die(line, "of several functions that run before `main`, or something else in their place, the linker decides what runs when");
                }
                self.prog.early.push(c.name.clone());
            }
            self.prog.consts.push(c);
        } else if self.eat("type") {
            let name = self.ident();
            let name = self.define(&name);
            let generics = self.generics();
            self.where_clause(&mut generics.clone()); // rustc does not look at what an alias asks for either
            self.expect("=");
            let lives = std::mem::take(&mut self.lives.declared);
            self.lives.kept = self.lives.fine;
            let ty = self.ty();
            self.lives.kept = false;
            self.where_clause(&mut generics.clone());
            self.expect(";");
            self.prog.aliases.push(AliasDef { name, generics, lives, ty });
        } else if self.is("use") || (self.is("extern") && self.is_at(1, "crate")) {
            let named = self.toks[self.pos + 2].text.clone();
            if attrs.has("macro_use") {
                self.use_macros(&named);
            }
            while !self.eat(";") {
                self.pos += 1;
            }
        } else if self.eat("mod") {
            let named = self.toks[self.pos].clone();
            self.ident();
            let place = place_of(&self.toks[self.pos]).unwrap_or(self.place);
            let place = std::mem::replace(&mut self.place, place);
            self.expect("{");
            let saved = self.cur;
            self.cur = self.mods.child(saved, &named);
            let mark = self.macro_log.len();
            if self.kind() == T::Eof {
                // Its items follow, in pieces of their own.
                self.open_mods.push((saved, if attrs.has("macro_use") { usize::MAX } else { mark }, place));
                return;
            }
            while !self.eat("}") {
                self.item();
            }
            if !attrs.has("macro_use") {
                self.forget_macros(mark);
            }
            self.cur = saved;
            self.place = place;
        } else if let Some((id, at)) = self.macro_at(self.pos) {
            self.pos = at + 1;
            self.expand(id, false);
        } else if self.kind() == T::Ident && self.is_at(1, "!") {
            let name = self.ident();
            self.pos += 1;
            if name == "thread_local" {
                self.pos += 1;
                while !self.is(")") && !self.is("}") {
                    let off = self.attrs().off;
                    self.visibility();
                    let mut c = self.const_def();
                    if off {
                        continue;
                    }
                    c.name = self.define_value(&c.name);
                    c.ty = con1("LocalKey", c.ty);
                    self.prog.consts.push(c);
                }
                self.pos += 1;
            } else if name == "global_asm" && does_nothing(&self.toks, self.pos) {
                self.pos = group_end(&self.toks, self.pos);
            } else if ["asm", "global_asm", "naked_asm"].contains(&name.as_str()) {
                die(line, "there is no assembler in Ruby");
            } else {
                die(line, &format!("macro `{}!` is not supported", name));
            }
            self.eat(";");
        } else if self.eat(";") {
            return;
        } else {
            let msg = format!("unsupported item starting with `{}`", self.toks[self.pos].text);
            die(line, &msg);
        }
    }

    // `unsafe`, `extern "C"`, `const fn`, `async`: only the last one means anything here.
    fn qualifiers(&mut self) -> bool {
        let mut is_async = false;
        self.is_const = false;
        loop {
            self.is_const = self.is_const || self.is("const") && !self.is_at(1, "{");
            if self.is("async") {
                is_async = true;
            } else if self.is("extern") {
                if self.toks[self.pos + 1].kind == T::Str {
                    self.pos += 1;
                }
            } else if !(self.is("unsafe") || (self.is("const") && ["fn", "unsafe", "async", "extern"].contains(&self.toks[self.pos + 1].text.as_str()))) {
                return is_async;
            }
            self.pos += 1;
        }
    }

    fn skip_group(&mut self) {
        let mut depth = 0;
        loop {
            if self.is("(") || self.is("[") || self.is("{") {
                depth += 1;
            } else if self.is(")") || self.is("]") || self.is("}") {
                depth -= 1;
            }
            self.pos += 1;
            if depth == 0 {
                break;
            }
        }
    }

    fn const_def(&mut self) -> ConstDef {
        let line = self.line();
        let is_static = self.is("static");
        self.pos += 1;
        let is_mut = self.eat("mut");
        let name = self.ident();
        self.expect(":");
        let ty = self.ty();
        let closures = self.written.len();
        let mut value = if self.eat("=") { Some(self.expr()) } else { None };
        if self.mods.list[self.cur].for_miri && value.as_ref().is_some_and(|v| matches!(v.kind, ExprKind::Bool(_))) {
            // `const IS_ALWAYS_LOCK_FREE: bool = false`: what a crate says of itself, and without Miri it would say something else.
            value = Some(self.mk(line, ExprKind::Macro("?cfg(miri)".to_string(), Vec::new())));
        }
        self.written.truncate(closures); // they are the constant's and not the function's
        if !self.is("}") && !self.is(")") {
            self.expect(";");
        }
        ConstDef { name, is_static, is_mut, line, ty, value }
    }

    fn shape_fields(&mut self) -> (Shape, Vec<FieldDef>) {
        let mut fields = Vec::new();
        if self.eat("(") {
            while !self.eat(")") {
                if self.attrs().off {
                    self.skip_part(true);
                    continue;
                }
                let seen_in = self.secret();
                let ty = self.ty();
                fields.push(FieldDef { name: format!("_{}", fields.len()), ty, seen_in });
                self.eat(",");
            }
            return (Shape::Tuple, fields);
        }
        if self.eat("{") {
            while !self.eat("}") {
                if self.attrs().off {
                    self.skip_part(true);
                    continue;
                }
                let seen_in = self.secret();
                let name = self.field_name();
                self.expect(":");
                let ty = self.ty();
                fields.push(FieldDef { name, ty, seen_in });
                self.eat(",");
            }
            return (Shape::Named, fields);
        }
        (Shape::Unit, fields)
    }

    // What `type_name` has to write in a way of its own.
    fn note_consts(&mut self, name: &str, generics: &[Generic]) {
        let kinds: Vec<String> = generics.iter().map(|g| g.const_ty.as_ref().map(crate::infer::con_name).unwrap_or_default()).collect();
        if kinds.iter().any(|k| k == "bool" || k == "char") {
            self.mods.homes.spelled.insert(name.to_string(), kinds);
        }
    }

    fn generics(&mut self) -> Vec<Generic> {
        let mut out = Vec::new();
        self.lives.declared.clear();
        if self.eat("<") {
            while !self.is(">") {
                self.attrs();
                if self.kind() == T::Life {
                    self.lives.declared.push(self.life(0));
                    self.pos += 1;
                    if self.eat(":") {
                        while self.kind() == T::Life || self.is("+") {
                            self.pos += 1;
                        }
                    }
                } else if self.eat("const") {
                    let name = self.ident();
                    self.params.push(name.clone());
                    self.params.push(format!("const {}", name));
                    self.expect(":");
                    let const_ty = Some(self.ty());
                    let default = if self.eat("=") { Some(self.const_arg(false)) } else { None };
                    out.push(Generic { name, bounds: Vec::new(), const_ty, default, maybe_unsized: false, called: String::new() });
                } else {
                    let name = self.ident();
                    self.params.push(name.clone());
                    self.saw_unsized = false;
                    self.saw_fn.clear();
                    let bounds = if self.eat(":") { self.bounds_of(&con(&name)) } else { Vec::new() };
                    let maybe_unsized = self.saw_unsized;
                    let default = if self.eat("=") { Some(self.ty()) } else { None };
                    out.push(Generic { name, bounds, const_ty: None, default, maybe_unsized, called: self.saw_fn.clone() });
                }
                self.eat(",");
            }
            self.expect(">");
        }
        out
    }

    fn where_clause(&mut self, generics: &mut Vec<Generic>) {
        if !self.eat("where") {
            return;
        }
        while !self.is("{") && !self.is(";") && !self.is("=") {
            if self.kind() == T::Life {
                self.pos += 1;
                self.expect(":");
                self.bounds();
                self.eat(",");
                continue;
            }
            self.for_lifetimes();
            let t = self.ty();
            self.expect(":");
            self.saw_unsized = false;
            self.saw_fn.clear();
            let before = std::mem::take(&mut self.about);
            let bounds = self.bounds();
            let more = std::mem::replace(&mut self.about, before);
            self.self_sized = self.self_sized || t == con("Self") && bounds.contains(&con("Sized"));
            // `T::Item: Into<i64>` is filed under T, as the made-up bound `where<T::Item, Into<i64>>`;
            // one about no parameter at all, `Standard: Distribution<T>`, under the last of them.
            let mut base = &t;
            while let Ty::Proj(b, _, _) | Ty::Ref(b) | Ty::RefMut(b) = base {
                base = b;
            }
            let at = match base {
                Ty::Con(name, _) => generics.iter().position(|g| g.name == *name),
                _ => None,
            };
            let last = generics.len();
            let nearest = at.unwrap_or(last.max(1) - 1);
            if nearest < last {
                let g = &mut generics[nearest];
                g.maybe_unsized = g.maybe_unsized || at.is_some() && self.saw_unsized;
                if at.is_some() && !self.saw_fn.is_empty() {
                    g.called = self.saw_fn.clone();
                }
                if at.is_some() && *base == t {
                    g.bounds.extend(bounds.clone());
                } else {
                    g.bounds.extend(bounds.iter().map(|b| Ty::Con("where".to_string(), vec![t.clone(), b.clone()])));
                }
                g.bounds.extend(more.into_iter().map(|(of, b)| Ty::Con("where".to_string(), vec![about(&of, &t), b])));
            } else {
                // `impl<T> Map<T> { fn new() where T: Key }`: for `add_sig` to file under what the impl has.
                self.wheres.extend(bounds.into_iter().map(|b| Ty::Con("where".to_string(), vec![t.clone(), b])));
                self.wheres.extend(more.into_iter().map(|(of, b)| Ty::Con("where".to_string(), vec![about(&of, &t), b])));
            }
            self.eat(",");
        }
    }

    fn bounds(&mut self) -> Vec<Ty> {
        let object = std::mem::take(&mut self.lives.object);
        let mut out = Vec::new();
        loop {
            if self.kind() == T::Life {
                if object {
                    self.lives.lasts = self.life(0);
                }
                self.pos += 1;
            } else if self.eat("?") {
                self.saw_unsized = true;
                self.ty_or_trait();
            } else if self.kind() == T::Ident && (!self.dry || self.is("for") || self.is("use") || self.may_begin("path")) || self.is("(") || self.is("::") || self.is("<") {
                let paren = self.eat("(");
                self.for_lifetimes();
                self.lives.object = object;
                match self.ty_or_trait() {
                    Ty::Con(n, mut args) if n == "once" => {
                        out.push(args.remove(0));
                        out.push(con("FnOnce"));
                    }
                    t => out.push(t),
                }
                if paren {
                    self.expect(")");
                }
            }
            if self.is("+=") {
                self.split(self.pos, 1); // `T: Clone += u8`
            }
            if !self.eat("+") {
                break;
            }
        }
        out
    }

    // The bounds of the parameter `t`, with those on its associated types as if they stood in a `where`.
    fn bounds_of(&mut self, t: &Ty) -> Vec<Ty> {
        let before = std::mem::take(&mut self.about);
        let mut out = self.bounds();
        let more = std::mem::replace(&mut self.about, before);
        out.extend(more.into_iter().map(|(of, b)| Ty::Con("where".to_string(), vec![about(&of, t), b])));
        out
    }

    // `Iterator<Item: Show>`, and what that says about the Item as `about<Item, Show>`: `Cx::promises` finds it.
    fn bounds_about(&mut self) -> (Vec<Ty>, Vec<Ty>) {
        let before = std::mem::take(&mut self.about);
        let bounds = self.bounds();
        let said = std::mem::replace(&mut self.about, before);
        (bounds, said.into_iter().map(|(of, b)| Ty::Con("about".to_string(), vec![con(&path_about(&of)), b])).collect())
    }

    fn life(&self, ahead: usize) -> String {
        format!("'{}", self.toks[self.pos + ahead].text)
    }

    fn for_lifetimes(&mut self) {
        if self.is("for") && self.is_at(1, "<") {
            self.lives.bound.clear();
            while !self.eat(">") {
                if self.kind() == T::Life {
                    self.lives.bound.push(self.life(0));
                }
                self.pos += 1;
            }
        }
    }

    // `((_))`: how many parentheses are around a length that is left open?
    fn around_blank(&self) -> usize {
        let n = self.toks[self.pos..].iter().take_while(|t| t.text == "(").count();
        if self.toks[self.pos + n].text == "_" { n } else { 0 }
    }

    // A const generic argument or an array length.
    fn const_arg(&mut self, length: bool) -> Ty {
        let line = self.line();
        let around = self.around_blank();
        if around > 0 {
            self.pos += around + 1;
            (0..around).for_each(|_| self.expect(")"));
            return con("_");
        }
        if self.kind() == T::Ident && !self.is("true") && !self.is("false") && !self.is_at(1, "::") {
            let next = &self.toks[self.pos + 1].text;
            if next == "]" || next == "," || next == ">" || next == "}" || next == ";" {
                let name = self.ident();
                let canon = self.canon(&vec![name]);
                return con(&canon[canon.len() - 1]);
            }
        }
        // The `>>` in `A<B<false>>` shifts nothing.
        let alone = self.pos + 1 < self.toks.len() && self.toks[self.pos + 1].text.starts_with('>') && self.kind() != T::Punct;
        let minus = self.is("-") && self.pos + 2 < self.toks.len() && self.toks[self.pos + 2].text.starts_with('>');
        let whole = self.is("(") && is_hidden(&self.toks[self.pos]) && self.toks[group_end(&self.toks, self.pos)].text.starts_with('>');
        let mut e = if length { self.expr() } else if self.is("{") || whole || alone { self.primary() } else if minus { self.unary() } else { self.binary(5) };
        // `{N}` is N.
        while let ExprKind::Block(Block { stmts, tail: Some(x) }) = &e.kind {
            if !stmts.is_empty() {
                break;
            }
            e = (**x).clone();
        }
        if let ExprKind::Path(p) = &e.kind {
            if p.segs.len() == 1 && p.owner.is_none() && p.gens.is_empty() && self.params.contains(&p.segs[0]) {
                return con(&p.segs[0]);
            }
        }
        if let (ExprKind::Int(n, _), true) = (&e.kind, self.mods.krate == 0 && self.mods.crates.len() == 1) {
            return con(&format!("#{}", n)); // std.rsi: nobody asks it what its constants are
        }
        self.prog.lengths.push(e);
        let _ = line;
        con(&format!("#?{}", self.prog.lengths.len() - 1))
    }

    fn fn_def(&mut self, is_async: bool) -> FnDef {
        let outer = self.params.len();
        let f = self.fn_here(is_async);
        self.params.truncate(outer);
        f
    }

    // Whether there is a `:` before the parameter ends.
    fn has_colon(&self) -> bool {
        let mut i = self.pos;
        loop {
            let t = &self.toks[i];
            if t.text == ":" {
                return true;
            }
            // The colon in `impl Iterator<Item: Copy>` is about a type.
            if t.kind == T::Eof || t.text == "," || t.text.starts_with(')') || t.text == "<" && self.toks[i - 1].text != "::" {
                return false;
            }
            i = if ["(", "[", "{"].iter().any(|b| t.text.starts_with(b)) { group_end(&self.toks, i) } else { i + 1 };
        }
    }

    fn fn_here(&mut self, is_async: bool) -> FnDef {
        let line = self.line();
        let (first_id, borrows) = (self.next_id, self.borrows);
        let is_const = self.is_const;
        let mut start = self.pos;
        while start > 0 && ["pub", "const", "async", "unsafe", "safe", "extern"].contains(&self.toks[start - 1].text.as_str()) {
            start -= 1;
        }
        let col = self.toks[start].col;
        let mut before = self.toks[..self.pos].iter().rev();
        let abi = before.next().map_or("", |t| if t.text == "extern" { "C" } else if t.kind == T::Str && before.next().is_some_and(|t| t.text == "extern") { t.text.trim_matches('"') } else { "" });
        let keeps_panics = !["", "Rust"].contains(&abi) && !abi.ends_with("-unwind");
        self.expect("fn");
        let name = self.ident();
        let mut generics = self.generics();
        let declared = std::mem::take(&mut self.lives.declared);
        let params_at = self.pos;
        self.expect("(");
        let mut self_kind = SelfKind::Static;
        let mut self_is_mut = false;
        let mut pins = 0;
        let mut params = Vec::new();
        let mut rest = None;
        let mut self_ty: Option<Ty> = None;
        let outer = std::mem::replace(&mut self.impl_args, Some(Vec::new()));
        while !self.eat(")") {
            if self.attrs().off {
                self.skip_part(true);
                continue;
            }
            if self.eat("...") {
                self.eat(","); // a C function: see `Gen::with_more`
                continue;
            }
            let start = self.pos;
            let by_ref = self.eat("&");
            if by_ref && self.kind() == T::Life {
                self.pos += 1;
            }
            let is_mut = self.eat("mut");
            if self.eat("self") {
                self_kind = if by_ref && is_mut {
                    SelfKind::Mut
                } else if by_ref {
                    SelfKind::Shared
                } else {
                    SelfKind::Value
                };
                self_is_mut = is_mut && !by_ref;
                if self.eat(":") {
                    // self: Box<Self>, Rc<Self>, Pin<&mut Self>...
                    let t = self.ty();
                    (self_kind, self_ty, pins) = taken_as(t);
                }
            } else {
                self.pos = start;
                // In 2015, `fn seek(&mut self, u64)` in a trait went without a name. Whether that is allowed goes by whose words
                // these are, those of a macro too, but who may not leave it out has not.
                let named = self.is_at(1, ":") || self.has_colon();
                let pat = if named { self.pat() } else { self.mkpat(line, PatKind::Wild) };
                if named {
                    self.expect(":");
                }
                if self.eat("...") {
                    rest = Some(pat); // a VaList
                    self.eat(",");
                    continue;
                }
                let ty = Some(self.ty());
                params.push(ParamDef { pat, ty });
            }
            self.eat(",");
        }
        let ret_at = self.pos;
        let anon = std::mem::replace(&mut self.impl_args, outer);
        generics.extend(anon.unwrap());
        let ret = if self.eat("->") {
            let saved = self.impl_args.take();
            let outer = std::mem::replace(&mut self.impl_rets, Some(Vec::new()));
            let start = std::mem::replace(&mut self.ret_at, self.pos);
            let t = self.ty();
            self.ret_at = start;
            let rets = std::mem::replace(&mut self.impl_rets, outer);
            self.impl_args = saved;
            generics.extend(rets.unwrap_or(Vec::new()));
            t
        } else {
            unit()
        };
        self.self_sized = false;
        self.wheres.clear();
        let where_at = self.pos;
        self.where_clause(&mut generics);
        let early = if self.lives.fine { declared.iter().filter(|l| self.is_early(l, start, params_at, ret_at, where_at)).count() } else { 0 };
        let wheres = std::mem::take(&mut self.wheres);
        let needs_sized = self.self_sized;
        let before = self.closures;
        let binds = std::mem::take(&mut self.binds);
        // What it declares inside is called after it.
        let owner = if self.of_impl.is_empty() { self.mods.path_of(self.cur) } else { std::mem::take(&mut self.of_impl) };
        let here = std::mem::replace(&mut self.mods.here, format!("{}::{}", owner, name));
        let inside = self.mods.list.len();
        let (within, written) = (std::mem::take(&mut self.within), std::mem::take(&mut self.written));
        if is_async {
            let at = self.toks[self.pos].clone();
            self.prog.async_bodies.insert((line, col), (at.line, at.col));
        }
        let body = if self.eat(";") { None } else { Some(self.block()) };
        let scope = Within { home: self.cur, from: inside, to: self.mods.list.len() };
        let path = std::mem::replace(&mut self.mods.here, here);
        self.binds = binds;
        self.within = within;
        let closures = std::mem::replace(&mut self.written, written);
        let has_closure = self.closures > before;
        FnDef { name, generics, wheres, self_kind, self_is_mut, params, rest, ret, body, rb: String::new(), has_closure, closures, is_async, is_const, needs_sized, self_ty, pins, line, foreign: self.in_dependency(), tracked: false, keeps_panics, seen_in: None, col, path, at: String::new(), scope, early, home: String::new(), quiet: if self.borrows == borrows { (first_id, self.next_id) } else { (0, 0) } }
    }

    // How long an object of this trait lasts at least, from the bounds that have been read since `start`.
    fn note_lasting(&mut self, name: &str, declared: &[String], start: usize) {
        let mut out = Lasting::default();
        let mut depth = 0;
        let mut about_self = true;
        for k in start..self.pos {
            let word = self.toks[k].text.as_str();
            match self.toks[k].kind {
                T::Punct => match word {
                    "<" => depth += 1,
                    ">" => depth -= 1,
                    "," if depth == 0 => about_self = false,
                    ":" if depth == 0 => about_self = k == start || self.toks[k - 1].text == "Self",
                    _ => {}
                },
                T::Life if depth == 1 && ["<", ","].contains(&self.toks[k - 1].text.as_str()) => {
                    if let Some(given) = out.above.last_mut() {
                        given.push(self.toks[k].text.clone());
                    }
                }
                T::Ident if depth == 0 && about_self && [":", "+", "("].contains(&self.toks[k - 1].text.as_str()) => out.above.push(Vec::new()),
                T::Life if depth == 0 && about_self && [":", "+"].contains(&self.toks[k - 1].text.as_str()) => {
                    out.forever = out.forever || word == "static";
                    out.by.extend(declared.iter().position(|l| l[1..] == *word));
                }
                _ => {}
            }
        }
        for given in &mut out.above {
            // As numbers of its own.
            for l in given.iter_mut() {
                *l = declared.iter().position(|d| d[1..] == **l).map_or(l.clone(), |i| i.to_string());
            }
        }
        if out.forever || !out.by.is_empty() || !out.above.is_empty() {
            self.mods.homes.lasting.insert(name.to_string(), out);
        }
    }

    // Does rustc pick this lifetime along with the type arguments of a function? It leaves those for each call that are
    // mentioned in the types of the arguments and in no bound.
    fn is_early(&self, life: &str, start: usize, params: usize, ret: usize, wheres: usize) -> bool {
        let is_it = |k: usize| self.toks[k].kind == T::Life && self.toks[k].text == life[1..];
        let in_bound = |k: usize| is_it(k) && (self.toks[k + 1].text == ":" || !["<", ","].contains(&self.toks[k - 1].text.as_str()));
        let generics = (start..params).filter(|k| is_it(*k)).count() > 1 || (start..params).any(in_bound);
        let by_impl = (params..ret).any(|k| is_it(k) && self.toks[params..k].iter().any(|t| t.text == "impl"));
        generics || by_impl || (wheres..self.pos).any(is_it) || !(params..ret).any(is_it)
    }

    // Is this an allocator of the program's, for a `Vec<T, A>`? Of a type parameter nobody knows: then it is taken for std's
    // unless there is an allocator that is not, see `types::any_memory`.
    fn has_own_memory(&mut self, a: &Ty) -> bool {
        let n = crate::types::con_name(a);
        if self.params.contains(&n) && !crate::types::any_memory() {
            self.prog.any_memory = true;
            return false;
        }
        !["Global", "System", "_"].contains(&n.as_str()) && self.prog.structs.iter().any(|s| s.name == "std::BoxIn")
    }

    fn impl_def(&mut self, line: usize) {
        let mut generics = self.generics();
        let mut trait_ty = None;
        self.eat("!");
        let start = self.pos;
        let mut self_ty = self.ty_or_trait();
        if !self.is("for") && self.is("+") {
            self.pos = start; // impl Trait + Send { .. }
            self_ty = self.ty();
        }
        if self.is("for") {
            self.pos += 1;
            trait_ty = Some(self_ty);
            self_ty = self.ty();
        }
        self.where_clause(&mut generics);
        let name = match &trait_ty {
            Some(Ty::Con(n, _)) => n.clone(),
            _ => String::new(),
        };
        self.prog.own_memory = self.prog.own_memory || name.rsplit("::").next() == Some("Allocator") && self.mods.krate + 1 != self.mods.crates.len();
        let outer = std::mem::replace(&mut self.impl_trait, name);
        let types = self.types_ahead();
        let outer_assoc = std::mem::replace(&mut self.impl_assoc, trait_ty.clone().map(|t| (t, types)));
        let own = if let (Ty::Con(n, args), true) = (&self_ty, generics.is_empty()) { if args.is_empty() { n.clone() } else { String::new() } } else { String::new() };
        let outer_self = (std::mem::replace(&mut self.impl_self, own), std::mem::take(&mut self.outer_self));
        let names: Vec<String> = generics.iter().map(|g| g.name.clone()).collect();
        let of = self.mods.homes.of_impl(&self.mods.path_of(self.cur), trait_ty.as_ref(), &self_ty, &names);
        self.target_changes = false;
        let mut body = self.impl_body(&of, trait_ty.is_some());
        self.impl_trait = outer;
        self.impl_assoc = outer_assoc;
        (self.impl_self, self.outer_self) = outer_self;
        for (link, name) in std::mem::take(&mut self.exporting) {
            let (of, owner_gens) = match &trait_ty {
                Some(Ty::Con(n, args)) => (n.clone(), args.clone()),
                _ => ("<>".to_string(), Vec::new()),
            };
            let segs = vec![of, name];
            self.prog.exports.insert(link, Path { segs: segs.clone(), canon: segs, gens: Vec::new(), owner_gens, owner: Some(self_ty.clone()) });
        }
        if self_ty == Ty::Param("!".to_string()) {
            // Only in a program that asks what `!` can do is that a type by itself.
            if !self.prog.enums.iter().any(|e| e.name == NEVER) {
                self.prog.enums.push(EnumDef { name: NEVER.to_string(), generics: Vec::new(), variants: Vec::new(), derives: Vec::new(), cloned_at: (0, 0), repr: Vec::new(), open: false });
            }
            self_ty = con(NEVER);
        }
        let target = body.assoc.iter().find(|a| a.name == "Target").map(|a| crate::infer::con_name(&a.ty));
        if trait_ty.as_ref().is_some_and(|t| is_con(t, "Deref")) && (self.target_changes || generics.iter().any(|g| Some(&g.name) == target.as_ref() && g.called == "FnMut")) {
            self.prog.changed_by_calls.insert(crate::infer::con_name(&self_ty));
        }
        body.generics = generics;
        body.trait_ty = trait_ty;
        body.self_ty = self_ty;
        body.line = line;
        self.prog.impls.push(body);
    }

    // The names of the associated types in the braces that start here.
    fn types_ahead(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut at = self.pos + 1;
        while at < self.toks.len() && self.toks[at].text != "}" {
            if self.toks[at].kind == T::Punct && ["(", "[", "{"].contains(&self.toks[at].text.as_str()) {
                at = group_end(&self.toks, at);
                continue;
            }
            if self.toks[at].text == "type" && self.toks[at].kind == T::Ident && at + 1 < self.toks.len() {
                found.push(self.toks[at + 1].text.clone());
            }
            at += 1;
        }
        found
    }

    // `Self::Output` in an impl of `Mul<f64>` is that impl's, whatever else the type has an Output for.
    fn projected(&self, base: Ty, name: String) -> Ty {
        let own = match &self.impl_assoc {
            Some((of, types)) if is_con(&base, "Self") && types.contains(&name) => Some(Box::new(of.clone())),
            // In an `impl DerefMut`, `Self::Target` is Deref's.
            Some((Ty::Con(of, args), _)) if is_con(&base, "Self") => match (of.as_str(), name.as_str()) {
                ("DerefMut", "Target") => Some(Box::new(con("Deref"))),
                ("IndexMut", "Output") => Some(Box::new(Ty::Con("Index".to_string(), args.clone()))),
                ("DoubleEndedIterator" | "ExactSizeIterator", "Item") => Some(Box::new(con("Iterator"))),
                _ => None,
            },
            _ => None,
        };
        Ty::Proj(Box::new(base), name, own)
    }

    pub fn impl_body(&mut self, of: &str, of_trait: bool) -> ImplDef {
        let mut fns: Vec<Rc<FnDef>> = Vec::new();
        let mut assoc = Vec::new();
        let mut decls = Vec::new();
        let mut consts = Vec::new();
        self.expect("{");
        let hosts = !self.dry && self.mods.crates[self.mods.krate].hosts;
        while !self.eat("}") {
            while hosts && self.is("#") && self.assoc_attributes() {}
            if self.eat("}") {
                break;
            }
            if self.is("#") && self.is_at(1, "!") {
                self.pos = group_end(&self.toks, self.pos + 2); // `#![allow(..)]`
                continue;
            }
            let attrs = self.attrs();
            if attrs.off {
                self.skip_stmt();
                continue;
            }
            let low = if self.low { attrs.text("low") } else { None };
            let rb = low.or(attrs.text("rb")).unwrap_or_default();
            let seen_in = self.secret();
            if self.eat("type") {
                let name = self.ident();
                let own = self.generics();
                let (mut bounds, said) = if self.eat(":") { self.bounds_about() } else { Default::default() };
                bounds.extend(said);
                self.where_clause(&mut Vec::new());
                self.saw_fn.clear();
                let default = if self.eat("=") { Some(self.ty()) } else { None };
                self.target_changes = self.target_changes || name == "Target" && self.saw_fn == "FnMut";
                let places: HashMap<String, Ty> = own.iter().enumerate().map(|(i, g)| (g.name.clone(), con(&format!("gat#{}", i)))).collect();
                let default = default.map(|t| crate::infer::subst_con(&t, &places));
                self.where_clause(&mut Vec::new());
                if let Some(ty) = &default {
                    assoc.push(FieldDef { name: name.clone(), ty: ty.clone(), seen_in: None });
                }
                decls.push(Generic { name, bounds, const_ty: None, default, maybe_unsized: false, called: String::new() });
                self.expect(";");
            } else if self.is("const") && self.is_at(2, ":") {
                consts.push(self.const_def());
            } else {
                if self.is("cfg_select") && self.is_at(1, "!") {
                    let end = group_end(&self.toks, self.pos + 2);
                    self.cfg_selected(end);
                    continue;
                }
                if let Some((id, at)) = self.macro_at(self.pos) {
                    self.pos = at + 1;
                    self.expand(id, false);
                    self.eat(";");
                    continue;
                }
                if self.eat(";") {
                    continue;
                }
                let is_async = self.qualifiers();
                self.of_impl = of.to_string();
                let mut f = self.fn_def(is_async);
                f.rb = rb;
                if self.lives.fine {
                    f.home = self.mods.path_of(self.cur);
                }
                f.seen_in = if of_trait { None } else { seen_in }; // whoever sees the trait sees all of it
                f.tracked = attrs.has("track_caller") && !f.is_async; // of an async fn it is the future that panics
                if let Some(link) = exported(&attrs, &f.name) {
                    self.exporting.push((link, f.name.clone()));
                }
                f.at = attrs.text("at").or(attrs.word("at")).unwrap_or_default();
                fns.push(Rc::new(f));
            }
        }
        ImplDef { generics: Vec::new(), trait_ty: None, self_ty: unit(), fns, assoc, decls, consts, line: 0 }
    }

    // ---- types ----

    fn at_lt(&self, n: usize) -> bool {
        self.is_at(n, "<") || self.is_at(n, "<<") || self.is_at(n, "<-")
    }

    // `Option<<T as Trait>::Item>`: the lexer sees one `<<` there, and `<-` in `At<-1>`.
    fn eat_lt(&mut self) -> bool {
        let first = self.here();
        if !first.starts_with('<') {
            return false;
        }
        if first == "<<" || first == "<-" {
            self.split(self.pos, 1);
        }
        self.eat("<")
    }

    fn expect_gt(&mut self) {
        if self.kind() == T::Punct && self.toks[self.pos].text.len() > 1 && self.toks[self.pos].text.starts_with('>') {
            self.split(self.pos, 1);
        }
        self.expect(">");
    }

    fn closes_angle(&self) -> bool {
        self.kind() == T::Punct && self.toks[self.pos].text.starts_with('>')
    }

    // `Tr<Item: Show>` says something about `T::Item`, whatever the T in front of it is.
    fn bounds_inside(&mut self, name: String, args: Vec<Ty>) {
        let of = with_args(Ty::Proj(Box::new(con("?it")), name, None), args);
        self.expect(":");
        let before = std::mem::take(&mut self.about);
        let bounds = self.bounds();
        let deeper = std::mem::replace(&mut self.about, before);
        self.about.extend(bounds.into_iter().map(|b| (of.clone(), b)));
        for (t, b) in deeper {
            self.about.push((about(&t, &of), b));
        }
    }

    fn generic_args(&mut self) -> Vec<Ty> {
        let mut out = Vec::new();
        let mut given = Vec::new();
        self.eat_lt();
        while !self.closes_angle() {
            if self.kind() == T::Life && !(self.dry && self.is_at(1, "+")) {
                given.push(self.life(0));
                self.pos += 1;
            } else if self.kind() == T::Int || self.kind() == T::Char || self.is("{") || self.is("-") || self.is("true") || self.is("false") || self.is("(") && is_hidden(&self.toks[self.pos]) {
                out.push(self.const_arg(false));
            } else if self.is_at(1, "=") {
                let name = self.ident();
                self.pos += 1;
                let t = self.ty();
                out.push(con1(&format!("={}", name), t));
            } else if self.is_at(1, ":") {
                let name = self.ident();
                self.bounds_inside(name, Vec::new());
            } else {
                let (start, lengths, about) = (self.pos, self.prog.lengths.len(), self.about.len());
                let t = self.ty();
                if self.is("=") || self.is(":") {
                    // That was no type but a name, of an associated type that is generic: `Item<'a> = &'a str`, `Item::<>: Show`.
                    self.pos = start;
                    self.prog.lengths.truncate(lengths);
                    self.about.truncate(about);
                    let name = self.ident();
                    self.eat("::");
                    let args = self.generic_args();
                    if self.is(":") {
                        self.bounds_inside(name, args);
                    } else {
                        self.expect("=");
                        let t = self.ty();
                        if args.is_empty() {
                            out.push(con1(&format!("={}", name), t));
                        } // else the impl says it, too: `Size<ArrayType<T> = Self>`
                    }
                } else {
                    out.push(t);
                }
            }
            self.eat(",");
        }
        self.expect_gt();
        self.lives.given = given;
        out
    }

    pub fn ty(&mut self) -> Ty {
        let start = self.pos;
        let t = self.ty_alone();
        // Macros may look at what has long been no type: `A + B`.
        if self.dry && (self.is("+") || self.is("+=")) && self.takes_plus(start) {
            self.bounds();
        }
        t
    }

    // Only measuring, all paths are alike: whether `Some(u8)` can be a type is not for a macro to say.
    pub fn past_path(&mut self) {
        loop {
            self.ident();
            if self.is("::") && (self.at_lt(1) || self.is_at(1, "(")) {
                self.pos += 1;
            }
            if self.at_lt(0) {
                self.generic_args();
            } else if self.is("(") && self.is_at(1, "..") && self.is_at(2, ")") {
                self.pos += 3; // `T::f(..)`, the type of what the f gives back
            } else if self.is("(") && !is_hidden(&self.toks[self.pos]) {
                self.fn_ty();
            }
            if !self.is("::") || self.is_at(1, "{") || self.is_at(1, "*") {
                return;
            }
            self.pos += 1;
        }
    }

    // The same in an expression, with what makes it a macro call or a struct.
    pub fn past_path_expr(&mut self) {
        // `$p { b }` and `$p!(b)` are only looked for where a statement starts.
        let alone = given_as(&self.toks[self.pos]) == "path" && self.pos != self.stmt_at || self.is("_");
        self.past_name();
        if !alone && self.is("!") && !self.is_at(1, "=") {
            self.pos += 1;
            self.skip_group();
        } else if !alone && self.is("{") && !self.no_struct {
            self.skip_group();
        }
    }

    pub fn past_name(&mut self) {
        let mut more = !self.eat_given(&["path"]) && !self.eat("_");
        if more {
            self.eat("::");
        }
        while more {
            self.ident();
            if self.is("::") && self.at_lt(1) {
                self.pos += 1;
                self.generic_args();
            } else if self.is("::") && self.is_at(1, "(") {
                self.pos += 1;
                self.fn_ty();
            }
            more = self.is("::") && !self.is_at(1, "{") && !self.is_at(1, "*");
            if more {
                self.pos += 1;
            }
        }
    }

    // Was that a path, in parentheses or not?
    fn takes_plus(&self, start: usize) -> bool {
        let t = &self.toks[start];
        if given_as(t) == "ty" {
            return false;
        }
        match t.kind {
            T::Ident => !["fn", "unsafe", "extern", "_"].contains(&t.text.as_str()),
            T::Punct if t.text == "(" => self.toks[self.pos - 1].text == ")" && self.toks[self.pos - 2].text != "," && self.takes_plus(start + 1),
            _ => t.text == "::",
        }
    }

    // One that no `+` can belong to: behind an `as`, `&`, `*` or `->`.
    // What comes after `as` or `->` has no `+` that is not in brackets.
    fn ty_of_cast(&mut self) -> Ty {
        if self.dry && self.kind() == T::Life && given_as(&self.toks[self.pos]) != "ty" {
            self.pos += 1;
            return unit();
        }
        self.ty_alone()
    }

    pub fn ty_alone(&mut self) -> Ty {
        let start = self.pos;
        if self.dry && self.kind() == T::Life && given_as(&self.toks[start]) != "ty" {
            self.bounds(); // `'a + Tr`
            return unit();
        }
        let t = self.ty_or_trait();
        if self.dry {
            let first = &self.toks[start];
            let named = first.kind == T::Ident && !["fn", "impl", "dyn", "unsafe", "extern", "for", "_"].contains(&first.text.as_str()) || first.text == "::";
            if named && given_as(first) != "ty" && self.eat("!") {
                self.skip_group();
            }
            return t;
        }
        // Before 2021, `Box<Trait>` was how to write `Box<dyn Trait>`.
        if (if self.mods.mixed { self.edition_from(start, self.pos - 1) } else { self.edition(start) }) < 2021 && !self.toks[start].text.starts_with('&') {
            let bare = match &t {
                Ty::Con(n, _) if self.params.contains(n) => false, // `fn tag<Error: ParseError>`
                Ty::Con(n, _) => self.mods.traits.contains(n) || ["Any", "Error", "Display", "Debug", "Write", "Read", "BufRead", "Iterator", "Hasher"].contains(&n.as_str()) && !self.mods.is_type(n),
                Ty::Fn(_, _) => ["Fn", "FnMut", "FnOnce", "AsyncFn", "AsyncFnMut", "AsyncFnOnce"].contains(&self.toks[start].text.as_str()),
                _ => false,
            };
            if bare {
                let mut bounds = vec![t];
                if self.eat("+") {
                    bounds.extend(self.bounds());
                }
                let marked = self.low;
                return self.object(bounds, marked, true);
            }
        }
        t
    }

    // `dyn A + B`: what is inside the box is known by its first real trait.
    fn object(&mut self, bounds: Vec<Ty>, marked: bool, is_dyn: bool) -> Ty {
        // `dyn A + Send` is `dyn A` to everybody but type_name and TypeId.
        let mut also: Vec<String> = Vec::new();
        for b in &bounds {
            match b {
                Ty::Con(n, _) if AUTO.contains(&n.as_str()) && bounds.len() > 1 && !also.contains(n) => also.push(n.clone()),
                _ => {}
            }
        }
        let real = bounds.iter().any(|b| !matches!(b, Ty::Con(n, _) if AUTO.contains(&n.as_str())));
        let mut plain = self.plain_object(bounds, marked, is_dyn);
        also.sort();
        if !real && !also.is_empty() {
            plain = con(&format!("dyn {}", also.remove(0))); // whichever was first: `dyn Send + Sync` and `dyn Sync + Send` are one type
        }
        if also.is_empty() {
            return plain;
        }
        Ty::Con("also".to_string(), std::iter::once(plain).chain(also.iter().map(|a| con(a))).collect())
    }

    // All iterators are of one type, also a `dyn Iterator`, and so are futures; some programs can tell.
    fn instead_of(&self, name: &str, says: Ty, t: Ty) -> Ty {
        if self.lives.fine { Ty::Con("object".to_string(), vec![t, con1(&format!("dyn {}", name), says)]) } else { t }
    }

    fn plain_object(&mut self, bounds: Vec<Ty>, marked: bool, is_dyn: bool) -> Ty {
        let markers = ["Send", "Sync", "Unpin", "Copy", "Clone"];
        let iterators = ["Iterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator", "FusedIterator"];
        // Whichever of them says what the items are.
        let item = bounds.iter().find_map(|b| match b {
            Ty::Con(name, args) if iterators.contains(&name.as_str()) => args.first().cloned(),
            _ => None,
        });
        for b in &bounds {
            match b {
                Ty::Con(name, _) if AUTO.contains(&name.as_str()) => {}
                Ty::Con(name, _) if markers.contains(&name.as_str()) => self.vague = name.clone(),
                Ty::Con(name, _) if iterators.contains(&name.as_str()) => {
                    let item = item.unwrap_or(con("_"));
                    return self.instead_of(name, con1("=Item", item.clone()), if is_dyn { Ty::Con("Iter".to_string(), vec![item, con("boxed")]) } else { con1("Iter", item) });
                }
                Ty::Con(name, args) if name == "Future" => {
                    let any = con1("=Output", con("_"));
                    return match args.first().unwrap_or(&any) {
                        Ty::Con(_, out) => self.instead_of(name, args.first().unwrap_or(&any).clone(), Ty::Con("Future".to_string(), out.clone())),
                        other => other.clone(),
                    };
                }
                Ty::Con(name, args) => {
                    // `dyn Tree<Value = T>`: the types it names come last, in alphabetical order.
                    let (mut named, mut all): (Vec<Ty>, Vec<Ty>) = args.iter().cloned().partition(|a| is_binding(a));
                    named.sort_by_key(|t| crate::infer::con_name(t));
                    all.extend(named);
                    return Ty::Con(format!("dyn {}", name), all);
                }
                other if marked && self.lives.fine => return Ty::Con("dynfn".to_string(), vec![other.clone(), con(&self.saw_fn)]),
                other if marked => return con1("dynfn", other.clone()),
                other if self.low => return con1("closure", other.clone()),
                other => return other.clone(),
            }
        }
        match bounds.first() {
            Some(Ty::Con(name, _)) if AUTO.contains(&name.as_str()) => con(&format!("dyn {}", name)),
            Some(other) => other.clone(),
            None => con("_"), // a macro looks at a `dyn` with nothing after it
        }
    }

    // `ty_or_trait`, with the lifetimes; see src/lifetimes.rs for what becomes of them.
    fn ty_with_lives(&mut self) -> Ty {
        self.for_lifetimes();
        let object = std::mem::take(&mut self.lives.object);
        let bound = std::mem::take(&mut self.lives.bound).join(" ");
        let first = if self.is("&") && self.kind_at(1) == T::Life { self.life(1) } else { String::new() };
        self.lives.given.clear();
        self.lives.lasts.clear();
        let outer = self.lives.kept;
        let points = self.is("fn") || self.is("unsafe") || self.is("extern");
        self.lives.kept = outer || points || object || says_dyn(&self.toks[self.pos..]);
        let start = self.pos;
        self.lives.seen_to = true;
        let mut t = self.ty_or_trait();
        self.lives.kept = outer;
        let given = if first.is_empty() { std::mem::take(&mut self.lives.given).join(" ") } else { first };
        if points || object {
            let quals = if points { self.fn_kind(start) } else { String::new() };
            t = match t {
                Ty::Con(n, mut args) if ["fnptr", "once"].contains(&n.as_str()) => Ty::Con(n, vec![bound_by(args.remove(0), &quals, &bound)]),
                Ty::Fn(_, _) => bound_by(t, &quals, &bound),
                Ty::Con(n, mut args) if !AUTO.contains(&n.as_str()) && !(bound.is_empty() && given.is_empty()) => {
                    args.push(con1("='", con(&format!("{}|{}", bound, given))));
                    Ty::Con(n, args)
                }
                t => t,
            };
            return t;
        }
        let lasts = std::mem::take(&mut self.lives.lasts);
        if !lasts.is_empty() && outer {
            t = Ty::Tag(format!("'+{}", lasts), Box::new(t));
        }
        if given.is_empty() || !outer { t } else { Ty::Tag(given, Box::new(t)) }
    }

    // `unsafe extern "C"`, and `...` if that is how the arguments end.
    fn fn_kind(&self, start: usize) -> String {
        let head = self.toks[start..].iter().take_while(|t| t.text != "fn");
        let mut out: Vec<&str> = head.map(|t| if t.kind == T::Str { t.text.trim_matches('"') } else { &t.text }).collect();
        if out.last() == Some(&"extern") {
            out.push("C");
        }
        if self.lives.more {
            out.push("...");
        }
        out.join(" ")
    }

    // A path that may name a trait: in a bound, an impl's header, or `<T as Trait>`.
    fn ty_or_trait(&mut self) -> Ty {
        if self.lives.fine && !std::mem::take(&mut self.lives.seen_to) {
            return self.ty_with_lives();
        }
        self.for_lifetimes();
        if self.dry && self.eat_given(&["ty"]) {
            return unit();
        }
        if self.is("&&") {
            self.split(self.pos, 1);
            return self.ty_alone();
        }
        if self.eat("&") {
            if self.kind() == T::Life && given_as(&self.toks[self.pos]) != "ty" {
                self.pos += 1;
            }
            if self.eat("mut") {
                let inner = self.ty_alone();
                return Ty::RefMut(Box::new(inner));
            }
            return Ty::Ref(Box::new(self.ty_alone()));
        }
        if self.is("*") {
            let kind = self.toks[self.pos + 1].text.clone();
            self.pos += 2;
            return raw_to(self.ty_alone(), &kind);
        }
        if self.eat("(") {
            let mut items = Vec::new();
            let mut comma = false;
            while !self.eat(")") {
                items.push(self.ty());
                comma = self.eat(",");
            }
            if items.len() == 1 && !comma {
                return items.remove(0);
            }
            return if items.is_empty() { unit() } else { Ty::Con("tuple".to_string(), items) };
        }
        if self.eat("[") {
            let t = self.ty();
            if self.eat(";") {
                let n = self.const_arg(true);
                self.expect("]");
                return Ty::Con("Array".to_string(), vec![t, n]);
            }
            self.expect("]");
            return slice_of(t);
        }
        if self.eat("!") {
            return Ty::Param("!".to_string());
        }
        if self.eat("?") {
            return self.ty_or_trait(); // only a macro may look at one
        }
        if self.is("r#dyn") && says_dyn(&self.toks[self.pos..]) {
            self.toks[self.pos].text = "dyn".to_string();
        }
        if self.is("dyn") || self.is("impl") {
            let generic = self.is("impl") && self.impl_args.is_some();
            let marked = self.is("dyn") && self.low;
            let is_dyn = self.is("dyn");
            let is_part = self.pos != self.ret_at;
            self.pos += 1;
            self.saw_fn.clear();
            let before = std::mem::take(&mut self.about);
            self.lives.object = is_dyn && self.lives.fine;
            let mut bounds = self.bounds();
            let more = std::mem::replace(&mut self.about, before);
            let called = self.saw_fn.clone();
            self.prog.dyn_fns |= is_dyn && !called.is_empty();
            if generic {
                if let Some(list) = self.impl_args.as_mut() {
                    let name = format!("impl#{}", list.len());
                    bounds.extend(more.into_iter().map(|(of, b)| Ty::Con("where".to_string(), vec![about(&of, &con(&name)), b])));
                    list.push(Generic { name: name.clone(), bounds, const_ty: None, default: None, maybe_unsized: false, called: called.clone() });
                    return con(&name);
                }
            }
            // `-> impl Shape`: one more type parameter, only that the function itself says what it is. See `Cx::reveal`.
            let first = bounds.iter().find(|b| !matches!(b, Ty::Con(n, _) if AUTO.contains(&n.as_str()) || n == "Clone" || n == "Copy"));
            // Iterators, functions and futures are all of one type here.
            let one = |n: &str| n.starts_with("Fn") || n.starts_with("AsyncFn") || n.ends_with("Iterator") && n != "IntoIterator" || n.ends_with("Future");
            let ours = match first {
                // (But what is iterated over by the way, an `Option<impl Iterator>`, can be a range, which is no `Iter`.)
                Some(Ty::Con(n, _)) => !one(n) || is_part && n.ends_with("Iterator") || self.mods.traits.contains(n),
                Some(_) => false,
                None => true,
            };
            if let (false, true, Some(list)) = (is_dyn, ours, self.impl_rets.as_mut()) {
                let name = format!("impl#ret{}", list.len());
                bounds.extend(more.into_iter().map(|(of, b)| Ty::Con("where".to_string(), vec![about(&of, &con(&name)), b])));
                list.push(Generic { name: name.clone(), bounds, const_ty: None, default: None, maybe_unsized: false, called });
                return con(&name);
            }
            let once = bounds.contains(&con("FnOnce"));
            let t = self.object(bounds, marked, is_dyn);
            return if once { con1("once", t) } else { t };
        }
        let extern_fn = self.is("extern") || (self.is("unsafe") && (self.is_at(1, "fn") || self.is_at(1, "extern")));
        if extern_fn {
            self.qualifiers();
        }
        if self.eat("fn") {
            let t = self.fn_ty();
            // A closure may own something, a pointer to a function is Copy.
            return con1("fnptr", t);
        }
        if self.eat_lt() {
            let owner = self.ty();
            let of = if self.eat("as") { Some(Box::new(self.ty_or_trait())) } else { None };
            self.expect_gt();
            if !self.is("::") {
                return owner; // brackets the expander put around a type
            }
            self.expect("::");
            if self.dry {
                self.past_path();
                return unit();
            }
            let mut t = Ty::Proj(Box::new(owner), self.ident(), of);
            loop {
                if self.at_lt(0) || self.is("::") && self.at_lt(1) {
                    self.eat("::");
                    let args = self.generic_args();
                    t = with_args(t, args);
                } else if self.is("::") && self.kind_at(1) == T::Ident {
                    self.pos += 1;
                    t = Ty::Proj(Box::new(t), self.ident(), None);
                } else {
                    return t;
                }
            }
        }
        if self.dry && self.eat("_") {
            return unit();
        }
        if self.dry {
            if !self.eat_given(&["path"]) {
                self.eat("::");
                self.past_path();
            }
            return unit();
        }
        if let Some((id, at)) = self.macro_at(self.pos) {
            self.pos = at + 1;
            return if self.expand(id, false) { self.ty() } else { unit() };
        }
        let mut segs = Vec::new();
        if self.is("::") {
            segs.push(self.mods.root_for(&self.toks[self.pos]));
            self.pos += 1;
        }
        segs.push(self.ident());
        let mut args = Vec::new();
        loop {
            if self.is("::") && !self.at_lt(1) {
                self.pos += 1;
                if self.is("(") {
                    break; // `Fn::(u8) -> u8`
                }
                let s = self.ident();
                segs.push(s);
            } else if self.at_lt(0) || self.is("::") {
                self.eat("::");
                args = self.generic_args();
            } else {
                break;
            }
        }
        // A type parameter, even if a constant is called T too.
        let own = self.params.contains(&segs[0]);
        if own && segs.len() == 1 && args.is_empty() {
            return con(&segs[0]);
        }
        if segs.len() == 2 && (own || segs[0].starts_with(|c: char| c.is_uppercase())) {
            let owner = if own { con(&segs[0]) } else { con(&self.canon(&vec![segs[0].clone()])[0]) };
            return with_args(self.projected(owner, segs.remove(1)), args);
        }
        let written = segs.remove(0);
        let mut segs = if segs.is_empty() { self.canon(&vec![written.clone()]) } else { segs.insert(0, written.clone()); self.canon(&segs) };
        if segs.len() == 1 && segs[0] != written && self.mods.values.contains(&segs[0]) && (crate::infer::is_int(&written) || ["bool", "char", "str", "f32", "f64"].contains(&written.as_str())) {
            segs[0] = written; // `fn u64()` is no type
        }
        let name = segs[segs.len() - 1].clone();
        if self.is("(") && ["Fn", "FnMut", "FnOnce"].contains(&name.as_str()) {
            let t = self.fn_ty();
            self.saw_fn = name;
            return if self.saw_fn == "FnOnce" { con1("once", t) } else { t };
        }
        if self.is("(") && ["AsyncFn", "AsyncFnMut", "AsyncFnOnce"].contains(&name.as_str()) {
            let t = match self.fn_ty() {
                Ty::Fn(args, r) => Ty::Fn(args, Box::new(con1("Future", *r))),
                other => other,
            };
            self.saw_fn = name["Async".len()..].to_string();
            return if self.saw_fn == "FnOnce" { con1("once", t) } else { t };
        }
        match name.as_str() {
            "std::BoxIn" if args.first().is_some_and(crate::heap::without_size) => return con1("Box", args.remove(0)),
            "std::BoxIn" | "std::VecIn" | "std::VecInIter" if args.len() == 1 && !self.given.is_empty() => {
                args.push(con("std::Given"));
                return Ty::Con(name, args);
            }
            "Box" | "Vec" if args.len() == 2 && self.has_own_memory(&args[1]) => return Ty::Con(format!("std::{}In", name), args),
            "Box" if !args.is_empty() => return con1("Box", args.remove(0)),
            "Pin" if !args.is_empty() => return con1("Pin", args.remove(0)),
            "Ordering" if self.lives.fine && segs.contains(&"atomic".to_string()) => return con1("atomic", con("Ordering")),
            // An allocator says nothing about the value.
            "Vec" if args.len() == 2 => args.truncate(1),
            "Weak" if !args.is_empty() && segs.contains(&"sync".to_string()) => return con1("ArcWeak", args.remove(0)),
            "Arc" if !args.is_empty() => return con1("Arc", args.remove(0)),
            "Iterator" | "IntoIterator" | "DoubleEndedIterator" | "ExactSizeIterator" => {
                if args.is_empty() {
                    return con(&name);
                }
                return match &args[0] {
                    Ty::Con(_, item) if !item.is_empty() => con1(&name, item[0].clone()),
                    _ => con1(&name, con("_")),
                };
            }
            "Result" if args.len() < 2 && segs.len() > 1 => {
                let ok = if args.is_empty() { unit() } else { args.remove(0) };
                let err = match segs[segs.len() - 2].as_str() {
                    "fmt" => con("FmtError"),
                    "thread" => con1("Box", Ty::Con("also".to_string(), vec![con("dyn Any"), con("Send")])),
                    _ => con("io::Error"),
                };
                return Ty::Con("Result".to_string(), vec![ok, err]);
            }
            "Error" if segs.len() > 1 && segs[segs.len() - 2] == "fmt" => return con("FmtError"),
            "Error" if segs.len() > 1 && segs[segs.len() - 2] != "error" => {
                return con(&format!("{}::Error", segs[segs.len() - 2]));
            }
            _ => {}
        }
        if segs.len() > 1 {
            if let Some(t) = iter_ty(&segs[segs.len() - 2], &name, &args) {
                return t;
            }
        }
        Ty::Con(name, args)
    }

    fn fn_ty(&mut self) -> Ty {
        self.expect("(");
        let mut ps = Vec::new();
        let mut more = false;
        while !self.eat(")") {
            if self.attrs().off {
                self.skip_part(true);
                continue;
            }
            if self.kind() == T::Ident && self.is_at(1, ":") {
                self.pos += 2; // fn(word: &str)
            }
            if self.eat("...") {
                more = true;
            } else {
                ps.push(self.ty());
            }
            self.eat(",");
        }
        let ret = if self.eat("->") { self.ty_of_cast() } else { unit() };
        self.lives.more = more;
        Ty::Fn(ps, Box::new(ret))
    }

    // ---- patterns ----

    pub fn pat(&mut self) -> Pat {
        let line = self.line();
        self.eat("|");
        let first = self.pat_one();
        if !self.is("|") {
            return first;
        }
        let mut alts = vec![first];
        while self.eat("|") {
            alts.push(self.pat_one());
        }
        self.mkpat(line, PatKind::Or(alts))
    }

    fn pat_list(&mut self, close: &str) -> Vec<Pat> {
        let mut out = Vec::new();
        while !self.eat(close) {
            out.push(self.pat());
            if !self.is(close) {
                self.expect(",");
            }
        }
        out
    }

    fn pat_literal(&mut self) -> Expr {
        let line = self.line();
        if self.eat("-") {
            let inner = self.primary();
            return self.mk(line, ExprKind::Unary("-".to_string(), boxed(inner)));
        }
        if self.is("(") && is_hidden(&self.toks[self.pos]) {
            self.pos += 1;
            let inner = self.pat_literal(); // a macro's `$x:literal`
            self.expect(")");
            return inner;
        }
        if self.dry && (self.is("::") || self.kind() == T::Ident && !["true", "false", "const"].contains(&self.here())) {
            self.past_name(); // `A..=B { x }` and `A..=B!` are over at the B
            return self.mk(line, ExprKind::Tuple(Vec::new()));
        }
        self.primary()
    }

    // Among what a macro was given anything may come next.
    fn may_begin(&self, kind: &str) -> bool {
        may_start(kind, &self.toks[self.pos], self.edition(self.pos))
    }

    fn pat_ends(&self) -> bool {
        if self.dry {
            return !self.may_begin("range") || self.is("const") && !self.is_at(1, "{");
        }
        // What a macro is given ends without any of these.
        self.toks[self.pos].text.is_empty() || ["=>", ")", "]", "}", ",", "if", "|", "=", ":"].iter().any(|s| self.is(s))
    }

    // What another macro has matched may be where a range begins, or the name in front of the fields.
    fn pat_after(&mut self, line: usize, is_path: bool) -> Pat {
        if self.eat("..") || self.eat("..=") || self.eat("...") {
            if !self.pat_ends() {
                self.pat_literal();
            }
        } else if is_path && self.eat("!") || is_path && (self.is("(") && !is_hidden(&self.toks[self.pos]) || self.is("{")) {
            self.skip_group();
        }
        self.mkpat(line, PatKind::Wild)
    }

    pub fn pat_one(&mut self) -> Pat {
        let line = self.line();
        if self.dry && self.eat_given(&["pat"]) {
            return self.mkpat(line, PatKind::Wild);
        }
        let given = given_as(&self.toks[self.pos]) == "path";
        if self.dry && self.eat_given(&["expr", "number", "literal", "path"]) {
            return self.pat_after(line, given);
        }
        if self.dry && self.eat("!") {
            return self.mkpat(line, PatKind::Wild);
        }
        if self.is("&&") {
            self.split(self.pos, 1);
            self.pos += 1;
            let inner = self.pat_one();
            return self.mkpat(line, PatKind::Ref(Box::new(inner)));
        }
        if self.eat("&") {
            if given_as(&self.toks[self.pos]) != "pat" {
                self.eat("mut");
            }
            let inner = self.pat_one();
            return self.mkpat(line, PatKind::Ref(Box::new(inner)));
        }
        if let Some((id, at)) = self.macro_at(self.pos) {
            self.pos = at + 1;
            return if self.expand(id, false) { self.pat() } else { self.mkpat(line, PatKind::Wild) };
        }
        if self.eat("_") {
            return self.mkpat(line, PatKind::Wild);
        }
        if self.kind() == T::Ident && self.is_at(1, "!") {
            let lit = self.primary(); // stringify!(x), concat!(..)
            return self.mkpat(line, PatKind::Lit(boxed(lit)));
        }
        if self.eat("..") {
            if !self.pat_ends() {
                let hi = self.pat_literal();
                return self.mkpat(line, PatKind::Range(None, Some(boxed(hi)), false));
            }
            return self.mkpat(line, PatKind::Rest);
        }
        if self.eat("..=") {
            let hi = self.pat_literal();
            return self.mkpat(line, PatKind::Range(None, Some(boxed(hi)), true));
        }
        let number = is_hidden(&self.toks[self.pos]) && self.is_at(1, "-");
        if self.is("(") && !number {
            let start = self.pos;
            self.pos += 1;
            let mut items = self.pat_list(")");
            let single = items.len() == 1 && !matches!(items[0].kind, PatKind::Rest) && !self.toks[self.pos - 2].text.eq(",") && start + 1 < self.pos;
            if single {
                return items.remove(0);
            }
            return self.mkpat(line, PatKind::Tuple(items));
        }
        if self.eat("[") {
            let items = self.pat_list("]");
            return self.mkpat(line, PatKind::Slice(items));
        }
        let k = self.kind();
        let is_word = k == T::Ident && !self.is("true") && !self.is("false") || self.is("::");
        if !is_word {
            let lo = self.pat_literal();
            let incl = self.is("..=") || self.is("...");
            if incl || self.is("..") {
                self.pos += 1;
                let open = self.pat_ends();
                let hi = if open { None } else { Some(boxed(self.pat_literal())) };
                return self.mkpat(line, PatKind::Range(Some(boxed(lo)), hi, incl));
            }
            return self.mkpat(line, PatKind::Lit(boxed(lo)));
        }
        let by_ref = self.eat("ref");
        let is_mut = self.eat("mut");
        let local = self.hygienic(self.pos);
        let mut segs = Vec::new();
        let mut gens = Vec::new();
        if self.is("::") {
            segs.push(self.mods.root_for(&self.toks[self.pos]));
            self.pos += 1;
        }
        let name = self.ident();
        segs.push(name.clone());
        while !(self.dry && (by_ref || is_mut || self.is_at(1, "{") || self.is_at(1, "*"))) && self.eat("::") {
            if self.at_lt(0) {
                gens = self.generic_args();
                continue;
            }
            if self.dry && self.is("(") {
                self.fn_ty(); // `A::(u8)`
                continue;
            }
            let s = self.ident();
            segs.push(s);
        }
        if self.dry && (by_ref || is_mut) {
            if self.eat("@") {
                self.pat_one();
            }
            return self.mkpat(line, PatKind::Wild);
        }
        if self.dry && self.is("!") {
            return self.pat_after(line, true); // `a::b!(c)`
        }
        let canon = if self.is("{") { self.canon(&segs) } else { self.canon_value(&segs) };
        if self.eat("(") {
            let items = self.pat_list(")");
            return self.pat_with(line, PatKind::TupleStruct(canon, items), gens);
        }
        if self.is("{") {
            self.pos += 1;
            let mut fields = Vec::new();
            while !self.eat("}") {
                if self.attrs().off {
                    self.skip_part(false);
                    continue;
                }
                if self.eat("..") {
                    continue;
                }
                let fline = self.line();
                let r = self.eat("ref");
                let m = self.eat("mut");
                let flocal = self.hygienic(self.pos);
                if self.kind() == T::Int {
                    let i = self.advance();
                    self.expect(":");
                    let pat = self.pat();
                    fields.push(FieldPat { name: format!("_{}", i), pat });
                    self.eat(",");
                    continue;
                }
                let fname = self.field_name();
                if self.eat(":") {
                    let pat = self.pat();
                    fields.push(FieldPat { name: fname, pat });
                } else {
                    let pat = self.mkpat(fline, PatKind::Bind(flocal, m && !r, ref_kind(r, m), None));
                    fields.push(FieldPat { name: fname, pat });
                }
                self.eat(",");
            }
            return self.pat_with(line, PatKind::Struct(canon, fields), gens);
        }
        // One word is a variable unless it names a constant, a variant or a unit struct. That there is a type of
        // that name does not count.
        let upper = name.chars().next().unwrap().is_uppercase();
        let names = |known: Option<Vec<String>>| known.is_some_and(|k| k[0].ends_with('?') || upper && !(k.len() == 1 && self.mods.values.contains(&k[0])) || k.len() == 2 && self.mods.variants.get(&k[0]).is_some_and(|v| v.contains(&k[1])) || self.mods.constants.contains(&k[0]));
        let named = segs.len() > 1 || (!by_ref && !is_mut && !self.is("@") && (name == "None" || self.dry && upper || names(self.mods.known_value(self.cur, &segs))));
        if named || self.dry && !by_ref && !is_mut && (self.is("..") || self.is("..=") || self.is("...")) {
            let incl = self.is("..=") || self.is("...");
            if incl || self.is("..") {
                self.pos += 1;
                let path = self.path_of(segs, name);
                self.note_block(&path);
                let lo = self.mk(line, ExprKind::Path(path));
                let open = self.pat_ends();
                let hi = if open { None } else { Some(boxed(self.pat_literal())) };
                return self.mkpat(line, PatKind::Range(Some(boxed(lo)), hi, incl));
            }
            let path = self.path_of(segs, name);
            self.note_block(&path);
            return self.pat_with(line, PatKind::Path(path), gens);
        }
        let sub = if self.eat("@") { Some(Box::new(self.pat_one())) } else { None };
        self.mkpat(line, PatKind::Bind(local, is_mut && !by_ref, ref_kind(by_ref, is_mut), sub))
    }

    // ---- statements ----

    pub fn block(&mut self) -> Block {
        self.expect("{");
        let saved = self.no_struct;
        self.no_struct = false;
        let mut stmts = Vec::new();
        let mut tail = None;
        let mut loose = false; // the last statement is a block without a semicolon
        let outer = self.cur;
        let hosts = !self.dry && self.mods.crates[self.mods.krate].hosts;
        let plain = self.plain;
        // Blocks in blocks in blocks: only the outermost is searched for items, if there are none.
        let end = if plain { 0 } else { group_end(&self.toks, self.pos - 1) - 1 };
        let open = self.edition_of_block();
        let mark = self.macro_log.len();
        if !self.dry && !plain && !hosts && !self.toks[self.pos..end].iter().any(|t| t.kind == T::Ident && starts_item(&t.text)) {
            self.plain = true;
        } else if !self.dry && !plain {
            let inner = self.mods.add(outer, true, &self.mods.list[outer].path.clone());
            self.mods.list[inner].since = self.next_id;
            if self.mods.scan(&self.toks, self.pos, end, inner) > 0 {
                self.cur = inner;
                let uses = |t: &Tok| t.kind == T::Ident && t.text == "use";
                if self.toks[self.pos..end].iter().any(uses) && (!self.macros.is_empty() || self.toks[self.pos..end].iter().any(|t| t.text == "macro_rules")) {
                    let toks = std::mem::take(&mut self.toks);
                    self.lift_in_block(&toks, self.pos, end);
                    self.toks = toks;
                    self.forget_macros(mark);
                }
            } else {
                self.mods.list.pop();
            }
        }
        if hosts || self.mods.unread {
            self.block_items(outer, end);
        }
        while !self.eat("}") {
            if self.eat(";") {
                loose = false;
                continue;
            }
            if self.toks[self.pos].past >= KIND && given_as(&self.toks[self.pos]) == "stmt" {
                // A `$s:stmt` is over where it is over, with a semicolon or without.
                let end = self.given_end(self.pos);
                if self.dry {
                    self.pos = end;
                    continue;
                }
                if !self.is_at(end - self.pos, ";") && !self.is_at(end - self.pos, "}") {
                    let line = self.line();
                    self.toks.insert(end, punct(";", line));
                }
            }
            if self.is("#") {
                let here = self.pos;
                if self.attrs().off {
                    self.skip_stmt();
                    continue;
                }
                if self.at_item() {
                    self.pos = here;
                } else {
                    continue;
                }
            }
            if self.dry && self.at_item() {
                self.skip_stmt();
                continue;
            }
            if self.at_item() {
                self.item();
                continue;
            }
            if self.is("cfg_select") && self.is_at(1, "!") {
                let end = group_end(&self.toks, self.pos + 2);
                let next = self.toks[end].text.clone();
                if next != "." && next != "?" {
                    let rest = self.toks.len() - end;
                    self.cfg_selected(end);
                    let end = self.toks.len() - rest;
                    self.scan_expansion(outer, end);
                    self.block_items(outer, end);
                    continue;
                }
            }
            // `$e;` where e was a call of a macro: that is one like any other.
            if !self.dry && self.is("(") && is_hidden(&self.toks[self.pos]) {
                let close = group_end(&self.toks, self.pos) - 1;
                if self.toks[close + 1].text == ";" && self.macro_at(self.pos + 1).is_some_and(|(_, at)| group_end(&self.toks, at + 1) == close) {
                    self.toks.remove(close);
                    self.toks.remove(self.pos);
                }
            }
            if let Some((id, at)) = self.macro_at(self.pos) {
                // In statement position a macro may leave several statements behind.
                let after = group_end(&self.toks, at + 1);
                let next = &self.toks[after].text;
                let braces = self.toks[at + 1].text == "{";
                if next == ";" || next == "}" || (braces && next != "." && next != "?") {
                    self.pos = at + 1;
                    let rest = self.toks.len() - after;
                    if self.expand(id, false) {
                        let end = self.toks.len() - rest;
                        self.scan_expansion(outer, end);
                        self.block_items(outer, end);
                    }
                    continue;
                }
            }
            if self.eat("let") {
                let pat = self.pat();
                let ty = if self.eat(":") { Some(self.ty()) } else { None };
                let init = if self.eat("=") { Some(self.expr()) } else { None };
                let els = if self.eat("else") { Some(self.block()) } else { None };
                if !self.is("}") {
                    self.expect(";"); // the `$s:stmt` that was all of a block has none
                }
                stmts.push(Stmt::Let(pat, ty, init, els));
                loose = false;
                continue;
            }
            let ends = self.ends_with_braces();
            let e = if ends { self.primary() } else { self.stmt_expr() };
            loose = false;
            if self.eat(";") {
                stmts.push(Stmt::Expr(e));
            } else if self.is("}") {
                tail = Some(boxed(e));
            } else if ends || block_like(&e) {
                stmts.push(Stmt::Expr(e));
                loose = true;
            } else {
                match &e.kind {
                    ExprKind::Macro(_, _) => stmts.push(Stmt::Expr(e)),
                    // The last value of one macro's expansion, and more macros after it, which may
                    // well come to nothing: `cfg_if!` does this.
                    _ if self.macro_at(self.pos).is_some() => {
                        stmts.push(Stmt::Expr(e));
                        loose = true;
                    }
                    _ => {
                        let msg = format!("expected `;`, found `{}`", self.toks[self.pos].text);
                        die(self.line(), &msg)
                    }
                }
            }
        }
        if loose && tail.is_none() {
            // `{ #[cfg(a)] { x } #[cfg(not(a))] { y } }`: what came after it is not there.
            if let Some(Stmt::Expr(e)) = stmts.pop() {
                tail = Some(boxed(e));
            }
        }
        self.no_struct = saved;
        self.plain = plain;
        self.cur = outer;
        self.forget_macros(mark);
        if let (true, Some(e)) = (open >= 2024, &tail) {
            self.prog.new_tails.insert(e.id);
        }
        Block { stmts, tail }
    }

    // Declares the items a macro just wrote into this block.
    pub fn scan_expansion(&mut self, outer: usize, end: usize) {
        if self.cur == outer {
            let inner = self.mods.add(outer, true, &self.mods.list[outer].path.clone());
            self.mods.list[inner].since = self.next_id;
            if self.mods.scan(&self.toks, self.pos, end, inner) > 0 {
                self.cur = inner;
            } else {
                self.mods.list.pop();
            }
        } else {
            self.mods.scan(&self.toks, self.pos, end, self.cur);
        }
    }

    // At an expression that ends with its last brace, where a statement or a match arm can?
    pub fn at_blocky(&self) -> bool {
        let mut at = self.pos;
        while self.toks[at].text == "(" && self.toks[at].suffix == "~" {
            at += 1; // `$e`, which was given an `if`
            while self.toks[at].text == "#" && self.toks[at + 1].text == "[" {
                at = group_end(&self.toks, at + 1);
            }
        }
        match self.toks[at].text.as_str() {
            "if" | "match" | "while" | "loop" | "for" | "{" | "unsafe" => true,
            "const" => self.toks[at + 1].text == "{",
            _ => self.toks[at].kind == T::Life,
        }
    }

    // Is this a `mac! { .. }` that is a statement by itself? One goes on only with a `.` or a `?`.
    pub fn ends_with_braces(&self) -> bool {
        let is = |at: usize, s: &str| self.toks[at].kind == T::Punct && self.toks[at].text == s;
        let mut bang = self.pos;
        while self.toks[bang].kind == T::Ident && is(bang + 1, "::") || is(bang, "::") {
            bang += 1;
        }
        if self.toks[bang].kind != T::Ident || !is(bang + 1, "!") || !is(bang + 2, "{") {
            return false;
        }
        let end = group_end(&self.toks, bang + 2);
        !is(end, ".") && !is(end, "?")
    }

    // Steps over the `$e:expr` here. Is it an `if`, a `loop` or so, and nothing else?
    fn given_block(&mut self) -> bool {
        let start = self.pos;
        self.eat_given(&["expr"]);
        let end = std::mem::replace(&mut self.pos, start);
        while self.is("(") && is_hidden(&self.toks[self.pos]) {
            self.pos += 1;
        }
        let inside = self.pos;
        let past = std::mem::replace(&mut self.toks[inside].past, 0);
        self.attrs();
        let e = self.primary();
        self.toks[inside].past = past;
        let only = block_like(&e) && (self.pos == end || is_hidden(&self.toks[self.pos]));
        self.pos = end;
        only
    }

    pub fn stmt_expr(&mut self) -> Expr {
        self.stmt_at = self.pos;
        if self.dry && self.at_blocky() && given_as(&self.toks[self.pos]) == "expr" {
            // Is there more to it than an `if` or `loop`? Then it is an operand here.
            let e = self.mk(self.line(), ExprKind::Tuple(Vec::new()));
            if self.given_block() && !self.is(".") && !self.is("?") {
                return e;
            }
            let p = self.postfix(e);
            let lhs = self.binary_rest(p, 1);
            return self.expr_from(self.line(), lhs);
        }
        if self.at_blocky() {
            let whole = self.toks[self.pos].suffix != "~";
            let e = self.primary();
            if self.is(".") || self.is("?") || !whole && !block_like(&e) {
                let line = e.line;
                let p = self.postfix(e);
                let lhs = self.binary_rest(p, 1);
                return self.expr_from(line, lhs);
            }
            return e;
        }
        self.expr()
    }

    // ---- expressions ----

    pub fn expr(&mut self) -> Expr {
        let line = self.line();
        let first = self.here();
        let top = self.dry && self.pos == self.stmt_at;
        if first == ".." || first == "..=" {
            let incl = first == "..=";
            self.pos += 1;
            let hi = self.range_end(top);
            return self.mk(line, ExprKind::Range(None, hi, incl));
        }
        let lhs = self.binary(1);
        if top && (self.is("..") || self.is("..=")) {
            self.pos += 1;
            self.range_end(true);
            return lhs;
        }
        self.expr_from(line, lhs)
    }

    // What binds less than any operator: ranges and assignments.
    fn expr_from(&mut self, line: usize, lhs: Expr) -> Expr {
        let t = &self.toks[self.pos];
        if t.kind == T::Punct {
            // Mostly it is over here.
            if [")", ";", ",", "}", "{"].contains(&t.text.as_str()) {
                return lhs;
            }
            if t.text == ".." || t.text == "..=" {
                let incl = t.text == "..=";
                self.pos += 1;
                let hi = self.range_end(false);
                return self.mk(line, ExprKind::Range(Some(boxed(lhs)), hi, incl));
            }
            let op = t.text.clone();
            let compound = op.len() > 1 && op.ends_with('=') && binary_prec(&op[..op.len() - 1]) > 4;
            if op == "=" || compound {
                self.pos += 1;
                let rhs = self.expr();
                if op == "=" && takes_apart(&lhs, true, &self.mods, self.cur) {
                    return self.taken_apart(line, lhs, rhs);
                }
                let start = self.start_of(&lhs);
                let e = self.mk(line, ExprKind::Assign(op, boxed(lhs), boxed(rhs)));
                self.place_like(&e, start);
                return e;
            }
        }
        lhs
    }

    // `Point { x, .. } = p` is `{ let Point { x: new, .. } = p; x = new; }`.
    fn taken_apart(&mut self, line: usize, lhs: Expr, rhs: Expr) -> Expr {
        let mut to = Vec::new();
        let pat = self.assignee(lhs, &mut to);
        let mut stmts = vec![Stmt::Let(pat, None, Some(rhs), None)];
        for (name, place) in to {
            let new = Path { segs: vec![name.clone()], canon: vec![name], gens: Vec::new(), owner_gens: Vec::new(), owner: None };
            let new = self.mk(line, ExprKind::Path(new));
            stmts.push(Stmt::Expr(self.mk(line, ExprKind::Assign("=".to_string(), boxed(place), boxed(new)))));
        }
        self.mk(line, ExprKind::Block(Block { stmts, tail: None }))
    }

    fn assignee(&mut self, e: Expr, to: &mut Vec<(String, Expr)>) -> Pat {
        let line = e.line;
        let kind = match e.kind {
            ExprKind::Path(p) if p.segs[0] == "_" => PatKind::Wild,
            ExprKind::Path(p) if names_unit(&p, &self.mods, self.cur) => PatKind::Path(p),
            // `(..)`, a tuple of anything
            ExprKind::Range(None, None, false) if self.prog.starts.contains_key(&e.id) => PatKind::Wild,
            ExprKind::Range(None, None, false) => PatKind::Rest,
            ExprKind::Tuple(items) => PatKind::Tuple(items.into_iter().map(|x| self.assignee(x, to)).collect()),
            ExprKind::Array(items, _) => PatKind::Slice(items.into_iter().map(|x| self.assignee(x, to)).collect()),
            ExprKind::Call(f, items) if matches!(&f.kind, ExprKind::Path(_)) => {
                let ExprKind::Path(p) = f.kind else { unreachable!() };
                PatKind::TupleStruct(p.canon, items.into_iter().map(|x| self.assignee(x, to)).collect())
            }
            ExprKind::Struct(p, fields, _) => {
                let fields = fields.into_iter().map(|f| FieldPat { name: f.name, pat: self.assignee(f.value, to) }).collect();
                PatKind::Struct(p.canon, fields)
            }
            _ => {
                self.next_id += 1;
                let name = format!("new#a{}", self.next_id);
                to.push((name.clone(), e));
                PatKind::Bind(name, false, RefKind::Move, None)
            }
        };
        self.mkpat(line, kind)
    }

    // `top`: the range is a statement, and that one is over after `a..{ b }`.
    fn range_end(&mut self, top: bool) -> Option<Box<Expr>> {
        if self.dry && !self.may_begin("any") {
            return None;
        }
        let stop = self.is(")") || self.is("]") || self.is("}") || self.is(",") || self.is(";") || self.is("=>") || self.is("=") || self.is("?") || self.kind() == T::Eof;
        if stop || (self.is("{") && self.no_struct) {
            return None;
        }
        if top {
            self.stmt_at = self.pos;
        }
        if top && self.at_blocky() {
            let e = self.primary();
            if !self.is(".") && !self.is("?") {
                return Some(boxed(e));
            }
            let e = self.postfix(e);
            return Some(boxed(self.binary_rest(e, 1)));
        }
        Some(boxed(self.binary(1)))
    }

    fn binary(&mut self, min: usize) -> Expr {
        if self.dry && (self.is("..") || self.is("..=")) {
            return self.expr(); // no operator goes on from there: `a..(..) + 1`
        }
        let lhs = self.unary();
        self.binary_rest(lhs, min)
    }

    fn binary_rest(&mut self, first: Expr, min: usize) -> Expr {
        let mut lhs = first;
        loop {
            let t = &self.toks[self.pos];
            if t.kind == T::Ident && t.text == "as" {
                let line = self.line();
                self.pos += 1;
                let t = self.ty_of_cast();
                lhs = self.mk(line, ExprKind::Cast(boxed(lhs), t));
                continue;
            }
            if t.kind != T::Punct {
                break;
            }
            let prec = binary_prec(&t.text);
            if prec == 0 || prec < min {
                break;
            }
            let op = t.text.clone();
            let line = self.line();
            self.pos += 1;
            let rhs = self.binary(prec + 1);
            let start = self.start_of(&lhs);
            lhs = self.mk(line, ExprKind::Binary(op, boxed(lhs), boxed(rhs)));
            self.place_like(&lhs, start);
        }
        lhs
    }

    fn unary(&mut self) -> Expr {
        self.attrs(); // `#[allow(..)] x + 1`
        let line = self.line();
        let mut e = self.prefixed();
        while self.is("as") {
            self.pos += 1;
            let t = self.ty_of_cast();
            e = self.mk(line, ExprKind::Cast(boxed(e), t));
        }
        e
    }

    // Notes where an expression starts, or for a method call where the name is.
    fn place(&mut self, e: &Expr, at: usize) {
        let t = &self.toks[at];
        // Parentheses that nobody wrote are nowhere.
        if t.col > 0 || !self.prog.places.contains_key(&e.id) {
            self.prog.places.insert(e.id, (t.line, t.col));
        }
    }

    fn place_like(&mut self, e: &Expr, first: Option<(usize, usize)>) {
        if let Some(p) = first {
            self.prog.places.insert(e.id, p);
        }
    }

    fn start_of(&self, e: &Expr) -> Option<(usize, usize)> {
        if let Some(p) = self.prog.starts.get(&e.id) {
            return Some(*p);
        }
        // A method call is placed at its name, but starts with its receiver.
        match &e.kind {
            ExprKind::Method(x, _, _, _) | ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Try(x) | ExprKind::Await(x) | ExprKind::Call(x, _) => self.start_of(x),
            ExprKind::Cast(x, _) | ExprKind::Binary(_, x, _) => self.start_of(x),
            _ => self.prog.places.get(&e.id).copied(),
        }
    }

    pub fn prefixed(&mut self) -> Expr {
        let at = self.pos;
        let e = self.prefixed_expr();
        if !self.prog.places.contains_key(&e.id) {
            self.place(&e, at);
        }
        e
    }

    fn prefixed_expr(&mut self) -> Expr {
        let line = self.line();
        if self.kind() == T::Punct {
            let first = self.here();
            if first == "(" || first == "{" || first == "|" {
                return self.primary_after();
            }
            if first == "#" && self.dry {
                self.attrs();
                return self.prefixed();
            }
            if first == ".." || first == "..=" {
                return self.expr(); // `&..3`
            }
            if first == "&&" {
                self.split(self.pos, 1);
                self.pos += 1;
                let e = self.prefixed();
                return self.prefix(line, "&".to_string(), e);
            }
            if self.eat("&") {
                if self.is("raw") && (self.is_at(1, "const") || self.is_at(1, "mut")) {
                    self.pos += 1;
                    let op = format!("&raw {}", self.advance());
                    let e = self.prefixed();
                    return self.prefix(line, op, e);
                }
                let m = self.eat("mut");
                let e = self.prefixed();
                return self.prefix(line, if m { "&mut" } else { "&" }.to_string(), e);
            }
            if self.is("-") || self.is("!") || self.is("*") {
                let op = self.advance();
                let e = self.prefixed();
                return self.prefix(line, op, e);
            }
        }
        self.primary_after()
    }

    fn primary_after(&mut self) -> Expr {
        let at = self.pos;
        // To rustc's parser `!if a { b } [c]` is over at the brace where a statement starts, and in no other place.
        let starts = self.dry && self.stmt_at < at && (self.toks[at].text != "(" || is_hidden(&self.toks[at])) && self.toks[self.stmt_at..at].iter().all(|t| ["!", "-", "*", "&", "&&", "mut", "raw", "const"].contains(&t.text.as_str()));
        if starts && (given_as(&self.toks[at]) == "block" || given_as(&self.toks[at]) == "expr" && self.at_blocky() && self.given_block()) {
            self.pos = self.given_end(at);
            if self.is("(") || self.is("[") {
                return self.mk(self.line(), ExprKind::Tuple(Vec::new()));
            }
        }
        self.pos = at;
        let e = self.primary();
        if starts && block_like(&e) && (self.is("(") || self.is("[")) {
            return e;
        }
        // `(x.f())` is still blamed on the f, and a macro on itself.
        let own = matches!(&e.kind, ExprKind::Method(_, _, _, _) | ExprKind::Macro(_, _) | ExprKind::Index(_, _)) && self.toks[at].text == "(" && self.toks[at].suffix != "~" && self.prog.places.contains_key(&e.id);
        if !own {
            self.place(&e, at);
        }
        self.postfix(e)
    }

    // A closure where the program has the name of a function: `type_name` must not call it one.
    fn not_written(&mut self, line: usize, params: Vec<ParamDef>, body: Expr) -> Expr {
        let e = self.mk(line, ExprKind::Closure(params, boxed(body), false));
        if self.lives.fine {
            self.prog.not_written.insert(e.id);
        }
        e
    }

    fn prefix(&mut self, line: usize, op: String, e: Expr) -> Expr {
        if op.starts_with("&raw") {
            let place = self.mk(line, ExprKind::Ref(op == "&raw mut", boxed(e)));
            return self.mk(line, ExprKind::Cast(boxed(place), raw_to(con("_"), if op == "&raw mut" { "mut" } else { "const" })));
        }
        if op.starts_with('&') {
            return self.mk(line, ExprKind::Ref(op == "&mut", boxed(e)));
        }
        self.mk(line, ExprKind::Unary(op, boxed(e)))
    }

    fn args(&mut self, close: &str) -> Vec<Expr> {
        let saved = self.no_struct;
        self.no_struct = false;
        let mut out = Vec::new();
        let mut gone = 0;
        while !self.eat(close) {
            if self.attrs().off {
                self.skip_part(false);
                gone += 1;
                continue;
            }
            out.push(self.expr());
            if !self.is(close) {
                self.expect(",");
            }
        }
        self.no_struct = saved;
        self.skipped = gone;
        out
    }

    // `Deref::deref`, with a Deref that is not std's.
    fn own_trait_in(&self, p: &Path) -> bool {
        let n = p.canon.len();
        n > 1 && self.mods.traits.contains(&p.canon[..n - 1].join("::"))
    }

    fn methods_on(&mut self, line: usize, x: Expr, names: &[&str], mut args: Vec<Expr>) -> Expr {
        names.iter().fold(x, |x, name| {
            let e = self.mk(line, ExprKind::Method(boxed(x), name.to_string(), Vec::new(), std::mem::take(&mut args)));
            if !std_trait_of(name).is_empty() {
                self.prog.of_std.insert(e.id, std_trait_of(name));
            }
            if *name == "into_iter" {
                self.note_edition(e.id, 2024); // `x.into_iter()` was something else before, but not the call it stands for
            }
            e
        })
    }

    fn postfix(&mut self, first: Expr) -> Expr {
        let mut e = first;
        let mut dotted = false;
        loop {
            match self.toks[self.pos].text.as_str() {
                "?" | "(" | "[" | "." => {}
                _ if dotted => {}
                _ => return e,
            }
            let line = self.line();
            let start = self.start_of(&e);
            if self.eat("?") {
                e = self.mk(line, ExprKind::Try(boxed(e)));
            } else if self.toks[self.pos].suffix != "~" && self.eat("(") {
                let mut args = self.args(")");
                if let ExprKind::Path(p) = &e.kind {
                    // `vshrq_n_u8::<4>(x)`, which src/std/arch.rs has as `vshrq_n_u8(x, 4)`.
                    if !p.gens.is_empty() && p.canon[p.canon.len() - 1].starts_with("std::arch::") {
                        let p = p.clone();
                        for t in &p.gens {
                            args.push(match t {
                                Ty::Con(n, _) if n.starts_with("#?") => self.prog.lengths[n[2..].parse::<usize>().unwrap()].clone(),
                                Ty::Con(n, _) if n.starts_with('#') => self.mk(line, ExprKind::Int(n[1..].to_string(), String::new())),
                                Ty::Con(n, _) | Ty::Param(n) => {
                                    let path = self.path_of(vec![n.clone()], n.clone());
                                    self.mk(line, ExprKind::Path(path))
                                }
                                _ => die(line, "not a number for an instruction"),
                            });
                        }
                        e.kind = ExprKind::Path(Path { gens: Vec::new(), ..p });
                    }
                }
                // `Rc::pin(x)` is a new Rc in a Pin.
                if let (ExprKind::Path(p), 1) = (&e.kind, args.len()) {
                    if let [.., of, name] = &p.canon[..] {
                        if name == "pin" && (of == "Rc" || of == "Arc") && p.owner.is_none() && !self.prog.structs.iter().any(|s| s.name == *of) {
                            let mut to = p.clone();
                            for names in [&mut to.canon, &mut to.segs] {
                                names.pop();
                                names.push("new".to_string());
                            }
                            e.kind = ExprKind::Path(to);
                            let made = self.mk(line, ExprKind::Call(boxed(e), args));
                            args = vec![made];
                            let path = self.path_of(vec!["Pin".to_string(), "new_unchecked".to_string()], String::new());
                            e = self.mk(line, ExprKind::Path(path));
                        }
                    }
                }
                let same = match &e.kind {
                    ExprKind::Path(p) if p.canon == ["IntoIterator", "into_iter"] && p.owner.is_none() && args.len() == 1 && self.edition(self.pos - 1) > 2018 => &["into_iter"],
                    ExprKind::Path(p) if args.len() == 1 && !self.own_trait_in(p) => by_method(p),
                    ExprKind::Path(p) if args.len() == 2 && p.canon == ["pin", "Pin", "set"] && p.owner.is_none() => &["set"],
                    ExprKind::Closure(_, _, _) if args.len() == 1 && self.spelled.0 == e.id => self.spelled.1, // `(From::from)(x)`, as macros write it
                    _ => &[],
                };
                // `Into::<Email>::into(x)`: what x is made into is said by the path.
                let tries = match &e.kind {
                    ExprKind::Path(p) if (by_name(p, "Into", "into") && !p.owner_gens.is_empty() || by_name(p, "TryInto", "try_into")) && args.len() == 1 && !self.own_trait_in(p) => {
                        Some((p.canon[p.canon.len() - 1].clone(), p.owner_gens.first().cloned()))
                    }
                    _ => None,
                };
                // `Index::index(&**self, i)` is `&(**self)[i]`.
                let index = args.len() == 2 && matches!(&e.kind, ExprKind::Path(p) if p.owner.is_none() && !self.own_trait_in(p) && (by_name(p, "Index", "index") || by_name(p, "IndexMut", "index_mut")));
                let index_mut = index && matches!(&e.kind, ExprKind::Path(p) if by_name(p, "IndexMut", "index_mut"));
                let on = match &e.kind {
                    ExprKind::Path(p) if args.len() == 1 && by_name(p, "IntoIterator", "into_iter") && !self.own_trait_in(p) => p.owner.clone(),
                    _ => None,
                };
                e = if let Some(to) = on {
                    // `<&[u8] as IntoIterator>::into_iter(&list)`: the method, of what x becomes by being given for a `&[u8]`.
                    let refers = matches!(&to, Ty::Ref(_) | Ty::RefMut(_));
                    let mut x = args.remove(0);
                    if refers {
                        x = self.mk(line, ExprKind::Cast(boxed(x), to.clone()));
                    }
                    let made = self.methods_on(line, x, &["into_iter"], Vec::new());
                    if !refers {
                        self.prog.called_on.insert(made.id, to);
                    }
                    made
                } else if index {
                    let at = args.remove(1);
                    let part = self.mk(line, ExprKind::Index(boxed(args.remove(0)), boxed(at)));
                    self.mk(line, ExprKind::Ref(index_mut, boxed(part)))
                } else if let Some((name, to)) = tries {
                    let fails = name == "try_into";
                    let made = self.methods_on(line, args.remove(0), &[name.as_str()], Vec::new());
                    match to {
                        None => made,
                        Some(to) => {
                            let ty = if fails { Ty::Con("Result".to_string(), vec![to, con("_")]) } else { to };
                            let name = "made#0".to_string();
                            let pat = self.mkpat(line, PatKind::Bind(name.clone(), false, RefKind::Move, None));
                            let p = Path { segs: vec![name.clone()], canon: vec![name], gens: Vec::new(), owner_gens: Vec::new(), owner: None };
                            let tail = self.mk(line, ExprKind::Path(p));
                            self.mk(line, ExprKind::Block(Block { stmts: vec![Stmt::Let(pat, Some(ty), Some(made), None)], tail: Some(boxed(tail)) }))
                        }
                    }
                } else if same.is_empty() {
                    self.mk(line, ExprKind::Call(boxed(e), args))
                } else {
                    let first = args.remove(0);
                    self.methods_on(line, first, same, args)
                };
                self.place_like(&e, start);
            } else if self.is("[") {
                let bracket = self.pos;
                self.pos += 1;
                let saved = self.no_struct;
                self.no_struct = false;
                let i = self.expr();
                self.no_struct = saved;
                self.expect("]");
                e = self.mk(line, ExprKind::Index(boxed(e), boxed(i)));
                self.place(&e, bracket);
            } else if std::mem::take(&mut dotted) || self.eat(".") {
                if self.kind() == T::Int {
                    let n = self.advance();
                    e = self.mk(line, ExprKind::Field(boxed(e), format!("_{}", n)));
                    continue;
                }
                if self.kind() == T::Float {
                    let open = self.toks[self.pos].raw.ends_with('.'); // the `0.` of `x.0. y`
                    let n = self.advance();
                    for part in n.split('.').take(if open { 1 } else { 2 }) {
                        e = self.mk(line, ExprKind::Field(boxed(e), format!("_{}", part)));
                    }
                    dotted = open;
                    continue;
                }
                let named = self.pos;
                let name = self.ident();
                // (`g.await(4)` calls what came out. In the Rust of 2015 it is a method.)
                if name == "await" && (!self.is("(") || self.edition(named) >= 2018) {
                    e = self.mk(line, ExprKind::Await(boxed(e)));
                    continue;
                }
                let mut gens = Vec::new();
                if self.dry && self.is("::") && !self.at_lt(1) {
                    if !self.is_at(1, "(") {
                        return self.mk(line, ExprKind::Field(boxed(e), name)); // over in front of it
                    }
                    self.pos += 1;
                    self.fn_ty();
                } else if self.eat("::") {
                    gens = self.generic_args();
                }
                if self.eat("(") {
                    let args = self.args(")");
                    let mut traits = if name == "fmt" { self.mods.fmt_traits(self.cur) } else { Vec::new() };
                    if name == "fmt" && FMT_TRAITS.contains(&self.impl_trait.as_str()) {
                        traits.push(self.impl_trait.clone()); // the trait being implemented is in scope
                    }
                    let by_value = name == "into_iter";
                    e = self.mk(line, ExprKind::Method(boxed(e), name, gens, args));
                    if by_value {
                        self.note_edition(e.id, self.edition(named));
                    }
                    if self.mods.list[self.cur].is_block {
                        self.prog.trait_blocks.insert(e.id, self.cur);
                    }
                    self.place(&e, named);
                    if !traits.is_empty() {
                        self.prog.fmt_scopes.insert(e.id, traits);
                    }
                } else {
                    e = self.mk(line, ExprKind::Field(boxed(e), named_field(name)));
                }
            } else {
                break;
            }
        }
        e
    }

    fn cond(&mut self) -> Expr {
        let saved = self.no_struct;
        self.no_struct = true;
        let e = self.expr();
        self.no_struct = saved;
        e
    }

    fn if_expr(&mut self) -> Expr {
        let line = self.line();
        let start = self.pos;
        self.expect("if");
        let c = self.cond();
        let then = self.block();
        let mut els = None;
        if self.eat("else") {
            if self.is("if") {
                els = Some(boxed(self.if_expr()));
            } else {
                let b = self.block();
                els = Some(boxed(self.mk(line, ExprKind::Block(b))));
            }
        }
        let e = self.mk(line, ExprKind::If(boxed(c), then, els));
        self.note_edition(e.id, self.edition_from(start, self.pos - 1));
        e
    }

    fn jump_value(&mut self) -> Option<Box<Expr>> {
        if self.dry && !self.may_begin("any") {
            return None;
        }
        let ends = self.is(";") || self.is("}") || self.is(",") || self.is(")") || self.is("]") || self.is("=>") || self.is("else");
        if ends || self.no_struct && self.is("{") || self.kind() == T::Eof {
            return None;
        }
        Some(boxed(self.expr()))
    }

    // `start` is its first word, which may be `move`.
    fn closure(&mut self, line: usize, is_move: bool, start: usize) -> Expr {
        self.closures += 1;
        let written = self.closure_starts();
        let mut params = Vec::new();
        if !self.eat("||") {
            self.expect("|");
            while !self.eat("|") {
                if self.is("||") {
                    self.split(self.pos, 1); // `|x||y| x + y`
                    continue;
                }
                let off = self.attrs().off;
                let pat = self.pat_one();
                let ty = if self.eat(":") { Some(self.ty()) } else { None };
                if !off {
                    params.push(ParamDef { pat, ty });
                }
                self.eat(",");
            }
        }
        if self.eat("->") {
            // With a type, the body is just the block: `|| -> T { .. }()` calls the closure.
            let ret = self.ty();
            let block_line = self.line();
            let here = format!("{}::{{{{closure}}}}", self.mods.here);
            let here = std::mem::replace(&mut self.mods.here, here);
            let first = self.pos;
            let b = self.block();
            self.mods.here = here;
            let body = self.mk(block_line, ExprKind::Block(b));
            self.prog.closure_rets.insert(body.id, ret);
            let e = self.mk(line, ExprKind::Closure(params, boxed(body), is_move));
            self.note_edition(e.id, self.edition_with(start, first, self.pos - 1));
            self.closure_ends(written, e.id);
            return e;
        }
        let here = format!("{}::{{{{closure}}}}", self.mods.here);
        let here = std::mem::replace(&mut self.mods.here, here);
        let first = self.pos;
        let body = self.expr();
        self.mods.here = here;
        let e = self.mk(line, ExprKind::Closure(params, boxed(body), is_move));
        self.note_edition(e.id, self.edition_with(start, first, self.pos - 1));
        self.closure_ends(written, e.id);
        e
    }

    pub fn primary(&mut self) -> Expr {
        let line = self.line();
        if self.dry && self.eat_given(&["expr", "number", "literal", "block"]) {
            return self.mk(line, ExprKind::Tuple(Vec::new()));
        }
        let kind = self.kind();
        if kind == T::Int {
            let suffix = self.toks[self.pos].suffix.clone();
            let quoted = self.toks[self.pos].raw.starts_with('b');
            let text = self.advance();
            let e = self.mk(line, ExprKind::Int(text, suffix));
            if quoted {
                self.byte = e.id;
            }
            return e;
        }
        if kind == T::Float {
            let suffix = self.toks[self.pos].suffix.clone();
            let text = self.advance() + &suffix;
            return self.mk(line, ExprKind::Float(text));
        }
        if kind == T::Str {
            if self.toks[self.pos].suffix == "c" {
                let mut items = Vec::new();
                for b in self.advance().chars().chain(['\0']) {
                    items.push(self.mk(line, ExprKind::Int((b as u32).to_string(), "u8".to_string())));
                }
                let list = self.mk(line, ExprKind::Array(items, false));
                let list = self.mk(line, ExprKind::Ref(false, boxed(list)));
                let name = vec!["std::CStr".to_string(), "literal".to_string()];
                let path = Path { segs: name.clone(), canon: name, gens: Vec::new(), owner_gens: Vec::new(), owner: None };
                let f = self.mk(line, ExprKind::Path(path));
                return self.mk(line, ExprKind::Call(boxed(f), vec![list]));
            }
            if self.toks[self.pos].suffix == "b" {
                let text = self.advance();
                let mut bytes = Vec::new();
                for c in text.chars() {
                    bytes.push(self.mk(line, ExprKind::Int((c as u32).to_string(), "u8".to_string())));
                }
                let array = self.mk(line, ExprKind::Array(bytes, false));
                return self.mk(line, ExprKind::Ref(false, boxed(array)));
            }
            let text = self.advance();
            return self.mk(line, ExprKind::Str(text));
        }
        if kind == T::Char {
            let c = self.advance().chars().next().unwrap();
            return self.mk(line, ExprKind::Char(c));
        }
        if kind != T::Life {
            return self.primary_in(String::new());
        }
        // The `'a` of a macro and that of whoever calls it are two labels.
        let t = &self.toks[self.pos];
        let label = if t.mark > 0 { format!("{}_m{}", t.text, t.mark) } else { t.text.clone() };
        self.pos += 1;
        self.expect(":");
        let mut name = label.clone();
        while self.labels.iter().any(|(_, n)| *n == name) {
            name.push_str("_in");
        }
        self.labels.push((label, name.clone()));
        let e = self.primary_in(name.replace("r#", "")); // `'struct` is no label of anybody
        self.labels.pop();
        e
    }

    fn target(&mut self) -> String {
        if self.kind() != T::Life {
            return String::new();
        }
        let own = format!("{}_m{}", self.toks[self.pos].text, self.toks[self.pos].mark);
        let text = self.advance();
        let find = |label: &String| self.labels.iter().rev().find(|(l, _)| l == label).map(|(_, name)| name.replace("r#", ""));
        find(&own).or_else(|| find(&text)).unwrap_or(text)
    }

    fn primary_in(&mut self, label: String) -> Expr {
        let line = self.line();
        let kind = self.kind();
        // Mostly it is just a name, and none of what follows here.
        if kind == T::Ident && !self.is_at(1, "{") {
            match self.toks[self.pos].text.as_str() {
                "async" | "move" | "if" | "let" | "match" | "while" | "const" | "loop" | "for" | "break" | "continue" | "return" | "true" | "false" => {}
                _ => return self.path_expr(line),
            }
        }
        if self.is("(") {
            let start = (self.toks[self.pos].line, self.toks[self.pos].col);
            let given = is_hidden(&self.toks[self.pos]); // the comma of an `$e:expr` says nothing, see Parser::echo
            self.pos += 1;
            let mut items = self.args(")");
            // What a `#[cfg]` took out still made it a tuple.
            let comma = self.toks[self.pos - 2].text == "," && !given || self.skipped > 0;
            if items.len() == 1 && !comma {
                // Parentheses that nobody wrote are nowhere.
                if start.1 > 0 {
                    self.prog.starts.insert(items[0].id, start);
                }
                return items.remove(0);
            }
            return self.mk(line, ExprKind::Tuple(items));
        }
        if self.eat("[") {
            return self.array(line, false, "]");
        }
        let mut constant = false;
        if self.is_at(1, "{") {
            let dares = self.eat("unsafe");
            self.prog.dares |= dares && !is_lib_line(line);
            constant = !dares && self.eat("const");
        }
        if self.is("async") {
            let start = self.pos;
            self.pos += 1;
            let is_move = self.eat("move");
            if self.is("|") || self.is("||") {
                let mut c = self.closure(line, is_move, start);
                if let ExprKind::Closure(ps, body, m) = &c.kind {
                    let inner = Block { stmts: Vec::new(), tail: Some(body.clone()) };
                    let from = self.start_of(body);
                    let fut = self.mk(line, ExprKind::Async(inner, Takes::Params));
                    self.place_like(&fut, from);
                    if let Some(at) = self.written.iter().rposition(|w| w.id == c.id) {
                        let inside = self.written[at].inside;
                        self.written[at].inside += 1;
                        self.written.insert(at + 1, Written { id: fut.id, inside, calls: Vec::new() });
                    }
                    c.kind = ExprKind::Closure(ps.clone(), boxed(fut), *m);
                }
                return c;
            }
            self.closures += 1;
            let written = self.closure_starts();
            let b = self.block();
            let e = self.mk(line, ExprKind::Async(b, if is_move { Takes::All } else { Takes::UsedUp }));
            self.closure_ends(written, e.id);
            self.note_edition(e.id, self.edition_from(start, self.pos - 1));
            return e;
        }
        if self.is("{") && !label.is_empty() {
            let b = self.block();
            return self.mk(line, ExprKind::Labeled(label, b));
        }
        if self.is("{") {
            let b = self.block();
            let e = self.mk(line, ExprKind::Block(b));
            if constant {
                self.prog.const_blocks.insert(e.id);
            }
            return e;
        }
        if self.is("|") || self.is("||") {
            return self.closure(line, false, self.pos);
        }
        if self.is("move") {
            self.pos += 1;
            return self.closure(line, true, self.pos - 1);
        }
        if self.is("if") {
            return self.if_expr();
        }
        if self.eat("let") {
            let p = self.pat();
            self.expect("=");
            let e = self.binary(4);
            return self.mk(line, ExprKind::Let(p, boxed(e)));
        }
        if self.eat("match") {
            let subject = self.cond();
            self.expect("{");
            let mut arms = Vec::new();
            while !self.eat("}") {
                let attrs = self.attrs();
                if attrs.off {
                    while !self.eat("=>") {
                        if self.is("(") || self.is("[") || self.is("{") { self.skip_group() } else { self.pos += 1 }
                    }
                    if self.at_blocky() {
                        // Nothing needs to separate this from the next arm.
                        let (was_dry, lengths) = (std::mem::replace(&mut self.dry, true), self.prog.lengths.len());
                        self.stmt_expr();
                        self.dry = was_dry;
                        self.prog.lengths.truncate(lengths);
                        self.eat(",");
                    } else {
                        self.skip_part(false);
                    }
                    continue;
                }
                let pat = self.pat();
                let guard = if self.eat("if") { Some(self.expr()) } else { None };
                if self.dry && (self.eat(",") || self.is("}")) {
                    continue; // rustc's parser takes `match x { ! }`, and any other pattern there
                }
                self.expect("=>");
                let body = self.stmt_expr();
                self.eat(",");
                arms.push(Arm { pat, guard, body });
            }
            return self.mk(line, ExprKind::Match(boxed(subject), arms));
        }
        if self.eat("while") {
            let c = self.cond();
            let b = self.block();
            return self.mk(line, ExprKind::While(label, boxed(c), b));
        }
        if self.is("const") && self.is_at(1, "{") {
            self.pos += 1;
        }
        if self.eat("loop") {
            let b = self.block();
            return self.mk(line, ExprKind::Loop(label, b));
        }
        if self.eat("for") {
            let p = self.pat();
            self.expect("in");
            // Where the items come from is not in the loop yet, nor under its label.
            let own = if label.is_empty() { None } else { self.labels.pop() };
            let it = self.cond();
            self.labels.extend(own);
            let b = self.block();
            return self.mk(line, ExprKind::For(label, p, boxed(it), b));
        }
        if self.eat("break") {
            let target = self.target();
            let v = self.jump_value();
            return self.mk(line, ExprKind::Break(target, v));
        }
        if self.eat("continue") {
            let target = self.target();
            return self.mk(line, ExprKind::Continue(target));
        }
        if self.eat("return") {
            let v = if self.is("{") { Some(boxed(self.expr())) } else { self.jump_value() }; // also in `while return {} {}`
            return self.mk(line, ExprKind::Return(v));
        }
        if self.eat("true") {
            return self.mk(line, ExprKind::Bool(true));
        }
        if self.eat("false") {
            return self.mk(line, ExprKind::Bool(false));
        }
        self.path_expr(line)
    }

    fn array(&mut self, line: usize, is_vec: bool, close: &str) -> Expr {
        if self.eat(close) {
            return self.mk(line, ExprKind::Array(Vec::new(), is_vec));
        }
        if self.is("#") {
            let items = self.args(close);
            return self.mk(line, ExprKind::Array(items, is_vec));
        }
        let saved = self.no_struct;
        self.no_struct = false;
        let first = self.expr();
        if self.eat(";") {
            let around = self.around_blank();
            self.pos += around;
            let n = self.expr();
            (0..around).for_each(|_| self.expect(")"));
            self.expect(close);
            self.no_struct = saved;
            return self.mk(line, ExprKind::Repeat(boxed(first), boxed(n), is_vec));
        }
        self.eat(",");
        let mut items = vec![first];
        let rest = self.args(close);
        items.extend(rest);
        self.no_struct = saved;
        self.mk(line, ExprKind::Array(items, is_vec))
    }

    // An operator's trait method, called or handed on as a function.
    fn operator(&mut self, line: usize, op: &str) -> Expr {
        let unary = op == "neg" || op == "!";
        let mut args = Vec::new();
        let mut params = Vec::new();
        if self.eat("(") {
            args = self.args(")");
        } else {
            self.closures += 1;
            for name in ["a", "b"].iter().take(if unary { 1 } else { 2 }) {
                self.marks += 1;
                let local = format!("{}#{}", name, self.marks);
                let pat = self.mkpat(line, PatKind::Bind(local.clone(), false, RefKind::Move, None));
                params.push(ParamDef { pat, ty: None });
                let path = Path { segs: vec![local.clone()], canon: vec![local], gens: Vec::new(), owner_gens: Vec::new(), owner: None };
                args.push(self.mk(line, ExprKind::Path(path)));
            }
        }
        let b = if unary { None } else { args.pop() };
        let a = match args.pop() {
            Some(a) => a,
            None => die(line, "this operator needs its operands"),
        };
        let kind = match b {
            None => ExprKind::Unary(if op == "neg" { "-" } else { "!" }.to_string(), boxed(a)),
            Some(b) if op.ends_with('=') && !["==", "!=", "<=", ">="].contains(&op) => {
                let place = self.mk(line, ExprKind::Unary("*".to_string(), boxed(a)));
                ExprKind::Assign(op.to_string(), boxed(place), boxed(b))
            }
            Some(b) => ExprKind::Binary(op.to_string(), boxed(a), boxed(b)),
        };
        let body = self.mk(line, kind);
        if params.is_empty() { body } else { self.not_written(line, params, body) }
    }

    // `From::from(x)` is `x.into()`, `Sum::sum(it)` is `it.sum()`.
    fn turned_round(&self, path: &mut Path) {
        let n = path.canon.len();
        for (from, to, short, long) in [("From", "Into", "from", "into"), ("TryFrom", "TryInto", "try_from", "try_into"), ("Sum", "Iterator", "sum", "sum"), ("Product", "Iterator", "product", "product")] {
            if path.canon[n - 2] == from && path.canon[n - 1] == short && !self.own_trait_in(path) {
                path.canon = vec![to.to_string(), long.to_string()];
                path.segs = path.canon.clone();
            }
        }
    }

    // A function of one of std's traits that is not called here, as a closure that calls the methods it stands for.
    fn as_methods(&mut self, line: usize, path: &mut Path) -> Option<Expr> {
        let same = if self.own_trait_in(path) { &[] } else { by_method(path) };
        // (What `ToOwned::to_owned` makes depends on what it is given, which may only show later: see `Pending::Spelled`.)
        if !same.is_empty() && same != ["to_owned"] && (!self.is("(") || !path.gens.is_empty()) {
            // `.map(Deref::deref)`, and `Sum::sum::<I>`, which says what it takes
            let ty = path.gens.pop();
            let pat = self.mkpat(line, PatKind::Bind("x".to_string(), false, RefKind::Move, None));
            let p = self.path_of(vec!["x".to_string()], "x".to_string());
            let x = self.mk(line, ExprKind::Path(p));
            let body = self.methods_on(line, x, same, Vec::new());
            self.closures += 1;
            let typed = ty.is_some();
            let made = self.not_written(line, vec![ParamDef { pat, ty }], body);
            self.spelled = if typed { (0, &[]) } else { (made.id, same) };
            return Some(made);
        }
        None
    }

    fn path_expr(&mut self, line: usize) -> Expr {
        if self.eat_lt() {
            let owner = self.ty();
            let mut of = "<>".to_string();
            let mut owner_gens = Vec::new();
            if self.eat("as") {
                if let Ty::Con(n, args) = self.ty_or_trait() {
                    of = n;
                    owner_gens = args;
                }
            }
            if self.dry {
                self.expect_gt();
                self.expect("::");
                self.past_name();
                return self.mk(line, ExprKind::Tuple(Vec::new()));
            }
            self.expect_gt();
            self.expect("::");
            let mut name = self.ident();
            let mut owner = owner;
            let mut gens = Vec::new();
            while self.is("::") {
                let of_type = self.at_lt(1);
                if of_type {
                    self.pos += 1;
                    gens = self.generic_args();
                    if !self.is("::") {
                        break; // `<T as Trait>::method::<u8>`
                    }
                }
                // `<T as Trait>::Item::new`, `<T as Trait>::Items::<u8>::new`
                let tr = if of == "<>" { None } else { Some(Box::new(Ty::Con(of, owner_gens))) };
                owner = Ty::Proj(Box::new(owner), name, tr);
                if of_type {
                    owner = with_args(owner, std::mem::take(&mut gens));
                }
                self.pos += 1;
                name = self.ident();
                of = "<>".to_string();
                owner_gens = Vec::new();
            }
            if let Some(op) = operator_of(&of, &name) {
                return self.operator(line, op);
            }
            if name == "from" && matches!(&owner, Ty::Con(n, _) if n == "tuple") && self.eat("(") {
                // `<(i32, i32)>::from([1, 2])` is `{ let to: (i32, i32) = [1, 2].into(); to }`.
                let x = self.args(")").remove(0);
                let made = self.methods_on(line, x, &["into"], Vec::new());
                let pat = self.mkpat(line, PatKind::Bind("to".to_string(), false, RefKind::Move, None));
                let to = self.path_of(vec!["to".to_string()], "to".to_string());
                let to = self.mk(line, ExprKind::Path(to));
                return self.mk(line, ExprKind::Block(Block { stmts: vec![Stmt::Let(pat, Some(owner), Some(made), None)], tail: Some(boxed(to)) }));
            }
            if let (Ty::Con(n, args), "<>") = (&owner, of.as_str()) {
                // `<Shape>::Round` is `Shape::Round`.
                if n.starts_with(|c: char| c.is_uppercase()) && !["Vec", "Array", "Iter"].contains(&n.as_str()) && (name.starts_with(|c: char| c.is_uppercase()) || ["Box", "Rc", "Arc", "Cow"].contains(&n.as_str())) {
                    let segs = vec![n.clone(), name];
                    return self.mk(line, ExprKind::Path(Path { segs: segs.clone(), canon: segs, gens, owner_gens: args.clone(), owner: None }));
                }
            }
            if ["downcast_mut", "is"].contains(&name.as_str()) && matches!(&owner, Ty::Con(n, _) if n == "dyn Any") && self.eat("(") {
                // `<dyn Any>::downcast_mut::<T>(&mut x)`: x becomes the object right here.
                let x = self.args(")").remove(0);
                let to = if name == "is" { Ty::Ref(Box::new(owner)) } else { Ty::RefMut(Box::new(owner)) };
                let object = self.mk(line, ExprKind::Cast(boxed(x), to));
                return self.mk(line, ExprKind::Method(boxed(object), name, gens, Vec::new()));
            }
            if matches!(&owner, Ty::Proj(_, _, _)) && of == "<>" && self.mods.variants.values().any(|v| v.contains(&name)) {
                // `<Enum as Trait>::Item::Round` goes by an alias that nobody wrote.
                let alias = format!("Item#{}", self.next_id);
                self.prog.aliases.push(AliasDef { name: alias.clone(), generics: Vec::new(), lives: Vec::new(), ty: owner });
                let segs = vec![alias, name];
                return self.mk(line, ExprKind::Path(Path { segs: segs.clone(), canon: segs, gens, owner_gens, owner: None }));
            }
            let segs = vec![of, name];
            if owner == con("_") && segs[0] != "<>" {
                // `<_ as Trait>::f` is `Trait::f`.
                if owner_gens.iter().all(|t| *t == con("_")) {
                    owner_gens.clear();
                }
                let mut path = Path { segs: segs.clone(), canon: segs, gens, owner_gens, owner: None };
                if path.gens.is_empty() && path.owner_gens.is_empty() {
                    self.turned_round(&mut path);
                }
                return self.as_methods(line, &mut path).unwrap_or_else(|| self.mk(line, ExprKind::Path(path)));
            }
            let path = Path { segs: segs.clone(), canon: segs, gens, owner_gens, owner: Some(owner) };
            self.note_block(&path);
            return self.mk(line, ExprKind::Path(path));
        }
        if self.dry {
            self.past_path_expr();
            return self.mk(line, ExprKind::Tuple(Vec::new()));
        }
        if let Some((id, at)) = self.macro_at(self.pos) {
            self.pos = at + 1;
            return if self.expand(id, true) { self.primary() } else { self.mk(line, ExprKind::Tuple(Vec::new())) };
        }
        let mut segs = Vec::new();
        if self.is("::") {
            segs.push(self.mods.root_for(&self.toks[self.pos]));
            self.pos += 1;
        }
        let local = self.hygienic(self.pos);
        segs.push(self.ident());
        let mut gens = Vec::new();
        let mut owner_gens = Vec::new();
        while self.is("::") {
            self.pos += 1;
            if self.at_lt(0) {
                self.vague = String::new();
                gens = self.generic_args();
                let last = segs[segs.len() - 1].as_str();
                if !self.vague.is_empty() && (last == "type_name" || (last == "of" && segs.contains(&"TypeId".to_string()))) {
                    die(line, &format!("Flame Fusion forgets the `{}` in this type, so it cannot say what rustc calls it", self.vague));
                }
            } else {
                let s = self.ident();
                segs.push(s);
                owner_gens = gens;
                gens = Vec::new();
            }
        }
        if self.is("!") && !self.is_at(1, "=") {
            self.pos += 1;
            let name = segs[segs.len() - 1].clone();
            let name = self.mods.std_macro(self.cur, &segs).unwrap_or(name);
            if self.dry {
                self.pos = group_end(&self.toks, self.pos);
                return self.mk(line, ExprKind::Tuple(Vec::new()));
            }
            // Where the path to the macro starts: `std::column!()`
            self.call.col = self.toks[self.pos - 2 * segs.len()].col;
            let at = (self.toks[self.pos - 2 * segs.len()].line, self.call.col);
            let was = std::mem::replace(&mut self.mods.in_call, true);
            let made = self.macro_expr(line, &name);
            self.mods.in_call = was;
            if !(name.starts_with("assert") || name.starts_with("debug_assert")) || self.is(";") || self.is("}") || self.kind_at(0) == T::Eof {
                return made;
            }
            // What these make on the way is gone before the statement around them is over.
            self.prog.places.insert(made.id, at);
            return self.mk(line, ExprKind::Block(Block { stmts: vec![Stmt::Expr(made)], tail: None }));
        }
        if segs.len() == 3 && (segs[0].starts_with(|c: char| c.is_uppercase()) || self.params.contains(&segs[0])) {
            // `Self::Item::new()`
            let name = segs.pop().unwrap();
            let of = segs.pop().unwrap();
            let base = con(&self.canon(&segs)[0]);
            let owner = self.projected(base, of);
            let segs = vec!["<>".to_string(), name];
            return self.mk(line, ExprKind::Path(Path { segs: segs.clone(), canon: segs, gens, owner_gens: Vec::new(), owner: Some(owner) }));
        }
        let written = segs.clone();
        let mut path = self.path_of(segs, local);
        if path.canon.len() > 1 {
            // Std's own traits by name: `Add::add(a, b)` is `a + b`, `From::from(x)` is `x.into()`, `Sum::sum(it)` is `it.sum()`.
            let n = path.canon.len();
            if let (Some(op), false) = (operator_of(&path.canon[n - 2], &path.canon[n - 1]), self.own_trait_in(&path)) {
                return self.operator(line, op);
            }
            if gens.is_empty() {
                self.turned_round(&mut path);
            }
        }
        path.gens = gens;
        path.owner_gens = owner_gens;
        let n = path.canon.len();
        if n > 2 && path.canon[n - 1] == "default" {
            // `RepeatN::<u8>::default()`: here that is an iterator like any other.
            let open = vec![con("_"), con("_")];
            let owner = iter_ty(&path.canon[n - 3], &path.canon[n - 2], if path.owner_gens.is_empty() { &open } else { &path.owner_gens });
            if owner.is_some() {
                let segs = vec!["<>".to_string(), "default".to_string()];
                return self.mk(line, ExprKind::Path(Path { segs: segs.clone(), canon: segs, gens: Vec::new(), owner_gens: Vec::new(), owner }));
            }
        }
        if n > 1 && path.canon[n - 2] == "Box" && path.canon[n - 1] == "new" && !self.is("(") {
            // As a function to pass on: `|x| Box::new(x)`.
            let f = self.mk(line, ExprKind::Path(path));
            let pat = self.mkpat(line, PatKind::Bind("x".to_string(), false, RefKind::Move, None));
            let p = self.path_of(vec!["x".to_string()], "x".to_string());
            let x = self.mk(line, ExprKind::Path(p));
            let body = self.mk(line, ExprKind::Call(boxed(f), vec![x]));
            self.closures += 1;
            return self.not_written(line, vec![ParamDef { pat, ty: None }], body);
        }
        if let Some(made) = self.as_methods(line, &mut path) {
            return made;
        }
        // `string { len: 3 }`: a lowercase name can be a struct too, and nothing else has a `{` behind it.
        if self.is("{") && !self.no_struct {
            path.canon = self.canon(&written); // a type here, whatever constant shares its name
            self.pos += 1;
            let mut fields = Vec::new();
            let mut base = None;
            while !self.eat("}") {
                if self.attrs().off {
                    self.skip_part(false);
                    continue;
                }
                if self.eat("..") {
                    // With nothing after it, this is `S { a, .. } = s`.
                    base = Some(boxed(if self.is("}") { self.mk(line, ExprKind::Range(None, None, false)) } else { self.expr() }));
                    continue;
                }
                let fline = self.line();
                let flocal = self.hygienic(self.pos);
                let written = self.toks[self.pos].text.clone();
                let name = if self.kind() == T::Int { format!("_{}", self.advance()) } else { self.field_name() };
                let value = if self.eat(":") {
                    self.expr()
                } else {
                    let p = self.path_of(vec![written], flocal);
                    self.mk(fline, ExprKind::Path(p))
                };
                fields.push(FieldInit { name, value });
                self.eat(",");
            }
            let mut path = path;
            if let ([of, name], None) = (path.canon.as_slice(), &path.owner) {
                if of == "Self" || self.params.contains(of) {
                    path.owner = Some(self.projected(con(of), name.clone()));
                }
            }
            return self.mk(line, ExprKind::Struct(path, fields, base));
        }
        self.note_block(&path);
        self.mk(line, ExprKind::Path(path))
    }

    // Before the expression or pattern is made that this path is: which traits it can mean goes by where it is.
    fn note_block(&mut self, path: &Path) {
        if path.canon.len() > 1 && (self.mods.list[self.cur].is_block || !path.canon[path.canon.len() - 1].contains(|c: char| c.is_lowercase())) {
            self.prog.trait_blocks.insert(self.next_id, self.cur);
        }
    }

    // ---- macros ----

    // What `read` makes of arguments of a macro, and their tokens before the macros among them were replaced.
    fn as_written<R>(&mut self, read: impl FnOnce(&mut Parser) -> R) -> (R, Vec<Tok>) {
        let (from, before) = (self.pos, self.toks.len());
        let mut end = from;
        while !(self.toks[end].kind == T::Punct && [")", "]", "}"].contains(&self.toks[end].text.as_str())) {
            end = if self.toks[end].kind == T::Punct && ["(", "[", "{"].contains(&self.toks[end].text.as_str()) { group_end(&self.toks, end) } else { end + 1 };
        }
        let mut written = self.toks[from..end].to_vec();
        let made = read(self);
        let end = before - (self.toks.len() - self.pos);
        written.truncate(end - from);
        (made, written)
    }

    // Puts `body` where the tokens up to `end` are.
    fn splice(&mut self, end: usize, body: Vec<Tok>, whole: bool) {
        self.plain = false;
        let line = self.line();
        let tail = self.toks.split_off(end);
        self.toks.truncate(self.pos);
        if whole {
            self.toks.push(hidden("(", line));
        }
        self.toks.extend(body);
        if whole {
            self.toks.push(hidden(")", line));
        }
        self.toks.extend(tail);
    }

    // Here is a whole `cfg_select! { .. }`, up to `end`: what it chooses takes its place.
    fn cfg_selected(&mut self, end: usize) {
        let from = self.pos;
        self.pos += 2;
        let body = self.cfg_select(self.line());
        self.pos = from;
        self.splice(end, body, false);
    }

    // The parser sits on the opening bracket of `cfg_select! { predicate => body, .. }`.
    pub fn cfg_select(&mut self, line: usize) -> Vec<Tok> {
        let end = group_end(&self.toks, self.pos) - 1;
        let mut i = self.pos + 1;
        while i < end {
            let from = i;
            while i < end && self.toks[i].text != "=>" {
                i += 1;
            }
            let test = self.toks[from..i].to_vec();
            let on = test[0].text == "_" || cfg_true(&test, &self.mods.crates[self.mods.krate].cfgs);
            i += 1;
            let start = i;
            let braces = self.toks[i].text == "{" && self.toks[i].kind == T::Punct;
            while i < end && (i == start || !braces) && !(self.toks[i].text == "," && self.toks[i].kind == T::Punct) {
                let group = self.toks[i].kind == T::Punct && ["(", "[", "{"].contains(&self.toks[i].text.as_str());
                i = if group { group_end(&self.toks, i) } else { i + 1 };
            }
            if on {
                return if braces { self.toks[start + 1..i - 1].to_vec() } else { self.toks[start..i].to_vec() };
            }
            if i < end && self.toks[i].text == "," {
                i += 1;
            }
        }
        die(line, "none of the predicates in this `cfg_select` evaluated to true")
    }

    fn byte_string(&mut self, line: usize, bytes: Vec<u32>) -> Expr {
        let items = bytes.iter().map(|b| self.mk(line, ExprKind::Int(b.to_string(), "u8".to_string()))).collect();
        let array = self.mk(line, ExprKind::Array(items, false));
        self.mk(line, ExprKind::Ref(false, boxed(array)))
    }

    fn call_of(&mut self, line: usize, segs: &[&str], args: Vec<Expr>) -> Expr {
        let segs: Vec<String> = segs.iter().map(|s| s.to_string()).collect();
        let f = self.mk(line, ExprKind::Path(Path { segs: segs.clone(), canon: segs, gens: Vec::new(), owner_gens: Vec::new(), owner: None }));
        self.mk(line, ExprKind::Call(boxed(f), args))
    }

    // `vec![..]` where Vec is the one of src/std/heap.rs.
    fn given_list(&mut self, list: Expr) -> Expr {
        let line = list.line;
        match list.kind {
            ExprKind::Repeat(x, n, _) => self.call_of(line, &["std::heap::repeated"], vec![*x, *n]),
            ExprKind::Array(items, _) if items.is_empty() => self.call_of(line, &["std::VecIn", "new"], Vec::new()),
            kind => {
                let items = if let ExprKind::Array(items, _) = kind { items } else { Vec::new() };
                let room = self.call_of(line, &["std::Room", "new"], Vec::new());
                let items = self.mk(line, ExprKind::Array(items, false));
                self.mk(line, ExprKind::Method(boxed(room), "filled".to_string(), Vec::new(), vec![items]))
            }
        }
    }

    fn macro_expr(&mut self, line: usize, name: &str) -> Expr {
        if let Some(plain) = name.strip_prefix("debug_").filter(|n| n.starts_with("assert")) {
            // `if cfg!(debug_assertions) { assert!(..) }`, whoever writes it.
            let on = self.mods.crates[self.mods.krate].cfgs.contains("debug_assertions");
            let made = self.macro_expr(line, plain);
            if on {
                return made;
            }
            let never = self.mk(line, ExprKind::Bool(false));
            return self.mk(line, ExprKind::If(boxed(never), Block { stmts: vec![Stmt::Expr(made)], tail: None }, None));
        }
        let end = group_end(&self.toks, self.pos);
        let close = if self.is("(") {
            ")"
        } else if self.is("[") {
            "]"
        } else {
            "}"
        };
        self.note_call(self.toks.len() - end);
        let edition = self.edition_of_call();
        let of_core = self.pos > 3 && self.toks[self.pos - 3].text == "::" && self.toks[self.pos - 4].text == "core";
        self.pos += 1;
        let saved = self.no_struct;
        self.no_struct = false;
        let mut args = Vec::new();
        match name {
            "vec" => {
                let e = self.array(line, true, close);
                self.no_struct = saved;
                let e = if self.given.is_empty() { e } else { self.given_list(e) };
                return e;
            }
            "matches" => {
                let subject = self.expr();
                self.expect(",");
                let pat = self.pat();
                let mut e = self.mk(line, ExprKind::Let(pat, boxed(subject)));
                if self.eat("if") {
                    let g = self.expr();
                    e = self.mk(line, ExprKind::Binary("&&".to_string(), boxed(e), boxed(g)));
                }
                self.eat(",");
                self.expect(close);
                self.no_struct = saved;
                return self.mk(line, ExprKind::Macro("matches".to_string(), vec![e]));
            }
            "stringify" | "line" | "file" | "column" | "module_path" | "cfg" => {
                let words = self.toks[self.pos..end - 1].to_vec();
                let blanks = self.toks[end - 1].blanks();
                self.pos = end;
                self.no_struct = saved;
                let krate = &self.mods.crates[self.mods.krate];
                return match name {
                    "line" => self.mk(line, ExprKind::Int(line_in_file(line).to_string(), "u32".to_string())),
                    "column" => self.mk(line, ExprKind::Int(self.call.col.to_string(), "u32".to_string())),
                    "cfg" => {
                        let on = cfg_true(&words, &krate.cfgs);
                        self.mk(line, ExprKind::Bool(on))
                    }
                    "stringify" => self.mk(line, ExprKind::Str(tokens_text(&words, blanks))),
                    "file" => self.mk(line, ExprKind::Str(file_of(line))),
                    _ => {
                        let path = self.mods.said_path(self.cur);
                        let text = if path.is_empty() { krate.name.clone() } else { format!("{}::{}", krate.name, path) };
                        self.mk(line, ExprKind::Str(text))
                    }
                };
            }
            "env" | "option_env" => {
                let key = match self.expr().kind {
                    ExprKind::Str(s) => s,
                    _ => die(line, &format!("{}! takes a string literal", name)),
                };
                if self.eat(",") && !self.is(close) {
                    self.expr(); // what to say if there is none
                    self.eat(",");
                }
                self.expect(close);
                self.no_struct = saved;
                let known = self.mods.crates[self.mods.krate].env.get(&key).cloned().or_else(|| read_env(&key));
                let value = known.map(|v| self.mk(line, ExprKind::Str(v)));
                if name == "env" {
                    return match value {
                        Some(v) => v,
                        None => die(line, &format!("environment variable `{}` is not set at compile time", key)),
                    };
                }
                let segs = vec![if value.is_some() { "Some" } else { "None" }.to_string()];
                let path = Path { segs: segs.clone(), canon: segs, gens: Vec::new(), owner_gens: Vec::new(), owner: None };
                let f = self.mk(line, ExprKind::Path(path));
                return match value {
                    Some(v) => self.mk(line, ExprKind::Call(boxed(f), vec![v])),
                    None => f,
                };
            }
            "compile_error" => {
                let msg = self.advance();
                die(line, &msg)
            }
            "concat" => {
                let mut out = String::new();
                while !self.eat(close) {
                    // `2f32` is written `2`.
                    let t = &self.toks[self.pos + self.is("-") as usize];
                    let float = if t.raw.is_empty() { &t.text } else { &t.raw }.replace('_', "").trim_end_matches("f32").trim_end_matches("f64").to_string();
                    let e = self.expr();
                    match &e.kind {
                        ExprKind::Str(s) => out.push_str(s),
                        ExprKind::Float(_) => out.push_str(&float),
                        ExprKind::Int(s, _) => out.push_str(&int_value(s).to_string()),
                        ExprKind::Unary(op, x) if op == "-" => match &x.kind {
                            ExprKind::Int(s, _) => out.push_str(&format!("-{}", int_value(s))),
                            ExprKind::Float(_) => out.push_str(&format!("-{}", float)),
                            _ => die(line, "concat! takes literals"),
                        },
                        ExprKind::Char(c) => out.push(*c),
                        ExprKind::Bool(b) => out.push_str(&b.to_string()),
                        _ => die(line, "concat! takes literals"),
                    }
                    self.eat(",");
                }
                self.no_struct = saved;
                return self.mk(line, ExprKind::Str(out));
            }
            "pin" => {
                let e = self.expr();
                self.eat(",");
                self.expect(close);
                self.no_struct = saved;
                let made = self.mk(line, ExprKind::Ref(true, boxed(e)));
                self.prog.pinned.insert(made.id);
                return made;
            }
            "dbg" => {
                let place = format!("[{}:{}:{}]", file_of(line), line_in_file(line), self.call.col);
                let mut shown = Vec::new();
                while !self.eat(close) {
                    let (e, written) = self.as_written(|p| p.expr());
                    let text = format!("{} {} = ", place, tokens_text(&written, 0));
                    let text = self.mk(line, ExprKind::Str(text));
                    shown.push(self.mk(line, ExprKind::Macro("dbg".to_string(), vec![text, e])));
                    self.eat(",");
                }
                self.no_struct = saved;
                if shown.is_empty() {
                    let text = self.mk(line, ExprKind::Str(place));
                    let nothing = self.mk(line, ExprKind::Tuple(Vec::new()));
                    return self.mk(line, ExprKind::Macro("dbg".to_string(), vec![text, nothing]));
                }
                return if shown.len() == 1 { shown.remove(0) } else { self.mk(line, ExprKind::Tuple(shown)) };
            }
            "try" | "r#try" => {
                let e = self.expr();
                self.eat(",");
                self.expect(close);
                self.no_struct = saved;
                return self.mk(line, ExprKind::Try(boxed(e)));
            }
            "assert_matches" => {
                let col = self.call.col;
                let subject = self.expr();
                self.expect(",");
                let ((pat, guard), written) = self.as_written(|p| (p.pat(), if p.eat("if") { Some(p.expr()) } else { None }));
                let text = tokens_text(&written, 0);
                self.eat(",");
                let mut msg = Vec::new();
                if !self.is(close) {
                    match self.format_args(line, close).kind {
                        ExprKind::Format(pieces) => msg = pieces,
                        _ => {}
                    }
                }
                self.expect(close);
                self.no_struct = saved;
                // match subject { pat if guard => {} left => panic!(..) }
                self.marks += 1;
                let local = format!("left#{}", self.marks);
                let left = self.mk(line, ExprKind::Path(Path { segs: vec![local.clone()], canon: vec![local.clone()], gens: Vec::new(), owner_gens: Vec::new(), owner: None }));
                let lead = format!("assertion `left matches right` failed{}", if msg.is_empty() { "" } else { ": " });
                msg.insert(0, Piece { lit: lead, arg: None, spec: String::new(), spec_args: Vec::new() });
                msg.push(Piece { lit: "\n  left: ".to_string(), arg: Some(left), spec: "?".to_string(), spec_args: Vec::new() });
                msg.push(Piece { lit: format!("\n right: {}", text), arg: None, spec: String::new(), spec_args: Vec::new() });
                let msg = self.mk(line, ExprKind::Format(msg));
                let fails = self.mk(line, ExprKind::Macro("panic".to_string(), vec![msg]));
                self.prog.places.insert(fails.id, (line, col));
                let other = self.mkpat(line, PatKind::Bind(local, false, RefKind::Ref, None));
                let fine = self.mk(line, ExprKind::Tuple(Vec::new()));
                let arms = vec![Arm { pat, guard, body: fine }, Arm { pat: other, guard: None, body: fails }];
                return self.mk(line, ExprKind::Match(boxed(subject), arms));
            }
            "include" => {
                let toks = self.toks[self.pos..end - 1].to_vec();
                let body = self.included(toks, line);
                self.pos -= 1;
                self.splice(end, body, true);
                self.no_struct = saved;
                // Only the first expression of the file counts.
                let left = self.toks.len() - group_end(&self.toks, self.pos);
                self.pos += 1;
                let e = self.expr();
                self.pos = self.toks.len() - left;
                return e;
            }
            "cfg_select" => {
                self.pos -= 1;
                let body = self.cfg_select(line);
                self.splice(end, body, true);
                self.no_struct = saved;
                return self.primary();
            }
            // What every processor of this kind has is known, and nothing is said of any other.
            _ if name.starts_with("is_") && name.ends_with("_feature_detected") => {
                let ExprKind::Str(what) = self.expr().kind else { die(line, "this takes the name of a feature") };
                self.eat(",");
                self.expect(close);
                self.no_struct = saved;
                let words = crate::lexer::lex(&format!("target_feature = {:?}", what), 0, line);
                let on = cfg_true(&words, &self.mods.crates[self.mods.krate].cfgs);
                return self.mk(line, ExprKind::Bool(on));
            }
            "include_bytes" => {
                let path = match self.expr().kind {
                    ExprKind::Str(s) => beside(line, &s),
                    _ => die(line, "include_bytes! takes a string literal"),
                };
                self.eat(",");
                self.expect(close);
                self.no_struct = saved;
                return match read_bytes(&path) {
                    Ok(bytes) => self.byte_string(line, bytes.iter().map(|b| *b as u32).collect()),
                    Err(_) => die(line, &format!("include_bytes!: cannot read {}", path)),
                };
            }
            "addr_of" | "addr_of_mut" => {
                let e = self.expr();
                self.expect(close);
                self.no_struct = saved;
                return self.prefix(line, if name == "addr_of" { "&raw const" } else { "&raw mut" }.to_string(), e);
            }
            "offset_of" => {
                let gens = vec![self.ty()];
                self.expect(",");
                let mut field = String::new();
                while !self.is(close) {
                    field.push_str(&self.advance());
                }
                self.expect(close);
                self.no_struct = saved;
                let name = vec!["mem".to_string(), "offset_of".to_string()];
                let path = Path { segs: name.clone(), canon: name, gens, owner_gens: Vec::new(), owner: None };
                let f = self.mk(line, ExprKind::Path(path));
                let arg = self.mk(line, ExprKind::Str(field.trim_end_matches(',').to_string()));
                return self.mk(line, ExprKind::Call(boxed(f), vec![arg]));
            }
            "include_str" => {
                let rel = match self.expr().kind {
                    ExprKind::Str(s) => s,
                    _ => die(line, "include_str! takes a string literal"),
                };
                self.eat(",");
                self.expect(close);
                self.no_struct = saved;
                let path = beside(line, &rel);
                return match read_text(&path) {
                    Ok(s) => self.mk(line, ExprKind::Str(s)),
                    Err(_) => die(line, &format!("include_str!: cannot read {}", path)),
                };
            }
            "println" | "print" | "eprintln" | "eprint" if !self.given.is_empty() => {
                // `match format_args!(..) { a => { std::prints(false); println!("{}", a) } }`: std has its memory after the arguments.
                let text = self.format_args(line, close);
                let text = self.mk(line, ExprKind::Macro("format_args".to_string(), vec![text]));
                self.expect(close);
                self.no_struct = saved;
                self.marks += 1;
                let local = format!("text#{}", self.marks);
                let to = self.mk(line, ExprKind::Bool(name.starts_with('e')));
                let first = self.call_of(line, &["std::heap::prints"], vec![to]);
                let path = Path { segs: vec![local.clone()], canon: vec!["text".to_string()], gens: Vec::new(), owner_gens: Vec::new(), owner: None };
                let arg = self.mk(line, ExprKind::Path(path));
                let piece = Piece { lit: String::new(), arg: Some(arg), spec: String::new(), spec_args: Vec::new() };
                let text_again = self.mk(line, ExprKind::Format(vec![piece]));
                let print = self.mk(line, ExprKind::Macro(name.to_string(), vec![text_again]));
                let body = self.mk(line, ExprKind::Block(Block { stmts: vec![Stmt::Expr(first)], tail: Some(boxed(print)) }));
                let pat = self.mkpat(line, PatKind::Bind(local, false, ref_kind(false, false), None));
                return self.mk(line, ExprKind::Match(boxed(text), vec![Arm { pat, guard: None, body }]));
            }
            "println" | "print" | "eprintln" | "eprint" | "format" | "format_args" | "todo" | "unimplemented" => {
                args.push(self.format_args(line, close));
            }
            "panic" | "unreachable" => {
                args.push(self.panic_args(line, close, edition, name == "unreachable"));
                if let ExprKind::Call(_, _) = &args[0].kind {
                    self.expect(close);
                    self.no_struct = saved;
                    let call = args.remove(0);
                    let ExprKind::Call(_, mut given) = call.kind.clone() else { return call };
                    if name == "panic" || given.is_empty() {
                        return call;
                    }
                    // `unreachable!(text)` says the usual words, too.
                    let piece = Piece { lit: String::new(), arg: Some(given.remove(0)), spec: String::new(), spec_args: Vec::new() };
                    let text = self.mk(line, ExprKind::Format(vec![piece]));
                    return self.mk(line, ExprKind::Macro(name.to_string(), vec![text]));
                }
            }
            "write" | "writeln" => {
                args.push(self.expr());
                self.eat(",");
                let mut f = self.format_args(line, close);
                if let (ExprKind::Format(pieces), "writeln") = (&f.kind, name) {
                    let end = Piece { lit: "\n".to_string(), arg: None, spec: String::new(), spec_args: Vec::new() };
                    f.kind = ExprKind::Format([pieces.clone(), vec![end]].concat());
                }
                args.push(self.mk(line, ExprKind::Macro("format_args".to_string(), vec![f])));
            }
            "assert" => {
                let (e, mut written) = self.as_written(|p| p.expr());
                args.push(e);
                self.eat(",");
                if self.is(close) {
                    for t in written.iter_mut().filter(|t| t.kind == T::Ident && !t.raw.is_empty()) {
                        t.suffix = self.mods.name_said(t);
                    }
                    let text = crate::pretty::condition(&written);
                    // Told apart from a message by the unit after it.
                    args.push(self.mk(line, ExprKind::Str(format!("assertion failed: {}", text))));
                    args.push(self.mk(line, ExprKind::Tuple(Vec::new())));
                } else {
                    args.push(self.panic_args(line, close, edition, name == "unreachable"));
                    if let (ExprKind::Call(_, _), "assert") = (&args[1].kind, name) {
                        // Before 2021, `assert!(ok, value)` panics with that value.
                        self.expect(close);
                        self.no_struct = saved;
                        self.prog.places.insert(args[1].id, (line, self.call.col));
                        let fails = Block { stmts: Vec::new(), tail: Some(boxed(args.remove(1))) };
                        let not = self.mk(line, ExprKind::Unary("!".to_string(), boxed(args.remove(0))));
                        return self.mk(line, ExprKind::If(boxed(not), fails, None));
                    }
                }
            }
            "assert_eq" | "assert_ne" => {
                args.push(self.expr());
                self.expect(",");
                args.push(self.expr());
                self.eat(",");
                if !self.is(close) {
                    args.push(self.format_args(line, close));
                }
            }
            "asm" if self.instructions(end) => {
                self.no_struct = saved;
                return self.primary();
            }
            _ => {
                // An error only if this code turns out to be needed.
                self.pos = end;
                self.no_struct = saved;
                return self.mk(line, ExprKind::Macro(format!("?{}", name), Vec::new()));
            }
        }
        self.expect(close);
        self.no_struct = saved;
        let made = self.mk(line, ExprKind::Macro(name.to_string(), args));
        if edition < 2021 && !of_core && ["panic", "assert"].contains(&name) {
            self.prog.editions.insert(made.id, edition); // std has a way of its own for these: see `by_begin_panic`
        }
        made
    }

    // The operands of an `asm!` up to `end`, if it holds nothing but instructions that src/std/arch.rs knows: a block that
    // does the same takes its place. `fadd {0:h}, {1:h}, {2:h}` is `r0 = asm_fadd_h(r1, r2)`. False as well if it would
    // read what nobody has written, which can be anything.
    fn instructions(&mut self, end: usize) -> bool {
        let line = self.line();
        let start = self.pos;
        let mut texts = Vec::new();
        while self.kind() == T::Str {
            texts.push(self.toks[self.pos].text.clone());
            self.pos += 1;
            self.eat(",");
        }
        let mut regs: Vec<AsmOperand> = Vec::new();
        let words = |text: String| crate::lexer::lex(&text, 0, line).into_iter().filter(|t| t.kind != T::Eof).collect::<Vec<Tok>>();
        while self.pos + 1 < end {
            let how = self.toks[self.pos].text.clone();
            if how == "options" || how == "clobber_abi" {
                let close = group_end(&self.toks, self.pos + 1);
                if self.toks[self.pos..close].iter().any(|t| t.text == "noreturn") {
                    break;
                }
                self.pos = close;
                self.eat(",");
                continue;
            }
            let named = self.is_at(1, "=");
            let mut r = AsmOperand { name: if named { how } else { regs.len().to_string() }, ..AsmOperand::default() };
            self.pos += if named { 2 } else { 0 };
            r.how = self.advance();
            match r.how.as_str() {
                "in" | "inout" | "inlateout" | "out" | "lateout" if self.is("(") && self.is_at(2, ")") => {
                    let class = self.toks[self.pos + 1].clone();
                    if class.kind == T::Str {
                        r.name = class.text.replacen('w', "x", 1); // `x0` is there as `w0`, too
                    }
                    r.wide = class.text == "vreg";
                    self.pos += 3;
                    r.from = self.asm_value();
                    r.to = if self.eat("=>") { self.asm_value() } else { r.from.clone() };
                    let general = class.text == "reg" || class.kind == T::Str && r.name.starts_with('x');
                    if !r.wide && !general && (r.how.starts_with("in") || r.to[0].text != "_") {
                        break;
                    }
                }
                "const" => r.from = self.asm_value(),
                "label" => {
                    let at = self.pos;
                    self.block();
                    r.from = self.toks[at..self.pos].to_vec();
                }
                _ => break,
            }
            regs.push(r);
            self.eat(",");
        }
        let all = self.pos + 1 >= end;
        self.pos = start;
        if texts.is_empty() || !all {
            return false;
        }
        let mut made = Vec::new();
        let mut last = Vec::new();
        let (mut next, mut late) = (0, false);
        for text in texts.iter().flat_map(|t| t.lines()).map(|t| t.split("//").next().unwrap_or("").trim()).filter(|t| !t.is_empty()) {
            if let Some(remark) = text.strip_prefix("/*").and_then(|t| t.strip_suffix("*/")).filter(|t| !t.contains("*/")) {
                next += remark.matches("{}").count(); // `/* {} */`, for what only has to be somewhere
                continue;
            }
            if !last.is_empty() {
                return false;
            }
            let (op, operands) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
            if ["nop", "yield", "isb", "dmb", "dsb"].contains(&op) {
                continue; // waits for other cores to see what this one has done
            }
            let (mut args, mut views) = (Vec::new(), Vec::new());
            for (i, operand) in operands.split(',').map(str::trim).enumerate() {
                let inner = operand.strip_prefix('{').and_then(|o| o.split_once('}'));
                let (name, view) = match inner {
                    Some((o, rest)) => o.split_once(':').map(|(n, v)| (n.to_string(), format!("{}{}", v, rest))).unwrap_or((o.to_string(), rest.to_string())),
                    None => (operand.replacen('w', "x", 1), operand[..operand.len().min(1)].to_string()),
                };
                let name = if name.is_empty() && inner.is_some() { {
                    next += 1;
                    (next - 1).to_string()
                } } else { name };
                let Some(at) = regs.iter().position(|r| r.name == name) else {
                    let number = operand.trim_start_matches('#');
                    if inner.is_some() || i == 0 || number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
                        return false;
                    }
                    args.push(words(number.to_string()));
                    continue;
                };
                let r = &mut regs[at];
                if r.how == "label" && op == "b" && i == 0 && operands.matches(',').count() == 0 {
                    last = r.from.clone();
                    continue;
                }
                if r.how == "const" && i > 0 && view.is_empty() {
                    args.push([words("(".to_string()), r.from.clone(), words(") as i64 as u64 as u128".to_string())].concat());
                    continue;
                }
                if r.from.is_empty() && r.to.is_empty() {
                    return false;
                }
                let writes = i == 0;
                r.written = r.written || writes && op != "fcvtn2";
                r.used = true;
                let known = match r.how.as_str() {
                    "in" => !writes && !late, // a lateout may be in the same register
                    "out" | "lateout" => r.written,
                    _ => true,
                };
                if !known || !r.wide && !["", "x", "w"].contains(&view.as_str()) {
                    return false;
                }
                args.push(words(format!("asm_r{}", at)));
                views.push(if r.wide { view.strip_prefix("v.").unwrap_or(&view).to_string() } else if view == "w" { view } else { "x".to_string() });
            }
            if !last.is_empty() {
                continue;
            }
            late = late || regs.iter().any(|r| r.how.contains("late") && r.written);
            if views.is_empty() {
                return false;
            }
            if views.iter().all(|v| *v == views[0]) {
                views.truncate(1);
            }
            let name = format!("asm_{}_{}", op, views.join("_"));
            if !crate::library::has_instruction(&name) {
                return false;
            }
            made.extend(args[0].clone());
            made.extend(words(format!("= ::core::arch::aarch64::{}(", name)));
            for a in &args[usize::from(op != "fcvtn2")..] {
                made.extend(a.iter().cloned());
                made.extend(words(",".to_string()));
            }
            made.extend(words(");".to_string()));
        }
        let (mut body, mut after) = (words("{".to_string()), Vec::new());
        for (i, r) in regs.iter().enumerate().filter(|(_, r)| r.how != "const" && r.how != "label") {
            let of = if r.wide { "AsmReg" } else { "AsmGeneral" };
            let blank = |t: &Vec<Tok>| t.len() == 1 && t[0].text == "_";
            if !r.how.contains("out") && !r.used {
                body.extend(words(format!("let asm_r{} =", i)));
                body.extend(r.from.iter().cloned());
                body.extend(words(";".to_string()));
                continue;
            }
            if r.how.starts_with("in") {
                body.extend(words(format!("let mut asm_r{} = ::core::arch::aarch64::{}::put(", i, of)));
                body.extend(r.from.iter().cloned());
                body.extend(words(");".to_string()));
            } else {
                body.extend(words(format!("let mut asm_r{} = 0u128;", i)));
            }
            if r.how.contains("out") && !blank(&r.to) {
                if !r.how.starts_with("in") && !r.written {
                    return false;
                }
                after.extend(r.to.iter().cloned());
                after.extend(words(format!("= ::core::arch::aarch64::{}::take(asm_r{});", of, i)));
            }
        }
        body.extend([made, after, last, words("}".to_string())].concat());
        self.splice(end, body, true);
        true
    }

    // The tokens of an operand of `asm!`: an expression, or `_`.
    fn asm_value(&mut self) -> Vec<Tok> {
        let at = self.pos;
        if !self.eat("_") {
            self.expr();
        }
        self.toks[at..self.pos].to_vec()
    }

    // Before 2021 a lone argument to `panic!` was no format string: a literal was the message as it
    // stood, and anything else became the payload itself.
    fn panic_args(&mut self, line: usize, close: &str, edition: usize, lead: bool) -> Expr {
        let start = self.pos;
        // `panic!("{}", x)` prints x, whatever it is: a text of its own, also if x is one. So it is as good as `{ x }`.
        if !lead && self.kind() == T::Str && self.toks[self.pos].text == "{}" && self.is_at(1, ",") && !self.is_at(2, close) {
            let mut pieces = self.format_pieces(line, close);
            if fixed_text(pieces[0].arg.as_ref().unwrap()) {
                pieces[0].arg = pieces[0].arg.take().map(|x| self.mk(line, ExprKind::Block(Block { stmts: Vec::new(), tail: Some(boxed(x)) })));
            }
            return self.mk(line, ExprKind::Format(pieces));
        }
        if edition >= 2021 || self.is(close) {
            return self.format_args(line, close);
        }
        let closures = self.written.len();
        let only = self.expr();
        self.eat(",");
        if !self.is(close) {
            self.pos = start;
            self.written.truncate(closures);
            return self.format_args(line, close);
        }
        if let ExprKind::Str(lit) = &only.kind {
            // (`unreachable!("text")` has it printed, `panic!("text")` hands it over.)
            let piece = if lead { Piece { lit: String::new(), arg: Some(self.mk(line, ExprKind::Block(Block { stmts: Vec::new(), tail: Some(boxed(only.clone())) }))), spec: String::new(), spec_args: Vec::new() } } else { Piece { lit: lit.clone(), arg: None, spec: String::new(), spec_args: Vec::new() } };
            return self.mk(line, ExprKind::Format(vec![piece]));
        }
        let segs = vec!["panic".to_string(), "panic_any".to_string()];
        let path = Path { segs: segs.clone(), canon: segs, gens: Vec::new(), owner_gens: Vec::new(), owner: None };
        let f = self.mk(line, ExprKind::Path(path));
        self.mk(line, ExprKind::Call(boxed(f), vec![only]))
    }

    fn format_args(&mut self, line: usize, close: &str) -> Expr {
        if self.is(close) {
            return self.mk(line, ExprKind::Format(Vec::new()));
        }
        let pieces = merged(self.format_pieces(line, close));
        self.mk(line, ExprKind::Format(pieces))
    }

    fn format_pieces(&mut self, line: usize, close: &str) -> Vec<Piece> {
        let mark = self.toks[self.pos].mark;
        // Usually a literal, but `concat!("a", "b")` and a literal that came through a macro do too.
        let text = match self.expr().kind {
            ExprKind::Str(s) => s,
            _ => die(line, "expected a format string literal"),
        };
        let fmt: Vec<char> = text.chars().collect();
        self.eat(",");
        let mut names: Vec<String> = Vec::new();
        let mut args: Vec<Expr> = Vec::new();
        while !self.is(close) {
            if self.kind() == T::Ident && self.is_at(1, "=") {
                names.push(self.advance());
                self.pos += 1;
            } else {
                names.push(String::new());
            }
            let e = self.expr();
            // A `b'a'` stays what it is, while a `97` becomes part of the text (`written_out`): so it is a `{ b'a' }`.
            let e = if self.byte > 0 && bare(&e).id == self.byte { self.mk(line, ExprKind::Block(Block { stmts: Vec::new(), tail: Some(boxed(e)) })) } else { e };
            args.push(e);
            if !self.is(close) {
                self.expect(",");
            }
        }
        let mut pieces = Vec::new();
        let mut lit = String::new();
        let mut next = 0;
        let mut i = 0;
        while i < fmt.len() {
            let c = fmt[i];
            if (c == '{' || c == '}') && i + 1 < fmt.len() && fmt[i + 1] == c {
                lit.push(c);
                i += 2;
                continue;
            }
            if c != '{' {
                lit.push(c);
                i += 1;
                continue;
            }
            let mut inner = String::new();
            i += 1;
            while i < fmt.len() && fmt[i] != '}' {
                inner.push(fmt[i]);
                i += 1;
            }
            i += 1;
            let (name, raw) = match inner.find(':') {
                Some(k) => (inner[..k].trim().to_string(), inner[k + 1..].trim_end().to_string()),
                None => (inner.trim().to_string(), String::new()),
            };
            let (mut spec, mut spec_args) = self.format_spec(line, &raw, &names, &args, mark);
            if spec.contains(".*") {
                // The precision comes first: `{:.*}` eats two arguments.
                spec = spec.replace(".*", ".$");
                spec_args.push(args[next].clone());
                next += 1;
            }
            let arg = if name.is_empty() {
                next += 1;
                if next > args.len() {
                    die(line, "too few format arguments");
                }
                args[next - 1].clone()
            } else {
                self.format_name(line, &name, &names, &args, mark)
            };
            pieces.push(Piece { lit, arg: Some(arg), spec, spec_args });
            lit = String::new();
        }
        if !lit.is_empty() {
            pieces.push(Piece { lit, arg: None, spec: String::new(), spec_args: Vec::new() });
        }
        pieces
    }

    fn format_name(&mut self, line: usize, name: &str, names: &Vec<String>, args: &Vec<Expr>, mark: usize) -> Expr {
        if name.chars().all(|c| c.is_ascii_digit()) {
            let n: usize = name.parse().unwrap();
            return args[n].clone();
        }
        for (i, n) in names.iter().enumerate() {
            if n.trim_start_matches("r#") == name.trim_start_matches("r#") {
                return args[i].clone();
            }
        }
        let name = raw_name(&normalized(name)); // `{type}` is about `r#type`
        let local = if mark > 0 && name != "self" { self.marked(&name, mark) } else { name.clone() };
        let p = self.path_of(vec![name], local);
        self.mk(line, ExprKind::Path(p))
    }

    // `{:>w$}`: each `name$` becomes a bare `$`, and its expression goes in the side list.
    fn format_spec(&mut self, line: usize, raw: &str, names: &Vec<String>, args: &Vec<Expr>, mark: usize) -> (String, Vec<Expr>) {
        let mut spec = String::new();
        let mut word = String::new();
        let mut out = Vec::new();
        for c in raw.chars() {
            if c == '$' {
                // `{:0width$}` has a flag and a name.
                if word.len() > 1 && word.starts_with('0') && !spec.ends_with('.') {
                    spec.push('0');
                    word.remove(0);
                }
                out.push(self.format_name(line, &word, names, args, mark));
                spec.push('$');
                word = String::new();
            } else if goes_on(c) {
                word.push(c);
            } else {
                spec.push_str(&word);
                word = String::new();
                spec.push(c);
            }
        }
        spec.push_str(&word);
        (spec, out)
    }
}

fn ffi_name(t: &Ty, aliases: &HashMap<String, AliasDef>) -> String {
    match t {
        Ty::Con(n, args) => match n.as_str() {
            "c_int" => "i32".to_string(),
            "c_uint" => "u32".to_string(),
            "c_long" | "c_longlong" => "i64".to_string(),
            "c_double" => "f64".to_string(),
            "c_float" => "f32".to_string(),
            "c_char" | "c_schar" => "i8".to_string(),
            "c_uchar" => "u8".to_string(),
            "c_short" => "i16".to_string(),
            "c_ushort" => "u16".to_string(),
            "c_ulong" | "c_ulonglong" => "u64".to_string(),
            "MaybeUninit" | "ManuallyDrop" => ffi_name(&args[0], aliases),
            "*ptr" => "ptr".to_string(),
            "std::VaList" => "va_list".to_string(),
            "fnptr" | "of~" => ffi_name(&args[0], aliases), // (the second is around what a function gives, where types say more)
            // Only a function or a pointer can be null in C.
            "Option" => {
                let inner = ffi_name(&args[0], aliases);
                if inner.starts_with("\"fn ") { inner } else { "ptr".to_string() }
            }
            _ => match aliases.get(n) {
                Some(a) => ffi_name(&a.ty, aliases),
                None => n.clone(),
            },
        },
        Ty::Fn(params, ret) => {
            let names: Vec<String> = params.iter().map(|p| ffi_name(p, aliases)).collect();
            let ret = match &**ret {
                Ty::Con(n, of) if n == "of~" => &Box::new(of[0].clone()),
                _ => ret,
            };
            let ret = if **ret == Ty::Param("!".to_string()) { &Box::new(unit()) } else { ret };
            format!("\"fn {} {}\"", names.join(" "), if is_unit(ret) { "void".to_string() } else { ffi_name(ret, aliases) })
        }
        Ty::Tag(_, t) => ffi_name(t, aliases),
        _ => "ptr".to_string(),
    }
}

// Relative paths in include_str! and its family start at the file they are in.
fn beside(line: usize, path: &str) -> String {
    if path.starts_with('/') { path.to_string() } else { format!("{}/{}", parent_dir(&file_path(line)), path) }
}

pub fn int_value(text: &str) -> u128 {
    let digits = text.replace('_', "");
    for (lead, radix) in [("0x", 16), ("0b", 2), ("0o", 8)] {
        if digits.starts_with(lead) {
            return u128::from_str_radix(&digits[2..], radix).unwrap();
        }
    }
    digits.parse().unwrap()
}

// `M::Output<T>`, a generic associated type: the arguments travel with what it is an associated type of.
fn with_args(t: Ty, args: Vec<Ty>) -> Ty {
    match t {
        Ty::Proj(owner, name, of) if !args.is_empty() => Ty::Proj(Box::new(Ty::Con("gat~".to_string(), std::iter::once(*owner).chain(args).collect())), name, of),
        t => t,
    }
}

// What was said about `?it`, said about `t`.
fn about(of: &Ty, t: &Ty) -> Ty {
    match of {
        Ty::Proj(x, name, tr) => Ty::Proj(Box::new(about(x, t)), name.clone(), tr.clone()),
        Ty::Con(n, args) if n == "gat~" => Ty::Con(n.clone(), std::iter::once(about(&args[0], t)).chain(args[1..].iter().cloned()).collect()),
        _ => t.clone(),
    }
}

// `<<?it as _>::Items as _>::Item` as `Items::Item`.
fn path_about(of: &Ty) -> String {
    match of {
        Ty::Proj(x, name, _) => match path_about(x) {
            inner if inner.is_empty() => name.clone(),
            inner => format!("{}::{}", inner, name),
        },
        _ => String::new(),
    }
}
