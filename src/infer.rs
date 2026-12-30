// The type checker. Bodies are only ever checked with concrete types: a generic function is
// checked once per instantiation, so there are no type parameters left to reason about.
mod declare;
mod traits;
mod unify;
mod pending;
mod lookup;
mod check;
mod exprs;
mod calls;
mod methods;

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

use lookup::*;
use methods::*;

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
    tagging: Cell<usize>, // how many projections inside the bounds of others `with_tag` is at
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

// What the name of a type is besides a name. A mark around a type says something about it that only some programs have to
// know: `Con("Box", [T])` is a T for all others. Whoever looks through marks goes by this, and a new one is entered here.
#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    None,
    Code,   // how one came by something that can be called, which otherwise is a pointer to a function
    Quiet,  // changes nothing at all, not even how it lies in memory
    Own,    // a type of its own, which can have impls that the one inside does not
    Shared, // such a type as well; inside is what an Rc, or a Weak, has
}

pub fn mark_of(name: &str, args: &Vec<Ty>) -> Mark {
    if args.is_empty() {
        return Mark::None; // nearly all are, and a mark is around something
    }
    match name {
        "Box" | "AssertUnwindSafe" => Mark::Own,
        "Arc" | "ArcWeak" => Mark::Shared,
        "dynfn" | "fnptr" | "fnitem" | "closure" | "once" | "given" => Mark::Code,
        "Pin" | "also" => Mark::Quiet,
        _ => Mark::None,
    }
}

// What an Arc and its Weak are called where nobody can tell them from an Rc's.
fn unshared(name: &str) -> &str {
    match name {
        "Arc" => "Rc",
        "ArcWeak" => "Weak",
        _ => name,
    }
}

// Without its outermost mark, if it has one.
pub fn unmark(t: &Ty) -> Option<Ty> {
    let Ty::Con(n, args) = t else { return None };
    match mark_of(n, args) {
        Mark::None => None,
        Mark::Shared => Some(con1(unshared(n), args[0].clone())),
        _ => Some(args[0].clone()),
    }
}

// What all marks and tags are around, for a look. An Arc is still called that.
fn core(t: &Ty) -> &Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t,
        Ty::Con(n, args) => match mark_of(n, args) {
            Mark::None | Mark::Shared => t,
            _ => core(&args[0]),
        },
        Ty::Tag(_, x) => core(x),
        _ => t,
    }
}

// A copy of what `core` and `bare` lead to: here the Arc becomes an Rc.
fn plainly(t: &Ty) -> Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t.clone(),
        Ty::Con(n, args) => match mark_of(n, args) {
            Mark::Shared => con1(unshared(n), args[0].clone()),
            _ => t.clone(),
        },
        _ => t.clone(),
    }
}

// Without the marks that change nothing about how a type lies in memory.
pub fn unnamed(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if mark_of(n, args) == Mark::Quiet => unnamed(&args[0]),
        Ty::Con(n, args) => Ty::Con(n.clone(), args.iter().map(unnamed).collect()),
        Ty::Ref(x) => ref_to(unnamed(x)),
        Ty::RefMut(x) => mut_to(unnamed(x)),
        other => other.clone(),
    }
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

// Asked for all the time: these look first, and copy only what they return.
pub fn peel(t: &Ty) -> Ty {
    match t {
        Ty::Con(_, args) if args.is_empty() => t.clone(),
        _ => match core(t) {
            Ty::Ref(x) => ref_to(peel(x)),
            Ty::RefMut(x) => mut_to(peel(x)),
            other => plainly(other),
        },
    }
}

fn keep_own(t: &Ty) -> Ty {
    match t {
        Ty::Con(n, args) if matches!(mark_of(n, args), Mark::Code | Mark::Quiet) => keep_own(&args[0]),
        Ty::Ref(x) => ref_to(keep_own(x)),
        Ty::RefMut(x) => mut_to(keep_own(x)),
        Ty::Tag(_, x) => keep_own(x),
        _ => t.clone(),
    }
}

fn name_in(t: &Ty) -> &str {
    match t {
        Ty::Con(n, args) if args.is_empty() => n,
        Ty::Con(n, args) => match mark_of(n, args) {
            Mark::None => n,
            Mark::Shared => unshared(n),
            _ => name_in(&args[0]),
        },
        Ty::Param(n) => n,
        Ty::Ref(t) | Ty::RefMut(t) | Ty::Tag(_, t) => name_in(t),
        Ty::Fn(_, _) => "fn",
        Ty::Var(_) | Ty::Proj(_, _, _) => "_",
    }
}

// See ImplInfo::head.
fn head_of(t: &Ty) -> String {
    match core(t) {
        Ty::Param(n) if n != "Self" => "*".to_string(),
        Ty::Ref(t) | Ty::RefMut(t) => head_of(t),
        Ty::Var(_) | Ty::Proj(_, _, _) => "*".to_string(),
        other => name_in(other).to_string(),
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
    matches!(t, Ty::Con(n, args) if matches!(mark_of(n, args), Mark::Own | Mark::Shared))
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
    match core(t) {
        Ty::Con(n, args) => if args.is_empty() { n == name } else { unshared(n) == name },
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
        Ty::Con(n, args) if !matches!(mark_of(n, args), Mark::None | Mark::Shared) => strip(&args[0]),
        Ty::Tag(_, inner) if is_borrow(inner) => strip(inner),
        Ty::Ref(inner) | Ty::RefMut(inner) => strip(inner),
        _ => plainly(t),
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
        let mut found = self.impls_for(&of, &name, &args);
        if found.len() > 1 && is_con(&strip(&of), "Future") {
            // A future is written like a `dyn Future` here, so an impl for `Box<dyn Future<Output = T>>` fits as well as one
            // for `Box<F>`, and both say the same about T.
            found.retain(|i| !is_con(&strip(&i.self_ty), "Future"));
        }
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
                } else if n != "Iterator" && n != "IntoIterator" {
                    // `impl<T, F: Future<Output = T>> Tr<T> for Box<F>`
                    for x in a.iter() {
                        if let (Ty::Con(name, want), true) = (x, is_binding(x)) {
                            let (t, want) = (self.holes(&subst(&t, &map)), self.holes(&subst(&want[0], &map)));
                            self.pending.push(Pending::Assoc(t, name[1..].to_string(), None, want));
                        }
                    }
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
        Ty::Tag(n, inner) => Ty::Tag(n.clone(), Box::new(subst_con(inner, map))),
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
