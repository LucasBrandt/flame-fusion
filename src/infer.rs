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
mod constants;
pub use constants::*;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::codegen::{float_const, float_limit};
use crate::names::{int_bits, int_fits, is_raw, is_signed};
use crate::library::{is_lib, is_lib_line, native};
use crate::layout::Layout;
use crate::lifetimes::{foreign, is_life, is_settled_object, left_out, rename, settle, with_all_lives, without_lives};
use crate::modules::Modules;
use crate::parser::{by_name, is_binding};
use crate::prelude::Missing;
use crate::select::{bounds_in, param_key, std_assoc};
use crate::typename::Lasting;
pub use crate::types::*;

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
    pub boxed: bool, // `self: Box<Self>`, which has no `recv`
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
    pub asked: Vec<Ty>, // what those are this time, if the type alone does not say it: `impl<T> Kernel<T> for Add`
    pub self_ty: Ty,
    pub bounds: Vec<Generic>,
    pub in_trait: bool, // a default
}

impl ConstAt {
    // For which arguments of its trait it is, to tell it from the others of that type.
    pub fn for_whom(&self) -> String {
        (if self.in_trait { &self.trait_args } else { &self.asked }).iter().map(|a| format!("|{}", show(a))).collect()
    }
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

#[derive(Clone, Debug)]
enum Pending {
    Collect(Ty, Ty),
    Extend(Ty, Ty), // what `unzip` and `partition` fill, and with what
    Filled(Vec<Ty>, Vec<Ty>), // what a list or map with items of open type is extended by: one, or a key and a value
    Parse(Ty, Ty),
    Item(Ty, Ty),
    Assoc(Ty, String, Option<Box<Ty>>, Ty),
    AsRef(Ty, Ty),
    Compared(Ty, Ty, usize, String), // `a == b` with one of them open: which expression that is, and the operator
    Operated(Ty, Ty, Ty, [usize; 3], String), // `5i64 - q`, whose q nobody knows yet, and an impl for `i64 - Mine`: what comes out, the ids of the whole and of q, and the line
    Into(Ty, Ty),
    TryInto(Ty, Ty, Ty),
    Join(Ty, Ty, Ty), // of these, with this, comes to
    CowFrom(Ty, Ty), // `Cow::from(x)`: the types of x and of what the Cow borrows
    Total(Ty, Ty, &'static str), // what a sum or product comes to, of these items
    Bound(Ty, Ty), // what was passed for a type parameter, and a trait it needs
    Try(Ty, Ty, Ty, usize), // `x?`: the type of x, what is left of it, what is returned, and the line
    Spelled(Rc<Expr>, Ty, bool), // `let f = IntoIterator::into_iter;`: the path as a closure, once it is known what is called with it, and what comes out if that matters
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
    choosy: HashSet<String>, // traits of std's that the program has for some kinds of a type of its own: `impl Copy for Maybe<u8>`
    heads: HashMap<String, HashSet<String>>, // the heads of the program's own among them
    pub traits: HashMap<String, TraitDef>,
    pub trait_methods: HashMap<String, Vec<String>>, // method name -> user traits declaring it
    pub structs: HashMap<String, StructDef>,
    pub enums: HashMap<String, EnumDef>,
    pub aliases: HashMap<String, AliasDef>,
    pub consts: HashMap<String, Ty>,
    pub const_vals: HashMap<String, Expr>,
    pub indexed: HashSet<usize>, // places that a method call stands for: `x.index(i)`
    wanted: Option<Ty>, // what the call of the path being resolved is to give
    hoped: Option<(Ty, Ty)>, // what the method being called gives, and what is wanted of it
    passed: Option<usize>, // how many arguments the path being resolved is called with
    pub derefs: HashMap<usize, Expr>, // `x.deref()` that is `&*x`: the place
    pub once: HashSet<usize>, // calls that use up the closure
    pub pinned: HashSet<usize>,
    pub editions: HashMap<usize, usize>,
    pub new_tails: HashSet<usize>,
    pub spelled: HashMap<usize, Rc<Expr>>, // functions as values, as the closures they are taken for
    pat_gens: HashMap<usize, Vec<Ty>>,
    pub closure_rets: HashMap<usize, Ty>,
    pub reading: bool, // signatures, that is
    pub gave_up: std::cell::Cell<bool>,
    async_closures: HashSet<usize>, // the futures of async closures: what gives them to an `F: Fn() -> T` is another function, `call_once`
    direct: bool, // a closure is being passed right where it is written
    pub spending: HashSet<usize>, // of those, the ones that can be had only once anyway
    pub not_written: HashSet<usize>, // closures that stand for a function: nobody but us knows them
    pub depths: HashMap<usize, usize>, // see `note_depths`
    pub body_paths: HashMap<usize, Option<String>>, // what rustc calls them, for `type_name`; None if nobody knows
    bodies: HashMap<String, usize>, // the functions checked so far, with their type arguments, numbered; only in low mode
    here: usize, // and the one at hand
    pub closure_parts: HashMap<String, Result<Vec<Ty>, String>>, // what each closure holds, by the name in its type
    // Every std iterator is one type, `Iter<Item>`. Only if the program has the same trait for several of them, as in
    // `impl Tr for Peekable<I>` and `impl Tr for Chars<'_>`, does it matter which one it is, and then a third argument says so.
    pub iter_kinds: bool,
    pub shots: bool, // and has one item at most, `one_at_most`: then `flat_map` goes another way
    pub choosing: HashSet<String>, // the methods, as `Yes.is`, and their traits, whose turn it is only if a bound holds: see `chosen_by`
    pub deciding: Cell<bool>, // is that being asked?
    pub inferred: usize, // how many bodies `types` and `bind` have been cleared for
    pub asks_caller: bool, // is there a function that asks who calls it, by #[track_caller]?
    pub lazy: std::cell::Cell<(bool, bool)>, // some type is a LazyCell, a LazyLock: here they are the same
    too_soon: RefCell<HashSet<String>>, // the constants named by types that could not be worked out while reading
    pub const_fns: HashMap<String, Rc<FnDef>>, // for the lengths of arrays
    pub lengths: Vec<Expr>,
    pub unsaid_in: RefCell<Vec<Wanted>>, // see infer/constants.rs
    unsaid_at: usize, // which of them is being looked into
    pub noting: Cell<bool>, // are more of them being looked for?
    pub own_from: usize, // the first signature that is not std.rsi's
    pub said: HashMap<String, HashMap<usize, Callee>>, // by the bodies wanted: what is called in there, by expression
    pub fmt_scopes: HashMap<usize, Vec<String>>,
    pub macro_since: HashMap<usize, usize>,
    of_std: HashMap<usize, &'static str>,
    called_on: HashMap<usize, Ty>,
    trait_blocks: HashMap<usize, usize>,
    hides: RefCell<String>, // the type whose own methods the receiver at hand does not have: all that is known of it is `T: Clone`
    only_named: RefCell<String>, // `<A as Clone>::clone(&a)`: the trait that all methods of the program have to be of while that is looked up
    only_of: Cell<&'static str>, // the trait that the method being looked at has to be of, if the program says so
    asked_at: Cell<usize>, // the method call or path being looked at, whose block says which traits count; 0 if it is none
    pub held: RefCell<HashSet<String>>, // variables that a macro still means after another took their name
    pub homes: crate::typename::Homes,
    fmt_bounds: Vec<(Ty, String)>, // `T: Display` in the function at hand
    pub low: bool, // see `peel`
    pub any_memory: bool, // see `Program`
    pub asked: bool, // see src/heap.rs
    pub holds_boxes: bool, // see `is_kept`
    pub fine: bool, // `is_fine`, for those who ask often
    pub tells: bool, // FLAME_FUSION_UNSETTLED=1
    named: HashMap<String, usize>, // how many methods of the program have this name
    after_std: HashSet<String>, // methods of the program's types themselves that take more than a `&self`, and std has one of that name for everybody's types
    for_any: HashSet<String>, // the methods that some `impl<T> Tr for T` has
    for_pins: HashSet<String>, // those that an `impl Tr for Pin<P>` has, unless it leaves them to what is pinned
    pub pinned_traits: HashSet<String>, // the traits with such an impl
    for_boxed_pins: HashSet<String>, // and those of whatever is there for a `Pin<Box<T>>`
    assoc_of: HashMap<String, String>, // what the impls say their associated types are
    pub mixed_fns: Vec<String>, // functions that share a variable with others, by the names in their types
    seen_to: Cell<bool>, // see `lower_plainly`
    binders: Cell<usize>, // how many function types and trait objects `lower_in` is inside of, if somebody wants to know their lifetimes
    lenient: Cell<bool>, // an impl for Box<T> will do for a T
    std_names: RefCell<HashMap<String, bool>>, // is there one of this name in std.rsi?
    contested: Cell<bool>, // the program has a trait with a method called like the one of std's that is looked for
    std_first: Cell<bool>, // and rustc would find std's
    pub sealed: Cell<bool>, // of a type parameter of the function at hand, nothing counts but what is promised of it
    pub const_tys: HashMap<String, Ty>, // of the const parameters in `env`
    pub promising: Cell<bool>, // see promises
    tagging: Cell<usize>, // how many projections inside the bounds of others `with_tag` is at
    pub user_types: HashSet<String>,
    pub std_traits: HashSet<String>,
    pub types: Vec<Ty>,
    pub expect: HashMap<usize, Ty>,
    pub res: HashMap<usize, Res>,
    pub calls: HashMap<usize, Callee>,
    pub renews: bool, // there is an `x = ..` in this function, or a `&raw x`
    pub slices: bool, // a pattern in this function is a `[a, ..]`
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
    holding: Cell<bool>, // it has got to a `Box<T>` or the like
    unsealed: Cell<bool>, // that did not lead to anything
    sealing: RefCell<Option<([String; 2], String)>>, // the T that a search has got to: what it is called (`key_of`) with its marks and without, and its tag. See `Cx::seal`
    pub vouched: RefCell<HashSet<String>>, // those that `R: io::Read` promises for the receiver at hand, imported or not
    pub in_lib: bool,              // the function being checked is std's own
    pub names: Rc<Modules>,
    scope_of: Within,               // of the function being checked
    trait_of: String,               // the trait whose impl it is in, or whose default: that is in scope there
    done: HashSet<usize>,           // arguments of which everything is known before it is known what is wanted
    dotted: Cell<bool>,             // `x.name()` is being looked up, and not `T::name`
    strict: Cell<bool>,             // only the traits that are in scope there have methods
    scopes: RefCell<HashMap<Within, Rc<HashSet<String>>>>,
    bind: Vec<Option<Ty>>,
    kinds: Vec<char>,
    locals: Vec<Local>,
    looped: Vec<(Ty, usize)>, // what a `for` goes over before its type is known, and the line
    froms: Vec<(usize, Vec<usize>, Ty)>, // see `number_froms`: the path, the impls, the number
    objects: Vec<(usize, Ty)>, // variables that something is to become a trait object of, and which: see `unify_as`
    unsized_vars: Vec<Ty>, // those that may be a trait object themselves: the T of a `Box<T>` that `Box::from` makes
    as_object: bool, // is what is being unified one thing becoming another?
    turned: Vec<(usize, Vec<usize>, Ty, Ty)>, // calls of `into` that several impls of the program could be: the call, the impls, on what, what it gives
    casts: Vec<(Ty, Ty)>, // what `p as *const _` leads from and to
    tries: Vec<(Ty, Ty)>, // for every `?`, the error it meets and the one it returns
    pending: Vec<Pending>,
    pub given: HashMap<String, Vec<Ty>>, // the current function's bounds: see select.rs
    unsized_tags: HashSet<String>, // and which of its type parameters might be a `str`: `T: ?Sized`, and `Self` in a trait
    revealed: HashMap<String, Vec<Ty>>, // what functions that return an `impl Trait` return
    revealing: Vec<usize>,              // those being looked into
    reveals: Vec<String>,               // the same with their types
    circles: usize,                     // how often one of those was asked for
    circular: HashSet<usize>,           // the functions that call themselves, and return an `impl Trait`
    // Variables for a `!`, in low mode or if the program has an impl for that. A value of that type fits anywhere, but an `Option<!>` (true)
    // is nothing else.
    pub nevers: HashMap<usize, bool>,
    std_hashers: HashSet<usize>, // the variables for a hasher that some type did not name
    assumed: usize, // the line where numbers had to be what they usually are, before all was read
    pub opaque: HashMap<usize, String>, // the tags of `impl Trait`s nobody knows yet, by variable
    adopted: HashMap<String, HashMap<String, Ty>>, // see `adopt`
    projected: RefCell<HashMap<String, Option<Ty>>>, // answers of `project` that stay as they are
    projected_so_far: RefCell<HashMap<String, Option<Ty>>>, // and those that hold until the next variable gets a type
    proved_so_far: RefCell<HashMap<String, bool>>, // the same for `fits`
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
    pub worked_out: RefCell<HashMap<String, crate::consteval::Val>>, // what the associated constants of a type are
    scope: Vec<Generic>, // bounds in force while signatures are read
    want: Option<Ty>,
    rets: Vec<Ty>,
    loops: Vec<(String, Ty)>,
}

pub const FMT_TRAITS: [&str; 9] = ["Display", "Debug", "LowerHex", "UpperHex", "Binary", "Octal", "LowerExp", "UpperExp", "Pointer"];

impl ImplInfo {
    // For a type called `name`, or _ if that is not known yet.
    fn could_be(&self, name: &str) -> bool {
        self.head == name || self.head == "*" || name == "_"
    }
}

fn result_args(t: &Ty) -> Option<Vec<Ty>> {
    match t {
        Ty::Con(n, args) if n == "Result" => Some(args.clone()),
        _ => None,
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

pub fn op_trait(method: &str) -> &'static str {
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

impl Cx {
    // ---- functions ----

    fn clear(&mut self) {
        self.inferred += 1;
        self.dotted.set(false);
        self.done.clear();
        self.locals = Vec::new();
        self.bind = Vec::new();
        self.kinds = Vec::new();
        self.pending = Vec::new();
        self.tries = Vec::new();
        self.casts = Vec::new();
        self.looped = Vec::new();
        self.froms = Vec::new();
        self.turned = Vec::new();
        self.objects = Vec::new();
        self.unsized_vars = Vec::new();
        self.want = None;
        self.expect = HashMap::new();
        self.res = HashMap::new();
        self.calls = HashMap::new();
        self.meant = HashMap::new();
        self.slices = false;
        self.renews = false;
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
        self.assumed = 0;
        self.nevers = HashMap::new();
        self.std_hashers = HashSet::new();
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
            if let ExprKind::Closure(_, _, _) = &e.kind {
                found.push((format!("@c{}x{}", e.id, self.here), self.held_by(e)));
            }
        });
        if self.fine {
            let mut spending = Vec::new();
            self.note_depths(body);
            walk_block(body, &mut |e| {
                if let ExprKind::Closure(_, inner, _) = &e.kind {
                    if self.async_closures.contains(&inner.id) && self.captured(e).iter().any(|c| c.spent && !c.copy) {
                        spending.push(inner.id);
                    }
                }
            });
            self.spending.extend(spending);
        }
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
            if self.fine && !self.body_paths.contains_key(&self.here) {
                let path = self.path_of_fn(c, false);
                self.body_paths.insert(self.here, path);
            }
        }
        self.in_lib = is_lib_line(self.defs[c.sig].line);
        self.env = HashMap::new();
        for (g, t) in self.sigs[c.sig].generics.iter().zip(&c.args) {
            self.env.insert(g.clone(), if self.holds_boxes { as_box(t) } else { t.clone() });
        }
        self.env.insert("Self".to_string(), if self.holds_boxes { as_box(&c.self_ty) } else { c.self_ty.clone() });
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
                self.env.insert(g.clone(), Ty::Tag(g.clone(), Box::new(t)));
            }
        }
        let own = if sig.in_trait { Ty::Tag("Self".to_string(), Box::new(plain["Self"].clone())) } else { subst(&sig.self_ty, &self.env) };
        // Where the pattern says less than the type, keep the type.
        let same = untag(&own) == plain["Self"] || keep_own(&untag(&own)) == plain["Self"]; // (which has lost a `fnptr` on the way)
        self.env.insert("Self".to_string(), if same { own } else { plain["Self"].clone() });
        self.promise(&sig);
        if sig.in_trait && sig.generics.is_empty() {
            // `fn twice(&self) where Self: Clone` (With type parameters, `add_sig` has filed it under the last one.)
            for w in &Rc::clone(&self.defs[c.sig]).wheres {
                if let Ty::Con(_, w) = w {
                    if con_name(&w[0]) == "Self" || w[0] == Ty::Param("Self".to_string()) {
                        let bound = self.concrete(&self.lower(&w[1]));
                        self.given.entry("Self".to_string()).or_insert_with(Vec::new).push(bound);
                    }
                }
            }
        }
        let def = &self.defs[c.sig];
        if sig.user && !is_lib_line(def.line) {
            self.unsized_tags = sig.bounds.iter().filter(|g| g.maybe_unsized && !g.bounds.iter().any(|b| self.asks_sized(&con_name(b)))).map(|g| g.name.clone()).collect();
            let sized = sig.self_kind == SelfKind::Value && !sig.boxed && sig.recv.is_none() || def.needs_sized || self.asks_sized(&sig.trait_name);
            if sig.in_trait && !sized {
                self.unsized_tags.insert("Self".to_string());
            }
        }
    }

    // `trait Shape: Sized`, or `trait Shape: Clone`, which asks for as much.
    fn asks_sized(&self, trait_name: &str) -> bool {
        ["Sized", "Clone", "Copy", "Default", "From", "Into", "TryFrom", "TryInto", "FromStr", "FromIterator"].contains(&trait_name) && !self.own_trait(trait_name)
            || self.traits.get(trait_name).is_some_and(|t| t.supers.iter().any(|s| self.asks_sized(&con_name(s))))
    }

    fn untag_env(&mut self) {
        for t in self.env.values_mut() {
            *t = untag(t);
        }
        self.given = HashMap::new();
        self.unsized_tags.clear();
    }

    pub fn self_param(&self, c: &Callee) -> Ty {
        let s = &self.sigs[c.sig];
        match (&s.recv, s.self_kind) {
            (Some(t), _) => self.concrete(t),
            _ if s.boxed => con1("Box", self.own_type(c)),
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
                let ours = self.traits.contains_key(tr);
                if g.starts_with("impl#ret") && (ours || args.iter().any(is_binding)) {
                    let v = self.env[g].clone();
                    let plain = Ty::Con(tr.clone(), args.iter().filter(|a| !is_binding(a)).map(|a| self.concrete(a)).collect());
                    for a in args.iter().filter(|a| is_binding(a)) {
                        if let Ty::Con(n, x) = a {
                            let x = self.concrete(&x[0]);
                            self.pending.push(Pending::Assoc(untag(&v), n[1..].to_string(), Some(Box::new(plain.clone())), x));
                        }
                    }
                    if ours {
                        self.pending.push(Pending::Bound(untag(&v), plain));
                    }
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
            let t = (0..f.pins).fold(t, |t, _| con1("Pin", t));
            self.locals.push(Local { name: "self".to_string(), at: 0, ty: t });
        }
        for (p, t) in f.params.iter().zip(&s.params) {
            let t = self.concrete(t);
            let t = self.holes(&t);
            self.bind_pat(&p.pat, &t, RefKind::Move);
        }
        if let Some(p) = &f.rest {
            self.bind_pat(p, &con("std::VaList"), RefKind::Move);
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
        if self.circular.contains(&c.sig) {
            self.assumed = f.line; // what `reveal` has found out without knowing all has to be right
        }
        if let Some(b) = &f.body {
            let t = self.block(b, Some(ret.clone()));
            self.unify_as(&ret, &t);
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
        self.solve_turned(true);
        for (at, ids, arg) in std::mem::take(&mut self.froms) {
            let arg = self.full(&arg);
            if let (Some(id), Some(c)) = (ids.iter().find(|i| self.sigs[**i].params[0] == arg), self.calls.get_mut(&at)) {
                c.sig = *id;
            }
        }
        self.untag_env();
    }

    fn is_unsettled(&self, t: &Ty) -> bool {
        has_inside(t, &|x| match x {
            Ty::Var(v) => self.kinds[*v] == 'a' && !self.nevers.contains_key(v),
            Ty::Proj(_, _, _) | Ty::Param(_) => true,
            _ => false,
        })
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
    pub fn enter_const(&mut self, name: &str, env: &HashMap<String, Ty>, at: Option<&ConstAt>) {
        self.env = env.clone();
        if self.low {
            let mut given: Vec<String> = env.iter().map(|(k, t)| format!("{} {}", k, show(t))).collect();
            given.sort();
            self.number_body(format!("const {}{}", if self.fine { name } else { "" }, given.join(",")));
            if self.fine {
                self.body_paths.insert(self.here, self.homes.paths.get(name).cloned());
            }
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
            list.push((Ty::Param("Self".to_string()), Ty::Con(at.trait_name.clone(), at.bounds.iter().map(|g| Ty::Param(g.name.clone())).collect())));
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
            let more = ["String", "Vec", "Array", "Rc", "Cow", "std::OsString", "std::PathBuf", "std::CString"].contains(&con_name(&of).as_str()) || self.impls.contains_key("Borrow") && self.is_user(&con_name(&of)) && self.lookup_all(&of, "borrow").into_iter().any(|i| self.sigs[i].user && self.sigs[i].trait_name == "Borrow");
            if matches!(to, Ty::Var(_)) && !more && !is_own(&self.own(whole)) {
                self.unify(to, &of);
            }
            return !more || !matches!(to, Ty::Var(_));
        }
        if let ("AsRef" | "AsMut", Some(to)) = (name.as_str(), args.first()) {
            // `impl AsRef<[U]>`: of a list its items, of a text its bytes.
            let mut inner = strip(&of);
            while is_con(&inner, "Rc") || is_con(&inner, "Cow") {
                inner = strip(&payload(&inner)[0]);
            }
            if !self.is_user(&con_name(&inner)) {
                if let (Ty::Con(_, u), Ty::Con(n, x), true, false) = (to, &inner, is_slice(to) && has_var(&inner), has_var(to)) {
                    if (n == "Vec" || n == "Array") && matches!(&x[0], Ty::Var(_)) {
                        self.unify(&x[0], &u[0]); // `digest([])`
                    }
                }
                if let (Ty::Con(_, u), true) = (to, is_slice(to) && has_var(to)) {
                    let item = match con_name(&inner).as_str() {
                        "Vec" | "Array" => payload(&inner)[0].clone(),
                        "str" | "String" => con("u8"),
                        _ => return !matches!(inner, Ty::Var(_)),
                    };
                    self.unify(&u[0], &item);
                }
                return !matches!(inner, Ty::Var(_));
            }
        }
        // (Unless there is an `impl Into<Result<i64, Error>> for Value`, which goes by the rule for all traits.)
        let into = args.first().filter(|to| name == "Into" && (self.makes(&of, to) || self.impls_for(&of, &name, &args).is_empty()));
        if let Some(to) = into {
            // `impl From<usize> for Options` is what makes a usize `Into<Options>`.
            if !self.is_user(&con_name(to)) {
                // `impl Into<Vec<T>>`, given a list, has its items.
                if matches!(strip(&of), Ty::Var(v) if self.kinds[v] == 'a') {
                    return false;
                }
                if has_var(to) && self.makes(&of, to) {
                    return self.settled_by(&to.clone(), &con1("From", of));
                }
                let lists = |t: &Ty| ["Vec", "Array", "VecDeque"].contains(&con_name(t).as_str());
                if has_var(to) || has_var(&of) && lists(&of) && lists(to) {
                    self.solve_into(&of, to);
                }
                if let (true, true, false) = (is_con(&of, "Option") && has_var(&of), is_con(to, "Option"), has_var(to)) {
                    // `f(None)` for an `impl Into<Option<Id>>`
                    if !is_con(&payload(to)[0], "Option") {
                        self.unify(&of, to);
                    }
                }
                return true;
            }
            if con_name(to) == con_name(&of) && (has_var(to) || has_var(&of)) {
                // Everything is also `Into` itself.
                if self.impls_for(to, "From", &vec![of.clone()]).is_empty() {
                    self.unify(&of, to);
                }
                return true;
            }
            return self.settled_by(&to.clone(), &con1("From", of));
        }
        if !has_var(&of) && !args.iter().any(|a| has_var(a)) {
            return true;
        }
        let turned = args.first().filter(|to| name == "TryInto" && self.is_user(&con_name(to)) && self.impls_for(&of, &name, &args).is_empty());
        if let Some(to) = turned {
            // As for Into, but there are two traits that make it so.
            let from = vec![of.clone()];
            let ways = ["From", "TryFrom"].map(|way| self.impls_for(to, way, &from));
            let (all, more) = (ways[0].len(), ways[1].len());
            if all + more == 1 {
                self.adopt(&ways[more][0], to, to, if more == 0 { "From" } else { "TryFrom" }, &from);
            } else if all + more == 0 && con_name(to) == con_name(&of) {
                self.unify(&of, to);
            }
            return all + more < 2;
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
        if OPEN_TO_ALL.contains(&name.as_str()) || args.is_empty() && self.choosy.contains(&name) {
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
        // What `[T]` has, a Vec has not. If nothing else fits, this is what is in a Box that has the trait.
        let list = strip(&of);
        if found.iter().all(|i| other_list(&list, &i.self_ty)) && self.own_trait(&name) {
            let boxed = con1("Box", of.clone());
            let its: Vec<ImplInfo> = self.impls_for(&boxed, &name, &args).into_iter().filter(|i| is_own(&i.self_ty)).collect();
            if its.len() == 1 && has_var(&of) {
                self.adopt(&its[0], &con1("Box", whole.clone()), &boxed, &name, &args);
                return true;
            }
        }
        if found.len() > 1 {
            found.retain(|i| !other_list(&list, &i.self_ty));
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

    pub fn impls_for(&self, of: &Ty, name: &str, args: &Vec<Ty>) -> Vec<ImplInfo> {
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
        self.fill_as_given();
        self.compare_alike(None);
        if !self.casts.is_empty() {
            for (from, to) in std::mem::take(&mut self.casts) {
                if let Ty::Var(_) = self.raw(&to) {
                    self.unify(&from, &to);
                }
            }
            self.solve_pending();
        }
        // Numbers that nobody asked anything of are an i32 or f64, and that can settle more.
        let mut numbers: Vec<Ty> = self.pending.iter().filter_map(|p| match p {
            Pending::Assoc(of, _, _, _) if matches!(self.shallow(of), Ty::Var(v) if self.kinds[v] != 'a') => Some(of.clone()),
            _ => None,
        }).collect();
        for p in &self.pending {
            // `g(1)` or `1.g()`, where what comes out of g depends on what went in.
            if let Pending::Reveal(c, _, _) = p {
                self.numbers_in(&c.self_ty, &mut numbers);
                c.args.iter().for_each(|a| self.numbers_in(a, &mut numbers));
            }
        }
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
            // (Nor does `fmt::Result::Ok(())` say here what it would fail with.)
            if alike || matches!(self.shallow(&from), Ty::Var(_)) || matches!(self.shallow(&to), Ty::Var(_)) {
                self.unify(&from, &to);
            } else if has_var(&self.resolved(&from)) {
                // An `Err<_>` in a function that fails with an `Err<E>`.
                self.settled_by(&from, &con1("Into", to));
            }
        }
        if !self.pending.is_empty() {
            self.solve_pending();
            for p in std::mem::take(&mut self.pending) {
                match p {
                    Pending::Spelled(x, t, true) => self.solve(Pending::Spelled(x, t, false)),
                    p => self.pending.push(p),
                }
            }
            if let Some(Pending::Spelled(x, _, _)) = self.pending.iter().find(|p| matches!(p, Pending::Spelled(_, _, _))) {
                die(x.line, "cannot infer what this function is called with; add an annotation");
            }
        }
        self.assume_iters();
        if !self.objects.is_empty() {
            self.solve_objects();
            for (v, t) in std::mem::take(&mut self.objects) {
                self.unify(&Ty::Var(v), &t);
            }
            self.solve_pending();
        }
    }

    fn numbers_in(&self, t: &Ty, out: &mut Vec<Ty>) {
        match self.bare(t) {
            Ty::Var(v) if self.kinds[*v] != 'a' => out.push(Ty::Var(*v)),
            Ty::Con(_, args) => args.iter().for_each(|a| self.numbers_in(a, out)),
            Ty::Ref(x) | Ty::RefMut(x) | Ty::Tag(_, x) => self.numbers_in(x, out),
            Ty::Fn(args, ret) => {
                args.iter().for_each(|a| self.numbers_in(a, out));
                self.numbers_in(ret, out);
            }
            _ => {}
        }
    }

    // `sum += x.into()`: with an `X: Into<i64>` it is an i64, whatever else there is a From or an AddAssign for. rustc, too, asks
    // the bounds before the impls, and at once.
    fn into_as_bound(&mut self, from: &Ty, to: &Ty) {
        if let (Some(tag), Ty::Var(_)) = (self.tag_of(from), self.shallow(to)) {
            let mut said: Vec<Ty> = self.promises(&tag).into_iter().filter(|b| con_name(b) == "Into").collect();
            said.dedup();
            if let [Ty::Con(_, args)] = said.as_slice() {
                self.unify(to, &args[0]);
            }
        }
    }

    fn into_it(&mut self, from: &Ty, to: &Ty) {
        self.into_as_bound(from, to);
        self.pending.push(Pending::Into(from.clone(), to.clone()));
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

fn strip_tag(tag: &str) -> String {
    tag.trim_start_matches("&mut ").trim_start_matches('&').to_string()
}

// The const parameters among these, and what they are.
pub fn const_types(generics: &[Generic]) -> HashMap<String, Ty> {
    generics.iter().filter_map(|g| g.const_ty.as_ref().map(|t| (g.name.clone(), t.clone()))).collect()
}

fn is_user_side(cx: &Cx, t: &Ty) -> bool {
    cx.is_user(&con_name(t))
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
