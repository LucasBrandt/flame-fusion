// The type checker. Bodies are only ever checked with concrete types: a generic function is
// checked once per instantiation, so there are no type parameters left to reason about.
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::codegen::{float_const, float_limit};
use crate::names::{int_bits, int_fits, is_raw, is_signed};
use crate::library::{is_lib, is_lib_line, native};
use crate::layout::Layout;
use crate::modules::Modules;
use crate::parser::is_binding;
use crate::prelude::Missing;
use crate::select::{bounds_in, std_assoc, untag};

#[derive(Clone, Debug)]
pub struct Sig {
    pub name: String,
    pub owner: String,
    pub trait_name: String,
    pub trait_args: Vec<Ty>,
    pub generics: Vec<String>,
    pub n_impl: usize,
    pub bounds: Vec<Generic>,
    pub self_kind: SelfKind,
    pub self_ty: Ty,
    pub recv: Option<Ty>,
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub rb: String,
    pub user: bool,
    pub never: bool,
    pub has_body: bool,
    pub in_trait: bool,
}

#[derive(Clone, Debug)]
pub struct ImplInfo {
    pub trait_name: String,
    pub self_ty: Ty,
    pub head: String, // what a type has to be called to match self_ty, or * if that does not matter
    pub args: Vec<Ty>, // of the trait
    pub bounds: Vec<Generic>,
    pub assoc: Vec<FieldDef>,
    pub user: bool,
}

// A signature together with what its generics turned out to be.
#[derive(Clone, Debug)]
pub struct Callee {
    pub sig: usize,
    pub args: Vec<Ty>,
    pub self_ty: Ty,
}

// An associated constant: where its value is, and what for.
#[derive(Clone, Debug)]
pub struct ConstAt {
    pub key: String,
    pub trait_name: String,
    pub trait_args: Vec<Ty>,
    pub self_ty: Ty,
    pub bounds: Vec<Generic>,
    pub in_trait: bool, // a default
}

#[derive(Clone, Debug)]
pub struct Ctor {
    pub ty: Ty,
    pub fields: Vec<FieldDef>,
    pub shape: Shape,
    pub variant: String,
}

// How a method call resolved. `chain` is the receiver's type and what each deref turned it into.
#[derive(Clone, Debug)]
pub struct Res {
    pub callee: Callee,
    pub recv: Ty,
    pub chain: Vec<Ty>,
    pub to_iter: bool,
    pub bound: Option<Ty>, // the bound on a type parameter that it came from
}

#[derive(Clone, Debug)]
struct Local {
    name: String,
    at: usize, // the id of its pattern
    ty: Ty,
}

// The trait of a `dyn Tr<u8, Item = T>`: `Tr<u8>`.
pub fn object_trait(t: &Ty) -> Ty {
    match strip(t) {
        Ty::Con(n, args) => Ty::Con(n.trim_start_matches("dyn ").to_string(), args.into_iter().filter(|a| !is_binding(a)).collect()),
        other => other,
    }
}

// What a Vec or a String dereferences to.
fn contents(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Con(n, args) if n == "Vec" && !is_slice(t) => Some(slice_of(args[0].clone())),
        Ty::Con(n, _) if n == "String" => Some(con("str")),
        _ => None,
    }
}

// Methods of the library whose types, or whose Ruby, take more than their signature to find out.
const AS_METHODS: [&str; 16] = [
    "parse", "try_into", "sum", "product", "collect", "cloned", "copied", "flatten", "transpose", "concat", "join", "connect", "unzip", "or_default", "is", "downcast_mut",
];

// What Vec has itself; the rest of what std.rsi says about it is of slices.
const OWN_TO_VEC: [&str; 44] = [
    "len", "is_empty", "push", "pop", "insert", "remove", "swap_remove", "truncate", "clear", "append", "drain", "retain", "dedup", "split_off",
    "resize", "capacity", "reserve", "as_slice", "extend_from_slice", "new", "with_capacity", "leak", "retain_mut", "dedup_by", "dedup_by_key",
    "pop_if", "resize_with", "extend_from_within", "splice", "extract_if", "push_mut", "insert_mut", "try_remove", "reserve_exact", "try_reserve",
    "try_reserve_exact", "shrink_to_fit", "shrink_to", "into_boxed_slice", "as_mut_slice", "set_len", "as_ptr", "as_mut_ptr", "into_flattened",
];

// Std's traits of which a type can have several, one for each argument.
const OPEN_TO_ALL: [&str; 13] =
    ["PartialEq", "PartialOrd", "AsRef", "AsMut", "Extend", "FromIterator", "Sum", "Product", "Add", "Sub", "Mul", "Div", "Rem"];

#[derive(Clone, Debug)]
enum Pending {
    Collect(Ty, Ty),
    Extend(Ty, Ty), // what `unzip` and `partition` fill, and with what
    Parse(Ty, Ty),
    Item(Ty, Ty),
    Assoc(Ty, String, Option<Box<Ty>>, Ty),
    AsRef(Ty, Ty),
    Into(Ty, Ty),
    TryInto(Ty, Ty, Ty),
    Join(Ty, Ty),
    CowFrom(Ty, Ty), // `Cow::from(x)`: the types of x and of what the Cow borrows
    Total(Ty, Ty, &'static str), // what a sum or product comes to, of these items
    Bound(Ty, Ty), // what was passed for a type parameter, and a trait it needs
    Try(Ty, Ty, Ty, usize), // `x?`: the type of x, what is left of it, what is returned, and the line
    Reveal(Callee, String, Ty), // `-> impl Trait`: which type parameter stands for it, and what the caller has for it
}

struct Inst {
    params: Vec<Ty>,
    ret: Ty,
    callee: Callee,
}

#[derive(Default)]
pub struct Cx {
    pub sigs: Vec<Rc<Sig>>,
    pub rnames: Vec<String>, // what each is called in Ruby
    pub defs: Vec<Rc<FnDef>>,
    pub methods: HashMap<String, Vec<usize>>,
    pub unread: HashSet<String>, // names std.rsi has methods of that were left out: see prelude.rs
    pub fns: HashMap<String, usize>,
    pub impls: HashMap<String, Vec<ImplInfo>>, // by trait
    heads: HashMap<String, HashSet<String>>, // the heads of the program's own among them
    pub traits: HashMap<String, TraitDef>,
    pub trait_methods: HashMap<String, Vec<String>>, // method name -> user traits declaring it
    pub structs: HashMap<String, StructDef>,
    pub enums: HashMap<String, EnumDef>,
    pub aliases: HashMap<String, AliasDef>,
    pub consts: HashMap<String, Ty>,
    pub const_vals: HashMap<String, Expr>,
    pub indexed: HashSet<usize>, // method calls that stand for `&x[i]`
    wanted: Option<Ty>, // what the call of the path being resolved is to give
    hoped: Option<(Ty, Ty)>, // what the method being called gives, and what is wanted of it
    passed: Option<usize>, // how many arguments the path being resolved is called with
    pub derefs: HashMap<usize, Expr>, // `x.deref()` that is `&*x`: the place
    pub once: HashSet<usize>, // calls that use up the closure
    pub editions: HashMap<usize, usize>,
    pub spelled: HashMap<usize, Rc<Expr>>, // functions as values, as the closures they are taken for
    pat_gens: HashMap<usize, Vec<Ty>>,
    pub closure_rets: HashMap<usize, Ty>,
    pub reading: bool, // signatures, that is
    pub gave_up: std::cell::Cell<bool>,
    bodies: HashMap<String, usize>, // the functions checked so far, with their type arguments, numbered; only in low mode
    here: usize, // and the one at hand
    pub closure_parts: HashMap<String, Result<Vec<Ty>, String>>, // what each closure holds, by the name in its type
    // Every std iterator is one type, `Iter<Item>`. Only if the program has the same trait for several of them, as in
    // `impl Tr for Peekable<I>` and `impl Tr for Chars<'_>`, does it matter which one it is, and then a third argument says so.
    pub iter_kinds: bool,
    pub lazy: std::cell::Cell<(bool, bool)>, // some type is a LazyCell, a LazyLock: here they are the same
    too_soon: RefCell<HashSet<String>>, // the constants named by types that could not be worked out while reading
    pub const_fns: HashMap<String, Rc<FnDef>>, // for the lengths of arrays
    pub lengths: Vec<Expr>,
    pub fmt_scopes: HashMap<usize, Vec<String>>,
    pub macro_since: HashMap<usize, usize>,
    trait_blocks: HashMap<usize, usize>,
    block_at: Cell<Option<usize>>, // the one around the method call being looked at
    pub held: RefCell<HashSet<String>>, // variables that a macro still means after another took their name
    pub homes: crate::typename::Homes,
    fmt_bounds: Vec<(Ty, String)>, // `T: Display` in the function at hand
    pub low: bool, // see `peel`
    pub tells: bool, // VERNEUIL_UNSETTLED=1
    named: HashMap<String, usize>, // how many methods of the program have this name
    for_any: HashSet<String>, // the methods that some `impl<T> Tr for T` has
    pub mixed_fns: Vec<String>, // functions that share a variable with others, by the names in their types
    lenient: Cell<bool>, // an impl for Box<T> will do for a T
    pub const_tys: HashMap<String, Ty>, // of the const parameters in `env`
    pub promising: Cell<bool>, // see promises
    pub user_types: HashSet<String>,
    pub std_traits: HashSet<String>,
    pub types: Vec<Ty>,
    pub expect: HashMap<usize, Ty>,
    pub res: HashMap<usize, Res>,
    pub calls: HashMap<usize, Callee>,
    pub meant: HashMap<usize, usize>, // for paths: the pattern whose variable it is
    pub chains: HashMap<usize, Vec<Ty>>,
    pub through: HashSet<usize>, // fields that are all there is to what they belong to
    pub mut_inner: HashMap<usize, Ty>,
    pub ref_binds: HashMap<usize, RefKind>,
    pub lent: HashSet<usize>, // patterns for what is only behind a reference
    pub behind_ref: HashSet<usize>, // the same for a `&`
    pub behind_mut: HashSet<usize>, // patterns that look through a `&mut`
    pub env: HashMap<String, Ty>,
    pub in_scope: HashSet<String>, // std's traits that the program imports
    pub vouched: RefCell<HashSet<String>>, // those that `R: io::Read` promises for the receiver at hand, imported or not
    pub in_lib: bool,              // the function being checked is std's own
    pub names: Rc<Modules>,
    scope_of: Within,               // of the function being checked
    trait_of: String,               // the trait whose impl it is in, or whose default: that is in scope there
    strict: Cell<bool>,             // only the traits that are in scope there have methods
    scopes: RefCell<HashMap<Within, Rc<HashSet<String>>>>,
    bind: Vec<Option<Ty>>,
    kinds: Vec<char>,
    locals: Vec<Local>,
    looped: Vec<(Ty, usize)>, // what a `for` goes over before its type is known, and the line
    froms: Vec<(usize, Vec<usize>, Ty)>, // see `number_froms`: the path, the impls, the number
    turned: Vec<(usize, Vec<usize>, Ty)>, // calls of `into` that several impls of the program could be: the call, the impls, what it gives
    casts: Vec<(Ty, Ty)>, // what `p as *const _` leads from and to
    tries: Vec<(Ty, Ty)>, // for every `?`, the error it meets and the one it returns
    pending: Vec<Pending>,
    pub given: HashMap<String, Vec<Ty>>, // the current function's bounds: see select.rs
    revealed: HashMap<String, Vec<Ty>>, // what functions that return an `impl Trait` return
    revealing: Vec<usize>,              // those being looked into
    pub opaque: HashMap<usize, String>, // the tags of `impl Trait`s nobody knows yet, by variable
    adopted: HashMap<String, HashMap<String, Ty>>, // see `adopt`
    projected: RefCell<HashMap<String, Option<Ty>>>, // answers of `project` that stay as they are
    projected_so_far: RefCell<HashMap<String, Option<Ty>>>, // and those that hold until the next variable gets a type
    serial: Cell<usize>,
    gats: RefCell<HashMap<usize, (String, Vec<Ty>)>>, // generic associated types met in this function, and their arguments: see `projection_with`
    pub with_assoc: HashMap<String, Vec<ImplInfo>>, // impls by the associated types they set
    pub const_res: HashMap<usize, (ConstAt, Ty)>,
    pub const_list: HashMap<String, Vec<ConstAt>>,
    pub layouts: RefCell<HashMap<String, Layout>>,
    pub guessed: RefCell<HashSet<String>>, // those of them that have a closure or a future inside: see `layout_of`
    pub guessing: Cell<bool>,
    proving: RefCell<Vec<String>>, // the questions `fits` is in the middle of
    proved: RefCell<HashMap<String, bool>>,
    scope: Vec<Generic>, // bounds in force while signatures are read
    want: Option<Ty>,
    rets: Vec<Ty>,
    loops: Vec<(String, Ty)>,
}

pub const FMT_TRAITS: [&str; 9] = ["Display", "Debug", "LowerHex", "UpperHex", "Binary", "Octal", "LowerExp", "UpperExp", "Pointer"];

pub fn is_int(name: &str) -> bool {
    match name {
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" => true,
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => true,
        _ => false,
    }
}

pub fn is_float(name: &str) -> bool {
    name == "f64" || name == "f32"
}

// Programs that look at memory keep a little more in their types than anything else needs to know:
// `Box<T>`, which otherwise is just T, and closure traits,
// functions and closures themselves, which otherwise are function pointers. These marks say so; peeling one off gives the ordinary type.
pub fn unmark(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Con(n, args) if (n == "Pin" || n == "also") && !args.is_empty() => Some(args[0].clone()),
        Ty::Con(n, args) if n == "Box" || n == "dynfn" || n == "fnptr" || n == "fnitem" || n == "closure" || n == "once" || n == "given" || n == "AssertUnwindSafe" => Some(args[0].clone()),
        Ty::Con(n, args) if n == "Arc" => Some(con1("Rc", args[0].clone())),
        Ty::Con(n, args) if n == "ArcWeak" => Some(con1("Weak", args[0].clone())),
        _ => None,
    }
}

// Without the marks that change nothing about how a type lies in memory.
pub fn unnamed(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if (n == "Pin" || n == "also") && !args.is_empty() => unnamed(&args[0]),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(unnamed).collect()),
        Ty::Ref(x) => ref_to(unnamed(x)),
        Ty::RefMut(x) => mut_to(unnamed(x)),
        other => other.clone(),
    }
}

// `std.rsi` files what slices can do under Vec. Is this one of those, as far as `&self` goes?
fn for_slices(sig: &Sig) -> bool {
    !sig.user && sig.owner == "Vec" && sig.self_kind == SelfKind::Shared && sig.name != "capacity" && sig.name != "as_slice"
}

// Of a Vec and a slice, one and one. Most of the checker takes them for the same.
pub fn other_list(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Tag(_, x), _) => other_list(x, b),
        (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => other_list(x, y),
        (Ty::Con(n, _), Ty::Con(m, _)) => n == "Vec" && m == "Vec" && is_slice(a) != is_slice(b),
        _ => false,
    }
}

// Without the mark that tells a pointer to a function from a closure, which matters only to whoever copies or drops one.
pub fn identity(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if n == "fnptr" => identity(&args[0]),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(identity).collect()),
        Ty::Ref(x) => ref_to(identity(x)),
        Ty::RefMut(x) => mut_to(identity(x)),
        other => other.clone(),
    }
}

fn is_marked(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if ["Box", "dynfn", "fnptr", "fnitem", "closure", "once", "given", "AssertUnwindSafe", "Arc", "ArcWeak"].contains(&n.as_str()) || (n == "Pin" || n == "also") && !args.is_empty())
}

// Asked for all the time: these look first, and copy only what they return.
pub fn peel(t: &Ty) -> Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t.clone(),
        Ty::Con(n, args) => match n.as_str() {
            "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => peel(&args[0]),
            "Pin" => if args.is_empty() { t.clone() } else { peel(&args[0]) }
            "Arc" => con1("Rc", args[0].clone()),
            "ArcWeak" => con1("Weak", args[0].clone()),
            _ => t.clone(),
        },
        Ty::Ref(x) => ref_to(peel(x)),
        Ty::RefMut(x) => mut_to(peel(x)),
        Ty::Tag(_, x) => peel(x),
        _ => t.clone(),
    }
}

fn keep_own(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if ["dynfn", "fnptr", "fnitem", "closure", "once", "given", "also"].contains(&n.as_str()) || n == "Pin" && !args.is_empty() => keep_own(&args[0]),
        Ty::Ref(x) => ref_to(keep_own(x)),
        Ty::RefMut(x) => mut_to(keep_own(x)),
        Ty::Tag(_, x) => keep_own(x),
        _ => t.clone(),
    }
}

fn name_in(t: &Ty) -> &str {
    match t {
        Ty::Con(n, args) if args.is_empty() => n,
        Ty::Con(n, args) => match n.as_str() {
            "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => name_in(&args[0]),
            "Pin" => if args.is_empty() { n } else { name_in(&args[0]) }
            "Arc" => "Rc",
            "ArcWeak" => "Weak",
            _ => n,
        },
        Ty::Param(n) => n,
        Ty::Ref(t) | Ty::RefMut(t) | Ty::Tag(_, t) => name_in(t),
        Ty::Fn(_, _) => "fn",
        Ty::Var(_) | Ty::Proj(_, _, _) => "_",
    }
}

// See ImplInfo::head.
fn head_of(t: &Ty) -> String {
    match t {
        Ty::Param(n) if n != "Self" => "*".to_string(),
        Ty::Ref(t) | Ty::RefMut(t) | Ty::Tag(_, t) => head_of(t),
        Ty::Con(n, args) if ["Box", "dynfn", "fnptr", "fnitem", "closure", "once", "given", "AssertUnwindSafe", "also", "Pin"].contains(&n.as_str()) && !args.is_empty() => head_of(&args[0]),
        Ty::Var(_) | Ty::Proj(_, _, _) => "*".to_string(),
        _ => name_in(t).to_string(),
    }
}

impl ImplInfo {
    // For a type called `name`, or _ if that is not known yet.
    fn could_be(&self, name: &str) -> bool {
        self.head == name || self.head == "*" || name == "_"
    }
}

// Is this a Self, or something of std's with one in it?
fn gives_self(t: &Ty) -> bool {
    match t {
        Ty::Param(n) => n == "Self",
        Ty::Con(n, args) => ["tuple", "Option", "Result", "Vec", "Box"].contains(&n.as_str()) && args.iter().any(gives_self),
        Ty::Ref(x) | Ty::RefMut(x) => gives_self(x),
        _ => false,
    }
}

// Does this mention `Self::Something`?
fn names_self(t: &Ty) -> bool {
    match t {
        Ty::Proj(b, _, _) => matches!(&**b, Ty::Param(n) if n == "Self") || names_self(b),
        Ty::Con(_, args) => args.iter().any(names_self),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => names_self(x),
        _ => false,
    }
}

fn result_args(t: &Ty) -> Option<Vec<Ty>> {
    match t {
        Ty::Con(n, args) if n == "Result" => Some(args.clone()),
        _ => None,
    }
}

// The `impl Fn()` that a function returns is a closure, too, and nobody will find out which.
fn unnamed_closures(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if n == "closure" && args.len() == 1 => Ty::Con(n.clone(), vec![args[0].clone(), con("?")]),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(unnamed_closures).collect()),
        other => other.clone(),
    }
}

// With something harmless for what is not known yet.
fn settled(t: &Ty) -> Ty {
    match t {
        Ty::Var(_) => unit(),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(settled).collect()),
        other => other.clone(),
    }
}

pub fn con_name(t: &Ty) -> String {
    name_in(t).to_string()
}

// The key methods are filed under. `impl Add for &V` and `impl Add for V` are different places.
// Where impls for `T`, `&T` and so on may be found for this type, besides its own key.
// Methods std.rsi has for every integer, but Rust only for some; or for none, yet.
fn lacks(int: &str, name: &str) -> bool {
    let bytes = name.contains("ascii") || name == "is_utf8_char_boundary";
    let nowhere = name == "widening_mul" || name == "checked_div_exact";
    let unsigned = [
        "checked_signed_diff", "next_power_of_two", "checked_next_power_of_two", "is_power_of_two", "funnel_shl", "funnel_shr", "is_multiple_of",
        "bit_width", "div_ceil", "next_multiple_of", "checked_next_multiple_of", "carrying_add", "borrowing_sub", "carrying_mul", "carrying_mul_add",
    ];
    let signed = ["checked_isqrt", "saturating_neg", "unchecked_neg", "signum", "is_positive", "is_negative"];
    nowhere || bytes && int != "u8" || if is_int(int) && !is_signed(int) {
        name.ends_with("abs") || name.ends_with("_unsigned") || signed.contains(&name)
    } else {
        name.ends_with("_signed") || unsigned.contains(&name)
    }
}

pub fn blanket_keys(t: &Ty) -> Vec<String> {
    let mut out = match t {
        Ty::Tag(_, t) => return blanket_keys(t),
        Ty::Ref(x) => blanket_keys(x).into_iter().map(|k| format!("&{}", k)).collect(),
        Ty::RefMut(x) => blanket_keys(x).into_iter().map(|k| format!("&mut {}", k)).collect(),
        _ => Vec::new(),
    };
    out.push("*".to_string());
    out
}

pub fn keys_of(t: &Ty) -> Vec<String> {
    let mut out = vec![key_of(t)];
    out.extend(blanket_keys(t));
    out
}

pub fn key_of(t: &Ty) -> String {
    match t {
        Ty::Tag(_, t) => key_of(t),
        Ty::Ref(t) => format!("&{}", key_of(t)),
        Ty::RefMut(t) => format!("&mut {}", key_of(t)),
        Ty::Param(n) if n != "Self" => "*".to_string(),
        Ty::Con(n, _) if is_own(t) => n.clone(),
        other => con_name(other),
    }
}

// Box and Arc: marks that make a type of its own, which can have impls that what is in it, or an
// Rc, does not. Everything else about them is what is underneath.
pub fn is_own(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, _) if n == "Box" || n == "Arc" || n == "ArcWeak" || n == "AssertUnwindSafe")
}

// A trait object itself, not a Box of one or a reference to one: those can have impls of their own.
pub fn is_dyn(t: &Ty) -> bool {
    match t {
        Ty::Con(n, _) => n.starts_with("dyn "),
        Ty::Tag(_, x) => is_dyn(x),
        _ => false,
    }
}

fn is_arc(t: &Ty) -> bool {
    is_mark(t, "Arc") || is_mark(t, "ArcWeak")
}

// What is in a Box; the Rc that an Arc amounts to.
pub fn peel_one(t: &Ty) -> Ty {
    unmark(t).unwrap_or(t.clone())
}

// Where std.rsi says Rc, for an Arc.
fn arced(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) => {
            let name = match n.as_str() {
                "Rc" => "Arc",
                "Weak" => "ArcWeak",
                _ => n,
            };
            Ty::Con(name.to_string(), args.iter().map(|a| arced(a)).collect())
        }
        Ty::Ref(x) => ref_to(arced(x)),
        Ty::RefMut(x) => mut_to(arced(x)),
        Ty::Fn(args, r) => Ty::Fn(args.iter().map(|a| arced(a)).collect(), Box::new(arced(r))),
        other => other.clone(),
    }
}

// Is this exactly that, marks included?
pub fn is_mark(t: &Ty, name: &str) -> bool {
    match t {
        Ty::Con(n, _) => n == name,
        _ => false,
    }
}

pub fn is_con(t: &Ty, name: &str) -> bool {
    match t {
        Ty::Tag(_, t) => is_con(t, name),
        Ty::Con(_, _) => name_in_con(t, name),
        _ => false,
    }
}

fn name_in_con(t: &Ty, name: &str) -> bool {
    match t {
        Ty::Con(n, args) => match n.as_str() {
            "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => is_con(&args[0], name),
            "Pin" => if args.is_empty() { n == name } else { is_con(&args[0], name) }
            "Arc" => name == "Rc",
            "ArcWeak" => name == "Weak",
            _ => n == name,
        },
        _ => false,
    }
}

// `a..b` and its five siblings: one Ruby Range, but different types to whoever implements traits.
pub fn is_range(t: &Ty) -> bool {
    match t {
        Ty::Con(n, _) => ["Range", "RangeInclusive", "RangeFrom", "RangeTo", "RangeToInclusive", "RangeFull"].contains(&n.as_str()),
        _ => false,
    }
}

// Can `v[t]` be a slice? With std::range's new types, too.
pub fn cuts(t: &Ty) -> bool {
    is_range(t) || con_name(t).starts_with("std::range::Range") || is_bounds(t)
}

// `(Bound<usize>, Bound<usize>)`, which is a range as well.
pub fn is_bounds(t: &Ty) -> bool {
    matches!(t, Ty::Con(n, args) if n == "tuple" && args.len() == 2 && args.iter().all(|a| con_name(a) == "Bound"))
}

pub fn range_type(from: bool, to: bool, inclusive: bool) -> &'static str {
    match (from, to, inclusive) {
        (true, true, false) => "Range",
        (true, true, true) => "RangeInclusive",
        (true, false, _) => "RangeFrom",
        (false, true, false) => "RangeTo",
        (false, true, true) => "RangeToInclusive",
        (false, false, _) => "RangeFull",
    }
}

pub fn op_method(op: &str) -> &str {
    match op {
        "+" => "add",
        "-" => "sub",
        "*" => "mul",
        "/" => "div",
        "%" => "rem",
        "&" => "bitand",
        "|" => "bitor",
        "^" => "bitxor",
        "<<" => "shl",
        ">>" => "shr",
        "+=" => "add_assign",
        "-=" => "sub_assign",
        "*=" => "mul_assign",
        "/=" => "div_assign",
        "%=" => "rem_assign",
        "&=" => "bitand_assign",
        "|=" => "bitor_assign",
        "^=" => "bitxor_assign",
        "<<=" => "shl_assign",
        ">>=" => "shr_assign",
        _ => "",
    }
}

// Numbers and the like: things Ruby never changes in place.
pub fn scalar(t: &Ty) -> bool {
    let n = con_name(t);
    !is_borrow(t) && (is_int(&n) || is_float(&n) || ["bool", "char", "()"].contains(&n.as_str()))
}

fn is_borrow(t: &Ty) -> bool {
    match t {
        Ty::Tag(_, t) => is_borrow(t),
        Ty::Ref(_) | Ty::RefMut(_) => true,
        _ => false,
    }
}

pub fn op_trait(method: &str) -> &str {
    match method {
        "add" => "Add",
        "sub" => "Sub",
        "mul" => "Mul",
        "div" => "Div",
        "rem" => "Rem",
        "bitand" => "BitAnd",
        "bitor" => "BitOr",
        "bitxor" => "BitXor",
        "shl" => "Shl",
        "shr" => "Shr",
        "add_assign" => "AddAssign",
        "sub_assign" => "SubAssign",
        "mul_assign" => "MulAssign",
        "div_assign" => "DivAssign",
        "rem_assign" => "RemAssign",
        "bitand_assign" => "BitAndAssign",
        "bitor_assign" => "BitOrAssign",
        "bitxor_assign" => "BitXorAssign",
        "shl_assign" => "ShlAssign",
        "shr_assign" => "ShrAssign",
        "eq" | "ne" => "PartialEq",
        "partial_cmp" | "lt" | "le" | "gt" | "ge" => "PartialOrd",
        "neg" => "Neg",
        "not" => "Not",
        "index" => "Index",
        _ => "",
    }
}

pub fn strip(t: &Ty) -> Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t.clone(),
        Ty::Con(n, args) => match n.as_str() {
            "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => strip(&args[0]),
            "Pin" => if args.is_empty() { t.clone() } else { strip(&args[0]) }
            "Arc" => con1("Rc", args[0].clone()),
            "ArcWeak" => con1("Weak", args[0].clone()),
            _ => t.clone(),
        },
        Ty::Tag(_, inner) if is_borrow(inner) => strip(inner),
        Ty::Ref(inner) | Ty::RefMut(inner) => strip(inner),
        _ => t.clone(),
    }
}

pub fn find_mut(t: &Ty) -> Option<Ty> {
    match t {
        Ty::RefMut(inner) => Some(*inner.clone()),
        Ty::Con(_, args) => args.iter().find_map(|a| find_mut(a)),
        Ty::Fn(args, ret) => args.iter().find_map(|a| find_mut(a)).or_else(|| find_mut(ret)),
        _ => None,
    }
}

// What is in a Box, however deep.
fn unboxed(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Con(n, args) if n == "Box" => Some(unboxed(&args[0]).unwrap_or(args[0].clone())),
        _ => None,
    }
}

// `char_indices` gives a CharIndices.
fn camel(name: &str) -> String {
    name.split('_').map(|w| w[..1].to_uppercase() + &w[1..]).collect()
}

pub fn unborrowed(t: &Ty) -> &Ty {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => unborrowed(x),
        other => other,
    }
}

pub fn ref_to(t: Ty) -> Ty {
    Ty::Ref(Box::new(t))
}

pub fn mut_to(t: Ty) -> Ty {
    Ty::RefMut(Box::new(t))
}

impl Cx {
    // ---- declarations ----

    pub fn declare(&mut self, p: &Program, user: bool) {
        for s in p.structs.iter().filter(|s| native(&s.name).is_empty()) {
            if user {
                self.user_types.insert(s.name.clone());
            }
            self.structs.insert(s.name.clone(), s.clone());
        }
        for e in &p.enums {
            if user {
                self.user_types.insert(e.name.clone());
            }
            self.enums.insert(e.name.clone(), e.clone());
        }
        for a in &p.aliases {
            self.aliases.insert(a.name.clone(), a.clone());
        }
        for t in &p.traits {
            self.traits.insert(t.name.clone(), t.clone());
            if !user {
                self.std_traits.insert(t.name.clone());
            }
            for f in &t.fns {
                self.trait_methods.entry(f.name.clone()).or_insert_with(Vec::new).push(t.name.clone());
            }
        }
        if user {
            self.editions = p.editions.clone();
            self.closure_rets = p.closure_rets.clone();
            self.pat_gens = p.pat_gens.clone();
            self.lengths = p.lengths.clone();
            self.fmt_scopes = p.fmt_scopes.clone();
            self.macro_since = p.macro_since.clone();
            self.trait_blocks = p.trait_blocks.clone();
            self.homes = p.homes.clone();
            let mut seen = HashSet::new();
            for im in &p.impls {
                if let (Some(tr), Ty::Con(n, a)) = (&im.trait_ty, unborrowed(&im.self_ty)) {
                    self.iter_kinds = self.iter_kinds || n == "Iter" && a.len() == 3 && !seen.insert(con_name(tr));
                }
            }
            for s in p.structs.iter().filter(|s| s.fields.iter().any(|f| has_proj(&f.ty)) && !s.generics.is_empty()) {
                self.scope = s.generics.clone();
                let fields = s.fields.iter().map(|f| FieldDef { ty: self.with_traits(&f.ty), ..f.clone() }).collect();
                if let Some(s) = self.structs.get_mut(&s.name) {
                    s.fields = fields;
                }
            }
            for e in p.enums.iter().filter(|e| e.variants.iter().any(|v| v.fields.iter().any(|f| has_proj(&f.ty)))) {
                self.scope = e.generics.clone();
                let lists: Vec<Vec<FieldDef>> = e.variants.iter().map(|v| v.fields.iter().map(|f| FieldDef { ty: self.with_traits(&f.ty), ..f.clone() }).collect()).collect();
                for (v, fields) in self.enums.get_mut(&e.name).unwrap().variants.iter_mut().zip(lists) {
                    v.fields = fields;
                }
            }
            self.scope = Vec::new();
        }
    }

    // `struct Buffer<T, N: Length<T>> { data: N::Array }`: that is <N as Length<T>>::Array. Once N is a type, nobody
    // could tell of which `Length<_>`.
    fn with_traits(&self, t: &Ty) -> Ty {
        match t {
            Ty::Proj(b, name, None) => {
                let of = if let Ty::Con(p, _) = b.as_ref() { self.declared_trait(p, name).filter(|t| self.is_user_trait(&con_name(t))) } else { None };
                Ty::Proj(Box::new(self.with_traits(b)), name.clone(), of.map(Box::new))
            }
            Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(|a| self.with_traits(a)).collect()),
            Ty::Ref(x) => ref_to(self.with_traits(x)),
            Ty::RefMut(x) => mut_to(self.with_traits(x)),
            Ty::Fn(args, r) => Ty::Fn(args.iter().map(|a| self.with_traits(a)).collect(), Box::new(self.with_traits(r))),
            other => other.clone(),
        }
    }

    pub fn is_user(&self, name: &str) -> bool {
        self.user_types.contains(name)
    }

    // A type whose `impl`s are Rust code, whoever wrote it.
    pub fn in_rust(&self, name: &str) -> bool {
        self.is_user(name) || !native(name).is_empty()
    }

    // Generics stand for themselves while signatures are read.
    pub fn open(&mut self, generics: &Vec<Generic>, self_ty: &Ty) {
        self.env = HashMap::new();
        self.scope = generics.clone();
        for g in generics {
            self.env.insert(g.name.clone(), Ty::Param(g.name.clone()));
        }
        self.env.insert("Self".to_string(), self_ty.clone());
    }

    pub fn lower_bounds(&self, generics: &Vec<Generic>) -> Vec<Generic> {
        let mut out = Vec::new();
        for g in generics {
            let bounds = g.bounds.iter().map(|b| self.lower(b)).collect();
            out.push(Generic { name: g.name.clone(), bounds, const_ty: g.const_ty.clone(), default: None, maybe_unsized: g.maybe_unsized, called: g.called.clone() });
        }
        out
    }

    pub fn add_sig(&mut self, f: &Rc<FnDef>, owner: &str, trait_name: &str, trait_args: &Vec<Ty>, outer: &Vec<Generic>, user: bool, in_trait: bool) -> usize {
        let saved = self.env.clone();
        for g in &f.generics {
            self.env.insert(g.name.clone(), Ty::Param(g.name.clone()));
        }
        let mut all = outer.clone();
        all.extend(f.generics.clone());
        self.scope = all.clone();
        if in_trait {
            let args = outer.iter().map(|g| con(&g.name)).collect();
            self.scope.push(Generic { name: "Self".to_string(), bounds: vec![Ty::Con(trait_name.to_string(), args)], const_ty: None, default: None, maybe_unsized: false, called: String::new() });
        }
        let ret = self.lower(&f.ret);
        let sig = Sig {
            name: f.name.clone(),
            owner: owner.to_string(),
            trait_name: trait_name.to_string(),
            trait_args: trait_args.clone(),
            generics: all.iter().map(|g| g.name.clone()).collect(),
            n_impl: outer.len(),
            bounds: self.lower_bounds(&all),
            self_kind: f.self_kind,
            self_ty: self.env["Self"].clone(),
            recv: f.self_ty.as_ref().map(|t| self.lower(t)).filter(|t| !is_mark(t, "Box") && *t != self.env["Self"]),
            params: f.params.iter().map(|p| self.lower(p.ty.as_ref().unwrap())).collect(),
            never: f.ret == Ty::Param("!".to_string()),
            ret: if f.is_async { con1("Future", ret) } else { ret },
            rb: f.rb.clone(),
            user,
            has_body: f.body.is_some(),
            in_trait,
        };
        self.env = saved;
        self.sigs.push(Rc::new(sig));
        self.rnames.push(String::new());
        self.defs.push(Rc::clone(f));
        let id = self.sigs.len() - 1;
        if owner.is_empty() {
            self.fns.insert(f.name.clone(), id);
        } else {
            self.methods.entry(format!("{}::{}", owner, f.name)).or_insert_with(Vec::new).push(id);
            if owner.ends_with('*') {
                self.for_any.insert(f.name.clone());
            }
            if user {
                *self.named.entry(f.name.clone()).or_insert(0) += 1;
            }
        }
        id
    }

    pub fn add_impl(&mut self, im: &ImplDef, trait_name: &str, self_ty: &Ty, user: bool) {
        let mut assoc = Vec::new();
        for a in &im.assoc {
            assoc.push(FieldDef { name: a.name.clone(), ty: self.lower(&a.ty), seen_in: None });
        }
        let args = match &im.trait_ty {
            Some(Ty::Con(_, args)) => args.iter().map(|a| self.lower(a)).collect(),
            _ => Vec::new(),
        };
        let info = ImplInfo {
            trait_name: trait_name.to_string(),
            args,
            self_ty: self_ty.clone(),
            head: head_of(self_ty),
            bounds: self.lower_bounds(&im.generics),
            assoc,
            user,
        };
        for a in &info.assoc {
            self.with_assoc.entry(a.name.clone()).or_insert_with(Vec::new).push(info.clone());
        }
        if user {
            self.heads.entry(trait_name.to_string()).or_insert_with(HashSet::new).insert(info.head.clone());
        }
        self.impls.entry(trait_name.to_string()).or_insert_with(Vec::new).push(info);
    }

    // `const PLAIN: u8 = Config::PLAIN.encode(); impl Format<PLAIN> { .. }`: what PLAIN is takes functions that
    // are known only once everything has been read.
    pub fn name_constants(&mut self) {
        let names = std::mem::take(&mut *self.too_soon.borrow_mut());
        let known: HashMap<String, Ty> = names.into_iter().map(|n| { let t = self.lower(&con(&n)); (n, t) }).filter(|(n, t)| !is_con(t, n)).collect();
        if known.is_empty() {
            return;
        }
        let all = |list: &mut Vec<Ty>| list.iter_mut().for_each(|t| *t = subst_con(t, &known));
        for old in self.sigs.iter_mut().filter(|s| s.user) {
            let mut s = (**old).clone();
            s.self_ty = subst_con(&s.self_ty, &known);
            s.ret = subst_con(&s.ret, &known);
            s.recv = s.recv.as_ref().map(|t| subst_con(t, &known));
            all(&mut s.trait_args);
            all(&mut s.params);
            *old = Rc::new(s);
        }
        for i in self.impls.values_mut().chain(self.with_assoc.values_mut()).flatten().filter(|i| i.user) {
            i.self_ty = subst_con(&i.self_ty, &known);
            all(&mut i.args);
        }
        for c in self.const_list.values_mut().flatten() {
            c.self_ty = subst_con(&c.self_ty, &known);
            all(&mut c.trait_args);
        }
        for t in self.consts.values_mut() {
            *t = subst_con(t, &known);
        }
    }

    // Which of std's iterators `name` of an `owner` gives. Where this does not know, nobody may ask: see `Gen::instance`.
    fn with_kind(&self, owner: &str, name: &str, recv: &Ty, r: Ty) -> Ty {
        let r = self.shallow(&r);
        let Ty::Con(n, args) = &r else { return r };
        if n != "Iter" || args.len() > 2 {
            return r;
        }
        let from = self.shallow(recv);
        let from = unborrowed(&from).clone();
        let item = self.shallow(&args[0]);
        let from_name = con_name(&from);
        let each = match &item {
            _ if name == "iter" || name == "iter_mut" => camel(name),
            Ty::Ref(_) if name == "into_iter" => "Iter".to_string(), // or a Vec of references, by itself
            Ty::RefMut(_) if name == "into_iter" => "IterMut".to_string(),
            _ => camel(name),
        };
        let unsure = name == "into_iter" && matches!(&item, Ty::Ref(_) | Ty::RefMut(_)) && crate::program::con_args(&from).iter().any(|a| matches!(self.shallow(a), Ty::Ref(_) | Ty::RefMut(_) | Ty::Var(_)));
        let kind = match from_name.as_str() {
            _ if unsure => return r,
            "Iter" if name == "into_iter" || name == "clone" => match crate::program::con_args(&from).get(2) {
                Some(k) => con_name(k),
                None => return r,
            },
            "Iter" | "Range" | "RangeInclusive" | "RangeFrom" => format!("iter::{}", camel(name)),
            "str" | "String" => format!("str::{}", camel(name)),
            "Vec" | "Array" if each != "IntoIter" && name != "drain" => format!("slice::{}", each),
            "Vec" if name == "drain" || !is_slice(&from) => format!("vec::{}", camel(name)),
            "Array" => format!("array::{}", each),
            "Option" => format!("option::{}", each),
            "Result" => format!("result::{}", each),
            "HashMap" => format!("hash_map::{}", each),
            "BTreeMap" => format!("btree_map::{}", each),
            "HashSet" => format!("hash_set::{}", each),
            "BTreeSet" => format!("btree_set::{}", each),
            "VecDeque" => format!("vec_deque::{}", each),
            "LinkedList" => format!("linked_list::{}", each),
            _ if owner == "Iter" => format!("iter::{}", camel(name)),
            _ => return r,
        };
        Ty::Con(n.clone(), vec![args[0].clone(), args.get(1).cloned().unwrap_or(con("_")), con(&kind)])
    }

    // ---- lowering ----

    pub fn lower(&self, t: &Ty) -> Ty {
        self.lower_in(t, &self.env)
    }

    pub fn lower_in(&self, t: &Ty, env: &HashMap<String, Ty>) -> Ty {
        match t {
            Ty::Con(name, args) => {
                if let Some(t) = env.get(name) {
                    return t.clone();
                }
                if args.is_empty() && self.const_vals.contains_key(name) && !self.structs.contains_key(name) && !self.enums.contains_key(name) {
                    // `[u8; TAIL_BYTES]`
                    let n = self.constant_in(&self.const_vals[name], &HashMap::new());
                    let failed = self.gave_up.replace(false);
                    let n = n.filter(|_| !failed);
                    if self.reading && n.is_none() {
                        self.too_soon.borrow_mut().insert(name.clone());
                    }
                    return n.map(|n| con(&format!("#{}", n))).unwrap_or(t.clone());
                }
                if name.starts_with("#?") {
                    let k: usize = name[2..].parse().unwrap();
                    // `[T; N * 2]` waits until N is known.
                    let n = self.constant_in(&self.lengths[k], env);
                    let failed = self.gave_up.replace(false);
                    return n.filter(|_| !failed).map(|n| con(&format!("#{}", n))).unwrap_or(t.clone());
                }
                if args.len() == 3 && !self.iter_kinds && name == "Iter" {
                    let plain = is_con(&args[1], "_");
                    return Ty::Con(name.clone(), args[..if plain { 1 } else { 2 }].iter().map(|a| self.lower_in(a, env)).collect());
                }
                if let Some(a) = self.aliases.get(name) {
                    let mut map = HashMap::new();
                    for (g, arg) in a.generics.iter().zip(args) {
                        map.insert(g.name.clone(), self.lower_in(arg, env));
                    }
                    for g in a.generics.iter().skip(args.len()) {
                        let t = g.default.as_ref().map(|d| self.lower_in(&subst_con(d, &map), env)).unwrap_or(con("_"));
                        map.insert(g.name.clone(), t);
                    }
                    if a.generics.is_empty() && !args.is_empty() {
                        return self.lower_in(&Ty::Con(con_name(&a.ty), args.clone()), env);
                    }
                    let body = subst_con(&a.ty, &map);
                    return self.lower_in(&body, &HashMap::new());
                }
                // (No guards: then Ruby finds the arm by one look into a table.)
                match name.as_str() {
                    "LazyCell" | "LazyLock" => if !args.is_empty() {
                        let (cell, lock) = self.lazy.get();
                        self.lazy.set((cell || name == "LazyCell", lock || name == "LazyLock"));
                        return con1("Lazy", self.lower_in(&args[0], env));
                    }
                    "ControlFlow" => if args.len() == 1 {
                        return Ty::Con(name.clone(), vec![self.lower_in(&args[0], env), unit()]);
                    }
                    "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" => if args.len() == 1 {
                        return con1("Guard", self.lower_in(&args[0], env));
                    }
                    "ScopedJoinHandle" => if args.len() == 1 {
                        return con1("JoinHandle", self.lower_in(&args[0], env));
                    }
                    "c_int" => return con("i32"),
                    "c_uint" => return con("u32"),
                    "c_long" | "c_longlong" => return con("i64"),
                    "c_double" => return con("f64"),
                    "c_float" => return con("f32"),
                    "c_char" => return con("i8"),
                    // Without anyone looking at addresses, a raw pointer is as good as `&mut`; null is nil.
                    "*ptr" | "NonNull" => if !self.low {
                        return mut_to(self.lower_in(&args[0], env));
                    }
                    _ => {}
                }
                let mut out: Vec<Ty> = args.iter().map(|a| self.lower_in(a, env)).collect();
                // `Grid<T>` may leave out parameters that have a default.
                let generics = match (self.structs.get(name), self.enums.get(name)) {
                    (Some(s), _) => &s.generics,
                    (_, Some(e)) => &e.generics,
                    _ => return Ty::Con(name.clone(), out),
                };
                if out.len() < generics.len() && generics[out.len()].default.is_some() {
                    let mut map: HashMap<String, Ty> = generics.iter().map(|g| g.name.clone()).zip(out.iter().cloned()).collect();
                    for g in generics.iter().skip(args.len()) {
                        let t = g.default.as_ref().map(|d| self.lower_in(d, &map)).unwrap_or(con("_"));
                        map.insert(g.name.clone(), t.clone());
                        out.push(t);
                    }
                }
                Ty::Con(name.clone(), out)
            }
            Ty::Ref(inner) => ref_to(self.lower_in(inner, env)),
            Ty::RefMut(inner) => mut_to(self.lower_in(inner, env)),
            Ty::Tag(n, inner) => Ty::Tag(n.clone(), Box::new(self.lower_in(inner, env))),
            Ty::Fn(args, ret) => {
                Ty::Fn(args.iter().map(|a| self.lower_in(a, env)).collect(), Box::new(self.lower_in(ret, env)))
            }
            Ty::Proj(base, name, of) => {
                let b = self.lower_in(base, env);
                let of = match (of, &b) {
                    (Some(t), _) => Some(Box::new(self.lower_in(t, env))),
                    // Signatures are read before anything is concrete: only the bounds can tell.
                    (None, Ty::Param(p)) => self.declared_trait(p, name).map(|t| Box::new(self.lower_in(&t, env))),
                    (None, Ty::Con(g, args)) if g == "gat~" => match &args[0] {
                        Ty::Param(p) => self.declared_trait(p, name).map(|t| Box::new(self.lower_in(&t, env))),
                        _ => None,
                    },
                    (None, Ty::Var(_)) => match base.as_ref() {
                        // A field's type, in a struct whose arguments are still to be found out.
                        Ty::Con(p, _) => self.declared_trait(p, name).map(|t| Box::new(self.lower_in(&t, env))),
                        _ => None,
                    },
                    (None, _) => None,
                };
                self.projection(b, name, of)
            }
            other => other.clone(),
        }
    }

    // <base as of>::name, worked out if it can be.
    // `M::Output<T>` may be a `()` that has forgotten its T. A tag remembers it, so that where one of
    // them has to be another, their Ts are the same.
    fn projection_with(&self, whole: Ty, name: &str, of: Option<Box<Ty>>) -> Ty {
        let Ty::Con(_, args) = &whole else { return whole };
        if self.reading {
            return Ty::Proj(Box::new(whole), name.to_string(), of); // what it is instead says less
        }
        let given = args[1..].to_vec();
        match self.projection(args[0].clone(), name, of) {
            Ty::Proj(_, name, of) => Ty::Proj(Box::new(whole), name, of),
            t => {
                let places: HashMap<String, Ty> = given.iter().enumerate().map(|(i, t)| (format!("gat#{}", i), t.clone())).collect();
                let t = self.renormalize(&subst_con(&t, &places));
                self.serial.set(self.serial.get() + 1);
                let n = self.serial.get();
                self.gats.borrow_mut().insert(n, (format!("{}::{}", show(&self.full(&args[0])), name), given));
                Ty::Tag(format!("gat~{}", n), Box::new(t))
            }
        }
    }

    fn projection(&self, base: Ty, name: &str, of: Option<Box<Ty>>) -> Ty {
        // `type Doubles<I> = By<I, <I as Iterator>::Item>`, and only `Doubles::new(..)` was written.
        if is_con(&base, "_") {
            return base;
        }
        if is_con(&base, "gat~") {
            return self.projection_with(base, name, of);
        }
        let tag = self.tag_of(&base);
        let of = match (of, &tag) {
            (None, Some(tag)) => self.assoc_trait(tag, name).map(|t| Box::new(t)),
            (of, _) => of,
        };
        match self.project(&base, name, of.as_deref()) {
            Some(t) => match tag {
                Some(tag) => self.with_tag(&tag, name, t),
                None => t,
            },
            None => Ty::Proj(Box::new(base), name.to_string(), of),
        }
    }

    // Which of the bounds on `param` has an associated type called `name`.
    fn declared_trait(&self, param: &str, name: &str) -> Option<Ty> {
        for (of, bound) in bounds_in(&self.scope) {
            if of != Ty::Param(param.to_string()) && !is_con(&of, param) {
                continue;
            }
            let mut todo = vec![bound];
            let mut seen = 0;
            while seen < todo.len() {
                let b = todo[seen].clone();
                seen += 1;
                if let Ty::Con(tr, args) = &b {
                    if let Some(def) = self.traits.get(tr) {
                        if def.assoc.iter().any(|a| a.name == name) {
                            return Some(b.clone());
                        }
                        let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                        for s in &def.supers {
                            let s = subst_con(s, &map);
                            if !todo.contains(&s) {
                                todo.push(s);
                            }
                        }
                    } else if std_assoc(tr, name) {
                        return Some(b.clone());
                    }
                }
            }
        }
        None
    }

    // Does `t` fit the pattern `p`, whose type parameters may stand for anything?
    pub fn matches(&self, p: &Ty, t: &Ty, map: &mut HashMap<String, Ty>) -> bool {
        let exact = self.root(t);
        let renamed;
        let mut t = self.bare(t);
        if is_own(t) {
            renamed = self.shallow(t);
            t = &renamed;
        }
        if is_own(p) {
            // Only a Box is a Box; but where inference has lost sight of one, it says so.
            return match (p, exact) {
                (Ty::Con(n, x), Ty::Con(m, y)) if n == m && is_own(exact) => self.matches(&x[0], &y[0], map),
                (_, Ty::Var(v)) => self.kinds[*v] == 'a',
                _ => self.lenient.get() && self.matches(&peel_one(p), t, map),
            };
        }
        if is_own(exact) && !self.lenient.get() && matches!(p, Ty::Con(_, _) | Ty::Ref(_) | Ty::RefMut(_)) {
            return false;
        }
        if let Some(p) = unmark(p) {
            return self.matches(&p, t, map);
        }
        match (p, t) {
            (Ty::Param(n), _) => {
                if let Some(old) = map.get(n) {
                    let old = old.clone();
                    if let (Ty::Var(v), false) = (self.shallow(&old), matches!(t, Ty::Var(_))) {
                        if self.kinds[v] == 'a' {
                            map.insert(n.clone(), exact.clone());
                            return true;
                        }
                    }
                    return old == *exact || (old != *p && self.matches(&old, exact, map));
                }
                map.insert(n.clone(), exact.clone());
                true
            }
            (Ty::Con(n, _), Ty::Var(v)) if n != "_" => match self.kinds[*v] {
                'i' => is_int(n) || n == "Int",
                'f' => is_float(n),
                _ => true,
            },
            (Ty::Tag(_, p), _) => self.matches(p, t, map),
            (Ty::Ref(_) | Ty::RefMut(_) | Ty::Fn(_, _), Ty::Var(v)) if self.kinds[*v] != 'a' => false,
            // A `T` that is some float already, though not yet which, is no `V2<f64>`.
            (Ty::Var(_), Ty::Con(_, _) | Ty::Ref(_) | Ty::RefMut(_) | Ty::Fn(_, _)) if !is_con(t, "_") => match self.root(p) {
                Ty::Var(v) => self.kinds[*v] == 'a' || matches!(t, Ty::Con(m, _) if if self.kinds[*v] == 'f' { is_float(m) } else { is_int(m) || m == "Int" }),
                known => self.matches(known, t, map),
            },
            (_, Ty::Var(_)) | (Ty::Var(_), _) | (Ty::Proj(_, _, _), _) => true,
            (Ty::Con(m, _), _) | (_, Ty::Con(m, _)) if m == "_" => true,
            (Ty::Con(n, xs), Ty::Con(m, ys)) => {
                if n != m || n == "tuple" && xs.len() != ys.len() {
                    return false;
                }
                if self.iter_kinds && n == "Iter" {
                    return self.matches(&xs[0], &ys[0], map) && (xs.len() < 3 || ys.len() < 3 || xs[2] == ys[2]);
                }
                for (x, y) in xs.iter().zip(ys) {
                    if !self.matches(x, y, map) {
                        return false;
                    }
                }
                true
            }
            // Writing to a `&mut Vec<u8>` makes it longer, writing to a `&mut [u8]` does not.
            (Ty::RefMut(a), Ty::RefMut(b)) if is_con(a, "Vec") && is_con(&self.shallow(b), "Vec") && is_slice(a) != is_slice(&self.shallow(b)) => false,
            (Ty::Ref(a), Ty::Ref(b)) | (Ty::RefMut(a), Ty::RefMut(b)) => self.matches(a, b, map),
            (Ty::Fn(xs, _), Ty::Fn(ys, _)) => xs.len() == ys.len(),
            _ => false,
        }
    }

    pub fn bounds_hold(&self, bounds: &Vec<Generic>, map: &HashMap<String, Ty>) -> bool {
        for (of, b) in bounds_in(bounds) {
            let t = match &of {
                Ty::Param(n) => match map.get(n) {
                    Some(t) => t.clone(),
                    None => continue,
                },
                other => self.renormalize(&subst(other, map)),
            };
            let ok = match (&t, &b) {
                (Ty::Proj(_, _, _), _) => true,
                (_, Ty::Con(n, args)) => {
                    // What is still to be found out, like a method's own parameters, can be anything.
                    let args: Vec<Ty> = args.iter().map(|a| {
                        let a = subst(a, map);
                        blank_params(&if has_proj(&a) { self.renormalize(&a) } else { a }) // `R: Convert<I::Item>`
                    }).collect();
                    // `I: Iterator<Item = X>` comes as `Iterator<X>`.
                    let items = ["Iterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator"].contains(&n.as_str());
                    // Of `Sub<Days>` and `Sub<Date>`, each with an Output.
                    let plain = Ty::Con(n.clone(), args.iter().filter(|a| !is_binding(a)).cloned().collect());
                    let bound = args.iter().all(|a| {
                        let (have, want) = match a {
                            Ty::Con(name, want) if name.starts_with('=') => (self.project(&t, &name[1..], Some(&plain)), &want[0]),
                            other if items => (self.item_of(&t), other),
                            _ => return true,
                        };
                        match have {
                            Some(Ty::Proj(_, _, _)) | None => true,
                            Some(h) => is_con(want, "_") || self.matches(want, &h, &mut HashMap::new()),
                        }
                    });
                    bound && (self.fits(&t, n, &args) || self.forwards(&t, n))
                }
                // A `&mut F` can be called like the F.
                (_, Ty::Fn(ps, _)) => match self.unreferenced(&t) {
                    Ty::Fn(have, _) => have.len() == ps.len(),
                    Ty::Param(_) | Ty::Var(_) => true, // rustc has seen to it
                    _ => false,
                },
                _ => true,
            };
            if !ok {
                return false;
            }
        }
        true
    }

    // `impl<F: Fn(A) -> R, R> Tr for F`: only the bound says what R is.
    pub fn settle_map(&self, bounds: &Vec<Generic>, map: &mut HashMap<String, Ty>) {
        for (of, b) in bounds_in(bounds) {
            let Ty::Param(n) = &of else { continue };
            let Some(t) = map.get(n).cloned() else { continue };
            let t = if let Ty::Fn(_, _) = &b { self.unreferenced(&t) } else { self.shallow(&t) };
            match (&b, t) {
                (Ty::Fn(ps, r), Ty::Fn(have, out)) => {
                    for (p, h) in ps.iter().zip(&have) {
                        self.matches(p, h, map);
                    }
                    self.matches(r, &out, map);
                }
                (Ty::Con(tr, args), t) => {
                    let plain = Ty::Con(tr.clone(), args.iter().filter(|a| !is_binding(a)).map(|a| blank_params(&subst(a, map))).collect());
                    for a in args {
                        if let Ty::Con(name, want) = a {
                            if name.starts_with('=') {
                                if let Some(have) = self.project(&t, &name[1..], Some(&plain)) {
                                    self.matches(&want[0], &have, map);
                                }
                            }
                        }
                        if let (true, Some(item)) = (tr == "Iterator" || tr == "IntoIterator", self.item_of(&t)) {
                            self.matches(a, &item, map);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn implements(&self, t: &Ty, trait_name: &str) -> bool {
        self.fits(t, trait_name, &Vec::new())
    }

    // Does `t` implement `trait_name<args>`? No arguments: with any.
    pub fn fits(&self, t: &Ty, trait_name: &str, args: &Vec<Ty>) -> bool {
        // Cheap answers first: this is asked all the time. A parameter only shows up here while
        // signatures are read, and rustc has made sure that its bounds are enough.
        if let Ty::Var(_) | Ty::Param(_) = self.shallow(t) {
            return true;
        }
        if !self.impls.contains_key(trait_name) {
            return self.fits_inner(t, trait_name, args);
        }
        let t = self.resolved(t);
        let open = has_var(&t) || args.iter().any(|a| has_var(a));
        let key = format!("{}: {}<{}>", show(&t), trait_name, args.iter().map(|a| show(a)).collect::<Vec<_>>().join(", "));
        if !open {
            if let Some(known) = self.proved.borrow().get(&key) {
                return *known;
            }
        }
        // Something that would follow from itself does not, and nothing real goes this deep.
        if self.proving.borrow().contains(&key) || self.proving.borrow().len() > 40 {
            return false;
        }
        self.proving.borrow_mut().push(key.clone());
        let found = self.fits_inner(&t, trait_name, args);
        self.proving.borrow_mut().pop();
        if !open && self.proving.borrow().is_empty() {
            self.proved.borrow_mut().insert(key, found);
        }
        found
    }

    // `t` with everything known so far filled in, tags left out.
    pub fn resolved(&self, t: &Ty) -> Ty {
        match self.root(t) {
            Ty::Con(n, args) if n == "given" => self.resolved(&args[0]),
            Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(|a| self.resolved(a)).collect()),
            Ty::Ref(x) => ref_to(self.resolved(x)),
            Ty::RefMut(x) => mut_to(self.resolved(x)),
            Ty::Fn(args, r) => Ty::Fn(args.iter().map(|a| self.resolved(a)).collect(), Box::new(self.resolved(r))),
            other => other.clone(),
        }
    }

    fn fits_inner(&self, t: &Ty, trait_name: &str, args: &Vec<Ty>) -> bool {
        let own = self.root(t);
        if is_own(&own) {
            for i in self.impls.get(trait_name).unwrap_or(&Vec::new()) {
                let mut map = HashMap::new();
                let about = is_own(&i.self_ty) || matches!(i.self_ty, Ty::Param(_));
                if about && self.matches(&i.self_ty, &own, &mut map) && (args.is_empty() || self.args_fit(trait_name, &i.args, args, &own, &mut map)) && self.bounds_hold(&i.bounds, &map) {
                    return true;
                }
            }
            // Of the program's own traits a Box has only what it was given.
            return !self.own_trait(trait_name) && self.fits(&peel_one(&own), trait_name, args);
        }
        let t = self.shallow(t);
        if let Ty::Var(_) = t {
            return true;
        }
        if let Some(list) = self.impls.get(trait_name) {
            let name = name_in(&t);
            let slice = is_slice(&t) && self.traits.contains_key(trait_name);
            for i in list.iter().filter(|i| i.could_be(name)) {
                // `impl Put for Vec<u8>` is not for slices.
                if slice && i.user && other_list(&i.self_ty, &t) {
                    continue;
                }
                let mut map = HashMap::new();
                if self.matches(&i.self_ty, &t, &mut map) && (args.is_empty() || self.args_fit(trait_name, &i.args, args, &t, &mut map)) && self.bounds_hold(&i.bounds, &map) {
                    return true;
                }
            }
        }
        let name = con_name(&t);
        if is_float(&name) && ["Eq", "Ord", "Hash"].contains(&trait_name) {
            return false;
        }
        let by_ref = match &t {
            Ty::Ref(_) | Ty::RefMut(_) => true,
            _ => false,
        };
        if name.starts_with("dyn ") && !by_ref {
            return self.trait_reaches(&name[4..], trait_name);
        }
        if self.traits.contains_key(trait_name) && trait_name != "Error" {
            return false;
        }
        if let Some(known) = self.fact(&t, trait_name, args) {
            return known;
        }
        // Std's own types: what they are made of decides.
        if let (Ty::Ref(_), "Clone" | "Copy") = (&t, trait_name) {
            return true;
        }
        let structural = ["Debug", "PartialEq", "Eq", "Hash", "PartialOrd", "Ord", "Clone"].contains(&trait_name);
        if let (Ty::Con(_, args), true) = (&t, structural && !self.is_user(&name)) {
            let shared = trait_name == "Clone" && ["Rc", "Weak", "Sender", "PhantomData"].contains(&name.as_str());
            return shared || args.iter().all(|a| con_name(a).starts_with('#') || self.fits(a, trait_name, &Vec::new()));
        }
        match trait_name {
            "DoubleEndedIterator" | "ExactSizeIterator" | "FusedIterator" => self.fits(&t, "Iterator", &Vec::new()),
            "Iterator" | "Future" if by_ref => match &t {
                Ty::RefMut(x) => self.fits(x, trait_name, &Vec::new()),
                _ => false,
            },
            "Future" => name == "Future",
            "Iterator" => ["Iter", "Range", "RangeInclusive", "RangeFrom"].contains(&name.as_str()),
            // A function is Copy, and a closure can be: nobody wrote down which this is.
            "Copy" => self.is_copy(&settled(&self.resolved(&t))) || matches!(t, Ty::Fn(_, _)),
            "Display" => !self.is_user(&name) && !["Vec", "Array", "HashMap", "Option", "Result", "tuple", "()"].contains(&name.as_str()),
            "Debug" | "PartialEq" | "Eq" | "Hash" | "PartialOrd" | "Ord" | "Default" | "Clone" if self.is_user(&name) => self.derives(&name, trait_name),
            "Error" => name.contains("Error") && !self.is_user(&name),
            "Deref" | "DerefMut" if !by_ref && (["()", "tuple", "bool", "char", "str", "Option", "Result", "Array"].contains(&name.as_str()) || is_slice(&t) || is_int(&name) || is_float(&name)) => false,
            // An iterator, a range or a collection other than a Vec leads nowhere.
            "Deref" | "DerefMut" if !by_ref && ["Iter", "Range", "RangeInclusive", "RangeFrom", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "VecDeque", "LinkedList", "BinaryHeap", "Cell", "RefCell", "Mutex", "RwLock", "Future", "Duration", "Instant"].contains(&name.as_str()) => false,
            // A type of the program's own is made from itself and from what it has a `From` for.
            "Into" if args.first().is_some_and(|to| self.is_user(&con_name(&self.shallow(to)))) => {
                let to = self.shallow(&args[0]);
                !by_ref && con_name(&to) == name || self.impls.get("From").unwrap_or(&Vec::new()).iter().any(|i| {
                    let mut map = HashMap::new();
                    self.matches(&i.self_ty, &to, &mut map) && self.args_fit("From", &i.args, &vec![own.clone()], &to, &mut map) && self.bounds_hold(&i.bounds, &map)
                })
            }
            _ => true,
        }
    }

    // `impl<R: Read> Read for &mut R`, which would only call itself here: `&mut R` is `R` in Ruby.
    pub fn forwards(&self, t: &Ty, trait_name: &str) -> bool {
        match self.shallow(t) {
            Ty::RefMut(x) if ["std::Read", "std::Write", "std::BufRead", "std::Seek", "std::fmt::Write", "Future"].contains(&trait_name) => {
                self.implements(&x, trait_name) || self.forwards(&x, trait_name)
            }
            _ => false,
        }
    }

    // A method of a trait itself, found for a slice only because a Vec has the trait.
    fn only_for_vecs(&self, id: usize, t: &Ty) -> bool {
        let s = &self.sigs[id];
        let has = |i: &ImplInfo| !is_borrow(&i.self_ty) && !is_own(&i.self_ty) && !other_list(&i.self_ty, t) && self.matches(&i.self_ty, t, &mut HashMap::new());
        s.user && s.in_trait && is_slice(t) && self.impls.get(&s.trait_name).is_some_and(|l| !l.iter().any(has))
    }

    // `trait Ext: Shape` with `impl<T: Shape + ?Sized> Ext for T`: a `dyn Shape` has what is in Ext, but not in its table.
    pub fn beside_table(&self, c: &Callee) -> bool {
        let sig = &self.sigs[c.sig];
        match strip(&c.self_ty) {
            Ty::Con(n, _) if sig.in_trait && sig.user && self.traits.contains_key(&sig.trait_name) => {
                n.strip_prefix("dyn ").is_some_and(|tr| self.traits.contains_key(tr) && !self.trait_reaches(tr, &sig.trait_name))
            }
            _ => false,
        }
    }

    fn trait_reaches(&self, from: &str, to: &str) -> bool {
        if from == to || (to == "Iterator" && ["DoubleEndedIterator", "ExactSizeIterator"].contains(&from)) {
            return true;
        }
        match self.traits.get(from) {
            Some(t) => t.supers.iter().any(|s| self.trait_reaches(&con_name(s), to)),
            None => false,
        }
    }

    pub fn derives(&self, name: &str, what: &str) -> bool {
        let what = what.to_string();
        if let Some(s) = self.structs.get(name) {
            return s.derives.contains(&what);
        }
        if let Some(e) = self.enums.get(name) {
            return e.derives.contains(&what);
        }
        false
    }

    pub fn is_copy(&self, t: &Ty) -> bool {
        match t {
            Ty::Ref(_) => true,
            Ty::Con(n, args) => {
                if is_int(n) || is_float(n) || ["bool", "char", "()", "ThreadId", "TypeId"].contains(&n.as_str()) {
                    return true;
                }
                match n.as_str() {
                    "tuple" | "Option" | "Reverse" => args.iter().all(|a| self.is_copy(a)),
                    "Array" | "MaybeUninit" | "ManuallyDrop" => self.is_copy(&args[0]),
                    "*ptr" | "NonNull" | "PhantomData" | "Layout" | "fnptr" => true,
                    "Ordering" => true,
                    // Derived, it asks the same of every type parameter: a `Full<Vec<i32>>` still has a list to drop.
                    _ if args.is_empty() => self.derives(n, "Copy") || self.is_user(n) && self.impls.contains_key("Copy") && self.has_bounded_impl(t, "Copy"),
                    _ => {
                        // Lists as nested types ask the same over and over.
                        let key = if has_var(t) { String::new() } else { format!("{}: copied", show(t)) };
                        if let Some(known) = self.proved.borrow().get(&key) {
                            return *known;
                        }
                        let answer = if self.derives(n, "Copy") {
                            args.iter().all(|a| self.is_copy_arg(a))
                        } else {
                            self.is_user(n) && self.impls.contains_key("Copy") && self.has_bounded_impl(t, "Copy")
                        };
                        if !key.is_empty() {
                            self.proved.borrow_mut().insert(key, answer);
                        }
                        answer
                    }
                }
            }
            Ty::Var(v) => self.kinds[*v] != 'a',
            _ => false,
        }
    }

    fn is_copy_arg(&self, t: &Ty) -> bool {
        match self.shallow(t) {
            Ty::Fn(_, _) => true, // a function; that a closure owns something is not in its type
            Ty::Tag(_, x) => self.is_copy_arg(&x),
            // The 3 of `Grid<T, 3>`
            Ty::Con(n, a) if a.is_empty() && !n.starts_with(|c: char| c.is_alphabetic() || c == '(') => true,
            Ty::Con(n, _) if n == "true" || n == "false" => true,
            t => self.is_copy(&t),
        }
    }

    // The same, and what the impl asks of its type parameters is true too.
    fn has_bounded_impl(&self, t: &Ty, trait_name: &str) -> bool {
        self.has_impl(t, trait_name) && {
            let t = self.shallow(t);
            let name = name_in(&t);
            self.impls[trait_name].iter().any(|i| {
                let mut map = HashMap::new();
                i.user && i.could_be(name) && self.matches(&i.self_ty, &t, &mut map) && self.bounds_hold(&i.bounds, &map)
            })
        }
    }

    pub fn has_impl(&self, t: &Ty, trait_name: &str) -> bool {
        // Asked all the time, and mostly the answer is no.
        let Some(heads) = self.heads.get(trait_name) else { return false };
        let t = self.shallow(t);
        let name = name_in(&t);
        if name != "_" && !heads.contains(name) && !heads.contains("*") {
            return false;
        }
        self.impls[trait_name].iter().any(|i| i.user && i.could_be(name) && self.matches(&i.self_ty, &t, &mut HashMap::new()))
    }

    // `Visitable<NodeId = N>`, where NodeId belongs to a supertrait: which one?
    fn declares(&self, tr: &str, name: &str) -> Option<String> {
        let def = self.traits.get(tr)?;
        if def.assoc.iter().any(|a| a.name == name) {
            return Some(tr.to_string());
        }
        def.supers.iter().find_map(|s| self.declares(&con_name(s), name))
    }

    // <t as _>::name
    pub fn project(&self, t: &Ty, name: &str, of: Option<&Ty>) -> Option<Ty> {
        let Some(tr) = of.filter(|tr| !self.reading && self.is_user_trait(&con_name(tr))) else { return self.project_now(t, name, of) };
        // A parser made of parsers made of parsers: every level asks its parts several times over.
        let (t, tr) = (self.resolved(t), self.resolved(tr));
        let open = has_var(&t) || has_var(&tr);
        let key = if open { format!("{:?} {} {:?}", t, name, tr) } else { format!("{} {} {}", show(&t), name, show(&tr)) };
        let known = if open { &self.projected_so_far } else { &self.projected };
        if let Some(found) = known.borrow().get(&key) {
            return found.clone();
        }
        let found = self.project_now(&t, name, Some(&tr)).map(|t| if open { t } else { untag(&t) });
        known.borrow_mut().insert(key, found.clone());
        found
    }

    fn project_now(&self, t: &Ty, name: &str, of: Option<&Ty>) -> Option<Ty> {
        let own = self.root(t);
        if is_own(&own) {
            for i in self.with_assoc.get(name).unwrap_or(&Vec::new()) {
                let mut map = HashMap::new();
                let about = i.user && (is_own(&i.self_ty) || matches!(i.self_ty, Ty::Param(_)));
                if about && self.matches(&i.self_ty, &own, &mut map) && self.bounds_hold(&i.bounds, &map) {
                    let a = i.assoc.iter().find(|a| a.name == name)?;
                    map.insert("Self".to_string(), own.clone());
                    return Some(self.renormalize(&subst(&a.ty, &map)));
                }
            }
            if let (Ty::Con(n, x), "Target") = (&own, name) {
                if n == "Box" || n == "Arc" {
                    return Some(x[0].clone());
                }
            }
            return self.project(&peel_one(&own), name, of);
        }
        let t = self.shallow(t);
        match &t {
            Ty::Var(_) | Ty::Param(_) | Ty::Proj(_, _, _) => return None,
            _ => {}
        }
        if let Ty::Con(n, args) = &t {
            // `dyn Tree<Value = T>` says it itself.
            let named = format!("={}", name);
            if let Some(Ty::Con(_, to)) = args.iter().find(|a| n.starts_with("dyn ") && is_con(a, &named)) {
                return Some(to[0].clone());
            }
            // `trait Small: Tree<Value = u8>`
            if let Some(tr) = n.strip_prefix("dyn ") {
                let mut todo = vec![tr.to_string()];
                while let Some(def) = todo.pop().and_then(|tr| self.traits.get(&tr)) {
                    for s in &def.supers {
                        if let Some(Ty::Con(_, to)) = crate::program::con_args(s).iter().find(|a| is_con(a, &named)) {
                            let map = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                            return Some(self.renormalize(&subst(&to[0], &map)));
                        }
                        todo.push(con_name(s));
                    }
                }
            }
        }
        let (tr, args) = match of {
            Some(Ty::Con(n, args)) => (n.clone(), args.clone()),
            _ => (String::new(), Vec::new()),
        };
        // `DoubleEndedIterator`'s Item is Iterator's.
        let owner = if ["DoubleEndedIterator", "ExactSizeIterator", "FusedIterator"].contains(&tr.as_str()) && !self.is_user_trait(&tr) { "Iterator".to_string() } else { self.declares(&tr, name).unwrap_or(tr.clone()) };
        let owner = owner.as_str();
        let none = Vec::new();
        let list = self.with_assoc.get(name).unwrap_or(&none);
        let open = args.iter().any(|a| has_var(&self.resolved(a)));
        let mut later = false;
        // Of `impl Tr for [X]` and `impl Tr for Vec<X>`, first the one that is meant.
        for i in list.iter().filter(|i| !other_list(&i.self_ty, &t)).chain(list.iter().filter(|i| other_list(&i.self_ty, &t))) {
            if !owner.is_empty() && i.trait_name != owner || !i.could_be(name_in(&t)) {
                continue;
            }
            if let Some(a) = i.assoc.iter().find(|a| a.name == name) {
                let mut map = HashMap::new();
                if self.matches(&i.self_ty, &t, &mut map) && self.args_fit(&i.trait_name, &i.args, &args, &t, &mut map) && self.bounds_hold(&i.bounds, &map) {
                    self.settle_map(&i.bounds, &mut map);
                    map.insert("Self".to_string(), t.clone());
                    let found = self.renormalize(&subst(&a.ty, &map));
                    // `impl<O, A: Parser<Out = O>> Parser for Choice<A>`, and nobody knows A's yet.
                    return if !self.reading && has_param(&found) { None } else { Some(found) };
                }
                later = later || open && !owner.is_empty() && self.matches(&i.self_ty, &t, &mut HashMap::new());
            }
        }
        if later {
            return None; // `<G as Index<_>>::Output`: it depends
        }
        if !owner.is_empty() && self.is_user_trait(owner) {
            return None; // `<P as Parser<_>>::Error` is none of std's
        }
        match name {
            "=Idx" => match &t {
                Ty::Con(n, _) if is_int(n) => Some(t.clone()),
                // What a range, or a pair of Bounds, is measured in.
                Ty::Con(n, args) if (is_range(&t) || n == "tuple") && !args.is_empty() => match self.shallow(&args[0]) {
                    Ty::Con(b, a) if b == "Bound" => a.first().map(|x| strip(x)),
                    other => Some(other),
                },
                _ => None,
            },
            "IntoFuture" => Some(t.clone()),
            "Item" | "IntoIter" => {
                let item = self.item_of(&t)?;
                Some(if name == "Item" { item } else { con1("Iter", item) })
            }
            "Error" if self.is_user(&con_name(&t)) => None,
            "Unsigned" => Some(con(&format!("u{}", &con_name(&t)[1..]))),
            "Signed" => Some(con(&format!("i{}", &con_name(&t)[1..]))),
            "Bytes" => Some(array_ty(con("u8"), int_bits(&con_name(&t)) as usize / 8, false)),
            "Output" if tr == "SliceIndex" && !args.is_empty() => match (&t, self.shallow(&args[0])) {
                (_, list) if is_range(&t) || is_con(&t, "tuple") => Some(list),
                (_, Ty::Con(_, item)) => item.first().cloned(),
                _ => None,
            },
            "Output" if tr == "Index" || tr == "IndexMut" || tr.is_empty() && ["Vec", "Array", "VecDeque"].contains(&con_name(&t).as_str()) => match &t {
                Ty::Con(n, _) if n != "HashMap" && n != "BTreeMap" && args.first().is_some_and(|i| is_con(i, "_") || matches!(self.shallow(i), Ty::Var(_) | Ty::Param(_) | Ty::Proj(_, _, _))) => None,
                Ty::Con(n, of) if n == "Vec" || n == "Array" || n == "VecDeque" => {
                    let part = args.first().is_some_and(|i| is_range(&self.shallow(i)));
                    of.first().map(|x| if part { slice_of(x.clone()) } else { x.clone() })
                }
                Ty::Con(n, of) if n == "HashMap" || n == "BTreeMap" => of.get(1).cloned(),
                Ty::Con(n, _) if n == "String" || n == "str" => Some(con("str")),
                _ => None,
            },
            "Output" => match &t {
                Ty::Con(n, args) if n == "Future" => Some(args[0].clone()),
                Ty::Fn(_, r) => Some(*r.clone()),
                _ if self.is_user(&con_name(&t)) => None,
                _ => Some(strip(&t)),
            },
            "Target" => match &t {
                Ty::Con(n, args) if n == "Vec" && !is_slice(&t) => Some(slice_of(args[0].clone())),
                Ty::Con(n, _) if n == "String" => Some(con("str")),
                Ty::Con(n, _) if n == "std::PathBuf" => Some(con("std::Path")),
                Ty::Con(n, _) if n == "std::OsString" => Some(con("std::OsStr")),
                Ty::Con(n, _) if n == "std::CString" => Some(con("std::CStr")),
                _ => self.deref_step(&t),
            },
            "Err" => Some(con(parse_error(&con_name(&t)))),
            "Error" => Some(con("TryFromIntError")),
            "Owned" => Some(if is_con(&t, "str") { con("String") } else { t.clone() }),
            _ => None,
        }
    }

    // Projections inside a type may have become solvable once parameters are filled in.
    pub fn renormalize(&self, t: &Ty) -> Ty {
        match t {
            Ty::Proj(b, name, of) => {
                let b = self.renormalize(b);
                let of = of.as_ref().map(|t| Box::new(self.renormalize(t)));
                self.projection(b, name, of)
            }
            Ty::Tag(n, x) => Ty::Tag(n.clone(), Box::new(self.renormalize(x))),
            Ty::Con(n, _) if n.starts_with("#?") => self.lower(t),
            Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(|a| self.renormalize(a)).collect()),
            Ty::Ref(x) => ref_to(self.renormalize(x)),
            Ty::RefMut(x) => mut_to(self.renormalize(x)),
            Ty::Fn(args, r) => Ty::Fn(args.iter().map(|a| self.renormalize(a)).collect(), Box::new(self.renormalize(r))),
            other => other.clone(),
        }
    }

    pub fn deref_step(&self, t: &Ty) -> Option<Ty> {
        let t = self.shallow(t);
        match &t {
            Ty::Ref(x) | Ty::RefMut(x) => Some(*x.clone()),
            Ty::Con(n, args) => match n.as_str() {
                "Rc" | "Guard" | "Lazy" | "Cow" | "ManuallyDrop" | "*ptr" => Some(args[0].clone()),
                _ => {
                    for i in self.impls.get("Deref")? {
                        let mut map = HashMap::new();
                        if i.user && self.matches(&i.self_ty, &t, &mut map) {
                            let target = i.assoc.iter().find(|a| a.name == "Target")?;
                            if let Ty::Con(_, params) = &i.self_ty {
                                // What is a type parameter out here is one behind the pointer as well.
                                for (p, a) in params.iter().zip(args) {
                                    if let (Ty::Param(name), Ty::Tag(_, _)) = (p, self.stem(a)) {
                                        map.insert(name.clone(), self.tagged(a));
                                    }
                                }
                            }
                            return Some(subst(&target.ty, &map));
                        }
                    }
                    None
                }
            },
            _ => None,
        }
    }

    // ---- unification ----

    fn fresh_kind(&mut self, kind: char) -> Ty {
        self.bind.push(None);
        self.kinds.push(kind);
        Ty::Var(self.bind.len() - 1)
    }

    fn fresh(&mut self) -> Ty {
        self.fresh_kind('a')
    }

    // The same behind all references.
    fn unreferenced(&self, t: &Ty) -> Ty {
        let mut t = self.shallow(t);
        while let Ty::Ref(x) | Ty::RefMut(x) = &t {
            t = self.shallow(x);
        }
        t
    }

    // What a type is at the top, with variables and tags looked through.
    pub fn shallow(&self, t: &Ty) -> Ty {
        let t = self.root(t);
        match t {
            Ty::Con(_, args) if args.is_empty() => t.clone(),
            Ty::Con(n, args) => match n.as_str() {
                "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => self.shallow(&args[0]),
                "Pin" => if args.is_empty() { t.clone() } else { self.shallow(&args[0]) }
                "Arc" => con1("Rc", args[0].clone()),
                "ArcWeak" => con1("Weak", args[0].clone()),
                _ => t.clone(),
            },
            _ => t.clone(),
        }
    }

    // `shallow` for a look, without a copy; an Arc is still called that.
    fn bare<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        let t = self.root(t);
        match t {
            Ty::Con(n, args) => match n.as_str() {
                "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => self.bare(&args[0]),
                "Pin" => if args.is_empty() { t } else { self.bare(&args[0]) }
                _ => t,
            },
            _ => t,
        }
    }

    // The same, but a Box or an Arc stays one.
    pub fn own(&self, t: &Ty) -> Ty {
        let t = self.root(t);
        match t {
            Ty::Con(n, args) if ["dynfn", "fnptr", "fnitem", "closure", "once", "given", "also"].contains(&n.as_str()) || n == "Pin" && !args.is_empty() => self.own(&args[0]),
            _ => t.clone(),
        }
    }

    fn raw(&self, t: &Ty) -> Ty {
        self.root(t).clone()
    }

    fn root<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        let mut cur = t;
        loop {
            match cur {
                // Nearly always it is one of these, and only low programs have a "given" (see `some_fn`).
                Ty::Con(_, _) if !self.low => return cur,
                Ty::Var(v) => match &self.bind[*v] {
                    Some(next) => cur = next,
                    None => return cur,
                },
                Ty::Tag(_, inner) => cur = inner,
                Ty::Con(n, args) if n == "given" => {
                    let real = self.root(&args[1]);
                    if let Ty::Var(_) = real {
                        return cur;
                    }
                    cur = real;
                }
                _ => return cur,
            }
        }
    }

    // What a bound says about `F: Fn(A) -> R`, where programs can tell a function from a pointer to one: it is
    // some type that can be called like that, and the argument for it will say which. See `root`.
    fn some_fn(&mut self, f: Ty) -> Ty {
        if !self.low {
            return f;
        }
        let real = self.fresh();
        Ty::Con("given".to_string(), vec![f, real])
    }

    // The same, but stopping at a tag.
    fn tagged(&self, t: &Ty) -> Ty {
        self.stem(t).clone()
    }

    fn stem<'a>(&'a self, t: &'a Ty) -> &'a Ty {
        let mut cur = t;
        while let Ty::Var(v) = cur {
            match &self.bind[*v] {
                Some(next) => cur = next,
                None => break,
            }
        }
        cur
    }

    pub fn bound_to(&self, v: usize) -> Option<Ty> {
        self.bind[v].clone()
    }

    // The type with everything inference found out filled in, ready to be matched on.
    pub fn full(&self, t: &Ty) -> Ty {
        // peel(&self.exact(t)), in one go: this is asked for more often than anything else.
        let t = self.root(t);
        match t {
            Ty::Con(n, args) => match n.as_str() {
                "Box" | "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" | "AssertUnwindSafe" | "also" => self.full(&args[0]),
                "Pin" => if args.is_empty() { self.exact(t) } else { self.full(&args[0]) }
                "Arc" => con1("Rc", self.exact(&args[0])),
                "ArcWeak" => con1("Weak", self.exact(&args[0])),
                _ => self.exact(t),
            },
            Ty::Ref(x) => ref_to(self.full(x)),
            Ty::RefMut(x) => mut_to(self.full(x)),
            _ => peel(&self.exact(t)), // what a projection comes to can be a Box
        }
    }

    // The same, but a Box or an Arc stays one, also behind references: `impl Name for &T` is about
    // another T for a `&Box<L>` than for a `&L`.
    pub fn full_own(&self, t: &Ty) -> Ty {
        keep_own(&self.exact(t))
    }

    // The same with its marks still on.
    pub fn exact(&self, t: &Ty) -> Ty {
        self.exactly(t, false)
    }

    // `inside` a struct, `Iter<&T, borrowed>` is an Iter<&T>: a struct is one type, whether or not its iterator is
    // known to own nothing.
    fn exactly(&self, t: &Ty, inside: bool) -> Ty {
        match self.root(t) {
            Ty::Con(n, args) => {
                if args.is_empty() {
                    return Ty::Con(n.clone(), Vec::new());
                }
                if n == "given" {
                    return self.exactly(&args[0], inside);
                }
                if inside && n == "Iter" {
                    return con1("Iter", self.exactly(&args[0], true));
                }
                let inside = inside || self.is_user(n);
                Ty::Con(n.clone(), args.iter().map(|a| self.exactly(a, inside)).collect())
            }
            Ty::Var(v) => match self.kinds[*v] {
                'i' => con("i32"),
                'f' => con("f64"),
                _ => unit(),
            },
            Ty::Ref(inner) => ref_to(self.exactly(inner, inside)),
            Ty::RefMut(inner) => mut_to(self.exactly(inner, inside)),
            Ty::Fn(args, ret) => {
                Ty::Fn(args.iter().map(|a| self.exactly(a, inside)).collect(), Box::new(self.exactly(ret, inside)))
            }
            Ty::Proj(b, n, of) => {
                let b = self.exact(b);
                let of = of.as_ref().map(|t| self.exact(t));
                match self.project(&b, n, of.as_ref()) {
                    Some(t) => self.exactly(&t, inside),
                    None => unit(),
                }
            }
            other => other.clone(),
        }
    }

    // Replaces `_`, `!` and not-yet-solvable projections with fresh variables.
    fn holes(&mut self, t: &Ty) -> Ty {
        match t {
            Ty::Con(n, args) => {
                if n == "_" {
                    return self.fresh();
                }
                let mut out = Vec::new();
                for a in args {
                    out.push(self.holes(a));
                }
                Ty::Con(n.clone(), out)
            }
            Ty::Ref(inner) => ref_to(self.holes(inner)),
            Ty::RefMut(inner) => mut_to(self.holes(inner)),
            Ty::Fn(args, ret) => {
                let mut out = Vec::new();
                for a in args {
                    out.push(self.holes(a));
                }
                let r = self.holes(ret);
                Ty::Fn(out, Box::new(r))
            }
            Ty::Param(n) if n == "!" => self.fresh(),
            Ty::Tag(n, x) => Ty::Tag(n.clone(), Box::new(self.holes(x))),
            Ty::Proj(b, name, of) => {
                let b = self.holes(b);
                let of = match of {
                    Some(t) => Some(Box::new(self.holes(t))),
                    None => None,
                };
                match self.projection(b, name, of) {
                    Ty::Proj(b, name, of) => {
                        let v = self.fresh();
                        self.pending.push(Pending::Assoc(*b, name, of, v.clone()));
                        v
                    }
                    t => self.holes(&t),
                }
            }
            other => other.clone(),
        }
    }

    fn occurs(&self, v: usize, t: &Ty) -> bool {
        match self.bare(t) {
            Ty::Var(w) => v == *w,
            Ty::Con(_, args) => args.iter().any(|a| self.occurs(v, a)),
            Ty::Ref(inner) | Ty::RefMut(inner) | Ty::Proj(inner, _, _) | Ty::Tag(_, inner) => self.occurs(v, inner),
            Ty::Fn(args, ret) => args.iter().any(|a| self.occurs(v, a)) || self.occurs(v, ret),
            Ty::Param(_) => false,
        }
    }

    fn same_gat(&mut self, a: &Ty, b: &Ty) {
        let (Ty::Tag(n, _), Ty::Tag(m, _)) = (a, b) else { return };
        if n == m || !n.starts_with("gat~") || !m.starts_with("gat~") {
            return;
        }
        let find = |tag: &String| self.gats.borrow().get(&tag[4..].parse::<usize>().unwrap()).cloned();
        let (Some(x), Some(y)) = (find(n), find(m)) else { return };
        if x.0 == y.0 {
            for (a, b) in x.1.iter().zip(&y.1) {
                self.unify(a, b);
            }
        }
    }

    fn bind_var(&mut self, v: usize, t: &Ty) {
        if self.occurs(v, t) {
            return;
        }
        if self.low {
            if let Ty::Con(n, args) = t {
                if n == "closure" && args.len() == 1 {
                    // From an `F: Fn()`: some closure, and which one is for whoever passes it to say.
                    let t = Ty::Con(n.clone(), vec![args[0].clone(), self.fresh()]);
                    return self.bind_var(v, &t);
                }
            }
        }
        if self.kinds[v] != 'a' {
            match &self.shallow(t) {
                Ty::Ref(inner) | Ty::RefMut(inner) => {
                    self.unify(&Ty::Var(v), inner);
                    return;
                }
                Ty::Con(n, args) => {
                    if let Some(tr) = n.strip_prefix("dyn ") {
                        if self.own_trait(tr) {
                            // `&22` as a `&dyn Shape`: which number that is depends on who is a Shape.
                            let args = args.iter().filter(|a| !is_binding(a)).cloned().collect();
                            self.pending.push(Pending::Bound(Ty::Var(v), Ty::Con(tr.to_string(), args)));
                        }
                    }
                    if !is_int(n) && !is_float(n) {
                        return;
                    }
                }
                _ => return,
            }
        }
        // `<[_; 8] as Array>::Item`, from the Target of some Deref: what that is may show later.
        let settled = if has_proj(t) { self.holes(t) } else { t.clone() };
        if self.bind[v].is_none() && settled != Ty::Var(v) {
            self.bind[v] = Some(settled);
        }
        self.forget_open();
    }

    fn forget_open(&self) {
        if !self.projected_so_far.borrow().is_empty() {
            self.projected_so_far.borrow_mut().clear();
        }
    }

    // rustc has already accepted the program, so a mismatch here is a coercion, never a user
    // error. Learn what we can and move on.
    pub fn unify(&mut self, a: &Ty, b: &Ty) {
        // Mostly it is an i32 and an i32, and nothing needs a copy to see that.
        if let (Ty::Con(n, xs), Ty::Con(m, ys)) = (self.root(a), self.root(b)) {
            if n == m && xs.is_empty() && ys.is_empty() && self.gats.borrow().is_empty() {
                return;
            }
        }
        // Nor two references, for which only what is behind them counts.
        if self.gats.borrow().is_empty() {
            let behind = match (self.root(a), self.root(b)) {
                (Ty::Ref(p), Ty::Ref(q)) | (Ty::RefMut(p), Ty::RefMut(q)) => Some((p.clone(), q.clone())),
                _ => None,
            };
            if let Some((p, q)) = behind {
                return self.unify(&p, &q);
            }
        }
        let (ta, tb) = (self.tagged(a), self.tagged(b));
        self.same_gat(&ta, &tb);
        let a = self.raw(&ta);
        let b = self.raw(&tb);
        match (&a, &b) {
            (Ty::Var(x), Ty::Var(y)) => {
                if x != y {
                    let (from, to, t) = if self.kinds[*x] == 'a' { (*x, *y, b.clone()) } else { (*y, *x, a.clone()) };
                    self.bind[from] = Some(t);
                    self.forget_open();
                    if let (Some(tag), false) = (self.opaque.get(&from).cloned(), self.opaque.contains_key(&to)) {
                        self.opaque.insert(to, tag);
                    }
                }
            }
            (Ty::Var(x), _) => self.bind_var(*x, &tb),
            (_, Ty::Var(y)) => self.bind_var(*y, &ta),
            _ if unmark(&a).is_some() || unmark(&b).is_some() => {
                match (&a, &b) {
                    (Ty::Con(n, xs), Ty::Con(m, ys)) if n == m => {
                        // One of several functions: that is a pointer, whatever its type says from here on.
                        if n == "fnitem" && xs.len() == 2 && ys.len() == 2 && show(&xs[1]) != show(&ys[1]) {
                            self.mixed_fns.push(con_name(&xs[1]));
                            self.mixed_fns.push(con_name(&ys[1]));
                        }
                        if n == "given" {
                            self.unify(&xs[1], &ys[1]);
                        }
                        if n == "closure" && xs.len() == 2 && ys.len() == 2 {
                            let (x, y) = (self.shallow(&xs[1]), self.shallow(&ys[1]));
                            if let (Ty::Con(x, _), Ty::Con(y, _)) = (&x, &y) {
                                if x != y && x != "?" && y != "?" {
                                    // They have become pointers.
                                    self.closure_parts.insert(x.clone(), Err("a closure".to_string()));
                                    self.closure_parts.insert(y.clone(), Err("a closure".to_string()));
                                }
                            } else {
                                self.unify(&x, &y);
                            }
                        }
                        self.unify(&xs[0], &ys[0])
                    }
                    (Ty::Con(n, xs), other) | (other, Ty::Con(n, xs)) if n == "given" => {
                        self.unify(&xs[1], other);
                        self.unify(&xs[0], other);
                    }
                    // `Box::new(AssertUnwindSafe(3))` as a `Box<dyn Any>`: that is made from all of it.
                    (m, o) | (o, m) if is_mark(m, "AssertUnwindSafe") && is_dyn(o) => {}
                    _ => self.unify(&unmark(&a).unwrap_or(a.clone()), &unmark(&b).unwrap_or(b.clone())),
                }
            }
            // Iterating over a borrowed collection yields borrows.
            (Ty::Con(n, xs), Ty::Ref(_) | Ty::RefMut(_)) if n == "Iter" && self.item_of(&b).is_some() => {
                if let Some(item) = self.item_of(&b) {
                    self.unify(&xs[0], &item);
                }
            }
            (Ty::Ref(p), Ty::Ref(q)) | (Ty::RefMut(p), Ty::RefMut(q)) => self.unify(p, q),
            (Ty::Ref(p), Ty::RefMut(q)) | (Ty::RefMut(p), Ty::Ref(q)) => self.unify(p, q),
            // `&mut x` where a raw pointer is wanted.
            (Ty::Ref(p) | Ty::RefMut(p), Ty::Con(n, q)) | (Ty::Con(n, q), Ty::Ref(p) | Ty::RefMut(p)) if n == "*ptr" && !is_mark(&self.raw(p), "*ptr") => self.unify(p, &q[0]),
            // `&mut list` where anything iterable will do: that goes over `&mut` items.
            (Ty::Con(n, xs), Ty::Ref(q) | Ty::RefMut(q)) if n == "Iter" && !is_con(&self.raw(q), "Iter") && self.item_of(&b).is_some() => {
                let item = self.item_of(&b).unwrap();
                self.unify(&xs[0], &item);
            }
            (Ty::Ref(p), _) | (Ty::RefMut(p), _) => self.unify(p, &b),
            (_, Ty::Ref(q)) | (_, Ty::RefMut(q)) => self.unify(&a, q),
            (Ty::Fn(ps, r), Ty::Fn(qs, s)) => {
                for (p, q) in ps.iter().zip(qs) {
                    self.unify(p, q);
                }
                self.unify(r, s);
            }
            (Ty::Con(n, xs), Ty::Con(m, ys)) => {
                let list = |x: &str| x == "Vec" || x == "Array" || x == "VecDeque" || x == "LinkedList";
                let seq = list(n) && list(m);
                if n == m || seq || cuts(&a) && cuts(&b) && !is_bounds(&a) && !is_bounds(&b) {
                    for (x, y) in xs.iter().zip(ys) {
                        self.unify(x, y);
                    }
                } else if n == "Iter" {
                    if let Some(item) = self.item_of(&b) {
                        self.unify(&xs[0], &item);
                    }
                } else if n == "Future" {
                    if let Some(out) = self.project(&b, "Output", None) {
                        self.unify(&xs[0], &out);
                    }
                } else {
                    // `Box::new(vec![])` as a `Box<dyn Sink>`: the impl says what is in the list.
                    for (object, of, args) in [(n, &b, xs), (m, &a, ys)] {
                        let Some(tr) = object.strip_prefix("dyn ") else { continue };
                        let args: Vec<Ty> = args.iter().filter(|a| !is_binding(a)).cloned().collect();
                        let open = has_var(&self.resolved(of)) || args.iter().any(|a| has_var(&self.resolved(a)));
                        if (self.own_trait(tr) || moves_bytes(tr)) && open && !is_dyn(&self.raw(of)) && !is_own(&self.raw(of)) {
                            self.pending.push(Pending::Bound(of.clone(), Ty::Con(tr.to_string(), args)));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // What iterating over a value of this type yields.
    pub fn item_of(&self, t: &Ty) -> Option<Ty> {
        let item = self.item_in(t)?;
        Some(match self.tag_of(t) {
            Some(tag) => self.with_tag(&tag, "Item", item),
            None => item,
        })
    }

    // What `dyn Tr<args>` yields, if Tr is an iterator and more.
    // `Pair::<u8, _> { a, .. }`
    fn pat_args(&mut self, p: &Pat, t: &Ty) {
        let (Some(gens), Ty::Con(_, args)) = (self.pat_gens.get(&p.id).cloned(), t) else { return };
        for (g, a) in gens.iter().zip(args) {
            let low = self.lower(g);
            let g = self.holes(&low);
            self.unify(a, &g);
        }
    }

    fn dyn_item(&self, trait_name: &str, args: &Vec<Ty>) -> Option<Ty> {
        let def = self.traits.get(trait_name)?;
        let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
        def.supers.iter().find_map(|s| {
            let Ty::Con(n, inner) = self.lower(s) else { return None };
            let inner: Vec<Ty> = inner.iter().map(|a| subst(a, &map)).collect();
            match n.as_str() {
                "Iterator" | "DoubleEndedIterator" | "ExactSizeIterator" => inner.first().cloned(),
                _ => self.dyn_item(&n, &inner),
            }
        })
    }

    // `t` is `<tag>::name`: worth remembering if something is promised about it.
    fn with_tag(&self, tag: &str, name: &str, t: Ty) -> Ty {
        let key = format!("{}::{}", tag, name);
        if tag.starts_with('&') || self.promises(&key).is_empty() { t } else { Ty::Tag(key, Box::new(t)) }
    }

    fn item_in(&self, t: &Ty) -> Option<Ty> {
        let t = self.shallow(t);
        match &t {
            Ty::Ref(inner) | Ty::RefMut(inner) => {
                let is_mut = match &t {
                    Ty::RefMut(_) => true,
                    _ => false,
                };
                let i = self.shallow(inner);
                let wrap = |x: &Ty| if is_mut { mut_to(x.clone()) } else { ref_to(x.clone()) };
                match &i {
                    Ty::Con(n, args) => match n.as_str() {
                        "Vec" | "Array" | "VecDeque" | "LinkedList" | "HashSet" | "BTreeSet" | "Option" | "Result" | "BinaryHeap" | "Slice" => Some(wrap(&args[0])),
                        "HashMap" | "BTreeMap" => Some(tuple(vec![ref_to(args[0].clone()), wrap(&args[1])])),
                        _ => {
                            for imp in self.impls.get("IntoIterator").unwrap_or(&Vec::new()) {
                                let mut map = HashMap::new();
                                if self.matches(&imp.self_ty, &t, &mut map) {
                                    if let Some(a) = imp.assoc.iter().find(|a| a.name == "Item") {
                                        self.settle_map(&imp.bounds, &mut map);
                                        return Some(subst(&a.ty, &map));
                                    }
                                }
                            }
                            self.item_of(&i)
                        }
                    },
                    Ty::Ref(_) | Ty::RefMut(_) => self.item_of(&i),
                    _ => None,
                }
            }
            Ty::Con(n, args) => match n.as_str() {
                "Vec" | "Array" | "VecDeque" | "LinkedList" | "Iter" | "Range" | "RangeInclusive" | "RangeFrom" | "HashSet" | "BTreeSet" | "Option" | "Result" | "BinaryHeap" | "Receiver" => {
                    Some(args[0].clone())
                }
                "HashMap" | "BTreeMap" => Some(tuple(args.clone())),
                "Rc" | "Guard" => self.item_of(&ref_to(args[0].clone())),
                _ if n.starts_with("dyn ") => self.dyn_item(&n[4..], args),
                _ => {
                    for trait_name in ["Iterator", "IntoIterator"] {
                        for imp in self.impls.get(trait_name).unwrap_or(&Vec::new()) {
                            let mut map = HashMap::new();
                            if self.matches(&imp.self_ty, &t, &mut map) {
                                if let Some(a) = imp.assoc.iter().find(|a| a.name == "Item") {
                                    self.settle_map(&imp.bounds, &mut map);
                                    return Some(self.renormalize(&subst(&a.ty, &map)));
                                }
                            }
                        }
                    }
                    None
                }
            },
            _ => None,
        }
    }

    fn known(&self, t: &Ty) -> bool {
        match self.bare(t) {
            Ty::Con(n, args) if n == "gat~" => self.known(&args[0]),
            Ty::Var(v) => self.kinds[*v] != 'a',
            _ => true,
        }
    }

    fn solve_pending(&mut self) {
        let mut rounds = 0;
        while !self.pending.is_empty() && rounds < 6 {
            let todo = std::mem::take(&mut self.pending);
            let before = todo.len();
            for p in todo {
                self.solve(p);
            }
            if self.pending.len() == before {
                break;
            }
            rounds += 1;
        }
    }

    // `f::<I>(it: Peekable<I>)`: all that is left of `I` is what it iterates over.
    // An `impl Trait<X>` whose type nobody knows yet, where a `Trait<Y>` is needed: X is Y.
    fn vouched(&mut self, of: &Ty, tr: &Ty) -> bool {
        let (Some(tag), Ty::Con(name, want)) = (self.tag_of(of), tr) else { return false };
        let all = self.promises(&tag);
        if all.iter().filter(|b| is_con(b, name)).count() > 1 {
            return false; // `T: From<A> + From<B>`
        }
        for b in all {
            if let Ty::Con(n, have) = &b {
                if n == name {
                    let (have, want) = (self.trait_args(n, have, of), self.trait_args(n, want, of));
                    for (h, w) in have.iter().zip(&want) {
                        if !is_con(h, "_") && !is_con(w, "_") {
                            self.unify(h, w);
                        }
                    }
                    return true;
                }
            }
        }
        false
    }

    // The same for `<impl Trait<Out = X> as Trait>::Out`.
    fn vouched_type(&mut self, of: &Ty, name: &str, tr: Option<&Ty>, out: &Ty) -> bool {
        let Some(tag) = self.tag_of(of) else { return false };
        let key = format!("={}", name);
        for b in self.promises(&tag) {
            if let Ty::Con(n, have) = &b {
                if tr.is_none_or(|t| con_name(t) == *n) {
                    if let Some(Ty::Con(_, x)) = have.iter().find(|a| is_con(a, &key)) {
                        if let Some(t) = tr {
                            self.vouched(of, t);
                        }
                        self.unify(&x[0], out);
                        return true;
                    }
                }
            }
        }
        false
    }

    fn assume_iters(&mut self) {
        let mut found = Vec::new();
        for p in &self.pending {
            if let Pending::Assoc(of, name, tr, out) = p {
                let iterates = tr.as_ref().map(|t| ["Iterator", "IntoIterator"].contains(&con_name(t).as_str())).unwrap_or(true);
                if name == "Item" && iterates && matches!(self.shallow(of), Ty::Var(_)) && self.known(out) {
                    found.push((of.clone(), out.clone()));
                }
            }
        }
        for (of, out) in found {
            if !self.known(&of) {
                self.unify(&of, &con1("Iter", out));
            }
        }
        self.solve_pending();
    }

    fn solve(&mut self, p: Pending) {
        match &p {
            Pending::Collect(target, item) => {
                if let Ty::Con(n, x) = self.raw(target) {
                    // Of all the things in a Box, only a `Box<[T]>` is made of items that are no text.
                    if n == "Box" && !self.known(&x[0]) && self.known(item) && !["char", "str", "String", "Cow"].contains(&con_name(&strip(&self.shallow(item))).as_str()) {
                        self.unify(&x[0], &slice_of(item.clone()));
                    }
                }
                // An impl of the program's own is found by the items.
                // If there is only one, it says what the items are: they may be collected, too.
                if self.known(target) {
                    let t = self.shallow(target);
                    if !self.known(item) && self.is_user(&con_name(&t)) && self.collectors(&t, item).len() != 1 {
                        return self.pending.push(p);
                    }
                    self.solve_collect(&t, item);
                    return;
                }
            }
            Pending::Extend(target, item) => {
                if self.known(target) {
                    let t = self.shallow(target);
                    if self.is_user(&con_name(&t)) {
                        self.pending.push(Pending::Bound(t, con1("Extend", item.clone())));
                    } else {
                        self.solve_collect(&t, item);
                    }
                    return;
                }
            }
            Pending::Parse(target, err) => {
                if self.known(target) {
                    let t = self.shallow(target);
                    let e = match self.project(&t, "Err", None) {
                        Some(e) => e,
                        None => con("ParseIntError"),
                    };
                    self.unify(err, &e);
                    return;
                }
            }
            Pending::Item(of, item) => {
                if self.known(of) {
                    if let Some(i) = self.item_of(of) {
                        self.unify(item, &i);
                    }
                    self.wrapped_items(of);
                    return;
                }
            }
            Pending::Assoc(of, name, tr, out) if !self.known(of) && self.vouched_type(of, name, tr.as_deref(), out) => return,
            Pending::Assoc(of, name, tr, out) => {
                if let (Ty::Var(v), "=Idx") = (self.shallow(of), name.as_str()) {
                    if self.kinds[v] == 'i' {
                        self.unify(of, out); // `v[0]`: the 0 is what the list is indexed by
                        return;
                    }
                }
                if let (Ty::Con(n, both), "=Idx") = (strip(&self.shallow(of)), name.as_str()) {
                    // `(Bound::Excluded(3), Bound::Unbounded)`: both are of the same.
                    if n == "tuple" && both.len() == 2 {
                        for b in &both {
                            self.unify(b, &con1("Bound", out.clone()));
                        }
                        return;
                    }
                }
                // `<{integer} as Conv>::Out`: which integer may still come out.
                let some_number = matches!(self.shallow(of), Ty::Var(_)) && tr.as_ref().is_some_and(|tr| {
                    let all = self.impls.get(&con_name(tr));
                    all.is_some_and(|l| l.iter().filter(|i| self.matches(&i.self_ty, of, &mut HashMap::new())).count() > 1)
                });
                if self.known(of) && !some_number {
                    let found = match self.raw(of) {
                        whole if is_con(&whole, "gat~") => Some(self.projection(whole, name, tr.clone())).filter(|t| !matches!(t, Ty::Proj(_, _, _))),
                        _ => self.project(of, name, tr.as_deref()),
                    };
                    let solved = found.is_some();
                    if let Some(t) = found {
                        let t = self.holes(&t);
                        self.unify(out, &t);
                    }
                    // Perhaps once more is known: `<fn(&str) -> _ as Parser<_>>::Error`.
                    let open = tr.as_ref().is_some_and(|tr| self.is_user_trait(&con_name(tr)) && has_var(&self.resolved(tr))) || has_var(&self.resolved(of));
                    if solved || !open {
                        return;
                    }
                    if let Some(Ty::Con(n, args)) = tr.as_deref().filter(|tr| self.is_user_trait(&con_name(tr))) {
                        // Only one impl can be meant. What it calls `name` may still be open, but then it is
                        // that parameter of the impl's: `type Error = E`.
                        let (t, args) = (self.resolved(of), args.iter().filter(|a| !is_binding(a)).map(|a| self.resolved(a)).collect());
                        let found = self.impls_for(&t, n, &args);
                        if let (1, Some(a)) = (found.len(), found.first().and_then(|i| i.assoc.iter().find(|a| a.name == *name))) {
                            let map = self.adopt(&found[0], of, &t, n, &args);
                            let t = self.holes(&subst(&a.ty, &map));
                            self.unify(out, &t);
                            return;
                        }
                    }
                }
            }
            Pending::Join(item, out) => {
                if self.known(item) {
                    // ["a", "b"].join(..) is a String; [[1], [2]].join(..) is a Vec.
                    let mut t = strip(&self.shallow(item));
                    // What counts is what it borrows as: a `Cow<str>` and an `Rc<str>` are text too.
                    while let Ty::Con(n, args) = &t {
                        if n != "Cow" && n != "Rc" {
                            break;
                        }
                        t = strip(&self.shallow(&args[0]));
                    }
                    if let Some(lent) = self.lends_text(&t) {
                        t = strip(&lent);
                    }
                    let joined = if is_con(&t, "str") || is_con(&t, "String") { Some(con("String")) } else { self.item_of(&t).map(|i| con1("Vec", i)) };
                    if let Some(joined) = joined {
                        self.unify(out, &joined);
                        return;
                    }
                }
            }
            Pending::Into(from, to) => {
                if self.known(from) && !self.known(to) {
                    if let Some(tag) = self.tag_of(from) {
                        let target = self.promises(&tag).into_iter().find_map(|b| match b {
                            Ty::Con(n, a) if n == "Into" && !a.is_empty() => Some(a[0].clone()),
                            _ => None,
                        });
                        if let Some(t) = target {
                            self.unify(to, &t);
                        }
                    }
                }
                if self.known(from) && self.known(to) {
                    let whole = self.resolved(to);
                    let from = &self.resolved(from);
                    if self.is_user(&con_name(&whole)) && (has_var(&whole) || matches!(from, Ty::Var(_)) || has_var(from)) && !is_borrow(&whole) {
                        // `0u32.into()` as a `Node<_>`, or a `0` that is any kind of number: what there is
                        // a `From` for says which.
                        if self.settled_by(from, &con1("Into", whole)) {
                            return;
                        }
                    } else if has_var(&whole) && !matches!(from, Ty::Var(_)) && self.makes(from, &whole) {
                        // `impl From<PercentDecode<'a>> for Cow<'a, [u8]>`, wanted as a `Cow<_>`.
                        if self.settled_by(&whole, &con1("From", from.clone())) {
                            return;
                        }
                    } else {
                        self.solve_into(from, to);
                        return;
                    }
                }
            }
            Pending::TryInto(from, to, err) => {
                if self.known(from) && self.known(to) {
                    // `<[_; 2]>::try_from(items)`
                    if let (Ty::Con(n, a), Ty::Con(m, b)) = (strip(&self.shallow(from)), strip(&self.shallow(to))) {
                        if (n == "Vec" || n == "Array") && m == "Array" {
                            self.unify(&a[0], &b[0]);
                        }
                    }
                    let e = self.try_error(from, to);
                    self.unify(err, &e);
                    return;
                }
            }
            Pending::CowFrom(from, whole) => {
                if self.known(from) {
                    let from = strip(&self.shallow(from));
                    let to = match con_name(&from).as_str() {
                        "String" => con("str"),
                        "Vec" | "Array" => slice_of(self.item_of(&from).unwrap()),
                        "PathBuf" => con("Path"),
                        "CString" => con("CStr"),
                        "Cow" => return,
                        _ => from,
                    };
                    self.unify(whole, &to);
                    return;
                }
            }
            Pending::Reveal(c, name, v) => {
                if let Some(t) = self.reveal(c, name) {
                    self.unify(v, &t);
                    return;
                }
            }
            Pending::Bound(of, tr) if self.vouched(of, tr) => return,
            Pending::Bound(of, tr) => {
                if self.settled_by(of, tr) {
                    return;
                }
            }
            Pending::Try(t, out, ret, line) => {
                if self.known(t) {
                    let got = self.tried(t, ret, *line);
                    self.unify(out, &got);
                    return;
                }
            }
            Pending::Total(sum, item, tr) => {
                if self.known(sum) {
                    // A `Poly<_>`: the impl knows what of. As an `Option<Poly<_>>`, of what is in the items.
                    let (mut sum, mut item) = (self.shallow(sum), item.clone());
                    if let (Ty::Con(n, a), "Option" | "Result") = (&sum, con_name(&sum).as_str()) {
                        match strip(&self.shallow(&item)) {
                            Ty::Con(m, b) if m == *n => (sum, item) = (self.shallow(&a[0]), b[0].clone()),
                            _ => return,
                        }
                    }
                    if self.is_user(&con_name(&sum)) {
                        self.pending.push(Pending::Bound(sum, con1(tr, item)));
                    }
                    return;
                }
            }
            Pending::AsRef(a, b) => {
                if self.known(a) {
                    return;
                }
                let _ = b;
            }
        }
        self.pending.push(p);
    }

    // What is left of `t` after a `?`, in something that returns `ret`.
    fn tried(&mut self, t: &Ty, ret: &Ty, line: usize) -> Ty {
        let t = self.shallow(t);
        if let Some(a) = result_args(&t) {
            self.tries.push((a[1].clone(), ret.clone())); // what a closure returns may only show later
        }
        match t {
            Ty::Con(n, args) if n == "Option" || n == "Result" => args[0].clone(),
            Ty::Con(n, args) if n == "Poll" => match self.shallow(&args[0]) {
                Ty::Con(m, inner) if m == "Result" => con1("Poll", inner[0].clone()),
                Ty::Con(m, inner) if m == "Option" => match self.shallow(&inner[0]) {
                    Ty::Con(k, x) if k == "Result" => con1("Poll", con1("Option", x[0].clone())),
                    _ => die(line, "`?` needs a Result in this Poll"),
                },
                _ => die(line, "`?` needs a Result in this Poll"),
            },
            Ty::Con(n, args) if n == "ControlFlow" => args[1].clone(),
            _ => die(line, "`?` needs a Result or an Option"),
        }
    }

    // <to as TryFrom<from>>::Error
    fn try_error(&self, from: &Ty, to: &Ty) -> Ty {
        let (f, t) = (con_name(&self.shallow(from)), con_name(&self.shallow(to)));
        if self.is_user(&t) || self.is_user(&f) {
            if let Some(list) = self.impls.get("TryFrom") {
                for i in list {
                    let mut map = HashMap::new();
                    if self.matches(&i.self_ty, to, &mut map) && i.args.iter().all(|a| self.matches(a, from, &mut map)) {
                        if let Some(a) = i.assoc.iter().find(|a| a.name == "Error") {
                            return subst(&a.ty, &map);
                        }
                    }
                }
            }
            return con("Infallible");
        }
        let sized = |n: &str| n.ends_with("size");
        let name = match (f.as_str(), t.as_str()) {
            ("Vec", "Array") if !is_borrow(&self.shallow(from)) => return self.shallow(from),
            ("Rc", "Rc") if f == t && show(&self.resolved(from)) != show(&self.resolved(to)) => return self.shallow(from),
            (_, "Array") => "TryFromSliceError",
            (_, "NonZero") => "TryFromIntError",
            ("Vec", "String") => "FromUtf8Error",
            ("char", "u8" | "u16") => "TryFromCharError",
            ("u8", "char") => "Infallible",
            (_, "char") => "CharTryFromError",
            _ if f == t => "Infallible",
            _ if !is_int(&f) || !is_int(&t) => "Infallible",
            _ if sized(&f) || (sized(&t) && (int_bits(&f) > 16 || f == "i16" && t == "usize")) => "TryFromIntError",
            _ if int_fits(&f, &t) && !(sized(&t) && f == "u16" && t == "isize") => "Infallible",
            _ => "TryFromIntError",
        };
        con(name)
    }

    // Conversions between std's containers keep the item type.
    // `impl<I: Iterator<Item = u8>> Iterator for Limited<I>`: what a `Limited` goes over is made of u8, too, and
    // so is the `repeat(0)` in it.
    fn wrapped_items(&mut self, of: &Ty) {
        let whole = strip(&self.resolved(of));
        if !self.is_user(&con_name(&whole)) || !has_var(&whole) {
            return;
        }
        let mut found = Vec::new();
        for i in self.impls.get("Iterator").unwrap_or(&Vec::new()) {
            let mut map = HashMap::new();
            if self.matches(&i.self_ty, &whole, &mut map) {
                for (t, b) in bounds_in(&i.bounds) {
                    if let Ty::Con(n, args) = &b {
                        if (n == "Iterator" || n == "IntoIterator") && !args.is_empty() {
                            found.push((subst(&t, &map), subst(&args[0], &map)));
                        }
                    }
                }
            }
        }
        for (t, item) in found {
            let (t, item) = (self.holes(&t), self.holes(&item));
            self.pending.push(Pending::Item(t, item));
        }
    }

    fn solve_into(&mut self, from: &Ty, to: &Ty) {
        let (f, t) = (self.shallow(from), self.shallow(to));
        if let Ty::Con(m, b) = &t {
            let n = &con_name(&f);
            let a = b;
            let lists = ["Vec", "Array", "VecDeque", "LinkedList", "HashSet", "BTreeSet", "BinaryHeap", "HashMap", "BTreeMap"];
            if lists.contains(&n.as_str()) && lists.contains(&m.as_str()) {
                // (a `&[T]` is copied, item by item)
                let copied = match strip(&f) {
                    Ty::Con(_, x) if is_borrow(&f) && x.len() < 3 => x.first().cloned(),
                    _ => self.item_of(&f),
                };
                if let (Some(x), Some(y)) = (copied, self.item_of(&t)) {
                    self.unify(&y, &x);
                }
            } else if m == "Vec" && ["str", "String", "std::CString"].contains(&n.as_str()) {
                self.unify(&b[0], &con("u8"));
            } else if let (true, true, Ty::Con(_, x)) = (m == "Vec", n == "Cow", &f) {
                if let Some(x) = self.item_of(&x[x.len() - 1]) {
                    self.unify(&b[0], &x);
                }
            } else if m == n && !is_borrow(&f) && !(m == "Option" && has_var(&f)) {
                self.unify(&f, &t);
            } else if n.ends_with("NonZero") && is_int(m) {
                if let Some(x) = crate::program::con_args(&f).first().cloned() {
                    self.unify(&x, &t);
                }
            } else if ["Option", "Rc", "RefCell", "Cell", "Mutex", "RwLock", "OnceCell", "OnceLock", "UnsafeCell", "Poll"].contains(&m.as_str()) && (n != m || !is_con(&f, m)) {
                // &Option<T> becomes Option<&T>, &mut likewise.
                let inner = match &f {
                    Ty::Ref(x) | Ty::RefMut(x) if m == "Option" && is_con(&self.shallow(x), "Option") => {
                        let item = match self.shallow(x) {
                            Ty::Con(_, a) => a[0].clone(),
                            other => other,
                        };
                        if self.is_mut(&f) { mut_to(item) } else { ref_to(item) }
                    }
                    other => other.clone(),
                };
                self.unify(&b[0], &inner);
            }
            let _ = (a, b);
        }
    }

    fn solve_collect(&mut self, target: &Ty, item: &Ty) {
        if let Ty::Con(n, args) = target {
            match n.as_str() {
                "HashMap" | "BTreeMap" => self.unify(&tuple(args.clone()), item),
                "Result" => {
                    let ok = self.fresh();
                    self.unify(&Ty::Con("Result".to_string(), vec![ok.clone(), args[1].clone()]), item);
                    self.pending.push(Pending::Collect(args[0].clone(), ok));
                }
                "Option" => {
                    let some = self.fresh();
                    self.unify(&con1("Option", some.clone()), item);
                    self.pending.push(Pending::Collect(args[0].clone(), some));
                }
                "String" | "()" => {}
                "tuple" => {
                    let parts: Vec<Ty> = args.iter().map(|_| self.fresh()).collect();
                    self.unify(&tuple(parts.clone()), item);
                    for (a, p) in args.iter().zip(parts) {
                        self.pending.push(Pending::Extend(a.clone(), p));
                    }
                }
                _ if self.is_user(n) => {
                    let found = self.collectors(target, item);
                    if found.len() == 1 {
                        let s = self.sigs[found[0]].clone();
                        let map: HashMap<String, Ty> = s.generics.iter().map(|g| (g.clone(), self.fresh())).collect();
                        self.unify(&subst(&s.trait_args[0], &map), item);
                        self.unify(&subst(&s.self_ty, &map), target);
                    }
                }
                _ => {
                    if !args.is_empty() {
                        self.unify(&args[0], item);
                    }
                }
            }
        }
    }

    // ---- lookup ----

    pub fn under(&self, key: &str, name: &str) -> Vec<usize> {
        match self.methods.get(&format!("{}::{}", key, name)) {
            Some(ids) => ids.clone(),
            None if self.unread.contains(name) => std::panic::resume_unwind(Box::new(Missing(name.to_string()))),
            None => Vec::new(),
        }
    }

    fn in_trait(&self, trait_name: &str, name: &str) -> Vec<usize> {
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
    fn sees(&self, seen_in: Option<usize>) -> bool {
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
    fn can_call(&self, trait_name: &str) -> bool {
        if self.vouched.borrow().contains(trait_name) {
            return true;
        }
        if self.strict.get() && self.traits.contains_key(trait_name) {
            if self.trait_of == trait_name {
                return true;
            }
            // Two blocks can each import a trait with the same method.
            let scope = self.block_at.get().map(|home| Within { home, from: 0, to: 0 }).unwrap_or(self.scope_of);
            let known = self.scopes.borrow().get(&scope).cloned();
            let traits = known.unwrap_or_else(|| {
                let found = Rc::new(self.names.traits_at(&scope));
                self.scopes.borrow_mut().insert(scope, Rc::clone(&found));
                found
            });
            return traits.contains(trait_name);
        }
        self.in_lib || !is_lib(trait_name) || self.in_scope.contains(trait_name)
    }

    // What a Box or an Arc has by itself: impls for it, and for every type.
    fn lookup_own(&self, t: &Ty, name: &str) -> Vec<usize> {
        for key in keys_of(t) {
            let ids = self.under(&key, name).into_iter().filter(|id| {
                let s = &self.sigs[*id];
                let mut map = HashMap::new();
                s.user && !s.in_trait && self.can_call(&s.trait_name) && self.matches(&s.self_ty, t, &mut map) && self.bounds_hold(&s.bounds, &map)
            });
            let ids: Vec<usize> = ids.collect();
            if !ids.is_empty() {
                return ids;
            }
        }
        for tr in self.trait_methods.get(name).unwrap_or(&Vec::new()) {
            // (`implements` would look into the Box, and say yes to anything it does not know yet.)
            if self.own_trait(tr) && self.fits_inner(t, tr, &Vec::new()) {
                return self.under(tr, name);
            }
        }
        Vec::new()
    }

    // Every method called `name` that exists on exactly this type, best candidates first.
    // Only those that can be called as a method: `a.max(b)` is not some trait's `fn max() -> Self`.
    fn with_self(&self, ids: Vec<usize>) -> Vec<usize> {
        if ids.is_empty() {
            return ids;
        }
        ids.into_iter().filter(|i| !self.sigs[*i].user || self.sigs[*i].self_kind != SelfKind::Static).collect()
    }

    // std.rsi knows methods that rustc would not find on this very type: they are unstable, those of some
    // other T, or of one kind of iterator. A trait of the program's that has one by that name comes first.
    fn gives_way(&self, id: usize, t: &Ty) -> bool {
        let s = &self.sigs[id];
        let item = match t {
            Ty::Con(_, args) if !args.is_empty() => con_name(&self.shallow(&args[0])),
            _ => String::new(),
        };
        let name = s.name.as_str();
        match s.owner.as_str() {
            "Iter" => {
                let of_some = ["into_string", "remainder", "into_remainder", "offset", "as_str", "as_slice", "as_mut_slice", "into_slice", "peek", "peek_mut"];
                name == "intersperse" || name.starts_with("next_if") || of_some.contains(&name)
            }
            "Vec" => {
                let bytes = name.contains("ascii") || name == "utf8_chunks";
                bytes && item != "u8" || ["write_all", "write_str", "flush"].contains(&name)
            }
            "Option" | "Result" => match name {
                "unzip" => item != "tuple",
                "flatten" => item != s.owner,
                "transpose" => item != "Option" && item != "Result",
                _ => false,
            },
            "Int" | "UInt" => lacks(&key_of(t), name),
            "LinkedList" => ["retain", "retain_mut", "extract_if"].contains(&name),
            _ => false,
        }
    }

    // What the program's own traits have by this name for a `t`.
    fn from_own_traits(&self, t: &Ty, name: &str, direct: &[usize]) -> Vec<usize> {
        let direct: Vec<usize> = direct.iter().copied().filter(|i| self.own_trait(&self.sigs[*i].trait_name)).collect();
        if !direct.is_empty() {
            return direct;
        }
        for tr in self.trait_methods.get(name).into_iter().flatten() {
            if self.own_trait(tr) && self.can_call(tr) && self.implements(t, tr) {
                let ids: Vec<usize> = self.under(tr, name).into_iter().filter(|i| self.sigs[*i].self_kind != SelfKind::Static).collect();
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
        let mut key = key_of(&t);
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
            if s.in_trait {
                continue;
            }
            if !self.can_call(&s.trait_name) {
                continue;
            }
            let mut map = HashMap::new();
            if self.matches(&s.self_ty, &t, &mut map) && self.bounds_hold(&s.bounds, &map) {
                if !s.trait_name.is_empty() {
                    from_traits.push(id)
                } else if if s.user { self.sees(self.defs[id].seen_in) } else { !self.named.contains_key(name) || self.has_shape(&t, name) } {
                    own.push(id)
                }
            }
        }
        // `impl Hashed for [u8]` and `impl Hashed for Vec<u8>`: a slice has the one, a Vec the other.
        let lists = if key == "Vec" { vec![&mut own, &mut from_traits] } else { Vec::new() };
        for ids in lists {
            if ids.len() > 1 && ids.iter().any(|i| !other_list(&self.sigs[*i].self_ty, &t)) {
                ids.retain(|i| !other_list(&self.sigs[*i].self_ty, &t));
            }
        }
        // What a number can do by itself comes before a trait that calls something the same.
        let mine = !self.in_lib && self.trait_methods.get(name).is_some_and(|l| l.iter().any(|tr| self.own_trait(tr)));
        let contested = mine || !from_traits.is_empty();
        if own.is_empty() && contested && name != "from" && name != "try_from" && (is_int(&key) || is_float(&key)) {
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
        // std.rsi files slice methods under Vec, but rustc only finds those one deref later,
        // after any trait implemented for Vec itself.
        let sliced = (key == "Vec" || key == "Array") && !own.is_empty() && !self.sigs[own[0]].user && !OWN_TO_VEC.contains(&name) && !is_slice(&t);
        let sliced = sliced && self.sigs[own[0]].owner != "Array";
        let foreign = |i: &&usize| {
            let s = &self.sigs[**i];
            !s.user || !s.trait_name.is_empty() && !self.own_trait(&s.trait_name)
        };
        if let Some(first) = own.first().or(from_traits.first()).filter(foreign) {
            if mine && (own.is_empty() || sliced || self.gives_way(*first, &t)) {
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
        for id in for_any.iter().flat_map(|k| self.under(k, name)) {
            let s = &self.sigs[id];
            if !self.can_call(&s.trait_name) {
                continue;
            }
            let mut map = HashMap::new();
            if self.matches(&s.self_ty, &t, &mut map) && self.bounds_hold(&s.bounds, &map) {
                return vec![id];
            }
        }
        if let Some(ts) = self.trait_methods.get(name) {
            for tr in ts.iter().filter(|tr| self.can_call(tr)) {
                if self.implements(&t, tr) {
                    let ids = self.under(tr, name);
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
            "String" => "str",
            "Array" | "VecDeque" | "LinkedList" => "Vec",
            _ if is_range(&t) => "Range",
            _ => {
                if is_int(&key) {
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
    fn has_shape(&self, t: &Ty, name: &str) -> bool {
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

    fn prelude(&self, key: &str, name: &str) -> Vec<usize> {
        self.under(key, name).into_iter().filter(|i| !self.sigs[*i].user).collect()
    }

    // Several impls of one trait (From<A>, From<B>, Mul<f64>, Mul<V2>...): pick by argument.
    fn pick(&self, on: &Ty, ids: &Vec<usize>, args: &Vec<Ty>, line: usize) -> usize {
        if self.sigs[ids[0]].name == "from" && args.len() == 1 && self.is_itself(on, &args[0]) {
            return self.under("Any", "itself")[0];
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
                // `From<A>` and `From<Vec<A::Item>>`: a Vec is only an A if A's bounds say so.
                let p = self.renormalize(&subst(&s.params[0], &map));
                if !strict || self.matches(&p, &arg, &mut map) && self.bounds_hold(&s.bounds, &map) {
                    return *id;
                }
            }
        }
        let arg = self.shallow(&args[0]);
        if let (Some(id), false) = (std, has_var(&self.resolved(&args[0]))) {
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
        if line != 0 && ids.iter().all(|i| self.sigs[*i].user) && !has_var(&self.resolved(&arg)) && !has_var(&self.resolved(on)) {
            let name = &self.sigs[ids[0]].name;
            die(line, &format!("cannot tell which `{}` of `{}` takes a `{}`", name, show(&self.full(on)), show(&self.full(&arg))));
        }
        ids[0]
    }

    // `impl From<T> for T`: is `x` for `T::from(x)` a T already?
    fn is_itself(&self, on: &Ty, x: &Ty) -> bool {
        let (on, x) = (self.resolved(&self.own(on)), self.resolved(&self.own(x)));
        self.is_user(&con_name(&on)) && !has_var(&on) && self.full_own(&on) == self.full_own(&x)
    }

    // `V::from(x)` with `From<u8>` and `From<i32>`, and x some number that may turn out to be either: the
    // impls to choose from once that is known.
    fn number_froms(&self, id: usize, arg: &Ty) -> Vec<usize> {
        let open = matches!(self.shallow(arg), Ty::Var(v) if self.kinds[v] != 'a');
        let s = &self.sigs[id];
        if !open || !s.user || s.trait_name != "From" {
            return Vec::new();
        }
        let numbers = |i: &usize| {
            let of = &self.sigs[*i];
            of.self_ty == s.self_ty && of.generics.is_empty() && of.params.first().is_some_and(|p| self.matches(p, arg, &mut HashMap::new()))
        };
        let found: Vec<usize> = self.under(&key_of(&s.self_ty), "from").into_iter().filter(numbers).collect();
        if found.len() > 1 && found.contains(&id) { found } else { Vec::new() }
    }

    // Std's own version of a method that the program implements for one of std's types, with
    // another type for the argument.
    fn std_way(&self, on: &Ty, ids: &Vec<usize>) -> Option<usize> {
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
    fn collectors(&self, t: &Ty, item: &Ty) -> Vec<usize> {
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

    // How to clone a `t` that has references inside: false for what stays shared, true for what does
    // not, and a list for the parts of a library type. None if all of it is copied.
    pub fn dup_parts(&self, t: &Ty) -> Option<String> {
        match t {
            Ty::RefMut(_) => Some("false".to_string()),
            Ty::Ref(x) => {
                // Nobody can tell a number from its copy, nor a string, unless they look at addresses.
                let same = scalar(x) || !self.low && ["str", "String"].contains(&con_name(x).as_str()) && !is_borrow(x);
                if same { None } else { Some("false".to_string()) }
            }
            Ty::Con(n, args) => {
                const HOLDERS: [&str; 17] = [
                    "Vec", "Array", "VecDeque", "LinkedList", "Option", "Result", "tuple", "HashMap", "BTreeMap", "HashSet", "BTreeSet", "BinaryHeap", "Reverse", "Cell",
                    "RefCell", "Bound", "Poll",
                ];
                if n == "Box" {
                    return self.dup_parts(&args[0]);
                }
                if !HOLDERS.contains(&n.as_str()) {
                    return None;
                }
                let parts: Vec<Option<String>> = args.iter().map(|a| self.dup_parts(a)).collect();
                if parts.iter().all(|p| p.is_none()) {
                    return None;
                }
                Some(format!("[{}]", parts.into_iter().map(|p| p.unwrap_or("true".to_string())).collect::<Vec<_>>().join(", ")))
            }
            _ => None,
        }
    }

    // Where a method of a trait of the program's is declared, if it is called on a number of which nobody
    // knows yet what type it has.
    fn of_number(&self, t: &Ty, sig: usize) -> Option<usize> {
        if !matches!(self.shallow(t), Ty::Var(v) if self.kinds[v] != 'a') || !self.own_trait(&self.sigs[sig].trait_name) {
            return None;
        }
        self.in_trait(&self.sigs[sig].trait_name, &self.sigs[sig].name).into_iter().find(|i| self.sigs[*i].in_trait)
    }

    // If only one type of number has the trait, then that is what it is.
    fn ask_number(&mut self, c: &Callee) {
        let sig = self.sigs[c.sig].clone();
        self.pending.push(Pending::Bound(c.self_ty.clone(), Ty::Con(sig.trait_name.clone(), c.args[..sig.n_impl].to_vec())));
    }

    // `T: As<u8> + As<f32>`: the method of the bound that takes `first`, its first argument. If that does not
    // decide it, the call goes to the trait's declaration, and `close` finds the impl.
    fn told_twice(&self, tag: &str, recv: &Ty, bound: &Ty, name: &str, first: Option<&Ty>) -> Option<(usize, Option<Ty>)> {
        let tr = con_name(bound);
        let mut told: Vec<(usize, Ty)> = Vec::new();
        for b in self.promises(tag) {
            if con_name(&b) == tr && !told.iter().any(|t| t.1 == b) {
                told.push((self.select(recv, &tr, &crate::program::con_args(&b), name)?, b));
            }
        }
        if told.len() < 2 {
            return None;
        }
        if let Some(t) = first {
            told.retain(|(id, b)| {
                let s = &self.sigs[*id];
                let given = if s.in_trait { s.generics.iter().cloned().zip(crate::program::con_args(b)).collect() } else { HashMap::new() };
                s.params.first().is_none_or(|p| self.matches(&subst(p, &given), t, &mut HashMap::new()))
            });
        }
        if let [(id, b)] = told.as_slice() {
            return Some((*id, Some(b.clone())));
        }
        self.in_trait(&tr, name).into_iter().find(|i| self.sigs[*i].in_trait).filter(|_| self.own_trait(&tr)).map(|id| (id, None))
    }

    // `let n: u8 = x.as_()`, with `impl As<u8>` and `impl As<f32>`: only the result will tell which. Then
    // the call goes to the trait's declaration, and `close` finds the impl.
    fn undecided(&mut self, res: &Res, args: &Vec<Expr>) -> Option<usize> {
        let s = self.sigs[res.callee.sig].clone();
        if s.in_trait || !s.user || !self.own_trait(&s.trait_name) || self.traits.get(&s.trait_name).map(|t| t.generics.is_empty()).unwrap_or(true) && !has_var(&self.resolved(&res.recv)) {
            return None;
        }
        let mut ids: Vec<usize> = self.lookup_all(&res.recv, &s.name).into_iter().filter(|i| self.sigs[*i].trait_name == s.trait_name && !self.sigs[*i].in_trait).collect();
        if res.bound.is_some() {
            return None;
        }
        if ids.len() > 1 && !args.is_empty() {
            let t = self.infer(&args[0]);
            ids.retain(|i| self.matches(&self.sigs[*i].params[0], &t, &mut HashMap::new()));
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

    pub fn inst_ret(&self, c: &Callee) -> Ty {
        self.full(&self.sigs[c.sig].ret)
    }

    // The program's own impls of an operator for `t`. A method that happens to be called `mul` but
    // belongs to another trait is no operator.
    fn operator(&self, t: &Ty, method: &str) -> Vec<usize> {
        let ours = |ids: Vec<usize>| ids.into_iter().filter(|i| self.sigs[*i].user && self.sigs[*i].trait_name == op_trait(method)).collect::<Vec<_>>();
        let found = self.lookup(t, method);
        // The type may have a `neg` of its own next to that of its `impl Neg`, but `-x` never means that.
        if found.first().is_some_and(|i| self.sigs[*i].user && self.sigs[*i].trait_name.is_empty()) { ours(self.lookup_all(t, method)) } else { ours(found) }
    }

    // What `t` uses for one particular trait's method, whatever else shares the name.
    pub fn callee_in(&mut self, t: &Ty, of: &Ty, name: &str) -> Option<Callee> {
        let (tr, args) = (con_name(of), crate::program::con_args(of));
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
        def.supers.iter().map(|s| (con_name(s), crate::program::con_args(&self.lower_in(s, &map)))).collect()
    }

    // Like lookup, but keeps every candidate: impls first, then trait defaults.
    fn lookup_all(&self, t: &Ty, name: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut others = Vec::new(); // for a slice, where this is a Vec, or the other way round
        let own = self.root(t);
        if is_own(&own) {
            out = self.lookup_own(&own, name);
            out.extend(self.lookup_all(&peel_one(&own), name));
            return out;
        }
        let any = self.for_any.contains(name) || self.unread.contains(name);
        for key in if any { keys_of(t) } else { vec![key_of(t)] } {
            for id in self.under(&key, name) {
                let s = &self.sigs[id];
                let mut map = HashMap::new();
                if !s.in_trait && self.matches(&s.self_ty, t, &mut map) && self.bounds_hold(&s.bounds, &map) {
                    if other_list(&s.self_ty, &self.shallow(t)) { others.push(id) } else { out.push(id) }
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
        let mut out = Callee { sig: c.sig, args: c.args.iter().map(|a| self.exact(a)).collect(), self_ty: self.full_own(&c.self_ty) };
        let sig = &self.sigs[c.sig];
        if sig.in_trait && !self.own_trait(&sig.trait_name) {
            out.self_ty = peel(&out.self_ty);
        }
        if !sig.in_trait || is_dyn(&out.self_ty) {
            return out;
        }
        // Resolved to the trait's declaration while the type was still open. Now it is not.
        for id in self.lookup_all(&out.self_ty, &sig.name) {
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
    fn by_bound(&self, t: &Ty, name: &str) -> Option<(usize, Ty, Ty)> {
        let (tag, cur) = match self.known_as(t) {
            Some(tag) => {
                let own = self.raw(t);
                (tag, if is_own(&own) { own } else { self.shallow(t) })
            }
            None if !self.given.is_empty() => (self.known_as(&unboxed(&self.raw(t))?)?, self.shallow(t)), // a `Box<T>` leads to a T
            None => return None,
        };
        if let Some((id, b)) = self.promised(&tag, &cur, name) {
            return Some((id, cur, b));
        }
        for (key, by) in [(format!("&{}", tag), ref_to(cur.clone())), (format!("&mut {}", tag), mut_to(cur))] {
            if let Some((id, b)) = self.promised(&key, &by, name) {
                return Some((id, by, b));
            }
        }
        None
    }

    // The program's methods called `name` for exactly this type, inherent ones first; None if std has one, too.
    fn ours(&self, t: &Ty, name: &str) -> Option<Vec<usize>> {
        let own = self.root(t);
        let mut out = Vec::new();
        if is_own(&own) {
            out = self.lookup_own(&own, name);
        } else {
            let cur = self.shallow(t);
            let n = con_name(&cur);
            let number = if is_int(&n) { "Int" } else if is_float(&n) { "Float" } else { "" };
            if matches!(&cur, Ty::Var(_)) || !number.is_empty() && !self.under(number, name).is_empty() {
                return None;
            }
            let mut elsewhere = Vec::new();
            for id in self.lookup_all(&cur, name) {
                let s = &self.sigs[id];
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
                let again = again || s.in_trait && elsewhere.contains(&s.trait_name);
                if self.can_call(&s.trait_name) && !again && !sized && (!s.user || self.sees(self.defs[id].seen_in)) {
                    out.push(id);
                }
            }
        }
        if out.iter().any(|i| !self.sigs[*i].user || self.sigs[*i].recv.is_some()) {
            return None;
        }
        out.sort_by_key(|i| !self.sigs[*i].trait_name.is_empty());
        Some(out)
    }

    // One step of rustc's own search, for where several methods of the program have this name: what takes
    // `t` as it is, then what takes `&t`, then what takes `&mut t`. Gives the method, its Self, and
    // whether that is behind one more reference.
    fn by_rule(&self, t: &Ty, name: &str) -> Option<(usize, Ty, bool)> {
        let count = self.named.get(name).copied().unwrap_or(0);
        if count < 2 || !self.under("Any", name).is_empty() || !self.under("Iter", name).is_empty() || self.known_as(t).is_some() {
            return None;
        }
        let cur = if is_own(&self.raw(t)) { self.raw(t) } else { self.shallow(t) };
        if is_range(&self.unreferenced(t)) && !self.prelude("Range", name).is_empty() {
            return None; // std.rsi has it once for all kinds of range
        }
        let here = self.ours(&cur, name)?;
        let of = |list: &Vec<usize>, kind: SelfKind| list.iter().copied().find(|i| self.sigs[*i].self_kind == kind);
        let inherent = |i: &usize| self.sigs[*i].trait_name.is_empty();
        let whole = of(&here, SelfKind::Value);
        if whole.is_some_and(|i| inherent(&i)) {
            return Some((whole.unwrap(), cur, false));
        }
        if let Ty::Ref(x) | Ty::RefMut(x) = &cur {
            if self.known_as(x).is_some() {
                return None;
            }
            let kind = if let Ty::Ref(_) = &cur { SelfKind::Shared } else { SelfKind::Mut };
            if let Some(id) = of(&self.ours(x, name)?, kind).filter(|i| inherent(i) || whole.is_none()) {
                return Some((id, if is_own(&self.raw(x)) { self.raw(x) } else { self.shallow(x) }, true));
            }
        }
        if let Some(id) = whole {
            return Some((id, cur, false));
        }
        for (by, kind) in [(ref_to(cur.clone()), SelfKind::Shared), (mut_to(cur.clone()), SelfKind::Mut)] {
            let whole = self.ours(&by, name)?;
            let (a, b) = (of(&here, kind), of(&whole, SelfKind::Value));
            match (a, b) {
                (Some(id), other) if inherent(&id) || !other.is_some_and(|i| inherent(&i)) => return Some((id, cur, false)),
                (_, Some(id)) => return Some((id, by, false)),
                _ => {}
            }
        }
        // Nothing for the Box itself: then for what is in it, which in Ruby is the same thing.
        if is_own(&cur) { self.by_rule(&peel_one(&cur), name) } else { None }
    }

    fn probe(&self, t: &Ty, name: &str) -> Option<(usize, Ty, Option<Ty>)> {
        if let Some((id, recv, bound)) = self.by_bound(t, name) {
            return Some((id, recv, Some(bound)));
        }
        let ids = self.lookup(t, name);
        if ids.is_empty() { None } else { Some((ids[0], self.shallow(t), None)) }
    }

    // As rustc does it, a trait that is not in scope has no methods. Should that lead nowhere (what
    // macros write has scopes of its own), then any will do.
    fn find_method(&mut self, ty: &Ty, name: &str, line: usize) -> Res {
        let mut promised = HashSet::new();
        for b in self.tag_of(ty).map(|tag| self.promises(&strip_tag(&tag))).unwrap_or_default() {
            if let Ty::Con(n, args) = &b {
                promised.extend(self.supers_of(n, args).into_iter().map(|(n, _)| n));
                promised.insert(n.clone());
            }
        }
        self.vouched.replace(promised);
        let found = self.search_everywhere(ty, name, line);
        self.vouched.borrow_mut().clear();
        found
    }

    fn search_everywhere(&mut self, ty: &Ty, name: &str, line: usize) -> Res {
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
        die(line, &format!("no method `{}` on `{}`, or Verneuil has not learned it yet", name, show(&self.full(ty))))
    }

    // `T: AsRef<OsStr>` where T is a str, and the program has an `AsRef` of its own for that: the one
    // that was promised is std's.
    fn promised_as_ref(&mut self, ty: &Ty) -> Option<Res> {
        let mut chain = vec![self.tagged(ty)];
        while let Ty::Ref(x) | Ty::RefMut(x) = self.shallow(&chain[chain.len() - 1]) {
            let next = self.tagged(&x);
            chain.push(next);
        }
        let want = chain.iter().filter_map(|t| self.tag_of(t)).find_map(|tag| {
            self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if n == "AsRef" && a.len() == 1 => Some(a),
                _ => None,
            })
        })?;
        let last = chain[chain.len() - 1].clone();
        let t = self.shallow(&last);
        let ours = self.impls.get("AsRef")?.iter().any(|i| {
            let mut map = HashMap::new();
            self.matches(&i.self_ty, &t, &mut map) && self.args_fit("AsRef", &i.args, &want, &t, &mut map)
        });
        if ours {
            return None;
        }
        let chain: Vec<Ty> = chain.iter().map(|t| self.shallow(t)).collect();
        let id = self.under("Any", "as_ref")[0];
        Some(self.found(id, t, chain, false))
    }

    // What a Box, Rc or Cow, or a reference to one, gives as `as_ref()`, before what is in it is asked;
    // and the types on the way there.
    fn pointed_at(&self, ty: &Ty) -> Option<(Vec<Ty>, Ty)> {
        let mut t = self.own(ty);
        let mut chain = vec![self.shallow(ty)];
        while let Ty::Ref(x) | Ty::RefMut(x) = &t {
            t = self.own(x);
            chain.push(self.shallow(&t));
        }
        match &t {
            Ty::Con(n, a) if ["Box", "Rc", "Arc", "Cow"].contains(&n.as_str()) && !self.is_user(n) => {
                let user = self.impls.get("AsRef").is_some_and(|l| l.iter().any(|i| self.matches(&i.self_ty, &t, &mut HashMap::new())));
                if user { None } else { Some((chain, self.own(&a[0]))) }
            }
            _ => None,
        }
    }

    fn search_method(&mut self, ty: &Ty, name: &str, line: usize) -> Option<Res> {
        let start = self.shallow(ty);
        if ["get_ref", "get_mut", "get_unchecked_mut", "into_ref"].contains(&name) && self.is_pinned(ty) {
            // Pin's own, whatever it is a Pin of and whatever methods that has: the reference inside.
            let mut chain = vec![start];
            let mut t = self.raw(ty);
            while let Ty::Ref(x) | Ty::RefMut(x) = &t {
                t = self.raw(x);
                chain.push(self.shallow(&t));
            }
            let id = self.under("Any", "get_mut")[0];
            return Some(self.found(id, self.shallow(&t), chain, false));
        }
        if name == "clone" || name == "to_owned" {
            // `x.clone()` copies one level of reference, no more; the reference itself if what it leads to has
            // no Clone, or if all that is known about x is that it is a T.
            let mut chain = vec![start.clone()];
            let itself = |x: &Ty| {
                let x = self.shallow(x);
                let n = con_name(&x);
                ["str", "std::OsStr", "std::Path"].contains(&n.as_str()) || is_slice(&x) || n.starts_with("dyn ")
                    || self.is_user(&n) && !self.implements(&x, "Clone")
                    || self.known_as(ty).is_some_and(|t| !t.starts_with('&') && !t.starts_with('='))
            };
            let mut t = match &start {
                Ty::Ref(x) if name == "clone" && itself(x) => start.clone(),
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
            while self.lacks(&t, "Clone") {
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
            let ids = self.lookup(&t, name);
            let sig = if ids.is_empty() { self.under("Any", name)[0] } else { ids[0] };
            return Some(self.found(sig, t, chain, false));
        }
        if let ("as_ref" | "as_mut" | "get_ref" | "get_mut" | "get_unchecked_mut", Ty::Con(n, of)) = (name, self.raw(ty)) {
            // `Pin<&mut Option<F>>::as_mut` borrows the pin again: it is not the Option's.
            if let (true, Some(Ty::Ref(x) | Ty::RefMut(x))) = (n == "Pin", of.first().map(|p| self.own(p))) {
                let inner = self.shallow(&x);
                if !self.is_user(&con_name(&inner)) {
                    let id = self.under("Any", if name == "as_ref" || name == "get_ref" { "as_ref" } else { "as_mut" })[0];
                    return Some(self.found(id, inner.clone(), vec![start.clone(), inner], false));
                }
            }
        }
        if name == "as_ref" {
            if let Some(res) = self.promised_as_ref(ty) {
                return Some(res);
            }
            if let Some((mut chain, inner)) = self.pointed_at(ty) {
                let inner = self.shallow(&inner);
                chain.push(inner.clone());
                let id = self.under("Any", name)[0];
                return Some(self.found(id, inner, chain, false));
            }
        }
        if name == "as_ref" || name == "as_mut" {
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
                t = self.shallow(&next);
                chain.push(t.clone());
            }
            if chain.len() > refs {
                let ids = self.lookup(&t, name);
                let sig = if ids.is_empty() { self.under("Any", name)[0] } else { ids[0] };
                return Some(self.found(sig, t, chain, false));
            }
        }
        let mut chain = vec![self.tagged(ty)];
        let mut nearer_than = false;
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
                let place = chain[chain.len() - 1].clone();
                if let (false, Some((id, recv, bound))) = (self.known(&cur), self.by_bound(&place, name)) {
                    let mut res = self.found(id, recv, chain, false);
                    res.bound = Some(bound);
                    return Some(res);
                }
                if !self.known(&cur) {
                    die(line, &format!("cannot infer the receiver type of `.{}()`; add an annotation", name));
                }
                continue;
            }
            if name == "into_iter" || name == "iter" {
                // Iterating a borrowed collection yields borrowed items.
                if let Ty::Ref(x) | Ty::RefMut(x) = &cur {
                    let inner = self.shallow(x);
                    let builtin = ["Vec", "Array", "VecDeque", "LinkedList", "HashMap", "BTreeMap", "HashSet", "BTreeSet", "Option"];
                    if name == "into_iter" && builtin.contains(&con_name(&inner).as_str()) && self.deref_step(&inner).is_none() {
                        let is_mut = self.is_mut(&cur);
                        let ids = self.lookup(&inner, if is_mut { "iter_mut" } else { "iter" });
                        chain.push(inner.clone());
                        return Some(self.found(ids[0], inner, chain, false));
                    }
                }
            }
            let place = chain[chain.len() - 1].clone();
            if let Some((id, recv, inside)) = self.by_rule(&place, name) {
                if inside {
                    chain.push(recv.clone());
                }
                return Some(self.found(id, recv, chain, false));
            }
            if let Some(kind) = match &cur {
                Ty::Ref(_) => Some(SelfKind::Shared),
                Ty::RefMut(_) => Some(SelfKind::Mut),
                _ => None,
            } {
                // For `r: &mut R`, `r.gen()` takes `&mut self` of R before it would borrow r again.
                // With `impl<T: RngCore> Rng for T`, both would do.
                let inner = self.deref_step(&self.tagged(&place)).unwrap();
                let taken = match (self.probe(&place, name), self.tagged(&place)) {
                    // Written as a type parameter, it is no reference as far as the caller can tell.
                    (Some(_), Ty::Tag(_, _)) => true,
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
            if let Some((id, recv, bound)) = self.by_bound(&place, name) {
                let mut res = self.found(id, recv, chain, false);
                res.bound = Some(bound);
                return Some(res);
            }
            let mut own = self.raw(&place);
            let mut arc = None;
            while is_own(&own) {
                if is_arc(&own) {
                    arc = Some(own.clone());
                }
                let ids = self.with_self(self.lookup_own(&own, name));
                if !ids.is_empty() {
                    return Some(self.found(ids[0], own, chain, false));
                }
                own = self.raw(&peel_one(&own));
            }
            let mut ids = self.with_self(self.lookup(&cur, name));
            if ids.is_empty() && self.deref_step(&cur).is_none() {
                self.lenient.set(true);
                ids = self.with_self(self.lookup(&cur, name));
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
                if self.sigs[*id].user && (!by_value || !self.sigs[*id].trait_name.is_empty()) && !nearer_than {
                    let nearer = match self.by_bound(x, name) {
                        Some((id, _, _)) => Some(id),
                        None => self.with_self(self.lookup(x, name)).first().copied(),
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
                Ty::Ref(_) | Ty::RefMut(_) => {}
                _ => {
                    let mut ways = vec![ref_to(cur.clone()), mut_to(cur.clone())];
                    if let (Ty::Con(n, args), false) = (&cur, is_slice(&cur)) {
                        if n == "Vec" || n == "Array" {
                            ways.push(mut_to(slice_of(args[0].clone())));
                        }
                    }
                    for by in ways {
                        let ids = self.with_self(self.lookup(&by, name));
                        if !ids.is_empty() && self.sigs[ids[0]].user && self.sigs[ids[0]].self_kind == SelfKind::Value {
                            return Some(self.found(ids[0], by, chain, false));
                        }
                    }
                    let iterable = (is_range(&cur) && self.item_of(&cur).is_some()) || self.has_impl(&cur, "Iterator") || con_name(&cur).starts_with("dyn ") && self.item_of(&cur).is_some() || is_con(&cur, "Receiver") && name == "into_iter";
                    if iterable && !self.prelude("Iter", name).is_empty() {
                        let item = self.item_of(&cur).unwrap();
                        let sig = self.prelude("Iter", name)[0];
                        return Some(self.found(sig, con1("Iter", item), chain, true));
                    }
                }
            }
            match self.deref_step(&cur) {
                Some(next) => chain.push(next),
                // `impl Width for str`, called on a String.
                None if is_con(&cur, "String") => chain.push(con("str")),
                None if con_name(&cur) == "Array" => chain.push(slice_of(self.item_of(&cur).unwrap())),
                None => break,
            }
        }
        let raw = self.under("PtrTo", name);
        if self.is_mut(&start) && !raw.is_empty() {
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
                "cmp" | "max" | "min" | "clamp" => "Ord",
                "partial_cmp" | "lt" | "le" | "gt" | "ge" => "PartialOrd",
                "eq" | "ne" => "PartialEq",
                "hash" => "Hash",
                _ => "",
            };
            let mut t = t;
            while !needs.is_empty() && self.lacks(&t, needs) {
                let Some(next) = self.deref_step(&t) else { break };
                t = self.shallow(&next);
                chain.push(t.clone());
            }
            return Some(self.found(any[0], t, chain, false));
        }
        None
    }

    // A type of the program's own without this trait?
    fn lacks(&self, t: &Ty, trait_name: &str) -> bool {
        let n = con_name(t);
        let single = ["Guard", "Lazy", "Mutex", "RwLock", "Condvar", "Barrier", "Once", "UnsafeCell", "JoinHandle", "Receiver"].contains(&n.as_str());
        if trait_name == "Clone" && !self.is_user(&n) && !is_own(&self.raw(t)) && (single || n.starts_with("Atomic")) {
            return true;
        }
        self.is_user(&con_name(t)) && !is_own(&self.raw(t)) && !self.implements(t, trait_name)
    }

    pub fn is_mut(&self, t: &Ty) -> bool {
        matches!(self.bare(t), Ty::RefMut(_))
    }

    fn found(&self, sig: usize, recv: Ty, chain: Vec<Ty>, to_iter: bool) -> Res {
        Res { callee: Callee { sig, args: Vec::new(), self_ty: recv.clone() }, recv, chain, to_iter, bound: None }
    }

    // The same for a path that stands for a value. `struct Tok { .. }` leaves that name to a function.
    pub fn value_ctor(&mut self, canon: &Vec<String>) -> Option<Ctor> {
        let c = self.ctor(canon)?;
        if c.variant.is_empty() && c.shape == Shape::Named { None } else { Some(c) }
    }

    // What is in front of `{ x: 1 }`, which may also be a type that belongs to another: `Self::Config { .. }`,
    // which is `known`.
    pub fn braces_ctor(&mut self, canon: &Vec<String>, known: Option<&Ty>) -> Option<Ctor> {
        if let Some(c) = self.ctor(canon) {
            return Some(c);
        }
        let t = self.lower(known.filter(|_| canon.len() == 2)?);
        let t = self.holes(&t);
        let c = self.ctor(&vec![con_name(&strip(&self.shallow(&t)))])?;
        self.unify(&c.ty, &strip(&t));
        Some(c)
    }

    pub fn ctor(&mut self, canon: &Vec<String>) -> Option<Ctor> {
        let mut last = canon[canon.len() - 1].clone();
        let mut owner = if canon.len() > 1 { canon[canon.len() - 2].clone() } else { String::new() };
        let mut given: Option<Ty> = None;
        if owner == "Self" || self.aliases.contains_key(&owner) {
            let t = self.lower(&con(&owner));
            owner = con_name(&t);
            given = Some(t);
        }
        // A variant may go by the name of an alias.
        let variant = self.enums.get(&owner).is_some_and(|e| e.variants.iter().any(|v| v.name == last));
        if !variant && (last == "Self" || self.aliases.contains_key(&last)) {
            let t = self.lower(&con(&last));
            last = con_name(&t);
            given = Some(t);
        }
        if owner.is_empty() {
            owner = match last.as_str() {
                "Some" | "None" => "Option".to_string(),
                "Ok" | "Err" => "Result".to_string(),
                _ => owner,
            };
        }
        let mut found: Option<(String, Vec<Generic>, Vec<FieldDef>, Shape, String)> = None;
        if let Some(e) = self.enums.get(&owner) {
            if let Some(v) = e.variants.iter().find(|v| v.name == last) {
                found = Some((owner.clone(), e.generics.clone(), v.fields.clone(), v.shape, last.clone()));
            }
        }
        // `B::Z`, `Self::Z` and `T::Z` are constants, whatever struct Z there may be.
        let first = &canon[canon.len().max(2) - 2];
        let of_type = canon.len() > 1 && (first == "Self" || self.env.contains_key(first)) || self.enums.contains_key(&owner) || self.structs.contains_key(&owner) || self.traits.contains_key(&owner) || self.env.contains_key(&owner) || is_int(&owner) || is_float(&owner);
        if found.is_none() && !of_type {
            if let Some(s) = self.structs.get(&last) {
                found = Some((last.clone(), s.generics.clone(), s.fields.clone(), s.shape, String::new()));
            }
        }
        let (name, generics, fields, shape, variant) = found?;
        let mut args = Vec::new();
        for _ in &generics {
            args.push(self.fresh());
        }
        let ty = Ty::Con(name, args.clone());
        if let Some(g) = &given {
            let g = self.holes(g);
            self.unify(&ty, &g);
        }
        let mut typed = Vec::new();
        for f in &fields {
            typed.push(FieldDef { name: f.name.clone(), ty: self.field_ty(&generics, &args, &f.ty), seen_in: None });
        }
        // `struct Guard<T, F: FnMut(&mut T)>`: what a closure given for F is passed.
        for (g, a) in generics.iter().zip(&args) {
            for b in &g.bounds {
                if let Ty::Fn(_, _) = b {
                    let f = self.field_ty(&generics, &args, b);
                    let f = self.some_fn(f);
                    self.unify(a, &f);
                }
            }
        }
        Some(Ctor { ty, fields: typed, shape, variant })
    }

    pub fn field_ty(&mut self, generics: &Vec<Generic>, args: &Vec<Ty>, t: &Ty) -> Ty {
        let mut env = HashMap::new();
        for (g, a) in generics.iter().zip(args) {
            env.insert(g.name.clone(), a.clone());
        }
        let saved = std::mem::replace(&mut self.env, env);
        let scope = std::mem::replace(&mut self.scope, generics.clone());
        let lowered = self.lower(t);
        self.env = saved;
        self.scope = scope;
        self.holes(&lowered)
    }

    fn inst(&mut self, id: usize, self_ty: Option<Ty>, gens: &Vec<Ty>) -> Inst {
        let mut sig = self.sigs[id].clone();
        if !sig.user && self_ty.as_ref().map(|t| is_arc(&self.raw(t))).unwrap_or(false) {
            let mut own = (*sig).clone();
            own.ret = arced(&own.ret);
            own.params = own.params.iter().map(|p| arced(p)).collect();
            sig = Rc::new(own);
        }
        if self.low && sig.user && !matches!(&sig.ret, Ty::Param(_) | Ty::Var(_)) {
            let ret = unnamed_closures(&sig.ret);
            if ret != sig.ret {
                sig = Rc::new(Sig { ret, ..(*sig).clone() });
            }
        }
        let mut map = HashMap::new();
        for g in &sig.generics {
            let v = self.fresh();
            map.insert(g.clone(), v);
        }
        if !gens.is_empty() {
            let own: Vec<String> = sig.generics.iter().skip(sig.n_impl).filter(|g| !g.starts_with("impl#")).cloned().collect();
            for (g, t) in own.iter().zip(gens) {
                let lowered = self.lower(t);
                let t = self.holes(&lowered);
                map.insert(g.clone(), t);
            }
        }
        let st = match &self_ty {
            Some(s) => {
                if sig.self_ty == Ty::Param("Self".to_string()) {
                    s.clone()
                } else {
                    let pattern = subst(&sig.self_ty, &map);
                    let pattern = self.holes(&pattern);
                    let mut s = self.raw(s);
                    while is_own(&s) && !is_own(&pattern) && !matches!(pattern, Ty::Var(_)) {
                        s = self.raw(&peel_one(&s));
                    }
                    self.unify(&pattern, &s);
                    pattern
                }
            }
            None => {
                let t = subst(&sig.self_ty, &map);
                if t == Ty::Param("Self".to_string()) { self.fresh() } else { self.holes(&t) }
            }
        };
        map.insert("Self".to_string(), st.clone());
        // `Fast::default()`, where `type Fast<K, V> = HashMap<K, V, Fx>`: std's impl is for any hasher, and
        // the type says which.
        if let ("HashMap" | "HashSet", "default" | "from_iter", false, Some(t)) = (sig.owner.as_str(), sig.name.as_str(), sig.user, &self_ty) {
            if let (Ty::Con(_, all), Some(s)) = (self.raw(t), map.get("S").cloned()) {
                if all.len() > (if sig.owner == "HashMap" { 2 } else { 1 }) {
                    self.unify(&s, &all[all.len() - 1]);
                }
            }
        }
        if sig.in_trait {
            let object = self.shallow(&strip(&st));
            let own: Vec<Ty> = self.traits.get(&sig.trait_name).map(|def| def.generics.iter().filter_map(|g| map.get(&g.name).cloned()).collect()).unwrap_or_default();
            let plain = own.is_empty();
            if !plain && matches!(object, Ty::Fn(_, _) | Ty::Con(_, _)) {
                // `number.map(..)`, for a function: which `Parser<T>` it is, its signature says. For anything else its
                // impl does, and a `dyn Parser<i64>` says so itself.
                self.pending.push(Pending::Bound(object, Ty::Con(sig.trait_name.clone(), own)));
                self.solve_pending();
            }
            if plain && self.is_user_trait(&sig.trait_name) {
                // A default method: which impl it comes along with can say more about both.
                self.pending.push(Pending::Bound(st.clone(), Ty::Con(sig.trait_name.clone(), Vec::new())));
            }
        }
        if let ("Cow", "from", Ty::Con(_, of), false) = (sig.owner.as_str(), sig.name.as_str(), &st, sig.user) {
            self.pending.push(Pending::CowFrom(map["U"].clone(), of[0].clone()));
        }
        for (target, b) in &bounds_in(&sig.bounds) {
            let of = match target {
                Ty::Param(n) => map[n].clone(),
                // `where T::Item: Into<X>`
                other => {
                    let t = subst(other, &map);
                    self.holes(&t)
                }
            };
            match b {
                Ty::Fn(_, _) => {
                    let f = subst(b, &map);
                    let f = self.holes(&f);
                    // What std does with a function is written in Ruby, and that only wants to call it.
                    let f = if sig.user { self.some_fn(f) } else { f };
                    self.unify(&of, &f);
                }
                Ty::Con(n, args) if n == "Iterator" || n == "IntoIterator" => {
                    if !args.is_empty() {
                        let item = subst(&args[0], &map);
                        let item = self.holes(&item);
                        self.pending.push(Pending::Item(of, item));
                    }
                }
                Ty::Con(n, _) if n == "SliceIndex" => {
                    self.pending.push(Pending::Assoc(of, "=Idx".to_string(), None, con("usize")));
                }
                Ty::Con(n, args) if n == "RangeBounds" && args.len() == 1 => {
                    let item = subst(&args[0], &map);
                    let item = self.holes(&item);
                    self.pending.push(Pending::Assoc(of, "=Idx".to_string(), None, item));
                }
                Ty::Con(tr, args) => {
                    if self.traits.contains_key(tr) || tr == "Into" || tr == "FromIterator" || tr == "Extend" || tr == "Borrow" || (tr == "AsRef" || tr == "AsMut") && args.iter().any(is_slice) || tr == "PartialEq" && !args.is_empty() || tr == "From" && self.is_user(&con_name(&self.shallow(&of))) || OPEN_TO_ALL.contains(&tr.as_str()) && self.impls.contains_key(tr) {
                        let wanted: Vec<Ty> = args.iter().filter(|a| !is_binding(a)).map(|a| subst(a, &map)).collect();
                        let mut open = Vec::new();
                        for a in &wanted {
                            open.push(self.holes(a));
                        }
                        self.pending.push(Pending::Bound(of.clone(), Ty::Con(tr.clone(), open)));
                    }
                    for a in args {
                        if is_binding(a) {
                            if let Ty::Con(n, inner) = a {
                                let t = subst(&inner[0], &map);
                                let t = self.holes(&t);
                                let of_trait = subst(&Ty::Con(tr.clone(), args.iter().filter(|a| !is_binding(a)).cloned().collect()), &map);
                                self.pending.push(Pending::Assoc(of.clone(), n[1..].to_string(), Some(Box::new(of_trait)), t));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let mut params = Vec::new();
        for p in &sig.params {
            let t = subst(p, &map);
            params.push(self.holes(&t));
        }
        let args: Vec<Ty> = sig.generics.iter().map(|g| map[g].clone()).collect();
        let callee = Callee { sig: id, args, self_ty: st };
        for g in sig.generics.iter().filter(|g| g.starts_with("impl#ret")) {
            // What the function returns is its own business. The caller has the bounds.
            let v = map[g].clone();
            let tag = format!("impl~{}{}", self.bind.len(), &g[8..]);
            let bounds: Vec<Ty> = bounds_in(&sig.bounds).iter().filter(|(of, _)| *of == Ty::Param(g.clone())).map(|(_, b)| subst(b, &map)).collect();
            for b in bounds {
                let b = self.holes(&b);
                self.given.entry(tag.clone()).or_insert_with(Vec::new).push(b);
            }
            self.env.insert(tag.clone(), v.clone());
            if let Ty::Var(n) = &v {
                self.opaque.insert(*n, tag.clone());
            }
            map.insert(g.clone(), Ty::Tag(tag, Box::new(v.clone())));
            self.pending.push(Pending::Reveal(callee.clone(), g.clone(), v));
        }
        let r = subst(&sig.ret, &map);
        let ret = self.holes(&r);
        Inst { params, ret, callee }
    }

    // What main or a test returns, also if all it says is `impl Termination`.
    pub fn returned(&mut self, id: usize) -> Ty {
        let sig = Rc::clone(&self.sigs[id]);
        match sig.generics.first() {
            Some(g) => {
                let c = Callee { sig: id, args: vec![con("_")], self_ty: unit() };
                self.reveal(&c, g).unwrap_or(sig.ret.clone())
            }
            None => sig.ret.clone(),
        }
    }

    // The type behind the `impl Trait` that `c` returns, once it is clear what `c` is: whatever comes
    // out of checking its body.
    fn reveal(&mut self, c: &Callee, name: &str) -> Option<Ty> {
        let sig = Rc::clone(&self.sigs[c.sig]);
        let mut c = Callee { sig: c.sig, args: c.args.iter().map(|a| self.resolved(a)).collect(), self_ty: self.resolved(&c.self_ty) };
        let is_open = |g: &String| g.starts_with("impl#ret");
        if has_var(&c.self_ty) || sig.generics.iter().zip(&c.args).any(|(g, a)| !is_open(g) && has_var(a)) {
            return None;
        }
        for (g, a) in sig.generics.iter().zip(c.args.iter_mut()) {
            if is_open(g) {
                *a = con("_");
            }
        }
        let c = self.close(&c);
        let sig = Rc::clone(&self.sigs[c.sig]);
        let which = sig.generics.iter().filter(|g| is_open(g)).position(|g| g == name)?;
        let key = format!("{} {} {:?}", c.sig, show(&c.self_ty), c.args.iter().map(|a| show(a)).collect::<Vec<_>>());
        if let Some(found) = self.revealed.get(&key) {
            return found.get(which).cloned();
        }
        if sig.in_trait && !self.defs[c.sig].body.is_some() || self.revealing.contains(&c.sig) {
            return None;
        }
        self.revealing.push(c.sig);
        let mut aside = Cx::default();
        self.trade(&mut aside);
        self.infer_fn(&c);
        if let Some(b) = &Rc::clone(&self.defs[c.sig]).body {
            self.note_closures(b);
        }
        let found: Vec<Ty> = sig.generics.iter().filter(|g| is_open(g)).map(|g| untag(&self.full_own(&self.env[g]))).collect();
        self.trade(&mut aside);
        self.revealing.pop();
        let one = found.get(which).cloned();
        self.revealed.insert(key, found);
        one
    }

    // Puts away everything that is known about the function being checked, or gets it back.
    fn trade(&mut self, other: &mut Cx) {
        if self.revealing.len() > 1 && self.revealing[..self.revealing.len() - 1].contains(&self.revealing[self.revealing.len() - 1]) || other.types.is_empty() {
            other.types = self.types.clone();
        } else {
            std::mem::swap(&mut self.types, &mut other.types);
        }
        std::mem::swap(&mut self.here, &mut other.here);
        std::mem::swap(&mut self.locals, &mut other.locals);
        std::mem::swap(&mut self.bind, &mut other.bind);
        std::mem::swap(&mut self.kinds, &mut other.kinds);
        std::mem::swap(&mut self.pending, &mut other.pending);
        std::mem::swap(&mut self.tries, &mut other.tries);
        std::mem::swap(&mut self.casts, &mut other.casts);
        std::mem::swap(&mut self.froms, &mut other.froms);
        std::mem::swap(&mut self.turned, &mut other.turned);
        std::mem::swap(&mut self.want, &mut other.want);
        std::mem::swap(&mut self.expect, &mut other.expect);
        std::mem::swap(&mut self.res, &mut other.res);
        std::mem::swap(&mut self.calls, &mut other.calls);
        std::mem::swap(&mut self.chains, &mut other.chains);
        std::mem::swap(&mut self.once, &mut other.once);
        std::mem::swap(&mut self.indexed, &mut other.indexed);
        std::mem::swap(&mut self.derefs, &mut other.derefs);
        std::mem::swap(&mut self.const_res, &mut other.const_res);
        std::mem::swap(&mut self.mut_inner, &mut other.mut_inner);
        std::mem::swap(&mut self.ref_binds, &mut other.ref_binds);
        std::mem::swap(&mut self.env, &mut other.env);
        std::mem::swap(&mut self.gats, &mut other.gats);
        std::mem::swap(&mut self.opaque, &mut other.opaque);
        std::mem::swap(&mut self.adopted, &mut other.adopted);
        self.forget_open();
        std::mem::swap(&mut self.given, &mut other.given);
        std::mem::swap(&mut self.fmt_bounds, &mut other.fmt_bounds);
        std::mem::swap(&mut self.rets, &mut other.rets);
        std::mem::swap(&mut self.loops, &mut other.loops);
        std::mem::swap(&mut self.passed, &mut other.passed);
        std::mem::swap(&mut self.in_lib, &mut other.in_lib);
        std::mem::swap(&mut self.scope_of, &mut other.scope_of);
        std::mem::swap(&mut self.trait_of, &mut other.trait_of);
        std::mem::swap(&mut self.strict, &mut other.strict);
    }

    // ---- functions ----

    fn clear(&mut self) {
        self.locals = Vec::new();
        self.bind = Vec::new();
        self.kinds = Vec::new();
        self.pending = Vec::new();
        self.tries = Vec::new();
        self.casts = Vec::new();
        self.looped = Vec::new();
        self.froms = Vec::new();
        self.turned = Vec::new();
        self.want = None;
        self.expect = HashMap::new();
        self.res = HashMap::new();
        self.calls = HashMap::new();
        self.meant = HashMap::new();
        self.chains = HashMap::new();
        self.through = HashSet::new();
        self.behind_mut = HashSet::new();
        self.behind_ref = HashSet::new();
        self.once = HashSet::new();
        self.indexed = HashSet::new();
        self.derefs = HashMap::new();
        self.const_res = HashMap::new();
        self.mut_inner = HashMap::new();
        self.ref_binds = HashMap::new();
        self.held.borrow_mut().clear();
        self.gats = RefCell::new(HashMap::new());
        self.opaque = HashMap::new();
        self.adopted = HashMap::new();
        self.forget_open();
    }

    // Sets up the types one instance stands for.
    // Every closure has a type of its own: `closure<fn() -> i32, @c12x3>` is the expression 12 in body 3, see `captures.rs`.
    fn closure_type(&self, id: usize, f: Ty) -> Ty {
        if self.low { Ty::Con("closure".to_string(), vec![f, con(&format!("@c{}x{}", id, self.here))]) } else { f }
    }

    // Once the types in `body` are known, so is what its closures hold.
    pub fn note_closures(&mut self, body: &Block) {
        if !self.low {
            return;
        }
        let mut found = Vec::new();
        walk_block(body, &mut |e| {
            if let ExprKind::Closure(params, body, moves) = &e.kind {
                found.push((format!("@c{}x{}", e.id, self.here), self.held_by(e.id, params, body, *moves)));
            }
        });
        for (name, parts) in found {
            if !matches!(self.closure_parts.get(&name), Some(Err(why)) if why == "a closure") {
                self.closure_parts.insert(name, parts);
            }
        }
    }

    fn number_body(&mut self, key: String) {
        let next = self.bodies.len() + 1;
        self.here = *self.bodies.entry(key).or_insert(next);
    }

    pub fn enter(&mut self, c: &Callee) {
        if self.low {
            // What an `impl Trait` in the return type is, this may be about to find out.
            let given = self.sigs[c.sig].generics.iter().zip(&c.args).filter(|(g, _)| !g.starts_with("impl#ret")).map(|(_, a)| show(a)).collect::<Vec<_>>();
            self.number_body(format!("{}|{}|{}", c.sig, given.join(","), show(&c.self_ty)));
        }
        self.in_lib = is_lib_line(self.defs[c.sig].line);
        self.env = HashMap::new();
        for (g, t) in self.sigs[c.sig].generics.iter().zip(&c.args) {
            self.env.insert(g.clone(), t.clone());
        }
        self.env.insert("Self".to_string(), c.self_ty.clone());
        self.const_tys = const_types(&self.sigs[c.sig].bounds);
        self.clear();
    }

    fn own_type(&self, c: &Callee) -> Ty {
        self.env.get("Self").cloned().unwrap_or(c.self_ty.clone())
    }

    // For the length of one body, type parameters remember that they are parameters.
    fn tag_env(&mut self, c: &Callee) {
        let sig = self.sigs[c.sig].clone();
        let plain = self.env.clone();
        for g in &sig.generics {
            if let Some(t) = self.env.get(g).cloned() {
                if !con_name(&t).starts_with('#') {
                    self.env.insert(g.clone(), Ty::Tag(g.clone(), Box::new(t)));
                }
            }
        }
        let own = if sig.in_trait { Ty::Tag("Self".to_string(), Box::new(c.self_ty.clone())) } else { subst(&sig.self_ty, &self.env) };
        // Where the pattern says less than the type, keep the type.
        let same = untag(&own) == c.self_ty;
        self.env.insert("Self".to_string(), if same { own } else { plain["Self"].clone() });
        self.promise(&sig);
    }

    fn untag_env(&mut self) {
        for t in self.env.values_mut() {
            *t = untag(t);
        }
        self.given = HashMap::new();
    }

    pub fn self_param(&self, c: &Callee) -> Ty {
        let s = &self.sigs[c.sig];
        match (&s.recv, s.self_kind) {
            (Some(t), _) => self.concrete(t),
            (None, SelfKind::Mut) => mut_to(self.own_type(c)),
            (None, SelfKind::Shared) => ref_to(self.own_type(c)),
            _ => self.own_type(c),
        }
    }

    // A signature's type under the current environment.
    pub fn concrete(&self, t: &Ty) -> Ty {
        self.renormalize(&subst(t, &self.env))
    }

    pub fn infer_fn(&mut self, c: &Callee) {
        self.enter(c);
        for g in &Rc::clone(&self.sigs[c.sig]).generics {
            if g.starts_with("impl#ret") && is_con(&self.env[g], "_") {
                let v = self.fresh();
                self.env.insert(g.clone(), v);
            }
        }
        self.tag_env(c);
        for (of, b) in bounds_in(&Rc::clone(&self.sigs[c.sig]).bounds) {
            // What it returns has to be what it says, and that can decide what is left open in it.
            if let (Ty::Param(g), Ty::Con(tr, args)) = (&of, &b) {
                if g.starts_with("impl#ret") && self.traits.contains_key(tr) {
                    let v = self.env[g].clone();
                    let plain = Ty::Con(tr.clone(), args.iter().filter(|a| !is_binding(a)).map(|a| self.concrete(a)).collect());
                    for a in args.iter().filter(|a| is_binding(a)) {
                        if let Ty::Con(n, x) = a {
                            let x = self.concrete(&x[0]);
                            self.pending.push(Pending::Assoc(untag(&v), n[1..].to_string(), Some(Box::new(plain.clone())), x));
                        }
                    }
                    self.pending.push(Pending::Bound(untag(&v), plain));
                }
            }
        }
        let f = Rc::clone(&self.defs[c.sig]);
        let s = self.sigs[c.sig].clone();
        self.scope_of = f.scope;
        self.trait_of = s.trait_name.clone();
        self.strict.set(f.scope.to > 0);
        if f.self_kind != SelfKind::Static {
            let t = self.self_param(c);
            let t = if f.self_pinned { con1("Pin", t) } else { t };
            self.locals.push(Local { name: "self".to_string(), at: 0, ty: t });
        }
        for (p, t) in f.params.iter().zip(&s.params) {
            let t = self.concrete(t);
            let t = self.holes(&t);
            self.bind_pat(&p.pat, &t, RefKind::Move);
        }
        let declared = self.concrete(&s.ret);
        let mut ret = self.holes(&declared);
        if f.is_async {
            if let Ty::Con(_, args) = &ret {
                ret = args[0].clone();
            }
        }
        self.fmt_bounds = Vec::new();
        for (g, a) in s.bounds.iter().zip(&c.args) {
            for b in &g.bounds {
                if FMT_TRAITS.contains(&con_name(b).as_str()) {
                    self.fmt_bounds.push((strip(a), con_name(b)));
                }
            }
        }
        self.rets.push(ret.clone());
        if let Some(b) = &f.body {
            let t = self.block(b, Some(ret.clone()));
            self.unify(&ret, &t);
        }
        self.rets.pop();
        self.solve_pending();
        self.strict.set(false);
        self.settle();
        if self.tells {
            self.tell_unsettled(&s.name);
        }
        for (t, line) in std::mem::take(&mut self.looped) {
            if self.item_of(&t).is_none() {
                die(line, &format!("cannot iterate over `{}`", show(&self.full(&t))));
            }
        }
        for (at, ids, gives) in std::mem::take(&mut self.turned) {
            let id = ids.iter().copied().find(|i| self.matches(&self.sigs[*i].ret, &gives, &mut HashMap::new()));
            if let (Some(id), Some(res)) = (id, self.res.get_mut(&at)) {
                res.callee.sig = id;
            }
        }
        for (at, ids, arg) in std::mem::take(&mut self.froms) {
            let arg = self.full(&arg);
            if let (Some(id), Some(c)) = (ids.iter().find(|i| self.sigs[**i].params[0] == arg), self.calls.get_mut(&at)) {
                c.sig = *id;
            }
        }
        self.untag_env();
    }

    fn is_unsettled(&self, t: &Ty) -> bool {
        match t {
            Ty::Var(v) => self.kinds[*v] == 'a',
            Ty::Proj(_, _, _) | Ty::Param(_) => true,
            Ty::Con(_, args) => args.iter().any(|a| self.is_unsettled(a)),
            Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => self.is_unsettled(x),
            Ty::Fn(args, r) => args.iter().any(|a| self.is_unsettled(a)) || self.is_unsettled(r),
        }
    }

    // rustc knows every type by now, or refuses. What is still open here becomes a `()`, and may be a wrong answer.
    fn tell_unsettled(&self, name: &str) {
        for c in self.calls.values() {
            let sig = &self.sigs[c.sig];
            for (g, a) in sig.generics.iter().zip(&c.args) {
                if sig.user && !g.starts_with("impl#ret") && self.is_unsettled(&self.resolved(a)) {
                    eprintln!("unsettled in {}: {} of {}: {}", name, g, sig.name, show(&self.resolved(a)));
                }
            }
        }
    }

    pub fn infer_const(&mut self, e: &Expr, ty: &Ty) {
        self.clear();
        self.in_lib = is_lib_line(e.line);
        // What thread_local! is given is the value, not the key.
        let ty = match ty {
            Ty::Con(n, args) if n == "LocalKey" => &args[0],
            _ => ty,
        };
        // `const MASK: Self::Int = 0xffff_ffff_ffff;`
        let ty = if has_proj(ty) { self.renormalize(ty) } else { ty.clone() };
        self.check(e, &ty);
        self.solve_pending();
        self.settle();
        self.untag_env();
    }

    // What an associated constant's `T::ID` may mean is up to the bounds of its impl, as in a function.
    pub fn enter_const(&mut self, env: &HashMap<String, Ty>, at: Option<&ConstAt>) {
        self.env = env.clone();
        if self.low {
            let mut given: Vec<String> = env.iter().map(|(k, t)| format!("{} {}", k, show(t))).collect();
            given.sort();
            self.number_body(format!("const {}", given.join(",")));
        }
        self.const_tys = at.map(|at| const_types(&at.bounds)).unwrap_or_default();
        let Some(at) = at else { return };
        for g in at.bounds.iter().filter(|g| g.const_ty.is_none()) {
            if let Some(t) = env.get(&g.name) {
                self.env.insert(g.name.clone(), Ty::Tag(g.name.clone(), Box::new(t.clone())));
            }
        }
        let mut list = bounds_in(&at.bounds);
        if at.in_trait {
            self.env.insert("Self".to_string(), Ty::Tag("Self".to_string(), Box::new(env["Self"].clone())));
            list.push((Ty::Param("Self".to_string()), Ty::Con(at.trait_name.clone(), Vec::new())));
        }
        self.promise_all(list);
    }

    // With what arguments a `dyn Tr<args>` is a `wanted`, itself or by way of what Tr asks for. There can be several.
    fn args_above(&self, tr: &str, args: &Vec<Ty>, wanted: &str) -> Vec<Vec<Ty>> {
        let mut out: Vec<Vec<Ty>> = Vec::new();
        let mut todo = vec![(tr.to_string(), args.iter().filter(|a| !is_binding(a)).cloned().collect::<Vec<_>>())];
        let mut seen = Vec::new();
        while let Some((tr, args)) = todo.pop() {
            if seen.contains(&(tr.clone(), args.clone())) {
                continue;
            }
            seen.push((tr.clone(), args.clone()));
            if tr == wanted {
                out.push(args);
            } else if let Some(def) = self.traits.get(&tr) {
                let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args).collect();
                for s in &def.supers {
                    if let Ty::Con(n, given) = s {
                        todo.push((n.clone(), given.iter().filter(|a| !is_binding(a)).map(|a| subst_con(a, &map)).collect()));
                    }
                }
            }
        }
        out
    }

    // Does the program say itself how one of std's types is made from this?
    fn makes(&self, from: &Ty, whole: &Ty) -> bool {
        let Some(list) = self.impls.get("From") else { return false };
        list.iter().any(|i| i.user && con_name(&i.self_ty) == con_name(whole) && i.args.first().is_some_and(|a| self.matches(a, from, &mut HashMap::new())))
    }

    // `T: PartialEq<U>`, where U is only known in part. Most types can be compared with their own kind and nothing
    // else, and what holds others is compared item by item.
    fn compared_with(&mut self, of: &Ty, arg: &Ty, name: &str) -> Option<bool> {
        if !has_var(arg) {
            return None;
        }
        if let (Ty::Ref(a), Ty::Ref(b)) = (of, arg) {
            self.pending.push(Pending::Bound(*a.clone(), con1(name, *b.clone())));
            return Some(true);
        }
        let Ty::Con(n, xs) = of else { return None };
        let foreign = self.impls.get(name).is_some_and(|l| l.iter().any(|i| i.user && i.could_be(n) && !i.args.is_empty()));
        if foreign {
            return None;
        }
        if let ("Vec" | "Array", Ty::Con(m, ys)) = (n.as_str(), &strip(arg)) {
            if m == "Vec" || m == "Array" {
                self.pending.push(Pending::Bound(xs[0].clone(), con1(name, ys[0].clone())));
                return Some(true);
            }
        }
        let same = matches!(arg, Ty::Con(m, _) if m == n);
        if n == "tuple" || same && ["Option", "VecDeque", "Result"].contains(&n.as_str()) && !self.is_user(n) {
            let ys = match arg {
                Ty::Con(_, ys) if same && ys.len() == xs.len() => ys.clone(),
                Ty::Var(_) => {
                    let ys: Vec<Ty> = xs.iter().map(|_| self.fresh()).collect();
                    self.unify(arg, &tuple(ys.clone()));
                    ys
                }
                _ => return None,
            };
            for (x, y) in xs.iter().zip(ys).filter(|(x, _)| !con_name(x).starts_with('#')) {
                self.pending.push(Pending::Bound(x.clone(), con1(name, y)));
            }
            return Some(true);
        }
        let plain = is_int(n) || is_float(n) || ["bool", "char", "()"].contains(&n.as_str());
        if plain || self.derives(n, name) {
            self.unify(arg, of);
            return Some(true);
        }
        // A Vec can be compared with arrays and slices, too: later more may be known.
        if matches!(arg, Ty::Var(_)) && !self.is_user(n) { Some(false) } else { None }
    }

    // `T: Trait<X>` with one of them not fully known: if only one impl can be meant, that says
    // what they are. `connect(("localhost", 80))`: the 80 is a u16, because only that has an impl.
    // False if it is worth asking again later.
    fn settled_by(&mut self, whole: &Ty, tr: &Ty) -> bool {
        let of = self.resolved(whole);
        let (name, args) = match tr {
            Ty::Con(n, args) => (n.clone(), args.iter().map(|a| self.resolved(a)).collect::<Vec<_>>()),
            _ => return true,
        };
        if let Ty::Var(v) = of {
            if self.kinds[v] == 'a' {
                return false;
            }
        }
        if let ("Borrow", Some(to)) = (name.as_str(), args.first()) {
            // Everything can be borrowed as itself, and only these as something else.
            let more = ["String", "Vec", "Array", "Rc", "Cow", "std::OsString", "std::PathBuf", "std::CString"].contains(&con_name(&of).as_str()) || self.impls.contains_key("Borrow") && self.is_user(&con_name(&of));
            if matches!(to, Ty::Var(_)) && !more && !is_own(&self.own(whole)) {
                self.unify(to, &of);
            }
            return !more || !matches!(to, Ty::Var(_));
        }
        if let ("AsRef" | "AsMut", Some(to)) = (name.as_str(), args.first()) {
            // `impl AsRef<[U]>`: of a list its items, of a text its bytes.
            let mut inner = strip(&of);
            while is_con(&inner, "Rc") || is_con(&inner, "Cow") {
                inner = strip(&crate::program::con_args(&inner)[0]);
            }
            if !self.is_user(&con_name(&inner)) {
                if let (Ty::Con(_, u), true) = (to, is_slice(to) && has_var(to)) {
                    let item = match con_name(&inner).as_str() {
                        "Vec" | "Array" => crate::program::con_args(&inner)[0].clone(),
                        "str" | "String" => con("u8"),
                        _ => return !matches!(inner, Ty::Var(_)),
                    };
                    self.unify(&u[0], &item);
                }
                return !matches!(inner, Ty::Var(_));
            }
        }
        if let ("Into", Some(to)) = (name.as_str(), args.first()) {
            // `impl From<usize> for Options` is what makes a usize `Into<Options>`.
            if !self.is_user(&con_name(to)) {
                // `impl Into<Vec<T>>`, given a list, has its items.
                if matches!(strip(&of), Ty::Var(v) if self.kinds[v] == 'a') {
                    return false;
                }
                if has_var(to) && self.makes(&of, to) {
                    return self.settled_by(&to.clone(), &con1("From", of));
                }
                if has_var(to) {
                    self.solve_into(&of, to);
                }
                return true;
            }
            if con_name(to) == con_name(&of) && (has_var(to) || has_var(&of)) {
                // Everything is also `Into` itself.
                let other = self.impls.get("From").map(|l| l.iter().any(|i| self.matches(&i.self_ty, to, &mut HashMap::new()) && {
                    let mut map = HashMap::new();
                    self.matches(&i.self_ty, to, &mut map) && self.args_fit("From", &i.args, &vec![of.clone()], to, &mut map) && self.bounds_hold(&i.bounds, &map)
                }));
                if other != Some(true) {
                    self.unify(&of, to);
                }
                return true;
            }
            return self.settled_by(&to.clone(), &con1("From", of));
        }
        if !has_var(&of) && !args.iter().any(|a| has_var(a)) {
            return true;
        }
        if let ("Borrow", [arg]) = (name.as_str(), &args[..]) {
            // A u8 can only be borrowed as one: `set.get(&0)` of a set of them.
            if is_int(&con_name(&of)) || is_float(&con_name(&of)) {
                self.unify(arg, &of);
            }
            return !matches!(of, Ty::Var(_));
        }
        let filled = name == "Extend" && has_var(&of) && args.first().is_some_and(|a| !is_borrow(a)); // a `Vec<u8>` takes `&u8` as well
        if (name == "FromIterator" || filled) && args.len() == 1 && !self.is_user(&con_name(&of)) {
            if ["Vec", "VecDeque", "LinkedList", "HashSet", "BTreeSet", "BinaryHeap", "HashMap", "BTreeMap", "Option", "Result"].contains(&con_name(&of).as_str()) && !is_slice(&of) {
                self.solve_collect(&of, &args[0]);
            }
            return true;
        }
        if let ("PartialEq" | "PartialOrd", [arg]) = (name.as_str(), &args[..]) {
            if let Some(done) = self.compared_with(&of, arg, &name) {
                return done;
            }
        }
        if OPEN_TO_ALL.contains(&name.as_str()) {
            // Of std's types nobody wrote down what they have; and a derive is one more way.
            let own = self.derives(&con_name(&of), &name) && args.first().is_none_or(|a| self.matches(&of, a, &mut HashMap::new()));
            if !self.is_user(&con_name(&of)) || own {
                return !self.is_user(&con_name(&of));
            }
        }
        // A `dyn Parser<i64>`, or an `impl Parser<i64>`, is a `Parser<U>` with that U.
        if let Ty::Con(n, have) = &strip(&of) {
            let args: Vec<Ty> = args.iter().filter(|a| !is_binding(a)).cloned().collect();
            let mut all = n.strip_prefix("dyn ").map(|tr| self.args_above(tr, have, &name)).unwrap_or_default();
            if all.len() > 1 {
                // `trait Both: Bar<i32> + Bar<bool>`: what is known of the arguments decides.
                all.retain(|have| have.iter().zip(&args).all(|(h, w)| is_con(h, "_") || is_con(w, "_") || self.matches(h, w, &mut HashMap::new())));
                if all.len() > 1 {
                    return false;
                }
            }
            if let Some(have) = all.pop() {
                for (h, w) in have.iter().zip(&args) {
                    if !is_con(h, "_") && !is_con(w, "_") {
                        let h = self.holes(h);
                        self.unify(&h, w);
                    }
                }
                return true;
            }
        }
        let found = self.impls_for(&of, &name, &args);
        if let (true, true, Ty::RefMut(to)) = (moves_bytes(&name), found.is_empty(), &of) {
            // `&mut W` writes where W does. In a Vec, that takes bytes.
            return self.settled_by(&to.clone(), tr);
        }
        if found.len() != 1 {
            return found.is_empty();
        }
        self.adopt(&found[0], whole, &of, &name, &args);
        true
    }

    // `impl<R: Rng + ?Sized> Rng for &mut R`: then a `&mut dyn Rng` has the trait's default methods for itself,
    // and they are not those of what is in it.
    pub fn borrow_has_its_own(&self, of: &Ty, name: &str) -> bool {
        matches!(of, Ty::Ref(_) | Ty::RefMut(_))
            && self.impls.get(name).is_some_and(|l| l.iter().any(|i| matches!(i.self_ty, Ty::Ref(_) | Ty::RefMut(_)) && self.matches(&i.self_ty, of, &mut HashMap::new())))
    }

    fn impls_for(&self, of: &Ty, name: &str, args: &Vec<Ty>) -> Vec<ImplInfo> {
        let mut found = Vec::new();
        for i in self.impls.get(name).unwrap_or(&Vec::new()) {
            let mut map = HashMap::new();
            if self.matches(&i.self_ty, of, &mut map) && self.args_fit(name, &i.args, args, of, &mut map) && self.bounds_hold(&i.bounds, &map) {
                found.push(i.clone());
            }
        }
        found
    }

    // `whole` has its `name<args>` from this impl: what that says about all of them, and what the impl's
    // own parameters are then.
    fn adopt(&mut self, found: &ImplInfo, whole: &Ty, of: &Ty, name: &str, args: &Vec<Ty>) -> HashMap<String, Ty> {
        // Each question about a parser made of parsers asks the same of its parts.
        let key = format!("{:?} {} {:?}", of, name, args);
        if let Some(map) = self.adopted.get(&key) {
            return map.clone();
        }
        let mut map = HashMap::new();
        for g in &found.bounds {
            let v = self.fresh();
            map.insert(g.name.clone(), v);
        }
        let pattern = subst(&found.self_ty, &map);
        self.unify(&pattern, whole); // with the tags on
        let have: Vec<Ty> = found.args.iter().map(|a| subst(a, &map)).collect();
        let have = self.trait_args(name, &have, &of);
        let want = self.trait_args(name, &args, &of);
        for (h, w) in have.iter().zip(&want) {
            if !is_con(h, "_") && !is_con(w, "_") {
                let h = self.holes(h);
                self.unify(&h, w);
            }
        }
        for (t, b) in bounds_in(&found.bounds) {
            if let Ty::Fn(_, _) = &b {
                // `impl<F: Fn(A) -> R, R> Tr for F` says what F takes.
                let (t, f) = (subst(&t, &map), subst(&b, &map));
                let (t, f) = (self.holes(&t), self.holes(&f));
                let f = self.some_fn(f);
                self.unify(&t, &f);
            }
            if let Some(item) = b_item(&b) {
                // `impl<I: Iterator<Item = A>, A> Tr<I> for (A, A)`
                let t = self.holes(&subst(&t, &map));
                let want = self.holes(&subst(&item, &map));
                match self.item_of(&t) {
                    Some(have) => self.unify(&want, &have),
                    None => self.pending.push(Pending::Item(t, want)),
                }
            }
            if let Ty::Con(n, a) = &b {
                if n == "Into" || n == "Borrow" || self.impls.contains_key(n) && self.traits.contains_key(n) {
                    let t = subst(&t, &map);
                    let t = self.holes(&t);
                    let bound = Ty::Con(n.clone(), a.iter().filter(|a| !is_binding(a)).map(|a| subst(a, &map)).collect());
                    // `B: Parser<I, Error = E>`
                    for x in a.iter().filter(|a| is_binding(a)) {
                        if let Ty::Con(name, want) = x {
                            let want = subst(&want[0], &map);
                            let want = self.holes(&want);
                            self.pending.push(Pending::Assoc(t.clone(), name[1..].to_string(), Some(Box::new(bound.clone())), want));
                        }
                    }
                    self.pending.push(Pending::Bound(t, bound));
                }
            }
        }
        self.adopted.insert(key, map.clone());
        map
    }

    // Sums whose type nobody pinned down add up to their own item type.
    fn settle(&mut self) {
        for p in std::mem::take(&mut self.pending) {
            match p {
                Pending::Total(a, b, _) | Pending::AsRef(a, b) => self.unify(&a, &strip(&b)),
                Pending::Into(from, to) if matches!(self.shallow(&to), Ty::Var(_)) => {
                    if let Some(t) = self.promised_into(&from) {
                        self.unify(&to, &t);
                    }
                    self.pending.push(Pending::Into(from, to));
                }
                other => self.pending.push(other),
            }
        }
        self.solve_pending();
        if !self.casts.is_empty() {
            for (from, to) in std::mem::take(&mut self.casts) {
                if let Ty::Var(_) = self.raw(&to) {
                    self.unify(&from, &to);
                }
            }
            self.solve_pending();
        }
        // Numbers that nobody asked anything of are an i32 or f64, and that can settle more.
        let numbers: Vec<Ty> = self.pending.iter().filter_map(|p| match p {
            Pending::Assoc(of, _, _, _) if matches!(self.shallow(of), Ty::Var(v) if self.kinds[v] != 'a') => Some(of.clone()),
            _ => None,
        }).collect();
        for of in &numbers {
            let t = self.full(of);
            self.unify(of, &t);
        }
        if !numbers.is_empty() {
            self.solve_pending();
        }
        // `missing_field("x")?`, generic in its error: whatever this function fails with.
        for (from, to) in std::mem::take(&mut self.tries) {
            let to = match self.shallow(&to) {
                Ty::Con(n, args) if n == "Result" => args[1].clone(),
                _ => continue,
            };
            // `nom::Err<_>` can only become a `nom::Err<Mine>` by being one, unless somebody wrote a From for that.
            let (f, t) = (self.resolved(&from), self.resolved(&to));
            let alike = has_var(&f) && con_name(&f) == con_name(&t) && self.is_user(&con_name(&f)) && !self.impls.get("From").unwrap_or(&Vec::new()).iter().any(|i| {
                let mut map = HashMap::new();
                self.matches(&i.self_ty, &t, &mut map) && self.args_fit("From", &i.args, &vec![f.clone()], &t, &mut map)
            });
            if alike || matches!(self.shallow(&from), Ty::Var(_)) {
                self.unify(&from, &to);
            } else if has_var(&self.resolved(&from)) {
                // An `Err<_>` in a function that fails with an `Err<E>`.
                self.settled_by(&from, &con1("Into", to));
            }
        }
        if !self.pending.is_empty() {
            self.solve_pending();
        }
        self.assume_iters();
    }

    // `(bits >> 52).into() as i64`: the bounds of the function name one type to convert to.
    fn promised_into(&self, from: &Ty) -> Option<Ty> {
        let from = self.resolved(from);
        let mut tags: Vec<String> = self.given.keys().cloned().collect();
        for t in tags.clone() {
            for b in self.promises(&t) {
                if let Some(def) = self.traits.get(&con_name(&b)) {
                    tags.extend(def.assoc.iter().map(|a| format!("{}::{}", t, a.name)));
                }
            }
        }
        tags.sort();
        tags.iter().find_map(|tag| {
            let mut parts = tag.trim_start_matches("&mut ").trim_start_matches('&').split("::");
            let mut t = self.env.get(parts.next()?)?.clone();
            for name in parts {
                t = self.project(&t, name, None)?;
            }
            if peel(&self.resolved(&t)) != peel(&from) {
                return None;
            }
            self.promises(tag).into_iter().find_map(|b| match b {
                Ty::Con(n, args) if n == "Into" && args.len() == 1 => Some(args[0].clone()),
                _ => None,
            })
        })
    }

    fn block(&mut self, b: &Block, want: Option<Ty>) -> Ty {
        let mark = self.locals.len();
        for s in &b.stmts {
            match s {
                Stmt::Let(pat, ty, init, els) => {
                    let t = match ty {
                        Some(t) => {
                            let low = self.lower(t);
                            self.holes(&low)
                        }
                        None => self.fresh(),
                    };
                    if let Some(e) = init {
                        if ty.is_some() { self.check(e, &t) } else {
                            let got = self.infer(e);
                            self.unify(&t, &got);
                        }
                    }
                    if let Some(b) = els {
                        self.block(b, None);
                    }
                    self.bind_pat(pat, &t, RefKind::Move);
                }
                Stmt::Expr(e) => {
                    self.infer(e);
                }
            }
            if !self.pending.is_empty() {
                self.solve_pending();
                self.assume_iters();
            }
        }
        let t = match &b.tail {
            Some(e) => match want {
                Some(w) => {
                    self.check(e, &w);
                    self.types[e.id].clone()
                }
                None => self.infer(e),
            },
            None => if self.diverges(b) { self.fresh() } else { unit() },
        };
        self.locals.truncate(mark);
        t
    }

    pub fn diverges(&self, b: &Block) -> bool {
        if let Some(t) = &b.tail {
            return self.expr_diverges(t);
        }
        match b.stmts.last() {
            Some(Stmt::Expr(e)) => self.expr_diverges(e),
            _ => false,
        }
    }

    pub fn expr_diverges(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Return(_) | ExprKind::Break(_, _) | ExprKind::Continue(_) => true,
            ExprKind::Macro(name, _) => ["panic", "unreachable", "todo", "unimplemented"].contains(&name.as_str()),
            ExprKind::Call(f, _) => match self.calls.get(&f.id) {
                Some(c) => self.sigs[c.sig].never,
                None => false,
            },
            ExprKind::Method(_, _, _, _) => self.res.get(&e.id).map(|r| self.sigs[r.callee.sig].never).unwrap_or(false),
            ExprKind::Block(b) => self.diverges(b),
            ExprKind::If(_, a, Some(b)) => self.diverges(a) && self.expr_diverges(b),
            ExprKind::Match(_, arms) => !arms.is_empty() && arms.iter().all(|a| self.expr_diverges(&a.body)),
            ExprKind::Loop(label, b) => {
                let mut breaks = false;
                walk_block(b, &mut |x| {
                    if let ExprKind::Break(l, _) = &x.kind {
                        breaks = breaks || l.is_empty() || l == label;
                    }
                });
                !breaks
            }
            _ => false,
        }
    }

    // ---- patterns ----

    fn bind_pat(&mut self, p: &Pat, ty: &Ty, mode: RefKind) {
        let mut t = self.shallow(ty);
        let mut mode = mode;
        match &p.kind {
            PatKind::Bind(name, is_mut, kind, sub) => {
                if let Some(s) = sub {
                    self.bind_pat(s, &t, mode);
                }
                t = self.raw(ty);
                // Below a reference, `mut x` is a copy, not a reference to it.
                let by = if *kind == RefKind::Move && !*is_mut { mode } else { *kind };
                t = self.tagged(ty);
                match by {
                    RefKind::Move => {}
                    RefKind::Ref => {
                        self.ref_binds.insert(p.id, by);
                        t = ref_to(t);
                    }
                    RefKind::Mut => {
                        self.ref_binds.insert(p.id, by);
                        t = mut_to(t);
                    }
                }
                self.types[p.id] = t.clone();
                self.locals.push(Local { name: name.clone(), at: p.id, ty: t });
                return;
            }
            PatKind::Ref(inner) => {
                let x = match &t {
                    Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                    Ty::Var(_) => {
                        let v = self.fresh();
                        self.unify(&t, &ref_to(v.clone()));
                        v
                    }
                    other => other.clone(),
                };
                self.types[p.id] = t;
                return self.bind_pat(inner, &x, RefKind::Move);
            }
            PatKind::Wild | PatKind::Rest => {
                // Part of something borrowed is borrowed, and not for `_` to drop.
                self.types[p.id] = match mode {
                    RefKind::Move => t,
                    RefKind::Ref => ref_to(t),
                    RefKind::Mut => mut_to(t),
                };
                return;
            }
            PatKind::Or(alts) => {
                self.types[p.id] = t.clone();
                let mark = self.locals.len();
                let mut first = mark;
                for (i, a) in alts.iter().enumerate() {
                    self.bind_pat(a, &t, mode);
                    if i == 0 {
                        first = self.locals.len();
                        continue;
                    }
                    // They all bind the same names, to the same types.
                    for other in self.locals.split_off(first) {
                        let same = self.locals[mark..].iter().find(|l| l.name == other.name).map(|l| l.ty.clone());
                        if let Some(t) = same {
                            self.unify(&t, &other.ty);
                        }
                    }
                }
                return;
            }
            _ if self.is_mut(&t) => {
                self.behind_mut.insert(p.id);
            }
            _ if self.low && matches!(self.shallow(&t), Ty::Ref(_)) => {
                self.behind_ref.insert(p.id);
            }
            _ => {}
        }
        loop {
            let next = match &t {
                Ty::Ref(inner) => {
                    mode = RefKind::Ref;
                    self.shallow(inner)
                }
                Ty::RefMut(inner) => {
                    if mode != RefKind::Ref {
                        mode = RefKind::Mut;
                    }
                    self.shallow(inner)
                }
                _ => break,
            };
            t = next;
        }
        if mode == RefKind::Move {
            self.lent.remove(&p.id);
        } else {
            self.lent.insert(p.id);
        }
        self.types[p.id] = t.clone();
        match &p.kind {
            PatKind::Tuple(items) => {
                if let Ty::Var(_) = &t {
                    let mut vars = Vec::new();
                    for _ in items {
                        vars.push(self.fresh());
                    }
                    let tup = if vars.is_empty() { unit() } else { tuple(vars) };
                    self.unify(&t, &tup);
                    t = tup;
                }
                if let Ty::Con(_, args) = &t {
                    self.bind_list(items, args, mode);
                }
            }
            PatKind::Slice(items) => {
                let rest = items.iter().any(|i| match &i.kind {
                    PatKind::Rest => true,
                    PatKind::Bind(_, _, _, Some(sub)) => matches!(sub.kind, PatKind::Rest),
                    _ => false,
                });
                if !rest && matches!(self.shallow(&t), Ty::Var(_)) {
                    self.solve_pending();
                    if let Ty::Var(_) = self.shallow(&t) {
                        // `let [a, b] = list.try_into()?`: rustc would know about any slice by now.
                        let array = Ty::Con("Array".to_string(), vec![self.fresh(), con(&format!("#{}", items.len()))]);
                        self.unify(&t, &array);
                    }
                }
                if let (Ty::Con(n, a), false) = (strip(&self.shallow(&t)), rest) {
                    // `[a, b]` says how long the array is.
                    if n == "Array" && matches!(self.shallow(&a[1]), Ty::Var(_)) {
                        self.unify(&a[1], &con(&format!("#{}", items.len())));
                    }
                }
                if let (Ty::Var(_), false) = (strip(&self.shallow(&t)), rest) {
                    // `let [r, g, b] = rng.random();`: nothing but an array has to have three.
                    let elem = self.fresh();
                    self.unify(&t, &array_ty(elem, items.len(), false));
                }
                let elem = self.fresh();
                self.unify(&t, &con1("Vec", elem.clone()));
                for i in items {
                    if let PatKind::Bind(name, _, by, Some(sub)) = &i.kind {
                        if let PatKind::Rest = &sub.kind {
                            let size = match strip(&self.shallow(&t)) {
                                Ty::Con(n, a) if n == "Array" => con_name(&self.shallow(&a[1])).trim_start_matches('#').parse::<usize>().ok(),
                                _ => None,
                            };
                            let part = match size {
                                Some(size) => Ty::Con("Array".to_string(), vec![elem.clone(), con(&format!("#{}", size + 1 - items.len()))]),
                                None => slice_of(elem.clone()),
                            };
                            let whole = match if *by == RefKind::Move { mode } else { *by } {
                                RefKind::Mut => mut_to(part),
                                RefKind::Ref => ref_to(part),
                                RefKind::Move => part,
                            };
                            self.types[i.id] = whole.clone();
                            self.locals.push(Local { name: name.clone(), at: i.id, ty: whole });
                            continue;
                        }
                    }
                    self.bind_pat(i, &elem, mode);
                }
            }
            PatKind::TupleStruct(segs, items) => match self.ctor(segs) {
                Some(c) => {
                    self.pat_args(p, &c.ty);
                    self.unify(&t, &c.ty);
                    let tys: Vec<Ty> = c.fields.iter().map(|f| f.ty.clone()).collect();
                    self.bind_list(items, &tys, mode);
                }
                None => die(p.line, &format!("unknown pattern `{}`", segs.join("::"))),
            },
            PatKind::Struct(segs, fields) => match self.braces_ctor(segs, Some(&t)) {
                Some(c) => {
                    self.pat_args(p, &c.ty);
                    self.unify(&t, &c.ty);
                    for f in fields {
                        match c.fields.iter().find(|d| d.name == f.name) {
                            Some(d) => self.bind_pat(&f.pat, &d.ty, mode),
                            None => die(p.line, &format!("no field `{}`", f.name)),
                        }
                    }
                }
                None => die(p.line, &format!("unknown pattern `{}`", segs.join("::"))),
            },
            PatKind::Path(path) => {
                if let Some(c) = self.ctor(&path.canon) {
                    self.pat_args(p, &c.ty);
                    self.unify(&t, &c.ty);
                }
            }
            PatKind::Lit(e) => {
                let u = self.infer(e);
                self.unify(&t, &u);
            }
            PatKind::Range(lo, hi, _) => {
                for e in [lo, hi] {
                    if let Some(e) = e {
                        let u = self.infer(e);
                        self.unify(&t, &u);
                    }
                }
            }
            _ => {}
        }
    }

    fn bind_list(&mut self, items: &Vec<Pat>, tys: &Vec<Ty>, mode: RefKind) {
        let mut i = 0;
        for (n, p) in items.iter().enumerate() {
            if let PatKind::Rest = &p.kind {
                i = tys.len() - (items.len() - n - 1);
                continue;
            }
            if i < tys.len() {
                self.bind_pat(p, &tys[i], mode);
            }
            i += 1;
        }
    }

    // ---- expressions ----

    // `trait Handler: Fn(Request) -> Reply`: how to call a `dyn Handler`.
    fn called_as(&self, t: &Ty) -> Option<Ty> {
        let Ty::Con(n, args) = t else { return None };
        let mut todo = vec![(n.strip_prefix("dyn ")?.to_string(), args.clone())];
        while let Some((name, args)) = todo.pop() {
            let def = self.traits.get(&name)?;
            let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
            if let Some(f) = def.supers.iter().map(|s| self.lower_in(s, &map)).map(|s| unmark(&s).unwrap_or(s)).find(|s| matches!(s, Ty::Fn(_, _))) {
                return Some(f);
            }
            for s in def.supers.iter().filter(|s| self.own_trait(&con_name(s))) {
                todo.push((con_name(s), crate::program::con_args(&self.lower_in(s, &map))));
            }
        }
        None
    }

    // A closure where a `dyn Parser<T>` is wanted, or an `impl Parser<T>`: with `impl<T, F: Fn(&str) -> Option<T>> Parser<T> for F`
    // it can only be one like that.
    fn function_for(&mut self, object: &Ty) -> Option<Ty> {
        let Ty::Con(n, args) = object else { return None };
        let tr = n.strip_prefix("dyn ")?;
        let for_all: Vec<ImplInfo> = self.impls.get(tr)?.iter().filter(|i| i.user && matches!(i.self_ty, Ty::Param(_))).cloned().collect();
        let [only] = for_all.as_slice() else { return None };
        let mut map = HashMap::new();
        for g in &only.bounds {
            let v = self.fresh();
            map.insert(g.name.clone(), v);
        }
        let of = only.self_ty.clone();
        let f = bounds_in(&only.bounds).into_iter().find(|(t, b)| *t == of && matches!(peel(b), Ty::Fn(_, _)))?.1;
        for (h, w) in only.args.iter().zip(args) {
            let h = subst(h, &map);
            let h = self.holes(&h);
            self.unify(&h, w);
        }
        let f = subst(&peel(&f), &map);
        Some(self.holes(&f))
    }

    pub fn check(&mut self, e: &Expr, want: &Ty) {
        self.expect.insert(e.id, want.clone());
        match &e.kind {
            ExprKind::Closure(params, body, _) => {
                let w = self.shallow(&strip(&self.shallow(want)));
                let w = if is_con(&w, "Rc") { self.deref_step(&w).unwrap() } else { w };
                let w = self.function_for(&w).or_else(|| self.called_as(&self.shallow(&w))).unwrap_or(w);
                let t = self.closure(params, body, &w);
                let t = self.closure_type(e.id, t);
                self.types[e.id] = t.clone();
                self.unify(want, &t);
            }
            ExprKind::Call(f, args) if args.len() == 1 && self.is_box_new(f) => {
                let inside = match self.raw(want) {
                    Ty::Con(n, x) if n == "Box" => x[0].clone(),
                    Ty::Var(_) => self.fresh(),
                    other => other,
                };
                if is_slice(&self.shallow(&inside)) && matches!(&f.kind, ExprKind::Path(p) if p.segs[p.segs.len() - 1] == "from") {
                    // Box<[u8]> from a Box<str>: its bytes.
                    let t = self.infer(&args[0]);
                    if ["str", "String"].contains(&con_name(&strip(&self.shallow(&t))).as_str()) {
                        self.types[e.id] = want.clone();
                        return;
                    }
                    if is_borrow(&self.shallow(&t)) {
                        let have = self.item_of(&strip(&self.shallow(&t))).unwrap_or(unit());
                        let item = self.item_of(&self.shallow(&inside)).unwrap_or(unit());
                        self.unify(&item, &have);
                        self.types[e.id] = want.clone();
                        return;
                    }
                }
                self.check(&args[0], &inside);
                let t = self.types[args[0].id].clone();
                let t = self.boxed_ty(f, t);
                if let Ty::Con(_, to) = &t {
                    self.expect.insert(args[0].id, to[0].clone());
                }
                self.types[e.id] = t.clone();
                self.unify(want, &t);
            }
            ExprKind::Block(b) => {
                let t = self.block(b, Some(want.clone()));
                self.types[e.id] = t.clone();
                self.unify(want, &t);
            }
            // Any iterator will do, but it has to be the same type in every branch.
            ExprKind::If(_, _, _) | ExprKind::Match(_, _) if is_con(&self.shallow(want), "Iter") => {
                let t = self.branches(e, None);
                self.types[e.id] = t.clone();
                self.unify(want, &t);
            }
            ExprKind::If(_, _, _) | ExprKind::Match(_, _) => {
                let t = self.branches(e, Some(want.clone()));
                self.types[e.id] = t;
            }
            ExprKind::Tuple(items) if !items.is_empty() => {
                if let Ty::Con(n, args) = self.shallow(want) {
                    if n == "tuple" && args.len() == items.len() {
                        for (i, w) in items.iter().zip(&args) {
                            self.check(i, w);
                        }
                        self.types[e.id] = tuple(items.iter().map(|i| self.types[i.id].clone()).collect());
                        return;
                    }
                }
                let t = self.infer(e);
                self.unify(want, &t);
            }
            ExprKind::Array(items, is_vec) => {
                let v = match self.shallow(&strip(&self.shallow(want))) {
                    Ty::Con(n, args) if (n == "Vec" || n == "Array") && !args.is_empty() => args[0].clone(),
                    _ => self.fresh(),
                };
                for i in items {
                    self.check(i, &v);
                }
                let t = array_ty(v, items.len(), *is_vec);
                self.types[e.id] = t.clone();
                self.unify(want, &t);
            }
            ExprKind::Ref(is_mut, inner) => {
                let w = match self.shallow(want) {
                    Ty::Ref(x) | Ty::RefMut(x) => self.shallow(&x),
                    Ty::Con(n, x) if n == "*ptr" => self.shallow(&x[0]),
                    Ty::Var(_) => {
                        // `first(&[1, 2])`: the parameter is the reference, not the array.
                        let to = self.fresh();
                        let r = if *is_mut { mut_to(to.clone()) } else { ref_to(to.clone()) };
                        self.unify(want, &r);
                        to
                    }
                    other => other,
                };
                match &inner.kind {
                    ExprKind::Array(_, _) | ExprKind::Closure(_, _, _) => {
                        self.check(inner, &w);
                        self.expect.remove(&inner.id);
                        let t = self.types[inner.id].clone();
                        let t = if *is_mut { mut_to(t) } else { ref_to(t) };
                        self.types[e.id] = t.clone();
                    }
                    // `&mut Writer { out: &mut v }` where a `&mut Writer<&mut dyn Backend>` is wanted.
                    ExprKind::Struct(_, _, _) if matches!(&w, Ty::Con(n, args) if self.is_user(n) && args.iter().any(|a| con_name(&strip(&self.shallow(a))).starts_with("dyn "))) => {
                        self.check(inner, &w);
                        let t = self.types[inner.id].clone();
                        self.types[e.id] = if *is_mut { mut_to(t) } else { ref_to(t) };
                    }
                    _ => {
                        let t = self.infer(e);
                        let t = self.led_to(want, &t).unwrap_or(t);
                        self.unify(want, &t);
                    }
                }
            }
            _ => {
                let direct = match &e.kind {
                    ExprKind::Call(_, _) | ExprKind::Struct(_, _, _) | ExprKind::Path(_) => true,
                    ExprKind::Method(_, name, _, args) => name == "into" || name == "try_into" || args.iter().any(|a| matches!(a.kind, ExprKind::Closure(_, _, _))),
                    _ => false,
                };
                // `Iter` stands for "anything iterable", so it says nothing about the value itself.
                let vague = is_con(self.bare(want), "Iter") || is_con(self.bare(want), "Future");
                if direct && !vague {
                    self.want = Some(want.clone());
                }
                let t = self.infer(e);
                self.want = None;
                if vague && matches!(self.shallow(&t), Ty::Var(_)) {
                    // `list.extend(more.into())`: a bound may know what comes out.
                    self.solve_pending();
                }
                let t = self.led_to(want, &t).unwrap_or(t);
                self.unify(want, &t);
            }
        }
    }

    // `&Arc<Mutex<X>>` where a `&Mutex<T>` is wanted: what it derefs to says what T is.
    fn led_to(&self, want: &Ty, have: &Ty) -> Option<Ty> {
        let (Ty::Ref(w) | Ty::RefMut(w), Ty::Ref(h) | Ty::RefMut(h)) = (self.bare(want), self.bare(have)) else { return None };
        if !matches!(self.bare(w), Ty::Con(name, args) if !args.is_empty() || self.is_user(name)) {
            return None;
        }
        let (w, mut h) = (self.shallow(w), self.shallow(h));
        let (Ty::Con(name, _), Ty::Con(_, _)) = (&w, &h) else { return None };
        if is_con(&h, name) {
            return None;
        }
        while let Some(next) = self.deref_step(&h) {
            h = self.shallow(&next);
            if is_con(&h, name) {
                return Some(ref_to(h));
            }
        }
        None
    }

    fn is_box_new(&self, f: &Expr) -> bool {
        match &f.kind {
            ExprKind::Path(p) => {
                let n = p.segs.len();
                n > 1 && p.segs[n - 2] == "Box" && ["new", "pin", "from"].contains(&p.segs[n - 1].as_str())
            }
            _ => false,
        }
    }

    // `Box::leak` and friends, in programs that do not look at memory.
    fn box_step(&self, p: &Path) -> Option<String> {
        let n = p.segs.len();
        if n < 2 {
            return None;
        }
        let known = !self.low && p.segs[n - 2] == "Box" && ["leak", "into_raw", "from_raw", "into_pin", "into_inner"].contains(&p.segs[n - 1].as_str());
        if known || (p.segs[n - 2] == "Pin" && p.segs[n - 1] == "new") { Some(format!("{}::{}", p.segs[n - 2], p.segs[n - 1])) } else { None }
    }

    fn closure(&mut self, params: &Vec<ParamDef>, body: &Expr, want: &Ty) -> Ty {
        let mark = self.locals.len();
        let mut tys = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let mut t = match &p.ty {
                Some(t) => {
                    let low = self.lower(t);
                    self.holes(&low)
                }
                None => self.fresh(),
            };
            if let Ty::Fn(ws, _) = want {
                if i < ws.len() {
                    if p.ty.is_none() {
                        t = ws[i].clone();
                    } else {
                        self.unify(&t, &ws[i]);
                    }
                }
            }
            self.bind_pat(&p.pat, &t, RefKind::Move);
            tys.push(t);
        }
        let ret = match want {
            Ty::Fn(_, r) => *r.clone(),
            _ => self.fresh(),
        };
        if let Some(t) = self.closure_rets.get(&body.id).cloned() {
            let low = self.lower(&t);
            let t = self.holes(&low);
            self.unify(&ret, &t);
        }
        self.rets.push(ret.clone());
        let loops = std::mem::take(&mut self.loops);
        if self.expr_diverges(body) { self.infer(body); } else { self.check(body, &ret) }
        self.loops = loops;
        self.rets.pop();
        self.locals.truncate(mark);
        Ty::Fn(tys, Box::new(ret))
    }

    fn branches(&mut self, e: &Expr, want: Option<Ty>) -> Ty {
        let out = match want {
            Some(w) => w,
            None => self.fresh(),
        };
        match &e.kind {
            ExprKind::If(c, then, els) => {
                let mark = self.locals.len();
                self.infer(c);
                let t = self.block(then, Some(out.clone()));
                self.locals.truncate(mark);
                match els {
                    Some(b) => {
                        if !self.diverges(then) {
                            self.unify(&out, &t);
                        }
                        if self.expr_diverges(b) { self.infer(b); } else { self.check(b, &out) }
                    }
                    None => return unit(),
                }
            }
            ExprKind::Match(subject, arms) => {
                let st = self.infer(subject);
                self.solve_pending();
                for a in arms {
                    let mark = self.locals.len();
                    self.bind_pat(&a.pat, &st, RefKind::Move);
                    if let Some(g) = &a.guard {
                        self.infer(g);
                    }
                    if self.expr_diverges(&a.body) { self.infer(&a.body); } else { self.check(&a.body, &out) }
                    self.locals.truncate(mark);
                }
            }
            _ => {}
        }
        out
    }

    pub fn infer(&mut self, e: &Expr) -> Ty {
        let t = self.infer_kind(e);
        self.types[e.id] = t.clone();
        t
    }

    // For a name as macros write it, what it can mean: itself, what whoever defined that macro calls so,
    // and so on, each with the id from which on the macro does not see variables any more.
    // `let x = 1; macro_rules! m { () => { x } } let x = 2; m!()` is 1.
    pub fn meanings<'a>(&self, name: &'a str) -> Vec<(&'a str, usize)> {
        let mut out = vec![(name, usize::MAX)];
        let mut name = name;
        let mut limit = usize::MAX;
        while let Some(at) = name.rfind('#') {
            if at == 1 && is_raw(name) {
                break;
            }
            if let Some(since) = name[at + 1..].parse().ok().and_then(|m: usize| self.macro_since.get(&m)) {
                limit = limit.min(*since);
            }
            name = &name[..at];
            out.push((name, limit));
        }
        out
    }

    fn local(&self, name: &str) -> Option<Ty> {
        self.local_at(name).map(|l| l.0)
    }

    // And the id of its pattern.
    fn local_at(&self, name: &str) -> Option<(Ty, usize)> {
        if let Some(l) = self.locals.iter().rev().find(|l| l.name == name) {
            return Some((l.ty.clone(), l.at));
        }
        if !name.contains('#') {
            return None;
        }
        for (name, limit) in self.meanings(name) {
            if let Some(l) = self.locals.iter().rev().find(|l| l.name == name && l.at < limit) {
                if self.locals.iter().rev().find(|l| l.name == name).is_some_and(|newest| newest.at != l.at) {
                    self.held.borrow_mut().insert(name.to_string());
                }
                return Some((l.ty.clone(), l.at));
            }
        }
        None
    }

    fn future_output(&mut self, t: &Ty, line: usize) -> Ty {
        self.solve_pending();
        let t = self.shallow(&strip(&self.shallow(t)));
        match self.project(&t, "Output", None) {
            Some(t) => t,
            None => die(line, "`.await` needs a future"),
        }
    }

    fn infer_kind(&mut self, e: &Expr) -> Ty {
        let want = if self.want.is_some() { self.want.take() } else { None };
        match &e.kind {
            ExprKind::Int(_, suffix) => if suffix.is_empty() { self.fresh_kind('i') } else { con(suffix) },
            ExprKind::Float(s) => if s.ends_with("f32") { con("f32") } else { self.fresh_kind('f') },
            ExprKind::Str(_) => ref_to(con("str")),
            ExprKind::Char(_) => con("char"),
            ExprKind::Bool(_) => con("bool"),
            ExprKind::Path(_) if self.is_box_new(e) => {
                // `.map(Box::new)`
                let t = self.fresh();
                let boxed = self.boxed_ty(e, t.clone());
                let f = Ty::Fn(vec![t], Box::new(boxed));
                if self.low { con1("fnitem", f) } else { f }
            }
            ExprKind::Path(p) => {
                self.want = want;
                let t = self.path(e, p);
                self.want = None;
                t
            }
            ExprKind::Unary(op, inner) => self.unary(e, op, inner),
            ExprKind::Ref(is_mut, inner) => {
                let t = self.infer(inner);
                if *is_mut { mut_to(t) } else { ref_to(t) }
            }
            ExprKind::Binary(op, a, b) => self.binary(e, op, a, b),
            ExprKind::Assign(op, a, b) => self.assign(e, op, a, b),
            ExprKind::Call(f, args) => {
                self.want = want;
                let t = self.call(e, f, args);
                if self.is_once(&self.types[f.id].clone()) {
                    self.once.insert(e.id);
                }
                self.want = None;
                t
            }
            ExprKind::Method(recv, name, gens, args) => {
                self.want = want;
                let t = self.method(e, recv, name, gens, args);
                self.want = None;
                t
            }
            ExprKind::Field(base, name) => {
                let t = self.infer(base);
                self.field(e, &t, name)
            }
            ExprKind::Index(base, idx) => self.index(e, base, idx),
            ExprKind::Range(a, b, incl) => {
                let v = self.fresh();
                for x in [a, b] {
                    if let Some(x) = x {
                        let t = self.infer(x);
                        self.unify(&v, &strip(&self.shallow(&t)));
                    }
                }
                let name = range_type(a.is_some(), b.is_some(), *incl);
                if name == "RangeFull" { con(name) } else { con1(name, v) }
            }
            ExprKind::Cast(inner, t) => {
                let low = self.lower(t);
                let t = self.holes(&low);
                match &t {
                    Ty::Fn(_, _) | Ty::RefMut(_) | Ty::Ref(_) => self.check(inner, &t),
                    Ty::Con(n, _) if n.starts_with("dyn ") || n == "Rc" || n == "fnptr" || is_own(&t) => self.check(inner, &t),
                    Ty::Con(n, to) if n == "*ptr" => {
                        let from = self.infer(inner);
                        let mut same = false;
                        let from = match self.raw(&from) {
                            Ty::Ref(x) | Ty::RefMut(x) => {
                                same = true; // nothing but itself, without a second `as`
                                self.raw(&x)
                            }
                            Ty::Con(n, x) if n == "*ptr" => self.raw(&x[0]),
                            other => {
                                self.unify(&other, &con("usize"));
                                return t;
                            }
                        };
                        match (&from, self.raw(&to[0])) {
                            // `a = &*(p as *const _ as *const _)`: other uses say what `_` is, or it is the same as before.
                            (_, Ty::Var(_)) if !same => self.casts.push((from, to[0].clone())),
                            (_, Ty::Var(_)) | (Ty::Var(_), _) => self.unify(&from, &to[0]),
                            _ => {}
                        }
                    }
                    _ => {
                        let from = self.infer(inner);
                        // `3_000_000_000 as i64` is an i64 from the start.
                        let mut x = &**inner;
                        while let ExprKind::Unary(op, y) = &x.kind {
                            if op == "*" {
                                break;
                            }
                            x = y;
                        }
                        if let (ExprKind::Int(_, _), Ty::Var(_), true) = (&x.kind, self.raw(&from), is_int(&con_name(&t))) {
                            self.unify(&from, &t);
                        }
                        if let (Ty::Var(_), Ty::Fn(_, _)) = (&t, self.shallow(&from)) {
                            self.unify(&t, &from); // `.map(project as _)`
                        }
                    }
                }
                t
            }
            ExprKind::Try(inner) => {
                let t = self.infer(inner);
                self.solve_pending();
                let ret = self.rets.last().cloned().unwrap_or(unit());
                if !self.known(&t) {
                    // `|x| Ok(x? + 1)`: whoever calls it says what it is.
                    let out = self.fresh();
                    self.pending.push(Pending::Try(t, out.clone(), ret, e.line));
                    return out;
                }
                self.tried(&t, &ret, e.line)
            }
            ExprKind::If(_, _, _) | ExprKind::Match(_, _) => self.branches(e, None),
            ExprKind::Let(p, inner) => {
                let t = self.infer(inner);
                self.solve_pending();
                self.bind_pat(p, &t, RefKind::Move);
                con("bool")
            }
            ExprKind::Block(b) => self.block(b, None),
            ExprKind::Labeled(label, b) => {
                let v = self.fresh();
                self.loops.push((label.clone(), v.clone()));
                let t = self.block(b, None);
                self.loops.pop();
                if !self.diverges(b) {
                    self.unify(&v, &t);
                }
                v
            }
            ExprKind::Async(b, _) => {
                let v = self.fresh();
                self.rets.push(v.clone());
                let loops = std::mem::take(&mut self.loops);
                let t = self.block(b, Some(v.clone()));
                self.loops = loops;
                self.rets.pop();
                self.unify(&v, &t);
                con1("Future", v)
            }
            ExprKind::Await(inner) => {
                let t = self.infer(inner);
                self.future_output(&t, e.line)
            }
            ExprKind::While(label, c, b) => {
                let mark = self.locals.len();
                self.infer(c);
                self.loops.push((label.clone(), unit()));
                self.block(b, None);
                self.loops.pop();
                self.locals.truncate(mark);
                unit()
            }
            ExprKind::Loop(label, b) => {
                let v = self.fresh();
                self.loops.push((label.clone(), v.clone()));
                self.block(b, None);
                self.loops.pop();
                v
            }
            ExprKind::For(label, p, it, b) => {
                let t = self.infer(it);
                self.solve_pending();
                let item = match self.item_of(&t) {
                    Some(i) => i,
                    // `for x in &made`, and only further down is said what collect() has made.
                    None if !self.known(&strip(&t)) => {
                        let item = self.fresh();
                        self.looped.push((t.clone(), e.line));
                        self.pending.push(Pending::Item(t, item.clone()));
                        item
                    }
                    None => die(e.line, &format!("cannot iterate over `{}`", show(&self.full(&t)))),
                };
                // `&mut <[(usize, char); 9] as Array>::Item`
                let item = if has_proj(&item) { self.holes(&item) } else { item };
                let mark = self.locals.len();
                self.bind_pat(p, &item, RefKind::Move);
                self.loops.push((label.clone(), unit()));
                self.block(b, None);
                self.loops.pop();
                self.locals.truncate(mark);
                unit()
            }
            ExprKind::Break(label, v) => {
                if let Some(v) = v {
                    let found = self.loops.iter().rev().find(|l| label.is_empty() || l.0 == *label).cloned();
                    if let Some(l) = found {
                        self.check(v, &l.1);
                    }
                }
                self.fresh()
            }
            ExprKind::Continue(_) => self.fresh(),
            ExprKind::Return(v) => {
                if let Some(v) = v {
                    let want = self.rets[self.rets.len() - 1].clone();
                    self.check(v, &want);
                }
                self.fresh()
            }
            ExprKind::Closure(params, body, _) => {
                let w = unit();
                let t = self.closure(params, body, &w);
                self.closure_type(e.id, t)
            }
            ExprKind::Tuple(items) => {
                if items.is_empty() {
                    return unit();
                }
                let mut tys = Vec::new();
                for i in items {
                    tys.push(self.infer(i));
                }
                tuple(tys)
            }
            ExprKind::Array(items, is_vec) => {
                let v = self.fresh();
                for i in items {
                    self.check(i, &v);
                }
                array_ty(v, items.len(), *is_vec)
            }
            ExprKind::Repeat(x, n, is_vec) => {
                let t = self.infer(x);
                self.check(n, &con("usize"));
                if *is_vec {
                    return con1("Vec", t);
                }
                let len = con(&format!("#{}", self.eval(n)));
                Ty::Con("Array".to_string(), vec![t, len])
            }
            ExprKind::Struct(p, fields, base) => match self.braces_ctor(&p.canon, p.owner.as_ref()) {
                Some(c) => {
                    if let Some(w) = &want {
                        self.unify(w, &c.ty);
                    }
                    let gens = if c.variant.is_empty() || !p.gens.is_empty() { &p.gens } else { &p.owner_gens };
                    if !gens.is_empty() {
                        // `Pair::<u8> { a, b }`
                        if let Ty::Con(n, _) = &c.ty {
                            let low = self.lower(&Ty::Con(n.clone(), gens.clone()));
                            let t = self.holes(&low);
                            self.unify(&c.ty, &t);
                        }
                    }
                    for f in fields {
                        match c.fields.iter().find(|d| d.name == f.name) {
                            Some(d) => self.check(&f.value, &d.ty),
                            None => die(e.line, &format!("no field `{}`", f.name)),
                        }
                    }
                    if let Some(b) = base {
                        self.check(b, &c.ty);
                    }
                    c.ty
                }
                None => die(e.line, &format!("unknown struct `{}`", p.segs.join("::"))),
            },
            ExprKind::Format(pieces) => {
                for p in pieces {
                    for a in &p.spec_args {
                        self.check(a, &con("usize"));
                    }
                    if let Some(a) = &p.arg {
                        self.infer(a);
                    }
                }
                con("String")
            }
            ExprKind::Macro(name, _) if ["?asm", "?naked_asm", "asm"].contains(&name.as_str()) => die(e.line, "there is no assembler in Ruby"),
            ExprKind::Macro(name, _) if name.starts_with('?') => die(e.line, &format!("macro `{}!` is not supported", &name[1..])),
            ExprKind::Macro(name, args) => {
                let mut tys = Vec::new();
                for a in args {
                    if tys.len() == 1 && self.is_pointer(&tys[0]) && (name.ends_with("assert_eq") || name.ends_with("assert_ne")) {
                        let want: Ty = tys[0].clone();
                        self.check(a, &want);
                        tys.push(want);
                        continue;
                    }
                    tys.push(self.infer(a));
                }
                match name.as_str() {
                    "format" => con("String"),
                    "format_args" => con("Arguments"),
                    "matches" => con("bool"),
                    "dbg" => tys.remove(1),
                    "write" | "writeln" => {
                        // On a type with its own fmt::Write, it is a call to that. So it is on an io::Write.
                        let mut at = Some(tys[0].clone());
                        while let Some(t) = at {
                            let name = con_name(&self.shallow(&t));
                            let own = self.is_user(&name) || name.starts_with("dyn ");
                            let text = own && !is_borrow(&self.shallow(&t)) && self.traits.contains_key("std::fmt::Write") && self.implements(&t, "std::fmt::Write");
                            if text || (self.traits.contains_key("std::Write") && self.known(&t) && self.implements(&t, "std::Write")) {
                                let mut res = self.find_method(&tys[0], "write_fmt", e.line);
                                let i = self.inst(res.callee.sig, Some(res.recv.clone()), &Vec::new());
                                res.callee = i.callee;
                                self.res.insert(e.id, res);
                                return i.ret;
                            }
                            at = self.deref_step(&t);
                        }
                        let io = ["Stdout", "Stderr", "Vec", "File"].contains(&con_name(&self.full(&tys[0])).as_str());
                        Ty::Con("Result".to_string(), vec![unit(), con(if io { "io::Error" } else { "FmtError" })])
                    }
                    "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                        if let Some(c) = self.foreign_cmp(&tys[0], &tys[1], "eq") {
                            self.calls.insert(e.id, c);
                        } else {
                            self.unify(&tys[0], &tys[1]);
                        }
                        unit()
                    }
                    "panic" | "unreachable" | "todo" | "unimplemented" => self.fresh(),
                    _ => unit(),
                }
            }
        }
    }

    // Only a comparison with another type goes through its own method; `Self == Self` is `==`.
    fn foreign_cmp(&mut self, a: &Ty, b: &Ty, name: &str) -> Option<Callee> {
        if has_var(&self.resolved(b)) {
            self.solve_pending(); // `a == Vec::from(&bytes[..])`
        }
        // `impl PartialEq<B> for &A` is found as it stands; std's own impl takes a `&` off both sides.
        let (mut x, mut y) = (self.shallow(a), self.shallow(b));
        let lent = is_borrow(&y);
        loop {
            // A type with itself is what `==` is for.
            let other_type = is_borrow(&x) || self.is_user(&con_name(&x)) && (con_name(&x) != con_name(&y) || is_borrow(&y));
            if other_type && self.known(&x) && self.known(&y) {
                let ids = self.operator(&x, name);
                let exact = ids.into_iter().find(|i| is_borrow(&self.sigs[*i].self_ty) == is_borrow(&x) && self.matches(&self.sigs[*i].params[0], &ref_to(y.clone()), &mut HashMap::new()));
                if let Some(id) = exact {
                    let i = self.inst(id, Some(x), &Vec::new());
                    self.unify(&i.params[0], &ref_to(y));
                    return Some(i.callee);
                }
            }
            let (Ty::Ref(inner), Ty::Ref(other)) = (x.clone(), y.clone()) else { break };
            x = self.shallow(&inner);
            y = self.shallow(&other);
        }
        let a = self.shallow(&strip(&self.shallow(a)));
        let b = self.shallow(&strip(&self.shallow(b)));
        let (fa, fb) = (self.resolved(&a), self.resolved(&b));
        let alike = con_name(&a) == con_name(&b) && (fa == fb || has_var(&fa) || has_var(&fb) || !self.is_user(&con_name(&a)));
        if alike || !self.known(&a) || !self.known(&b) {
            return None;
        }
        let ids = self.operator(&a, name);
        // `impl<T> PartialEq<&T> for A` is about references.
        let about_refs = |i: &usize| matches!(&self.sigs[*i].params[0], Ty::Ref(x) if matches!(&**x, Ty::Ref(t) if matches!(&**t, Ty::Param(_))));
        let id = ids.into_iter().find(|i| (lent || !about_refs(i)) && self.matches(&strip(&self.sigs[*i].params[0]), &b, &mut HashMap::new()))?;
        let i = self.inst(id, Some(a), &Vec::new());
        self.unify(&strip(&i.params[0]), &b);
        Some(i.callee)
    }

    // What is behind any references, a Box or an Arc being something by itself.
    fn unborrowed(&self, t: &Ty) -> Ty {
        match self.own(t) {
            Ty::Ref(x) | Ty::RefMut(x) => self.unborrowed(&x),
            other => other,
        }
    }

    // The same, with its tag.
    fn unborrowed_tagged(&self, t: &Ty) -> Ty {
        match self.tagged(t) {
            Ty::Tag(_, x) if is_borrow(&x) => self.unborrowed_tagged(&x),
            Ty::Ref(x) | Ty::RefMut(x) => self.unborrowed_tagged(&x),
            t if is_own(&t) => t,
            other => match strip(&other) {
                Ty::Var(v) if self.bind[v].is_some() => self.unborrowed_tagged(&Ty::Var(v)), // `Pin<_>`, and `_` is a `&mut T`
                inner => inner,
            },
        }
    }

    pub fn is_pointer(&self, t: &Ty) -> bool {
        let t = self.root(t);
        is_mark(&t, "*ptr") || is_mark(&t, "NonNull")
    }

    fn unary(&mut self, e: &Expr, op: &str, inner: &Expr) -> Ty {
        let t = self.infer(inner);
        let t = self.shallow(&t);
        if op == "*" {
            if !self.known(&t) {
                self.solve_pending();
            }
            if let Ty::Con(n, args) = self.raw(&self.types[inner.id]) {
                if n == "Box" {
                    return args[0].clone();
                }
            }
            if let Some(x) = contents(&t) {
                return x;
            }
            return match self.deref_step(&t) {
                Some(x) => x,
                None => self.shallow(&t), // a Box
            };
        }
        let name = if op == "-" { "neg" } else { "not" };
        let own = self.own(&self.types[inner.id]);
        for s in [own, t.clone(), strip(&t)] {
            let ids = self.operator(&s, name);
            if !ids.is_empty() {
                let i = self.inst(ids[0], Some(s), &Vec::new());
                self.calls.insert(e.id, i.callee);
                return i.ret;
            }
        }
        strip(&t)
    }

    fn assign(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> Ty {
        if op == "=" {
            if let ExprKind::Path(p) = &a.kind {
                if p.segs[0] == "_" {
                    self.types[a.id] = self.infer(b);
                    return unit();
                }
            }
            if let ExprKind::Tuple(items) | ExprKind::Array(items, _) = &a.kind {
                let got = self.infer(b);
                if let Ty::Con(n, args) = self.shallow(&got) {
                    let args = if n == "tuple" { args } else { vec![args[0].clone(); items.len()] };
                    for (i, t) in items.iter().zip(&args) {
                        let blank = match &i.kind {
                            ExprKind::Path(p) => p.segs[0] == "_",
                            _ => false,
                        };
                        if !blank {
                            let x = self.infer(i);
                            self.unify(&x, t);
                        } else {
                            self.types[i.id] = t.clone();
                        }
                    }
                }
                return unit();
            }
            let t = self.infer(a);
            self.check(b, &t);
            return unit();
        }
        let t = self.infer(a);
        let u = self.infer(b);
        let mut s = self.unborrowed(&t);
        if self.operator(&s, op_method(op)).is_empty() {
            s = strip(&s);
        }
        let mut ids = self.operator(&s, op_method(op));
        if !is_user_side(self, &s) {
            // `u32 /= Wrapper` may exist; `u32 /= 10` is still the usual thing.
            ids.retain(|i| self.matches(&strip(&self.sigs[*i].params[0]), &strip(&self.shallow(&u)), &mut HashMap::new()));
        }
        if !ids.is_empty() {
            let id = self.pick(&s, &ids, &vec![u.clone()], e.line);
            let i = self.inst(id, Some(s), &Vec::new());
            self.unify(&i.params[0], &u);
            self.lent_operand(b, &u, &i.params[0]);
            self.calls.insert(e.id, i.callee);
            return unit();
        }
        if op != "<<=" && op != ">>=" && con_name(&s) != "Cow" {
            self.unify(&t, &u);
        }
        unit()
    }

    // `bytes.as_ref()[..n]`: of what an array, a Vec or a String can be seen as, this is the one that can be cut.
    fn settle_as_ref(&mut self, t: &Ty) {
        let wanted = strip(&self.shallow(t));
        let from = self.pending.iter().find_map(|p| match p {
            Pending::AsRef(to, from) if self.shallow(to) == self.shallow(&wanted) => Some(strip(&self.shallow(from))),
            _ => None,
        });
        match from {
            Some(Ty::Con(n, args)) if n == "Vec" || n == "Array" => self.unify(&wanted, &slice_of(args[0].clone())),
            Some(Ty::Con(n, _)) if n == "String" || n == "str" => self.unify(&wanted, &con("str")),
            _ => {}
        }
    }

    // `list *= &other` with `impl MulAssign<&[u64]>`: what is lent may only deref to what is asked for.
    fn lent_operand(&mut self, b: &Expr, have: &Ty, want: &Ty) {
        let (h, w) = (self.shallow(have), self.shallow(want));
        if is_borrow(&h) && is_borrow(&w) && self.is_user(&con_name(&h)) && !is_con(&strip(&w), &con_name(&h)) {
            self.expect.insert(b.id, w);
        }
    }

    fn index(&mut self, e: &Expr, base: &Expr, idx: &Expr) -> Ty {
        let bt = self.infer(base);
        let it = self.infer(idx);
        if !self.known(&bt) {
            self.solve_pending();
        }
        if !self.known(&strip(&self.shallow(&bt))) {
            self.settle_as_ref(&bt);
        }
        let mut chain = vec![self.shallow(&bt)];
        // `impl Index<..> for Box<Mine>` comes before what the box holds.
        let mut whole = self.own(&bt);
        while let Ty::Ref(x) | Ty::RefMut(x) = &whole {
            whole = self.own(x);
        }
        let ids: Vec<usize> = if is_own(&whole) { self.lookup_own(&whole, "index") } else { Vec::new() };
        let ids: Vec<usize> = ids.into_iter().filter(|i| self.sigs[*i].user && self.sigs[*i].trait_name == "Index").collect();
        if !ids.is_empty() {
            let id = self.pick(&whole, &ids, &vec![it.clone()], e.line);
            let i = self.inst(id, Some(whole.clone()), &Vec::new());
            self.unify(&i.params[0], &it);
            self.calls.insert(e.id, i.callee);
            while let Ty::Ref(x) | Ty::RefMut(x) = self.own(&chain[chain.len() - 1]) {
                chain.push(self.shallow(&x));
            }
            self.chains.insert(e.id, chain);
            return match self.shallow(&i.ret) {
                Ty::Ref(x) => *x,
                other => other,
            };
        }
        loop {
            let t = self.shallow(&chain[chain.len() - 1]);
            let is_range = cuts(&strip(&self.shallow(&it)));
            // `impl Index<Span> for [u8]`
            let of_ours = !is_range && self.is_user(&con_name(&self.shallow(&it)));
            let found = match &t {
                Ty::Con(n, args) => match n.as_str() {
                    "Vec" | "Array" | "VecDeque" | "LinkedList" if !of_ours => {
                        if is_range { 
                            self.unify(&it, &con1("Range", con("usize")));
                            Some(slice_of(args[0].clone()))
                        } else {
                            self.unify(&it, &con("usize"));
                            Some(args[0].clone())
                        }
                    }
                    "String" | "str" if !of_ours => {
                        self.unify(&it, &con1("Range", con("usize")));
                        Some(con("str"))
                    }
                    "HashMap" | "BTreeMap" => {
                        self.unify(&it, &args[0]);
                        Some(args[1].clone())
                    }
                    _ => {
                        let ids: Vec<usize> = self.lookup(&t, "index").into_iter().filter(|i| self.sigs[*i].trait_name == "Index" || !self.sigs[*i].user).collect();
                        if ids.is_empty() { None } else {
                            let id = self.pick(&t, &ids, &vec![it.clone()], e.line);
                            let i = self.inst(id, Some(t.clone()), &Vec::new());
                            self.unify(&i.params[0], &it);
                            self.calls.insert(e.id, i.callee);
                            Some(match self.shallow(&i.ret) {
                                Ty::Ref(x) => *x,
                                other => other,
                            })
                        }
                    }
                },
                _ => None,
            };
            if let Some(out) = found {
                self.chains.insert(e.id, chain);
                return out;
            }
            let next = match &t {
                Ty::Con(n, args) if n == "Array" => Some(slice_of(args[0].clone())),
                _ => self.deref_step(&t),
            };
            match next {
                Some(next) => chain.push(next),
                None => die(e.line, &format!("cannot index into `{}`", show(&self.full(&t)))),
            }
        }
    }

    fn field(&mut self, e: &Expr, t: &Ty, name: &str) -> Ty {
        if !self.known(t) {
            self.solve_pending();
        }
        if name == "_0" {
            // `AssertUnwindSafe(x).0`: in Ruby that is x all along.
            let mut own = self.raw(t);
            while let Ty::Ref(x) | Ty::RefMut(x) = &own {
                own = self.raw(x);
            }
            if let (Ty::Con(_, args), true) = (&own, is_mark(&own, "AssertUnwindSafe")) {
                self.through.insert(e.id);
                return args[0].clone();
            }
        }
        let mut chain = vec![self.shallow(t)];
        loop {
            let cur = self.shallow(&chain[chain.len() - 1]);
            if let Ty::Con(n, args) = &cur {
                if n == "tuple" {
                    let i: usize = name[1..].parse().unwrap();
                    self.chains.insert(e.id, chain);
                    return args[i].clone();
                }
                let field = self.structs.get(n).and_then(|s| s.fields.iter().find(|f| f.name == name && n != "ManuallyDrop" && (!self.is_user(n) || self.sees(f.seen_in))).map(|f| (s.generics.clone(), f.ty.clone())));
                if let Some((generics, ty)) = field {
                    self.chains.insert(e.id, chain);
                    return self.field_ty(&generics, args, &ty);
                }
            }
            if let Ty::Var(_) = &cur {
                die(e.line, &format!("cannot infer the type of `.{}`'s owner; add an annotation", name));
            }
            match self.deref_step(&cur) {
                Some(next) => chain.push(next),
                // What macros write sees more than this knows.
                None if self.strict.replace(false) => {
                    let t = self.field(e, t, name);
                    self.strict.set(true);
                    return t;
                }
                None => die(e.line, &format!("no field `{}` on `{}`", name, show(&self.full(t)))),
            }
        }
    }

    fn binary(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> Ty {
        let ta = self.infer(a);
        // `p == &x`: whatever a pointer is compared with becomes one.
        if self.is_pointer(&ta) && op != "&&" && op != "||" {
            self.check(b, &ta);
            return con("bool");
        }
        let tb = self.infer(b);
        if op == "&&" || op == "||" {
            return con("bool");
        }
        if !self.known(&ta) || !self.known(&tb) {
            self.solve_pending();
        }
        let ra = self.shallow(&ta);
        let rb = self.shallow(&tb);
        // `x != key` with a key that is a `&i32`, and nothing known of x: then x is one, too.
        for (x, y) in [(&ra, &rb), (&rb, &ra)] {
            let number = |t: &Ty| matches!(self.shallow(&strip(t)), Ty::Var(v) if self.kinds[v] != 'a') || scalar(&self.shallow(&strip(t)));
            if matches!(x, Ty::Var(v) if self.kinds[*v] == 'a') && matches!(y, Ty::Ref(_)) && number(y) {
                self.unify(x, y);
            }
        }
        let (ra, rb) = (self.shallow(&ra), self.shallow(&rb));
        let sa = self.shallow(&strip(&ra));
        let sb = self.shallow(&strip(&rb));
        if ["==", "!=", "<", ">", "<=", ">="].contains(&op) {
            let cmp = if op == "==" || op == "!=" { "eq" } else { "partial_cmp" };
            let own = match op {
                "!=" => "ne",
                "<" => "lt",
                "<=" => "le",
                ">" => "gt",
                ">=" => "ge",
                _ => cmp,
            };
            let own = if own == cmp { None } else { self.foreign_cmp(&ta, &tb, own) };
            if let Some(c) = own.or_else(|| self.foreign_cmp(&ta, &tb, cmp)) {
                self.calls.insert(e.id, c);
                return con("bool");
            }
            if con_name(&sa) == con_name(&sb) || !self.known(&sa) || !self.known(&sb) || con_name(&sa) == "_" || con_name(&sb) == "_" {
                self.unify(&sa, &sb);
            } else {
                self.unify(&ra, &rb);
            }
            return con("bool");
        }
        // `3 * duration`: which integer (or float) the literal is depends on who can multiply one.
        if let (Ty::Var(v), Ty::Con(n, _)) = (&sa, &sb) {
            let owners: &[&str] = match self.kinds[*v] {
                'i' if self.is_user(n) => &["i32", "i64", "u32", "u64", "usize", "u8", "u16", "i8", "i16", "i128", "u128", "isize"],
                'f' if self.is_user(n) => &["f64", "f32"],
                _ => &[],
            };
            for owner in owners {
                let ids = self.under(owner, op_method(op));
                if let Some(id) = ids.into_iter().find(|i| self.matches(&strip(&self.sigs[*i].params[0]), &sb, &mut HashMap::new())) {
                    self.unify(&sa, &con(owner));
                    let i = self.inst(id, Some(con(owner)), &Vec::new());
                    self.unify(&i.params[0], &rb);
                    self.calls.insert(e.id, i.callee);
                    return i.ret;
                }
            }
        }
        // `&a + b` is what `impl Add<B> for &A` says and nothing else: operators take no reference off.
        let (left, right) = (self.own(&ta), self.own(&tb));
        if self.known(&left) && self.known(&right) {
            let exact = self.operator(&left, op_method(op)).into_iter().find(|i| {
                let s = &self.sigs[*i];
                let mut map = HashMap::new();
                let same = is_borrow(&s.self_ty) == is_borrow(&left) || matches!(s.self_ty, Ty::Param(_));
                same && self.matches(&s.self_ty, &left, &mut map) && self.matches(&s.params[0], &right, &mut map) && self.bounds_hold(&s.bounds, &map)
            });
            if let Some(id) = exact {
                let i = self.inst(id, Some(left), &Vec::new());
                self.unify(&i.params[0], &right);
                self.calls.insert(e.id, i.callee);
                return i.ret;
            }
        }
        let bare = self.unborrowed(&ta);
        for s in [&bare, &ra, &sa] {
            let ids = self.operator(s, op_method(op));
            if ids.is_empty() {
                continue;
            }
            // `u64 | Mask` may be the program's, and then `u64 | u64` still is not: no complaint if none fits.
            let line = if is_user_side(self, &sa) { e.line } else { 0 };
            let id = self.pick(s, &ids, &vec![rb.clone()], line);
            if !is_user_side(self, &sa) && !self.matches(&strip(&self.sigs[id].params[0]), &sb, &mut HashMap::new()) {
                continue;
            }
            let i = self.inst(id, Some(s.clone()), &Vec::new());
            self.unify(&i.params[0], &rb);
            self.lent_operand(b, &tb, &i.params[0]);
            self.calls.insert(e.id, i.callee);
            return i.ret;
        }
        let na = con_name(&sa);
        if na == "str" || na == "String" {
            if let Ty::Con(n, args) = &sb {
                if n == "Cow" {
                    self.unify(&args[0], &con("str"));
                }
            }
            return con("String");
        }
        if na == "HashSet" || na == "BTreeSet" || na == "Cow" {
            return sa;
        }
        if op != "<<" && op != ">>" {
            self.unify(&sa, &sb);
        }
        sa
    }

    // ---- paths and calls ----

    fn path(&mut self, e: &Expr, p: &Path) -> Ty {
        let want = self.want.take();
        let last = p.canon[p.canon.len() - 1].clone();
        if p.segs.len() == 1 {
            if let Some((t, at)) = self.local_at(&p.segs[0]) {
                self.meant.insert(e.id, at);
                return t;
            }
            if let Some(Ty::Con(n, _)) = self.env.get(&last) {
                if n.starts_with('#') {
                    return self.const_tys.get(&last).cloned().unwrap_or(con("usize"));
                }
            }
        }
        if p.owner.is_none() {
            if let Some(c) = self.value_ctor(&p.canon) {
                if p.canon.len() > 1 && !p.owner_gens.is_empty() {
                    let low = self.lower(&Ty::Con(p.canon[p.canon.len() - 2].clone(), p.owner_gens.clone()));
                    let t = self.holes(&low);
                    self.unify(&c.ty, &t);
                }
                self.apply_gens(&c.ty, &p.gens);
                if let (Shape::Unit, Some(w)) = (c.shape, &want) {
                    self.unify(w, &c.ty);
                }
                return match c.shape {
                    Shape::Tuple => Ty::Fn(c.fields.iter().map(|f| f.ty.clone()).collect(), Box::new(c.ty)),
                    _ => c.ty,
                };
            }
        }
        if p.canon.len() > 1 {
            let owner = self.owner_ty(p);
            if p.canon.len() > 2 && p.canon[0] == "f32" && p.canon[1] == "consts" {
                return con("f32");
            }
            // `<u8 as Limits>::MIN`, or `T::MIN` with a `T: Limits`, is not `u8::MIN`.
            let written = &p.canon[p.canon.len() - 2];
            if let Some(t) = self.assoc_const(&owner, written, &last) {
                let by_trait = p.owner.is_some() && self.has_const(written, &last)
                    || self.known_as(&owner).is_some_and(|tag| self.promises(&tag).iter().any(|b| self.has_const(&con_name(b), &last)));
                if !by_trait {
                    return t;
                }
            }
            if let Some(t) = self.assoc_value(e, p, &owner, &last) {
                return t;
            }
        }
        // A constant of the program's own goes by one name: `Duration::LIMIT` is no `const LIMIT`.
        let another = p.canon.len() > 1 && self.names.values.contains(&last) && !is_lib(&last);
        if let Some(t) = self.consts.get(&last).filter(|_| !another) {
            return t.clone();
        }
        let expected = match &want {
            Some(w) => self.shallow(w),
            None => unit(),
        };
        let first = match &expected {
            Ty::Fn(ps, _) => ps.clone(),
            _ => Vec::new(),
        };
        let i = self.resolve_fn(p, e.line, &first);
        self.calls.insert(e.id, i.callee.clone());
        let as_call = !self.sigs[i.callee.sig].user && (AS_METHODS.contains(&last.as_str()) || last == "try_from" || last == "from_iter" && !first.is_empty() || self.lends_places(i.callee.sig));
        let mut ps = i.params;
        let kind = self.sigs[i.callee.sig].self_kind;
        match kind {
            SelfKind::Static => {}
            SelfKind::Value => ps.insert(0, i.callee.self_ty.clone()),
            SelfKind::Shared => ps.insert(0, ref_to(i.callee.self_ty.clone())),
            SelfKind::Mut => ps.insert(0, mut_to(i.callee.self_ty.clone())),
        }
        if let (true, Ty::Fn(given, _)) = (as_call, &expected) {
            if kind != SelfKind::Static && is_con(&ps[0], &p.canon[p.canon.len() - 2]) && !given.is_empty() {
                ps[0] = given[0].clone(); // `TryInto::try_into`: of whatever type it is given
            }
            if last == "from_iter" {
                ps[0] = given[0].clone(); // of anything that has the items
            }
            for (a, b) in given.iter().zip(&ps) {
                self.unify(a, b);
            }
        }
        if as_call && (kind == SelfKind::Static || self.known(&strip(&self.shallow(&ps[0])))) {
            // `.map(str::parse)` is `.map(|s| str::parse(s))`.
            let x = self.spelled_out(e, ps.len(), kind != SelfKind::Static);
            let ExprKind::Closure(params, body, _) = &x.kind else { return unit() };
            let ret = self.fresh();
            let t = self.closure(params, body, &Ty::Fn(ps, Box::new(ret)));
            self.types[x.id] = t.clone();
            return if self.low { con1("fnitem", t) } else { t };
        }
        if ps.len() == 1 && self.sigs[i.callee.sig].name == "into" && !self.sigs[i.callee.sig].user {
            if let Some(to) = p.owner_gens.first() {
                let to = self.lower(to); // `Into::<String>::into`
                let to = self.holes(&to);
                self.unify(&i.ret, &to);
            }
            self.pending.push(Pending::Into(ps[0].clone(), i.ret.clone()));
        }
        if ps.len() == 1 && kind == SelfKind::Static && !self.sigs[i.callee.sig].user {
            if self.sigs[i.callee.sig].name == "from" {
                self.pending.push(Pending::Into(ps[0].clone(), i.ret.clone())); // `.map(VecDeque::from)`
            }
        }
        let f = Ty::Fn(ps, Box::new(i.ret));
        if !self.low {
            return f;
        }
        // Which function it is belongs to the type.
        let mut of = vec![i.callee.self_ty];
        of.extend(i.callee.args);
        Ty::Con("fnitem".to_string(), vec![f, Ty::Con(format!("@{}", i.callee.sig), of)])
    }

    // The function `e` as a closure that calls it.
    fn spelled_out(&mut self, e: &Expr, count: usize, method: bool) -> Rc<Expr> {
        if let Some(x) = self.spelled.get(&e.id) {
            return Rc::clone(x);
        }
        let edition = self.edition(e.id);
        let mut mk = |kind: ExprKind| {
            self.types.push(unit());
            let id = self.types.len() - 1;
            self.editions.insert(id, edition);
            Expr { id, line: e.line, kind }
        };
        let mut params = Vec::new();
        let mut args = Vec::new();
        for i in 1..=count {
            let name = format!("a{}", i);
            let one = vec![name.clone()];
            args.push(mk(ExprKind::Path(Path { segs: one.clone(), canon: one, gens: Vec::new(), owner_gens: Vec::new(), owner: None })));
            let id = args[i - 1].id;
            params.push(ParamDef { pat: Pat { id, line: e.line, kind: PatKind::Bind(name, false, RefKind::Move, None) }, ty: None });
        }
        let body = match &e.kind {
            ExprKind::Path(p) if method => mk(ExprKind::Method(Box::new(args.remove(0)), p.canon[p.canon.len() - 1].clone(), p.gens.clone(), args)),
            _ => {
                let f = mk(e.kind.clone());
                mk(ExprKind::Call(Box::new(f), args))
            }
        };
        let x = Rc::new(mk(ExprKind::Closure(params, Box::new(body), false)));
        self.spelled.insert(e.id, Rc::clone(&x));
        x
    }

    // `Box::new(x)`, `Box::<dyn Error>::from(x)`
    fn boxed_ty(&mut self, f: &Expr, inside: Ty) -> Ty {
        if let ExprKind::Path(p) = &f.kind {
            if let Some(t) = p.owner_gens.first() {
                let low = self.lower(t);
                return con1("Box", self.holes(&low));
            }
        }
        con1("Box", inside)
    }

    // `None::<String>`, `Ok::<_, E>(x)`.
    fn apply_gens(&mut self, t: &Ty, gens: &Vec<Ty>) {
        if let Ty::Con(_, args) = t {
            for (a, g) in args.iter().zip(gens) {
                let low = self.lower(g);
                let g = self.holes(&low);
                self.unify(a, &g);
            }
        }
    }

    fn owner_ty(&mut self, p: &Path) -> Ty {
        if let Some(t) = &p.owner {
            let low = self.lower(t);
            return self.holes(&low);
        }
        let name = p.canon[p.canon.len() - 2].clone();
        let name = match name.as_str() {
            "ScopedJoinHandle" => "JoinHandle".to_string(),
            "Weak" if p.canon.contains(&"sync".to_string()) => "ArcWeak".to_string(),
            _ => name,
        };
        let mut gens = p.owner_gens.clone();
        if gens.is_empty() {
            // `CapacityError::new(x)`: in an expression, a parameter's default means nothing.
            let n = self.aliases.get(&name).map(|a| a.generics.len()).or(self.structs.get(&name).map(|s| s.generics.len()));
            let n = n.or(self.enums.get(&name).map(|e| e.generics.len())).unwrap_or(0);
            gens = vec![con("_"); n];
        }
        let low = self.lower(&Ty::Con(name.clone(), gens));
        let t = self.holes(&low);
        if let Ty::Con(n, args) = &t {
            if args.is_empty() {
                let k = self.arity(n);
                let mut vars = Vec::new();
                for _ in 0..k {
                    vars.push(self.fresh());
                }
                return Ty::Con(n.clone(), vars);
            }
        }
        t
    }

    // Is there a trait of the program's called this that has such a constant?
    pub fn has_const(&self, trait_name: &str, name: &str) -> bool {
        self.traits.get(trait_name).is_some_and(|d| d.consts.iter().any(|c| c.name == name))
    }

    pub fn assoc_const(&self, owner: &Ty, written: &str, name: &str) -> Option<Ty> {
        let real = con_name(&self.shallow(owner));
        if is_int(&real) && ["MAX", "MIN", "BITS"].contains(&name) {
            return Some(if name == "BITS" { con("u32") } else { owner.clone() });
        }
        if written == "consts" && ["OS", "ARCH", "FAMILY"].contains(&name) {
            return Some(ref_to(con("str")));
        }
        if is_float(&real) || written == "consts" {
            if !float_limit(false, name).is_empty() {
                return Some(con(if name.ends_with("_EXP") { "i32" } else { "u32" }));
            }
            if !float_const(false, name).is_empty() {
                return Some(if real == "f32" { con("f32") } else { con("f64") });
            }
        }
        if real == "char" && name == "UNICODE_VERSION" {
            return Some(tuple(vec![con("u8"), con("u8"), con("u8")]));
        }
        if real == "char" && name.starts_with("MAX_LEN") {
            return Some(con("usize"));
        }
        if real == "char" && ["MAX", "MIN", "REPLACEMENT_CHARACTER"].contains(&name) {
            return Some(con("char"));
        }
        None
    }

    // The type of an associated constant, and where the code generator will find it.
    fn assoc_value(&mut self, e: &Expr, p: &Path, owner: &Ty, name: &str) -> Option<Ty> {
        let of = match (&p.owner, self.tag_of(owner)) {
            (Some(_), _) if p.canon[0] != "<>" => Some(Ty::Con(p.canon[0].clone(), p.owner_gens.iter().map(|t| self.lower(t)).collect())),
            (_, Some(tag)) => self.promises(&tag).into_iter().find(|b| match b {
                Ty::Con(tr, _) => self.consts.contains_key(&format!("{}::{}", tr, name)),
                _ => false,
            }),
            _ => None,
        };
        let plain = self.own(owner);
        let at = self.const_at(&plain, name, of.as_ref())?;
        if !at.in_trait && has_var(&self.resolved(&plain)) && !has_param(&at.self_ty) {
            self.unify(&plain, &at.self_ty); // `Format::PLAIN`, of the one `impl Format<3>` that has it
        }
        let t = self.consts[&at.key].clone();
        // Its type may mention its owner's parameters.
        let t = self.renormalize(&subst(&t, &self.const_env(&at, &plain)));
        self.const_res.insert(e.id, (at, plain));
        Some(t)
    }

    pub fn const_env(&self, at: &ConstAt, owner: &Ty) -> HashMap<String, Ty> {
        let mut map = HashMap::new();
        if !at.in_trait {
            self.matches(&at.self_ty, owner, &mut map);
        } else {
            map.extend(at.bounds.iter().map(|g| g.name.clone()).zip(at.trait_args.iter().cloned()));
        }
        map.insert("Self".to_string(), owner.clone());
        map
    }

    // Where an associated constant lives. `of`: the trait it was asked for by.
    pub fn const_at(&self, owner: &Ty, name: &str, of: Option<&Ty>) -> Option<ConstAt> {
        let list = self.const_list.get(name)?;
        let (tr, args) = match of {
            Some(Ty::Con(n, a)) => (n.clone(), a.clone()),
            _ => (String::new(), Vec::new()),
        };
        let mut best: Option<&ConstAt> = None;
        for c in list {
            if !tr.is_empty() && c.trait_name != tr {
                continue;
            }
            if c.in_trait {
                if best.is_none() && self.fits(owner, &c.trait_name, &args) {
                    best = Some(c);
                }
                continue;
            }
            let mut map = HashMap::new();
            if self.matches(&c.self_ty, owner, &mut map) && self.args_fit(&c.trait_name, &c.trait_args, &args, owner, &mut map) && self.bounds_hold(&c.bounds, &map) {
                if c.trait_name.is_empty() {
                    return Some(c.clone());
                }
                if best.map(|b| b.in_trait || other_list(&b.self_ty, &self.shallow(owner))).unwrap_or(true) {
                    best = Some(c);
                }
            }
        }
        let mut best = best.cloned()?;
        if best.in_trait && !best.bounds.is_empty() {
            // What the trait's own parameters are, the impl says.
            for i in self.impls.get(&best.trait_name).unwrap_or(&Vec::new()) {
                let mut map = HashMap::new();
                if self.matches(&i.self_ty, owner, &mut map) && self.args_fit(&best.trait_name, &i.args, &args, owner, &mut map) && self.bounds_hold(&i.bounds, &map) {
                    let have = i.args.iter().map(|a| subst(a, &map)).collect();
                    best.trait_args = self.trait_args(&best.trait_name, &have, owner);
                    break;
                }
            }
        }
        Some(best)
    }

    // `Wake::wake(x)`, declared as `fn wake(self: Arc<Self>)`: what x is an Arc of.
    fn held_in(&self, trait_name: &str, method: &str, arg: &Ty) -> Option<Ty> {
        let ids = self.in_trait(trait_name, method);
        let recv = ids.iter().filter(|i| self.sigs[**i].in_trait).find_map(|i| self.sigs[*i].recv.clone())?;
        let mut map = HashMap::new();
        let found = !matches!(unmark(&recv).unwrap_or(recv.clone()), Ty::Param(_)) && self.matches(&recv, &self.own(arg), &mut map);
        map.remove("Self").filter(|t| found && self.known(t))
    }

    // What a trait itself says about `cancel(&mut self, c: C)` does not tell what C has to do with the type it is
    // called on. `impl<C> Karp<C> for Sparse<C>` does.
    fn relate(&mut self, c: &Callee) {
        let sig = &self.sigs[c.sig];
        if sig.in_trait && sig.user && sig.n_impl > 0 && c.args.len() >= sig.n_impl {
            let bound = Ty::Con(sig.trait_name.clone(), c.args[..sig.n_impl].to_vec());
            if has_var(&self.resolved(&bound)) || has_var(&self.resolved(&c.self_ty)) {
                self.pending.push(Pending::Bound(c.self_ty.clone(), bound));
            }
        }
    }

    // `Into::into(x)` with `T: Into<[Span; 1]>`: the bounds of the parameter say what the path leaves open.
    fn as_bounded(&mut self, t: &Ty, trait_name: &str, want: &Vec<Ty>, name: &str, gens: &Vec<Ty>) -> Option<Inst> {
        let tag = self.known_as(t).filter(|_| want.iter().all(|a| is_con(a, "_")))?;
        let bounds: Vec<Ty> = self.promises(&tag).into_iter().filter(|b| con_name(b) == trait_name).collect();
        let [Ty::Con(_, args)] = bounds.as_slice() else { return None };
        let id = self.select(t, trait_name, args, name)?;
        let own = self.own(t);
        let i = self.inst(id, Some(own.clone()), gens);
        let i = self.as_declared(i, &own, trait_name, name, gens);
        self.settle_bound(&i.callee, &bounds[0]);
        Some(i)
    }

    // An impl may write `()` where its trait says `Self::Output<T>`. Whoever only knows the bound has the T.
    fn as_declared(&mut self, i: Inst, t: &Ty, tr: &str, name: &str, gens: &Vec<Ty>) -> Inst {
        let declared = match self.under(tr, name).first() {
            Some(id) if *id != i.callee.sig && self.sigs[*id].in_trait && (mentions_gat(&self.sigs[*id].ret) || self.sigs[*id].params.iter().any(|p| mentions_gat(p))) => *id,
            _ => return i,
        };
        let d = self.inst(declared, Some(t.clone()), gens);
        for (a, b) in i.params.iter().zip(&d.params) {
            self.unify(a, b);
        }
        self.unify(&i.ret, &d.ret);
        Inst { params: d.params, ret: d.ret, callee: i.callee }
    }

    fn resolve_fn(&mut self, p: &Path, line: usize, args: &Vec<Ty>) -> Inst {
        let last = p.canon[p.canon.len() - 1].clone();
        if p.canon.len() > 1 {
            let ty = self.owner_ty(p);
            if last == "from" && args.len() == 1 && self.is_itself(&ty, &args[0]) {
                let id = self.under("Any", "itself")[0];
                return self.inst(id, Some(ty), &p.gens);
            }
            let real = con_name(&ty);
            let named = p.canon[p.canon.len() - 2].clone();
            if let (true, Some(id)) = (real == "Lazy" && named.starts_with("Lazy"), self.under(&named, &last).first().copied().filter(|_| last == "new")) {
                // `LazyCell::<String>::new(..)`
                let i = self.inst(id, None, &p.gens);
                self.unify(&i.ret, &ty);
                return i;
            }
            if let (true, Some(tag)) = (named == "<>" || p.owner.is_none(), self.known_as(&ty)) {
                let plain = self.own(&ty);
                if let Some((id, bound)) = self.promised(&tag, &plain, &last) {
                    // `T::from(1u8)`, `T::put(&x, 1u8)`
                    let at = usize::from(self.sigs[id].self_kind != SelfKind::Static);
                    let (id, bound) = self.told_twice(&tag, &plain, &bound, &last, args.get(at)).unwrap_or((id, Some(bound)));
                    let i = self.inst(id, Some(plain.clone()), &p.gens);
                    let i = match &bound {
                        Some(b) => self.as_declared(i, &plain, &con_name(b), &last, &p.gens),
                        None => i,
                    };
                    if let Some(bound) = &bound {
                        self.settle_bound(&i.callee, bound);
                    }
                    return i;
                }
            }
            if let (Some(_), false) = (&p.owner, named == "<>") {
                let targs: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                if self.known(&ty) {
                    if let Some(i) = self.as_bounded(&ty, &named, &targs, &last, &p.gens) {
                        return i;
                    }
                    // `<i128 as From<_>>::from(x)` with an i64: x decides, and std has more of them than are written down.
                    let open = !targs.is_empty() && targs.iter().all(|a| is_con(a, "_") || matches!(self.shallow(a), Ty::Var(_)));
                    if open && !args.is_empty() {
                        let mut ids = self.lookup_all(&ty, &last);
                        ids.extend(self.prelude(if is_int(&real) { "Int" } else if is_float(&real) { "Float" } else { &real }, &last));
                        ids.retain(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == named && !self.sigs[*i].in_trait);
                        let from = ids.first().map_or(0, |i| usize::from(self.sigs[*i].self_kind != SelfKind::Static)).min(args.len());
                        if ids.iter().any(|i| !self.sigs[*i].user) || ids.len() > 1 && args.len() > from {
                            let id = self.pick(&ty, &ids, &args[from..].to_vec(), line);
                            return self.inst(id, Some(ty), &p.gens);
                        }
                    }
                    if let Some(id) = self.select(&ty, &named, &targs, &last) {
                        let own = self.own(&ty);
                        let i = self.inst(id, Some(own.clone()), &p.gens);
                        let i = self.as_declared(i, &own, &named, &last, &p.gens);
                        self.settle_bound(&i.callee, &Ty::Con(named, targs));
                        return i;
                    }
                }
            }
            if let (None, Some(a), false) = (&p.owner, args.first(), self.traits.contains_key(&named)) {
                // `BorrowMut::<[u32]>::borrow_mut(&mut x)`: one of std's traits, on a type of ours.
                let t = strip(&self.tagged(a));
                let targs: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                if self.impls.contains_key(&named) && self.known(&t) {
                    if let Some(id) = self.select(&t, &named, &targs, &last) {
                        let i = self.inst(id, Some(self.shallow(&t)), &p.gens);
                        self.settle_bound(&i.callee, &Ty::Con(named, targs));
                        return i;
                    }
                }
            }
            if self.traits.contains_key(&named) {
                // Trait::method(x) or <T as Trait>::method: that trait's version and no other.
                let t = match (&p.owner, args.first()) {
                    (Some(_), _) => Some(ty.clone()),
                    // `Num::from_int(1)`, `Error::invalid_length(3, &self)`: the argument says nothing about whose from_int that is.
                    (None, Some(_)) if !self.in_trait(&named, &last).iter().any(|i| self.sigs[*i].self_kind != SelfKind::Static || self.sigs[*i].params.first().is_some_and(|t| names_self(t) || *t == Ty::Param("Self".to_string()))) => None,
                    (None, Some(a)) if self.held_in(&named, &last, a).is_some() => self.held_in(&named, &last, a),
                    (None, Some(a)) => {
                        // `Buf::chain(x, y)` takes a `&[u8]` as it is, if that has the trait.
                        let by_value = self.in_trait(&named, &last).iter().any(|i| self.sigs[*i].self_kind == SelfKind::Value);
                        let whole = match self.own(a) {
                            Ty::Ref(x) | Ty::RefMut(x) if !by_value => self.own(&x),
                            t => t,
                        };
                        let plain = is_borrow(&whole) && self.known(&whole) && self.lookup_all(&whole, &last).iter().any(|i| self.sigs[*i].trait_name == named);
                        Some(if plain { whole } else { self.unborrowed_tagged(a) })
                    }
                    _ => None,
                };
                if let Some(t) = t {
                    let ids: Vec<usize> = self.lookup_all(&t, &last).into_iter().filter(|i| self.sigs[*i].trait_name == named).collect();
                    // `<[u8] as PartialOrd<[u8]>>::partial_cmp` says which; otherwise the arguments do.
                    let want: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                    if let Some(i) = self.as_bounded(&t, &named, &want, &last, &p.gens) {
                        return i;
                    }
                    let told = ids.iter().find(|i| self.args_fit(&named, &self.sigs[**i].trait_args, &want, &t, &mut HashMap::new())).copied();
                    let from = ids.first().map(|i| (self.sigs[*i].self_kind != SelfKind::Static) as usize).unwrap_or(0).min(args.len());
                    let id = match told {
                        _ if ids.is_empty() => None,
                        Some(id) if !want.is_empty() => Some(id),
                        None => Some(self.std_way(&t, &ids).unwrap_or(ids[0])),
                        _ => Some(self.pick(&t, &ids, &args[from..].to_vec(), 0)),
                    };
                    if let Some(id) = id {
                        let decl = self.of_number(&t, id);
                        let i = self.inst(decl.unwrap_or(id), Some(t), &p.gens);
                        if decl.is_some() {
                            self.ask_number(&i.callee);
                        }
                        if !want.is_empty() {
                            // `IntoDeserializer::<Error>::into_deserializer("x")`
                            self.settle_bound(&i.callee, &Ty::Con(named, want));
                        }
                        return i;
                    }
                }
            }
            if last == "fmt" && FMT_TRAITS.contains(&named.as_str()) && !self.is_user(&named) {
                let t = match (&p.owner, args.first()) {
                    (None, Some(a)) => strip(&self.shallow(a)),
                    (None, None) => self.fresh(),
                    _ => strip(&ty),
                };
                let through = match args.first().map(|a| self.shallow(a)) {
                    Some(Ty::Ref(x)) => is_borrow(&self.shallow(&x)),
                    _ => false,
                };
                let id = self.under("Any", &if named == "Pointer" && through { "fmt_Address".to_string() } else { format!("fmt_{}", named) })[0];
                return self.inst(id, Some(t), &p.gens);
            }
            let mut ids = if named == "Box" && self.low { self.under("Box", &last) } else { Vec::new() };
            if ids.is_empty() {
                ids = self.lookup(&ty, &last);
            }
            if ids.is_empty() {
                ids = self.under(&real, &last);
            }
            if ids.is_empty() && !self.is_user(&named) {
                ids = self.under(&named, &last); // `LazyLock::<u8>::new`, which makes a `Lazy`
            }
            let mut ty = ty;
            if let (true, None, Some(a)) = (ids.is_empty() && named == "RangeBounds", &p.owner, args.first()) {
                // `RangeBounds::contains(&r, &x)`: ranges have it without that being written down as a trait's.
                let t = strip(&self.full(a));
                ids = self.lookup(&t, &last).into_iter().filter(|i| !self.sigs[*i].user).collect();
                ty = if ids.is_empty() { ty } else { t };
            }
            // `usize::max(a, b)` is not a `fn max() -> Self` that some trait has for usize.
            let takes = |i: &usize| self.sigs[*i].params.len() + if self.sigs[*i].self_kind == SelfKind::Static { 0 } else { 1 };
            if let (Some(given), true) = (self.passed, !ids.is_empty() && !self.is_user(&real) && ids.iter().all(|i| self.sigs[*i].user) && !self.traits.contains_key(&real)) {
                ids.retain(|i| takes(i) == given);
                if ids.is_empty() {
                    ids = self.prelude("Any", &last);
                }
            }
            if !ids.is_empty() {
                // `Type::method(x, arg)`: only what follows the receiver tells impls apart.
                let from = if self.sigs[ids[0]].self_kind == SelfKind::Static { 0 } else { 1.min(args.len()) };
                let want: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                let told = p.owner.is_some() && want.iter().any(|a| !is_con(a, "_") && !matches!(self.shallow(a), Ty::Var(_))) && self.std_way(&ty, &ids).is_some();
                let id = if told {
                    let fits = ids.iter().find(|i| self.args_fit(&named, &self.sigs[**i].trait_args, &want, &ty, &mut HashMap::new())).copied();
                    fits.or(self.std_way(&ty, &ids)).unwrap()
                } else {
                    self.pick(&ty, &ids, &args[from..].to_vec(), line)
                };
                let s = &self.sigs[id];
                if s.in_trait && self.traits.contains_key(&real) {
                    // Trait::method(x): the type comes from the argument.
                    if let (Some(a), true) = (args.first(), s.self_kind != SelfKind::Static) {
                        let mut t = self.unborrowed(a);
                        let mut better = self.lookup(&t, &last);
                        better.retain(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == named);
                        if (better.is_empty() || self.sigs[better[0]].in_trait) && s.self_kind == SelfKind::Value {
                            // `Deserializer::deserialize_any(d, v)`, implemented for `&mut D`.
                            let whole = self.own(a);
                            let on_ref = self.lookup(&whole, &last);
                            if !on_ref.is_empty() && !self.sigs[on_ref[0]].in_trait {
                                t = whole;
                                better = on_ref;
                            }
                        }
                        let id = if better.is_empty() {
                            id
                        } else if better.len() > 1 && args.len() > 1 {
                            self.pick(&t, &better, &args[1..].to_vec(), 0) // `F<u32>` or `F<u64>` for the same type
                        } else {
                            better[0]
                        };
                        return self.inst(id, Some(t), &p.gens);
                    }
                    return self.inst(id, None, &p.gens);
                }
                return self.inst(id, Some(ty), &p.gens);
            }
            // `<_>::infinite()`: whose it is comes out later, but only one trait has such a function.
            if matches!(self.shallow(&ty), Ty::Var(_)) && p.owner.is_some() {
                let mut ids: Vec<usize> = (0..self.sigs.len()).filter(|i| self.sigs[*i].in_trait && self.sigs[*i].user && self.sigs[*i].name == last).collect();
                if ids.len() > 1 {
                    // Of those that are in scope.
                    let strict = self.strict.replace(true);
                    ids.retain(|i| self.can_call(&self.sigs[*i].trait_name));
                    self.strict.set(strict);
                }
                if ids.len() == 1 {
                    return self.inst(ids[0], Some(ty), &p.gens);
                }
                // Several have, and what is wanted here says which: `d[0] = <_>::zero()`.
                if let (Some(w), true) = (self.wanted.take().filter(|w| self.known(w)), ids.iter().all(|i| self.sigs[*i].ret == Ty::Param("Self".to_string()))) {
                    if let Some(id) = self.lookup(&w, &last).first().copied() {
                        self.unify(&ty, &w);
                        return self.inst(id, Some(w), &p.gens);
                    }
                }
            }
            if p.owner.is_none() && !self.is_user(&real) {
                // The program's own go by one name, and are not in `std::array`, whatever they are called.
                if let Some(id) = self.fns.get(&last).copied().filter(|i| !self.sigs[*i].user || is_lib(&last)) {
                    return self.inst(id, None, &p.gens);
                }
            }
            // `size_of::<T>()` is in the prelude now; anything else falls through.
            let any = self.under("Any", &last);
            // `Iterator::cmp(a, b)` is not the `cmp` that all values have.
            let of_iter = real == "Iterator" && !self.under("Iter", &last).is_empty();
            if !any.is_empty() && !of_iter {
                let std_trait = ["Default", "Clone", "Into", "Ord", "PartialOrd", "PartialEq", "ToString", "ToOwned"].contains(&real.as_str());
                let recv = if real == "FromStr" && p.owner.is_none() {
                    None
                } else if !std_trait {
                    Some(ty)
                } else if args.is_empty() {
                    None
                } else {
                    Some(self.unborrowed_tagged(&args[0]))
                };
                return self.inst(any[0], recv, &p.gens);
            }
            if let ("AsciiExt", Some(a)) = (real.as_str(), args.first()) {
                // The old trait whose methods the types have for themselves now.
                let t = strip(&self.shallow(a));
                let ids = self.lookup(&t, &last);
                if !ids.is_empty() {
                    return self.inst(ids[0], Some(t), &p.gens);
                }
            }
            if real == "Iterator" || real == "IntoIterator" {
                let ids = self.under("Iter", &last);
                if !ids.is_empty() {
                    let item = match args.first() {
                        Some(a) => self.item_of(a),
                        None => None,
                    };
                    let item = item.unwrap_or(unit());
                    return self.inst(ids[0], Some(con1("Iter", item)), &p.gens);
                }
            }
        } else if let Some(id) = self.fns.get(&last) {
            let id = *id;
            return self.inst(id, None, &p.gens);
        }
        // `use std::mem::*;`
        for module in ["mem", "ptr", "alloc", "cmp", "iter", "hint"] {
            if let (Some(id), 1) = (self.under(module, &last).first(), p.canon.len()) {
                let id = *id;
                return self.inst(id, None, &p.gens);
            }
        }
        if self.strict.replace(false) {
            let found = self.resolve_fn(p, line, args);
            self.strict.set(true);
            return found;
        }
        let first = p.segs[0].as_str();
        let crate_like = p.segs.len() > 1 && first.starts_with(|c: char| c.is_ascii_lowercase()) && !["std", "core", "alloc", "crate", "self", "super"].contains(&first);
        let hint = if !crate_like || crate::modules::STD_MODULES.contains(&first) {
            String::new()
        } else {
            format!("\n  (if `{}` is a crate, it has to be in the Cargo.toml of a package: a file on its own has nothing but std)", first)
        };
        die(line, &format!("cannot find `{}`, or Verneuil has not learned it yet{}", p.segs.join("::"), hint))
    }

    fn arity(&self, name: &str) -> usize {
        if let Some(s) = self.structs.get(name) {
            return s.generics.len();
        }
        if let Some(e) = self.enums.get(name) {
            return e.generics.len();
        }
        match name {
            "Vec" | "VecDeque" | "LinkedList" | "HashSet" | "BTreeSet" | "BinaryHeap" | "Rc" | "Arc" | "ArcWeak" | "RefCell" | "Cell" | "Weak" | "Mutex" => 1,
            "MaybeUninit" | "ManuallyDrop" | "UnsafeCell" | "NonNull" | "*ptr" | "Box" => 1,
            "RwLock" | "OnceLock" | "OnceCell" | "Lazy" | "Sender" | "Receiver" | "LocalKey" | "Poll" | "Iter" => 1,
            "HashMap" | "BTreeMap" => 2,
            "RangeInclusive" => 1,
            _ => 0,
        }
    }

    // Closures go last so the other arguments can pin down their parameter types.
    fn check_args(&mut self, args: &Vec<Expr>, tys: &Vec<Ty>) {
        let hoped = self.hoped.take();
        for pass in 0..2 {
            if pass == 1 {
                self.solve_pending();
                // `.fold(Default::default(), |mut all, x| { all.extend(x); all })`, where a set is wanted.
                if let Some((gives, want)) = &hoped {
                    if matches!(self.shallow(gives), Ty::Var(v) if self.kinds[v] == 'a') {
                        self.unify(gives, want);
                    }
                }
            }
            for (a, t) in args.iter().zip(tys) {
                let is_closure = match &a.kind {
                    ExprKind::Closure(_, _, _) => true,
                    _ => false,
                };
                if is_closure != (pass == 1) {
                    continue;
                }
                if is_con(t, "Pattern") {
                    if is_closure {
                        self.check(a, &Ty::Fn(vec![con("char")], Box::new(con("bool"))));
                    } else {
                        self.infer(a);
                    }
                } else {
                    self.check(a, t);
                }
            }
        }
    }

    fn call(&mut self, e: &Expr, f: &Expr, args: &Vec<Expr>) -> Ty {
        let want = self.want.take();
        if let ExprKind::Path(p) = &f.kind {
            // `const NEXT: fn(i32) -> i32 = ..`, and then `NEXT(1)`.
            let is_const = p.owner.is_none() && self.consts.get(&p.canon[p.canon.len() - 1]).or(self.consts.get(&p.canon.join("::"))).is_some_and(|t| matches!(self.shallow(&strip(t)), Ty::Fn(_, _)));
            let is_local = is_const || p.segs.len() == 1 && self.local(&p.segs[0]).is_some();
            if self.is_box_new(f) {
                let t = self.infer(&args[0]);
                let t = self.boxed_ty(f, t);
                if let Ty::Con(_, to) = &t {
                    self.expect.insert(args[0].id, to[0].clone());
                }
                return if p.segs[p.segs.len() - 1] == "pin" { con1("Pin", t) } else { t };
            }
            if let Some(how) = self.box_step(p) {
                // Nobody looks at memory: the box, the pointer and what is in them are one and the same.
                let t = self.infer(&args[0]);
                let inside = match self.raw(&t) {
                    Ty::Con(n, x) if n == "Box" => x[0].clone(),
                    Ty::RefMut(x) => *x,
                    other => other,
                };
                return match how.as_str() {
                    "Pin::new" => con1("Pin", t),
                    "Box::leak" | "Box::into_raw" => mut_to(inside),
                    "Box::into_inner" => inside,
                    _ => con1("Box", inside),
                };
            }
            if !is_local {
                let c = if p.owner.is_none() { self.value_ctor(&p.canon) } else { None };
                if let Some(c) = c {
                    if p.canon.len() > 1 && !p.owner_gens.is_empty() {
                        let low = self.lower(&Ty::Con(p.canon[p.canon.len() - 2].clone(), p.owner_gens.clone()));
                        let t = self.holes(&low);
                        self.unify(&c.ty, &t);
                    }
                    self.apply_gens(&c.ty, &p.gens);
                    if let Some(w) = &want {
                        self.unify(&c.ty, w);
                    }
                    let tys: Vec<Ty> = c.fields.iter().map(|f| f.ty.clone()).collect();
                    self.check_args(args, &tys);
                    return c.ty;
                }
                // `const NEXT: fn(i32) -> i32;` in a trait or an impl, and then `Self::NEXT(1)`.
                let named_so = p.canon.len() > 1 && !last_of(p).contains(|c: char| c.is_lowercase());
                let holds_fn = named_so && {
                    let owner = self.owner_ty(p);
                    self.assoc_value(f, p, &owner, last_of(p)).is_some_and(|t| matches!(self.shallow(&strip(&t)), Ty::Fn(_, _)))
                };
                if !holds_fn {
                    return self.call_fn(e, f, p, args, want);
                }
            }
        }
        let t = self.infer(f);
        if matches!(self.shallow(&t), Ty::Var(_)) {
            self.solve_pending(); // `digits.map(f)(text)`, where `map` returns an `impl Parser`
        }
        let mut chain = vec![self.shallow(&t)];
        loop {
            let cur = self.shallow(&chain[chain.len() - 1]);
            if let Ty::Fn(ps, r) = &cur {
                self.chains.insert(e.id, chain);
                if let Some(w) = &want {
                    self.unify(r, w); // `let r: Result<&[u8]> = parser(b"012")`
                }
                self.check_args(args, ps);
                return *r.clone();
            }
            match self.deref_step(&cur).or_else(|| self.called_as(&cur)) {
                Some(next) => chain.push(next),
                None => die(f.line, "this is not callable"),
            }
        }
    }

    fn call_fn(&mut self, e: &Expr, f: &Expr, p: &Path, args: &Vec<Expr>, want: Option<Ty>) -> Ty {
        let last = &p.canon[p.canon.len() - 1];
        let mut first = Vec::new();
        if p.canon.len() > 1 && !args.is_empty() {
            let t = self.owner_ty(p);
            let owner = con_name(&t);
            let std_trait = !self.known(&t) || self.arity(&owner) == 0 && !self.is_user(&owner);
            let named = p.canon[p.canon.len() - 2].as_str();
            let ids = self.lookup(&t, last);
            let several = ids.len() > 1 || ids.len() == 1 && self.std_way(&t, &ids).is_some();
            // `<Json as Format>::write(x)`: nothing is left to choose, and what the parameter is says what x is.
            let settled = p.owner.is_some() && (!p.owner_gens.is_empty() || ids.iter().filter(|i| self.sigs[**i].trait_name == named).count() < 2) && self.known(&t) && self.traits.get(named).is_some_and(|t| t.generics.len() == p.owner_gens.len()) && !p.owner_gens.iter().any(|g| matches!(g, Ty::Con(n, _) if n == "_"));
            if !settled && (self.traits.contains_key(named) || FMT_TRAITS.contains(&named) || several || last == "from" && self.is_user(&owner) || (std_trait && !is_int(&owner)) || owner == "RangeBounds") {
                let closure = match &args[0].kind {
                    ExprKind::Closure(_, _, _) => true,
                    _ => false,
                };
                if !closure {
                    first.push(self.infer(&args[0]));
                }
                if let ([_, x], true, false) = (args.as_slice(), first.len() == 1 && (several || self.known_as(&t).is_some() || self.traits.get(named).is_some_and(|t| !t.generics.is_empty())), matches!(&args[args.len() - 1].kind, ExprKind::Closure(_, _, _))) {
                    first.push(self.infer(x));
                }
            }
        }
        self.passed = Some(args.len());
        self.wanted = want.clone();
        let mut i = self.resolve_fn(p, f.line, &first);
        if p.canon.len() > 1 && !self.sigs[i.callee.sig].trait_name.is_empty() && self.sigs[i.callee.sig].user && self.env.contains_key(&p.canon[p.canon.len() - 2]) {
            // `Q::new()` with a `Q: Shape` is a Q, of which that is still promised.
            let owner = self.owner_ty(p);
            let tr = self.sigs[i.callee.sig].trait_name.clone();
            let decl = self.tag_of(&owner).filter(|tag| !tag.starts_with('&') && self.promises(tag).iter().any(|b| con_name(b) == tr));
            let decl = decl.and_then(|_| self.in_trait(&tr, last).into_iter().find(|d| self.sigs[*d].in_trait && (names_self(&self.sigs[*d].ret) || gives_self(&self.sigs[*d].ret))));
            if let Some(d) = decl {
                let told = self.inst(d, Some(owner), &p.gens);
                for (a, b) in told.params.iter().zip(&i.params) {
                    self.unify(a, b);
                }
                self.unify(&told.ret, &i.ret);
                i.ret = told.ret;
            }
        }
        self.wanted = None;
        self.passed = None;
        let sig = self.sigs[i.callee.sig].clone();
        self.calls.insert(f.id, i.callee.clone());
        self.relate(&i.callee);
        if let Some(w) = &want {
            self.unify(&i.ret, w);
        }
        if let (true, Some(arg)) = (last == "from", first.first()) {
            let ids = self.number_froms(i.callee.sig, arg);
            if !ids.is_empty() {
                self.froms.push((f.id, ids, arg.clone()));
                return i.ret;
            }
        }
        if sig.self_kind == SelfKind::Static {
            self.check_args(args, &i.params);
            if sig.name == "try_from" && !sig.user && args.len() == 1 {
                let from = self.types[args[0].id].clone();
                return self.try_result(from, &i.ret);
            }
            if sig.name == "from" && !sig.user && args.len() == 1 {
                let from = self.types[args[0].id].clone();
                if let (Ty::Con(n, x), "Rc") = (self.shallow(&from), sig.owner.as_str()) {
                    if n == "Rc" && is_con(&self.shallow(&x[0]), "str") {
                        return con1("Rc", slice_of(con("u8")));
                    }
                }
                self.pending.push(Pending::Into(from, i.ret.clone()));
            }
            return i.ret;
        }
        // Type::method(receiver, args...)
        let rt = self.infer(&args[0]);
        let mut recv = self.own(&rt);
        if sig.self_kind != SelfKind::Value {
            recv = match recv {
                Ty::Ref(x) | Ty::RefMut(x) => *x,
                other => other,
            };
        }
        if p.owner.is_some() && matches!(self.shallow(&recv), Ty::Var(_)) {
            // `<A as AsMut<[u8]>>::as_mut(&mut x)`: x is an A, wherever A has this method from.
            let owner = self.owner_ty(p);
            if self.known(&owner) {
                self.unify(&recv, &owner);
            }
        }
        // `TryInto::try_into(x)` says whose method it is, and `Vec::concat(&x)` of what.
        let named = con_name(&i.callee.self_ty);
        let is_type = is_int(&named) || is_float(&named) || self.structs.contains_key(&named) || self.enums.contains_key(&named);
        if is_type && sig.self_kind != SelfKind::Value && self.is_user(&named) && !is_con(&self.shallow(&recv), &named) {
            // `Slice::len(&list)`, where a list only derefs to a Slice.
            // (The steps from there to here are up to the code generator, which has both types.)
            if let Some(Ty::Ref(led)) = self.led_to(&ref_to(i.callee.self_ty.clone()), &ref_to(recv.clone())) {
                self.unify(&i.callee.self_ty, &led);
            }
        }
        let by_trait = p.canon.len() > 1 && named == p.canon[p.canon.len() - 2] && !sig.user && !is_type && !is_con(&strip(&self.shallow(&recv)), &named);
        if !by_trait {
            self.unify(&i.callee.self_ty, &recv);
        }
        if is_dyn(&i.callee.self_ty) {
            recv = i.callee.self_ty.clone(); // `<dyn Shape>::area(&circle)`: the circle becomes one first
        }
        self.res.remove(&e.id);
        if !sig.user && (AS_METHODS.contains(&sig.name.as_str()) || self.lends_places(i.callee.sig)) {
            // `method` knows more about these than their signatures say.
            self.solve_pending();
            let of = strip(&self.full(&rt));
            if self.known(&of) && (by_trait || self.lookup(&of, &sig.name).contains(&i.callee.sig)) {
                let t = self.method(e, &args[0], &sig.name, &p.gens, &args[1..].to_vec());
                self.unify(&i.ret, &t);
                return t;
            }
        }
        let slot = match sig.self_kind {
            SelfKind::Mut => mut_to(recv),
            SelfKind::Shared => ref_to(recv),
            _ => recv,
        };
        self.expect.insert(args[0].id, slot);
        self.check_args(&args[1..].to_vec(), &i.params);
        self.solve_pending();
        i.ret
    }

    // `Option::insert(&mut o, 5)` gives a `&mut`: whether that has to be a cell is for a method call to say.
    fn lends_places(&self, sig: usize) -> bool {
        let s = &self.sigs[sig];
        let asks = |p: &Ty| matches!(p, Ty::Fn(given, _) if given.iter().any(|x| find_mut(x).is_some())); // `Option::take_if(&mut o, |x| ..)`
        s.self_kind != SelfKind::Static && (find_mut(&s.ret).is_some() || s.params.iter().any(asks) || bounds_in(&s.bounds).iter().any(|(_, b)| asks(b)))
    }

    // `x.fmt(f)`: any of nine traits could be meant, and which one is up to what is in scope.
    fn find_fmt(&mut self, e: &Expr, rt: &Ty) -> Res {
        self.solve_pending();
        let mut t = self.shallow(rt);
        while let Ty::Ref(x) | Ty::RefMut(x) = &t {
            t = self.shallow(x);
        }
        let own: Vec<usize> = self.lookup_all(&t, "fmt").into_iter().filter(|i| !FMT_TRAITS.contains(&self.sigs[*i].trait_name.as_str())).collect();
        // `(0.).fmt(f)` next to a trait that only integers have.
        let number = matches!(&t, Ty::Var(_));
        let own: Vec<usize> = own.into_iter().filter(|i| {
            let has = |l: &Vec<ImplInfo>| l.iter().any(|im| self.matches(&im.self_ty, &t, &mut HashMap::new()));
            !number || self.impls.get(&self.sigs[*i].trait_name).is_some_and(has)
        }).collect();
        if !own.is_empty() {
            let found = self.find_method(rt, "fmt", e.line);
            if !FMT_TRAITS.contains(&self.sigs[found.callee.sig].trait_name.as_str()) {
                return found;
            }
            let mut chain = vec![self.shallow(rt)];
            while let Ty::Ref(x) | Ty::RefMut(x) = &chain[chain.len() - 1].clone() {
                chain.push(self.shallow(x));
            }
            return self.found(own[0], t, chain, false);
        }
        let bounded: Vec<String> = self.fmt_bounds.iter().filter(|(b, _)| self.full(b) == self.full(&t)).map(|(_, tr)| tr.clone()).collect();
        let mut traits = if bounded.is_empty() { self.fmt_scopes.get(&e.id).cloned().unwrap_or_default() } else { bounded };
        let user = self.is_user(&con_name(&t));
        traits.retain(|tr| !user || self.has_impl(&t, tr) || tr == "Debug" && self.implements(&t, tr));
        traits.sort();
        traits.dedup();
        if traits.len() != 1 {
            die(e.line, "cannot tell which trait this `fmt` belongs to; write `fmt::Display::fmt(&x, f)`");
        }
        let id = self.under("Any", &format!("fmt_{}", traits[0]))[0];
        let mut chain = vec![self.shallow(rt)];
        while let Ty::Ref(x) | Ty::RefMut(x) = &chain[chain.len() - 1].clone() {
            chain.push(self.shallow(x));
        }
        self.found(id, t, chain, false)
    }

    // Result<to, _>, with the error filled in once both ends are known.
    fn try_result(&mut self, from: Ty, ret: &Ty) -> Ty {
        let to = match self.shallow(ret) {
            Ty::Con(_, a) => a[0].clone(),
            other => other,
        };
        // `T: TryInto<u8>` says which.
        let promised = self.tag_of(&from).and_then(|tag| {
            self.promises(&tag).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if n == "TryInto" => a.into_iter().find(|x| !is_binding(x)),
                _ => None,
            })
        });
        if let (Some(t), false) = (promised, self.known(&to)) {
            self.unify(&to, &t);
        }
        let err = self.fresh();
        self.pending.push(Pending::TryInto(from, to.clone(), err.clone()));
        Ty::Con("Result".to_string(), vec![to, err])
    }

    // What the bounds say `.as_ref()` and its like give, for a method that is still std's own.
    fn as_ref_target(&self, t: &Ty, name: &str, res: &Res) -> Option<Ty> {
        let tr = match name {
            "as_ref" => "AsRef",
            "as_mut" => "AsMut",
            "borrow" => "Borrow",
            "borrow_mut" => "BorrowMut",
            _ => return None,
        };
        let tag = strip_tag(&self.tag_of(t)?);
        if self.sigs[res.callee.sig].user {
            return None;
        }
        self.promises(&tag).into_iter().find_map(|b| match b {
            // `trait BorrowMut<B>: Borrow<B>`
            Ty::Con(n, a) if (n == tr || tr == "Borrow" && n == "BorrowMut") && !a.is_empty() => Some(self.shallow(&a[0])),
            _ => None,
        })
    }

    // `r.deref()` where the Deref is std's own: what `*r` or `**r` is, a type for every star. As rustc looks for
    // methods, `deref(&self)` fits a `&X` if X has a Deref, and only then a reference to that `&X`; a `&mut X`
    // is always borrowed itself, whatever X is.
    fn stars(&self, rt: &Ty, is_mut: bool) -> Option<Vec<Ty>> {
        let known = |x: &Ty| self.known(x) && {
            let theirs = |i: usize| !self.sigs[i].trait_name.starts_with("Deref") || self.own_trait(&self.sigs[i].trait_name);
            !self.lookup(x, if is_mut { "deref_mut" } else { "deref" }).into_iter().any(theirs)
        };
        let (x, by_mut) = match self.own(rt) {
            Ty::Ref(x) => (*x, false),
            Ty::RefMut(x) => (*x, true),
            _ => return self.std_target(rt).filter(known).map(|t| vec![t]),
        };
        if !known(&x) || !by_mut && is_mut {
            return None;
        }
        // Behind a type parameter it does not show that this is a reference.
        if by_mut && !is_mut || self.known_as(rt).is_some_and(|t| !t.starts_with('&')) {
            return Some(vec![x]);
        }
        let to = match self.own(&x) {
            Ty::RefMut(y) => Some(*y),
            Ty::Ref(y) if !is_mut => Some(*y),
            Ty::Ref(_) => return None,
            _ => self.std_target(&x),
        };
        match to {
            Some(y) => Some(vec![x, y]),
            None if self.deref_step(&x).is_some() => None,
            None => Some(vec![x]),
        }
    }

    // The Target of a type of std's that is no reference and has no `deref` in std.rsi or src/std.
    fn std_target(&self, t: &Ty) -> Option<Ty> {
        match self.own(t) {
            Ty::Con(n, args) if ["Box", "Rc", "Arc", "Guard", "Lazy", "Cow"].contains(&n.as_str()) => Some(args[0].clone()),
            t => contents(&t),
        }
    }

    fn method(&mut self, e: &Expr, recv: &Expr, name: &str, gens: &Vec<Ty>, args: &Vec<Expr>) -> Ty {
        let outer = self.block_at.replace(self.trait_blocks.get(&e.id).copied());
        let t = self.method_in(e, recv, name, gens, args);
        self.block_at.set(outer);
        let made = self.raw(&t);
        if ["as_ref", "as_mut", "into_ref"].contains(&name) && matches!(made, Ty::Ref(_) | Ty::RefMut(_)) && self.is_pinned(&self.types[recv.id]) {
            return con1("Pin", made); // and what that has as methods
        }
        if let ("as_deref_mut", Ty::Con(n, args)) = (name, &made) {
            // The target of a `&mut i32` is the number.
            if let Some(Ty::RefMut(inner)) = args.first().map(|a| self.raw(a)) {
                let inner = self.raw(&inner);
                if ["Option", "Result"].contains(&n.as_str()) && matches!(inner, Ty::RefMut(_)) {
                    let mut args = args.clone();
                    args[0] = inner;
                    return Ty::Con(n.clone(), args);
                }
            }
        }
        t
    }

    fn is_pinned(&self, t: &Ty) -> bool {
        match self.raw(t) {
            Ty::Ref(x) | Ty::RefMut(x) => self.is_pinned(&x),
            t => is_mark(&t, "Pin"),
        }
    }

    fn method_in(&mut self, e: &Expr, recv: &Expr, name: &str, gens: &Vec<Ty>, args: &Vec<Expr>) -> Ty {
        let want = self.want.take();
        let rt = self.infer(recv);
        // What is known already comes first. `name.as_deref().unwrap_or(&x)`: what as_deref leads to is
        // not for x to say. `edge.into_ends()`: which impl that is depends on what edge is.
        if name == "unwrap_or_default" || name == "map_err" || !self.pending.is_empty() && has_var(&self.resolved(&rt)) {
            self.solve_pending();
        }
        let own = strip(&self.shallow(&rt));
        if args.len() == 1 && (name == "index" || name == "index_mut") && ["Vec", "Array", "VecDeque", "String", "str", "HashMap", "BTreeMap"].contains(&con_name(&own).as_str()) && self.lookup(&own, name).is_empty() {
            // `list.index(i)`, with the trait in scope, is `&list[i]`.
            let t = self.index(e, recv, &args[0]);
            self.indexed.insert(e.id);
            return if name == "index" { ref_to(t) } else { mut_to(t) };
        }
        if args.is_empty() && (name == "deref" || name == "deref_mut") {
            if let Some(stars) = self.stars(&rt, name == "deref_mut") {
                let mut place = recv.clone();
                for t in stars {
                    self.types.push(t);
                    place = Expr { id: self.types.len() - 1, line: e.line, kind: ExprKind::Unary("*".to_string(), Box::new(place)) };
                }
                let t = self.types[place.id].clone();
                self.derefs.insert(e.id, place);
                return if name == "deref" { ref_to(t) } else { mut_to(t) };
            }
        }
        let own_fmt = |cx: &Cx| cx.lookup_all(&strip(&cx.shallow(&rt)), "fmt").iter().any(|i| !FMT_TRAITS.contains(&cx.sigs[*i].trait_name.as_str()));
        let mut res = if name == "fmt" && (args.len() == 1 || own_fmt(self)) {
            self.find_fmt(e, &rt)
        } else {
            // An array used to iterate over references when asked by method call, and a boxed slice did until 2024.
            let (edition, own) = if name == "into_iter" { (self.edition(e.id), self.own(&rt)) } else { (2024, unit()) };
            let boxed = is_mark(&own, "Box") && is_slice(&self.shallow(&rt));
            // Not where the type is a parameter: `I: IntoIterator` is what it is in every edition.
            let refs = self.tag_of(&rt).is_none() && (edition < 2021 && is_mark(&own, "Array") || edition < 2024 && boxed);
            if refs { self.find_method(&ref_to(rt.clone()), name, e.line) } else { self.find_method(&rt, name, e.line) }
        };
        let target = self.as_ref_target(&rt, name, &res);
        if let Some(target) = &target {
            // `T: AsRef<[u8]>`: a String gives its bytes, whatever its own `as_ref` would.
            let own = con_name(&strip(&self.shallow(&rt)));
            let text = (own == "str" || own == "String") && is_con(target, "Vec");
            if text || (own == "String" && is_con(target, "str")) {
                let id = self.under("str", if text { "as_bytes" } else { "as_str" });
                let id = if id.is_empty() { self.under("String", "as_str") } else { id };
                res = self.found(id[0], con(&own), vec![self.shallow(&rt)], false);
                while let Some(next) = self.deref_step(&res.chain[res.chain.len() - 1]) {
                    res.chain.push(self.shallow(&next));
                }
            }
        }
        if res.bound.is_none() && self.sigs[res.callee.sig].name == name {
            let mut ids = self.with_self(self.lookup(&res.recv, name));
            let s = self.sigs[res.callee.sig].clone();
            if s.user {
                // Which trait it is of has been decided; which of the impls has not.
                ids.retain(|i| self.sigs[*i].trait_name == s.trait_name && self.sigs[*i].self_kind == s.self_kind);
            }
            if (ids.len() > 1 || ids.len() == 1 && self.std_way(&res.recv, &ids).is_some()) && !args.is_empty() {
                let t = self.infer(&args[0]);
                res.callee.sig = self.pick(&res.recv, &ids, &vec![t], e.line);
            }
        }
        if args.len() == 1 && !op_trait(name).is_empty() && self.sigs[res.callee.sig].user && !self.is_user(&con_name(&res.recv)) {
            // `4.rem(3)`, where the program has `impl Rem<Mask> for usize`
            let t = self.infer(&args[0]);
            let number = match self.shallow(&strip(&self.shallow(&t))) {
                Ty::Var(v) => self.kinds[v] != 'a',
                Ty::Con(n, _) => is_int(&n) || is_float(&n),
                _ => false,
            };
            if number && self.is_user(&con_name(&strip(&self.sigs[res.callee.sig].params[0]))) {
                match self.prelude("Any", name).first() {
                    Some(id) => res.callee.sig = *id,
                    None => die(e.line, &format!("`{}` as a method on a number, next to the program's own `{}`, is not supported: write the operator", name, op_trait(name))),
                }
            }
        }
        // `T: As<u8> + As<f32>`, or a `where Sampler: Draws<A> + Draws<B>`
        if let (Some(bound), Some(tag)) = (&res.bound, res.chain.last().and_then(|t| self.tag_of(t).or_else(|| self.known_as(t)))) {
            let (bound, tag) = (bound.clone(), strip_tag(&tag));
            if self.promises(&tag).iter().filter(|b| con_name(b) == con_name(&bound)).count() > 1 {
                let first = args.first().map(|x| self.infer(x));
                if let Some((id, bound)) = self.told_twice(&tag, &res.recv, &bound, name, first.as_ref()) {
                    res.callee.sig = id;
                    res.bound = bound;
                }
            }
        }
        if args.is_empty() && (name == "into" || name == "try_into") && self.sigs[res.callee.sig].user {
            // `impl TryInto<Circle> for Shape` and `impl TryInto<Square> for Shape`: what is wanted decides, now or later.
            let of = self.sigs[res.callee.sig].trait_name.clone();
            let mut ids = self.lookup_all(&res.recv, name);
            ids.retain(|i| self.sigs[*i].user && self.sigs[*i].trait_name == of && !self.sigs[*i].in_trait);
            if ids.len() > 1 && ids.iter().all(|i| self.sigs[*i].generics.is_empty()) {
                let gives = match (&want, result_args(&self.sigs[ids[0]].ret)) {
                    (Some(w), _) => w.clone(),
                    (None, Some(first)) => {
                        let same = ids.iter().all(|i| result_args(&self.sigs[*i].ret).is_some_and(|r| r[1] == first[1]));
                        let error = if same { first[1].clone() } else { self.fresh() };
                        Ty::Con("Result".to_string(), vec![self.fresh(), error])
                    }
                    _ => self.fresh(),
                };
                ids.retain(|i| self.matches(&self.sigs[*i].ret, &gives, &mut HashMap::new()));
                if let [id] = ids.as_slice() {
                    res.callee.sig = *id;
                } else {
                    self.turned.push((e.id, ids, gives.clone()));
                    self.res.insert(e.id, res);
                    return gives;
                }
            }
        }
        // `let x = 5; x.name(); takes_u8(x)`: which `name` that is shows later.
        if let Some(decl) = self.of_number(&res.recv, res.callee.sig).or_else(|| self.undecided(&res, args)) {
            res.callee.sig = decl;
            res.bound = None;
        }
        let mut i = self.inst(res.callee.sig, Some(res.recv.clone()), gens);
        let s = &self.sigs[i.callee.sig];
        if s.user && s.in_trait && (self.own_trait(&s.trait_name) || moves_bytes(&s.trait_name)) && std::iter::once(&res.recv).chain(&i.callee.args[..s.n_impl]).any(|t| has_var(&self.resolved(t))) {
            // `Some(3).say()`: there may be only one type that has the trait.
            let tr = Ty::Con(s.trait_name.clone(), i.callee.args[..s.n_impl].to_vec());
            self.pending.push(Pending::Bound(res.recv.clone(), tr));
        }
        if let (Some(b), Some(tag)) = (&res.bound, res.chain.last().and_then(|t| self.tag_of(t))) {
            // What a bound's method gives back can be `Self::SerializeMap`, of which more is promised.
            let decl = self.in_trait(&con_name(b), name).into_iter().find(|d| self.sigs[*d].in_trait && (names_self(&self.sigs[*d].ret) || gives_self(&self.sigs[*d].ret)));
            if let (Some(d), false) = (decl, tag.starts_with('&')) {
                let told = self.inst(d, Some(Ty::Tag(tag, Box::new(res.recv.clone()))), gens);
                for (a, b) in told.params.iter().zip(&i.params) {
                    self.unify(a, b);
                }
                self.unify(&told.ret, &i.ret);
                i.ret = told.ret;
            }
        }
        res.callee = i.callee.clone();
        if let (Ty::Con(n, args), Some(tag), "into_iter") = (self.shallow(&i.ret), self.tag_of(&rt), name) {
            if n == "Iter" {
                let mut args = args;
                args[0] = self.with_tag(&tag, "Item", args[0].clone());
                i.ret = Ty::Con(n, args);
            }
        }
        if let Some(b) = &res.bound {
            self.settle_bound(&i.callee, b);
        }
        if name == "start_bound" || name == "end_bound" {
            // `R: RangeBounds<usize>`, even where R is `..` and has no index of its own.
            let index = self.tag_of(&rt).and_then(|tag| self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if n == "RangeBounds" && !a.is_empty() => Some(a[0].clone()),
                _ => None,
            }));
            if let Some(t) = index {
                self.unify(&i.ret, &con1("Bound", ref_to(t)));
            }
        }
        self.relate(&i.callee);
        let sig = self.sigs[i.callee.sig].clone();
        let prelude = !sig.user;
        self.hoped = want.filter(|_| !args.is_empty()).map(|w| (i.ret.clone(), w));
        if sig.owner == "PtrTo" && ["set", "write"].contains(&name) && i.params.len() == 1 {
            // `pin.set(State::Done { output })`: there it says which State.
            if let Some(place) = self.deref_step(&res.recv) {
                self.unify(&i.params[0], &place);
            }
        }
        self.check_args(args, &i.params);
        let r = i.ret;
        if prelude {
            let mut inner = find_mut(&r);
            for p in &i.params {
                let p = self.shallow(p);
                if let Ty::Fn(_, _) = &p {
                    inner = inner.or(find_mut(&p));
                }
            }
            if let (Some(t), true) = (inner, sig.owner != "PtrTo") {
                self.mut_inner.insert(e.id, t);
            }
        }
        let item = match &res.recv {
            Ty::Con(_, a) if !a.is_empty() => a[0].clone(),
            _ => unit(),
        };
        let owner = sig.owner.clone();
        let r = if prelude && self.borrows_only(&res, name, args, &r) { Ty::Con("Iter".to_string(), vec![self.item_of(&r).unwrap(), con("borrowed")]) } else { r };
        let r = if prelude && self.iter_kinds { self.with_kind(&owner, name, &res.recv, r) } else { r };
        self.res.insert(e.id, res);
        if name == "clone" && args.is_empty() {
            // A copy of a T is a T.
            let own = match self.raw(&rt) {
                Ty::Ref(x) | Ty::RefMut(x) => self.raw(&x),
                other => other,
            };
            if is_own(&own) {
                return own;
            }
        }
        if !prelude {
            return r;
        }
        if ["get", "get_mut", "get_unchecked", "get_unchecked_mut"].contains(&name) && !args.is_empty() && (owner == "Vec" || owner == "VecDeque") {
            let at = self.types[args[0].id].clone();
            if cuts(&self.shallow(&at)) {
                self.unify(&at, &con1("Range", con("usize")));
                self.mut_inner.remove(&e.id);
                let whole = slice_of(item);
                let part = if name.ends_with("_mut") { mut_to(whole) } else { ref_to(whole) };
                return if name.contains("unchecked") { part } else { con1("Option", part) };
            }
            self.unify(&at, &con("usize"));
        }
        if name.starts_with("get_disjoint") && owner == "Vec" {
            if let Some(Ty::Con(_, n)) = args.first().map(|a| self.shallow(&self.types[a.id])) {
                if is_range(&self.shallow(&n[0])) {
                    self.unify(&n[0], &con1("Range", con("usize")));
                    self.mut_inner.remove(&e.id);
                    let parts = Ty::Con("Array".to_string(), vec![mut_to(con1("Vec", item)), n[1].clone()]);
                    return if name == "get_disjoint_mut" { Ty::Con("Result".to_string(), vec![parts, con("GetDisjointMutError")]) } else { parts };
                }
                self.unify(&n[0], &con("usize"));
            }
        }
        match name {
            // Through the program's own Deref.
            "as_deref" | "as_deref_mut" if owner == "Option" || owner == "Result" => {
                let from = strip(&self.shallow(&item));
                let to = match &from {
                    Ty::Con(n, _) if n == "String" => Some(con("str")),
                    Ty::Con(n, args) if n == "Vec" && !is_slice(&from) => Some(slice_of(args[0].clone())),
                    Ty::Con(n, _) if self.is_user(n) => self.deref_step(&from),
                    _ => None,
                };
                if to.is_some() {
                    if let (Some(to), Ty::Con(n, mut args)) = (to, self.shallow(&r)) {
                        args[0] = if name == "as_deref" { ref_to(to) } else { mut_to(to) };
                        return Ty::Con(n, args);
                    }
                }
            }
            "collect" => self.pending.push(Pending::Collect(r.clone(), item)),
            // `(Vec<_>, Vec<_>)`: both are the same collection, of what comes along.
            "partition" if owner == "Iter" => {
                if let Ty::Con(_, both) = &r {
                    self.pending.push(Pending::Extend(both[0].clone(), item));
                }
            }
            "into" => self.pending.push(Pending::Into(rt.clone(), r.clone())),
            "hasher" => {
                if let Ty::Con(_, a) = self.res[&e.id].recv.clone() {
                    let last = a.get(if owner == "HashMap" { 2 } else { 1 }).cloned();
                    return ref_to(last.unwrap_or(con("std::RandomState")));
                }
            }
            "try_into" => {
                // `v[1..5]` is a slice, and only its borrow can be converted.
                let slice = match &recv.kind {
                    ExprKind::Index(_, _) => is_con(&self.shallow(&rt), "Vec"),
                    _ => false,
                };
                return self.try_result(if slice { ref_to(rt.clone()) } else { rt.clone() }, &r);
            }
            "sum" | "product" => self.pending.push(Pending::Total(r.clone(), item, if name == "sum" { "Sum" } else { "Product" })),
            "parse" => {
                if let Ty::Con(_, a) = &r {
                    let err = self.fresh();
                    self.pending.push(Pending::Parse(a[0].clone(), err.clone()));
                    return Ty::Con("Result".to_string(), vec![a[0].clone(), err]);
                }
            }
            // `slice::Iter<T>` is an Iter of `&T`, and what is left of it is a `&[T]`.
            "as_slice" | "into_slice" if owner == "Iter" => match self.shallow(&item) {
                Ty::Ref(x) => return ref_to(slice_of(*x)),
                Ty::RefMut(x) => return if name == "as_slice" { ref_to(slice_of(*x)) } else { mut_to(slice_of(*x)) },
                _ => {}
            },
            // A copy of a T is a T.
            "clone" if args.is_empty() => {
                let mut of = self.tagged(&rt);
                if let (Ty::Ref(x), true) = (&of, self.full(&of) != self.full(&r)) {
                    of = self.tagged(x);
                }
                if let (Ty::Tag(n, _), true) = (&of, self.full(&of) == self.full(&r)) {
                    return Ty::Tag(n.clone(), Box::new(r));
                }
            }
            "as_ref" if owner == "Any" && is_con(&strip(&self.shallow(&rt)), "Iter") => {
                // What is left of a list, as with `as_slice`.
                let item = match self.item_of(&strip(&self.shallow(&rt))).map(|t| self.shallow(&t)) {
                    Some(Ty::Ref(x) | Ty::RefMut(x)) => *x,
                    Some(x) => x,
                    None => self.fresh(),
                };
                return ref_to(slice_of(item));
            }
            "borrow" | "borrow_mut" if owner == "Any" && target.is_some() => {
                let to = target.unwrap_or_else(unit);
                return if name == "borrow" { ref_to(to) } else { mut_to(to) };
            }
            "as_ref" if owner == "Any" => {
                if let Some((_, inner)) = self.pointed_at(&rt) {
                    return ref_to(inner);
                }
                if let Some(to) = target {
                    return ref_to(to);
                }
                let mut t = self.full(&rt);
                while let Some(next) = self.deref_step(&t) {
                    t = self.full(&next);
                }
                if ["str", "String", "Vec", "Array"].contains(&con_name(&t).as_str()) || !native(&con_name(&t)).is_empty() {
                    let to = self.fresh();
                    self.pending.push(Pending::AsRef(to.clone(), t));
                    return ref_to(to);
                }
            }
            "read" if owner == "PtrTo" => return self.deref_step(&rt).unwrap(),
            "cloned" | "copied" => {
                let x = match self.shallow(&item) {
                    Ty::Ref(x) | Ty::RefMut(x) => *x,
                    other => other,
                };
                return match &r {
                    Ty::Con(_, a) if owner == "Result" => Ty::Con(owner, vec![x, a[1].clone()]),
                    _ => con1(&owner, x),
                };
            }
            "flatten" => {
                if owner == "Option" || owner == "Result" {
                    return self.shallow(&item);
                }
                return match self.item_of(&item) {
                    Some(i) => con1("Iter", i),
                    None => die(e.line, "cannot tell what `.flatten()` flattens"),
                };
            }
            "transpose" => {
                // Option<Result<T, E>> <-> Result<Option<T>, E>
                if let Ty::Var(_) = self.shallow(&item) {
                    let (x, err) = (self.fresh(), self.fresh());
                    self.unify(&item, &if owner == "Option" { Ty::Con("Result".to_string(), vec![x, err]) } else { con1("Option", x) });
                }
                if let Ty::Con(_, a) = self.shallow(&item) {
                    if owner == "Option" {
                        return Ty::Con("Result".to_string(), vec![con1("Option", a[0].clone()), a[1].clone()]);
                    }
                    if let Ty::Con(_, outer) = self.shallow(&rt) {
                        return con1("Option", Ty::Con("Result".to_string(), vec![a[0].clone(), outer[1].clone()]));
                    }
                }
            }
            "unzip" if owner == "Iter" => {
                if let (Ty::Con(_, a), Ty::Con(_, b)) = (self.shallow(&item), &r) {
                    self.pending.push(Pending::Extend(b[0].clone(), a[0].clone()));
                    self.pending.push(Pending::Extend(b[1].clone(), a[1].clone()));
                }
            }
            "concat" | "join" | "connect" if owner == "Vec" => {
                let out = self.fresh();
                self.pending.push(Pending::Join(item, out.clone()));
                self.solve_pending();
                return out;
            }
            _ => {}
        }
        r
    }

    // Is `r`, the result of this library call, an iterator that owns nothing worth dropping?
    fn borrows_only(&self, res: &Res, name: &str, args: &Vec<Expr>, r: &Ty) -> bool {
        let item = match self.shallow(r) {
            Ty::Con(n, a) if n == "Iter" && a.len() == 1 => a[0].clone(),
            _ => return false,
        };
        let is_free = |t: &Ty| match self.shallow(t) {
            Ty::Con(n, a) if n == "Iter" => a.len() > 1 && is_con(&a[1], "borrowed"),
            t if is_range(&t) => true,
            other => self.is_copy(&other) || is_con(&strip(&other), "str"),
        };
        if name == "splice" {
            return false; // dropping it is what does the work
        }
        let small = is_free(&item);
        let from = self.shallow(&res.recv);
        let source = match self.sigs[res.callee.sig].self_kind {
            _ if is_con(&from, "Iter") => is_free(&from) || res.to_iter && is_range(&self.shallow(&res.chain[res.chain.len() - 1])),
            SelfKind::Shared => true,
            _ => small,
        };
        let holds = ["peekable", "flatten", "flat_map", "extract_if", "splice"].contains(&name);
        source && (small || !holds) && args.iter().all(|a| match &a.kind {
            ExprKind::Closure(_, _, is_move) => {
                let inner = match self.shallow(&self.types[a.id]) {
                    Ty::Fn(_, r) => self.shallow(&r),
                    other => other,
                };
                !*is_move && !(is_con(&inner, "Iter") && !is_free(&inner))
            }
            ExprKind::Path(p) if p.segs.len() > 1 || self.local(&p.segs[0]).is_none() => true,
            _ => is_free(&self.types[a.id]),
        })
    }
}

// Every parameter as `_`.
fn blank_params(t: &Ty) -> Ty {
    match t {
        Ty::Param(_) => con("_"),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(|a| blank_params(a)).collect()),
        Ty::Ref(x) => ref_to(blank_params(x)),
        Ty::RefMut(x) => mut_to(blank_params(x)),
        other => other.clone(),
    }
}

// The trait that is meant where Rust itself calls a method, as `==` calls `eq`.
fn std_trait_with(name: &str) -> &'static str {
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

fn strip_tag(tag: &str) -> String {
    tag.trim_start_matches("&mut ").trim_start_matches('&').to_string()
}

// Does it still mention a type parameter?
pub fn const_types(generics: &[Generic]) -> HashMap<String, Ty> {
    generics.iter().filter_map(|g| g.const_ty.as_ref().map(|t| (g.name.clone(), t.clone()))).collect()
}

pub fn has_open(t: &Ty) -> bool {
    match t {
        Ty::Param(_) | Ty::Proj(_, _, _) => true,
        Ty::Con(n, args) => n.starts_with("#?") || args.iter().any(|a| has_open(a)),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => has_open(x),
        Ty::Fn(args, r) => args.iter().any(|a| has_open(a)) || has_open(r),
        Ty::Var(_) => false,
    }
}

fn mentions_gat(t: &Ty) -> bool {
    match t {
        Ty::Con(n, args) => n == "gat~" || args.iter().any(|a| mentions_gat(a)),
        Ty::Proj(x, _, _) | Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => mentions_gat(x),
        Ty::Fn(args, r) => args.iter().any(|a| mentions_gat(a)) || mentions_gat(r),
        _ => false,
    }
}

fn has_proj(t: &Ty) -> bool {
    match t {
        Ty::Proj(_, _, _) => true,
        Ty::Con(_, args) => args.iter().any(has_proj),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => has_proj(x),
        Ty::Fn(ps, r) => ps.iter().any(has_proj) || has_proj(r),
        _ => false,
    }
}

fn has_param(t: &Ty) -> bool {
    match t {
        Ty::Param(n) => n != "!",
        Ty::Con(_, args) => args.iter().any(|a| has_param(a)),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) | Ty::Proj(x, _, _) => has_param(x),
        Ty::Fn(args, r) => args.iter().any(|a| has_param(a)) || has_param(r),
        Ty::Var(_) => false,
    }
}

pub fn has_blank(t: &Ty) -> bool {
    match t {
        Ty::Con(n, args) => n == "_" || args.iter().any(|a| has_blank(a)),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => has_blank(x),
        _ => false,
    }
}

pub fn has_var(t: &Ty) -> bool {
    match t {
        Ty::Var(_) | Ty::Proj(_, _, _) | Ty::Param(_) => true,
        Ty::Con(_, args) => args.iter().any(|a| has_var(a)),
        Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => has_var(x),
        Ty::Fn(args, r) => args.iter().any(|a| has_var(a)) || has_var(r),
    }
}

fn is_user_side(cx: &Cx, t: &Ty) -> bool {
    cx.is_user(&con_name(t))
}

fn array_ty(elem: Ty, n: usize, is_vec: bool) -> Ty {
    if is_vec {
        return con1("Vec", elem);
    }
    Ty::Con("Array".to_string(), vec![elem, con(&format!("#{}", n))])
}

pub fn parse_error(target: &str) -> &str {
    match target {
        "f64" | "f32" => "ParseFloatError",
        "bool" => "ParseBoolError",
        "char" => "ParseCharError",
        "String" => "Infallible",
        _ => "ParseIntError",
    }
}

pub fn subst(t: &Ty, map: &HashMap<String, Ty>) -> Ty {
    match t {
        Ty::Param(n) => match map.get(n) {
            Some(r) => r.clone(),
            None => t.clone(),
        },
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(|a| subst(a, map)).collect()),
        Ty::Ref(inner) => ref_to(subst(inner, map)),
        Ty::RefMut(inner) => mut_to(subst(inner, map)),
        Ty::Fn(args, ret) => Ty::Fn(args.iter().map(|a| subst(a, map)).collect(), Box::new(subst(ret, map))),
        Ty::Proj(b, n, of) => Ty::Proj(Box::new(subst(b, map)), n.clone(), of.as_ref().map(|t| Box::new(subst(t, map)))),
        Ty::Tag(n, x) => Ty::Tag(n.clone(), Box::new(subst(x, map))),
        Ty::Var(_) => t.clone(),
    }
}

pub fn subst_con(t: &Ty, map: &HashMap<String, Ty>) -> Ty {
    match t {
        Ty::Con(n, args) => match map.get(n) {
            Some(r) => r.clone(),
            None => Ty::Con(n.clone(), args.iter().map(|a| subst_con(a, map)).collect()),
        },
        Ty::Ref(inner) => ref_to(subst_con(inner, map)),
        Ty::RefMut(inner) => mut_to(subst_con(inner, map)),
        Ty::Fn(args, ret) => Ty::Fn(args.iter().map(|a| subst_con(a, map)).collect(), Box::new(subst_con(ret, map))),
        Ty::Proj(b, n, of) => Ty::Proj(Box::new(subst_con(b, map)), n.clone(), of.as_ref().map(|t| Box::new(subst_con(t, map)))),
        other => other.clone(),
    }
}

// A type, written the way its author would.
pub fn show(t: &Ty) -> String {
    match t {
        Ty::Con(n, args) => {
            let parts: Vec<String> = args.iter().map(|a| show(a)).collect();
            if n == "tuple" {
                return format!("({})", parts.join(", "));
            }
            if n == "*ptr" {
                return format!("*mut {}", parts[0]);
            }
            if is_slice(t) {
                return format!("[{}]", parts[0]);
            }
            if n == "dynfn" {
                return format!("dyn {}", parts[0]);
            }
            if n.starts_with('#') {
                return n[1..].to_string();
            }
            if is_slice(t) {
                return format!("[{}]", parts[0]);
            }
            if parts.is_empty() { n.clone() } else { format!("{}<{}>", n, parts.join(", ")) }
        }
        Ty::Ref(t) => format!("&{}", show(t)),
        Ty::RefMut(t) => format!("&mut {}", show(t)),
        Ty::Fn(args, r) => {
            let parts: Vec<String> = args.iter().map(|a| show(a)).collect();
            format!("fn({}) -> {}", parts.join(", "), show(r))
        }
        Ty::Param(n) => n.clone(),
        Ty::Var(_) => "_".to_string(),
        Ty::Proj(b, n, _) => format!("<{}>::{}", show(b), n),
        Ty::Tag(_, x) => show(x),
    }
}

fn last_of(p: &Path) -> &String {
    &p.canon[p.canon.len() - 1]
}

// The A of `Iterator<Item = A>`.
fn b_item(b: &Ty) -> Option<Ty> {
    match b {
        Ty::Con(n, a) if ["Iterator", "DoubleEndedIterator", "ExactSizeIterator"].contains(&n.as_str()) && a.len() == 1 => Some(a[0].clone()),
        _ => None,
    }
}

// The traits of std::io. What has them holds bytes: `Vec<_>` does, if it is written to.
fn moves_bytes(tr: &str) -> bool {
    ["std::Write", "std::Read", "std::BufRead", "std::Seek"].contains(&tr)
}
