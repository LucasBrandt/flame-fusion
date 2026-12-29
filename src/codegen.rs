// The function-at-a-time half of code generation: checked Rust in, Ruby text out.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::bounds::calm;
use crate::bounds::{covers, type_span, Known, Span};
use crate::facts::FORMATS;
use crate::infer::*;
use crate::memory::{unbox, Seen};
use crate::library::{is_lib, is_lib_line, is_plain, makers};
use crate::loud::Loud;
use crate::names::*;
use crate::options::last_call;
use crate::parser::int_value;
use crate::places::{call_at, own_place, plain, Sites};
use crate::typename::{full_name, unclear, unknown};
use crate::program::{ConstJob, Instance, TypeUse, VTable};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    InPlace, // a mutable Ruby object: `&mut x` is just `x`
    Value,   // immutable in Ruby: `&mut x` needs a cell
}

#[derive(Clone, Debug)]
struct Name {
    rust: String,
    ruby: String,
    is_mut: bool,
    at: usize, // the id of its pattern
    pinned: bool, // a pointer to it exists, so no later variable may share its name
}

#[derive(Clone, Debug, Default)]
struct Scope {
    names: Vec<Name>,
    places: Vec<String>, // variables holding pointers to these
    drops: Vec<String>, // owned variables to drop on the way out, in declaration order
}

#[derive(Clone, Debug)]
struct LoopCtx {
    label: String,
    throwing: bool,
    shares: bool, // `while` bodies reuse their variables on every pass; `each` blocks do not
}

#[derive(Default)]
pub struct Gen {
    pub cx: Cx,
    pub release: bool, // compiled with --unchecked
    pub unchecked: bool, // what that comes to in the crate at hand
    in_crate: bool, // is that one of the program's dependencies?
    pub known: Known, // see src/bounds.rs
    pub lent: HashSet<usize>, // arguments that need no copy, see src/copies.rs
    pub keepers: HashMap<usize, bool>,
    pub takers: HashMap<String, bool>, // is every method of the program by this name one that takes its `self`?
    pub readers: HashMap<usize, bool>,
    pub changed: Vec<usize>, // variables that were assigned to so far
    pub aborts: bool, // compiled with -C panic=abort
    written: HashSet<usize>, // expressions that something is changed through: if one goes through a Deref or Index of the program's, that is deref_mut or index_mut
    writing: bool,           // the step being generated is one of them
    borrowed_key: Option<(usize, String, String)>, // an argument that looks like the map's keys, the map, how they look like it
    ahead: Vec<String>,          // what a format string needs done before it
    settled: Vec<(usize, String)>, // format arguments that are in a variable by now
    pub test: bool,
    brittle: HashSet<String>, // types whose own Display or Debug may panic by accident, with a line half printed
    spawns: bool, // there are other threads
    interrupts: bool, // some Display or Debug prints, or panics on purpose: what is printed goes piece by piece, too
    streams: bool, // some formatting may fail or be watched, so `write!` has to go piece by piece
    fails: bool,   // the program makes a fmt::Error somewhere
    sinks: bool,   // the program has its own fmt::Write
    pub instances: Vec<Instance>,
    pub by_key: HashMap<String, usize>,
    pub on_cells: Vec<(usize, String, String)>, // methods for `&i32` as a place: which, the class of a bare number, its type
    pub queue: Vec<usize>,
    pub type_uses: Vec<TypeUse>,
    pub by_closure: HashMap<String, String>, // type arguments that name closures, and the same with nothing but `fn(..)`
    pub vtables: Vec<VTable>,
    pub vtable_keys: HashMap<String, usize>,
    pub trait_sigs: HashMap<String, Vec<usize>>,
    pub heads: Vec<String>, // by signature: see runtime_methods
    pub rnames: HashMap<String, Vec<usize>>,
    pub unnamed: HashMap<String, (usize, String, bool, bool)>, // see `tell_apart`: how many of these get names of their own, and what they share
    pub clashes: HashSet<String>,
    pub doubled: HashSet<String>, // traits that another one has twice as a supertrait, for different types
    pub core_traits: HashSet<String>,
    pub members: HashSet<String>, // every method and field name in the program
    pub split: HashSet<String>,
    pub places: HashMap<usize, (usize, usize)>,
    pub starts: HashMap<usize, (usize, usize)>,
    pub async_bodies: HashMap<(usize, usize), (usize, usize)>,
    pub polls: bool, // the program polls futures itself, and may do so too often
    pub sites: Sites,
    destructors: bool, // the program has a Drop of its own
    pub tracked: bool, // in a #[track_caller] function, panics come from where the call was
    pub def_at: (usize, usize), // where the function being generated is
    pub passed: HashMap<usize, usize>, // functions given to something generic over them, by expression: see note_passed
    pub items: HashSet<usize>, // functions in variables of their very own type: see note_items
    pub def_std: String, // or where in the real std, if it is std's and says so
    pub reports: HashMap<String, String>, // Termination::report, if main or a test returns something unusual
    pub used_types: HashSet<String>,
    pub foreign: HashSet<String>, // see Program: written out only if used
    pub globals: HashSet<String>,
    pub recursive: bool,
    pub asks_capacity: bool,
    pub huge: bool,  // the program has ways to come by numbers no collection has room for
    pub templates: HashMap<String, Order>, // see template_order
    pub modest: bool, // what the next `with_capacity` asks for is nothing special
    offered: Vec<usize>, // arguments to keep a hold of until the call has succeeded
    held: Vec<String>, // the variables they are in
    risky: HashSet<String>, // the program's functions that may panic, and "calm f" for all
    iters: HashMap<String, Expr>, // variables that hold iterators, and what made those
    splices: bool, // the program notices when a Splice asks for its items
    leaks: bool,   // what is lent may never come back: `mem::forget(v.drain(..))`
    pub whole_place: bool, // the place itself is wanted of the `Index` that comes next
    pub loud_order: bool, // some comparison does more than compare
    loud_orders: HashSet<String>,
    odd_eq: HashSet<String>, // types whose own `==` may not hold for one and the same value, or does more than compare
    audible: Loud,
    pub trees: bool,      // the program uses BTreeMap or BTreeSet
    pub clones: bool, // the program may clone an iterator
    catches: bool, // the program can go on after a panic
    pub leaps: bool, // the program skips items without looking at them
    filling: Option<Callee>, // whose template `fill` is working on
    pub crate_name: String,
    operands: HashSet<String>, // variables for arguments that wait until the others are there, too
    lends: bool, // the closure at hand is an async one, whose future uses what it captured
    eats: bool, // the closure just written uses up something it captured, so it can only be called once
    single_use: HashSet<String>, // variables with such a closure in them
    holds: bool, // the closure just written has variables of its own
    stateless: HashSet<String>, // variables with a closure that does not: a copy of it is as good as the closure
    caught_types: HashMap<String, Ty>,
    caught: HashMap<String, String>, // how to clone what the closure at hand captures
    pub boxes: HashMap<String, Vec<(Seen, usize)>>, // see box_seen
    pub casts_refs: bool,
    borrowing: bool, // a library method is about to be called on a place, which leaves Boxes where they are
    pub lending: bool, // a place is only wanted as a cell
    pub fn_count: usize,
    given: HashMap<String, usize>, // closures in variables that were moved, or copied, and by which expression
    own_order: HashSet<String>, // types with an Ord or PartialOrd of their own, not made from the other
    own_operators: HashSet<String>, // types that say what `<`, `<=`, `>` or `>=` mean themselves
    own_max: HashSet<String>,   // types with a `max`, `min` or `clamp` that is not made from `<`
    own_clone_from: HashSet<String>,
    own_ne: HashSet<String>,    // types that say what `!=` means themselves
    one_order: HashSet<String>, // types where one of the two uses the other
    pub stateful: bool, // some closure has variables of its own that change
    outside: usize, // how many scopes there are around the closure we are in
    pub reused: bool, // a closure is used after it was given away
    shared_enums: RefCell<HashSet<String>>, // types copied without a copy being made
    pub labels: RefCell<HashMap<String, Vec<String>>>, // the type arguments that were given each name
    poked: HashSet<String>,                 // types changed from the inside
    pub clones_code: bool, // something that may hold a closure is cloned
    pub tidies: bool, // some call throws away things to drop, and needs runtime/drops.rb
    pub sorts: bool, // some sort needs runtime/sort.rb
    asks_size: bool, // size_hint, or anything else that shows it
    pub const_deps: Vec<String>,
    pub const_done: HashMap<String, String>, // what each constant is called
    pub const_names: HashSet<String>,
    pub const_queue: Vec<ConstJob>,
    pub const_text: HashMap<String, (String, Vec<String>)>,
    pub type_names: HashMap<String, String>, // constants in Rust::T
    pub type_defs: Vec<String>,
    pub type_queue: Vec<Ty>,
    placed: HashSet<String>, // types whose references have an identity: ask is_known or has_placed
    pub wants_placed: HashSet<String>,
    pub asked: RefCell<HashMap<String, HashSet<usize>>>, // who was told that these are not known: see has_placed
    pub at: usize, // the function being written, or ELSEWHERE
    pub complete: bool, // and need not be compiled again
    fn_items: bool, // see `fn_item`
    same_fns: HashMap<String, usize>,
    compared_types: HashMap<String, Ty>,
    pub output: String,
    pub wants_low: bool, // this does something only programs with `cx.low` can
    pub statics: HashSet<String>,
    glue: usize,
    cloner: usize, // the same for `deep_dup` and `bit_dup`
    copier: usize,
    asks_error: bool, // some error's real type matters
    pub any_drop: bool, // something in this program notices when it is dropped
    counts: bool,   // reference counts are observable
    pub tracks: bool,   // there is anything at all to drop: guards count too
    drop_memo: HashMap<String, bool>,
    found_inside: RefCell<HashMap<String, bool>>, // answers of `inside`
    pub formatted: HashSet<String>, // what has been formatted as what, see `formats_as`
    code_memo: HashMap<String, bool>, // see holds_code
    listed: Option<(String, String)>, // the last `list.iter.map { .. }`, and `list.map { .. }`
    loud: HashSet<String>, // functions that may borrow a RefCell
    scopes: Vec<Scope>,
    taken: HashSet<String>,
    unique: bool,
    hashing: Vec<(String, bool)>, // the types being hashed, and whether they turned up inside themselves
    prologue: Vec<String>, // bindings a pattern cannot express, run before the arm
    takes: Vec<String>,    // fields a pattern moved out of, cleared before the arm
    keep_whole: bool,
    lasting: HashSet<String>, // temporaries that live as long as a variable
    open_tail: bool, // see open_block
    in_matches: bool, // in `matches!(..)`, where nothing comes after the test
    chained: bool, // in `if let .. && ..`, where what a pattern took may be given up again
    extended: HashMap<usize, usize>, // see extend_temps; and which scope they belong to
    temps: Vec<String>, // temporaries to drop at the end of the current statement
    quiet: bool,        // nothing in this statement can run into a RefCell borrow
    elide: bool,
    standing: usize,    // the expression that is a statement: nobody waits for its value
    live: bool, // the next `*p` is about to be changed
    flat: bool, // whoever gets the next format_args! only wants the text
    saw_return: bool,
    self_name: String,
    rets: Vec<Ty>,
    loops: Vec<LoopCtx>,
    temp_count: usize,
    ends_clean: bool,
    used: Vec<String>,
    whole: Vec<String>, // see taken_whole
    waiting: Option<(usize, String)>, // an argument, and the variable its receiver is in until then
    steady: HashSet<String>, // the texts of places that can be looked at twice
    moved: Vec<String>, // see moved_in
    outlived: bool, // the next block given to a call may be called after that has returned
    captured: HashMap<String, String>, // variables a closure takes only some fields of, and which
    pub line: usize, // for error messages
    under_ref: bool, // inside a `&pattern`, whose target cannot change meanwhile
    shapes: HashMap<String, String>, // see drop_parts
    same_names: bool, // alternatives of one pattern bind the same variables
}

fn has_binds(p: &Pat) -> bool {
    match &p.kind {
        PatKind::Bind(_, _, _, _) => true,
        PatKind::Tuple(ps) | PatKind::Slice(ps) | PatKind::Or(ps) => ps.iter().any(|p| has_binds(p)),
        PatKind::TupleStruct(_, ps) => ps.iter().any(|p| has_binds(p)),
        PatKind::Struct(_, fs) => fs.iter().any(|f| has_binds(&f.pat)),
        PatKind::Ref(p) => has_binds(p),
        _ => false,
    }
}

// Neither one function nor another: see Gen::has_placed.
pub const ELSEWHERE: usize = usize::MAX;

// Do these two mention the same functions and types, in the same order?
fn same_names(a: &str, b: &str) -> bool {
    let names = |s: &str| s.split(['\u{1}', '\u{3}']).skip(1).map(|x| x.split('\u{2}').next().unwrap_or_default().to_string()).collect::<Vec<String>>();
    names(a) == names(b)
}

// Does this `eq` say yes, for sure, when it gets the same value twice? Ruby does not ask then.
fn equals_itself(f: &FnDef) -> bool {
    let other = match f.params.first().map(|p| &p.pat.kind) {
        Some(PatKind::Bind(name, _, _, None)) => name.as_str(),
        _ => return false,
    };
    f.body.as_ref().is_some_and(|b| b.stmts.is_empty() && b.tail.as_ref().is_some_and(|e| holds_for_same(e, other)))
}

fn holds_for_same(e: &Expr, other: &str) -> bool {
    let twins = |a: &Expr, b: &Expr| mirrors(a, b, other) || mirrors(b, a, other);
    match &e.kind {
        ExprKind::Bool(yes) => *yes,
        ExprKind::Block(b) => b.stmts.is_empty() && b.tail.as_ref().is_some_and(|e| holds_for_same(e, other)),
        ExprKind::Binary(op, a, b) if op == "&&" => holds_for_same(a, other) && holds_for_same(b, other),
        ExprKind::Binary(op, a, b) if op == "==" => match (&a.kind, &b.kind) {
            (ExprKind::Method(x, m, _, args), ExprKind::Path(p)) if m == "cmp" && args.len() == 1 && p.segs[p.segs.len() - 1] == "Equal" => twins(x, &args[0]),
            _ => twins(a, b),
        },
        ExprKind::Method(a, m, _, args) if m == "eq" && args.len() == 1 => twins(a, &args[0]),
        ExprKind::Call(f, args) if args.len() == 2 => matches!(&f.kind, ExprKind::Path(p) if ["eq", "ptr_eq"].contains(&p.segs[p.segs.len() - 1].as_str())) && twins(&args[0], &args[1]),
        _ => false,
    }
}

// Is `b` what `a` is, with `other` for `self`?
fn mirrors(a: &Expr, b: &Expr, other: &str) -> bool {
    match (&a.kind, &b.kind) {
        (ExprKind::Path(p), ExprKind::Path(q)) => p.segs.len() == 1 && p.segs[0] == "self" && q.segs.len() == 1 && q.segs[0] == other,
        (ExprKind::Field(x, n), ExprKind::Field(y, m)) => n == m && mirrors(x, y, other),
        (ExprKind::Method(x, n, _, xs), ExprKind::Method(y, m, _, ys)) => n == m && xs.is_empty() && ys.is_empty() && mirrors(x, y, other),
        (ExprKind::Ref(_, x), ExprKind::Ref(_, y)) => mirrors(x, y, other),
        (ExprKind::Unary(o, x), ExprKind::Unary(p, y)) => o == p && mirrors(x, y, other),
        (ExprKind::Ref(_, x), _) => mirrors(x, b, other),
        (_, ExprKind::Ref(_, y)) => mirrors(a, y, other),
        _ => false,
    }
}

// Does it say `ref`?
fn binds_by_ref(p: &Pat) -> bool {
    match &p.kind {
        PatKind::Bind(_, _, by, sub) => *by != RefKind::Move || sub.as_ref().is_some_and(|s| binds_by_ref(s)),
        PatKind::Tuple(ps) | PatKind::Slice(ps) | PatKind::TupleStruct(_, ps) | PatKind::Or(ps) => ps.iter().any(binds_by_ref),
        PatKind::Struct(_, fs) => fs.iter().any(|f| binds_by_ref(&f.pat)),
        _ => false,
    }
}

fn walk_binds(p: &Pat, f: &mut dyn FnMut(&Pat, &str)) {
    match &p.kind {
        PatKind::Bind(name, _, _, sub) => {
            f(p, name);
            if let Some(s) = sub {
                walk_binds(s, f);
            }
        }
        PatKind::Tuple(ps) | PatKind::Slice(ps) | PatKind::TupleStruct(_, ps) => ps.iter().for_each(|p| walk_binds(p, f)),
        PatKind::Struct(_, fs) => fs.iter().for_each(|x| walk_binds(&x.pat, f)),
        PatKind::Or(ps) => walk_binds(&ps[0], f),
        PatKind::Ref(p) => walk_binds(p, f),
        _ => {}
    }
}

// Does it say `_` somewhere below the top?
fn has_wild(p: &Pat) -> bool {
    match &p.kind {
        PatKind::Tuple(ps) | PatKind::Slice(ps) | PatKind::Or(ps) | PatKind::TupleStruct(_, ps) => ps.iter().any(|p| matches!(p.kind, PatKind::Wild) || has_wild(p)),
        PatKind::Struct(_, fs) => fs.iter().any(|f| has_wild(&f.pat)),
        PatKind::Ref(p) => has_wild(p),
        _ => false,
    }
}

// `A(x) | B(x)` nested anywhere: every way to pick one alternative each time. If the pattern has any
// variables, Ruby does not allow `_` in alternatives either.
// `a | b | c`, one by one.
fn either(p: &Pat) -> Vec<&Pat> {
    match &p.kind {
        PatKind::Or(ps) => ps.iter().flat_map(either).collect(),
        _ => vec![p],
    }
}

fn spread(p: &Pat) -> Vec<Pat> {
    spread_in(p, has_binds(p))
}

fn spread_in(p: &Pat, binds: bool) -> Vec<Pat> {
    let spread = |p: &Pat| spread_in(p, binds);
    let with = |kind: PatKind| Pat { id: p.id, line: p.line, kind };
    let product = |ps: &Vec<Pat>| {
        let mut rows: Vec<Vec<Pat>> = vec![Vec::new()];
        for x in ps {
            let mut next = Vec::new();
            let alts = spread(x);
            for r in &rows {
                for alt in &alts {
                    let mut row = r.clone();
                    row.push(alt.clone());
                    next.push(row);
                }
            }
            rows = next;
        }
        rows
    };
    match &p.kind {
        PatKind::Bind(n, m, k, Some(x)) => spread(x).into_iter().map(|a| with(PatKind::Bind(n.clone(), *m, *k, Some(Box::new(a))))).collect(),
        PatKind::Or(alts) if has_binds(p) || binds && has_wild(p) => alts.iter().flat_map(|a| spread(a)).collect(),
        PatKind::Tuple(ps) => product(ps).into_iter().map(|r| with(PatKind::Tuple(r))).collect(),
        PatKind::Slice(ps) => product(ps).into_iter().map(|r| with(PatKind::Slice(r))).collect(),
        PatKind::TupleStruct(s, ps) => product(ps).into_iter().map(|r| with(PatKind::TupleStruct(s.clone(), r))).collect(),
        PatKind::Struct(s, fs) => {
            let pats: Vec<Pat> = fs.iter().map(|f| f.pat.clone()).collect();
            let mut out = Vec::new();
            for row in product(&pats) {
                let fields = fs.iter().zip(row).map(|(f, pat)| FieldPat { name: f.name.clone(), pat }).collect();
                out.push(with(PatKind::Struct(s.clone(), fields)));
            }
            out
        }
        PatKind::Ref(x) => spread(x).into_iter().map(|a| with(PatKind::Ref(Box::new(a)))).collect(),
        _ => vec![p.clone()],
    }
}

// Whether one value might fit two of these.
fn may_overlap(ps: &Vec<Pat>) -> bool {
    ps.iter().enumerate().any(|(i, a)| ps[..i].iter().any(|b| !apart(a, b)))
}

fn apart(a: &Pat, b: &Pat) -> bool {
    match (&a.kind, &b.kind) {
        (PatKind::Lit(x), PatKind::Lit(y)) => format!("{:?}", x.kind) != format!("{:?}", y.kind),
        (PatKind::Ref(x), PatKind::Ref(y)) => apart(x, y),
        (PatKind::Tuple(xs), PatKind::Tuple(ys)) | (PatKind::Slice(xs), PatKind::Slice(ys)) => xs.len() == ys.len() && xs.iter().zip(ys).any(|(x, y)| apart(x, y)),
        (PatKind::TupleStruct(m, xs), PatKind::TupleStruct(n, ys)) => m.last() != n.last() || xs.len() == ys.len() && xs.iter().zip(ys).any(|(x, y)| apart(x, y)),
        (PatKind::Path(x), PatKind::Path(y)) => x.segs.last() != y.segs.last(),
        (PatKind::Path(x), PatKind::TupleStruct(n, _) | PatKind::Struct(n, _)) | (PatKind::TupleStruct(n, _) | PatKind::Struct(n, _), PatKind::Path(x)) => x.segs.last() != n.last(),
        (PatKind::Struct(m, _), PatKind::Struct(n, _) | PatKind::TupleStruct(n, _)) | (PatKind::TupleStruct(m, _), PatKind::Struct(n, _)) => m.last() != n.last(),
        _ => false,
    }
}

fn is_comparison(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Binary(op, _, _) => ["==", "!=", "<", ">", "<=", ">="].contains(&op.as_str()),
        _ => false,
    }
}

// Does this leave the expression around it, other than by a panic?
fn jumps(e: &Expr) -> bool {
    let mut any = false;
    walk(e, &mut |x| any = any || matches!(&x.kind, ExprKind::Return(_) | ExprKind::Break(_, _) | ExprKind::Continue(_) | ExprKind::Try(_) | ExprKind::Await(_)));
    any
}

fn has_let(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Let(_, _) => true,
        ExprKind::Binary(op, a, b) if op == "&&" => has_let(a) || has_let(b),
        _ => false,
    }
}

pub fn payload(t: &Ty) -> Vec<Ty> {
    match peel(t) {
        Ty::Con(_, args) => args,
        _ => Vec::new(),
    }
}

// Is there a type with more of its own kind inside, as in a tree?
fn holds_itself(p: &Program) -> bool {
    fn words(t: &Ty, out: &mut HashSet<String>) {
        match t {
            Ty::Con(n, args) => {
                out.insert(n.clone());
                args.iter().for_each(|a| words(a, out));
            }
            Ty::Tag(_, x) => words(x, out),
            _ => {} // nothing derived goes through a reference more often than the program made one
        }
    }
    let mut holds: HashMap<String, HashSet<String>> = HashMap::new();
    for s in &p.structs {
        s.fields.iter().for_each(|f| words(&f.ty, holds.entry(s.name.clone()).or_default()));
    }
    for e in &p.enums {
        e.variants.iter().for_each(|v| v.fields.iter().for_each(|f| words(&f.ty, holds.entry(e.name.clone()).or_default())));
    }
    holds.keys().any(|start| {
        let mut todo = vec![start];
        let mut seen: HashSet<&String> = HashSet::new();
        while let Some(n) = todo.pop() {
            for m in holds.get(n).into_iter().flatten() {
                if m == start {
                    return true;
                }
                if holds.contains_key(m) && seen.insert(m) {
                    todo.push(m);
                }
            }
        }
        false
    })
}

const BORROWS: [&str; 6] = ["borrow", "borrow_mut", "try_borrow", "try_borrow_mut", "with_borrow", "with_borrow_mut"];

// A `size_hint` nobody notices being called: it only reads what is there. Anything else is called
// exactly when std would, which is when a collection makes room.
fn just_looks(b: &Block) -> bool {
    let mut plain = true;
    walk_block(b, &mut |e| match &e.kind {
        ExprKind::Path(p) => plain = plain && p.segs[p.segs.len() - 1] != "MAX",
        ExprKind::Field(_, _) | ExprKind::Tuple(_) | ExprKind::Int(_, _) | ExprKind::Block(_) => {}
        ExprKind::Call(f, _) => plain = plain && matches!(&f.kind, ExprKind::Path(p) if p.segs[p.segs.len() - 1] == "Some"),
        ExprKind::Method(x, m, _, _) => plain = plain && ["len", "size_hint"].contains(&m.as_str()) && !matches!(&x.kind, ExprKind::Path(p) if p.segs[0] == "self"),
        _ => plain = false,
    });
    plain
}

// Library functions that neither panic nor call anything the program wrote. One that is missing here
// only costs a variable: see Gen::guarded.
const CALM: [&str; 44] = [
    "new", "Some", "Ok", "Err", "from", "to_string", "to_owned", "clone", "len", "is_empty", "as_str", "as_ref", "as_mut", "iter", "iter_mut", "into_iter",
    "chars", "bytes", "trim", "into", "is_some", "is_none", "is_ok", "is_err", "unwrap_or", "ok", "err", "to_vec", "as_bytes", "as_slice", "push", "push_str",
    "push_back", "push_front", "pop", "get", "first", "last", "take", "min", "max", "keys", "values", "starts_with",
];

// Might evaluating this end in a panic, or leave the expression around it? `risky` are the program's
// own functions that may.
fn may_quit(e: &Expr, risky: &HashSet<String>) -> bool {
    let mut quits = false;
    walk(e, &mut |x| quits = quits || quits_here(x, risky));
    quits
}

fn quits_here(x: &Expr, risky: &HashSet<String>) -> bool {
    match &x.kind {
        ExprKind::Int(_, _) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_) | ExprKind::Path(_) => false,
        ExprKind::Field(_, _) => risky.contains("deref") || risky.contains("deref_mut"),
        ExprKind::Ref(_, _) | ExprKind::Cast(_, _) | ExprKind::Tuple(_) | ExprKind::Array(_, _) | ExprKind::Struct(_, _, _) => false,
        ExprKind::Closure(_, _, _) | ExprKind::Let(_, _) | ExprKind::Range(_, _, _) => false,
        // Things get dropped where these end.
        ExprKind::Block(_) | ExprKind::If(_, _, _) | ExprKind::Match(_, _) => risky.contains("drop"),
        ExprKind::Unary(op, a) => match op.as_str() {
            "-" => !matches!(&a.kind, ExprKind::Int(_, _) | ExprKind::Float(_)),
            "*" => risky.contains("deref") || risky.contains("deref_mut"),
            _ => risky.contains("not"),
        },
        ExprKind::Binary(op, _, _) => match op.as_str() {
            "+" | "-" | "*" | "/" | "%" | "<<" | ">>" => true,
            "==" | "!=" => risky.contains("eq") || risky.contains("ne"),
            "<" | "<=" | ">" | ">=" => ["partial_cmp", "cmp", "lt", "le", "gt", "ge"].iter().any(|m| risky.contains(*m)),
            "&" | "|" | "^" => ["bitand", "bitor", "bitxor"].iter().any(|m| risky.contains(*m)),
            _ => false,
        },
        ExprKind::Assign(op, _, _) => op != "=",
        ExprKind::Call(f, _) => match &f.kind {
            ExprKind::Path(p) => {
                let name = &p.canon[p.canon.len() - 1];
                if risky.contains(&format!("calm {}", name)) { risky.contains("drop") || risky.contains(name) } else { !CALM.contains(&name.as_str()) && !name.starts_with(|c: char| c.is_uppercase()) }
            }
            _ => true,
        },
        ExprKind::Method(_, name, _, _) => if risky.contains(&format!("calm {}", name)) { risky.contains("drop") || risky.contains(name) } else { !CALM.contains(&name.as_str()) },
        ExprKind::Format(pieces) => risky.contains("fmt") && pieces.iter().any(|p| p.arg.is_some()),
        ExprKind::Macro(name, _) => !["vec", "println", "print", "eprintln", "eprint", "format", "matches"].contains(&name.as_str()),
        _ => true,
    }
}

// Which of the program's functions may panic. The others are in there too, as calm ones.
fn find_risky(bodies: &[(&String, &Block, usize)]) -> HashSet<String> {
    let mut out: HashSet<String> = bodies.iter().filter(|(_, _, line)| !is_lib_line(*line)).map(|(name, _, _)| format!("calm {}", name)).collect();
    loop {
        let before = out.len();
        for (name, body, line) in bodies {
            if !is_lib_line(*line) && !out.contains(*name) {
                let mut quits = false;
                walk_block(body, &mut |x| quits = quits || quits_here(x, &out));
                if quits {
                    out.insert(name.to_string());
                }
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

// Items that are there already, or come out of a collection: nobody notices when they are asked for.
// Can it panic where nobody says `panic!`? By overflow, an index, an unwrap, a RefCell that is taken.
fn stumbles(b: &Block) -> bool {
    const METHODS: [&str; 26] = [
        "unwrap", "expect", "unwrap_err", "expect_err", "borrow", "borrow_mut", "lock", "pow", "abs", "sum", "product", "split_at", "split_at_mut", "remove", "swap", "swap_remove", "insert",
        "drain", "chunks", "chunks_exact", "windows", "step_by", "clamp", "copy_from_slice", "rem_euclid", "div_euclid",
    ];
    fn is_float(e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Float(_) => true,
            ExprKind::Cast(_, t) => ["f32", "f64"].contains(&con_name(t).as_str()),
            ExprKind::Unary(_, x) => is_float(x),
            ExprKind::Binary(_, a, b) => is_float(a) || is_float(b),
            _ => false,
        }
    }
    let mut found = false;
    walk_block(b, &mut |e| {
        found = found || match &e.kind {
            ExprKind::Index(_, _) => true,
            ExprKind::Binary(op, _, _) => ["+", "-", "*", "/", "%", "<<", ">>"].contains(&op.as_str()) && !is_float(e),
            ExprKind::Assign(op, _, x) => op != "=" && !is_float(x),
            ExprKind::Unary(op, x) => op == "-" && !matches!(&x.kind, ExprKind::Int(_, _)) && !is_float(x),
            ExprKind::Method(_, m, _, _) => METHODS.contains(&m.as_str()),
            ExprKind::Macro(m, _) => m.starts_with("assert"),
            _ => false,
        };
    });
    found
}

// The types that have a `fmt` of their own which stumbles, itself or in a function that it calls.
fn find_brittle(p: &Program, calls: &HashMap<String, HashSet<String>>, bodies: &Vec<(&String, &Block, usize)>) -> HashSet<String> {
    let mut chancy: HashSet<String> = bodies.iter().filter(|(n, b, line)| *n != "fmt" && !is_lib_line(*line) && stumbles(b)).map(|(n, _, _)| n.to_string()).collect();
    loop {
        let more: Vec<String> = calls.iter().filter(|(n, seen)| *n != "fmt" && !chancy.contains(*n) && seen.iter().any(|s| chancy.contains(s))).map(|(n, _)| n.clone()).collect();
        if more.is_empty() {
            break;
        }
        chancy.extend(more);
    }
    let mut out = HashSet::new();
    for im in p.impls.iter().filter(|im| !is_lib_line(im.line)) {
        for b in im.fns.iter().filter(|f| f.name == "fmt").filter_map(|f| f.body.as_ref()) {
            let mut risky = stumbles(b);
            walk_block(b, &mut |e| {
                risky = risky || match &e.kind {
                    ExprKind::Method(_, m, _, _) => chancy.contains(m),
                    ExprKind::Path(path) => chancy.contains(&path.canon[path.canon.len() - 1]),
                    _ => false,
                }
            });
            if risky {
                out.insert(con_name(&strip(&im.self_ty)));
            }
        }
    }
    if calls.iter().any(|(n, seen)| seen.contains("from_fn") && (chancy.contains(n) || n == "fmt")) {
        out.insert("FromFn".to_string());
    }
    out
}

fn is_still(items: &Expr) -> bool {
    match &items.kind {
        ExprKind::Array(_, _) | ExprKind::Macro(_, _) | ExprKind::Range(_, _, _) | ExprKind::Repeat(_, _, _) => true,
        ExprKind::Method(x, m, _, args) => ["iter", "into_iter", "cloned", "copied", "clone", "to_vec", "bytes", "chars", "rev", "drain"].contains(&m.as_str()) && args.iter().all(is_still) && (is_still(x) || matches!(&x.kind, ExprKind::Path(_) | ExprKind::Field(_, _)) && m != "cloned" && m != "copied" && m != "rev"),
        ExprKind::Str(_) => true,
        ExprKind::Path(_) | ExprKind::Field(_, _) => false, // who knows
        ExprKind::Ref(_, x) => is_still(x) || matches!(&x.kind, ExprKind::Path(_) | ExprKind::Field(_, _)),
        _ => false,
    }
}

// Comparisons that get NaN right wherever it is.
fn float_test(op: &str) -> &'static str {
    match op {
        "==" => "eq",
        "!=" => "ne",
        "<" => "lt?",
        "<=" => "le?",
        ">" => "gt?",
        _ => "ge?",
    }
}

// What is in these variables, which are nil from then on. That they stand on the left first is for Ruby, which knows no
// variable before it has seen it assigned to: it may never have been, or only within a block.
fn emptied(names: &[String]) -> String {
    let all = if names.len() == 1 { names[0].clone() } else { format!("[{}]", names.join(", ")) };
    format!("({}, * = {}, {}).last", names.join(", "), vec!["nil"; names.len()].join(", "), all)
}

// Is this a `&mut T`, perhaps behind further references?
fn is_nonzero(t: &Ty) -> bool {
    is_con(t, "std::NonZero")
}

fn holds_mut(t: &Ty) -> bool {
    match t {
        Ty::RefMut(_) => true,
        Ty::Ref(x) => holds_mut(x),
        _ => false,
    }
}

fn has_mut(t: &Ty) -> bool {
    match t {
        Ty::RefMut(_) => true,
        Ty::Ref(x) => has_mut(x),
        Ty::Con(_, args) => args.iter().any(has_mut),
        _ => false,
    }
}

// What a program calls if it can tell how much room a Vec has.
const GROWN: [&str; 8] =
    ["capacity", "as_slices", "as_mut_slices", "from_raw_parts", "into_raw_parts", "from_parts", "into_parts", "spare_capacity_mut"];
// And what the templates of all that can tell are made of.
const GROWS: [&str; 5] = ["Rust.capacity(", "Rust.raw_parts(", "Rust.list_from(", "Rust.string_from(", "Rust.spare("];

impl Gen {
    // ---- whole-program facts ----

    // Unless one of Ord and PartialOrd goes by the other, they may disagree, and std asks now this
    // one, now that one. The same goes for operators that are not made from partial_cmp and eq.
    fn note_order(&mut self, t: &str, of: &str, fns: &[Rc<FnDef>]) {
        if of == "Clone" {
            if fns.iter().any(|f| f.name == "clone_from") {
                self.own_clone_from.insert(t.to_string());
            }
            return;
        }
        if of == "Ord" && fns.iter().any(|f| ["max", "min", "clamp"].contains(&f.name.as_str())) {
            self.own_max.insert(t.to_string());
        }
        if of == "PartialEq" {
            if fns.iter().any(|f| f.name == "ne") {
                self.own_ne.insert(t.to_string());
            }
            return;
        }
        let mut one = false;
        for f in fns {
            let other = if of == "Ord" { "partial_cmp" } else { "cmp" };
            if ["lt", "le", "gt", "ge"].contains(&f.name.as_str()) {
                self.own_operators.insert(t.to_string());
            }
            if let Some(b) = &f.body {
                walk_block(b, &mut |e| match &e.kind {
                    ExprKind::Method(x, m, _, _) => one = one || m == other && matches!(&x.kind, ExprKind::Path(p) if p.segs[0] == "self"),
                    ExprKind::Path(p) => one = one || p.segs.len() > 1 && p.segs[p.segs.len() - 1] == other,
                    _ => {}
                });
            }
        }
        // A derived partial_cmp goes by the fields, whatever a cmp makes of its answer.
        one = one && !(of == "Ord" && self.cx.derives(t, "PartialOrd"));
        if one { self.one_order.insert(t.to_string()) } else { self.own_order.insert(t.to_string()) };
    }

    // Whether something in a value of this type compares in ways of its own: such that `test` knows.
    fn compares_oddly(&mut self, t: &Ty, seen: &mut Vec<String>, test: &dyn Fn(&Gen, &str) -> bool) -> bool {
        let own = strip(t);
        let n = con_name(&own);
        if test(self, &n) {
            return true;
        }
        let shown = show(&own);
        if seen.contains(&shown) {
            return false;
        }
        seen.push(shown);
        let parts = if self.cx.is_user(&n) { self.cx.field_types(&own) } else { payload(&own) };
        parts.iter().any(|p| self.compares_oddly(p, seen, test))
    }

    // Something in it has an order of its own, but not the thing itself: `<` there finds its method.
    fn holds_order(&mut self, t: &Ty) -> bool {
        self.orders_differ() && !self.splits_order(&con_name(&strip(t))) && self.has_order(t)
    }

    fn has_order(&mut self, t: &Ty) -> bool {
        self.orders_differ() && self.compares_oddly(t, &mut Vec::new(), &|g, n| g.splits_order(n))
    }

    fn holds_ne(&mut self, t: &Ty) -> bool {
        !self.own_ne.is_empty() && !self.own_ne.contains(&con_name(&strip(t))) && self.compares_oddly(t, &mut Vec::new(), &|g, n| g.own_ne.contains(n))
    }

    pub fn orders_differ(&self) -> bool {
        !self.own_operators.is_empty() || !self.own_ne.is_empty() || !self.own_clone_from.is_empty() || self.own_order.iter().any(|t| !self.one_order.contains(t))
    }

    pub fn splits_order(&self, t: &str) -> bool {
        let has = |tr: &str| self.cx.derives(t, tr) || self.cx.impls.get(tr).map(|l| l.iter().any(|i| con_name(&i.self_ty) == t)).unwrap_or(false);
        self.own_operators.contains(t) || self.own_order.contains(t) && !self.one_order.contains(t) && has("Ord") && has("PartialOrd")
    }

    pub fn survey(&mut self, p: &Program) {
        let mut bodies: Vec<(&String, &Block, usize)> = Vec::new();
        let empty = Block { stmts: Vec::new(), tail: None };
        for f in &p.fns {
            bodies.push((&f.name, f.body.as_ref().unwrap_or(&empty), f.line));
        }
        let mut droppers = Vec::new();
        let mut hints = false;
        for im in &p.impls {
            let of = im.trait_ty.as_ref().map(con_name).unwrap_or_default();
            if of == "Iterator" && !is_lib_line(im.line) {
                hints = hints || im.fns.iter().any(|f| f.name == "size_hint" && f.body.as_ref().map(|b| !just_looks(b)).unwrap_or(false));
            }
            if ["Ord", "PartialOrd", "PartialEq", "Clone"].contains(&of.as_str()) && !is_lib_line(im.line) {
                self.note_order(&con_name(&im.self_ty), &of, &im.fns);
            }
            if im.trait_ty.as_ref().map(|t| con_name(t) == "Drop").unwrap_or(false) {
                droppers.push(con_name(&im.self_ty));
            }
            for f in &im.fns {
                bodies.push((&f.name, f.body.as_ref().unwrap_or(&empty), f.line));
            }
        }
        for t in &p.traits {
            for f in &t.fns {
                if let Some(b) = &f.body {
                    bodies.push((&f.name, b, f.line));
                }
            }
        }
        let own: Vec<(&str, &Block)> = bodies.iter().filter(|(_, _, line)| !is_lib_line(*line)).map(|(n, b, _)| (n.as_str(), *b)).collect();
        self.audible = Loud::new(&own);
        for im in p.impls.iter().filter(|im| !is_lib_line(im.line)) {
            let of = im.trait_ty.as_ref().map(con_name).unwrap_or_default();
            if ["Ord", "PartialOrd", "PartialEq"].contains(&of.as_str()) && im.fns.iter().any(|f| f.body.as_ref().map(|b| self.audible.hears(b)).unwrap_or(false)) {
                self.loud_order = true;
                self.loud_orders.insert(con_name(&im.self_ty));
            }
            if of == "PartialEq" && im.fns.iter().any(|f| f.name == "eq" && !equals_itself(f)) || self.loud_orders.contains(&con_name(&im.self_ty)) {
                self.odd_eq.insert(con_name(&im.self_ty));
            }
        }
        // std's own functions neither count references nor recurse, so only the program matters.
        let mut calls: HashMap<String, HashSet<String>> = HashMap::new();
        let mut words: HashSet<String> = HashSet::new();
        let mut huge = false;
        let mut splices = false;
        let mut noisy: HashSet<String> = HashSet::new();
        for (name, b, _) in bodies.iter().filter(|(_, _, line)| !is_lib_line(*line)) {
            let mut seen: HashSet<String> = HashSet::new();
            walk_block(b, &mut |e| match &e.kind {
                ExprKind::Method(_, m, _, args) => {
                    seen.insert(m.clone());
                    splices = splices || m == "splice" && args.len() == 2 && !is_still(&args[1]);
                }
                ExprKind::Int(n, _) => huge = huge || n.len() > 10,
                ExprKind::Unary(op, x) => huge = huge || op == "!" && !matches!(&x.kind, ExprKind::Method(_, _, _, _) | ExprKind::Call(_, _) | ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Macro(_, _)),
                ExprKind::Cast(x, t) => huge = huge || int_bits(&con_name(t)) > 32 && !matches!(&x.kind, ExprKind::Int(_, _) | ExprKind::Method(_, _, _, _)),
                ExprKind::Binary(op, _, _) => huge = huge || op == "<<",
                ExprKind::Assign(op, _, x) => huge = huge || op == "*=" || op == "<<=" || op == "=" && matches!(&x.kind, ExprKind::Binary(o, _, _) if o == "*"),
                ExprKind::Path(path) => {
                    words.extend(path.canon.iter().filter(|s| is_lib(s)).cloned());
                    let last = &path.canon[path.canon.len() - 1];
                    if last == "get_mut" || last == "into_inner" {
                        words.insert(format!("::{}", last));
                    }
                    if path.canon.len() > 1 || !GROWN.contains(&last.as_str()) {
                        seen.insert(last.clone());
                    }
                    if last == "stdout" || last == "stderr" {
                        noisy.insert(name.to_string());
                    }
                }
                ExprKind::Macro(m, _) if ["println", "print", "eprintln", "eprint", "dbg", "panic", "unreachable", "todo", "unimplemented"].contains(&m.as_str()) => {
                    noisy.insert(name.to_string());
                }
                ExprKind::Call(f, _) => {
                    let named = match &f.kind {
                        ExprKind::Path(_) => true,
                        _ => false,
                    };
                    if !named {
                        seen.insert("borrow_mut".to_string());
                    }
                }
                _ => {}
            });
            words.extend(seen.iter().cloned());
            calls.entry(name.to_string()).or_insert_with(HashSet::new).extend(seen);
        }
        let mine: Vec<String> = calls.keys().cloned().collect();
        // Holding on to stdout only matters if there is another thread to keep out.
        if words.contains("lock") && ["spawn", "spawn_scoped"].iter().any(|w| words.contains(*w)) && words.iter().any(|w| w.ends_with("stdout") || w.ends_with("stderr")) {
            words.insert("held stream".to_string());
        }
        let drops = droppers.iter().any(|d| !is_lib(d) || makers(d).iter().any(|m| words.contains(*m)));
        self.sinks = p.impls.iter().any(|im| !is_lib_line(im.line) && im.trait_ty.as_ref().map(|t| con_name(t) == "std::fmt::Write").unwrap_or(false));
        self.fails = words.contains("FmtError");
        self.streams = self.sinks || self.fails;
        while !noisy.contains("fmt") {
            let more: Vec<String> = calls.iter().filter(|(n, seen)| !noisy.contains(*n) && seen.iter().any(|s| noisy.contains(s))).map(|(n, _)| n.clone()).collect();
            if more.is_empty() {
                break;
            }
            noisy.extend(more);
        }
        self.interrupts = noisy.contains("fmt");
        self.spawns = words.contains("spawn") || words.contains("spawn_scoped");
        self.brittle = find_brittle(p, &calls, &bodies);
        let channel = words.contains("channel") || words.contains("sync_channel");
        self.counts = ["unwrap_or_clone", "increment_strong_count", "decrement_strong_count", "from_raw", "downgrade", "new_cyclic", "strong_count", "try_unwrap", "make_mut", "::get_mut", "::into_inner"].iter().any(|w| words.contains(*w));
        self.asks_error = ["downcast_ref", "downcast_mut", "downcast", "is"].iter().any(|w| words.contains(*w));
        self.asks_size = words.contains("size_hint") || words.contains("capacity");
        // Whether a collect() reuses the memory of the Vec it came from is a matter of capacities, too.
        let hints = hints || (words.contains("as_ptr") || words.contains("as_mut_ptr")) && words.contains("into_iter") && words.contains("collect");
        self.asks_capacity = hints || self.has_placed("rings") || GROWN.iter().any(|w| words.contains(*w)) || self.cx.sigs.iter().any(|s| GROWS.iter().any(|w| s.rb.contains(*w)) && words.contains(&s.name));
        self.huge = huge || words.iter().any(|w| ["MAX", "MIN", "pow", "parse", "finish", "from_str", "from_str_radix", "to_bits", "reverse_bits", "swap_bytes"].contains(&w.as_str()) || w.starts_with("wrapping_") || w.starts_with("overflowing_") || w.starts_with("rotate_") || w.starts_with("from_ne_") || w.starts_with("from_le_") || w.starts_with("from_be_"));
        self.clones = words.contains("clone") || words.contains("cycle");
        self.polls = words.contains("poll");
        self.catches = ["catch_unwind", "join", "lock"].iter().any(|w| words.contains(*w));
        self.leaps = ["nth", "skip", "step_by", "advance_by"].iter().any(|w| words.contains(*w));
        self.destructors = drops;
        self.any_drop = drops || self.counts || channel || splices;
        self.leaks = words.contains("forget") || words.contains("ManuallyDrop");
        self.splices = splices || drops || self.leaks;
        if self.any_drop {
            self.risky = find_risky(&bodies);
        }
        // Whatever in std hands out a guard, and a Once, which is taken while it runs.
        let mut guards: HashSet<&str> = ["call_once", "call_once_force"].into();
        guards.extend(self.cx.sigs.iter().zip(&self.cx.defs).filter(|(s, d)| (!s.user || is_lib_line(d.line)) && show(&s.ret).contains("Guard")).map(|(s, _)| s.name.as_str()));
        self.tracks = self.any_drop || calls.values().any(|seen| seen.iter().any(|m| guards.contains(m.as_str())));
        for b in BORROWS {
            self.loud.insert(b.to_string());
        }
        loop {
            let mut changed = false;
            for (name, seen) in &calls {
                if !self.loud.contains(name) && seen.iter().any(|s| self.loud.contains(s)) {
                    self.loud.insert(name.clone());
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // Anything that can reach itself may go deep; Ruby's default stack is far smaller than Rust's.
        for start in &mine {
            let mut todo = vec![start.clone()];
            let mut seen: HashSet<String> = HashSet::new();
            while let Some(n) = todo.pop() {
                if let Some(next) = calls.get(&n) {
                    for m in next {
                        if m == start {
                            self.recursive = true;
                        }
                        if calls.contains_key(m) && seen.insert(m.clone()) {
                            todo.push(m.clone());
                        }
                    }
                }
            }
            if self.recursive {
                break;
            }
        }
        // So may what is derived for a type that holds more of itself, and dropping it.
        self.recursive = self.recursive || holds_itself(p);
        // A pretend function that stands for each type's generated `drop_fields`.
        let f = FnDef {
            name: "drop_fields".to_string(),
            generics: Vec::new(),
            self_kind: SelfKind::Value,
            self_is_mut: false,
            params: Vec::new(),
            ret: unit(),
            body: None,
            rb: String::new(),
            has_closure: false,
            is_async: false,
            is_const: false,
            needs_sized: false,
            self_ty: None, self_pinned: false,
            line: 0,
            foreign: false,
            scope: Within::default(),
            tracked: false,
            seen_in: None,
            col: 0,
            at: String::new(),
        };
        let f = Rc::new(f);
        self.cx.open(&Vec::new(), &Ty::Param("Self".to_string()));
        self.glue = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.glue] = "drop_fields".to_string();
        self.cloner = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.cloner] = "deep_dup".to_string();
        self.copier = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.copier] = "bit_dup".to_string();
    }

    // Does dropping a value of this type do anything?
    pub fn needs_drop(&mut self, t: &Ty) -> bool {
        if !self.tracks {
            return false;
        }
        match t {
            Ty::Ref(_) | Ty::RefMut(_) => return false,
            _ if is_mark(t, "fnptr") => return false,
            _ => {}
        }
        let t = &peel(t);
        let key = show(t);
        if let Some(known) = self.drop_memo.get(&key) {
            return *known;
        }
        let mut seen = Vec::new();
        let answer = self.drops_in(t, &mut seen);
        if !answer {
            seen.into_iter().for_each(|k| { self.drop_memo.insert(k, false); });
        }
        self.drop_memo.insert(key, answer);
        answer
    }

    fn drops_in(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        if is_mark(t, "fnptr") {
            return false;
        }
        let t = &peel(t); // an Option<Box<D>> drops a D
        match t {
            Ty::Con(n, _) if ["*ptr", "NonNull", "MaybeUninit", "ManuallyDrop", "PhantomData"].contains(&n.as_str()) => false,
            Ty::Con(n, args) => match n.as_str() {
                "Guard" => true,
                "Rc" => self.counts || (self.any_drop && self.drops_in(&args[0], seen)),
                "Weak" => self.counts,
                "Sender" | "SyncSender" => true,
                "Receiver" => true,
                "Formatter" | "Scope" => false,
                "JoinHandle" => self.any_drop, // what the thread returns, or panics with
                "Waker" => self.any_drop,
                "Future" => self.any_drop,
                // Unless the checker saw that it only borrows: see Cx::borrows_only.
                "Iter" => self.any_drop && !(args.len() > 1 && is_con(&args[1], "borrowed")),
                _ => {
                    if n.starts_with("dyn ") || ["Send", "Sync", "Unpin", "UnwindSafe", "RefUnwindSafe"].contains(&n.as_str()) {
                        return self.any_drop;
                    }
                    if !self.cx.is_user(n) {
                        return args.iter().any(|a| self.drops_in(a, seen));
                    }
                    let key = show(t);
                    if seen.contains(&key) {
                        return false;
                    }
                    if let Some(known) = self.drop_memo.get(&key) {
                        return *known;
                    }
                    seen.push(key);
                    if self.any_drop && self.cx.has_impl(t, "Drop") {
                        return true;
                    }
                    if self.cx.is_copy(t) {
                        return false;
                    }
                    self.cx.exact_fields(t).iter().any(|f| self.drops_in(f, seen))
                }
            },
            Ty::Fn(_, _) => self.any_drop,
            _ => false,
        }
    }

    pub fn drop_glue(&mut self, t: &Ty) {
        let c = Callee { sig: self.glue, args: Vec::new(), self_ty: t.clone() };
        self.instance(&c);
    }

    fn glue_text(&mut self, t: &Ty, id: usize) -> String {
        let args = payload(t);
        let name = con_name(t);
        let mut lines = Vec::new();
        if let Some(s) = self.cx.structs.get(&name).cloned() {
            let mut names = Vec::new();
            self.shapes.clear();
            for f in &s.fields {
                let ft = self.cx.field_ty(&s.generics, &args, &f.ty);
                let ft = self.cx.exact(&ft);
                if self.needs_drop(&ft) {
                    names.push(format!("@{}", ident(&f.name)));
                    if let Some(parts) = self.drop_parts(&ft) {
                        self.shapes.insert(names[names.len() - 1].clone(), parts);
                    }
                }
            }
            lines = self.drop_names(&names);
        } else if let Some(e) = self.cx.enums.get(&name).cloned() {
            let mut arms = Vec::new();
            for v in &e.variants {
                let mut names = Vec::new();
                self.shapes.clear();
                for f in &v.fields {
                    let ft = self.cx.field_ty(&e.generics, &args, &f.ty);
                    let ft = self.cx.exact(&ft);
                    if self.needs_drop(&ft) {
                        names.push(format!("@{}", ident(&f.name)));
                        if let Some(parts) = self.drop_parts(&ft) {
                            self.shapes.insert(names[names.len() - 1].clone(), parts);
                        }
                    }
                }
                let acts = self.drop_names(&names);
                if !acts.is_empty() {
                    arms.push(format!("in {}::{} then {}", type_name(&name), type_name(&v.name), acts.join("; ")));
                }
            }
            if !arms.is_empty() {
                lines.push(format!("case self\n{}\nelse nil\nend", arms.join("\n")));
            }
        }
        // A derived clone() that panics halfway: see runtime/drops.rb.
        self.tidies = self.tidies || !lines.is_empty() && self.cx.derives(&name, "Clone");
        format!("def \u{1}{}\u{2}\n{}\nend", id, indent(&or_nil(lines.join("\n"))))
    }

    // Ruby cannot see that a field is `&T` and not a T, and `deep_dup` would copy what is behind it.
    // So types with such fields are told how to clone themselves. Empty if there is no need.
    pub fn clone_glue(&mut self, t: &Ty) {
        let name = con_name(t);
        let generic = !payload(t).is_empty();
        if !generic && !self.cx.field_types(t).iter().any(|f| self.cx.dup_parts(f).is_some()) && !self.is_simple(t) && !(self.clones_panic() && self.needs_drop(t)) {
            return;
        }
        if self.cx.derives(&name, "Clone") {
            self.instance(&Callee { sig: self.cloner, args: Vec::new(), self_ty: t.clone() });
        }
        if self.clones_itself(t) {
            self.instance(&Callee { sig: self.copier, args: Vec::new(), self_ty: t.clone() });
        }
    }

    // `#[derive(Copy, Clone)]`: with nothing generic about it, that is a plain copy, whatever the fields do.
    fn is_simple(&self, t: &Ty) -> bool {
        let name = con_name(t);
        payload(t).is_empty() && self.cx.derives(&name, "Copy") && self.cx.derives(&name, "Clone") && self.clones_itself(t)
    }

    // Then the clones that were made before that have to go.
    fn clones_panic(&self) -> bool {
        self.destructors && self.risky.contains("clone")
    }

    fn clone_text(&mut self, t: &Ty, id: usize, how: &str) -> String {
        if how == "deep_dup" && self.is_simple(t) {
            return format!("def \u{1}{}\u{2} = bit_dup", id);
        }
        let args = payload(t);
        let name = con_name(t);
        let (generics, variants) = match (self.cx.structs.get(&name), self.cx.enums.get(&name)) {
            (Some(s), _) => (s.generics.clone(), vec![(String::new(), s.shape, s.fields.clone())]),
            (_, Some(e)) => (e.generics.clone(), e.variants.iter().map(|v| (v.name.clone(), v.shape, v.fields.clone())).collect()),
            _ => return String::new(),
        };
        let mut needed = false;
        let mut arms = Vec::new();
        let mut made: Vec<(String, Ty)> = Vec::new();
        for (variant, shape, fields) in &variants {
            let mut parts = Vec::new();
            for (i, f) in fields.iter().enumerate() {
                let ft = self.cx.field_ty(&generics, &args, &f.ty);
                let ft = self.cx.full(&ft);
                needed = needed || self.cx.dup_parts(&ft).is_some();
                let mut v = self.dup_with(&format!("@{}", ident(&f.name)), &ft, how);
                if how == "deep_dup" && i + 1 < fields.len() && self.clones_panic() && self.needs_drop(&ft) {
                    let name = format!("made_{}", made.len());
                    v = format!("({} = {})", name, v);
                    made.push((name, ft));
                    needed = true;
                }
                parts.push(if *shape == Shape::Named { format!("{}: {}", ident(&f.name), v) } else { v });
            }
            let whole = format!("self.class[{}]", parts.join(", "));
            if variant.is_empty() {
                arms.push(whole);
            } else if !fields.is_empty() {
                arms.push(format!("in {}::{} then {}", type_name(&name), type_name(variant), whole));
            }
        }
        if !needed {
            return String::new();
        }
        let body = if self.cx.enums.contains_key(&name) { format!("case self\n{}\nelse self\nend", arms.join("\n")) } else { arms.join("\n") };
        let mut undo = String::new();
        if !made.is_empty() {
            self.shapes.clear();
            for (name, ft) in &made {
                if let Some(parts) = self.drop_parts(ft) {
                    self.shapes.insert(name.clone(), parts);
                }
            }
            let lines = self.drop_names(&made.iter().rev().map(|m| m.0.clone()).collect());
            undo = format!("rescue StandardError\n{}\n  raise\n", indent(&lines.join("\n")));
        }
        format!("def \u{1}{}\u{2}\n{}\n{}end", id, indent(&body), undo)
    }

    // A second one of `s`, which is a `t`.
    fn dup_with(&self, s: &str, t: &Ty, how: &str) -> String {
        // Std copies a list of things that are Copy without asking any of them.
        let how = match peel(t) {
            Ty::Con(n, args) if (n == "Vec" || n == "Array") && self.clones_itself(&args[0]) => "bit_dup",
            _ => how,
        };
        match self.cx.dup_parts(t).as_deref() {
            Some("false") => s.to_string(),
            Some(parts) if how == "deep_dup" => format!("Rust.dup_parts({}, {})", s, parts),
            Some(parts) => format!("Rust.dup_parts({}, {}, :{})", s, parts, how),
            None if scalar(t) => s.to_string(),
            None if matches!(peel(t), Ty::Con(n, args) if n == "tuple" && args.iter().all(|a| scalar(&self.cx.full(a)))) => format!("{}.dup", atom(s)),
            None => format!("{}.{}", atom(s), how),
        }
    }

    fn copied(&self, s: &str, t: &Ty) -> String {
        let how = if self.clones_itself(t) { "bit_dup" } else { "deep_dup" };
        let copy = self.dup_with(s, t, how);
        // Another field of a union than the one that was written is a new thing anyway.
        match last_call(s) {
            Some((dot, "load", Some(of))) if of.starts_with("Rust::T::") && copy.strip_suffix(".deep_dup") == Some(s) => format!("{}.read({})", &s[..dot], of),
            _ => copy,
        }
    }

    // `n` times a default. An array half made is dropped again, the last one first as in `[a(), b()]`.
    fn filled(&mut self, t: &Ty, n: &str, each: &str) -> String {
        if !self.any_drop || !self.needs_drop(t) {
            return format!("Array.new({}) {}", n, braces("", each));
        }
        self.tidies = true;
        format!("Rust.fill_up({}, {}) {}", n, self.drop_parts(t).unwrap_or("true".to_string()), braces("", each))
    }

    // `{ |x| .. }` for the library calls that clone something many times, if it is not all copied.
    fn dup_block(&self, t: &Ty) -> String {
        match self.cx.dup_parts(t) {
            Some(_) => format!(" {{ |x| {} }}", self.dup_with("x", t, "deep_dup")),
            None => String::new(),
        }
    }

    // ---- functions ----

    pub fn reset(&mut self) {
        self.scopes = vec![Scope::default()];
        self.known = Known::default();
        self.changed.clear();
        self.lent.clear();
        self.taken = HashSet::new();
        self.prologue = Vec::new();
        self.takes = Vec::new();
        self.fn_count += 1;
        self.temps = Vec::new();
        self.operands.clear();
        self.loops = Vec::new();
        self.self_name = "self".to_string();
        self.temp_count = 0;
        self.settled.clear();
        self.steady.clear();
        self.single_use.clear();
        self.stateless.clear();
        self.given.clear();
        self.quiet = true;
        self.elide = false;
        self.unique = false;
    }

    // A function that only says why it cannot be called.
    pub fn refusing(&self, c: &Callee, id: usize, error: &str, why: &str) -> String {
        let sig = &self.cx.sigs[c.sig];
        let prefix = if sig.self_kind == SelfKind::Static && !sig.owner.is_empty() { "self." } else { "" };
        format!("def {}\u{1}{}\u{2}(*, &)\n  raise {}, {}\nend", prefix, id, error, quoted(why))
    }

    pub fn fn_def(&mut self, c: &Callee, id: usize) -> String {
        if c.sig == self.glue {
            return self.glue_text(&c.self_ty, id);
        }
        if c.sig == self.cloner || c.sig == self.copier {
            return self.clone_text(&c.self_ty, id, if c.sig == self.cloner { "deep_dup" } else { "bit_dup" });
        }
        let f = Rc::clone(&self.cx.defs[c.sig]);
        if let Some(name) = f.body.as_ref().filter(|_| self.cx.names.has_arch.get()).and_then(instruction_in) {
            // Whoever wrote this asks first whether the processor has it, and here it does not.
            return self.refusing(c, id, "NotImplementedError", &format!("{} is an instruction of the processor, and Ruby cannot reach those", name));
        }
        self.cx.infer_fn(c);
        if let Some(b) = &f.body {
            self.cx.note_closures(b);
        }
        let sig = self.cx.sigs[c.sig].clone();
        self.reset();
        self.unique = f.has_closure || f.is_async;
        self.tracked = self.is_tracked(c.sig);
        self.def_at = (f.line, f.col);
        let home = &self.cx.names.list[f.scope.home];
        self.unchecked = if sig.user { self.cx.names.crates[home.krate].wraps.unwrap_or(self.release) } else { self.release };
        self.in_crate = sig.user && home.krate != self.cx.names.main;
        self.def_std = own_place(&f.at).to_string();
        self.sites.here.clear();
        let ret = self.cx.concrete(&sig.ret);
        let ret = match &ret {
            Ty::Con(_, args) if f.is_async => args[0].clone(),
            other => other.clone(),
        };
        self.rets = vec![ret];
        let mut params = Vec::new();
        let mut lines = Vec::new();
        self.scopes.push(Scope::default());
        if self.uses_me(c) {
            self.self_name = "me".to_string();
            params.push("me".to_string());
            self.taken.insert("me".to_string());
            let t = self.cx.self_param(c);
            if self.needs_drop(&t) {
                self.on_exit("me", &t);
            }
        } else if f.self_kind == SelfKind::Value {
            let t = c.self_ty.clone();
            if self.needs_drop(&t) {
                self.self_name = "this".to_string();
                self.taken.insert("this".to_string());
                lines.push("this = self".to_string());
                self.on_exit("this", &t);
            } else if self.is_copy_object(&t) && f.self_is_mut {
                self.self_name = "this".to_string();
                self.taken.insert("this".to_string());
                lines.push(format!("this = {}", self.copied("self", &t)));
            } else if f.self_is_mut && (self.kind(&t) == Kind::Value || f.body.as_ref().is_some_and(replaces_self)) {
                self.self_name = "this".to_string();
                self.taken.insert("this".to_string());
                lines.push("this = self".to_string());
            }
        }
        for p in &f.params {
            let name = self.param(&p.pat, &mut lines);
            if let PatKind::Bind(_, true, _, _) = &p.pat.kind {
                let t = self.cx.full(&self.cx.types[p.pat.id]);
                if self.is_copy_object(&t) {
                    lines.push(format!("{} = {}", name, self.copied(&name, &t)));
                }
            }
            params.push(name);
        }
        let body = match &f.body {
            Some(b) => self.block_body(b),
            // One of the library's templates, called by way of a trait object.
            None if !sig.rb.is_empty() => {
                let ret = self.cx.full(&sig.ret);
                self.call_sig(c, "self", &params, &ret)
            }
            None => die(f.line, &format!("cannot find the impl of `{}::{}` for `{}`", sig.trait_name, sig.name, show(&c.self_ty))),
        };
        if !body.is_empty() {
            lines.push(body);
        }
        let mut text = self.close_scope(lines.join("\n"), !f.is_async);
        if f.is_async {
            let from = self.async_bodies.get(&(f.line, f.col)).copied();
            let site = self.future_site(from);
            if let Some(b) = &f.body {
                text = self.polled_unit(b, text);
            }
            // If nobody ever polls it, the arguments are still there to be dropped, first one first.
            let mut left = Vec::new();
            if f.self_kind == SelfKind::Value && !self.uses_me(c) && self.needs_drop(&c.self_ty) {
                left.push(self.drop_value("self", &c.self_ty));
            }
            let named = params.len() - f.params.len();
            for (p, name) in f.params.iter().zip(&params[named..]) {
                let t = self.cx.exact(&self.cx.types[p.pat.id]);
                if self.needs_drop(&t) && name.starts_with('(') {
                    // Taken apart in the list of parameters: `def f((a, b))`.
                    left.push(format!("Rust.drop_all({})", name.replace(['(', ')'], "")));
                } else if self.needs_drop(&t) {
                    left.push(self.drop_value(name, &t));
                }
            }
            // Each of them, also if one panics.
            let left = if self.destructors && left.len() > 1 { format!("Rust.in_spite([{}], &:call)", left.iter().map(|x| format!("-> {{ {} }}", x)).collect::<Vec<_>>().join(", ")) } else { left.join("; ") };
            let unused = if left.is_empty() { String::new() } else { format!(", -> {{ {} }}", left) };
            text = format!("Rust::Future{}.new(-> {{\n{}\n}}{})", site, indent(&text), unused);
        }
        let prefix = if f.self_kind == SelfKind::Static && !sig.owner.is_empty() { "self." } else { "" };
        let mut list = if params.is_empty() { String::new() } else { format!("({})", params.join(", ")) };
        let tracked = self.is_tracked(c.sig);
        list.push_str(&self.def_mark(&f, tracked));
        if text.is_empty() {
            return format!("def {}\u{1}{}\u{2}{}\nend", prefix, id, list);
        }
        if text.starts_with("ensure!") {
            // The method body itself can carry the ensure.
            let parts = &text[7..];
            return format!("def {}\u{1}{}\u{2}{}\n{}\nend", prefix, id, list, parts);
        }
        format!("def {}\u{1}{}\u{2}{}\n{}\nend", prefix, id, list, indent(&text))
    }

    // ---- types ----

    // The exact type, references included.
    pub fn own_ty(&self, e: &Expr) -> Ty {
        self.cx.full(&self.cx.types[e.id])
    }

    // A closure or function known to give nothing back.
    fn is_procedure(&self, f: &Expr) -> bool {
        match (&f.kind, self.cx.shallow(&self.cx.types[f.id])) {
            (ExprKind::Closure(_, body, _), Ty::Fn(_, r)) => self.is_hollow(body) || !matches!(&body.kind, ExprKind::Match(_, _) | ExprKind::If(_, _, _) | ExprKind::Block(_)) && self.cx.shallow(&r) == unit(),
            (_, Ty::Fn(_, r)) => self.cx.shallow(&r) == unit(),
            _ => false,
        }
    }

    // Has no value, by the look of it, though in Ruby it will have one.
    fn is_hollow(&self, e: &Expr) -> bool {
        if self.cx.expr_diverges(e) || self.own_ty(e) != unit() {
            return false;
        }
        match &e.kind {
            ExprKind::Assign(_, _, _) | ExprKind::While(_, _, _) | ExprKind::For(_, _, _, _) => true,
            ExprKind::Loop(_, b) | ExprKind::Labeled(_, b) => {
                let mut gives = b.tail.is_some() && matches!(&e.kind, ExprKind::Labeled(_, _));
                walk_block(b, &mut |x| gives = gives || matches!(&x.kind, ExprKind::Break(_, Some(_))));
                !gives
            }
            ExprKind::Block(b) => self.is_hollow_block(b),
            ExprKind::If(_, b, els) => match els {
                None => true,
                Some(y) => self.is_hollow_block(b) || self.is_hollow(y),
            },
            ExprKind::Match(_, arms) => arms.iter().any(|a| self.is_hollow(&a.body)),
            _ => false,
        }
    }

    fn is_hollow_block(&self, b: &Block) -> bool {
        match &b.tail {
            Some(x) => self.is_hollow(x),
            None => !b.stmts.is_empty() && !self.cx.diverges(b),
        }
    }

    // Only a Debug that somebody wrote can end in a newline.
    fn debugs_plainly(&self, t: &Ty) -> bool {
        let t = strip(t);
        let n = con_name(&t);
        if ["Rc", "Cow", "Guard", "Lazy"].contains(&n.as_str()) {
            return payload(&t).iter().all(|x| self.debugs_plainly(x));
        }
        !n.starts_with("dyn ") && (!self.cx.has_impl(&t, "Debug") || self.cx.derives(&n, "Debug") || is_lib(&n))
    }

    // A program that polls by hand gets to see the `()` in `Poll::Ready(())`.
    fn polled_unit(&self, b: &Block, text: String) -> String {
        let gives = self.polls && self.rets.last() == Some(&unit()) && !self.cx.diverges(b) && !text.ends_with("nil");
        if gives { format!("{}\nnil", text) } else { text }
    }

    pub fn ty(&self, e: &Expr) -> Ty {
        strip(&self.own_ty(e))
    }

    pub fn kind(&self, t: &Ty) -> Kind {
        match &peel(t) {
            Ty::Ref(_) => Kind::Value, // `*r = &other` points r elsewhere
            Ty::Con(n, _) => match n.as_str() {
                "bool" | "char" | "()" | "Rc" | "Weak" | "ThreadId" | "Waker" | "*ptr" | "NonNull" => Kind::Value,
                _ if is_range(&peel(t)) => Kind::Value,
                _ => if is_int(n) || is_float(n) || is_plain(n) || self.cx.enums.contains_key(n) { Kind::Value } else { Kind::InPlace },
            },
            _ => Kind::Value,
        }
    }

    // A float somewhere inside a compound type.
    fn nested_float(&self, t: &Ty) -> bool {
        let mut seen = Vec::new();
        let own = !matches!(peel(t), Ty::Ref(_) | Ty::RefMut(_)) && (self.odd_eq.contains(&con_name(t)) || self.own_ne.contains(&con_name(t)));
        !is_float(&con_name(t)) && !own && self.has_float(t, &mut seen)
    }

    fn has_float(&self, t: &Ty, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => self.has_float(x, seen),
            Ty::Con(n, args) => {
                if is_float(n) || self.odd_eq.contains(n) || self.own_ne.contains(n) || args.iter().any(|a| self.has_float(a, seen)) {
                    return true;
                }
                if !self.cx.is_user(n) || seen.contains(n) {
                    return false;
                }
                seen.push(n.clone());
                if let Some(s) = self.cx.structs.get(n) {
                    return s.fields.iter().any(|f| self.has_float(&f.ty, seen));
                }
                match self.cx.enums.get(n) {
                    Some(e) => e.variants.iter().any(|v| v.fields.iter().any(|f| self.has_float(&f.ty, seen))),
                    None => false,
                }
            }
            _ => false,
        }
    }

    // Can it change behind a shared reference, without a heap block in between?
    fn shifts(&self, t: &Ty, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::Con(n, args) => {
                if ["Cell", "RefCell", "Mutex", "RwLock", "OnceCell", "OnceLock", "UnsafeCell", "Once"].contains(&n.as_str()) || n.starts_with("Atomic") {
                    return true;
                }
                if n == "Rc" || n == "Vec" || n == "LocalKey" || seen.contains(n) {
                    return false;
                }
                if args.iter().any(|a| self.shifts(a, seen)) {
                    return true;
                }
                seen.push(n.clone());
                match (self.cx.structs.get(n), self.cx.enums.get(n)) {
                    (Some(s), _) => s.fields.iter().any(|f| self.shifts(&f.ty, seen)),
                    (_, Some(e)) => e.variants.iter().any(|v| v.fields.iter().any(|f| self.shifts(&f.ty, seen))),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    // Copy types that are mutable objects in Ruby, so an implicit copy has to be a real one.
    pub fn is_copy_object(&self, t: &Ty) -> bool {
        match &peel(t) {
            Ty::Con(n, args) => match n.as_str() {
                "Array" => self.cx.is_copy(&args[0]),
                "tuple" => args.iter().all(|a| self.cx.is_copy(a)),
                "Option" if self.is_copy_object(&args[0]) => true,
                "MaybeUninit" | "ManuallyDrop" => self.cx.is_copy(&args[0]),
                _ => match self.cx.structs.get(n) {
                    Some(s) => !s.fields.is_empty() && !is_plain(n) && self.cx.is_copy(t),
                    None => self.has_payload(t) && self.is_poked(t),
                },
            },
            _ => false,
        }
    }

    // An enum that is Copy and more than a name.
    fn has_payload(&self, t: &Ty) -> bool {
        match t {
            Ty::Con(n, args) => match n.as_str() {
                "Option" => self.cx.is_copy(&args[0]),
                "Result" | "Poll" | "Bound" | "ControlFlow" => args.iter().all(|a| self.cx.is_copy(a)),
                _ => self.cx.enums.get(n).map(|e| e.variants.iter().any(|v| !v.fields.is_empty())).unwrap_or(false) && self.cx.is_copy(t),
            },
            _ => false,
        }
    }

    // Enums are shared for as long as nobody changes one from the inside, through a `&mut` to what it
    // holds. If the program does both to a type, it is compiled again, and then copies are copies.
    fn is_poked(&self, t: &Ty) -> bool {
        let key = format!("poked {}", show(&strip(t)));
        let known = self.is_known(&key);
        self.shared_enums.borrow_mut().insert(key);
        known
    }

    fn poke(&mut self, t: &Ty) {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => self.poke(x),
            Ty::Con(_, args) => {
                let t = peel(t);
                if self.has_payload(&t) {
                    self.poked.insert(format!("poked {}", show(&strip(&t))));
                }
                for a in args {
                    self.poke(a);
                }
            }
            _ => {}
        }
    }

    fn binds_mut(&self, p: &Pat) -> bool {
        match &p.kind {
            PatKind::Bind(_, _, _, sub) => self.cx.ref_binds.get(&p.id) == Some(&RefKind::Mut) || sub.as_ref().map(|s| self.binds_mut(s)).unwrap_or(false),
            PatKind::Tuple(items) | PatKind::Slice(items) | PatKind::TupleStruct(_, items) | PatKind::Or(items) => items.iter().any(|i| self.binds_mut(i)),
            PatKind::Struct(_, fields) => fields.iter().any(|f| self.binds_mut(&f.pat)),
            _ => false,
        }
    }

    // Is this known, that references to a type have an identity, or one of the other things that only show while
    // compiling? Whoever gets a no is written down, because it may turn out to be wrong. This is for questions of the
    // function being written, about its own text.
    pub fn is_known(&self, key: &str) -> bool {
        self.ask(key, self.at)
    }

    // The same if the answer goes into something that is kept, or that others see.
    pub fn has_placed(&self, key: &str) -> bool {
        self.ask(key, ELSEWHERE)
    }

    fn ask(&self, key: &str, by: usize) -> bool {
        let known = self.placed.contains(key);
        if !known {
            self.asked.borrow_mut().entry(key.to_string()).or_insert_with(HashSet::new).insert(by);
        }
        known
    }

    // Does something that is kept: what it asks is not only asked for the function being written.
    pub fn for_all<T, F: FnOnce(&mut Gen) -> T>(&mut self, f: F) -> T {
        let at = std::mem::replace(&mut self.at, ELSEWHERE);
        let out = f(self);
        self.at = at;
        out
    }

    pub fn swap_placed(&mut self, with: HashSet<String>) -> HashSet<String> {
        std::mem::replace(&mut self.placed, with)
    }

    // Finds one out. If nobody has asked yet, it is as if it had been known from the start.
    pub fn want(&mut self, key: String) {
        if !self.asked.borrow().contains_key(&key) {
            self.placed.insert(key.clone());
        }
        self.wants_placed.insert(key);
    }

    // What only shows once all of the program has been seen. Is everything known that is wanted?
    fn is_settled(&mut self) -> bool {
        if self.stateful && self.clones_code {
            self.want("closures".to_string());
        }
        if self.any_drop && self.reused {
            self.want("copied closures".to_string());
        }
        if self.compares_fns() {
            self.want("functions".to_string());
        }
        let shared = self.shared_enums.borrow();
        self.wants_placed.extend(self.poked.iter().filter(|k| shared.contains(*k)).cloned());
        self.wants_placed.is_subset(&self.placed)
    }

    // Writes the functions again that went by a wrong answer. False if that is not enough, and the whole program has to
    // be compiled again: something else asked, too, or one of them now needs other functions, types or constants than
    // before. So what comes out is what compiling it all again would have made.
    pub fn mend(&mut self) -> bool {
        while !self.is_settled() {
            let late: Vec<String> = self.wants_placed.difference(&self.placed).cloned().collect();
            let mut again: Vec<usize> = late.iter().filter_map(|k| self.asked.borrow().get(k).cloned()).flatten().collect();
            again.sort();
            again.dedup();
            if self.wants_low && !self.cx.low || again.last() == Some(&ELSEWHERE) || again.len() * 2 > self.instances.len() {
                return false;
            }
            self.placed.extend(late);
            for id in again {
                let had = self.extent();
                let (text, consts) = (self.instances[id].text.clone(), self.instances[id].consts.clone());
                self.write_instance(id);
                let now = &self.instances[id];
                if had != self.extent() || now.consts != consts || !same_names(&now.text, &text) {
                    return false;
                }
            }
        }
        true
    }

    // How much there is of all that functions can ask for. (More descriptions of types do not matter: they are in the
    // order in which they were asked for, and nothing else depends on it.)
    fn extent(&self) -> [usize; 5] {
        [self.instances.len(), self.type_uses.len(), self.vtables.len(), self.const_done.len(), self.used_types.len()]
    }

    // `deep_dup` is `clone`. If the program wrote that itself, a plain copy must not run it.
    fn clones_itself(&self, t: &Ty) -> bool {
        self.inside("clone", t, &|x| self.cx.is_copy(x), &|x| self.cx.is_user(&con_name(x)) && self.cx.has_impl(x, "Clone"))
    }

    // Is there something in this type, itself included, that is `wanted`? Looks no further where `on` says no.
    // Lists as nested types mention the same parts over and over, so each is looked at once.
    fn inside(&self, question: &str, t: &Ty, on: &dyn Fn(&Ty) -> bool, wanted: &dyn Fn(&Ty) -> bool) -> bool {
        let key = format!("{} {}", question, show(t));
        if let Some(known) = self.found_inside.borrow().get(&key) {
            return *known;
        }
        let mut seen: HashSet<String> = HashSet::new();
        let mut todo = vec![t.clone()];
        let mut found = false;
        while let Some(x) = todo.pop() {
            let Ty::Con(_, args) = peel(&x) else { continue };
            if seen.len() > 5000 || !on(&x) || !seen.insert(show(&x)) {
                continue;
            }
            if wanted(&x) {
                found = true;
                break;
            }
            todo.extend(self.cx.field_types(&x));
            todo.extend(args);
        }
        self.found_inside.borrow_mut().insert(key, found);
        found
    }

    // Would anybody notice this default value being made for nothing?
    fn is_noticed(&mut self, made: &str, t: &Ty) -> bool {
        made.contains('\u{1}') || self.needs_drop(t)
    }

    // `T::default()`, for a T that derives it.
    fn is_derived_default(&mut self, e: &Expr, t: &Ty) -> bool {
        let ExprKind::Call(f, _) = &e.kind else { return false };
        let called = self.cx.calls.get(&f.id).map(|c| &self.cx.sigs[c.sig]);
        called.is_some_and(|s| !s.user && s.name == "default") && self.cx.is_user(&con_name(t)) && self.cx.callee(t, "default", &Vec::new()).is_none()
    }

    fn default_of(&mut self, t: &Ty) -> String {
        let t = &peel(t);
        match t {
            Ty::Con(n, args) => match n.as_str() {
                "f64" => "0.0".to_string(),
                "f32" => "0.0.f32".to_string(),
                "bool" => "false".to_string(),
                "char" => ":\"\\0\"".to_string(),
                "String" | "str" | "std::OsStr" => "+\"\"".to_string(),
                "std::CStr" => return self.default_of(&ref_to(t.clone())), // nobody has one but by reference
                "Vec" | "VecDeque" | "LinkedList" => "[]".to_string(),
                "HashMap" => self.table(t, None, None).unwrap_or("{}".to_string()),
                "HashSet" => self.table(t, None, None).unwrap_or("Set[]".to_string()),
                "Iter" => match args.get(1) {
                    Some(Ty::Con(adapter, of)) if !of.is_empty() => {
                        let mut parts = Vec::new();
                        for t in of {
                            let d = self.default_of(t);
                            parts.push(self.to_iter(&d, t));
                        }
                        let rest = if parts.len() > 1 { format!("({})", parts[1]) } else { String::new() };
                        format!("{}.{}{}", atom(&parts[0]), adapter, rest)
                    }
                    _ => "Rust::Iter.empty".to_string(),
                },
                "BTreeMap" | "BTreeSet" | "BinaryHeap" | "DefaultHasher" => format!("Rust::{}.new", n),
                "Option" => "None".to_string(),
                "()" => "nil".to_string(),
                "Range" => {
                    let (lo, hi) = (self.default_of(&args[0]), self.default_of(&args[0]));
                    self.range_lit(Some(lo), Some(hi), false, t)
                }
                "RangeFull" => "(nil..)".to_string(),
                "*ptr" if self.cx.low => format!("Rust::Ptr.null({})", self.type_ref(&args[0])),
                "Lazy" if self.cx.lazy.get() != (true, true) => {
                    let class = if self.cx.lazy.get().1 { "LazyLock" } else { "Lazy" };
                    format!("Rust::{}.new {}", class, braces("", &self.default_of(&args[0])))
                }
                "Weak" => "Rust::Weak.new(nil)".to_string(),
                "OnceLock" | "Condvar" => format!("Rust::{}.new", n),
                "Rc" => format!("Rust::Rc.new({})", self.default_of(&args[0])),
                "RefCell" | "Cell" | "UnsafeCell" | "Mutex" | "RwLock" => format!("Rust::{}.new({})", n, self.default_of(&args[0])),
                "Array" => {
                    let count = &con_name(&args[1])[1..];
                    let each = self.default_of(&args[0]);
                    self.filled(&args[0], count, &each)
                }
                "tuple" => {
                    let mut parts = Vec::new();
                    for a in args {
                        parts.push(self.default_of(a));
                    }
                    format!("Tuple[{}]", parts.join(", "))
                }
                _ => {
                    if is_int(n) {
                        return "0".to_string();
                    }
                    if n == "Cow" {
                        // The owned kind, of nothing.
                        let owned = match &args[0] {
                            x if is_con(x, "str") => con("String"),
                            x if is_slice(x) => con1("Vec", payload(x)[0].clone()),
                            x => x.clone(),
                        };
                        return format!("Rust::Cow::Owned[{}]", self.default_of(&owned));
                    }
                    if n == "AtomicPtr" && self.cx.low {
                        return format!("Rust::Atomic.new(Rust::Ptr.null({}), :ptr)", self.type_ref(&args[0]));
                    }
                    if n == "AtomicPtr" {
                        return "Rust::Atomic.new(nil, :ptr)".to_string();
                    }
                    if n.starts_with("Atomic") {
                        return format!("Rust::Atomic.new({}, :{})", if n == "AtomicBool" { "false" } else { "0" }, n[6..].to_lowercase());
                    }
                    if let Some(c) = self.cx.callee(t, "default", &Vec::new()) {
                        let class = self.class_ref(t);
                        return format!("{}.{}", class, self.name_ref(&c));
                    }
                    self.derived_default(t)
                }
            },
            Ty::Ref(x) | Ty::RefMut(x) if ["str", "std::OsStr", "String", "Vec"].contains(&con_name(x).as_str()) => self.default_of(x),
            // `impl Default for &Styles`
            Ty::Ref(x) if self.cx.is_user(&con_name(x)) || self.cx.in_rust(&con_name(x)) => match self.cx.callee(t, "default", &Vec::new()) {
                Some(c) if self.cx.sigs[c.sig].owner.starts_with('&') => format!("{}.{}", self.class_ref(x), self.name_ref(&c)),
                _ => die(self.line, &format!("no default value for `{}`", show(t))),
            },
            other => die(self.line, &format!("no default value for `{}`", show(other))),
        }
    }

    // It prints the type it stands for, so it has to know.
    fn phantom(&mut self, t: &Ty) -> String {
        let of = self.cx.exact(&payload(t)[0]);
        if unclear(&of, true).is_some() || unknown(&of, &self.cx.homes).is_some() {
            return "Rust::PhantomData[nil]".to_string();
        }
        format!("Rust::PhantomData[\"{}\"]", full_name(&of, &self.cx.homes))
    }

    fn derived_default(&mut self, t: &Ty) -> String {
        if is_con(t, "PhantomData") {
            return self.phantom(t);
        }
        let name = con_name(t);
        let args = payload(t);
        let class = self.class_ref(t);
        if let Some(s) = self.cx.structs.get(&name).cloned() {
            let mut made = Vec::new();
            for f in &s.fields {
                let ft = self.cx.field_ty(&s.generics, &args, &f.ty);
                let ft = self.cx.full(&ft);
                made.push((self.default_of(&ft), ft));
            }
            // A default of the program's own (whose name is not settled yet) that panics takes along those before it.
            let last = made.iter().rposition(|(d, _)| d.contains('\u{1}')).filter(|_| self.destructors && self.risky.contains("default"));
            let mut held = Vec::new();
            let mut parts = Vec::new();
            for (i, ((d, ft), f)) in made.into_iter().zip(&s.fields).enumerate() {
                let mut d = d;
                if last.is_some_and(|n| i < n) && self.needs_drop(&ft) {
                    let tmp = self.temp();
                    self.on_exit(&tmp, &ft);
                    self.operands.insert(tmp.clone());
                    d = format!("({} = {})", tmp, d);
                    held.push(tmp);
                } else if last == Some(i) && !held.is_empty() {
                    d = format!("Rust.moved({}, {} = nil)", d, held.join(" = "));
                }
                parts.push(if s.shape == Shape::Named { format!("{}: {}", ident(&f.name), d) } else { d });
            }
            return format!("{}[{}]", class, parts.join(", "));
        }
        if let Some(e) = self.cx.enums.get(&name) {
            if let Some(v) = e.variants.iter().find(|v| v.is_default) {
                return format!("{}::{}", class, type_name(&v.name));
            }
        }
        die(self.line, &format!("no default value for `{}`", show(t)))
    }

    // ---- names and scopes ----

    fn live(&self, ruby: &str, rust: &str) -> bool {
        let outer = self.scopes.iter().take(self.scopes.len() - 1).any(|s| s.names.iter().any(|x| x.ruby == ruby));
        let last = &self.scopes[self.scopes.len() - 1];
        let other = last.names.iter().any(|x| x.ruby == ruby && (x.rust != rust || x.pinned || self.cx.held.borrow().contains(rust)));
        outer || other || self.scopes.iter().any(|s| s.drops.iter().any(|d| d == ruby))
    }

    fn declare(&mut self, name: &str, is_mut: bool, at: usize) -> String {
        self.is_bound(at);
        let mut base = ident(name);
        if base.len() == 2 && base.starts_with('_') && is_digits(&base[1..]) {
            base = format!("_{}", base); // `_1` belongs to Ruby
        }
        // `me` is self where that has to be a cell, and these are Gen::temp's.
        if base == "me" || base.strip_prefix("tmp_").is_some_and(is_digits) {
            base.push('_');
        }
        if self.same_names {
            let last = self.scopes.len() - 1;
            if let Some(n) = self.scopes[last].names.iter().rev().find(|n| n.rust == name) {
                return n.ruby.clone();
            }
        }
        let mut cand = base.clone();
        let mut n = 2;
        loop {
            // `me` is the cell a method's own `self` lives in, and nothing else.
            let clash = cand == "me" || cand == self.self_name || if self.unique { self.taken.contains(&cand) } else { self.live(&cand, name) };
            if !clash {
                break;
            }
            cand = format!("{}_{}", base, n);
            n += 1;
        }
        self.taken.insert(cand.clone());
        self.stateless.remove(&cand);
        let last = self.scopes.len() - 1;
        self.scopes[last].names.push(Name { rust: name.to_string(), ruby: cand.clone(), is_mut, at, pinned: false });
        cand
    }

    // Declares a pattern's variable, noting whether this scope now owns something droppable.
    fn declare_pat(&mut self, p: &Pat, name: &str, is_mut: bool) -> String {
        let ruby = self.declare(name, is_mut, p.id);
        let t = self.cx.full(&self.cx.types[p.id]);
        if self.needs_drop(&t) {
            self.on_exit(&ruby, &t);
        }
        ruby
    }

    // Rust.drop looks at values, and a value does not say whether it was only borrowed. For the
    // likes of `(&T, T)` or `Result<Option<u8>, T>` this spells out which parts to drop: [false, true].
    fn drop_parts(&mut self, t: &Ty) -> Option<String> {
        if !self.lends(t, false) {
            return None;
        }
        if !self.needs_drop(t) {
            return Some("false".to_string());
        }
        let mut parts = Vec::new();
        for a in payload(t) {
            let part = self.drop_parts(&a);
            let plain = if self.needs_drop(&a) { "true" } else { "false" };
            parts.push(part.unwrap_or(plain.to_string()));
        }
        Some(format!("[{}]", parts.join(", ")))
    }

    // Is there a reference to something droppable, or something not to touch, among the library types that make up `t`?
    fn lends(&mut self, t: &Ty, inside: bool) -> bool {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => inside && self.needs_drop(x) || self.lends(x, true),
            // An Option with nothing to drop in it may be somebody else's by now, too: dropping empties it.
            Ty::Con(n, args) => {
                // And a long list with nothing in it to drop is not worth walking through each time.
                const PASSED_BY: [&str; 12] = ["Option", "Result", "Poll", "Cow", "Bound", "ControlFlow", "Vec", "VecDeque", "HashMap", "BTreeMap", "HashSet", "BTreeSet"];
                !self.cx.is_user(n) && args.iter().any(|a| self.lends(a, true) || PASSED_BY.contains(&con_name(&strip(a)).as_str()) && !self.needs_drop(a))
            }
            _ => false,
        }
    }

    fn drop_value(&mut self, s: &str, t: &Ty) -> String {
        match self.drop_parts(t) {
            Some(parts) => format!("Rust.drop_parts({}, {})", s, parts),
            None => format!("Rust.drop({})", s),
        }
    }

    // `x = Rust.drop(x)`, for a variable that on_exit was told about.
    fn drop_name(&self, ruby: &str) -> String {
        match self.shapes.get(ruby) {
            Some(parts) => format!("{} = Rust.drop_parts({}, {})", ruby, ruby, parts),
            None => format!("{} = Rust.drop({})", ruby, ruby),
        }
    }

    // The same where something may look at the variable again if the destructor panics: it is empty by then.
    fn drop_now(&self, ruby: &str) -> String {
        if !self.destructors {
            return self.drop_name(ruby);
        }
        let taken = emptied(&[ruby.to_string()]);
        match self.shapes.get(ruby) {
            Some(parts) => format!("Rust.drop_parts({}, {})", taken, parts),
            None => format!("Rust.drop({})", taken),
        }
    }

    // For the end of a scope with this body. Where `next`, `break` or `return` leave several `ensure`s at once, Ruby
    // runs them all a second time if one of them raises.
    fn drops_after(&self, body: &str, names: &Vec<String>) -> Vec<String> {
        let jumps = || body.lines().any(|l| l.trim_start() == "ensure") && body.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| ["next", "break", "return"].contains(&w));
        // And all variables called `_x` are one.
        let shared = || self.risky.contains("drop") && names.iter().any(|n| n.starts_with('_'));
        if !self.destructors || !shared() && !jumps() {
            return self.drop_names(names);
        }
        let mut out = Vec::new();
        for run in names.chunk_by(|a, b| !self.shapes.contains_key(a) && !self.shapes.contains_key(b)) {
            out.push(if run.len() == 1 { self.drop_now(&run[0]) } else { format!("Rust.drop_each({})", emptied(run)) });
        }
        out
    }

    // The same for several. A destructor that panics does not keep the others from running, so where
    // there are destructors they go in one call: `b = a = Rust.drop_all(b, a)`.
    fn drop_names(&self, names: &Vec<String>) -> Vec<String> {
        if !self.destructors {
            return names.iter().map(|n| self.drop_name(n)).collect();
        }
        let mut out = Vec::new();
        for run in names.chunk_by(|a, b| !self.shapes.contains_key(a) && !self.shapes.contains_key(b)) {
            out.push(if run.len() == 1 { self.drop_name(&run[0]) } else { format!("{} = Rust.drop_all({})", run.join(" = "), run.join(", ")) });
        }
        out
    }

    fn on_exit(&mut self, ruby: &str, t: &Ty) {
        match self.drop_parts(t) {
            Some(parts) => self.shapes.insert(ruby.to_string(), parts),
            None => self.shapes.remove(ruby),
        };
        let last = self.scopes.len() - 1;
        if self.scopes[last].drops.iter().any(|d| d == ruby) {
            return;
        }
        self.scopes[last].drops.push(ruby.to_string());
    }

    // `at` will hold a pointer to the variable `ruby`, for as long as that is in scope.
    pub fn pin(&mut self, ruby: &str, at: &str) {
        for s in self.scopes.iter_mut().rev() {
            if let Some(n) = s.names.iter_mut().rev().find(|n| n.ruby == ruby) {
                n.pinned = true;
                if !s.places.iter().any(|p| p == at) {
                    s.places.push(at.to_string());
                }
                return;
            }
        }
    }

    // Something looks at the variable `ruby` through a closure, and still should when the program has
    // another of the same name.
    fn keep_name(&mut self, ruby: &str) {
        for s in self.scopes.iter_mut().rev() {
            if let Some(n) = s.names.iter_mut().rev().find(|n| n.ruby == ruby) {
                n.pinned = true;
                return;
            }
        }
    }

    // Which pattern made this variable, and is it a `mut` one?
    pub fn declared(&self, name: &str) -> Option<(usize, bool)> {
        self.named(name).map(|n| (n.at, n.is_mut))
    }

    pub fn name_of(&self, name: &str) -> Option<String> {
        self.named(name).map(|n| n.ruby.clone())
    }

    fn named(&self, name: &str) -> Option<&Name> {
        for s in self.scopes.iter().rev() {
            if s.names.is_empty() {
                continue; // most of them
            }
            for n in s.names.iter().rev() {
                if n.rust == name {
                    return Some(n);
                }
            }
        }
        if !name.contains('#') {
            return None;
        }
        for (name, limit) in self.cx.meanings(name) {
            for s in self.scopes.iter().rev() {
                if let Some(n) = s.names.iter().rev().find(|n| n.rust == name && n.at < limit) {
                    return Some(n);
                }
            }
        }
        None
    }

    pub fn temp(&mut self) -> String {
        self.temp_count += 1;
        format!("tmp_{}", self.temp_count)
    }

    // Leaves the innermost scope, dropping what it owns even on early exits and panics.
    fn close_scope(&mut self, body: String, in_method: bool) -> String {
        let mut scope = self.scopes.pop().unwrap();
        let mut body = body;
        if !scope.places.is_empty() {
            scope.places.dedup();
            body = format!("{} = nil\n{}", scope.places.join(" = "), body);
        }
        if scope.drops.is_empty() {
            return body;
        }
        let drops = self.drops_after(&body, &scope.drops.iter().rev().cloned().collect());
        if in_method {
            return format!("ensure!{}\nensure\n{}", indent(&body), indent(&drops.join("\n")));
        }
        format!("begin\n{}\nensure\n{}\nend", indent(&body), indent(&drops.join("\n")))
    }

    // ---- statements ----

    fn listen(&mut self, e: &Expr) {
        self.quiet = self.is_quiet(e);
    }

    // True if no two RefCell borrows can overlap while this expression runs.
    fn is_quiet(&self, e: &Expr) -> bool {
        // Only what borrows here will ever ask.
        let mut borrows = false;
        walk(e, &mut |x| {
            if let ExprKind::Method(_, m, _, _) = &x.kind {
                borrows = borrows || m == "borrow" || m == "borrow_mut";
            }
        });
        if !borrows {
            return true;
        }
        let mut shared = 0;
        let mut unique = 0;
        let mut loud = false;
        walk(e, &mut |x| match &x.kind {
            // `Ref::clone(&x.borrow())` is about the guard itself.
            ExprKind::Path(p) if p.segs.len() > 1 && ["Ref", "RefMut"].contains(&p.segs[p.segs.len() - 2].as_str()) => loud = true,
            ExprKind::Method(_, m, _, _) => {
                let user = match self.cx.res.get(&x.id) {
                    Some(r) => self.cx.sigs[r.callee.sig].user,
                    None => true,
                };
                if user {
                    loud = loud || self.loud.contains(m);
                } else if m == "borrow_mut" || m == "try_borrow_mut" {
                    unique += 1;
                } else if m == "borrow" || m == "try_borrow" {
                    shared += 1;
                }
            }
            ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                Some(c) => {
                    let s = &self.cx.sigs[c.sig];
                    loud = loud || (s.user && self.loud.contains(&s.name));
                }
                None => {
                    let ctor = match &f.kind {
                        ExprKind::Path(p) => p.canon[p.canon.len() - 1].chars().next().unwrap().is_uppercase() || p.canon.len() > 1,
                        _ => false,
                    };
                    loud = loud || !ctor;
                }
            },
            ExprKind::Await(_) => loud = true,
            _ => {}
        });
        !loud && (unique == 0 || unique + shared == 1)
    }

    fn drop_temps(&mut self, mark: usize) -> Vec<String> {
        let mut out = Vec::new();
        while self.temps.len() > mark {
            let t = self.temps.pop().unwrap();
            out.push(self.drop_now(&t));
        }
        out
    }

    // A block in the middle of an expression. Before 2024 the temporaries of its last line were those of
    // the whole statement around it.
    fn open_block(&mut self, b: &Block) -> String {
        self.open_tail = true;
        self.block_body(b)
    }

    fn block_body(&mut self, b: &Block) -> String {
        let open = std::mem::take(&mut self.open_tail);
        let known = self.mark();
        self.scopes.push(Scope::default());
        let outer_quiet = self.quiet;
        let mut lines: Vec<String> = std::mem::take(&mut self.prologue);
        lines.extend(std::mem::take(&mut self.takes));
        for s in &b.stmts {
            let mark = self.temps.len();
            match s {
                Stmt::Let(pat, ty, init, els) => {
                    if let (Some(x), true) = (init, self.binds_mut(pat)) {
                        self.mark_written(x);
                    }
                    if let (None, Some(e)) = (ty, init) {
                        self.note_items(e);
                    }
                    let told = self.told_of(pat, init);
                    lines.push(self.let_stmt(pat, init, els));
                    self.learn_let(pat, told)
                }
                Stmt::Expr(e) => {
                    lines.push(self.stmt(e));
                    self.learn_from(e, b);
                }
            }
            lines.extend(std::mem::take(&mut self.prologue));
            lines.extend(std::mem::take(&mut self.takes));
            let done = self.drop_temps(mark);
            let leaves = match s {
                Stmt::Expr(e) => self.cx.expr_diverges(e),
                _ => false,
            };
            if !leaves {
                lines.extend(done);
            }
        }
        // Written out, `println!` is a block with a statement in it: its temporaries end there.
        let prints = |e: &Expr| matches!(&e.kind, ExprKind::Macro(name, _) if ["println", "print", "eprintln", "eprint"].contains(&name.as_str()));
        if let Some(e) = b.tail.as_ref().filter(|e| prints(e)) {
            let mark = self.temps.len();
            lines.push(self.stmt(e));
            lines.extend(std::mem::take(&mut self.prologue));
            lines.extend(std::mem::take(&mut self.takes));
            lines.extend(self.drop_temps(mark));
        } else if let Some(e) = &b.tail {
            let mark = self.temps.len();
            let depth = self.scopes.len() - 1;
            let owned = self.scopes[depth].drops.len();
            self.listen(e);
            self.standing = e.id;
            let old = self.cx.edition(e.id) < 2024;
            lines.push(match &e.kind {
                ExprKind::Block(b) if old => self.open_block(b),
                ExprKind::Block(b) => self.block_body(b),
                _ => self.val(e),
            });
            // Temporaries in a tail expression used to outlive the block's own variables. (Not operands that wait for
            // the others: these are gone first if one of those panics.)
            let (waiting, late): (Vec<String>, Vec<String>) = if old {
                self.scopes[depth].drops.split_off(owned).into_iter().partition(|d| self.operands.contains(d))
            } else {
                Default::default()
            };
            if open && old {
                self.scopes[depth - 1].drops.extend(late);
                self.scopes[depth].drops.extend(waiting);
            } else if old {
                self.temps.truncate(mark);
                for (i, t) in late.into_iter().enumerate() {
                    self.scopes[depth].drops.insert(i, t);
                }
                self.scopes[depth].drops.extend(waiting);
            } else {
                self.temps.truncate(mark);
            }
        }
        self.quiet = outer_quiet;
        self.back_to(known);
        lines.retain(|l| !l.is_empty());
        self.close_scope(lines.join("\n"), false)
    }

    // An expression standing where a block could: an arm, a closure body, an else branch.
    fn body_of(&mut self, e: &Expr) -> String {
        if let ExprKind::Block(b) = &e.kind {
            return self.block_body(b);
        }
        let tail = match &e.kind {
            ExprKind::Tuple(items) if items.is_empty() => None,
            _ => Some(Box::new(e.clone())),
        };
        let stmts = Vec::new();
        self.block_body(&Block { stmts, tail })
    }

    fn let_stmt(&mut self, pat: &Pat, init: &Option<Expr>, els: &Option<Block>) -> String {
        let text = self.let_text(pat, init, els);
        if let (PatKind::Bind(name, _, _, None), Some(e)) = (&pat.kind, init) {
            if let (true, Some(n)) = (is_con(&self.ty(e), "Iter"), self.name_of(name)) {
                self.iters.insert(n, e.clone());
            }
        }
        text
    }

    // The temporaries in `let x = &make();` or `let x = Holder { it: &make() };` that live as long as x would.
    fn extend_temps(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Ref(_, x) => {
                self.extend_place(x);
                self.extend_temps(x);
            }
            ExprKind::Cast(x, _) => self.extend_temps(x),
            ExprKind::Tuple(items) | ExprKind::Array(items, _) => items.iter().for_each(|x| self.extend_temps(x)),
            ExprKind::Struct(_, fields, _) => fields.iter().for_each(|f| self.extend_temps(&f.value)),
            ExprKind::Call(f, args) if matches!(&f.kind, ExprKind::Path(p) if self.cx.calls.get(&f.id).is_none() && self.cx.ctor(&p.canon).is_some()) => args.iter().for_each(|x| self.extend_temps(x)),
            ExprKind::Block(Block { tail: Some(x), .. }) => self.extend_temps(x),
            ExprKind::If(_, a, Some(b)) => {
                if let Some(x) = &a.tail {
                    self.extend_temps(x);
                }
                self.extend_temps(b);
            }
            _ => {}
        }
    }

    // `&make().field[0]` keeps all that make() gave.
    fn extend_place(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Field(x, _) | ExprKind::Index(x, _) => self.extend_place(x),
            ExprKind::Unary(op, x) if op == "*" => self.extend_place(x),
            _ => {
                self.extended.insert(e.id, self.scopes.len() - 1);
            }
        }
    }

    // Gets to a place, but does not look at what is there.
    fn go_to(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(_) => String::new(),
            // What a field was taken of goes at the end of the statement if nobody else has it.
            ExprKind::Field(x, _) if !self.runs_deref(e) && (self.is_place(x) || !self.any_drop) => self.go_to(x),
            ExprKind::Unary(op, x) if op == "*" && (matches!(self.own_ty(x), Ty::Ref(_) | Ty::RefMut(_)) || is_con(&self.own_ty(x), "*ptr")) => if self.is_place(x) { self.go_to(x) } else { self.expr(x) },
            _ => self.expr(e),
        }
    }

    fn let_text(&mut self, pat: &Pat, init: &Option<Expr>, els: &Option<Block>) -> String {
        let e = match init {
            Some(e) => e,
            None => {
                // `let (a, b);`: they get their values later, one by one.
                let mut names = Vec::new();
                walk_binds(pat, &mut |p, name| names.push(self.declare_pat(p, name, true)));
                return if names.is_empty() { String::new() } else { format!("{} = nil", names.join(" = ")) };
            }
        };
        self.listen(e);
        if self.any_drop {
            if binds_by_ref(pat) {
                self.extend_place(e);
            }
            self.extend_temps(e);
        }
        if let PatKind::Wild = &pat.kind {
            // `let _ = x` does not move; `let _ = f()` drops at once.
            if self.is_place(e) {
                return self.go_to(e);
            }
            let t = self.own_ty(e);
            let v = self.kept_val(e);
            return if self.needs_drop(&t) { self.drop_value(&v, &t) } else { v };
        }
        if let Some(b) = els {
            let depth = self.scopes.len() - 1;
            let owned = self.scopes[depth].drops.len();
            let v = self.subject(e, pat);
            // Everything made for this is gone before the `else`.
            let made: Vec<String> = self.scopes[depth].drops[owned..].iter().rev().cloned().collect();
            let mut held = Vec::new();
            held.append(&mut self.takes);
            let mut other = self.drop_names(&made);
            other.push(self.block_body(b));
            return format!("unless {}\n{}\nend", self.test_item(e, &v, pat), indent(&other.join("\n")));
        }
        self.eats = false;
        self.holds = false;
        if let PatKind::Bind(name, m, RefKind::Move, None) = &pat.kind {
            let v = self.kept_val(e);
            let ruby = self.declare_pat(pat, name, *m);
            if self.eats && matches!(&e.kind, ExprKind::Closure(_, _, _)) { self.single_use.insert(ruby.clone()) } else { self.single_use.remove(&ruby) };
            if !self.holds && !*m && matches!(&e.kind, ExprKind::Closure(_, _, _)) { self.stateless.insert(ruby.clone()); }
            return format!("{} = {}", ruby, v);
        }
        if let PatKind::Bind(name, _, by, None) = &pat.kind {
            let waiting = |g: &Gen| g.scopes.iter().map(|s| s.drops.len()).sum::<usize>();
            let before = waiting(self);
            let v = if *by == RefKind::Mut { self.mutref(e) } else if self.is_place(e) { self.expr(e) } else { self.val(e) };
            let kept = waiting(self) > before; // `let ref mut x = make();` has a variable for what was made
            let ruby = self.declare(name, false, pat.id);
            let t = self.own_ty(e);
            if !kept && !self.is_place(e) && self.needs_drop(&t) {
                self.on_exit(&ruby, &t); // `let ref x = make();`
            }
            return format!("{} = {}", ruby, v);
        }
        if let PatKind::Tuple(items) = &pat.kind {
            if items.is_empty() {
                return self.val(e);
            }
            let kept = items.iter().any(|i| {
                let t = self.cx.full(&self.cx.types[i.id]);
                self.any_drop && binds_by_ref(i) || matches!(i.kind, PatKind::Wild) && self.needs_drop(&t)
            });
            if self.all_simple(items) && (kept || self.any_drop && binds_by_ref(pat)) && self.is_place(e) {
                // Only the parts with a name move; the rest stays where it is, and so does what is a `ref`.
                let from = self.expr(e);
                let mut moves = Vec::new();
                for (at, i) in items.iter().enumerate() {
                    if !matches!(i.kind, PatKind::Wild) {
                        let t = self.cx.full(&self.cx.types[i.id]);
                        let part = if self.needs_drop(&t) && !binds_by_ref(i) { format!("{}.move_out({})", atom(&from), at) } else { format!("{}[{}]", atom(&from), at) };
                        moves.push(format!("{} = {}", self.pat(i), part));
                    }
                }
                return moves.join("\n");
            }
            // With a `ref` in there, the whole tuple stays.
            let whole = self.any_drop && binds_by_ref(pat) && !self.is_place(e) && { let t = self.own_ty(e); self.needs_drop(&t) };
            if self.all_simple(items) && !whole {
                let v = self.kept_val(e);
                let mut names = Vec::new();
                let mut rest = String::new();
                for i in items {
                    let t = self.cx.full(&self.cx.types[i.id]);
                    if matches!(i.kind, PatKind::Wild) && !self.is_place(e) && self.needs_drop(&t) {
                        // Nobody wants this part of a value that is gone after this line.
                        names.push(self.temp());
                        rest.push_str(&format!("\n{}", self.drop_value(&names[names.len() - 1], &t)));
                        continue;
                    }
                    names.push(self.pat(i));
                }
                if let ExprKind::Tuple(parts) = &e.kind {
                    if parts.len() > 1 {
                        return format!("{} = {}{}", names.join(", "), &v[6..v.len() - 1], rest);
                    }
                }
                if names.len() == 1 {
                    return format!("{} = {}[0]{}", names[0], atom(&v), rest);
                }
                return format!("{} = {}{}", names.join(", "), v, rest);
            }
        }
        let v = if matches!(pat.kind, PatKind::Bind(_, _, RefKind::Move, Some(_))) && !self.is_place(e) {
            self.keep_whole = true; // `let whole @ (_, n) = make();`
            self.val(e)
        } else {
            self.subject(e, pat)
        };
        if spread(pat).len() > 1 {
            return self.test_pat(&v, pat);
        }
        let mut from = None;
        if let (PatKind::Bind(_, _, RefKind::Move, Some(_)), true, false) = (&pat.kind, self.is_place(e), self.keep_whole) {
            // `let whole @ (_, n) = x;`
            from = Some(if let ExprKind::Path(_) = &e.kind { format!("{} = nil", self.expr(e)) } else { self.move_out(e) });
        }
        let p = self.pat(pat);
        self.takes.extend(from);
        format!("{} => {}", atom(&v), p)
    }

    fn all_simple(&self, items: &Vec<Pat>) -> bool {
        items.iter().all(|p| match &p.kind {
            PatKind::Bind(_, _, _, None) => !self.needs_ref(p),
            PatKind::Wild => true,
            _ => false,
        })
    }

    fn stmt(&mut self, e: &Expr) -> String {
        match &e.kind {
            // `{ x };` moves x, and there it ends.
            ExprKind::Block(b) if self.is_hollow(e) || !self.needs_drop(&self.own_ty(e)) => return self.block_body(b),
            ExprKind::Method(recv, name, _, args) if name == "insert" && args.len() == 2 => {
                let res = self.cx.res[&e.id].clone();
                let owner = con_name(&res.recv);
                let t = self.cx.full(&res.recv);
                if (owner == "HashMap" && !self.asks_capacity || owner == "BTreeMap") && !self.needs_drop(&t) {
                    self.listen(e);
                    let r = self.receiver(recv, &res, SelfKind::Mut);
                    let k = self.val(&args[0]);
                    return format!("{}[{}] = {}", atom(&r), k, self.val(&args[1]));
                }
            }
            _ => {}
        }
        self.listen(e);
        let t = self.own_ty(e);
        let place = self.is_place(e) && !self.needs_drop(&t); // `x;` moves x, too
        self.standing = e.id;
        let s = if place { self.expr(e) } else { self.val_or_junk(e) };
        let flows = match &e.kind {
            ExprKind::If(_, _, None) | ExprKind::While(_, _, _) | ExprKind::For(_, _, _, _) => true,
            _ => self.cx.expr_diverges(e),
        };
        if !place && !flows && self.needs_drop(&t) {
            return self.drop_value(&s, &t);
        }
        s
    }

    // ---- patterns ----

    fn needs_ref(&self, p: &Pat) -> bool {
        let by = self.cx.ref_binds.get(&p.id);
        let t = self.cx.full(&self.cx.types[p.id]);
        if let (Some(RefKind::Ref), Ty::Ref(x)) = (by, &t) {
            return self.is_placed(x); // somebody asks where such a thing is
        }
        if by != Some(&RefKind::Mut) {
            return false;
        }
        match t {
            Ty::RefMut(t) => self.kind(&t) != Kind::InPlace,
            _ => false,
        }
    }

    // `Some(&mut x)`: the binding is the value behind the cell.
    fn reads_cell(&self, p: &Pat) -> bool {
        match (&p.kind, self.cx.full(&self.cx.types[p.id])) {
            (PatKind::Ref(_), Ty::RefMut(t)) => self.kind(&t) != Kind::InPlace,
            (PatKind::Ref(_), Ty::Ref(t)) => self.is_placed(&t),
            _ => false,
        }
    }

    fn holder(&mut self, holder: &mut String) {
        if holder.is_empty() {
            *holder = self.temp();
        }
    }

    // A pattern below the top: what it looks at may still be in its cell.
    fn nested(&mut self, p: &Pat) -> String {
        let s = self.pat(p);
        let t = self.cx.full(&self.cx.types[p.id]);
        let cell = self.cx.behind_mut.contains(&p.id) && self.kind(&t) != Kind::InPlace || self.cx.behind_ref.contains(&p.id) && self.is_placed(&t);
        if cell { format!("Rust::Cellular[{}]", s) } else { s }
    }

    fn sub_pat(&mut self, p: &Pat, holder: &mut String, key: &str) -> String {
        if self.needs_ref(p) {
            if let PatKind::Bind(name, _, _, sub) = &p.kind {
                self.holder(holder);
                let ruby = self.declare(name, false, p.id);
                self.prologue.push(format!("{} = {}.ref_at({})", ruby, holder, key));
                if let Some(s) = sub {
                    return self.nested(s);
                }
            }
            return "_".to_string();
        }
        if self.reads_cell(p) {
            if let PatKind::Ref(inner) = &p.kind {
                let s = self.pat(inner);
                // The keys of a map come without a place even where somebody asks for those of others.
                let shared = matches!(self.cx.full(&self.cx.types[p.id]), Ty::Ref(_));
                match &inner.kind {
                    PatKind::Bind(_, _, _, None) if shared => {
                        self.prologue.push(format!("{} = Rust.deref({})", s, s));
                        return s;
                    }
                    PatKind::Lit(_) | PatKind::Range(_, _, _) if shared => return format!("(Rust::Cellular[{}] | {})", s, s),
                    _ => {}
                }
                return format!("Rust::Cellular[{}]", s);
            }
        }
        if self.cx.behind_mut.contains(&p.id) || self.cx.behind_ref.contains(&p.id) {
            return self.nested(p);
        }
        // `state @ State::Open { .. }` takes all of it, too.
        if let (PatKind::Bind(_, _, _, sub), false) = (&p.kind, self.keep_whole) {
            let t = self.cx.full(&self.cx.types[p.id]);
            let rest = sub.as_ref().is_some_and(|s| matches!(&s.kind, PatKind::Rest));
            if !rest && self.needs_drop(&t) {
                self.holder(holder);
                self.takes.push(format!("{}.move_out({})", holder, key));
            }
        }
        let s = self.pat(p);
        match &p.kind {
            PatKind::Or(_) => format!("({})", s),
            _ => s,
        }
    }

    fn pat_seq(&mut self, items: &Vec<Pat>, holder: &mut String, array: bool) -> String {
        let mut parts = Vec::new();
        let rest = items.iter().position(|p| match &p.kind {
            PatKind::Rest => true,
            PatKind::Bind(_, _, _, Some(s)) => match &s.kind {
                PatKind::Rest => true,
                _ => false,
            },
            _ => false,
        });
        for (i, p) in items.iter().enumerate() {
            let key = match rest {
                Some(r) if i > r => format!("-{}", items.len() - i),
                _ => i.to_string(),
            };
            let window = match self.cx.full(&self.cx.types[p.id]) {
                Ty::RefMut(_) => true,
                Ty::Ref(_) => self.cx.low,
                _ => false,
            };
            if let (PatKind::Bind(name, _, _, Some(_)), true, true) = (&p.kind, rest == Some(i), window) {
                // `rest @ ..` of a `&mut [T]` is a window, not a copy. So it is of a `&[T]`, where somebody may ask for its address.
                self.holder(holder);
                let ruby = self.declare(name, false, p.id);
                self.prologue.push(format!("{} = {}.slice_mut({}...{}.size - {})", ruby, holder, i, holder, items.len() - i - 1));
                parts.push("*".to_string());
                continue;
            }
            let t = self.cx.full(&self.cx.types[p.id]);
            if let (PatKind::Bind(name, m, _, Some(_)), true, true) = (&p.kind, rest == Some(i), !self.keep_whole && self.needs_drop(&t)) {
                self.holder(holder);
                self.takes.push(format!("{}.move_rest({}, {})", holder, i, items.len() - i - 1));
                parts.push(format!("*{}", self.declare_pat(p, name, *m)));
                continue;
            }
            let taken = self.takes.len();
            parts.push(self.sub_pat(p, holder, &key));
            if array && self.takes.len() > taken && !matches!(p.kind, PatKind::Bind(_, _, _, None)) {
                self.holder(holder);
                self.takes.push(format!("{}.broken_at({})", holder, key));
            }
        }
        parts.join(", ")
    }

    fn pat(&mut self, p: &Pat) -> String {
        if matches!(&p.kind, PatKind::TupleStruct(_, _) | PatKind::Struct(_, _)) && self.binds_mut(p) {
            let t = self.cx.full(&self.cx.types[p.id]);
            self.poke(&t);
        }
        let mut holder = String::new();
        let s = match &p.kind {
            PatKind::Wild => "_".to_string(),
            PatKind::Rest => "*".to_string(),
            PatKind::Ref(inner) => {
                let outer = std::mem::replace(&mut self.under_ref, true);
                let s = self.pat(inner);
                self.under_ref = outer;
                return s;
            }
            PatKind::Bind(name, m, _, sub) => match sub {
                Some(s) => {
                    if let PatKind::Rest = &s.kind {
                        return format!("*{}", self.declare(name, *m, p.id));
                    }
                    let inner = self.nested(s);
                    format!("{} => {}", atom(&inner), self.declare_pat(p, name, *m))
                }
                None => {
                    let ruby = self.declare_pat(p, name, *m);
                    let t = self.cx.full(&self.cx.types[p.id]);
                    if self.is_copy_object(&t) && (*m || !self.under_ref) {
                        self.takes.push(format!("{} = {}", ruby, self.copied(&ruby, &t)));
                    }
                    ruby
                }
            },
            PatKind::Lit(e) => {
                let s = self.expr(e);
                if con_name(&self.ty(e)) == "f32" { format!("^({})", s) } else { s }
            }
            PatKind::Range(lo, hi, incl) => {
                let a = match lo {
                    Some(e) => self.expr(e),
                    None => String::new(),
                };
                let b = match hi {
                    Some(e) => self.expr(e),
                    None => String::new(),
                };
                // Ruby takes literals as they are, constants only pinned.
                let named = [lo, hi].iter().any(|e| matches!(e, Some(e) if !matches!(&e.kind, ExprKind::Int(_, _) | ExprKind::Char(_) | ExprKind::Unary(_, _))));
                format!("{}({}{}{})", if named { "^" } else { "" }, a, if *incl || b.is_empty() { ".." } else { "..." }, b)
            }
            PatKind::Tuple(items) if items.is_empty() => "nil".to_string(),
            PatKind::Tuple(items) if items.len() == 1 && matches!(items[0].kind, PatKind::Rest) => "_".to_string(), // even of ()
            PatKind::Tuple(items) | PatKind::Slice(items) => {
                let inner = self.pat_seq(items, &mut holder, matches!(p.kind, PatKind::Slice(_)));
                format!("[{}]", inner)
            }
            PatKind::Path(path) => match self.cx.ctor(&path.canon) {
                Some(c) => self.ctor_pat(&c),
                None => {
                    let e = Expr { id: p.id, line: p.line, kind: ExprKind::Path(path.clone()) };
                    let s = self.path_const(&e, path);
                    // To Ruby, a range as a pattern is anything inside it.
                    if is_range(&self.ty(&e)) { format!("^({}.method(:==))", s) } else { format!("^({})", s) }
                }
            },
            PatKind::TupleStruct(segs, items) => {
                let c = self.cx.ctor(segs).unwrap();
                let name = self.ctor_pat(&c);
                let blank = items.iter().all(|i| match &i.kind {
                    PatKind::Wild | PatKind::Rest => true,
                    _ => false,
                });
                if blank { name } else {
                    let inner = self.pat_seq(items, &mut holder, false);
                    format!("{}[{}]", name, inner)
                }
            }
            PatKind::Struct(segs, fields) => {
                let t = self.cx.full(&self.cx.types[p.id]);
                let c = self.cx.braces_ctor(segs, Some(&t)).unwrap();
                let class = self.ctor_pat(&c);
                let mut parts = Vec::new();
                for f in fields {
                    let name = ident(&f.name);
                    let s = self.sub_pat(&f.pat, &mut holder, &format!(":{}", name));
                    if s == "_" {
                        continue;
                    }
                    let name = if is_range(&c.ty) { f.name.clone() } else { name };
                    parts.push(if s == name { format!("{}:", name) } else { format!("{}: {}", name, s) });
                }
                if is_range(&c.ty) {
                    return if parts.is_empty() { "_".to_string() } else { format!("{{{}}}", parts.join(", ")) };
                }
                if parts.is_empty() { class } else { format!("{}[{}]", class, parts.join(", ")) }
            }
            PatKind::Or(alts) => {
                let mut parts = Vec::new();
                for a in alts {
                    parts.push(self.pat(a));
                }
                parts.join(" | ")
            }
        };
        if holder.is_empty() { s } else { format!("{} => {}", s, holder) }
    }

    // Patterns always name the general class; specialised versions inherit from it.
    fn ctor_pat(&mut self, c: &Ctor) -> String {
        self.ctor_name(&c.ty, &c.variant, false)
    }

    pub fn ctor_name(&mut self, t: &Ty, variant: &str, exact: bool) -> String {
        let name = con_name(t);
        match name.as_str() {
            "Option" | "Result" => return variant.to_string(),
            _ => {}
        }
        let class = if self.cx.is_user(&name) {
            self.use_type(t);
            if exact { self.class_ref(&self.cx.full(t)) } else { type_name(&name) }
        } else {
            format!("Rust::{}", name)
        };
        if variant.is_empty() { class } else { format!("{}::{}", class, type_name(variant)) }
    }

    // The same for the value of `e`: `(x = list.pop)`, if it may be nil instead of None.
    fn test_item(&mut self, e: &Expr, v: &str, p: &Pat) -> String {
        let test = self.test_pat(v, p);
        let Some(item) = self.or_nil(e, v) else {
            return test;
        };
        match test.strip_prefix(&format!("({} in Some[", atom(v))).and_then(|s| s.strip_suffix("])")).filter(|s| !s.contains("| Some[")) {
            Some(name) if is_word(name) && name != "_" && name != "nil" && name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') => format!("({} = {})", name, item),
            Some(parts) if parts.starts_with(['[', '"', ':']) || parts.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit()) => format!("({} in {})", item, parts),
            _ => test,
        }
    }

    // `value in pattern`, as a condition. Ruby has no `A(x) | B(x)`, so each way of matching is
    // tried in turn.
    fn test_pat(&mut self, v: &str, p: &Pat) -> String {
        self.test_cell(v, p, "")
    }

    fn test_cell(&mut self, v: &str, p: &Pat, cell: &str) -> String {
        let alts = spread(p);
        if alts.len() == 1 {
            let p = self.peel_cell(&alts[0], cell);
            let s = self.pat(&p);
            return format!("({} in {})", atom(v), s);
        }
        let name = if is_word(v) { v.to_string() } else { self.temp() };
        let mut tests = Vec::new();
        let outer = self.same_names;
        for (i, a) in alts.iter().enumerate() {
            let before = std::mem::take(&mut self.prologue);
            let taken = std::mem::take(&mut self.takes);
            let a = self.peel_cell(a, cell);
            let s = self.pat(&a);
            self.same_names = true;
            let subject = if i == 0 && name != v { format!("({} = {})", name, v) } else { name.clone() };
            let mut acts = std::mem::replace(&mut self.prologue, before);
            acts.extend(std::mem::replace(&mut self.takes, taken));
            let test = format!("({} in {})", subject, s);
            tests.push(if acts.is_empty() { test } else { format!("({} && ({}; true))", test, acts.join("; ")) });
        }
        self.same_names = outer;
        format!("({})", tests.join(" || "))
    }

    // A block, lambda or method parameter. Anything fancy is taken apart on the first line.
    fn param(&mut self, p: &Pat, lines: &mut Vec<String>) -> String {
        match &p.kind {
            // `ref x: T` is still a T that ends here.
            PatKind::Bind(name, _, RefKind::Ref | RefKind::Mut, None) if !self.needs_ref(p) => {
                let ruby = self.declare(name, false, p.id);
                let t = match self.cx.full(&self.cx.types[p.id]) {
                    Ty::Ref(t) | Ty::RefMut(t) => *t,
                    t => t,
                };
                if self.needs_drop(&t) {
                    self.on_exit(&ruby, &t);
                }
                ruby
            }
            PatKind::Bind(name, m, _, None) if !self.needs_ref(p) => self.declare_pat(p, name, *m),
            PatKind::Wild => {
                let t = self.cx.full(&self.cx.types[p.id]);
                if self.needs_drop(&t) {
                    let name = self.temp();
                    self.on_exit(&name, &t);
                    return name;
                }
                "_".to_string()
            }
            PatKind::Ref(inner) if !self.reads_cell(p) => {
                // What is behind a `&` is not for us to drop.
                let scope = self.scopes.len() - 1;
                let before = self.scopes[scope].drops.len();
                let name = self.param(inner, lines);
                self.scopes[scope].drops.truncate(before);
                name
            }
            // `|&x|` only wants the number, and the library may well hand over just that instead of its cell.
            PatKind::Ref(inner) if matches!((&inner.kind, self.cx.full(&self.cx.types[p.id])), (PatKind::Bind(_, _, _, None), Ty::Ref(_))) && !self.needs_ref(inner) => {
                let name = self.param(inner, lines);
                lines.push(format!("{} = Rust.deref({})", name, name));
                name
            }
            PatKind::Tuple(items) if self.param_simple(p) => {
                let mut parts = Vec::new();
                let scope = self.scopes.len() - 1;
                let start = self.scopes[scope].drops.len();
                for i in items {
                    parts.push(self.param(i, lines));
                    if matches!(i.kind, PatKind::Wild | PatKind::Bind(_, _, RefKind::Ref | RefKind::Mut, None)) && self.scopes[scope].drops.len() > start {
                        // What nothing was moved out of goes after the variables, in order.
                        let d = self.scopes[scope].drops.pop().unwrap();
                        if parts[parts.len() - 1] == d { self.scopes[scope].drops.insert(start, d) } else { self.scopes[scope].drops.push(d) }
                    }
                }
                format!("({})", parts.join(", "))
            }
            _ => {
                let t = self.temp();
                let mut holder = String::new();
                let own = self.cx.full(&self.cx.types[p.id]);
                self.keep_whole = self.cx.lent.contains(&p.id);
                if self.needs_drop(&own) && !self.keep_whole {
                    self.on_exit(&t, &own);
                }
                if spread(p).len() > 1 {
                    let test = self.test_pat(&t, p);
                    lines.push(test);
                    return t;
                }
                let s = if self.reads_cell(p) { self.sub_pat(p, &mut holder, "0") } else { self.pat(p) };
                lines.push(format!("{} => {}", t, s));
                lines.extend(std::mem::take(&mut self.prologue));
                lines.extend(std::mem::take(&mut self.takes));
                t
            }
        }
    }

    fn param_simple(&self, p: &Pat) -> bool {
        match &p.kind {
            PatKind::Bind(_, _, _, None) => !self.needs_ref(p),
            PatKind::Wild => true,
            PatKind::Ref(inner) => !self.reads_cell(p) && self.param_simple(inner),
            PatKind::Tuple(items) => items.len() > 1 && items.iter().all(|i| self.param_simple(i)),
            _ => false,
        }
    }

    // ---- values, places and references ----

    // `x.0` that is x: see `through`.
    pub fn inner_place<'a>(&self, e: &'a Expr) -> &'a Expr {
        match &e.kind {
            ExprKind::Field(x, _) if self.cx.through.contains(&e.id) => match self.exact_ty(x) {
                // Of a `r: &mut AssertUnwindSafe<T>`, `r.0` is `*r`.
                Ty::Ref(_) | Ty::RefMut(_) => Box::leak(Box::new(Expr { id: e.id, line: e.line, kind: ExprKind::Unary("*".to_string(), x.clone()) })),
                _ => self.inner_place(x),
            },
            _ => e,
        }
    }

    pub fn is_place(&self, e: &Expr) -> bool {
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(p) => {
                if p.segs[0] == "self" || self.name_of(&p.segs[0]).is_some() {
                    return true;
                }
                if !self.is_const(p) || self.cx.calls.get(&e.id).is_some() {
                    return false;
                }
                // `a::b::LIMIT` in one piece, for something in a module.
                let last = p.canon[p.canon.len() - 1].rsplit("::").next().and_then(|n| n.chars().next()).unwrap_or('_');
                !last.is_lowercase() && !self.is_new_each_time(p, e)
            }
            ExprKind::Field(_, _) | ExprKind::Index(_, _) => true,
            ExprKind::Unary(op, _) => op == "*",
            _ => false,
        }
    }

    // Every mention of a `const` makes a value of its own, and one with a Drop shows it.
    fn is_new_each_time(&self, p: &Path, e: &Expr) -> bool {
        self.any_drop && !self.is_static(p) && self.has_glue(&self.cx.full(&self.cx.types[e.id]))
    }

    // Is there something with a Drop in a value of this type?
    fn has_glue(&self, t: &Ty) -> bool {
        self.inside("drop", t, &|_| true, &|x| self.cx.has_impl(x, "Drop"))
    }

    // What a mention of the constant `s` is worth: a second one of it, made without asking its `clone`.
    fn const_value(&self, s: &str, t: &Ty) -> String {
        self.dup_with(s, t, if self.has_own_clone(t) { "bit_dup" } else { "deep_dup" })
    }

    // Did the program write the `clone` of this, or of something in it?
    fn has_own_clone(&self, t: &Ty) -> bool {
        self.inside("own clone", t, &|_| true, &|x| self.cx.is_user(&con_name(x)) && self.cx.has_impl(x, "Clone"))
    }

    pub fn is_static(&self, p: &Path) -> bool {
        self.statics.contains(&p.canon[p.canon.len() - 1])
    }

    fn is_const(&self, p: &Path) -> bool {
        self.cx.consts.contains_key(&p.canon[p.canon.len() - 1])
    }

    // `e` is about to be changed or borrowed mutably, and so is every place it is a part of.
    pub fn mark_written(&mut self, e: &Expr) {
        let mut e = e;
        while let ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Unary(_, x) = &e.kind {
            self.written.insert(e.id);
            e = x;
        }
    }

    // `f`, for a place whose own derefs are the mutable kind if something is changed through it.
    fn as_written(&mut self, id: usize, f: &dyn Fn(&mut Gen) -> String) -> String {
        let by = self.written.contains(&id);
        let outer = std::mem::replace(&mut self.writing, by);
        let s = f(self);
        self.writing = outer;
        s
    }

    // What a `deref_mut` of the program's gives, a `&mut t`, as the `t` itself.
    fn twin(&mut self, s: &str, c: &Callee, t: &Ty) -> String {
        let v = if self.kind(t) == Kind::Value { ".v" } else { "" };
        let name = self.name_ref(c);
        if !self.uses_me(c) {
            return format!("{}.{}{}", atom(s), name, v);
        }
        let cell = match s.strip_suffix(".v") {
            Some(cell) => cell.to_string(),
            None if is_word(&s.replace(".", "_").replace("@", "")) => format!("Rust::Ref.new({})", get_and_set(s)),
            None => format!("Rust::Cell.temp({})", s),
        };
        format!("Rust.on({}) {{ |x, me| x.{}(me) }}{}", cell, name, v)
    }

    // One step of dereferencing, in Ruby.
    pub fn step(&mut self, s: String, from: &Ty) -> String {
        match from {
            Ty::Ref(t) if self.is_placed(t) => format!("Rust.deref({})", s),
            Ty::Ref(_) => s,
            Ty::RefMut(t) => match self.kind(t) {
                Kind::InPlace => s,
                Kind::Value => format!("{}.v", atom(&s)),
            },
            Ty::Con(n, _) if n == "Rc" || n == "Guard" || n == "Lazy" || n == "Cow" || n == "*ptr" || n == "ManuallyDrop" => format!("{}.v", atom(&s)),
            _ => {
                if self.writing {
                    if let Some(c) = self.cx.deref_callee(from, "deref_mut") {
                        let t = self.cx.deref_step(from).map(|t| self.cx.full(&t)).unwrap_or(unit());
                        return self.twin(&s, &c, &t);
                    }
                }
                if let Some(c) = self.cx.deref_callee(from, "deref") {
                    return format!("{}.{}", atom(&s), self.name_ref(&c));
                }
                s
            }
        }
    }

    fn follow(&mut self, s: String, chain: &Vec<Ty>) -> String {
        let mut s = s;
        for i in 0..chain.len() - 1 {
            let from = self.cx.full(&chain[i]);
            s = self.step(s, &from);
        }
        s
    }

    // Reads through every reference: what the operand of `==`, `+` or `{}` looks like.
    pub fn rv(&mut self, e: &Expr) -> String {
        let mut s = self.hold(e);
        let mut t = self.own_ty(e);
        loop {
            let next = match &t {
                Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                Ty::Con(n, args) if n == "Guard" => args[0].clone(),
                _ => return s,
            };
            s = self.step(s, &t);
            t = next;
        }
    }

    // Made of literals and the names of functions and constants?
    fn is_constant(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Int(_, _) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_) | ExprKind::Path(_) => true,
            ExprKind::Ref(false, x) | ExprKind::Cast(x, _) => self.is_constant(x),
            ExprKind::Tuple(items) | ExprKind::Array(items, _) => items.iter().all(|x| self.is_constant(x)),
            ExprKind::Struct(_, fields, None) => fields.iter().all(|f| self.is_constant(&f.value)),
            _ => false,
        }
    }

    // `*b` is what is in the Box, and in Ruby that is b, even if it could be dereferenced itself.
    fn is_boxed(&self, e: &Expr) -> bool {
        is_mark(&self.exact_ty(e), "Box")
    }

    // An expression that is only borrowed. If it is a fresh value somebody has to drop it later.
    pub fn hold(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        // A constant is a new value wherever it is mentioned, and if that has a destructor it shows.
        let made = match &e.kind {
            ExprKind::Path(p) => self.destructors && self.name_of(&p.segs[0]).is_none() && p.segs[0] != "self" && self.is_place(e) && !self.is_static(p),
            _ => false,
        };
        let made = made && { let t = self.own_ty(e); self.needs_drop(&t) };
        if self.is_place(e) && !made {
            return self.expr(e);
        }
        let t = self.own_ty(e);
        // `&Table { run: run::<T> }` lives in a static: nobody ever drops it.
        let constant = self.is_constant(e) && !self.cx.has_drop_glue(&t, 0);
        if constant || !self.needs_drop(&t) {
            let s = self.expr(e);
            return self.unit_value(e, s);
        }
        if self.quiet && self.is_borrow(e) {
            self.elide = true;
            let s = self.expr(e);
            self.elide = false;
            return s;
        }
        let s = self.expr(e);
        let s = if made { self.copied(&s, &t) } else { s };
        let tmp = self.temp();
        if let Some(depth) = self.extended.get(&e.id).copied() {
            let inner = self.scopes.split_off(depth + 1);
            self.lasting.insert(tmp.clone());
            self.on_exit(&tmp, &t);
            self.scopes.extend(inner);
            return format!("({} = {})", tmp, s);
        }
        self.temps.push(tmp.clone());
        self.on_exit(&tmp, &t);
        format!("({} = {})", tmp, s)
    }

    fn is_borrow(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Method(_, name, _, _) if name == "borrow" || name == "borrow_mut" => {
                self.cx.sigs[self.cx.res[&e.id].callee.sig].owner == "RefCell"
            }
            _ => false,
        }
    }

    // The expression, coerced to what its context expects.
    fn coerced(&mut self, e: &Expr) -> String {
        if self.cx.low {
            if let Some(Ty::Con(n, to)) = self.cx.expect.get(&e.id).map(|t| self.cx.exact(t)) {
                let have = self.exact_ty(e);
                if n == "*ptr" && show(&have) != show(&con1("*ptr", to[0].clone())) {
                    return self.pointer_to(e, &to[0]);
                }
                if let (true, Ty::Con(m, from)) = (n == "NonNull", &have) {
                    // A `NonNull<[T; 3]>` as a `NonNull<[T]>`, or one of a trait object.
                    if n == *m && self.cx.is_unsized(&to[0]) && show(&from[0]) != show(&to[0]) {
                        let s = self.expr(e);
                        return self.retype(s, &from[0], &to[0]);
                    }
                }
            }
        }
        let s = self.expr(e);
        self.as_expected(s, e)
    }

    fn as_expected(&mut self, s: String, e: &Expr) -> String {
        let want = match self.cx.expect.get(&e.id) {
            Some(t) => unnamed(&self.cx.exact(t)),
            None => return s,
        };
        let have = self.exact_ty(e);
        // Only `dyn Any` can tell that something is pinned.
        let named = self.cx.exact(&self.cx.types[e.id]);
        let pinned = if con_name(&strip(&want)) == "dyn Any" { if want == strip(&want) { Some(named) } else { behind(&named) } } else { None };
        if let Some(t) = pinned.filter(|t| is_mark(t, "Pin")) {
            let k = self.vtable(&t, &con("Any"));
            return format!("\u{5}{}\u{6}{}\u{7}", k, s);
        }
        if have == want {
            return s;
        }
        // What goes into a Box::new is wanted as what the Box is to hold.
        let inside = matches!(&want, Ty::Con(n, _) if n.starts_with("dyn "));
        if let (Some(a), Some(b)) = if inside { (Some(have.clone()), Some(want.clone())) } else { (behind(&have), behind(&want)) } {
            // A Box or an Arc as a trait object: its own impl, not that of what is in it.
            let name = con_name(&b);
            let object = name.starts_with("dyn ") && !is_own(&b);
            if is_own(&a) && object && (name == "dyn Any" || self.cx.own_trait(&name[4..]) && self.cx.implements(&a, &name[4..])) {
                let k = self.vtable(&a, &object_trait(&b));
                return format!("\u{5}{}\u{6}{}\u{7}", k, s);
            }
        }
        self.coerce(s, &peel(&have), &peel(&want))
    }

    // How the last field of a struct changes when that is what holds something turned into a trait object.
    fn unsized_inside(&mut self, have: &Ty, want: &Ty) -> Option<String> {
        let (Ty::Con(n, a), Ty::Con(m, b)) = (have, want) else { return None };
        if n != m || a.is_empty() || !self.cx.is_user(n) && n != "ManuallyDrop" {
            return None;
        }
        let (from, to) = (strip(&a[a.len() - 1]), strip(&b[b.len() - 1]));
        if con_name(&to).starts_with("dyn ") && !con_name(&from).starts_with("dyn ") && con_name(&from) != "_" {
            return Some(self.coerce("x".to_string(), &from, &to));
        }
        None
    }

    fn coerce(&mut self, s: String, have: &Ty, want: &Ty) -> String {
        let mut s = s;
        let mut h = have.clone();
        if let (Ty::Ref(x), Ty::RefMut(_)) = (have, want) {
            // Only a raw pointer can be made from a shared reference.
            self.wants_low = self.wants_low || self.kind(x) == Kind::Value;
        }
        let target = strip(want);
        let name = con_name(&target);
        if let Some(key) = as_key(&s, &strip(&h), &target).filter(|_| !self.derefs_to(&strip(&h), &name)) {
            return key;
        }
        // `Rc<RefCell<L>>` as `Rc<RefCell<dyn Listener<E>>>`: the cell is still the same one.
        let cell = if ["Rc", "RefCell", "Mutex", "RwLock"].contains(&name.as_str()) { cell_of_object(&strip(&h), &target) } else { None };
        if let Some((a, b)) = cell {
            if self.cx.is_user_trait(&con_name(&b)[4..]) {
                let k = self.vtable(&a, &object_trait(&b));
                let inside = if name == "Rc" { payload(&target)[0].clone() } else { target.clone() };
                let how = if !is_con(&inside, "RefCell") { "lock " } else if name == "Rc" { "rc " } else { "" };
                return format!("\u{5}{}\u{6}\u{8}{}{}\u{7}", k, how, s);
            }
        }
        if name == "Rc" && name == con_name(&h) {
            if let (Ty::Con(_, a), Ty::Con(_, b)) = (&strip(&h), &target) {
                if con_name(&b[0]).starts_with("dyn ") && !con_name(&a[0]).starts_with("dyn ") {
                    let k = self.vtable(&a[0], &object_trait(&b[0]));
                    return format!("{}.unsize {{ |x| \u{5}{}\u{6}x\u{7} }}", atom(&s), k);
                }
            }
        }
        if name.starts_with("dyn ") {
            let fname = con_name(have);
            if is_int(&fname) && is_signed(&fname) && ["dyn LowerHex", "dyn UpperHex", "dyn Binary", "dyn Octal"].contains(&name.as_str()) {
                return radix_view(&s, &fname, "x");
            }
            // What is behind the outer pointer becomes the object, and that may be a reference with an impl of
            // its own: `Box::new(&circle)`, or a `&&dyn Shape` as `&dyn Shape`.
            let object = match (have, want) {
                (Ty::Ref(x) | Ty::RefMut(x), Ty::Ref(_) | Ty::RefMut(_)) => *x.clone(),
                _ => have.clone(),
            };
            let direct = match want {
                Ty::Ref(x) | Ty::RefMut(x) => is_dyn(&peel(x)),
                _ => true,
            };
            if direct && matches!(object, Ty::Ref(_) | Ty::RefMut(_)) && self.cx.is_user_trait(&name[4..]) && self.cx.has_impl(&object, &name[4..]) {
                let k = self.vtable(&object, &object_trait(&target));
                if let (Ty::RefMut(x), true) = (&object, object == *have || matches!(have, Ty::Ref(_))) {
                    // `Box::new(&mut n)`, or `&&mut n`: the cell is itself the object, and not how to get at it.
                    if self.kind(x) == Kind::Value {
                        s = format!("Rust::Cell.temp({})", s);
                    }
                }
                return format!("\u{5}{}\u{6}{}\u{7}", k, s);
            }
            // std's `impl<W: Write> Write for &mut W` is W itself here, so the outer reference is one too many.
            while let (Ty::RefMut(x), true) = (&h, direct && matches!(want, Ty::RefMut(_))) {
                let inner = self.cx.full(x);
                if !matches!(inner, Ty::RefMut(_)) || !self.cx.forwards(&inner, &name[4..]) {
                    break;
                }
                s = self.step(s, &h);
                h = inner;
            }
            let from = strip(&h);
            let fname = con_name(&from);
            if fname.starts_with("dyn ") || fname == "Iter" && !self.cx.is_user_trait(&name[4..]) {
                return s;
            }
            let trait_name = &name[4..];
            if let (Ty::Ref(x), Ty::Ref(_), "Any") = (have, want, trait_name) {
                if let Ty::Ref(_) | Ty::RefMut(_) = &**x {
                    let k = self.vtable(x, &object_trait(&target)); // `&"x" as &dyn Any` is a &str, not a str
                    return format!("\u{5}{}\u{6}{}\u{7}", k, s);
                }
            }
            if let (Ty::Ref(_), Ty::Con(_, _), "Any") = (have, want, trait_name) {
                // `Box::new("x")` holds a &str, not a str.
                let k = self.vtable(have, &object_trait(&target));
                return format!("\u{5}{}\u{6}{}\u{7}", k, s);
            }
            if self.cx.is_user_trait(trait_name) || trait_name == "Any" || self.has_placed("dyn") || (trait_name == "Error" && self.asks_error) {
                // `Box::new(&bytes[..])` as `Box<dyn Read>`: it is the reference that can be read from.
                if have != &from && !self.cx.implements(&from, trait_name) && self.cx.implements(have, trait_name) {
                    let k = self.vtable(have, &object_trait(&target));
                    return format!("\u{5}{}\u{6}{}\u{7}", k, s);
                }
                // Auto-deref through smart pointers first: &Rc<Circle> as &dyn Shape.
                let mut cur = from.clone();
                while !self.cx.implements(&cur, trait_name) && trait_name != "Any" {
                    match self.cx.deref_step(&cur) {
                        Some(next) => {
                            s = self.step(s, &cur);
                            cur = self.cx.full(&next);
                        }
                        None => break,
                    }
                }
                if con_name(&strip(&cur)).starts_with("dyn ") {
                    return s; // it was one all along, inside something
                }
                let k = self.vtable(&strip(&cur), &object_trait(&target));
                return format!("\u{5}{}\u{6}{}\u{7}", k, s);
            }
            return s;
        }
        if let Some(inside) = self.unsized_inside(&strip(&h), &target) {
            // `Box<Holder<Circle>>` as `Box<Holder<dyn Shape>>`.
            return format!("Rust.unsize({}) {{ |x| {} }}", s, inside);
        }
        if name == "Iter" && con_name(&h) != "Iter" {
            return self.to_iter(&s, &h);
        }
        if let (true, Ty::RefMut(_), Ty::Con(_, _)) = (name == "Iter" && self.any_drop, &h, want) {
            return format!("{}.lend", atom(&s));
        }
        if name == "Range" && self.cx.is_user(&con_name(&h)) {
            // Somebody's own RangeBounds.
            let b: Vec<Callee> = ["start_bound", "end_bound"].iter().filter_map(|m| self.cx.callee(&strip(&h), m, &Vec::new())).collect();
            if b.len() == 2 {
                return format!("{}.then {{ |r| Tuple[r.{}, r.{}] }}", atom(&s), self.name_ref(&b[0]), self.name_ref(&b[1]));
            }
        }
        if name == "Future" && con_name(&h) != "Future" {
            return s;
        }
        // &mut T where T or &T is wanted, and deref coercion (&Rc<T> to &T, &String to &str).
        let mut rounds = 0;
        while rounds < 8 {
            rounds += 1;
            // One reference too many, as in `&mut &mut T` for a `&mut T`.
            let extra = match (&h, want) {
                (Ty::Ref(a) | Ty::RefMut(a), Ty::Ref(b) | Ty::RefMut(b)) => holds_mut(a) && matches!(&**b, Ty::Con(_, _)),
                _ => false,
            };
            let done = !extra && match (&h, want) {
                (Ty::RefMut(_), Ty::RefMut(b)) => self.arrived(&h, b) || !self.derefs_to(&h, &name),
                (Ty::Ref(a), Ty::Ref(b)) => self.arrived(a, b) || !self.derefs_to(&h, &name),
                (Ty::RefMut(_), _) => false,
                (Ty::Con(_, _), _) => self.arrived(&h, &target) || !self.derefs_to(&h, &name),
                _ => true,
            };
            if done {
                return s;
            }
            let next = match self.cx.deref_step(&h) {
                Some(n) => self.cx.full(&n),
                None => return s,
            };
            let outer = std::mem::replace(&mut self.writing, matches!(want, Ty::RefMut(_)));
            let own = matches!(&h, Ty::Con(n, _) if self.cx.is_user(n));
            s = self.step(s, &h);
            if own && self.writing && self.kind(&strip(&next)) == Kind::Value {
                // The cell itself is what is wanted.
                s = s.strip_suffix(".v").map(|c| c.to_string()).unwrap_or(s);
            }
            self.writing = outer;
            h = match (&h, next) {
                (_, Ty::Ref(x)) => ref_to(*x),
                (_, Ty::RefMut(x)) => Ty::RefMut(x),
                (Ty::Ref(_), n) => ref_to(n),
                (_, n) => n,
            };
            if let Ty::Ref(x) = &h {
                if let Ty::Con(_, _) = &**x {
                    if self.arrived(x, &target) {
                        return s;
                    }
                    h = *x.clone();
                }
            }
        }
        s
    }

    // `vec![Metres(1)] == [Feet(3)]`: how one of these compares with one of those. None if the two lists hold
    // the same type, which Ruby's own `==` is for.
    fn items_eq(&mut self, a: &Ty, b: &Ty) -> Option<String> {
        let item = |t: &Ty| match strip(t) {
            Ty::Con(n, args) if ["Vec", "Array", "VecDeque"].contains(&n.as_str()) => Some(strip(&args[0])),
            _ => None,
        };
        let (x, y) = (item(a)?, item(b)?);
        if show(&x) == show(&y) {
            return None;
        }
        if let Some(inner) = self.items_eq(&x, &y) {
            return Some(format!("->(a, b) {{ Rust.same_items?(a, b, {}) }}", inner));
        }
        let c = self.cx.callee(&x, "eq", &vec![y.clone()])?;
        let fits = self.cx.matches(&strip(&self.cx.sigs[c.sig].params[0]), &y, &mut HashMap::new());
        if !fits { None } else { Some(format!("->(a, b) {{ {} }}", self.call_sig(&c, "a", &vec!["b".to_string()], &con("bool")))) }
    }

    // Is a `have` what is wanted? A `W<W<u8>>` is not a `W<u8>`, if it only leads to one.
    fn arrived(&self, have: &Ty, want: &Ty) -> bool {
        let (mut cur, want) = (strip(have), strip(want));
        if con_name(&cur) != con_name(&want) {
            return false;
        }
        if show(&cur) == show(&want) {
            return true;
        }
        for _ in 0..8 {
            match self.cx.deref_step(&cur) {
                Some(n) => cur = strip(&self.cx.full(&n)),
                None => return true,
            }
            if show(&cur) == show(&want) {
                return false;
            }
        }
        true
    }

    fn derefs_to(&self, t: &Ty, name: &str) -> bool {
        let mut cur = t.clone();
        for _ in 0..8 {
            let have = con_name(&cur);
            if have == name || have == "String" && name == "str" || have == "Array" && name == "Vec" {
                return true;
            }
            match self.cx.deref_step(&strip(&cur)) {
                Some(n) => cur = self.cx.full(&n),
                None => return false,
            }
        }
        false
    }

    fn to_iter(&mut self, s: &str, t: &Ty) -> String {
        let text = self.into_items(s, t);
        if self.has_placed("iterators") && ["Vec", "Array"].contains(&con_name(t).as_str()) {
            return format!("{}.called(\"{}\")", atom(&text), iter_name("Vec", "iter", t).unwrap_or("Iter"));
        }
        text
    }

    fn into_items(&mut self, s: &str, t: &Ty) -> String {
        let own = strip(t);
        let n = con_name(&own);
        if let (true, "Vec", Ty::Con(_, a)) = (self.asks_capacity, n.as_str(), t) {
            let (size, align) = self.bytes_of(&a[0]);
            return self.owning(format!("Rust::VecIter.new({}, {}, {})", s, size, align), &con1("Iter", a[0].clone()));
        }
        if self.cx.is_user(&n) {
            if self.cx.has_impl(&own, "Iterator") {
                let items = self.cx.item_of(t).map(|x| self.cx.full(&x));
                let text = format!("Rust.iter({})", s);
                return match items { Some(x) if matches!(t, Ty::Con(_, _)) => self.owning(text, &con1("Iter", x)), _ => text };
            }
            for x in [t.clone(), own] {
                if let Some(c) = self.cx.callee(&x, "into_iter", &Vec::new()) {
                    let sig = &self.cx.sigs[c.sig];
                    let ret = self.cx.full(&crate::infer::subst(&sig.ret, &HashMap::new()));
                    let name = self.name_ref(&c);
                    let out = if self.takes_cell(&c) { format!("Rust.on({}) {{ |x, me| x.{}(me) }}", s, name) } else { format!("{}.{}", atom(s), name) };
                    return if con_name(&ret) == "Iter" || con_name(&ret) == "_" { out } else { format!("Rust.iter({})", out) };
                }
            }
        }
        if n == "Iter" {
            return s.to_string();
        }
        if n.starts_with("dyn ") {
            return format!("Rust.iter({})", s);
        }
        if n == "Rc" {
            return format!("{}.v.iter", atom(s));
        }
        if let Ty::RefMut(inner) = t {
            if self.steps_in_place(inner) {
                return self.iter_cell(s, inner);
            }
            let item = payload(inner);
            if !item.is_empty() {
                let yields = if n == "HashMap" || n == "BTreeMap" { &item[1] } else { &item[0] };
                let suffix = if self.kind(yields) == Kind::InPlace { "" } else { "_ref" };
                return format!("{}.iter_mut{}", atom(s), suffix);
            }
        }
        let owned = match t {
            Ty::Con(_, _) => self.needs_drop(t),
            _ => false,
        };
        if owned && n == "Receiver" {
            return format!("{}.into_iter", atom(s));
        }
        if owned {
            let item = self.cx.item_of(t).map(|i| self.cx.full(&i)).unwrap_or(unit());
            let fixed = if self.destructors && n != "Vec" { ".fixed" } else { "" };
            return self.owning(format!("{}.{}{}", atom(s), self.leaving(t), fixed), &con1("Iter", item));
        }
        format!("{}.{}{}", atom(s), self.leaving(t), self.limit(&atom(s), &strip(t)))
    }

    // Ruby keeps frozen copies of the Strings in a Hash or a Set; those that leave it for good must not be.
    fn leaving(&self, t: &Ty) -> &str {
        let key = match t {
            Ty::Con(n, args) if n == "HashMap" || n == "HashSet" => con_name(&args[0]),
            _ => String::new(),
        };
        if key == "String" || key == "str" { "into_iter" } else { "iter" }
    }

    // `(250u8..).iter` has to panic after 254. Nobody counts from a small number to the end of a wider
    // type, but `nth` and its like may jump there.
    fn limit(&self, s: &str, t: &Ty) -> String {
        let n = if con_name(t) == "RangeFrom" { payload(t)[0].clone() } else { unit() };
        let n = if is_nonzero(&n) { payload(&n)[0].clone() } else { n };
        let n = con_name(&n);
        if !is_int(&n) {
            return String::new();
        }
        let digits = s.strip_prefix('(').and_then(|s| s.strip_suffix("..)")).unwrap_or("");
        let small = !digits.is_empty() && digits.len() < 9 && digits.chars().all(|c| c.is_ascii_digit());
        if small && int_bits(&n) > 16 && !self.leaps { String::new() } else { format!("(:{}{})", n, if self.unchecked { ", true" } else { "" }) }
    }

    // Brings a number back into its type: `x.i32` panics if it does not fit, `x.as_i32` wraps around.
    fn fitted(&self, n: &str) -> String {
        if self.unchecked { format!("as_{}", n) } else { n.to_string() }
    }

    // A by-value use. Copies are copied; anything that will be dropped is moved for real.
    pub fn val(&mut self, e: &Expr) -> String {
        if let Some((id, map, borrow)) = self.borrowed_key.clone() {
            if id == e.id {
                self.borrowed_key = None;
                let s = self.val(e);
                return format!("Rust.stored({}, {}) {{ |k| k.{} }}", map, s, borrow);
            }
        }
        let s = self.val_or_junk(e);
        self.unit_value(e, s)
    }

    // `map["name"]` where the keys are a type of the program's own with `impl Borrow<str>`: neither
    // their hash nor their order means anything to a Ruby string. The name of `borrow`, if so.
    fn key_view(&mut self, map: &Ty, key: &Expr) -> Option<String> {
        let map = strip(&self.cx.full(map));
        if !["HashMap", "BTreeMap", "HashSet", "BTreeSet"].contains(&con_name(&map).as_str()) {
            return None;
        }
        let k = payload(&map).first().cloned()?;
        let q = strip(&self.own_ty(key));
        if !self.cx.is_user(&con_name(&k)) || !self.cx.has_impl(&k, "Borrow") || q == k {
            return None;
        }
        let id = self.cx.select(&k, "Borrow", &vec![q], "borrow")?;
        let c = self.cx.callee_at(id, &k);
        Some(self.name_ref(&c))
    }

    // The `borrow` of what is in this list, if the program wrote it and it makes text or slices.
    fn lender(&mut self, list: &Ty) -> Option<String> {
        let item = strip(&self.cx.full(payload(list).first()?));
        let lent = self.cx.lends_text(&item)?;
        let id = self.cx.select(&item, "Borrow", &vec![lent], "borrow")?;
        let c = self.cx.callee_at(id, &item);
        Some(self.name_ref(&c))
    }

    // Which `extend` each part of a tuple has, if the program wrote any of them.
    fn extenders(&mut self, to: &Ty, item: &Ty) -> Option<String> {
        if con_name(to) == "tuple" {
            let (parts, items) = (payload(to), payload(item));
            let hows: Vec<Option<String>> = parts.iter().zip(&items).map(|(p, i)| self.extenders(&strip(p), i)).collect();
            if hows.iter().all(|h| h.is_none()) {
                return None;
            }
            let hows: Vec<String> = hows.into_iter().map(|h| h.unwrap_or("nil".to_string())).collect();
            return Some(format!("[{}]", hows.join(", ")));
        }
        if !self.cx.is_user(&con_name(to)) {
            return None;
        }
        let c = self.cx.callee(to, "extend", &vec![con1("Iter", item.clone())])?;
        Some(format!(":{}", self.name_ref(&c)))
    }

    // Calls that return () leave something else behind in Ruby.
    fn unit_value(&mut self, e: &Expr, s: String) -> String {
        let junk = match &e.kind {
            ExprKind::Method(_, _, _, _) if self.own_ty(e) == unit() => {
                let sig = &self.cx.sigs[self.cx.res[&e.id].callee.sig];
                sig.user || sig.ret == unit()
            }
            ExprKind::Call(_, _) => self.own_ty(e) == unit(),
            ExprKind::Assign(_, _, _) => self.standing != e.id,
            _ => false,
        };

        if junk { format!("({}; nil)", s) } else { s }
    }

    fn val_or_junk(&mut self, e: &Expr) -> String {
        if self.boxes_value(e) {
            self.box_moves(e);
        }
        if self.is_place(e) {
            let t = self.own_ty(e);
            if self.is_copy_object(&t) && !is_mark(&self.exact_ty(e), "Box") {
                let s = self.coerced(e);
                if self.lent.remove(&e.id) {
                    return s;
                }
                return self.copied(&s, &t);
            }
            if let ExprKind::Path(p) = &e.kind {
                let local = p.segs[0] == "self" || self.name_of(&p.segs[0]).is_some();
                if !local {
                    let s = self.coerced(e);
                    let fresh = match &t {
                        Ty::Con(_, _) => self.kind(&t) == Kind::InPlace,
                        _ => false,
                    };
                    return if fresh { self.const_value(&s, &t) } else { s };
                }
            }
            if let (Ty::Fn(_, _), ExprKind::Path(_), false) = (&t, &e.kind, self.needs_drop(&t)) {
                // If this is not the last time it is used, it is a copy.
                let s = self.coerced(e);
                if self.stateless.contains(&s) {
                    return s;
                }
                self.clones_code = self.clones_code || !self.loops.is_empty();
                self.given.entry(s.clone()).or_insert(e.id);
                return if self.is_known("closures") { format!("{}.copy", atom(&s)) } else { s };
            }
            // `F: Fn() + Copy` stays where it is, whatever it stands for this time.
            let promised = self.cx.tag_of(&self.cx.types[e.id]).is_some_and(|tag| self.cx.promises(&tag).iter().any(|b| is_con(b, "Copy")));
            if self.needs_drop(&t) && !promised && !is_mark(&self.exact_ty(e), "fnptr") {
                if let (true, ExprKind::Path(p)) = (carries_code(&t), &e.kind) {
                    // This may be a copy, too. Then the variable is used again.
                    let n = self.expr(e);
                    if self.stateless.contains(&n) {
                        return n;
                    }
                    self.reused = self.reused || !self.loops.is_empty();
                    self.given.entry(n.clone()).or_insert(e.id);
                    if self.is_known("copied closures") && p.segs[0] != "self" {
                        self.clones_code = true;
                        return format!("Rust.handed({}) {{ {} = nil }}", n, n);
                    }
                }
                let s = self.move_out(e);
                return self.as_expected(s, e);
            }
        } else if let ExprKind::Path(p) = &e.kind {
            // `Block::NONE`: a new one each time, too.
            let shouts = p.segs.len() > 1 && p.segs[p.segs.len() - 1].starts_with(|c: char| c.is_uppercase());
            if shouts && self.cx.calls.get(&e.id).is_none() && self.cx.ctor(&p.canon).is_none() {
                let t = self.own_ty(e);
                let s = self.coerced(e);
                let whole = matches!(&t, Ty::Con(_, _)) && self.kind(&t) == Kind::InPlace && con_name(&t) != "str";
                return if whole { self.copied(&s, &t) } else { s };
            }
        }
        self.coerced(e)
    }

    fn move_out(&mut self, e: &Expr) -> String {
        if is_mark(&self.exact_ty(e), "fnptr") {
            return self.expr(e); // a copy
        }
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(_) => {
                let n = self.expr(e);
                if n == "self" { n } else { format!("Rust.moved({}, {} = nil)", n, n) }
            }
            ExprKind::Unary(_, inner) => match self.own_ty(inner) {
                Ty::Ref(_) | Ty::RefMut(_) => self.expr(e),
                _ => self.move_out(inner),
            },
            ExprKind::Field(base, name) => {
                let s = self.base(base, e.id);
                if name.starts_with('_') && is_digits(&name[1..]) {
                    return format!("{}.move_out({})", atom(&s), &name[1..]);
                }
                format!("{}.move_out(:{})", atom(&s), ident(name))
            }
            _ => self.expr(e),
        }
    }

    // This Box goes somewhere else, or something else comes in its place.
    pub fn box_moves(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Path(p) if p.segs.len() == 1 && self.name_of(&p.segs[0]).is_some() => {
                let n = self.expr(e);
                self.box_seen(&n, Seen::Moved, e.line);
            }
            ExprKind::Field(_, name) => self.box_seen(&format!(".{}", name), Seen::Moved, e.line),
            _ => {}
        }
    }

    fn drop_mark(&self) -> usize {
        self.scopes.last().map(|s| s.drops.len()).unwrap_or(0)
    }

    fn vals(&mut self, es: &Vec<Expr>) -> Vec<String> {
        let mark = self.drop_mark();
        let mut out = Vec::new();
        for e in es {
            out.push(self.kept_val(e));
        }
        self.guarded(&es.iter().collect(), out, mark)
    }

    // Operands that are evaluated one by one. If a later one panics or returns, those that are
    // already there have to be dropped, so until the last has been evaluated they stay in variables.
    // `mark` is how many things there were to drop before the first of them was looked at.
    fn guarded(&mut self, es: &Vec<&Expr>, texts: Vec<String>, mark: usize) -> Vec<String> {
        let mut texts = texts;
        if !self.any_drop {
            return texts;
        }
        let last = match es.iter().rposition(|e| may_quit(e, &self.risky)) {
            Some(i) => i,
            None => return texts,
        };
        let mut held = Vec::new();
        for i in 0..last {
            let t = self.own_ty(es[i]);
            if matches!(t, Ty::Con(_, _)) && self.needs_drop(&t) {
                let tmp = self.temp();
                self.on_exit(&tmp, &t);
                texts[i] = format!("({} = {})", tmp, texts[i]);
                self.operands.insert(tmp.clone());
                held.push(tmp);
            }
        }
        if !held.is_empty() {
            // What waits inside of the operands goes first, then these, and then what only lives as long as the statement.
            let at = self.scopes.len() - 1;
            let drops = &mut self.scopes[at].drops;
            let n = drops.len() - held.len();
            let mine = drops.split_off(n);
            let (borrowed, inner): (Vec<String>, Vec<String>) = drops.split_off(mark.min(n)).into_iter().partition(|d| self.temps.contains(d) || self.lasting.contains(d));
            drops.extend(borrowed);
            drops.extend(mine);
            drops.extend(inner);
            texts[last] = format!("Rust.moved({}, {} = nil)", texts[last], held.join(" = "));
        }
        texts
    }

    // A value that somebody will look at again, even if it is only `()`.
    fn kept_val(&mut self, e: &Expr) -> String {
        if let Some((_, tmp)) = self.waiting.take_if(|w| w.0 == e.id) {
            return format!("Rust.moved({}, {} = nil)", self.kept_val(e), tmp);
        }
        let s = self.val(e);
        if self.offered.contains(&e.id) {
            let (t, tmp) = (self.own_ty(e), self.temp());
            self.on_exit(&tmp, &t);
            self.held.push(tmp.clone());
            self.operands.insert(tmp.clone());
            return format!("({} = {})", tmp, s);
        }
        self.pure_unit(e, s)
    }

    fn pure_unit(&self, e: &Expr, s: String) -> String {
        if !self.is_hollow(e) || s == "nil" { s } else if s.contains('\n') { format!("begin\n{}\n  nil\nend", indent(&s)) } else { format!("({}; nil)", s) }
    }

    // The owner of a field, an index or a call, dereferenced as far as the checker had to go.
    pub fn base(&mut self, e: &Expr, at: usize) -> String {
        let s = self.hold(e);
        match self.cx.chains.get(&at).cloned() {
            Some(chain) => self.as_written(at, &|g| g.follow(s.clone(), &chain)),
            None => s,
        }
    }

    // `&mut place`, or the cell behind a place that Ruby cannot mutate.
    fn mutref(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        if matches!(&e.kind, ExprKind::Index(_, _)) { self.sited(e, &|g| g.mutref_to(e)) } else { self.mutref_to(e) }
    }

    fn mutref_to(&mut self, e: &Expr) -> String {
        self.mark_written(e);
        let t = self.own_ty(e);
        if self.boxes_value(e) && !self.borrowing {
            self.box_moves(e);
        }
        if self.cx.low && self.kind(&t) == Kind::Value {
            let outer = std::mem::replace(&mut self.lending, true);
            let cell = format!("{}.cell", self.place(e, true));
            self.lending = outer;
            return cell;
        }
        if let ExprKind::Index(base, i) = &e.kind {
            if cuts(&self.ty(i)) && self.cx.calls.get(&e.id).is_none() {
                let s = self.base(base, e.id);
                let k = self.slice_range(i);
                return format!("{}.slice_mut({})", atom(&s), strip_parens(&k));
            }
        }
        if let ExprKind::Unary(op, inner) = &e.kind {
            if op == "*" && self.is_boxed(inner) {
                return self.mutref(inner);
            }
            if op == "*" {
                let boxed = self.exact_ty(inner);
                if is_mark(&boxed, "Box") && matches!(peel(&boxed), Ty::Ref(_) | Ty::RefMut(_)) {
                    return self.mutref(inner); // what is in the Box is a reference, and the place of that is wanted
                }
                match self.own_ty(inner) {
                    Ty::RefMut(_) | Ty::Ref(_) => return self.hold(inner),
                    Ty::Con(n, _) if n == "*ptr" => return format!("{}.live", atom(&self.hold(inner))),
                    Ty::Con(n, _) if n == "Guard" || n == "Lazy" || n == "ManuallyDrop" => {
                        let s = self.hold(inner);
                        return if self.kind(&t) == Kind::InPlace { format!("{}.v", atom(&s)) } else { s };
                    }
                    other => {
                        if let Some(c) = self.cx.deref_callee(&other, "deref_mut") {
                            let s = self.hold(inner);
                            return format!("{}.{}", atom(&s), self.name_ref(&c));
                        }
                    }
                }
                if self.kind(&t) != Kind::InPlace {
                    return self.mutref(inner);
                }
            }
        }
        if self.kind(&t) == Kind::InPlace {
            return self.hold(e);
        }
        match &e.kind {
            ExprKind::Field(base, name) if is_range(&self.chain_end(e.id)) => {
                let read = self.expr(e);
                let new = if read.contains("new") { "now" } else { "new" };
                let write = self.assign_bound(base, name, new);
                format!("Rust::Ref.new(-> {{ {} }}, ->({}) {{ {} }})", read, new, write)
            }
            ExprKind::Field(base, name) => {
                let s = self.base(base, e.id);
                if name.starts_with('_') && is_digits(&name[1..]) {
                    return format!("{}.ref_at({})", atom(&s), &name[1..]);
                }
                format!("{}.ref_at(:{})", atom(&s), ident(name))
            }
            ExprKind::Index(base, i) => {
                if self.cx.calls.get(&e.id).is_some() {
                    return self.index_mut(e, base, i);
                }
                let s = self.base(base, e.id);
                let k = self.rv(i);
                format!("{}.ref_at({})", atom(&s), k)
            }
            ExprKind::Path(_) => {
                let n = self.expr(e);
                if n == "me" {
                    return n;
                }
                if !is_word(&n) || n.starts_with(|c: char| c.is_uppercase()) {
                    return format!("Rust::Cell.temp({})", n); // a constant: `&mut None`
                }
                self.keep_name(&n);
                format!("Rust::Ref.new({})", get_and_set(&n))
            }
            _ => format!("Rust::Cell.temp({})", self.hold(e)),
        }
    }

    pub fn index_mut(&mut self, e: &Expr, base: &Expr, i: &Expr) -> String {
        let owner = self.cx.calls[&e.id].self_ty.clone();
        let mut owner = self.cx.full_own(&owner);
        while let Ty::Ref(x) | Ty::RefMut(x) = owner {
            owner = *x;
        }
        let it = self.own_ty(i);
        match self.cx.callee(&owner, "index_mut", &vec![it]) {
            Some(c) if self.uses_me(&c) => {
                // An enum's `&mut self` is the cell that it lives in.
                let chain = self.cx.chains.get(&e.id).cloned().unwrap_or(Vec::new());
                let cell = self.as_written(e.id, &|g| g.cell(base, &chain));
                let k = self.val(i);
                let (x, me) = (free_name("x", &k), free_name("me", &k));
                format!("Rust.on({}) {{ |{}, {}| {}.{}({}, {}) }}", cell, x, me, x, self.name_ref(&c), me, k)
            }
            Some(c) => {
                let s = self.base(base, e.id);
                let k = self.val(i);
                format!("{}.{}({})", atom(&s), self.name_ref(&c), k)
            }
            None => die(e.line, "this type implements Index but not IndexMut"),
        }
    }

    pub fn assign(&mut self, target: &Expr, v: &str) -> String {
        if matches!(&target.kind, ExprKind::Index(_, _)) { self.sited(target, &|g| g.assign_to(target, v)) } else { self.assign_to(target, v) }
    }

    fn assign_to(&mut self, target: &Expr, v: &str) -> String {
        let target = self.inner_place(target);
        self.mark_written(target);
        let t = self.own_ty(target);
        let drops = self.needs_drop(&t);
        // Assigning over a value drops the old one, after the new one has been computed. If that panics, the new
        // one is in place all the same.
        let waiting = v.strip_prefix("Rust.moved(").and_then(|v| v.split_once(", ")).map(|(tmp, _)| tmp.to_string()).filter(|tmp| self.operands.contains(tmp));
        let over = |old: &str, place: &str| if drops {
            let new = free_name("new", place);
            // Working out the old one may panic, and the new one is still ours then.
            if let Some(tmp) = &waiting {
                return format!("Rust.moved(Rust.swap_in({}, {}) {{ |{}| {} = {}; {} = nil }}, {} = nil)", tmp, old, new, place, new, tmp, tmp);
            }
            format!("Rust.swap_in({}, {}) {{ |{}| {} = {} }}", v, old, new, place, new)
        } else {
            v.to_string()
        };
        match &target.kind {
            ExprKind::Path(p) if p.segs[0] == "_" => if drops { self.drop_value(v, &t) } else { v.to_string() },
            ExprKind::Path(_) => {
                let s = self.expr(target);
                self.iters.remove(&s);
                if s == "me" {
                    return format!("me.v = {}", over("me.v", "me.v"));
                }
                format!("{} = {}", s, over(&s, &s))
            }
            ExprKind::Unary(op, inner) if op == "*" && self.is_boxed(inner) => self.assign(inner, v),
            ExprKind::Unary(op, inner) if op == "*" => {
                let it = self.own_ty(inner);
                match &it {
                    Ty::RefMut(t) => {
                        if let (true, Ty::RefMut(whole)) = (self.cx.low, self.exact_ty(inner)) {
                            if is_mark(&whole, "Box") && self.kind(t) == Kind::InPlace {
                                self.box_seen(&format!(".*{}", show(&unbox(&whole))), Seen::Moved, target.line);
                            }
                        }
                        let s = self.hold(inner);
                        match self.kind(t) {
                            Kind::Value if drops => format!("Rust.reset({}, {})", s, v),
                            Kind::Value => format!("{}.v = {}", atom(&s), v),
                            Kind::InPlace => if drops { format!("Rust.overwrite({}, {})", s, v) } else { format!("{}.replace({})", atom(&s), v) },
                        }
                    }
                    Ty::Con(n, _) if n == "*ptr" => {
                        let s = self.hold(inner);
                        if drops && !self.repeatable(inner) {
                            let tmp = self.temp();
                            return format!("({} = {}).v = {}", tmp, s, over(&format!("{}.v", tmp), &format!("{}.v", tmp)));
                        }
                        format!("{}.v = {}", atom(&s), over(&format!("{}.v", atom(&s)), &format!("{}.v", atom(&s))))
                    }
                    Ty::Con(n, _) if n == "Guard" || n == "Lazy" || n == "ManuallyDrop" => {
                        let s = self.hold(inner);
                        if drops && !is_word(&s) {
                            return format!("Rust.reset({}, {})", s, v);
                        }
                        format!("{}.v = {}", atom(&s), over(&format!("{}.v", atom(&s)), &format!("{}.v", atom(&s))))
                    }
                    other => {
                        if let Some(c) = self.cx.deref_callee(other, "deref_mut") {
                            let s = self.hold(inner);
                            let place = format!("{}.{}", atom(&s), self.name_ref(&c));
                            return match self.kind(&t) {
                                Kind::InPlace if drops => format!("Rust.overwrite({}, {})", place, v),
                                Kind::InPlace => format!("{}.replace({})", place, v),
                                Kind::Value if drops => format!("Rust.reset({}, {})", place, v),
                                Kind::Value => format!("{}.v = {}", place, v),
                            };
                        }
                        self.assign(inner, v)
                    }
                }
            }
            ExprKind::Field(base, name) if is_range(&self.chain_end(target.id)) => self.assign_bound(base, name, v),
            ExprKind::Field(base, name) => {
                self.live = self.through_raw(base);
                let mut s = self.base(base, target.id);
                let mut again = s.clone();
                if drops && !self.repeatable(base) {
                    again = self.temp();
                    s = format!("({} = {})", again, s);
                }
                if con_name(&self.chain_end(target.id)) == "tuple" {
                    return format!("{}[{}] = {}", atom(&s), &name[1..], over(&format!("{}[{}]", atom(&again), &name[1..]), &format!("{}[{}]", atom(&again), &name[1..])));
                }
                if self.is_union(&self.chain_end(target.id)) {
                    let t = self.exact_ty(target);
                    return format!("{}.store({}, {})", atom(&s), self.type_ref(&t), v);
                }
                let f = ident(name);
                if s == "self" {
                    return format!("@{} = {}", f, over(&format!("@{}", f), &format!("@{}", f)));
                }
                let old = self.read_field(&again, name, &self.chain_end(target.id));
                format!("{}.{} = {}", atom(&s), f, over(&old, &format!("{}.{}", atom(&again), f)))
            }
            ExprKind::Index(base, i) => {
                if self.cx.calls.get(&target.id).is_some() {
                    let r = self.index_mut(target, base, i);
                    return match self.kind(&t) {
                        Kind::InPlace => if drops { format!("Rust.overwrite({}, {})", r, v) } else { format!("{}.replace({})", r, v) },
                        Kind::Value if drops => format!("Rust.reset({}, {})", r, v),
                        Kind::Value => format!("{}.v = {}", r, v),
                    };
                }
                let s = self.base(base, target.id);
                let k = self.rv(i);
                let set = if con_name(&self.chain_end(target.id)) == "VecDeque" { "put_at" } else { "set" };
                if drops {
                    return format!("Rust.trade_in({}, {}, {}{})", s, k, v, if set == "set" { "" } else { ", :pick, :put_at" });
                }
                if set == "set" && self.is_there(base, i) {
                    return format!("{}[{}] = {}", atom(&s), strip_parens(&k), v);
                }
                format!("{}.{}({}, {})", atom(&s), set, k, v)
            }
            ExprKind::Tuple(items) | ExprKind::Array(items, _) => {
                let tmp = self.temp();
                let mut parts = vec![format!("{} = {}", tmp, v)];
                let mut rest = Vec::new();
                let t = Ty::Con("tuple".to_string(), items.iter().map(|x| self.own_ty(x)).collect());
                if self.needs_drop(&t) {
                    // Should dropping an old value panic, those that have not been assigned yet are dropped, too.
                    self.temps.push(tmp.clone());
                    self.on_exit(&tmp, &t);
                }
                let take = |i: usize, moves: bool| if moves { format!("{}.move_out({})", tmp, i) } else { format!("{}[{}]", tmp, i) };
                for (i, x) in items.iter().enumerate() {
                    let blank = match &x.kind {
                        ExprKind::Path(p) => p.segs[0] == "_",
                        _ => false,
                    };
                    if !blank {
                        let moves = self.needs_drop(&self.own_ty(x));
                        parts.push(self.assign(x, &take(i, moves)));
                    } else {
                        let t = self.own_ty(x);
                        if self.needs_drop(&t) {
                            rest.push(self.drop_value(&take(i, true), &t));
                        }
                    }
                }
                parts.extend(rest);
                parts.join("\n")
            }
            _ => die(target.line, "cannot assign to this expression"),
        }
    }

    // Ruby's ranges never change: `r.start = x` makes a new one.
    fn assign_bound(&mut self, base: &Expr, name: &str, v: &str) -> String {
        let old = self.rv(base);
        let t = self.own_ty(base);
        if self.needs_drop(&strip(&t)) {
            return format!("Rust.drop({}.trade(:{}, {}))", atom(&old), name, v);
        }
        let new = format!("{}.with_{}({})", atom(&old), name, v);
        match self.own_ty(base) {
            Ty::RefMut(_) => {
                let cell = self.hold(base);
                format!("{}.v = {}", atom(&cell), new)
            }
            _ => self.assign(base, &new),
        }
    }

    pub fn chain_end(&self, id: usize) -> Ty {
        match self.cx.chains.get(&id) {
            Some(c) => self.cx.full(&c[c.len() - 1]),
            None => unit(),
        }
    }

    // `(*p).a.b`, for a raw p.
    fn through_raw(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Field(base, _) => self.cx.chains.get(&e.id).map(|c| c.len() == 1).unwrap_or(false) && self.through_raw(base),
            ExprKind::Unary(op, inner) => op == "*" && self.cx.low && is_mark(&self.exact_ty(inner), "*ptr"),
            _ => false,
        }
    }

    fn is_union(&self, t: &Ty) -> bool {
        self.cx.structs.get(&con_name(t)).map(|s| s.is_union).unwrap_or(false)
    }

    fn read_field(&mut self, s: &str, name: &str, owner: &Ty) -> String {
        if is_range(owner) {
            return format!("{}.{}", atom(s), if name == "start" { "begin" } else { "end" });
        }
        let f = ident(name);
        if s == "self" {
            return format!("@{}", f);
        }
        if !self.cx.lookup(owner, name).is_empty() || is_object_method(&f) {
            return format!("{}.instance_variable_get(:@{})", atom(s), f);
        }
        format!("{}.{}", atom(s), f)
    }

    // ---- arithmetic ----

    fn arith(&mut self, op: &str, a: &str, b: &str, t: &Ty) -> String {
        self.arith_of(op, a, b, t, false)
    }

    // `safe`: this always fits.
    fn arith_of(&mut self, op: &str, a: &str, b: &str, t: &Ty, safe: bool) -> String {
        let n = con_name(t);
        if safe {
            return format!("{} {} {}", atom(a), op, atom(b));
        }
        let site = self.sites.plant();
        let plain = format!("{} {} {}", atom(a), op, atom(b));
        let small = is_digits(b) && b.len() < 3;
        if is_int(&n) {
            return match op {
                "+" | "-" | "*" => format!("({}){}.{}", plain, site, self.fitted(&n)),
                "/" if is_signed(&n) => if small { format!("{}{}.tdiv({})", atom(a), site, b) } else { format!("{}{}.tdiv({}){}.{}", atom(a), site, b, site, n) },
                "%" if is_signed(&n) => if small && b != "0" { format!("{}{}.remainder({})", atom(a), site, b) } else { format!("{}{}.trem({}, :{})", atom(a), site, b, n) },
                "<<" if small && b.parse::<u32>().unwrap() < int_bits(&n) => cut_to(&format!("({})", plain), &n),
                ">>" if small && b.parse::<u32>().unwrap() < int_bits(&n) => plain,
                "<<" | ">>" if self.unchecked => format!("{}.wrapping_sh{}({}, :{})", atom(a), if op == "<<" { "l" } else { "r" }, b, n),
                "<<" => format!("{}{}.shl_{}({})", atom(a), site, n, b),
                ">>" => format!("{}{}.shr_{}({})", atom(a), site, n, b),
                "/" | "%" => format!("{}{} {} {}", atom(a), site, op, atom(b)),
                _ => plain,
            };
        }
        if op == "%" {
            return format!("{}.frem({})", atom(a), b);
        }
        plain
    }

    fn operand(&mut self, e: &Expr) -> String {
        self.val(e)
    }

    fn binary(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        if let (Ty::RefMut(_), Ty::RefMut(_), false) = (self.own_ty(a), self.own_ty(b), self.cx.low) {
            self.wants_low = true;
        }
        if is_comparison(e) {
            self.compared(&self.own_ty(a));
        }
        if op == "&&" || op == "||" {
            let mut parts = Vec::new();
            let chained = self.chained;
            let mark = self.mark();
            for x in [a, b] {
                if x.id == b.id && op == "&&" {
                    self.learn(a, e);
                }
                self.chained = has_let(e);
                let s = self.cond(x);
                self.chained = chained;
                let same = match &x.kind {
                    ExprKind::Binary(o, _, _) => o == op,
                    _ => false,
                };
                let bare = is_comparison(x) || same || (s.starts_with('!') && atom(&s[1..]) == s[1..]);
                parts.push(if bare { s } else { atom(&s) });
            }
            self.back_to(mark);
            return parts.join(&format!(" {} ", op));
        }
        if let Some((x, n)) = self.one_bit(e) {
            let bit = format!("{}[{}]", atom(&self.rv(x)), strip_parens(&self.rv(n)));
            return if op == "&" { bit } else { format!("{} {} 0", bit, op) };
        }
        let equal = op == "==" || op == "!=";
        if let (true, Some(slot)) = (is_comparison(e), self.std_slot(&self.ty(a), if equal { "PartialEq" } else { "PartialOrd" }, &self.ty(b))) {
            let s = format!("{}.{}({})", atom(&self.rv(a)), slot, self.rv(b));
            return if !equal { format!("Rust.holds?({}, :{})", s, op) } else if op == "!=" { format!("!{}", s) } else { s };
        }
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            let mark = self.drop_mark();
            if !is_comparison(e) {
                self.lend_copies(&c, &[a, b], None);
            }
            let x = if is_comparison(e) { self.rv(a) } else { self.operand(a) };
            let y = if is_comparison(e) { self.rv(b) } else { self.operand(b) };
            let have = self.own_ty(a);
            let x = if is_comparison(e) { x } else { self.coerce(x, &have, &c.self_ty) };
            let mut both = if is_comparison(e) { vec![x, y] } else { self.guarded(&vec![a, b], vec![x, y], mark) };
            let y = both.remove(1);
            let x = both.remove(0);
            let r = self.cx.rnames[c.sig].clone();
            if is_word(&r) {
                let s = format!("{}.{}({})", atom(&x), self.name_ref(&c), y);
                return match self.cx.sigs[c.sig].name.as_str() {
                    "partial_cmp" => format!("Rust.holds?({}, :{})", s, op),
                    "eq" if op == "!=" => format!("!{}", s),
                    _ => s,
                };
            }
            if op == "!=" && self.cx.sigs[c.sig].name == "eq" {
                return format!("!{}.{}({})", atom(&x), self.name_ref(&c), y); // it has no `ne` of its own
            }
            // Generic operators may get a word for a name in the end, so always use a dot then.
            if c.args.is_empty() {
                self.instance(&c);
                return format!("{}{} {} {}", atom(&x), self.sites.plant(), r, atom(&y));
            }
            return format!("{}.{}({})", atom(&x), self.name_ref(&c), y);
        }
        let t = self.ty(a);
        let ordered = ["<", ">", "<=", ">="].contains(&op) && self.holds_order(&t);
        let differs = op == "!=" && self.holds_ne(&t);
        let x = self.rv(a);
        let y = if self.cx.is_pointer(&self.cx.types[a.id]) {
            self.coerced(b)
        } else if op == "+" {
            self.added(a, b)
        } else {
            self.rv(b)
        };
        let (x, y) = match (con_name(&self.ty(a)).as_str(), con_name(&self.ty(b)).as_str()) {
            ("Cow", "Cow") => (x, y),
            ("Cow", _) if op == "+" => (x, y),
            ("Cow", _) => (format!("{}.v", atom(&x)), y),
            (_, "Cow") if is_comparison(e) => (x, format!("{}.v", atom(&y))),
            _ => (x, y),
        };
        if ordered {
            return format!("Rust.ordered?({}, :{}, {})", x, op, y);
        }
        if (op == "==" || op == "!=") && self.asks_for_same(&t) && con_name(&strip(&self.ty(b))) == "Rc" {
            return format!("{}{}.same_or_equal?({})", if op == "!=" { "!" } else { "" }, atom(&x), y);
        }
        if op == "==" || op == "!=" {
            if let Some(eq) = self.items_eq(&t, &self.ty(b)) {
                return format!("{}Rust.same_items?({}, {}, {})", if op == "!=" { "!" } else { "" }, x, y, eq);
            }
        }
        if differs {
            return if con_name(&strip(&t)) == "LinkedList" { format!("!({} == {})", atom(&x), atom(&y)) } else { format!("Rust.ne({}, {})", x, y) };
        }
        if (op == "==" || op == "!=" && !self.own_ne.contains(&con_name(&strip(&t)))) && self.nested_float(&t) {
            // Ruby thinks an array holding NaN equals itself.
            return format!("{}Rust.eq({}, {})", if op == "!=" { "!" } else { "" }, x, y);
        }
        if is_comparison(e) {
            if self.nested_float(&t) {
                return format!("Rust.{}({}, {})", float_test(op), x, y);
            }
            if op != "==" && op != "!=" {
                // Ruby does not order these.
                match con_name(&strip(&t)).as_str() {
                    "bool" => return match op {
                        "<" => format!("!{} & {}", atom(&x), atom(&y)),
                        "<=" => format!("!{} | {}", atom(&x), atom(&y)),
                        ">" => format!("{} & !{}", atom(&x), atom(&y)),
                        _ => format!("{} | !{}", atom(&x), atom(&y)),
                    },
                    "()" => return format!("({}; {}; {})", x, y, op.ends_with('=')),
                    _ => {}
                }
            }
            return format!("{} {} {}", atom(&x), op, atom(&y));
        }
        let t = self.ty(a);
        if con_name(&t) == "Cow" {
            return format!("{} + {}", atom(&x), atom(&y));
        }
        if self.asks_capacity && op == "+" && con_name(&t) == "String" {
            return format!("Rust.plus({}, {})", x, y);
        }
        let safe = self.is_safe(op, a, b);
        self.arith_of(op, &x, &y, &t, safe)
    }

    // An Rc of something Eq is equal to itself, and nobody asks what is in it. That shows if the program compares
    // that itself, or if there is a way around to it again.
    fn asks_for_same(&self, t: &Ty) -> bool {
        fn own(cx: &Cx, t: &Ty) -> bool {
            matches!(t, Ty::Con(n, args) if cx.is_user(n) || args.iter().any(|a| own(cx, &cx.full(a))))
        }
        match strip(t) {
            Ty::Con(n, args) if n == "Rc" && args.len() == 1 => {
                let inside = self.cx.full(&args[0]);
                own(&self.cx, &inside) && self.cx.implements(&inside, "Eq")
            }
            _ => false,
        }
    }

    // `text + &cow`: whatever comes after the plus in string addition turns into a &str.
    fn added(&mut self, a: &Expr, b: &Expr) -> String {
        let y = self.rv(b);
        let have = self.own_ty(b);
        if con_name(&self.ty(a)) != "String" || ["str", "String"].contains(&con_name(&have).as_str()) {
            return y;
        }
        self.coerce(y, &have, &ref_to(con("str")))
    }

    // A condition gives up its temporaries before anything acts on it.
    fn cond(&mut self, e: &Expr) -> String {
        if has_let(e) {
            return self.rv(e);
        }
        let mark = self.temps.len();
        let outer = self.quiet;
        self.listen(e);
        let s = self.rv(e);
        self.quiet = outer;
        let done = self.drop_temps(mark);
        if done.is_empty() { s } else { format!("Rust.after({}) {{ {} }}", s, done.join("; ")) }
    }

    fn assignment(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        if op != "=" {
            return self.compound(e, op, a, b);
        }
        if matches!(&a.kind, ExprKind::Path(p) if p.segs[0] == "_") && self.is_place(b) {
            return self.expr(b); // like `let _ = x`, this moves nothing
        }
        if let Some(s) = self.swapped(a, b) {
            return s;
        }
        let v = self.val(b);
        let variable = matches!(&a.kind, ExprKind::Path(p) if self.name_of(&p.segs[0]).is_some());
        // If both go wrong, the value does so first.
        let both = matches!(&a.kind, ExprKind::Index(_, i) if self.overflows(i)) && self.overflows(b);
        if variable || !both && self.simple_place(a) && !self.disturbs(b) && !(self.is_global(a) && self.reaches_out(b)) || !both && self.repeatable(b) && !self.disturbs(a) {
            return self.assign(a, &v);
        }
        // Rust works out the new value before it looks at where to put it.
        let tmp = self.temp();
        let t = self.own_ty(b);
        if self.destructors && may_quit(a, &self.risky) && matches!(t, Ty::Con(_, _)) && self.needs_drop(&t) {
            self.on_exit(&tmp, &t);
            self.operands.insert(tmp.clone());
            let v = format!("{} = {}", tmp, v);
            return format!("{}\n{}", v, self.assign(a, &format!("Rust.moved({}, {} = nil)", tmp, tmp)));
        }
        format!("{} = {}\n{}", tmp, v, self.assign(a, &tmp))
    }

    // `mem::replace(&mut self.x, y)` and the like, for variables and fields: no need of a cell, nor to copy what is
    // in a list. (Pointers into a list would have to move along with it.)
    fn trade_places(&mut self, name: &str, args: &Vec<Expr>) -> Option<String> {
        let mut places = Vec::new();
        for a in &args[..if name == "swap" { 2 } else { 1 }] {
            let ExprKind::Ref(true, x) = &a.kind else {
                return None;
            };
            let named = |x: &Expr| matches!(&x.kind, ExprKind::Path(p) if p.segs.len() == 1 && (p.segs[0] == "self" || self.name_of(&p.segs[0]).is_some()));
            let mut at = &**x;
            while let ExprKind::Field(b, _) = &at.kind {
                at = b;
            }
            let t = self.own_ty(x);
            if !named(at) || !self.simple_place(x) || matches!(t, Ty::Ref(_) | Ty::RefMut(_)) || self.cx.low && self.kind(&t) != Kind::Value {
                return None;
            }
            places.push(&**x);
        }
        let t = self.own_ty(places[0]);
        let tracks = std::mem::replace(&mut self.tracks, false); // nothing is dropped here
        let to: Vec<String> = places.iter().map(|x| self.assign(x, "?")).collect();
        self.tracks = tracks;
        let to: Vec<&str> = to.iter().filter_map(|s| s.strip_suffix(" = ?")).filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric() || "@_.".contains(c))).collect();
        if to.len() != places.len() {
            return None;
        }
        let old: Vec<String> = places.iter().map(|x| self.expr(x)).collect();
        if name == "swap" {
            return Some(format!("({}, {} = {}, {})", to[0], to[1], old[1], old[0]));
        }
        let new = if name == "take" { self.default_of(&t) } else { self.val(&args[1]) };
        let tmp = self.temp();
        Some(format!("({} = {}; {} = {}; {})", tmp, old[0], to[0], new, tmp))
    }

    // `(a, b) = (b, a + b)`, for variables and the fields of self.
    fn swapped(&mut self, a: &Expr, b: &Expr) -> Option<String> {
        let (ExprKind::Tuple(to), ExprKind::Tuple(from)) = (&a.kind, &b.kind) else {
            return None;
        };
        if to.len() != from.len() || to.len() < 2 || self.any_drop && to.iter().any(|x| self.needs_drop(&self.own_ty(x))) || to.iter().any(|x| matches!(&x.kind, ExprKind::Path(p) if p.segs[0] == "_")) {
            return None;
        }
        if !to.iter().all(|x| matches!(&x.kind, ExprKind::Path(_)) || matches!(&x.kind, ExprKind::Field(s, _) if matches!(&s.kind, ExprKind::Path(p) if p.segs[0] == "self"))) {
            return None;
        }
        let mut names = Vec::new();
        for x in to {
            let s = self.assign(x, "?");
            let name = s.strip_suffix(" = ?").filter(|n| is_word(n.trim_start_matches('@')))?;
            names.push(name.to_string());
        }
        let vals = self.vals(from);
        if vals.iter().any(|v| v.contains('\n')) {
            return None;
        }
        Some(format!("{} = {}", names.join(", "), vals.join(", ")))
    }

    fn compound(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            self.lend_copies(&c, &[b], Some(a));
            let rhs = self.val(b);
            let name = self.name_ref(&c);
            if self.uses_me(&c) {
                let cell = self.mutref(a);
                let (x, me) = (free_name("x", &rhs), free_name("me", &rhs));
                return format!("Rust.on({}) {{ |{}, {}| {}.{}({}, {}) }}", cell, x, me, x, name, me, rhs);
            }
            self.mark_written(a);
            let s = self.rv(a);
            return format!("{}.{}({})", atom(&s), name, rhs);
        }
        if matches!(&self.cx.types[a.id], Ty::Tag(_, _)) && !self.repeatable(b) && !self.simple_place(a) {
            // Where the type is a parameter, rustc does not know that it is a number, and goes from left to right.
            let r = self.mutref(a);
            let rhs = self.rv(b);
            let t = self.ty(a);
            return format!("{}.update {{ |cur| {} }}", atom(&r), self.arith(&op[..op.len() - 1], "cur", &rhs, &t));
        }
        let mut rhs = if op == "+=" { self.added(a, b) } else { self.rv(b) };
        let mut first = String::new();
        // An operator of numbers works out its right side first, any other its left. A number that is a
        // `T` around here, or added by reference, is any other.
        let number = |t: &Ty| matches!(self.cx.full(t), Ty::Con(n, _) if is_int(&n) || is_float(&n) || n == "bool") && self.cx.tag_of(t).is_none();
        let numbers = number(&self.cx.types[a.id]) && number(&self.cx.types[b.id]);
        let early = !self.repeatable(b) && (!self.simple_place(a) || self.disturbs(b) || self.is_global(a) && self.reaches_out(b));
        if early && (numbers || jumps(b)) && con_name(&self.ty(a)) != "String" {
            let tmp = self.temp();
            first = format!("{} = {}\n", tmp, rhs);
            rhs = tmp;
        }
        let safe = self.is_safe(&op[..op.len() - 1], a, b);
        if let ExprKind::Unary(_, inner) = &a.kind {
            if matches!(&inner.kind, ExprKind::Method(_, name, _, _) if name.starts_with("or_")) {
                let cell = self.mutref(a);
                if let Some((map, key, value)) = self.counted_in(a, &op[..op.len() - 1], b, &cell) {
                    if self.asks_capacity {
                        // The map has to know when it grows.
                        let t = self.ty(a);
                        let sum = self.arith(&op[..op.len() - 1], "cur", &rhs, &t);
                        return format!("{}{}.renew({}, {}) {}", first, map, key, value, braces("cur", &sum));
                    }
                    let mut k = key.clone();
                    if !is_word(&key) && !is_digits(&key) {
                        k = self.temp();
                        first.push_str(&format!("{} = {}\n", k, key));
                    }
                    let t = self.ty(a);
                    let sum = self.arith(&op[..op.len() - 1], &format!("({}[{}] || {})", map, k, value), &rhs, &t);
                    return format!("{}{}[{}] = {}", first, map, k, sum);
                }
            }
        }
        let s = self.compound_op(a, op, &rhs, safe);
        format!("{}{}", first, s)
    }

    fn compound_op(&mut self, a: &Expr, op: &str, rhs: &str, safe: bool) -> String {
        let rhs = rhs.to_string();
        let t = self.ty(a);
        let bin = &op[..op.len() - 1];
        if con_name(&t) == "Cow" {
            let s = self.rv(a);
            return self.assign(a, &format!("{} + {}", atom(&s), atom(&rhs)));
        }
        if con_name(&t) == "String" {
            let s = self.rv(a);
            return format!("{} << {}", atom(&s), atom(&rhs));
        }
        let simple = match &a.kind {
            ExprKind::Path(_) => true,
            ExprKind::Field(base, _) => self.repeatable(base),
            ExprKind::Index(base, i) => self.repeatable(base) && self.repeatable(i) && self.cx.calls.get(&a.id).is_none(),
            ExprKind::Unary(_, inner) => match &inner.kind {
                ExprKind::Path(_) => true,
                _ => false,
            },
            _ => false,
        };
        if !simple || self.runs_deref(a) {
            let r = self.mutref(a);
            let cur = free_name("cur", &rhs);
            return format!("{}.update {{ |{}| {} }}", atom(&r), cur, self.arith_of(bin, &cur, &rhs, &t, safe));
        }
        let cur = self.rv(a);
        let v = self.arith_of(bin, &cur, &rhs, &t, safe);
        if let (ExprKind::Path(_), Ty::RefMut(_)) = (&a.kind, self.own_ty(a)) {
            let n = self.expr(a);
            return format!("{}.v = {}", n, v);
        }
        self.assign(a, &v)
    }

    // Does going through these items run code of the program's own?
    fn works(&self, items: &Expr) -> bool {
        let mut any = self.cx.is_user(&con_name(&self.ty(items)));
        walk(items, &mut |x| any = any || matches!(&x.kind, ExprKind::Closure(_, _, _)));
        any || matches!(&items.kind, ExprKind::Path(_) | ExprKind::Field(_, _)) && is_con(&self.ty(items), "Iter")
    }

    // Does this look at a variable?
    fn reads(&self, e: &Expr) -> bool {
        let mut any = false;
        walk(e, &mut |x| any = any || matches!(&x.kind, ExprKind::Path(p) if p.segs[0] == "self" || self.name_of(&p.segs[0]).is_some() || self.is_static(p)));
        any
    }

    // Might evaluating this change a variable?
    pub fn disturbs(&self, e: &Expr) -> bool {
        let mut any = false;
        walk(e, &mut |x| {
            any = any || match &x.kind {
                ExprKind::Assign(_, _, _) | ExprKind::Ref(true, _) | ExprKind::Await(_) => true,
                ExprKind::Method(recv, _, _, args) => {
                    self.cx.res.get(&x.id).map(|r| self.cx.sigs[r.callee.sig].self_kind == SelfKind::Mut).unwrap_or(false) || self.may_change(recv) || args.iter().any(|a| self.may_change(a))
                }
                ExprKind::Call(f, args) => self.may_change(f) || args.iter().any(|a| self.may_change(a)),
                _ => false,
            };
        });
        any
    }

    // Whoever gets this can change something with it: a `&mut` or raw pointer, whatever holds one, and
    // closures, other than those written out right there.
    pub fn may_change(&self, e: &Expr) -> bool {
        let t = self.own_ty(e);
        if let Ty::Fn(_, _) = strip(&t) {
            return match &e.kind {
                ExprKind::Closure(_, _, _) => false,
                ExprKind::Path(p) => p.segs.len() == 1 && self.scopes.iter().any(|s| s.names.iter().any(|n| n.rust == p.segs[0])),
                _ => true,
            };
        }
        self.leads_to_change(&t, &mut Vec::new())
    }

    fn leads_to_change(&self, t: &Ty, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::RefMut(_) => true,
            Ty::Ref(x) => self.leads_to_change(x, seen),
            Ty::Con(n, _) if n == "*ptr" || n == "NonNull" => true,
            Ty::Con(n, args) => {
                if args.iter().any(|a| self.leads_to_change(a, seen)) {
                    return true;
                }
                if !self.cx.is_user(n) || seen.contains(n) {
                    return false;
                }
                seen.push(n.clone());
                self.cx.field_types(t).iter().any(|f| self.leads_to_change(f, seen))
            }
            _ => false,
        }
    }

    // Is this in a `static`, or behind a raw pointer, where any function might get at it?
    pub fn is_global(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Path(p) => self.name_of(&p.segs[0]).is_none() && self.is_static(p),
            ExprKind::Unary(_, b) if is_con(&self.own_ty(b), "*ptr") => true,
            ExprKind::Field(b, _) | ExprKind::Unary(_, b) | ExprKind::Index(b, _) => self.is_global(b),
            _ => false,
        }
    }

    // Might evaluating this do something that can be seen from elsewhere?
    fn reaches_out(&mut self, e: &Expr) -> bool {
        let mut any = self.disturbs(e) || jumps(e);
        walk(e, &mut |x| {
            any = any || match &x.kind {
                ExprKind::Method(_, _, _, _) => self.cx.res.get(&x.id).is_none_or(|r| self.cx.sigs[r.callee.sig].user),
                ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                    Some(c) => self.cx.sigs[c.sig].user,
                    None => !matches!(&f.kind, ExprKind::Path(p) if self.cx.ctor(&p.canon).is_some()),
                },
                ExprKind::Macro(name, _) => name != "vec" && name != "format",
                _ => false,
            };
        });
        any
    }

    pub fn simple_place(&self, e: &Expr) -> bool {
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(_) => true,
            ExprKind::Field(b, _) | ExprKind::Unary(_, b) => !self.runs_deref(e) && self.simple_place(b),
            _ => self.repeatable(e),
        }
    }

    // Does getting there call a `deref` of the program's?
    fn runs_deref(&self, e: &Expr) -> bool {
        let own = |t: &Ty| {
            let t = self.cx.full(t);
            self.cx.is_user(&con_name(&t)) && !matches!(t, Ty::Ref(_) | Ty::RefMut(_)) && self.cx.has_impl(&t, "Deref")
        };
        match &e.kind {
            ExprKind::Unary(op, x) => op == "*" && own(&self.cx.types[x.id]),
            ExprKind::Method(_, _, _, _) => self.cx.res.get(&e.id).is_some_and(|r| r.chain[..r.chain.len() - 1].iter().any(own)),
            _ => self.cx.chains.get(&e.id).is_some_and(|c| c[..c.len() - 1].iter().any(own)),
        }
    }

    // Nobody can tell whether this was worked out.
    fn is_idle(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Ref(_, x) => self.is_idle(x),
            ExprKind::Str(_) | ExprKind::Closure(_, _, _) => true,
            ExprKind::Array(items, _) | ExprKind::Tuple(items) => items.iter().all(|x| self.is_idle(x)),
            _ => self.repeatable(e),
        }
    }

    // A method of the program's, whatever its name.
    pub fn is_own_method(&self, e: &Expr) -> bool {
        self.cx.res.get(&e.id).map(|r| self.cx.sigs[r.callee.sig].user).unwrap_or(true)
    }

    // Safe to write out twice: no calls, no temporaries.
    fn repeatable(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Field(_, _) | ExprKind::Unary(_, _) | ExprKind::Index(_, _) | ExprKind::Method(_, _, _, _) if self.runs_deref(e) => false,
            ExprKind::Path(_) | ExprKind::Int(_, _) => true,
            ExprKind::Field(b, _) | ExprKind::Unary(_, b) | ExprKind::Cast(b, _) => self.repeatable(b),
            ExprKind::Index(a, b) => self.cx.calls.get(&e.id).is_none() && self.repeatable(a) && self.repeatable(b),
            ExprKind::Binary(_, a, b) => self.repeatable(a) && self.repeatable(b),
            ExprKind::Method(b, name, _, args) => name == "len" && args.is_empty() && self.repeatable(b) && !self.is_own_method(e),
            _ => false,
        }
    }

    fn cast(&mut self, inner: &Expr, to: &Ty) -> String {
        if let (Ty::Fn(_, _), false) = (self.own_ty(inner), matches!(peel(to), Ty::Fn(_, _))) {
            self.compared(&self.own_ty(inner));
        }
        if let (Ty::Con(_, x), true) = (to, is_mark(to, "*ptr")) {
            return self.pointer_to(inner, &x[0]);
        }
        if let (Ty::Con(_, x), true, Ty::Con(n, from)) = (to, self.cx.low && is_mark(to, "NonNull"), self.exact_ty(inner)) {
            if n == "NonNull" {
                let s = self.expr(inner);
                return self.retype(s, &from[0], &x[0]);
            }
        }
        // `x as &mut dyn Trait` does what writing that type on a variable does.
        if con_name(&strip(to)).starts_with("dyn ") || matches!(to, Ty::Con(n, a) if n == "Rc" && con_name(&a[0]).starts_with("dyn ")) {
            return self.val(inner);
        }
        match to {
            Ty::RefMut(t) => {
                // To a raw pointer. `&x as *const T` still has to point at x itself.
                if let Ty::Ref(x) | Ty::RefMut(x) = self.own_ty(inner) {
                    if let Some(field) = self.wraps(&x, t) {
                        let class = self.class_ref(t);
                        let s = if let ExprKind::Ref(_, x) = &inner.kind { self.mutref(x) } else { self.expr(inner) };
                        let named = !field.starts_with('_');
                        return if named { format!("{}[{}: {}]", class, field, s) } else { format!("{}[{}]", class, s) };
                    }
                    if let Some(field) = self.wraps(t, &x) {
                        let s = self.expr(inner);
                        return self.read_field(&s, &field, &x);
                    }
                }
                if let ExprKind::Ref(_, x) = &inner.kind {
                    return self.mutref(x);
                }
                if let (Ty::Ref(x) | Ty::RefMut(x), false) = (self.own_ty(inner), self.cx.low) {
                    // A pointer to a mere number has little use but its address, and one to a list that becomes
                    // one to an item is for finding the others.
                    let list = |t: &Ty| con_name(t) == "Vec" || con_name(t) == "Array";
                    self.wants_low = self.wants_low || self.kind(&x) == Kind::Value || list(&x) && !list(t);
                }
                if let Ty::Con(n, _) = self.ty(inner) {
                    if is_int(&n) {
                        self.wants_low = self.wants_low || !matches!(&inner.kind, ExprKind::Int(s, _) if s == "0");
                        return "nil".to_string();
                    }
                }
                return self.expr(inner);
            }
            Ty::Con(n, _) if is_int(n) && matches!(self.own_ty(inner), Ty::RefMut(_)) => self.wants_low = true,
            Ty::Ref(_) | Ty::Fn(_, _) => return self.val(inner),
            // `x as Rc<..>`, or the type it has anyway.
            Ty::Con(n, _) if !is_int(n) && !is_float(n) && n != "char" && n != "bool" => return self.val(inner),
            _ => {}
        }
        let s = self.rv(inner);
        let from = con_name(&self.ty(inner));
        let to = con_name(to);
        if from == to {
            return s;
        }
        if is_float(&to) {
            let word = if to == "f64" { "to_f" } else { "f32" };
            return format!("{}.{}", atom(&s), word);
        }
        if to == "char" {
            return format!("Rust.char({})", s);
        }
        if !is_int(&to) {
            return s;
        }
        if is_int(&from) {
            let literal = is_digits(&s) && s.len() < 3;
            return if literal || int_fits(&from, &to) || self.span(inner).zip(type_span(&to)).is_some_and(|(s, t)| covers(t, s)) { s } else { cut_to(&atom(&s), &to) };
        }
        let cut = if int_bits(&to) < 64 { format!(".as_{}", to) } else { String::new() };
        match from.as_str() {
            "f64" => format!("Rust.float_to_int({}, :{})", s, to),
            "f32" => format!("Rust.float_to_int({}.to_f, :{})", atom(&s), to),
            "bool" => format!("({} ? 1 : 0)", atom(&s)),
            "char" => if int_bits(&to) < 32 { cut_to(&format!("{}.ord", atom(&s)), &to) } else { format!("{}.ord", atom(&s)) },
            "*ptr" => format!("{}.addr{}", atom(&s), cut),
            "fn" if self.cx.low => format!("Rust::Ptr.code({}, Rust::T::Unit).addr{}", s, cut),
            "fn" => format!("{}.object_id{}", atom(&s), cut),
            _ => {
                let fits = self.cx.discriminants(&from).iter().all(|d| crate::consteval::wrap(*d, &to) == *d);
                if fits { format!("{}.discr", atom(&s)) } else { format!("{}.discr.as_{}", atom(&s), to) }
            }
        }
    }

    // ---- From, Into and ? ----

    // `Vec::from(slice)`, or anything else that owns its items, starts with copies of what was borrowed.
    fn owned_list(&self, s: &str, from: &Ty, to: &Ty) -> Option<String> {
        let list = strip(&peel(from));
        let borrows = matches!(peel(to), Ty::Ref(_) | Ty::RefMut(_)) || con_name(to) == "Cow";
        if con_name(&list) == "str" && matches!(peel(from), Ty::Ref(_) | Ty::RefMut(_)) && !borrows && ["Rc", "str", "dyn Error"].contains(&con_name(to).as_str()) {
            // The String it is a piece of may change, and so may the copy, which a literal of Ruby's does not.
            return Some(if s.starts_with('"') { format!("+{}", s) } else { format!("{}.dup", atom(s)) });
        }
        if !matches!(peel(from), Ty::Ref(_) | Ty::RefMut(_)) || borrows || !["Vec", "Array"].contains(&con_name(&list).as_str()) {
            return None;
        }
        let item = payload(&list)[0].clone();
        let shared = scalar(&item) || self.cx.dup_parts(&item).as_deref() == Some("false");
        Some(if shared { format!("{}.dup", atom(s)) } else { self.dup_with(s, &list, "deep_dup") })
    }

    fn convert(&mut self, s: &str, from: &Ty, to: &Ty, line: usize) -> String {
        if show(from) == show(to) {
            return s.to_string();
        }
        if is_own(from) || is_own(to) {
            // Somebody's own `From<X> for Box<Y>`, or from a Box.
            if let Some(c) = self.cx.callee(to, "from", &vec![from.clone()]) {
                if self.cx.matches(&self.cx.sigs[c.sig].params[0], from, &mut HashMap::new()) {
                    let class = self.class_ref(&peel(to));
                    return format!("{}.{}({})", class, self.name_ref(&c), s);
                }
            }
        }
        let (from, to) = (&peel(from), &peel(to));
        let name = con_name(to);
        if self.cx.in_rust(&name) || name == "Waker" {
            if let Some(c) = self.cx.callee(to, "from", &vec![from.clone()]) {
                let class = self.class_ref(to);
                return format!("{}.{}({})", class, self.name_ref(&c), s);
            }
        }
        // `impl From<Mine> for u32`.
        if self.cx.in_rust(&con_name(from)) {
            if let Some(c) = self.cx.callee(to, "from", &vec![from.clone()]) {
                if self.cx.matches(&self.cx.sigs[c.sig].params[0], from, &mut HashMap::new()) {
                    let class = self.class_ref(to);
                    return format!("{}.{}({})", class, self.name_ref(&c), s);
                }
            }
        }
        if let Some(c) = self.cx.callee(&strip(from), "into", &Vec::new()) {
            return format!("{}.{}", atom(s), self.name_ref(&c));
        }
        let mut s = s.to_string();
        if let Ty::RefMut(_) = from {
            s = self.step(s, from);
        }
        let have = con_name(from);
        if let Some(all) = self.gather(&s, to) {
            return all;
        }
        if let Some(copy) = self.owned_list(&s, from, to) {
            s = copy;
        }
        match name.as_str() {
            "String" => format!("Rust.string({})", s),
            "f64" => format!("{}.to_f", atom(&s)),
            "f32" => format!("{}.f32", atom(&s)),
            "char" if have == "u8" => format!("Rust.char({})", s),
            "Option" if have != "Option" => format!("Some[{}]", s),
            "Poll" if have != "Poll" => format!("Rust::Poll::Ready[{}]", s),
            "Cow" if have != "Cow" => format!("Rust::Cow::{}[{}]", if show(from).starts_with('&') { "Borrowed" } else { "Owned" }, s),
            "Cell" | "RefCell" | "UnsafeCell" | "Mutex" | "RwLock" if have != name => format!("Rust::{}.new({})", name, s),
            "OnceCell" | "OnceLock" if have != name => format!("Rust::{}.new(Some[{}])", name, s),
            "Rc" if have != "Rc" => format!("Rust::Rc.new({})", s),
            "Vec" if have == "str" || have == "String" => format!("{}.bytes", atom(&s)),
            "Array" if have == "tuple" => format!("{}.to_a", atom(&s)),
            "tuple" if have == "Array" => format!("Tuple.new({})", s),
            "Vec" if have == "Cow" => format!("{}.into_owned", atom(&s)),
            "Vec" if have != "Vec" && have != "Array" => format!("{}.to_a", atom(&s)),
            "AtomicPtr" => format!("Rust::Atomic.new({}, :ptr)", s),
            _ if name.starts_with("Atomic") && have != name => format!("Rust::Atomic.new({}, :{})", s, name[6..].to_lowercase()),
            "HashMap" => format!("{}.to_h", atom(&s)),
            "HashSet" => format!("{}.to_set", atom(&s)),
            "BTreeMap" => format!("Rust::BTreeMap.from({})", s),
            "BTreeSet" | "BinaryHeap" if have != name => format!("Rust::{}.new({})", name, s),
            _ => {
                if name.starts_with("dyn ") {
                    return self.coerce(s, from, to);
                }
                if is_int(&name) {
                    return format!("Rust.to_int({})", s);
                }
                // `x.try_into()?` that cannot fail: there will never be an error to convert.
                if name == con_name(from) || con_name(from) == "Infallible" || (name == "Vec" || name == "VecDeque" || name == "LinkedList") {
                    return s;
                }
                die(line, &format!("no conversion from `{}` to `{}`", show(from), show(to)))
            }
        }
    }

    // TryFrom, into the Ok type of `out`.
    fn try_convert(&mut self, s: &str, from: &Ty, out: &Ty, line: usize) -> String {
        let to = payload(out)[0].clone();
        let name = con_name(&to);
        if show(&self.cx.full(from)) == show(&self.cx.full(&to)) {
            return format!("Ok[{}]", s); // everything becomes itself, and nobody can write an impl for that
        }
        if self.cx.is_user(&name) || self.cx.in_rust(&con_name(from)) {
            if let Some(c) = self.cx.callee(&to, "try_from", &vec![from.clone()]) {
                let class = self.class_ref(&to);
                return format!("{}.{}({})", class, self.name_ref(&c), s);
            }
        }
        if name == "Array" {
            let owned = con_name(&payload(out)[1]) != "TryFromSliceError";
            let copy = self.owned_list(s, from, &to);
            let s = copy.as_deref().unwrap_or(s);
            if matches!(to, Ty::RefMut(_)) || self.cx.low && matches!(to, Ty::Ref(_)) {
                // `&[T; N]` is the same memory as the slice it is made from.
                return format!("Rust.to_array_view({}, {})", s, &con_name(&payload(&strip(&to))[1])[1..]);
            }
            return format!("Rust.to_array({}, {}{})", s, &con_name(&payload(&strip(&to))[1])[1..], if owned { ", slice: false" } else { "" });
        }
        if name == "String" && con_name(from) == "Vec" {
            return format!("Rust.from_utf8({}, owned: true)", s);
        }
        if is_int(&name) || name == "char" {
            return format!("Rust.try_int({}, :{})", s, name);
        }
        let from = &self.cx.full(from);
        if name == "Rc" && con_name(from) == "Rc" && show(&to) != show(from) {
            // `Rc<[T]>` as an `Rc<[T; N]>`: the same one, if it is that long.
            if let (Ty::Con(n, a), true) = (&payload(&to)[0], is_slice(&payload(from)[0])) {
                if n == "Array" {
                    return format!("{}.then {{ |x| x.v.size == {} ? Ok[x] : Err[x] }}", atom(s), &con_name(&a[1])[1..]);
                }
            }
        }
        if con_name(&payload(out)[1]) != "Infallible" {
            die(line, &format!("no conversion from `{}` to `{}`", show(from), show(&to)));
        }
        format!("Ok[{}]", self.convert(s, from, &to, line))
    }

    fn try_expr(&mut self, inner: &Expr) -> String {
        let own = self.own_ty(inner);
        let s = if self.is_place(inner) && self.needs_drop(&own) { self.move_out(inner) } else { self.expr(inner) };
        self.saw_return = true;
        let t = self.ty(inner);
        if con_name(&t) == "Option" {
            if let Some(item) = self.or_nil(inner, &s) {
                return format!("{} || (return None)", item);
            }
            return format!("{}.try {{ return None }}", atom(&s));
        }
        if con_name(&t) == "ControlFlow" {
            return format!("{}.try {{ |b| return Rust::ControlFlow::Break[b] }}", atom(&s));
        }
        let ret = self.cx.full(&self.rets[self.rets.len() - 1]);
        if con_name(&t) == "Poll" || con_name(&ret) == "Poll" {
            // An Err leaves as whatever this function wraps its errors in.
            let from = result_in(&t).map(|r| r[1].clone()).unwrap_or(unit());
            let to = result_in(&ret).map(|r| r[1].clone()).unwrap_or(unit());
            let conv = self.convert("e", &from, &to, inner.line);
            return format!("{}.try {{ |e| return {} }}", atom(&s), wrap_err(&ret, &format!("Err[{}]", conv)));
        }
        let mut conv = "e".to_string();
        if let (Ty::Con(_, a), Ty::Con(n, b)) = (&t, &ret) {
            if n == "Result" {
                conv = self.convert("e", &a[1], &b[1], inner.line);
            }
        }
        format!("{}.try {{ |e| return Err[{}] }}", atom(&s), conv)
    }

    // ---- formatting ----

    // format!() in a program that may look at the capacity of what comes out: std starts with a guess,
    // and then writes piece by piece.
    fn measured(&mut self, pieces: &Vec<Piece>, f: &Expr) -> String {
        let lits: usize = pieces.iter().map(|p| p.lit.len()).sum();
        let guess = if pieces[0].lit.is_empty() && lits < 16 { 0 } else { lits * 2 };
        format!("Rust.formatted({}, {})", guess, self.arguments(f))
    }

    fn interp(&mut self, pieces: &Vec<Piece>) -> String {
        self.settle_args(pieces);
        let mut out = String::new();
        self.ends_clean = false;
        for p in pieces {
            out.push_str(&escape(&p.lit));
            self.ends_clean = !p.lit.is_empty() && !p.lit.ends_with('\n');
            if let Some(a) = &p.arg {
                if let (ExprKind::Str(s), "") = (&a.kind, p.spec.as_str()) {
                    out.push_str(&escape(s));
                    self.ends_clean = !s.is_empty() && !s.ends_with('\n');
                    continue;
                }
                if let (ExprKind::Int(s, _), "") = (&a.kind, p.spec.as_str()) {
                    if fits_anywhere(s) && ruby_number(s) == *s && con_name(&self.ty(a)) != "f32" {
                        out.push_str(s);
                        self.ends_clean = true;
                        continue;
                    }
                }
                if p.spec.contains('?') && show(&self.cx.exact(&self.cx.types[a.id])).contains("AssertUnwindSafe<") {
                    die(a.line, "an AssertUnwindSafe is nothing but what is in it here, so `{:?}` cannot show it");
                }
                let parts = self.format_arg(a, p);
                let s = parts[0].clone();
                let t = con_name(&self.ty(a));
                let plain = is_int(&t) || t == "f32" || self.cx.is_user(&t) || ["str", "String", "char", "bool"].contains(&t.as_str());
                let code = if p.spec.is_empty() {
                    if plain { s } else { format!("Rust.display({})", s) }
                } else if p.spec == "?" && !self.shows_borrow(a) {
                    format!("Rust.debug({})", s)
                } else {
                    format!("Rust.fmt({}{})", parts.join(", "), self.debug_bits(a, &p.spec))
                };
                self.ends_clean = is_int(&t) || is_float(&t) || t == "bool" || p.spec == "?" && self.debugs_plainly(&self.own_ty(a));
                out.push_str(&format!("#{{{}}}", code));
            }
        }
        out
    }

    // Rust::Arguments[..]: the pieces of a format string, still apart.
    fn arguments(&mut self, e: &Expr) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut lit = String::new();
        if let ExprKind::Format(pieces) = &e.kind {
            self.settle_args(pieces);
            for p in pieces {
                lit.push_str(&p.lit);
                if let Some(a) = &p.arg {
                    // rustc folds plain literals into the text around them.
                    match &a.kind {
                        ExprKind::Str(s) if p.spec.is_empty() => {
                            lit.push_str(s);
                            continue;
                        }
                        ExprKind::Int(s, _) if p.spec.is_empty() && fits_anywhere(s) => {
                            lit.push_str(s);
                            continue;
                        }
                        _ => {}
                    }
                    if !lit.is_empty() {
                        out.push(format!("\"{}\"", escape(&lit)));
                        lit = String::new();
                    }
                    let parts = self.format_arg(a, p).join(", ");
                    // As keywords in a call; in a list they are a hash at the end.
                    out.push(format!("[{}{}]", parts, self.debug_bits(a, &p.spec)));
                }
            }
        }
        if !lit.is_empty() {
            out.push(format!("\"{}\"", escape(&lit)));
        }
        format!("Rust::Arguments[{}]", out.join(", "))
    }

    // The value to print, its spec if it has one, and any width or precision the spec asks for.
    fn format_arg(&mut self, a: &Expr, p: &Piece) -> Vec<String> {
        let t = self.ty(a);
        let shown = if self.cx.low && p.spec.ends_with('p') { self.address_of(a) } else { self.shown(a) };
        let whole = self.own_ty(a);
        let mut out = vec![radix_view(&shown, &con_name(&t), &p.spec)];
        if !p.spec.is_empty() {
            if p.spec.ends_with('?') && is_con(&t, "Iter") && self.is_printable(a) {
                self.want("iterators".to_string());
            } else if p.spec.ends_with('?') && self.shows_iter(&whole, &mut Vec::new()) && (!is_con(&strip(&whole), "Iter") || has_no_source(a)) {
                // Out of a field or a parameter it may be any iterator. It knows what std calls it, or else
                // refuses to be printed when it comes to that.
                self.want("iterators".to_string());
                self.want("untraced iterators".to_string());
            } else if p.spec.ends_with('?') && self.shows_iter(&whole, &mut Vec::new()) {
                die(a.line, "`{:?}` on an iterator would print the private parts of std's; collect it first");
            }
            // `P` is the address of what a reference points at; `p` lets the type itself decide.
            let spec = match &p.spec {
                s if s.ends_with('p') && self.own_ty(a) != t => format!("{}P", &s[..s.len() - 1]),
                s => s.clone(),
            };
            out.push(format!("\"{}\"", escape(&spec)));
            for x in &p.spec_args {
                let x = self.shown(x);
                out.push(x);
            }
        }
        out
    }

    // Whether printing these could fail, or go to something that sees the pieces.
    fn may_stop(&mut self, e: &Expr) -> bool {
        self.sinks || self.may_fail(e)
    }

    // May printing this stop in the middle? What came before is out by then.
    fn breaks_off(&mut self, e: &Expr) -> bool {
        if (self.fails || self.interrupts) && self.may_fail(e) {
            return true;
        }
        let ExprKind::Format(pieces) = &e.kind else { return false };
        !self.brittle.is_empty() && pieces.iter().any(|p| {
            p.arg.as_ref().is_some_and(|a| {
                let t = self.ty(a);
                self.compares_oddly(&t, &mut Vec::new(), &|g, n| g.brittle.contains(n) || n.starts_with("dyn"))
            })
        })
    }

    fn may_fail(&mut self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Format(pieces) => pieces.iter().any(|p| match &p.arg {
                Some(a) => {
                    let t = con_name(&self.ty(a));
                    !(is_int(&t) || is_float(&t) || ["str", "String", "char", "bool", "()"].contains(&t.as_str()))
                }
                None => false,
            }),
            _ => false,
        }
    }

    pub fn shown(&mut self, a: &Expr) -> String {
        match self.settled.iter().rev().find(|(id, _)| *id == a.id) {
            Some((_, name)) => name.clone(),
            None => {
                let s = self.rv(a);
                self.pure_unit(a, s)
            }
        }
    }

    // Rust evaluates each argument of a format string once, in the order they are written, and only
    // then starts printing. Where Ruby's interpolation would show the difference, they go into
    // variables first. Captured names come last, which their ids say too.
    fn settle_args(&mut self, pieces: &Vec<Piece>) {
        for p in pieces.iter().filter(|p| !p.spec.is_empty()) {
            let tr = match p.spec.chars().last() {
                Some('x') => "LowerHex",
                Some('X') => "UpperHex",
                Some('b') => "Binary",
                Some('o') => "Octal",
                Some('e') => "LowerExp",
                Some('E') => "UpperExp",
                _ => continue,
            };
            if let Some(a) = &p.arg {
                self.formats_as(tr, &self.own_ty(a));
            }
        }
        let mut used: Vec<Expr> = Vec::new();
        for p in pieces {
            used.extend(p.spec_args.iter().cloned());
            used.extend(p.arg.iter().cloned());
        }
        let mut last = 0;
        let mut needed = false;
        for (i, a) in used.iter().enumerate() {
            if self.is_fixed(a) {
                continue;
            }
            needed = needed || a.id <= last || used[..i].iter().any(|b| self.could_change(b, a));
            last = a.id;
        }
        if !needed {
            return;
        }
        let mut late: Vec<Expr> = used.into_iter().filter(|a| !self.is_fixed(a)).collect();
        late.sort_by_key(|a| a.id);
        late.dedup_by_key(|a| a.id);
        for a in late {
            let v = self.rv(&a);
            let name = self.temp();
            self.ahead.push(format!("{} = {}", name, v));
            self.settled.push((a.id, name));
        }
    }

    fn is_fixed(&self, a: &Expr) -> bool {
        self.repeatable(a) || matches!(&a.kind, ExprKind::Str(_) | ExprKind::Float(_) | ExprKind::Char(_) | ExprKind::Bool(_))
    }

    // Whether working out `later` might change what `shown` looks like.
    fn could_change(&mut self, shown: &Expr, later: &Expr) -> bool {
        if let ExprKind::Path(p) = &shown.kind {
            let mut touched = false;
            walk(later, &mut |e| {
                if let ExprKind::Path(q) = &e.kind {
                    touched = touched || q.segs == p.segs;
                }
            });
            if touched && shown.id > later.id {
                return true;
            }
        }
        let t = self.ty(shown);
        // Behind an Rc, or in a list, others can get at it too.
        self.repeatable(shown) && self.shifts(&t, &mut Vec::new()) || self.acts(later) && (self.has_cell(&t, &mut Vec::new()) || self.shows_globals(&t))
    }

    // Might this change something that anybody can get at?
    fn acts(&self, e: &Expr) -> bool {
        let mut any = self.disturbs(e);
        walk(e, &mut |x| {
            let sig = match &x.kind {
                ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                    Some(c) => &self.cx.sigs[c.sig],
                    None => return,
                },
                ExprKind::Method(_, _, _, _) => match self.cx.res.get(&x.id) {
                    Some(r) => &self.cx.sigs[r.callee.sig],
                    None => return,
                },
                _ => return,
            };
            let cell = ["Cell", "RefCell", "Mutex", "RwLock", "OnceCell", "OnceLock", "UnsafeCell", "Once", "LocalKey"].contains(&sig.owner.as_str()) || sig.owner.starts_with("Atomic");
            any = any || sig.user || cell && !["get", "borrow", "load"].contains(&sig.name.as_str());
        });
        any
    }

    // Is this printed by code of the program's own, in a program with statics that change?
    fn shows_globals(&mut self, t: &Ty) -> bool {
        let own = |x: &Ty| self.cx.has_impl(x, "Display") || self.cx.has_impl(x, "Debug") && !self.cx.derives(&con_name(x), "Debug");
        let bare = strip(t);
        if !self.cx.is_user(&con_name(&bare)) || !own(&bare) {
            return false;
        }
        let statics: Vec<Ty> = self.cx.consts.values().cloned().collect();
        statics.iter().any(|x| con_name(x) == "LocalKey" || self.has_cell(x, &mut Vec::new()))
    }

    // An iterator whose every part is known, down to where the items come from, prints like std's.
    fn is_printable(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Ref(_, x) => self.is_printable(x),
            ExprKind::Path(p) if p.segs.len() == 1 => self.name_of(&p.segs[0]).and_then(|n| self.iters.get(&n)).map(|init| self.is_printable(init)).unwrap_or(false),
            ExprKind::Call(f, _) => match (&f.kind, self.cx.calls.get(&f.id)) {
                (ExprKind::Path(p), Some(c)) => self.cx.sigs[c.sig].owner == "iter" && ["repeat", "repeat_n", "once", "successors", "empty"].contains(&p.segs[p.segs.len() - 1].as_str()),
                _ => false,
            },
            ExprKind::Method(recv, name, _, args) => {
                let sig = match self.cx.res.get(&e.id) {
                    Some(r) if !self.cx.sigs[r.callee.sig].user => &self.cx.sigs[r.callee.sig],
                    _ => return false,
                };
                let adapters = [
                    "map", "filter", "enumerate", "rev", "zip", "take", "skip", "chain", "peekable", "cloned", "copied", "step_by", "cycle", "skip_while", "take_while",
                    "inspect", "scan", "filter_map", "map_while", "by_ref", "clone", "iter", "into_iter",
                ];
                let from = self.ty(recv);
                let closed = |t: &Ty| is_con(t, "RangeInclusive") && con_name(&payload(t)[0]) == "char";
                if closed(&from) || args.first().map(|a| closed(&self.ty(a))).unwrap_or(false) {
                    return false;
                }
                if sig.owner == "Iter" || sig.name == "clone" {
                    // std counts steps through unsigned ranges in a way of its own.
                    let odd = name == "step_by" && (is_range(&from) && !is_signed(&con_name(&payload(&from)[0])) || !is_range(&from) && !is_con(&from, "Iter"));
                    return adapters.contains(&name.as_str()) && !odd && (is_range(&from) || self.is_printable(recv)) && (name != "chain" && name != "zip" || is_range(&self.ty(&args[0])) || ["Vec", "Array"].contains(&con_name(&self.ty(&args[0])).as_str()) || self.is_printable(&args[0]));
                }
                match self.cx.exact(&self.cx.types[e.id]) {
                    Ty::Con(_, item) if !item.is_empty() => iter_name(&sig.owner, name, &item[0]).is_some(),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn shows_iter(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        let t = strip(t);
        if con_name(&t) == "Iter" {
            return true;
        }
        if seen.contains(&show(&t)) {
            return false;
        }
        seen.push(show(&t));
        let mut inner = payload(&t);
        if self.cx.derives(&con_name(&t), "Debug") {
            inner.extend(self.cx.field_types(&t));
        }
        inner.iter().any(|x| self.shows_iter(x, seen))
    }

    fn has_cell(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        let t = strip(t);
        let name = con_name(&t);
        if ["Cell", "RefCell", "Mutex", "RwLock", "OnceCell", "OnceLock"].contains(&name.as_str()) || name.starts_with("Atomic") || name.starts_with("dyn ") {
            return true;
        }
        if seen.contains(&show(&t)) {
            return false;
        }
        seen.push(show(&t));
        let mut inner = payload(&t);
        inner.extend(self.cx.field_types(&t));
        inner.iter().any(|x| self.has_cell(x, seen))
    }

    // `{:x?}` on something with negative numbers inside has to know how wide they are.
    fn debug_bits(&mut self, a: &Expr, spec: &str) -> String {
        let t = self.ty(a);
        if spec.ends_with('?') && self.shows_borrow(a) {
            return ", refs: true".to_string();
        }
        if !(spec.ends_with("x?") || spec.ends_with("X?")) || is_int(&con_name(&t)) {
            return String::new();
        }
        let mut found: Vec<u32> = Vec::new();
        self.signed_widths(&t, &mut Vec::new(), &mut found);
        match found.len() {
            0 => String::new(),
            1 => format!(", bits: {}", found[0]),
            _ => die(a.line, "`{:x?}` over signed integers of several sizes is not supported"),
        }
    }

    // Programs with raw pointers have the same object for `&mut x`, but Debug follows only that one.
    fn shows_borrow(&mut self, a: &Expr) -> bool {
        if !self.cx.low {
            return false;
        }
        let (mut borrowed, mut raw) = (false, false);
        let mut todo = vec![strip(&self.ty(a))];
        let mut seen: Vec<String> = Vec::new();
        while let Some(t) = todo.pop() {
            borrowed = borrowed || matches!(&t, Ty::RefMut(x) if self.kind(x) != Kind::InPlace);
            raw = raw || is_con(&t, "*ptr");
            if raw && borrowed {
                die(a.line, "printing `&mut` references and raw pointers in one `{:?}` is not supported");
            }
            if !is_con(&t, "*ptr") && !seen.contains(&show(&t)) {
                seen.push(show(&t));
                if let Ty::Ref(x) | Ty::RefMut(x) = &t {
                    todo.push(*x.clone());
                    continue;
                }
                todo.extend(payload(&t));
                if self.cx.derives(&con_name(&t), "Debug") {
                    todo.extend(self.cx.field_types(&t));
                }
            }
        }
        borrowed
    }

    fn signed_widths(&mut self, t: &Ty, seen: &mut Vec<String>, found: &mut Vec<u32>) {
        let t = strip(t);
        let name = con_name(&t);
        if is_int(&name) && is_signed(&name) && !found.contains(&int_bits(&name)) {
            found.push(int_bits(&name));
        }
        if seen.contains(&show(&t)) {
            return;
        }
        seen.push(show(&t));
        let mut inner = payload(&t);
        inner.extend(self.cx.field_types(&t));
        for x in inner {
            self.signed_widths(&x, seen, found);
        }
    }

    fn format_of(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Format(pieces) => self.interp(pieces),
            _ => String::new(),
        }
    }

    fn macro_call(&mut self, e: &Expr, name: &str, args: &Vec<Expr>) -> String {
        let outer = std::mem::take(&mut self.ahead);
        let s = self.macro_text(e, name, args);
        let ahead = std::mem::replace(&mut self.ahead, outer);
        if ahead.is_empty() { s } else { format!("({}; {})", ahead.join("; "), s) }
    }

    // The message of a failed assertion, which only gets worked out if it does fail.
    fn message(&mut self, e: &Expr) -> String {
        let outer = std::mem::take(&mut self.ahead);
        let s = self.format_of(e);
        let ahead = std::mem::replace(&mut self.ahead, outer);
        if ahead.is_empty() { format!("{{ \"{}\" }}", s) } else { format!("{{ {}; \"{}\" }}", ahead.join("; "), s) }
    }

    // A call with a message as its block. What is made for that lives on outside of it.
    fn with_message(&mut self, e: &Expr, call: &dyn Fn(String) -> String) -> String {
        let mark = self.temps.len();
        let text = call(self.message(e));
        let made = &self.temps[mark..];
        if made.is_empty() { text } else { format!("({} = nil; {})", made.join(" = "), text) }
    }

    fn macro_text(&mut self, e: &Expr, name: &str, args: &Vec<Expr>) -> String {
        match name {
            "matches" => {
                let outer = std::mem::replace(&mut self.in_matches, true);
                let s = self.expr(&args[0]);
                self.in_matches = outer;
                s
            }
            "println" | "print" | "eprintln" | "eprint" if self.breaks_off(&args[0]) => {
                let to = if name.starts_with('e') { "$stderr" } else { "$stdout" };
                format!("{}.print_pieces({}, {}{})", if self.spawns { "Rust::Sys" } else { "Rust" }, to, self.arguments(&args[0]), if name.ends_with("ln") { ", \"\\n\"" } else { "" })
            }
            "println" | "eprintln" => {
                let s = self.format_of(&args[0]);
                let puts = if name == "println" { "puts" } else { "$stderr.puts" };
                if s.is_empty() {
                    return puts.to_string();
                }
                // `puts` swallows a trailing newline, so only use it when the text cannot end in one.
                if self.ends_clean {
                    return format!("{} \"{}\"", puts, s);
                }
                format!("{} \"{}\\n\"", puts.replace("puts", "print"), s)
            }
            "print" => format!("print \"{}\"", self.format_of(&args[0])),
            "eprint" => format!("$stderr.print \"{}\"", self.format_of(&args[0])),
            "format" => {
                // Written out, `format!` is a block with a statement in it: its temporaries end there.
                let mark = self.temps.len();
                if let (true, ExprKind::Format(pieces)) = (self.asks_capacity, &args[0].kind) {
                    let pieces = folded(pieces);
                    if pieces.iter().any(|p| p.arg.is_some()) {
                        let f = Expr { kind: ExprKind::Format(pieces.clone()), ..args[0].clone() };
                        let s = self.measured(&pieces, &f);
                        let done = self.drop_temps(mark);
                        return if done.is_empty() { s } else { format!("Rust.after({}) {{ {} }}", s, done.join("; ")) };
                    }
                }
                let s = self.format_of(&args[0]);
                let s = if s.contains("#{") { format!("\"{}\"", s) } else { format!("+\"{}\"", s) };
                let done = self.drop_temps(mark);
                if done.is_empty() { s } else { format!("Rust.after({}) {{ {} }}", s, done.join("; ")) }
            }
            "format_args" if std::mem::take(&mut self.flat) => format!("\"{}\"", self.format_of(&args[0])),
            "format_args" => self.arguments(&args[0]),
            "dbg" => {
                let text = self.expr(&args[0]);
                if let ExprKind::Tuple(items) = &args[1].kind {
                    if items.is_empty() {
                        return format!("$stderr.puts {}", text);
                    }
                }
                let v = self.val(&args[1]);
                format!("Rust.dbg({}, {})", text, v)
            }
            "write" | "writeln" => {
                if self.cx.res.contains_key(&e.id) {
                    // Most of std's own writers take the text as a whole.
                    let sig = &self.cx.sigs[self.cx.res[&e.id].callee.sig];
                    self.flat = !sig.in_trait && sig.trait_name == "std::Write" && is_lib_line(self.cx.defs[self.cx.res[&e.id].callee.sig].line) && !["std::BufWriter", "std::Empty", "std::Sink"].contains(&sig.owner.as_str());
                    let pieces = match &args[1].kind {
                        ExprKind::Macro(_, f) => &f[0],
                        _ => &args[1],
                    };
                    if self.flat && self.breaks_off(pieces) {
                        // Only the trait's own way notices a Display that gives up halfway.
                        self.flat = false;
                        if let Some(id) = self.cx.under("std::Write", "write_fmt_pieces").first().copied() {
                            self.cx.res.get_mut(&e.id).unwrap().callee.sig = id;
                        }
                    }
                    return self.method(e, &args[0], "write_fmt", &args[1..].to_vec(), false);
                }
                let t = self.rv(&args[0]);
                let f = match &args[1].kind {
                    ExprKind::Macro(_, f) => f[0].clone(),
                    _ => args[1].clone(),
                };
                if self.asks_capacity || self.streams && self.may_stop(&f) || self.breaks_off(&f) {
                    return format!("{}.write_fmt({})", atom(&t), self.arguments(&f));
                }
                format!("{}.write_fmt(\"{}\")", atom(&t), self.format_of(&f))
            }
            "panic" | "unreachable" | "todo" | "unimplemented" => {
                let s = self.format_of(&args[0]);
                let lead = match name {
                    "unreachable" => "internal error: entered unreachable code",
                    "todo" => "not yet implemented",
                    "unimplemented" => "not implemented",
                    _ => "",
                };
                let msg = if lead.is_empty() {
                    if s.is_empty() { "explicit panic".to_string() } else { s }
                } else if s.is_empty() {
                    lead.to_string()
                } else {
                    format!("{}: {}", lead, s)
                };
                // `panic!("{}", text)` hands over the text itself, which always makes a String.
                let bare = match &args[0].kind {
                    ExprKind::Format(p) => p.len() == 1 && p[0].lit.is_empty() && p[0].spec.is_empty(),
                    _ => false,
                };
                format!("{}raise(Rust::Panic, {}\"{}\")", self.sites.plant(), if bare && !msg.contains("#{") { "+" } else { "" }, msg)
            }
            "assert" | "debug_assert" => {
                let c = self.rv(&args[0]);
                if args.len() == 2 {
                    return self.with_message(&args[1], &|m| format!("Rust.assert({}) {}", c, m));
                }
                format!("Rust.assert({})", c)
            }
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                if let (Ty::RefMut(_), Ty::RefMut(_), false) = (self.own_ty(&args[0]), self.own_ty(&args[1]), self.cx.low) {
                    self.wants_low = true;
                }
                self.compared(&self.own_ty(&args[0]));
                let a = self.rv(&args[0]);
                let b = if self.cx.is_pointer(&self.cx.types[args[0].id]) { self.coerced(&args[1]) } else { self.rv(&args[1]) };
                let f = if name.ends_with("_ne") { "assert_ne" } else { "assert_eq" };
                let b = match self.cx.calls.get(&e.id).cloned() {
                    Some(c) => {
                        let c = self.cx.close(&c);
                        format!("{}, ->(x, y) {{ {} }}", b, self.call_sig(&c, "x", &vec!["y".to_string()], &con("bool")))
                    }
                    None => match (self.items_eq(&self.own_ty(&args[0]), &self.own_ty(&args[1])), self.std_slot(&self.ty(&args[0]), "PartialEq", &self.ty(&args[1]))) {
                        (Some(eq), _) => format!("{}, ->(x, y) {{ Rust.same_items?(x, y, {}) }}", b, eq),
                        (_, Some(slot)) => format!("{}, ->(x, y) {{ x.{}(y) }}", b, slot),
                        _ => b,
                    },
                };
                if args.len() > 2 {
                    return self.with_message(&args[2], &|m| format!("Rust.{}({}, {}) {}", f, a, b, m));
                }
                format!("Rust.{}({}, {})", f, a, b)
            }
            "asm" | "naked_asm" => die(e.line, "there is no assembler in Ruby"),
            _ => die(e.line, &format!("macro `{}!` is not supported", name)),
        }
    }

    // ---- expressions ----

    pub fn expr(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        let standing = self.standing == e.id;
        let s = self.sited(e, &|g| g.plain_expr(e));
        let leaves = match &e.kind {
            _ if standing => false,
            ExprKind::Return(_) | ExprKind::Break(_, _) | ExprKind::Continue(_) => true,
            ExprKind::Block(_) | ExprKind::If(_, _, _) | ExprKind::Match(_, _) => self.cx.expr_diverges(e) && ["return", "break", "next"].iter().any(|w| s.contains(w)),
            _ => false,
        };
        // Ruby will not have `return` where somebody waits for a value, unless it might not happen.
        if leaves { format!("({} if true)", s) } else { s }
    }

    fn plain_expr(&mut self, e: &Expr) -> String {
        let elide = self.elide;
        self.elide = false;
        if e.line > 0 {
            self.line = e.line;
        }
        match &e.kind {
            ExprKind::Int(text, _) => match con_name(&self.ty(e)).as_str() {
                "f64" => format!("{}.0", text.trim_end_matches('_')),
                // `0xffff_ffff_i32`, where somebody allowed that, is what its bits say.
                n if text.len() > 2 && is_int(n) && wrapped(int_value(text), n) != int_value(text).to_string() => wrapped(int_value(text), n),
                _ => ruby_number(text),
            },
            ExprKind::Float(text) => {
                let text = ruby_number(&text.replace("f32", ""));
                let s = if text.contains('.') { text.clone() } else { text.replace("e", ".0e") };
                if con_name(&self.ty(e)) != "f32" {
                    return s;
                }
                // Straight to 24 bits: by way of a double it could round twice.
                let digits = text.replace("_", "");
                let (once, twice) = (digits.parse::<f32>().unwrap(), digits.parse::<f64>().unwrap() as f32);
                if once == twice { format!("{}.f32", s) } else { format!("{:?}.f32", once as f64) }
            }
            ExprKind::Str(s) => format!("\"{}\"", escape(s)),
            ExprKind::Char(c) => char_lit(*c),
            ExprKind::Bool(b) => b.to_string(),
            ExprKind::Path(p) => {
                let s = self.path(e, p);
                if self.given.get(&s).is_some_and(|by| *by != e.id) {
                    self.clones_code = true;
                    self.reused = true;
                }
                s
            }
            ExprKind::Unary(op, inner) => self.unary(e, op, inner),
            ExprKind::Ref(is_mut, inner) => if let Some(s) = self.linked(inner) {
                s
            } else if *is_mut {
                self.mutref(inner)
            } else if self.is_placed(&self.own_ty(inner)) {
                format!("{}.cell", self.place(inner, false))
            } else {
                // Somebody may want to see the guard itself, and not only what it guards.
                let seen = is_con(&self.own_ty(inner), "Guard") && self.cx.expect.get(&e.id).is_none_or(|t| is_con(&strip(&self.cx.full(t)), "Guard"));
                let quiet = self.quiet;
                self.quiet = quiet && !seen;
                let s = self.hold(inner);
                self.quiet = quiet;
                s
            },
            ExprKind::Binary(op, a, b) => self.binary(e, op, a, b),
            ExprKind::Assign(op, a, b) => {
                let s = self.assignment(e, op, a, b);
                self.assigned_to(a);
                s
            }
            ExprKind::Call(f, args) => self.call(e, f, args),
            ExprKind::Method(recv, name, _, args) => self.method(e, recv, name, args, elide),
            ExprKind::Field(base, name) => {
                let s = self.base(base, e.id);
                let t = self.chain_end(e.id);
                if con_name(&t) == "tuple" {
                    return format!("{}[{}]", atom(&s), &name[1..]);
                }
                if self.is_union(&t) {
                    let t = self.exact_ty(e);
                    return format!("{}.load({})", atom(&s), self.type_ref(&t));
                }
                self.read_field(&s, name, &t)
            }
            ExprKind::Index(base, i) => {
                let place = std::mem::replace(&mut self.whole_place, false);
                if let (Some(c), true) = (self.cx.calls.get(&e.id).cloned(), self.written.contains(&e.id)) {
                    let c = self.cx.close(&c);
                    let it = self.own_ty(i);
                    if self.cx.sigs[c.sig].user && self.cx.callee(&c.self_ty, "index_mut", &vec![it]).is_some() {
                        let r = self.index_mut(e, base, i);
                        let t = self.own_ty(e);
                        return if self.kind(&t) == Kind::Value { format!("{}.v", r) } else { r };
                    }
                }
                let s = self.base(base, e.id);
                if let Some(c) = self.cx.calls.get(&e.id).cloned() {
                    let c = self.cx.close(&c);
                    let k = self.val(i);
                    // It gives a reference, which can be a place, and what is asked for is what is there.
                    let read = if !place && self.cx.sigs[c.sig].user && self.is_placed(&self.own_ty(e)) { ".v" } else { "" };
                    if self.cx.rnames[c.sig] == "[]" && c.args.is_empty() {
                        self.instance(&c);
                        return format!("{}[{}]{}", atom(&s), k, read);
                    }
                    return format!("{}.{}({}){}", atom(&s), self.name_ref(&c), k, read);
                }
                let of = self.chain_end(e.id);
                if let Some(borrow) = self.key_view(&of, i) {
                    let map = if is_word(&s) { s.clone() } else { self.temp() };
                    let s = if is_word(&s) { s } else { format!("({} = {})", map, s) };
                    self.borrowed_key = Some((i.id, map, borrow));
                    let k = self.val(i);
                    return format!("{}.fetch({})", s, k);
                }
                let k = if cuts(&self.ty(i)) { self.slice_range(i) } else { self.rv(i) };
                let n = con_name(&of);
                if n == "HashMap" || n == "BTreeMap" {
                    let have = self.ty(i);
                    let k = as_key(&k, &have, &payload(&of)[0]).unwrap_or(k);
                    return format!("{}.fetch({})", atom(&s), k);
                }
                if n == "str" || n == "String" {
                    if self.is_known("str") {
                        return format!("Rust.piece({}, {})", s, strip_parens(&k));
                    }
                    return format!("{}.byte_slice({})", atom(&s), strip_parens(&k));
                }
                if cuts(&self.ty(i)) {
                    // The same slice, wherever it is asked for, starts at the same address.
                    let lent = self.cx.low || self.written.contains(&e.id);
                    if let (Some(text), false) = (self.text_of_bytes(base, &s), lent) {
                        return format!("{}.bytes_at({})", text, strip_parens(&k));
                    }
                    return format!("{}.slice_{}({})", atom(&s), if lent { "mut" } else { "at" }, strip_parens(&k));
                }
                if let Some(text) = self.text_of_bytes(base, &s) {
                    return format!("{}.byte_fetch({})", text, strip_parens(&k));
                }
                if n != "VecDeque" && self.is_there(base, i) {
                    return format!("{}[{}]", atom(&s), strip_parens(&k));
                }
                format!("{}.{}({})", atom(&s), if n == "VecDeque" { "pick" } else { "fetch" }, k)
            }
            ExprKind::Range(a, b, incl) => {
                let t = self.own_ty(e);
                let ends: Vec<&Expr> = a.iter().chain(b.iter()).map(|x| &**x).collect();
                // `map.range(&a..&b)`: the type is that of the keys, but nothing is given away.
                let lent = ends.iter().any(|x| matches!(self.own_ty(x), Ty::Ref(_)));
                if !lent && self.needs_drop(&t) {
                    // The ends move in, as they would into a struct.
                    let mark = self.drop_mark();
                    let texts: Vec<String> = ends.iter().map(|x| self.kept_val(x)).collect();
                    let mut texts = self.guarded(&ends, texts, mark).into_iter();
                    let lo = a.as_ref().and_then(|_| texts.next());
                    return self.range_lit(lo, texts.next(), *incl, &t);
                }
                let lo = a.as_ref().map(|x| self.rv(x));
                let hi = b.as_ref().map(|x| self.rv(x));
                self.range_lit(lo, hi, *incl, &t)
            }
            ExprKind::Cast(inner, _) => {
                let to = self.own_ty(e);
                self.cast(inner, &to)
            }
            ExprKind::Try(inner) => self.try_expr(inner),
            ExprKind::If(_, _, _) => {
                let s = self.if_expr(e, "if");
                format!("{}\nend", s)
            }
            ExprKind::Let(p, inner) => {
                if self.binds_mut(p) {
                    self.mark_written(inner);
                }
                let before = std::mem::take(&mut self.prologue);
                let test = if spread(p).iter().any(|p| self.binds_cell(p)) {
                    let (s, cell) = self.subject_cell(inner);
                    self.test_cell(&s, p, &cell)
                } else {
                    let s = self.subject(inner, p);
                    self.test_item(inner, &s, p)
                };
                let mut acts = std::mem::replace(&mut self.prologue, before);
                if acts.is_empty() {
                    return test;
                }
                if self.chained || self.in_matches {
                    // `if let Some(n) = &mut x && *n > 1`: the rest of the condition uses them already.
                    return format!("({} && ({}; true))", test, acts.join("; "));
                }
                self.prologue.append(&mut acts);
                test
            }
            ExprKind::Match(subject, arms) => match self.as_if_let(e, subject, arms) {
                Some(e) => self.expr(&e),
                None => self.match_expr(subject, arms),
            },
            ExprKind::Block(b) => {
                let s = self.open_block(b);
                if s.starts_with("begin\n") && s.matches("\nbegin").count() == 0 && s.ends_with("\nend") && s.contains("\nensure\n") {
                    return s;
                }
                format!("begin\n{}\nend", indent(&s))
            }
            ExprKind::Labeled(label, b) => {
                self.loops.push(LoopCtx { label: label.clone(), throwing: false, shares: false });
                let mark = self.temps.len();
                let s = self.open_block(b);
                self.loops.pop();
                let s = format!("catch(:{}) do\n{}\nend", label, indent(&s));
                // What outlives a block of Ruby has to be there before it.
                let late: Vec<String> = self.temps[mark..].iter().map(|t| format!("{} = nil", t)).collect();
                if late.is_empty() { s } else { format!("begin\n{}\nend", indent(&format!("{}\n{}", late.join("\n"), s))) }
            }
            ExprKind::Async(b, takes) => {
                let mark = self.used.len();
                let ret = match self.own_ty(e) {
                    Ty::Con(_, args) => args[0].clone(),
                    _ => unit(),
                };
                self.rets.push(ret);
                let loops = std::mem::take(&mut self.loops);
                self.scopes.push(Scope::default());
                let depth = self.scopes.len();
                let body = self.block_body(b);
                let body = self.polled_unit(b, body);
                self.scopes.pop();
                self.loops = loops;
                self.rets.pop();
                let from = self.places.get(&e.id).copied();
                let code = format!("Rust::Future{}.new(-> {})", self.future_site(from), braces("", &body));
                self.note_captures(e, e);
                let from = if *takes == Takes::Params { self.outside } else { 0 };
                if *takes == Takes::Params {
                    // The arguments go along even if nothing in there mentions them.
                    self.whole = self.scopes[from].drops.clone();
                    self.captured.clear();
                    let whole = self.whole.clone();
                    self.used.extend(whole);
                }
                self.own_captures_from(code, mark, from, depth, *takes != Takes::UsedUp)
            }
            ExprKind::Await(inner) => {
                self.saw_return = true;
                let s = self.val(inner);
                let t = self.own_ty(inner);
                let own = strip(&t);
                if con_name(&own) != "Future" {
                    if let Some(c) = self.cx.callee(&own, "into_future", &Vec::new()) {
                        return format!("Rust.await({}.{})", atom(&s), self.name_ref(&c));
                    }
                    if let Some(c) = self.cx.callee(&own, "poll", &Vec::new()) {
                        self.instance(&c);
                        let have = self.cx.full(&t);
                        if layers(&have) > 1 && !self.uses_me(&c) {
                            // `(&mut pinned).await`: down to the one reference that `poll` takes.
                            let s = self.coerce(s, &have, &mut_to(own));
                            return format!("Rust.await({}, true)", s);
                        }
                    }
                }
                if let Ty::Ref(_) | Ty::RefMut(_) = self.cx.full(&t) {
                    return format!("Rust.await({}, true)", s);
                }
                format!("Rust.await({})", s)
            }
            ExprKind::While(label, c, b) => {
                self.scopes.push(Scope::default());
                let mark = self.temps.len();
                self.enter_loop(e);
                let known = self.mark();
                self.listen(e);
                let cond = self.cond(c);
                self.learn(c, e);
                let mut lead = std::mem::take(&mut self.prologue);
                lead.extend(std::mem::take(&mut self.takes));
                // Nothing but waiting for another thread, which gets nowhere while this one runs.
                if b.stmts.is_empty() && b.tail.is_none() && [".load(", ".compare_exchange", ".swap("].iter().any(|look| cond.contains(look)) {
                    lead.push("::Thread.pass".to_string());
                }
                // What `while let` looked at lives until the end of each pass.
                let looked_at: Vec<String> = self.temps[mark..].iter().rev().cloned().collect();
                let done = self.drop_temps(mark);
                self.raise_operands();
                self.loops.push(LoopCtx { label: label.clone(), throwing: false, shares: true });
                self.loops.pop();
                let own = std::mem::take(&mut self.scopes[0].drops);
                self.scopes[0].drops = own;
                let depth = self.scopes.len() - 1;
                let per_pass = std::mem::take(&mut self.scopes[depth].drops);
                let mut s = self.loop_text(label, &format!("while {}", cond), b, &lead, &per_pass);
                self.back_to(known);
                self.scopes.pop();
                for (name, d) in looked_at.into_iter().zip(done) {
                    self.scopes[depth - 1].drops.push(name);
                    s.push_str(&format!("\n{}", d));
                }
                s
            }
            ExprKind::Loop(label, b) => {
                self.enter_loop(e);
                self.loop_text(label, "while true", b, &Vec::new(), &Vec::new())
            }
            ExprKind::For(label, p, it, b) => {
                let told = self.range_told(it);
                self.enter_loop(e);
                let known = self.mark();
                let s = self.for_expr(label, p, it, b, told);
                self.back_to(known);
                s
            }
            ExprKind::Break(label, v) => {
                let v = match v {
                    Some(x) => jump_value(self.val(x)),
                    None => String::new(),
                };
                self.jump(label, "break", &v)
            }
            ExprKind::Continue(label) => self.jump(label, "next", ""),
            ExprKind::Return(v) => {
                let s = match v {
                    Some(x) => format!("return {}", jump_value(self.val(x))),
                    None => "return".to_string(),
                };
                self.saw_return = true;
                s
            }
            ExprKind::Closure(params, body, is_move) => self.lambda(e, params, body, *is_move),
            ExprKind::Tuple(items) => {
                if items.is_empty() { "nil".to_string() } else { format!("Tuple[{}]", self.vals(items).join(", ")) }
            }
            ExprKind::Array(items, _) => format!("[{}]", self.vals(items).join(", ")),
            // `[LIST; 3]` makes a new one each time.
            ExprKind::Repeat(x, n, false) if matches!(&x.kind, ExprKind::Path(p) if self.name_of(&p.segs[0]).is_none()) && self.cx.has_drop_glue(&self.own_ty(x), 0) => {
                format!("Array.new({}) {{ {} }}", self.rv(n), self.val(x))
            }
            ExprKind::Repeat(x, n, is_vec) => {
                let mut v = self.val(x);
                let mut first = String::new();
                if !self.repeatable(n) && !matches!(&x.kind, ExprKind::Int(_, _) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_)) {
                    let tmp = self.temp();
                    first = format!("{} = {}; ", tmp, v);
                    v = tmp;
                }
                let t = self.own_ty(x);
                let modest = !*is_vec || self.is_modest(n);
                let mut n = self.rv(n);
                if !modest {
                    n = format!("Rust.fits({}, {})", n, self.bytes_of(&t).0);
                }
                if t == unit() && (!is_digits(&n) || n.len() > 7) {
                    return in_turn(&first, format!("Rust.units({})", n));
                }
                let object = match &t {
                    Ty::Con(name, _) => !is_int(name) && !is_float(name) && !["bool", "char", "()"].contains(&name.as_str()),
                    _ => false,
                };
                if object {
                    let how = self.dup_block(&t);
                    if !self.needs_drop(&t) {
                        return in_turn(&first, format!("Rust.repeat({}, {}){}", v, n, how));
                    }
                    self.tidies = true;
                    let parts = self.drop_parts(&t).unwrap_or("true".to_string());
                    return in_turn(&first, format!("Rust.repeat({}, {}, {}){}", v, n, parts, how));
                }
                in_turn(&first, format!("Array.new({}, {})", n, v))
            }
            ExprKind::Struct(p, fields, base) => {
                let t = self.own_ty(e);
                if is_con(&t, "PhantomData") {
                    return self.phantom(&t); // `PhantomData {}`
                }
                let c = self.cx.braces_ctor(&p.canon, Some(&t)).unwrap();
                if is_range(&t) {
                    let (mut lo, mut hi) = (None, None);
                    if let Some(b) = base {
                        let whole = self.hold(b);
                        lo = Some(format!("{}.begin", atom(&whole)));
                        hi = Some(format!("{}.end", atom(&whole)));
                    }
                    for f in fields {
                        let v = self.val(&f.value);
                        if f.name == "start" { lo = Some(v) } else { hi = Some(v) }
                    }
                    return self.range_lit(lo, hi, con_name(&t).ends_with("Inclusive"), &t);
                }
                let class = self.ctor_name(&t, &c.variant, true);
                if self.is_union(&t) {
                    let whole = self.exact_ty(e);
                    let (_, of) = match self.cx.field_place(&whole, &fields[0].name) {
                        Some(found) => found,
                        None => die(e.line, &format!("cannot tell how `{}` lies in memory", show(&whole))),
                    };
                    let v = self.val(&fields[0].value);
                    return format!("{}.make({}, {}, {})", class, self.type_ref(&whole), self.type_ref(&of), v);
                }
                if c.shape == Shape::Unit && !c.variant.is_empty() && base.is_none() {
                    return class; // `Shape::Empty {}`
                }
                let mut parts = Vec::new();
                let values: Vec<&Expr> = fields.iter().map(|f| &f.value).collect();
                let mark = self.drop_mark();
                let texts: Vec<String> = values.iter().map(|x| self.kept_val(x)).collect();
                // The base comes last, if anybody can tell.
                let busy = base.as_ref().is_some_and(|b| !self.is_place(b) && self.disturbs(b)) && values.iter().any(|v| self.reads(v)) || base.as_ref().is_some_and(|b| !self.is_place(b)) && values.iter().any(|v| self.is_loud_body(v) || self.disturbs(v) || self.destructors && self.needs_drop(&self.own_ty(v)) && base.as_ref().is_some_and(|b| may_quit(b, &self.risky)));
                let (mut values, mut texts) = (values, texts);
                let last = base.as_ref().filter(|_| busy && self.needs_drop(&t));
                if let Some(b) = last {
                    values.push(b);
                    texts.push(self.hold(b));
                }
                let texts = self.guarded(&values, texts, mark);
                for (f, v) in fields.iter().zip(&texts) {
                    parts.push(if c.shape == Shape::Named || base.is_some() { format!("{}: {}", ident(&f.name), v) } else { v.clone() });
                }
                if last.is_some() {
                    return format!("Rust.with_moved_last({{ {} }}, {})", parts.join(", "), texts[texts.len() - 1]);
                }
                if let Some(b) = base {
                    if c.shape == Shape::Named && !self.needs_drop(&t) && self.is_derived_default(b, &t) {
                        // `..T::default()`: the other fields can go right in.
                        let args = payload(&t);
                        let def = self.cx.structs[&con_name(&t)].clone();
                        for f in def.fields.iter().filter(|d| !fields.iter().any(|f| f.name == d.name)) {
                            let ft = self.cx.field_ty(&def.generics, &args, &f.ty);
                            let ft = self.cx.full(&ft);
                            parts.push(format!("{}: {}", ident(&f.name), self.default_of(&ft)));
                        }
                        return format!("{}[{}]", class, parts.join(", "));
                    }
                }
                // Taking no more than what is Copy leaves the base as it was, with all it has to drop.
                let lent = base.is_some() && {
                    let whole = self.cx.field_types(&t);
                    c.fields.iter().zip(&whole).all(|(d, t)| fields.iter().any(|f| f.name == d.name) || self.cx.is_copy(t))
                };
                let moved = !lent && self.needs_drop(&t);
                if let (Some(b), false) = (base, moved) {
                    // What `..b` leaves usable in b is Copy, and copied.
                    let mut from = self.hold(b);
                    if self.is_place(b) {
                        let whole = self.cx.field_types(&t);
                        let rest: Vec<(usize, &FieldDef)> = c.fields.iter().enumerate().filter(|(i, d)| !fields.iter().any(|f| f.name == d.name) && self.is_copy_object(&whole[*i])).collect();
                        if !rest.is_empty() {
                            let base = if is_word(&from) { from.clone() } else { self.temp() };
                            for (i, d) in rest {
                                let name = ident(&d.name);
                                let old = self.read_field(&base, &d.name, &t); // a method may have the same name
                                parts.push(format!("{}: {}", name, self.copied(&old, &whole[i])));
                            }
                            if base != from {
                                from = format!("({} = {})", base, from);
                            }
                        }
                    }
                    return if busy { format!("Rust.with_last({{ {} }}, {})", parts.join(", "), from) } else { format!("Rust.with({}, {{ {} }})", from, parts.join(", ")).replace("{  }", "{}") };
                }
                if let Some(b) = base {
                    let how = if moved { "with_moved" } else { "with" };
                    let from = if moved { self.hold(b) } else { self.expr(b) };
                    if busy {
                        return format!("Rust.{}_last({{ {} }}, {})", how, parts.join(", "), from);
                    }
                    return format!("Rust.{}({}, {{ {} }})", how, from, parts.join(", ")).replace("{  }", "{}");
                }
                let order: Vec<usize> = fields.iter().filter_map(|f| f.name.strip_prefix('_').and_then(|n| n.parse().ok())).collect();
                if c.shape == Shape::Tuple && !order.is_sorted() {
                    // `S { 1: a, 0: b }`
                    let at: Vec<String> = (0..order.len()).map(|i| order.iter().position(|n| *n == i).unwrap_or(0).to_string()).collect();
                    return format!("{}[*[{}].values_at({})]", class, parts.join(", "), at.join(", "));
                }
                format!("{}[{}]", class, parts.join(", "))
            }
            ExprKind::Format(pieces) => format!("\"{}\"", self.interp(pieces)),
            ExprKind::Macro(name, args) => self.macro_call(e, name, args),
        }
    }

    fn unary(&mut self, e: &Expr, op: &str, inner: &Expr) -> String {
        if op == "*" {
            if self.is_boxed(inner) {
                return self.hold(inner);
            }
            let live = std::mem::replace(&mut self.live, false);
            let s = self.hold(inner);
            if live {
                return format!("{}.live", atom(&s));
            }
            let t = self.own_ty(inner);
            return self.as_written(e.id, &|g| g.step(s.clone(), &t));
        }
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            let s = self.val(inner);
            return format!("{}.{}", atom(&s), self.name_ref(&c));
        }
        if let (ExprKind::Int(text, _), "-") = (&inner.kind, op) {
            // `-128i8` is one number, though 128 is none.
            let n = con_name(&self.ty(inner));
            if is_int(&n) && is_signed(&n) {
                let v = int_value(text);
                return if v <= 1 << (int_bits(&n) - 1) { format!("-{}", ruby_number(text)) } else { wrapped((!v).wrapping_add(1), &n) };
            }
        }
        let s = self.rv(inner);
        let n = con_name(&self.ty(inner));
        if op == "!" && is_int(&n) {
            return self.negated(&s, &n);
        }
        if op == "-" && is_int(&n) && !is_digits(&s) {
            return format!("(-{}).{}", atom(&s), self.fitted(&n));
        }
        format!("{}{}", op, atom(&s))
    }

    fn negated(&self, s: &str, n: &str) -> String {
        if !is_int(n) { format!("!{}", atom(s)) } else if is_signed(n) { format!("~{}", atom(s)) } else { cut_to(&format!("(~{})", atom(s)), n) }
    }

    fn jump(&mut self, label: &str, word: &str, v: &str) -> String {
        let mut target = label.to_string();
        if target.is_empty() {
            if let Some(l) = self.loops.last() {
                if l.throwing {
                    target = l.label.clone();
                }
            }
        }
        if target.is_empty() {
            return if v.is_empty() { word.to_string() } else { format!("{} {}", word, v) };
        }
        let tag = if word == "next" { format!("{}_next", target) } else { target };
        if v.is_empty() { format!("throw :{}", tag) } else { format!("throw :{}, {}", tag, v) }
    }

    fn loop_body(&mut self, b: &Block, lead: &Vec<String>, drops: &Vec<String>) -> String {
        self.prologue = lead.clone();
        let body = self.block_body(b);
        if drops.is_empty() {
            return body;
        }
        self.scopes.push(Scope { drops: drops.clone(), ..Scope::default() });
        self.close_scope(body, false)
    }

    // `lead` runs at the top of every pass; `drops` names what each pass owns.
    fn loop_text(&mut self, label: &str, head: &str, b: &Block, lead: &Vec<String>, drops: &Vec<String>) -> String {
        let shares = head.starts_with("while");
        self.loops.push(LoopCtx { label: label.to_string(), throwing: false, shares });
        let mut body = self.loop_body(b, lead, drops);
        self.loops.pop();
        let tag = format!("throw :{}_next", label);
        if !label.is_empty() && body.contains(&tag) {
            // The body now lives in a catch block, so plain break/next must throw as well.
            self.loops.push(LoopCtx { label: label.to_string(), throwing: true, shares });
            body = self.loop_body(b, lead, drops);
            self.loops.pop();
            body = format!("catch(:{}_next) do\n{}\nend", label, indent(&body));
        }
        let text = format!("{}\n{}\nend", head, indent(&body));
        let stop = format!("throw :{}", label);
        let thrown = !label.is_empty() && ["\n", ",", " ", ";"].iter().any(|c| text.contains(&format!("{}{}", stop, c)));
        if thrown {
            return format!("catch(:{}) do\n{}\nend", label, indent(&text));
        }
        text
    }

    fn for_expr(&mut self, label: &str, p: &Pat, it: &Expr, b: &Block, told: (Option<Span>, Option<usize>)) -> String {
        let t = self.own_ty(it);
        let owned = match &t {
            Ty::Con(_, _) => self.needs_drop(&t),
            _ => false,
        };
        // `for x in list.iter().filter(|x| ..)` asks at the top of each pass, and needs no Filter.
        let picked = match &it.kind {
            ExprKind::Method(from, name, _, args) if name == "filter" && !owned && !self.cx.low && !self.is_own_method(it) => match (&args[0].kind, &p.kind) {
                (ExprKind::Closure(params, test, false), PatKind::Bind(_, _, RefKind::Move, None)) if calm(test) => Some((from, &args[0], params, test, args)),
                _ => None,
            },
            _ => None,
        };
        let mut s = match &picked {
            Some((from, _, _, _, _)) => {
                let t = self.own_ty(from);
                self.iterable(from, &t, p)
            }
            None => self.iterable(it, &t, p),
        };
        let mut after = String::new();
        if owned {
            // Whatever the loop does not get to still has to be dropped.
            let tmp = self.temp();
            self.on_exit(&tmp, &t);
            self.operands.insert(tmp.clone());
            after = format!("\n{}", self.drop_now(&tmp));
            s = format!("({} = {})", tmp, s);
        }
        self.scopes.push(Scope::default());
        let mut lines = Vec::new();
        let mut param = self.param(p, &mut lines);
        if param.starts_with('(') {
            param = param[1..param.len() - 1].to_string();
        }
        if let Some((from, closure, params, test, args)) = &picked {
            self.tell_closure("filter", from, args);
            let (names, test) = self.closure_parts(closure, params, test);
            if is_word(&names[0]) && !test.contains('\n') {
                lines.push(format!("{} = {}", names[0], param));
                lines.push(format!("next unless {}", test));
            } else {
                lines.push(format!("next unless ->({}) {}.({})", names[0], braces("", &test), param));
            }
        }
        self.learn_range(p, told.0, told.1);
        let depth = self.scopes.len() - 1;
        let drops = std::mem::take(&mut self.scopes[depth].drops);
        let text = self.loop_text(label, &format!("{}.each do |{}|", atom(&s), param), b, &lines, &drops);
        self.scopes.pop();
        format!("{}{}", text, after)
    }

    fn iterable(&mut self, it: &Expr, t: &Ty, p: &Pat) -> String {
        let own = strip(t);
        let n = con_name(&own);
        let s = match t {
            Ty::Con(_, _) => self.val(it),
            Ty::RefMut(x) if self.cx.is_user(&n) && self.kind(x) == Kind::Value => self.val(it),
            Ty::RefMut(inner) if self.steps_in_place(inner) => self.val(it),
            _ => self.rv(it),
        };
        if let Ty::RefMut(_) = t {
            if n == "Iter" {
                return s;
            }
            return self.to_iter(&s, t);
        }
        if let (Ty::Ref(_), Some(Ty::Ref(x))) = (t, self.cx.item_of(t)) {
            if self.is_linked(&x) && ["Vec", "Array", "VecDeque"].contains(&n.as_str()) {
                return self.linked_items(s, Some(Ty::Ref(x)));
            }
            if self.is_placed(&x) && ["Vec", "Array", "VecDeque", "Option"].contains(&n.as_str()) {
                return format!("{}.iter_mut_ref", atom(&s));
            }
        }
        if self.cx.is_user(&n) || ["Option", "Rc", "Guard", "Receiver", "BinaryHeap"].contains(&n.as_str()) || self.needs_drop(t) {
            return self.to_iter(&s, t);
        }
        if self.leaving(t) == "into_iter" {
            return format!("{}.into_iter", atom(&s));
        }
        let pairs = match &p.kind {
            PatKind::Tuple(_) => true,
            _ => false,
        };
        if n == "HashMap" || n == "BTreeMap" {
            return if pairs { s } else { format!("{}.iter", atom(&s)) };
        }
        if n == "Iter" && s.ends_with(".iter") {
            if let ExprKind::Method(recv, name, _, _) = &it.kind {
                let from = con_name(&self.cx.full(&self.cx.res[&it.id].recv));
                let _ = recv;
                if name == "iter" && (["Vec", "Array", "VecDeque", "LinkedList", "HashSet"].contains(&from.as_str()) || (pairs && from == "HashMap")) {
                    return s[..s.len() - 5].to_string();
                }
            }
        }
        if is_range(&own) && payload(&own).first().is_some_and(|x| is_con(x, "char")) {
            // Ruby goes from one Symbol to the next as Rust does only among the ASCII ones.
            let ascii = |x: &Option<Box<Expr>>| matches!(x, Some(x) if matches!(&x.kind, ExprKind::Char(c) if c.is_ascii()));
            let mut inner = it;
            while let ExprKind::Block(b) = &inner.kind {
                match (&b.tail, b.stmts.is_empty()) {
                    (Some(x), true) => inner = x,
                    _ => break,
                }
            }
            if !matches!(&inner.kind, ExprKind::Range(a, b, _) if ascii(a) && ascii(b)) {
                return format!("{}.iter", atom(&s));
            }
        }
        if is_range(&own) && payload(&own).first().is_some_and(|x| is_nonzero(x)) {
            return format!("{}.iter{}", atom(&s), self.limit(&atom(&s), &own));
        }
        if n == "RangeFrom" {
            let limit = self.limit(&atom(&s), &own);
            if !limit.is_empty() {
                return format!("{}.iter{}", atom(&s), limit);
            }
        }
        s
    }

    // Operands of a condition wait before there is a branch whose end could drop them.
    fn raise_operands(&mut self) {
        let depth = self.scopes.len() - 1;
        let (operands, rest): (Vec<String>, Vec<String>) = std::mem::take(&mut self.scopes[depth].drops).into_iter().partition(|d| self.operands.contains(d));
        self.scopes[depth].drops = rest;
        self.scopes[depth - 1].drops.extend(operands);
    }

    fn if_expr(&mut self, e: &Expr, word: &str) -> String {
        if let ExprKind::If(c, then, els) = &e.kind {
            self.scopes.push(Scope::default());
            let outer = self.quiet;
            if has_let(c) {
                self.listen(e);
            }
            let mark = self.temps.len();
            let cond = self.cond(c);
            let known = self.mark();
            self.learn(c, e);
            let body = self.block_body(then);
            self.back_to(known);
            let known = self.mark();
            self.learn_not(c, e);
            // The pattern's variables belong to the branch, but what it looked at does not. Since 2024
            // that goes before an `else`.
            let depth = self.scopes.len() - 1;
            self.raise_operands();
            let rescoped = self.cx.edition(e.id) >= 2024;
            let mut before = Vec::new();
            if rescoped {
                before = self.drop_temps(mark);
            } else {
                let mut mine = Vec::new();
                for d in std::mem::take(&mut self.scopes[depth].drops) {
                    if self.temps.contains(&d) { self.scopes[depth - 1].drops.push(d) } else { mine.push(d) }
                }
                self.scopes[depth].drops = mine;
            }
            let body = self.close_scope(body, false);
            self.quiet = outer;
            let mut out = format!("{} {}\n{}", word, cond, indent(&body));
            if els.is_none() && !before.is_empty() {
                out.push_str(&format!("\nelse\n{}", indent(&or_nil(before.join("\n")))));
            }
            if let Some(b) = els {
                if !before.is_empty() {
                    let other = self.body_of(b);
                    out.push_str(&format!("\nelse\n{}\n{}", indent(&before.join("\n")), indent(&or_nil(other))));
                } else if let ExprKind::If(_, _, _) = &b.kind {
                    out.push_str(&format!("\n{}", self.if_expr(b, "elsif")));
                } else {
                    let other = self.body_of(b);
                    out.push_str(&format!("\nelse\n{}", indent(&or_nil(other))));
                }
            }
            self.back_to(known);
            return out;
        }
        String::new()
    }

    // `match r { Some(_) => .., other => *other = None }`: with `r` a `&mut` to something Ruby cannot
    // change in place, `other` is the cell while the patterns look at what is in it.
    fn binds_cell(&self, p: &Pat) -> bool {
        match (&p.kind, self.cx.full(&self.cx.types[p.id])) {
            (PatKind::Bind(_, _, RefKind::Move | RefKind::Mut, _), Ty::RefMut(t)) => self.kind(&t) == Kind::Value,
            _ => false,
        }
    }

    // What to look at, and the cell it is in.
    fn subject_cell(&mut self, e: &Expr) -> (String, String) {
        let cell = match &e.kind {
            ExprKind::Ref(true, inner) => self.mutref(inner),
            _ if self.is_place(e) && !matches!(self.own_ty(e), Ty::RefMut(_)) => self.mutref(e), // `ref mut x`
            _ => self.expr(e),
        };
        self.keep_whole = true;
        if is_word(&cell) {
            return (format!("{}.v", cell), cell);
        }
        let tmp = self.temp();
        (format!("({} = {}).v", tmp, cell), tmp)
    }

    fn peel_cell(&mut self, p: &Pat, cell: &str) -> Pat {
        match &p.kind {
            PatKind::Bind(name, _, _, sub) if !cell.is_empty() && self.binds_cell(p) => {
                let ruby = self.declare(name, false, p.id);
                self.prologue.push(format!("{} = {}", ruby, cell));
                sub.as_ref().map(|s| (**s).clone()).unwrap_or(Pat { id: 0, line: p.line, kind: PatKind::Wild })
            }
            _ => p.clone(),
        }
    }

    // What a match or `if let` looks at. `&mut place` needs no cell just to be taken apart.
    fn subject(&mut self, e: &Expr, pat: &Pat) -> String {
        let (s, keep) = self.looked_at(e, pat);
        self.keep_whole = keep; // a closure in it may have had matches of its own
        s
    }

    fn looked_at(&mut self, e: &Expr, pat: &Pat) -> (String, bool) {
        if let ExprKind::Ref(is_mut, inner) = &e.kind {
            if *is_mut {
                self.mark_written(inner);
            }
            let part = matches!(&inner.kind, ExprKind::Index(_, i) if cuts(&self.ty(i)));
            let keep = self.keep_whole;
            return (if *is_mut && part { self.mutref(inner) } else { self.rv(inner) }, keep);
        }
        let t = self.own_ty(e);
        let keep = !self.needs_drop(&t);
        self.keep_whole = keep;
        if let (PatKind::Bind(_, _, RefKind::Move, None), true, false) = (&pat.kind, self.chained, keep) {
            // It only stays with the variable if all that follows holds as well.
            let s = if self.is_place(e) { self.move_out(e) } else { self.expr(e) };
            let tmp = self.temp();
            self.temps.push(tmp.clone());
            self.on_exit(&tmp, &t);
            self.takes.push(format!("{} = nil", tmp));
            return (format!("({} = {})", tmp, s), keep);
        }
        if !keep && !self.is_place(e) && !self.chained {
            // `while let Some(x) = stack.pop()`: the pattern takes everything there is to take.
            if let (PatKind::TupleStruct(segs, items), "Option") = (&pat.kind, con_name(&t).as_str()) {
                if let (Some(PatKind::Bind(_, _, RefKind::Move, None)), "Some") = (items.first().map(|i| i.kind.clone()), segs[segs.len() - 1].as_str()) {
                    return (self.expr(e), true);
                }
            }
            if let PatKind::Bind(_, _, RefKind::Move, None) = &pat.kind {
                return (self.expr(e), true);
            }
        }
        if let (PatKind::Bind(_, _, RefKind::Move, None), true, false) = (&pat.kind, self.is_place(e), keep) {
            return (self.move_out(e), keep);
        }
        (self.rv(e), keep)
    }

    // `match list.pop() { Some(x) => .., None => .. }`
    fn as_if_let(&mut self, e: &Expr, subject: &Expr, arms: &Vec<Arm>) -> Option<Expr> {
        if arms.len() != 2 || arms.iter().any(|a| a.guard.is_some()) || !self.may_be_nil(subject) || self.needs_drop(&self.own_ty(subject)) {
            return None;
        }
        let some = |p: &Pat| matches!(&p.kind, PatKind::TupleStruct(segs, items) if segs[segs.len() - 1] == "Some" && matches!(items.as_slice(), [Pat { kind: PatKind::Bind(_, _, RefKind::Move, None), .. }]));
        let none = |p: &Pat| matches!(&p.kind, PatKind::Wild) || matches!(&p.kind, PatKind::Path(p) if p.segs[p.segs.len() - 1] == "None");
        let (a, b) = if some(&arms[0].pat) && none(&arms[1].pat) { (&arms[0], &arms[1]) } else if none(&arms[0].pat) && !matches!(arms[0].pat.kind, PatKind::Wild) && some(&arms[1].pat) { (&arms[1], &arms[0]) } else { return None };
        let test = Expr { id: subject.id, line: subject.line, kind: ExprKind::Let(a.pat.clone(), Box::new(subject.clone())) };
        let then = Block { stmts: Vec::new(), tail: Some(Box::new(a.body.clone())) };
        Some(Expr { id: e.id, line: e.line, kind: ExprKind::If(Box::new(test), then, Some(Box::new(b.body.clone()))) })
    }

    fn match_expr(&mut self, subject: &Expr, arms: &Vec<Arm>) -> String {
        if arms.iter().any(|a| self.binds_mut(&a.pat)) {
            self.mark_written(subject);
        }
        let blank = Pat { id: 0, line: subject.line, kind: PatKind::Wild };
        let (first, cell) = if arms.iter().any(|a| spread(&a.pat).iter().any(|p| self.binds_cell(p))) {
            self.subject_cell(subject)
        } else {
            (self.subject(subject, &blank), String::new())
        };
        let keep = self.keep_whole;
        // `match (a, b)`: if no pattern keeps the tuple, it need not be one.
        let apart = matches!(&subject.kind, ExprKind::Tuple(_)) && first.starts_with("Tuple[") && !self.cx.low;
        let first = if apart && arms.iter().flat_map(|a| spread(&a.pat)).all(|p| matches!(p.kind, PatKind::Tuple(_) | PatKind::Wild)) {
            first["Tuple".len()..].to_string()
        } else {
            first
        };
        let mut out = format!("case {}", first);
        if arms.is_empty() {
            return "nil".to_string();
        }
        let dispatched = self.dispatched(arms);
        let outer = self.quiet;
        for a in arms {
            let alts = match &a.pat.kind {
                // Each alternative that fits asks the guard again.
                PatKind::Or(ps) if a.guard.as_ref().is_some_and(|g| !self.repeatable(g)) && may_overlap(ps) => ps.iter().flat_map(spread).collect(),
                _ => spread(&a.pat),
            };
            for p in &alts {
                self.scopes.push(Scope::default());
                let same = self.same_names;
                if alts.len() > 1 && self.any_drop {
                    // Whichever alternative it is, variables are dropped in the order the first one names them in.
                    walk_binds(&alts[0], &mut |b, name| { self.declare_pat(b, name, false); });
                    self.same_names = true;
                }
                self.keep_whole = keep;
                let p = self.peel_cell(p, &cell);
                let mut whole = &p;
                while let PatKind::Ref(inner) = &whole.kind {
                    whole = inner;
                }
                let mut head = match &whole.kind {
                    PatKind::Wild if a.guard.is_none() => "else".to_string(),
                    _ => {
                        let mut from = None;
                        if let (PatKind::Bind(_, _, RefKind::Move, _), false) = (&whole.kind, keep || !self.is_place(subject)) {
                            // Before the pattern brings in a variable of the same name.
                            from = Some(if let ExprKind::Path(_) = &subject.kind { format!("{} = nil", self.expr(subject)) } else { self.move_out(subject) });
                        }
                        // Nor does the temporary it was in still have it.
                        let tmp = first.strip_prefix('(').and_then(|f| f.split_once(" = ")).map(|f| f.0.to_string()).filter(|n| self.temps.contains(n));
                        if let (PatKind::Bind(_, _, RefKind::Move, _), false, Some(tmp)) = (&whole.kind, keep || self.is_place(subject), tmp) {
                            from = Some(format!("{} = nil", tmp));
                        }
                        let s = if dispatched { either(&p).iter().map(|x| self.pat(x)).collect::<Vec<_>>().join(", ") } else { self.pat(&p) };
                        self.takes.extend(from);
                        format!("{} {}", if dispatched { "when" } else { "in" }, if s.starts_with("[") && s.ends_with("]") && s != "[]" { s } else { strip_parens(&s) })
                    }
                };
                self.same_names = same;
                let mut takes = std::mem::take(&mut self.takes);
                if let Some(g) = &a.guard {
                    let mark = self.temps.len();
                    let mut lead = self.prologue.join("; ");
                    let depth = self.scopes.len() - 1;
                    let owned = self.scopes[depth].drops.len();
                    let mut cond = self.cond(g);
                    let own = self.scopes[depth].drops[owned..].to_vec();
                    if has_let(g) {
                        // What `if let` made stays for the arm, unless there is none.
                        let drops = self.drop_temps(mark);
                        if !drops.is_empty() {
                            cond = format!("({} || ({}; false))", atom(&cond), drops.join("; "));
                        }
                    } else if !own.is_empty() {
                        let drops = self.drop_names(&own.into_iter().rev().collect()).join("; ");
                        cond = format!("begin {} ensure {} end", cond, drops);
                    }
                    takes.append(&mut self.takes);
                    if !lead.is_empty() {
                        lead.push_str("; ");
                        head = format!("{} if ({}{})", head, lead, cond);
                    } else {
                        head = format!("{} if {}", head, cond);
                    }
                }
                self.takes = takes;
                let body = self.body_of(&a.body);
                let body = or_nil(self.close_scope(body, false));
                if body.contains("\n") || plain(&head).len() + plain(&body).len() > 100 {
                    out.push_str(&format!("\n{}\n{}", head, indent(&body)));
                } else if head == "else" {
                    out.push_str(&format!("\nelse {}", body));
                } else {
                    out.push_str(&format!("\n{} then {}", head, body));
                }
                if head == "else" {
                    self.quiet = outer;
                    if !dispatched && !out.contains("\nin ") {
                        // Ruby has no `case` without an `in`.
                        let subject = first;
                        return if is_word(&subject) { body } else { format!("begin\n{}\nend", indent(&format!("{}\n{}", subject, body))) };
                    }
                    out.push_str("\nend");
                    return out;
                }
            }
        }
        self.quiet = outer;
        out.push_str("\nend");
        out
    }

    // Is this a choice between plain values? Ruby finds the right `when "a", "b"` by a single look into a table,
    // but tries one `in "a" | "b"` after the other.
    fn dispatched(&self, arms: &Vec<Arm>) -> bool {
        let mut values = 0;
        for (i, a) in arms.iter().enumerate() {
            if a.guard.is_some() {
                return false;
            }
            if let PatKind::Wild = &a.pat.kind {
                return i == arms.len() - 1 && values > 2;
            }
            for p in either(&a.pat) {
                let PatKind::Lit(e) = &p.kind else { return false };
                let plain = match &e.kind {
                    ExprKind::Int(_, _) => is_int(&con_name(&self.ty(e))),
                    ExprKind::Str(_) => con_name(&self.ty(e)) == "str",
                    ExprKind::Char(_) => true,
                    _ => false,
                };
                if !plain {
                    return false;
                }
                values += 1;
            }
        }
        false
    }

    // ---- closures ----

    // A closure is not its function: it says where it is itself.
    fn closure_parts(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr) -> (Vec<String>, String) {
        let tracked = std::mem::replace(&mut self.tracked, false);
        let outside = std::mem::replace(&mut self.outside, self.scopes.len());
        let out = self.closure_text(e, params, body);
        self.outside = outside;
        self.tracked = tracked;
        out
    }

    fn closure_text(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr) -> (Vec<String>, String) {
        let ret = match strip(&self.own_ty(e)) {
            Ty::Fn(_, r) => *r,
            _ => unit(),
        };
        self.rets.push(ret);
        self.scopes.push(Scope::default());
        let loops = std::mem::take(&mut self.loops);
        let temps = std::mem::take(&mut self.temps);
        let mut lines = Vec::new();
        let mut names = Vec::new();
        for p in params {
            names.push(self.param(&p.pat, &mut lines));
        }
        lines.push(self.body_of(body));
        if self.leaves_owned(body) {
            lines.push("nil".to_string());
        }
        self.temps = temps;
        self.loops = loops;
        self.rets.pop();
        lines.retain(|l| !l.is_empty());
        let text = self.close_scope(lines.join("\n"), false);
        (names, text)
    }

    // `|| { let guard = f(); }` returns (), but Ruby would hand out the guard, to be dropped once more.
    fn leaves_owned(&mut self, body: &Expr) -> bool {
        let last = match &body.kind {
            ExprKind::Block(b) if b.tail.is_none() => b.stmts.last(),
            _ => None,
        };
        match last {
            Some(Stmt::Let(_, _, Some(x), _)) => {
                let t = self.own_ty(x);
                self.any_drop && self.needs_drop(&t)
            }
            _ => false,
        }
    }

    fn lambda(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr, is_move: bool) -> String {
        let mark = self.used.len();
        let depth = self.scopes.len();
        let saved = self.saw_return;
        let (ps, text) = self.closure_parts(e, params, body);
        self.saw_return = saved;
        let list = if ps.is_empty() { "->".to_string() } else { format!("->({})", ps.join(", ")) };
        let code = format!("{} {}", list, braces("", &text));
        self.note_captures(e, body);
        self.own_captures(code, mark, depth, is_move)
    }

    fn note_captures(&mut self, e: &Expr, body: &Expr) {
        self.whole = self.taken_whole(body);
        self.captured = self.taken_parts(body);
        if self.cx.edition(e.id) < 2021 {
            self.whole = self.used.clone();
            self.captured.clear();
        }
        self.caught = self.captures(body);
        // What an async closure takes along goes on to its future, which outlives the call.
        let hands_on = matches!(&body.kind, ExprKind::Async(_, Takes::Params));
        self.lends = hands_on;
        self.moved = if hands_on { Vec::new() } else { self.moved_in(body) };
    }

    // The outer variables that are gone, or a part of them is, once this has run. A closure takes those
    // along even without `move`.
    fn moved_in(&self, body: &Expr) -> Vec<String> {
        let mut looked_at: HashSet<usize> = HashSet::new();
        looked_at.extend(crate::ast::patterns_of(body).iter().filter(|(_, pats)| !pats.iter().any(|p| self.takes_some(p))).map(|(id, _)| *id));
        let mut out = Vec::new();
        walk(body, &mut |e| {
            match &e.kind {
                ExprKind::Ref(_, x) | ExprKind::Unary(_, x) | ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Assign(_, x, _) => {
                    looked_at.insert(x.id);
                }
                ExprKind::Method(x, _, _, _) if self.cx.res.get(&e.id).is_none_or(|r| r.chain.len() > 1 || self.cx.sigs[r.callee.sig].self_kind != SelfKind::Value) => {
                    looked_at.insert(x.id);
                }
                // These only look, though nobody wrote a `&`.
                ExprKind::Binary(_, x, y) if is_comparison(e) => looked_at.extend([x.id, y.id]),
                ExprKind::Format(pieces) => looked_at.extend(pieces.iter().flat_map(|p| p.arg.iter().chain(&p.spec_args)).map(|x| x.id)),
                ExprKind::Macro(name, args) if name != "vec" && name != "dbg" => looked_at.extend(args.iter().map(|x| x.id)),
                ExprKind::Path(_) | ExprKind::Field(_, _) => {}
                _ => return,
            }
            let mut x = e;
            while let ExprKind::Field(inner, _) = &x.kind {
                x = inner;
            }
            if let ExprKind::Path(p) = &x.kind {
                let t = self.own_ty(e);
                if !looked_at.contains(&e.id) && matches!(t, Ty::Con(_, _)) && !self.cx.is_copy(&t) {
                    // `let item = made(&item);` in there is about another variable.
                    let outer = p.segs[0] == "self" || self.cx.meant.get(&x.id).is_none_or(|at| self.scopes.iter().any(|s| s.names.iter().any(|n| n.at == *at)));
                    if outer {
                        out.extend(if p.segs[0] == "self" { Some(self.self_name.clone()) } else { self.name_of(&p.segs[0]) });
                    }
                }
            }
        });
        out
    }

    // Does this pattern take anything out of what it looks at?
    fn takes_some(&self, p: &Pat) -> bool {
        match &p.kind {
            PatKind::Bind(_, _, by, sub) => {
                let t = self.cx.full(&self.cx.types[p.id]);
                *by == RefKind::Move && !self.cx.ref_binds.contains_key(&p.id) && matches!(t, Ty::Con(_, _)) && !self.cx.is_copy(&t) || sub.as_ref().is_some_and(|s| self.takes_some(s))
            }
            PatKind::Tuple(items) | PatKind::Slice(items) | PatKind::TupleStruct(_, items) | PatKind::Or(items) => items.iter().any(|i| self.takes_some(i)),
            PatKind::Struct(_, fields) => fields.iter().any(|f| self.takes_some(&f.pat)),
            _ => false,
        }
    }

    // What a pattern has a closure take of a place of type `t`: the paths, and if a copy will do. `_` takes
    // nothing. What needs to know the variant of an enum takes all of it, unless there is only one.
    fn pattern_parts(&self, p: &Pat, t: &Ty, path: &Vec<String>, out: &mut Vec<(Vec<String>, bool)>) {
        let first = out.len();
        let all = (path.clone(), self.cx.is_copy(t));
        let Ty::Con(name, args) = t else {
            if !matches!(p.kind, PatKind::Wild) {
                out.push(all);
            }
            return;
        };
        let fields = |ids: &[String]| -> Option<(Vec<String>, Vec<Ty>)> {
            let (generics, fields) = match (self.cx.structs.get(name), self.cx.enums.get(name)) {
                (Some(s), _) if !s.is_union => (&s.generics, &s.fields),
                (_, Some(e)) if e.variants.len() == 1 && !e.open && ids.len() > 1 => (&e.generics, &e.variants[0].fields),
                _ => return None,
            };
            Some((fields.iter().map(|f| f.name.clone()).collect(), self.cx.fields_of(generics, args, fields)))
        };
        let into = |field: &str| {
            let field = field.trim_start_matches('_');
            let mut path = path.clone();
            path.push(if is_digits(field) { field.to_string() } else { format!(":{}", ident(field)) });
            path
        };
        let in_order = |items: &Vec<Pat>, types: &Vec<Ty>, out: &mut Vec<(Vec<String>, bool)>| {
            let rest = items.iter().position(|i| matches!(i.kind, PatKind::Rest)).unwrap_or(items.len());
            for (i, item) in items.iter().enumerate().filter(|(i, _)| *i != rest) {
                let at = if i < rest { i } else { types.len() - (items.len() - i) };
                self.pattern_parts(item, &types[at], &into(&at.to_string()), out);
            }
        };
        match &p.kind {
            PatKind::Wild | PatKind::Rest => return,
            PatKind::Or(items) => items.iter().for_each(|i| self.pattern_parts(i, t, path, out)),
            PatKind::Tuple(items) if name == "tuple" => in_order(items, args, out),
            PatKind::TupleStruct(ids, items) => match fields(ids) {
                Some((_, types)) => in_order(items, &types, out),
                None => out.push(all.clone()),
            },
            PatKind::Struct(ids, items) => match fields(ids) {
                Some((names, types)) => {
                    for item in items {
                        match names.iter().position(|n| n.trim_start_matches('_') == item.name.trim_start_matches('_')) {
                            Some(at) => self.pattern_parts(&item.pat, &types[at], &into(&item.name), out),
                            None => out.push(all.clone()),
                        }
                    }
                }
                None => out.push(all.clone()),
            },
            _ => out.push(all.clone()),
        }
        if self.cx.has_impl(t, "Drop") && out[first..].iter().any(|(_, copy)| !copy) {
            out.truncate(first);
            out.push(all);
        }
    }

    // The same for `x` in `match x { .. }`, if that is a variable or a field of one.
    fn parts_matched(&self, x: &Expr, pats: &Vec<Pat>) -> Vec<(Vec<String>, bool)> {
        let t = self.cx.exact(&self.cx.types[x.id]);
        let mut out = Vec::new();
        pats.iter().for_each(|p| self.pattern_parts(p, &t, &Vec::new(), &mut out));
        out
    }

    // Is this a struct or a tuple itself, and not an Rc, a Box or a reference to one? What leads through one of
    // those takes that along, not what is behind it.
    fn has_fields(&self, e: &Expr) -> bool {
        matches!(&self.cx.own(&self.cx.types[e.id]), Ty::Con(n, _) if n == "tuple" || self.cx.structs.contains_key(n))
    }

    // The outer variables a closure uses as a whole, not just for a field it can copy out.
    fn taken_whole(&self, body: &Expr) -> Vec<String> {
        let mut parts: HashSet<usize> = HashSet::new();
        let mut out = Vec::new();
        let pats = crate::ast::patterns_of(body);
        walk(body, &mut |e| match &e.kind {
            ExprKind::Path(_) | ExprKind::Field(_, _) if pats.get(&e.id).is_some_and(|p| self.parts_matched(e, p).iter().all(|(path, copy)| *copy && !(path.is_empty() && matches!(e.kind, ExprKind::Path(_))))) => {
                let mut x = e;
                let mut open = true;
                while let ExprKind::Field(inner, _) = &x.kind {
                    open = open && self.has_fields(inner);
                    x = inner;
                }
                if open {
                    parts.insert(x.id);
                }
            }
            ExprKind::Field(_, _) if self.cx.is_copy(&self.own_ty(e)) => {
                let mut x = e;
                let mut open = true;
                while let ExprKind::Field(inner, _) = &x.kind {
                    open = open && self.has_fields(inner);
                    x = inner;
                }
                if open {
                    parts.insert(x.id);
                }
            }
            ExprKind::Path(p) if !parts.contains(&e.id) => out.extend(self.name_of(&p.segs[0])),
            _ => {}
        });
        out
    }

    // Since 2021 a closure captures `pair.0`, not all of pair, if that is all it mentions. (Not from
    // behind a Box, and not out of something with a Drop of its own.) The paths, as Ruby symbols.
    fn taken_parts(&self, body: &Expr) -> HashMap<String, String> {
        let named = |n: &String| if n == "self" { Some(self.self_name.clone()) } else { self.name_of(n) };
        let mut inside: HashSet<usize> = HashSet::new();
        let mut out: HashMap<String, Vec<(String, bool)>> = HashMap::new();
        let mut whole: HashSet<String> = HashSet::new();
        let pats = crate::ast::patterns_of(body);
        walk(body, &mut |e| match &e.kind {
            ExprKind::Path(p) if !inside.contains(&e.id) && pats.contains_key(&e.id) => {
                if let Some(n) = named(&p.segs[0]) {
                    let parts = self.parts_matched(e, &pats[&e.id]);
                    if parts.iter().any(|(path, _)| path.is_empty()) {
                        whole.insert(n);
                    } else {
                        let to = out.entry(n).or_insert_with(Vec::new);
                        to.extend(parts.into_iter().map(|(path, copy)| (path_text(path), copy)));
                    }
                }
            }
            ExprKind::Field(_, _) if !inside.contains(&e.id) => {
                let mut copy = self.cx.is_copy(&self.own_ty(e));
                let mut cut = false;
                let mut path = Vec::new();
                let mut x = e;
                while let ExprKind::Field(inner, name) = &x.kind {
                    let t = self.cx.own(&self.cx.types[inner.id]);
                    let shut = !self.has_fields(inner) || self.cx.has_impl(&t, "Drop") && !copy;
                    if shut {
                        path.clear();
                        copy = matches!(t, Ty::Ref(_)) || self.cx.is_copy(&t);
                        cut = true;
                    } else {
                        path.push(if name.starts_with(|c: char| c.is_ascii_digit()) || is_digits(name.trim_start_matches('_')) { name.trim_start_matches('_').to_string() } else { format!(":{}", ident(name)) });
                    }
                    inside.insert(inner.id);
                    x = inner;
                }
                if let ExprKind::Path(p) = &x.kind {
                    if let Some(n) = named(&p.segs[0]) {
                        path.reverse();
                        if path.is_empty() {
                            whole.insert(n);
                        } else {
                            let parts = pats.get(&e.id).filter(|_| !cut).map(|p| self.parts_matched(e, p)).unwrap_or(vec![(Vec::new(), copy)]);
                            let to = out.entry(n).or_insert_with(Vec::new);
                            to.extend(parts.into_iter().map(|(more, copy)| (path_text([path.clone(), more].concat()), copy)));
                        }
                    }
                }
            }
            ExprKind::Path(p) if !inside.contains(&e.id) => whole.extend(named(&p.segs[0])),
            _ => {}
        });
        let mut texts = HashMap::new();
        for (n, paths) in out.iter().filter(|(n, _)| !whole.contains(*n)) {
            let mut moved: Vec<String> = Vec::new();
            let mut copied: Vec<String> = Vec::new();
            for (p, copy) in paths {
                if paths.iter().any(|(q, _)| p.starts_with(&format!("[{}, ", q.trim_start_matches('[').trim_end_matches(']')))) {
                    continue; // all of what it is in goes along anyway
                }
                let list = if *copy { &mut copied } else { &mut moved };
                if !list.contains(p) {
                    list.push(p.clone());
                }
            }
            if !copied.is_empty() {
                moved.push(format!("copy: [{}]", copied.join(", ")));
            }
            texts.insert(n.clone(), moved.join(", "));
        }
        texts
    }

    // Is there a closure or an iterator inside, which may have some state of its own?
    fn holds_code(&mut self, t: &Ty) -> bool {
        let key = show(t);
        if let Some(known) = self.code_memo.get(&key) {
            return *known;
        }
        let answer = self.code_in(t, &mut Vec::new());
        self.code_memo.insert(key, answer);
        answer
    }

    fn code_in(&self, t: &Ty, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::Fn(_, _) => true,
            Ty::Con(n, _) if n == "Iter" || n == "closure" => true,
            Ty::Con(n, _) if self.cx.is_user(n) => {
                let key = show(t);
                if seen.contains(&key) {
                    return false;
                }
                seen.push(key);
                self.cx.field_types(t).iter().any(|f| self.code_in(f, seen))
            }
            Ty::Con(_, args) => args.iter().any(|a| self.code_in(a, seen)),
            _ => false,
        }
    }

    // How to clone each variable a closure captures, for when it is cloned itself.
    fn captures(&mut self, body: &Expr) -> HashMap<String, String> {
        let mut found: Vec<(String, Ty)> = Vec::new();
        walk(body, &mut |e| {
            if let ExprKind::Path(p) = &e.kind {
                if let Some(n) = self.name_of(&p.segs[0]) {
                    found.push((n, self.own_ty(e)));
                }
            }
        });
        self.caught_types = found.iter().cloned().collect();
        let mut out = HashMap::new();
        for (n, t) in found {
            let plain = matches!(t, Ty::Ref(_)) || is_int(&con_name(&t)) || is_float(&con_name(&t));
            out.insert(n.clone(), if plain { n } else { format!("{}.deep_dup", n) });
        }
        out
    }

    // A `move` closure gets its own copy of what it uses; a Ruby closure would share the
    // variable. What it owns is dropped along with it.
    fn own_captures(&mut self, code: String, mark: usize, depth: usize, is_move: bool) -> String {
        self.own_captures_from(code, mark, 0, depth, is_move)
    }

    // The same, but variables of the first `from` scopes stay where they are.
    fn own_captures_from(&mut self, code: String, mark: usize, from: usize, depth: usize, is_move: bool) -> String {
        // Without `move`, it still takes what it uses up.
        let moved = std::mem::take(&mut self.moved);
        let used_up = |n: &String| moved.contains(n) || code.contains(&format!(".moved({}, {} = nil)", n, n)) || code.contains(&format!(".handed({}) {{ {} = nil }}", n, n));
        if !is_move && !self.used[mark..].iter().any(|n| used_up(n)) {
            return code;
        }
        let shared = self.loops.iter().any(|l| l.shares);
        let mut names: Vec<String> = Vec::new();
        let mut args: Vec<String> = Vec::new();
        let mut owned: Vec<String> = Vec::new();
        for n in self.used[mark..].to_vec() {
            let live = self.scopes.iter().take(depth).skip(from).any(|s| s.names.iter().any(|x| x.ruby == n));
            let drops = (self.whole.contains(&n) || n == "this") && self.scopes.iter().take(depth).skip(from).any(|s| s.drops.contains(&n));
            let is_mut = self.scopes.iter().take(depth).skip(from).any(|s| s.names.iter().any(|x| x.ruby == n && x.is_mut));
            // Dropped out here, while the closure lives on with the copy it took of some number in there.
            let is_mut = is_mut || self.scopes.iter().take(depth).any(|s| s.drops.contains(&n));
            let changes = shared || is_mut;
            if names.contains(&n) || !(live && (changes || drops) || drops && n == "this") || !is_move && !((drops || changes) && used_up(&n)) {
                continue;
            }
            self.stateful = self.stateful || changes || drops;
            args.push(match self.captured.get(&n) {
                Some(fields) if drops => format!("{}.part({})", n, fields),
                _ if drops => format!("Rust.moved({}, {} = nil)", n, n),
                Some(fields) if is_mut && self.caught_types.get(&n).map(|t| matches!(t, Ty::Con(_, _))).unwrap_or(false) => format!("{}.part({})", n, fields),
                _ => match self.caught_types.get(&n) {
                    // From here on the two change on their own.
                    Some(t) if is_mut && self.is_copy_object(t) => self.copied(&n, t),
                    _ => n.clone(),
                },
            });
            if drops {
                owned.push(n.clone());
                self.eats = self.eats || used_up(&n);
            }
            names.push(n);
        }
        if names.is_empty() {
            return code;
        }
        self.holds = true;
        let how = if self.lends { "lending" } else { "owning" };
        let body = if owned.is_empty() { code } else { format!("Rust.{}({}) {{ {} }}", how, code, self.drop_names(&owned).join("; ")) };
        if self.is_known("closures") {
            // Somebody clones closures. This one can say what a clone would start out with.
            let now: Vec<String> = names.iter().map(|n| self.caught.get(n).unwrap_or(n).clone()).collect();
            let all_copy = names.iter().all(|n| self.caught_types.get(n).map(|t| self.cx.is_copy(t)).unwrap_or(false) || self.captured.get(n).map(|f| f.is_empty() || f.starts_with("copy:")).unwrap_or(false));
            let maker = if all_copy { "copy_closure" } else { "closure" };
            return format!("Rust.{}({}) {{ |{}| [{}, -> {{ [{}] }}] }}", maker, args.join(", "), names.join(", "), body, now.join(", "));
        }
        format!("->({}) {}.({})", names.join(", "), braces("", &body), args.join(", "))
    }

    // A closure literal becomes a Ruby block, unless it returns early or owns what it captured:
    // then it has to stay a lambda.
    fn block_arg(&mut self, e: &Expr, hollow: bool) -> (bool, String) {
        let outlived = std::mem::replace(&mut self.outlived, false);
        if let ExprKind::Closure(params, body, is_move) = &e.kind {
            let saved = self.saw_return;
            self.saw_return = false;
            let mark = self.used.len();
            let depth = self.scopes.len();
            let (ps, mut text) = self.closure_parts(e, params, body);
            if hollow && text != "nil" && !text.ends_with("\nnil") {
                text.push_str("\nnil");
            }
            let returns = self.saw_return;
            self.saw_return = saved;
            let list = if ps.is_empty() { "->".to_string() } else { format!("->({})", ps.join(", ")) };
            let code = format!("{} {}", list, braces("", &text));
            self.note_captures(e, body);
            if !outlived {
                self.moved.clear();
            }
            let owned = self.own_captures(code.clone(), mark, depth, *is_move);
            if owned != code {
                return (true, format!("&({})", owned));
            }
            if returns {
                return (true, format!("&{}", code));
            }
            return (false, format!(" {}", braces(&ps.join(", "), &text)));
        }
        let f = self.val(e);
        (true, if hollow { format!("&Rust.hollow({})", f) } else { format!("&{}", atom(&f)) })
    }

    // ---- paths and calls ----

    // `u8::MAX`, `f64::EPSILON`, `f32::consts::PI`
    fn std_const(&mut self, e: &Expr, real: &str, written: &str, last: &str) -> Option<String> {
        if is_int(real) && ["MAX", "MIN", "BITS"].contains(&last) {
            return Some(int_const(real, last));
        }
        if written == "consts" && ["OS", "ARCH", "FAMILY"].contains(&last) {
            return Some(format!("Rust::{}", last));
        }
        if is_float(real) || written == "consts" {
            let single = real == "f32" || con_name(&self.ty(e)) == "f32";
            let whole = float_limit(single, last);
            if !whole.is_empty() {
                return Some(whole.to_string());
            }
            let s = float_const(single, last);
            if !s.is_empty() {
                return Some(if single { format!("{}.f32", atom(s)) } else { s.to_string() });
            }
        }
        match (real, last) {
            ("char", "UNICODE_VERSION") => Some("Tuple[18, 0, 0]".to_string()),
            ("char", "MAX_LEN_UTF8") => Some("4".to_string()),
            ("char", "MAX_LEN_UTF16") => Some("2".to_string()),
            ("char", "REPLACEMENT_CHARACTER") => Some(":\"\u{FFFD}\"".to_string()),
            ("char", "MIN") => Some(":\"\\0\"".to_string()),
            ("char", "MAX") => Some(":\"\\u{10FFFF}\"".to_string()),
            _ => None,
        }
    }

    fn path_const(&mut self, e: &Expr, p: &Path) -> String {
        let last = p.canon[p.canon.len() - 1].clone();
        if p.canon.len() < 2 {
            if self.cx.consts.contains_key(&last) {
                let s = self.const_ref(&last, None);
                return self.mentioned(e, p, s);
            }
            die(e.line, &format!("cannot find `{}`", last));
        }
        let written = p.canon[p.canon.len() - 2].clone();
        let owner = match &p.owner {
            Some(t) => self.cx.lower(t),
            None => self.cx.lower(&Ty::Con(written.clone(), p.owner_gens.clone())),
        };
        let real = con_name(&owner);
        // Not if a trait of the program's was asked, see `Cx::path`.
        if !self.cx.const_res.contains_key(&e.id) {
            if let Some(s) = self.std_const(e, &real, &written, &last) {
                return s;
            }
        }
        let at = match self.cx.const_res.get(&e.id) {
            Some((at, t)) => Some((at.clone(), self.cx.full_own(t))),
            None => self.cx.const_at(&owner, &last, None).map(|at| (at, self.cx.full_own(&owner))),
        };
        if let Some((at, t)) = at {
            let s = self.const_ref(&at.key.clone(), Some((at, t)));
            return self.mentioned(e, p, s);
        }
        if self.cx.consts.contains_key(&last) {
            let s = self.const_ref(&last, None);
            return self.mentioned(e, p, s);
        }
        die(e.line, &format!("cannot find `{}`", p.segs.join("::")))
    }

    fn mentioned(&self, e: &Expr, p: &Path, s: String) -> String {
        if self.is_new_each_time(p, e) { self.const_value(&s, &self.own_ty(e)) } else { s }
    }

    fn path(&mut self, e: &Expr, p: &Path) -> String {
        if let Some(x) = self.cx.spelled.get(&e.id).cloned() {
            return self.expr(&x);
        }
        let n = p.segs.len();
        if n > 1 && p.segs[n - 2] == "Box" && ["new", "pin", "from"].contains(&p.segs[n - 1].as_str()) {
            let copy = match self.own_ty(e) {
                Ty::Fn(ps, r) if ps.len() == 1 && p.segs[n - 1] == "from" => self.owned_list("x", &ps[0], &strip(&r)),
                _ => None,
            };
            return format!("->(x) {{ {} }}", copy.unwrap_or("x".to_string()));
        }
        if p.segs.len() == 1 {
            if p.segs[0] == "self" {
                let n = self.self_name.clone();
                self.used.push(n.clone());
                return n;
            }
            if let Some(n) = self.name_of(&p.segs[0]) {
                self.used.push(n.clone());
                return n;
            }
            if let Some(Ty::Con(n, _)) = self.cx.env.get(&p.canon[0]) {
                if n.starts_with('#') {
                    let v = n[1..].to_string();
                    return match self.cx.const_tys.get(&p.canon[0]).map(con_name).as_deref() {
                        Some("bool") => if v == "0" || v == "false" { "false" } else { "true" }.to_string(),
                        Some("char") => char_lit(char::from_u32(v.parse().unwrap()).unwrap()),
                        _ => v,
                    };
                }
            }
        }
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            let sig = self.cx.sigs[c.sig].clone();
            let tracked = self.is_tracked(c.sig);
            if sig.owner.is_empty() && sig.user && !tracked {
                return format!("method(:{})", self.name_ref(&c));
            }
            self.sites.here = self.mark_value(e, tracked);
            let extra = if sig.self_kind == SelfKind::Static { 0 } else { 1 };
            let names: Vec<String> = (0..sig.params.len() + extra).map(|i| format!("a{}", i + 1)).collect();
            let ret = match self.own_ty(e) {
                Ty::Fn(_, r) => *r,
                _ => unit(),
            };
            let body = if extra == 1 {
                let mut args = names[1..].to_vec();
                let mut recv = names[0].clone();
                if sig.user && self.uses_me(&c) {
                    args.insert(0, recv.clone());
                    recv = format!("{}.v", recv);
                }
                let from = match self.own_ty(e) {
                    Ty::Fn(ps, _) if !ps.is_empty() => ps[0].clone(),
                    _ => unit(),
                };
                if !(sig.user && self.uses_me(&c)) && matches!(&from, Ty::Ref(x) if self.is_placed(x)) {
                    recv = format!("Rust.deref({})", recv); // a reference that knows its place
                }
                if sig.name == "into" && !sig.user {
                    // Nobody has a str or a slice by itself.
                    let from = if con_name(&from) == "str" || is_slice(&from) { ref_to(from) } else { from };
                    self.convert(&recv, &from, &ret, e.line)
                } else {
                    self.call_path(&c, &recv, &from, &args, &ret, e.line)
                }
            } else {
                let mut args = names.clone();
                if let (true, Ty::Fn(ps, _)) = (sig.name == "from" && !sig.user && names.len() == 1, self.own_ty(e)) {
                    args[0] = self.owned_list(&names[0], &ps[0], &ret).unwrap_or(args[0].clone());
                }
                self.static_call(&c, &args, &ret, e.line)
            };
            let body = self.sites.finish(body);
            return self.fn_item(&c, format!("->({}) {{ {} }}", names.join(", "), body));
        }
        if p.owner.is_none() {
            if let Some(c) = self.cx.value_ctor(&p.canon) {
                let t = match self.own_ty(e) {
                    Ty::Fn(_, r) => *r,
                    other => other,
                };
                if is_range(&t) {
                    return "(nil..)".to_string();
                }
                if is_con(&t, "PhantomData") {
                    return self.phantom(&t);
                }
                let name = self.ctor_name(&t, &c.variant, true);
                return match c.shape {
                    Shape::Tuple => {
                        let names: Vec<String> = (0..c.fields.len()).map(|i| format!("a{}", i + 1)).collect();
                        let ctor = Callee { sig: 0, args: Vec::new(), self_ty: t };
                        self.fn_item(&ctor, format!("->({}) {{ {}[{}] }}", names.join(", "), name, names.join(", ")))
                    }
                    _ => if c.variant.is_empty() { format!("{}[]", name) } else { name },
                };
            }
        }
        let name = self.path_const(e, p);
        // Every mention of a `const` is a new value, which shows if it can change in place.
        let fixed = self.is_static(p);
        let t = self.cx.full(&self.cx.types[e.id]);
        if !fixed && self.shifts(&t, &mut Vec::new()) { self.copied(&name, &t) } else { name }
    }

    // A function used as a value, where Ruby has none. It is the same one wherever it is mentioned, if
    // somebody could tell: a program that compares functions, or looks at their addresses.
    fn fn_item(&mut self, c: &Callee, code: String) -> String {
        self.fn_items = true;
        if !self.has_placed("functions") {
            return code;
        }
        let key = format!("{} {} {:?} {}", c.sig, show(&identity(&c.self_ty)), c.args.iter().map(|a| show(&identity(a))).collect::<Vec<_>>(), plain(&code));
        let n = self.same_fns.len();
        let n = *self.same_fns.entry(key).or_insert(n);
        format!("Rust.known_fn({}) {{ {} }}", n, code)
    }

    // Something looks at whether two values of this type are the same.
    fn compared(&mut self, t: &Ty) {
        let t = strip(t);
        let n = con_name(&t);
        if !is_int(&n) && !is_float(&n) && !["bool", "char", "str", "String"].contains(&n.as_str()) {
            self.compared_types.insert(show(&t), t);
        }
    }

    pub fn compares_fns(&mut self) -> bool {
        self.fn_items && std::mem::take(&mut self.compared_types).values().any(|t| self.compares_oddly(t, &mut Vec::new(), &|_, n| n == "fn"))
    }

    // A template that makes one of std's own types needs its class to be there.
    fn note_types(&mut self, t: &Ty) {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => self.note_types(x),
            Ty::Con(n, args) => {
                for a in args {
                    self.note_types(a);
                }
                if is_lib(n) && self.cx.is_user(n) {
                    self.class_ref(t);
                }
            }
            _ => {}
        }
    }

    // Every argument is evaluated once, and in order. Where the template does not see to that, those
    // it matters for go into variables first: what to write before the call, and the texts to use in it.
    fn settled(&mut self, sig: &Sig, recv: &str, args: &Vec<String>) -> Option<(String, String, Vec<String>)> {
        let how = match self.templates.get(&sig.rb) {
            Some(how) => *how,
            None => {
                let how = template_order(sig);
                self.templates.insert(sig.rb.clone(), how);
                how
            }
        };
        if how == Order::Plain {
            return None;
        }
        let mut texts = vec![recv.to_string()];
        texts.extend(args.iter().cloned());
        let used = |i: usize| sig.rb.contains(&format!("${}", i)) || sig.rb.contains(&format!("%{}", i));
        let loose: Vec<usize> = (0..texts.len()).filter(|i| !self.is_inert(&texts[*i]) || how == Order::Inside && *i > 0 && used(*i) && !is_digits(&texts[*i]) && !texts[*i].starts_with("tmp_")).collect();
        if loose.is_empty() || how == Order::Swapped && loose.len() == 1 {
            return None;
        }
        let mut before = String::new();
        for i in loose {
            if !used(i) {
                before.push_str(&format!("{}; ", texts[i]));
                texts[i] = "nil".to_string();
                continue;
            }
            let tmp = self.temp();
            before.push_str(&format!("{} = {}; ", tmp, texts[i]));
            texts[i] = tmp;
        }
        let recv = texts.remove(0);
        Some((before, recv, texts))
    }

    // Can this be written twice, or not at all? A variable, a field, a literal.
    fn is_inert(&self, s: &str) -> bool {
        if self.is_steady(s) {
            return true;
        }
        if s.contains(['\u{1}', '(', '{', '=', '#', '!', '\n', '\\']) {
            return false;
        }
        let quoted = s.starts_with('"') && s.ends_with('"') && !s[1..s.len() - 1].contains('"');
        quoted || s.split('.').skip(1).all(|part| {
            let name = part.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
            name == "v" || is_digits(name) || self.cx.structs.values().any(|d| d.fields.iter().any(|f| ident(&f.name) == name))
        })
    }

    // Can this text stand in two places, and mean the same?
    fn is_steady(&self, text: &str) -> bool {
        let text = plain(text);
        is_word(text.trim_start_matches('@')) || is_digits(&text) || self.steady.contains(&text)
    }

    fn fill(&mut self, sig: &Sig, recv: &str, callee: &Callee, args: &Vec<String>, ret: &Ty) -> String {
        if sig.rb.starts_with("Rust.ffi(\"pthread_") {
            self.wants_low = true; // a lock is where it is
        }
        if let Some(why) = sig.rb.strip_prefix('?') {
            die(self.line, &format!("cannot call `{}`: {} is not supported", sig.name, why));
        }
        if sig.rb == "$0.merge!($1.to_a.to_h)" && recv.contains(".tidy") {
            // One pair at a time: what a list has twice is dropped once.
            let mut sig = sig.clone();
            sig.rb = "$0.merge!($1)".to_string();
            return self.fill(&sig, recv, callee, args, ret);
        }
        if let Some((before, recv, args)) = self.settled(sig, recv, args) {
            return first_then(&before, self.fill(sig, &recv, callee, &args, ret));
        }
        // What a copy of `&T`, or of something with one inside, must leave alone.
        let made = ret.clone();
        if sig.rb.contains(".deep_dup") {
            let whole = if made == unit() { strip(&self.cx.full(&callee.self_ty)) } else { made.clone() };
            if let Some(parts) = self.cx.dup_parts(&whole) {
                let mut sig = sig.clone();
                for k in ["$0", "$1"] {
                    let new = if parts == "false" { k.to_string() } else { format!("Rust.dup_parts({}, {})", k, parts) };
                    sig.rb = sig.rb.replace(&format!("{}.deep_dup", k), &new);
                }
                return self.fill(&sig, recv, callee, args, ret);
            }
        }
        if (sig.rb.starts_with("Rust::Iter.repeat") || sig.rb.starts_with("Rust.times") && con_name(&made) == "Vec") && sig.name != "repeat_with" {
            let how = self.dup_block(&payload(&made)[0]);
            if !how.is_empty() {
                let mut sig = sig.clone();
                sig.name = "repeat_with".to_string();
                return format!("{}{}", self.fill(&sig, recv, callee, args, ret), how);
            }
        }
        if let (true, Some(from)) = (sig.owner == "Cow" && sig.name == "from", callee.args.last()) {
            let from = self.cx.full(from);
            return match con_name(&from).as_str() {
                "Cow" => args[0].clone(),
                _ => format!("Rust::Cow::{}[{}]", if show(&from).starts_with('&') { "Borrowed" } else { "Owned" }, args[0]),
            };
        }
        if sig.owner == "Cell" && sig.name == "get" && self.cx.dup_parts(&made).is_some() {
            return self.dup_with(&format!("{}.v", atom(recv)), &made, "deep_dup");
        }
        if sig.rb.starts_with('=') {
            let op = sig.rb[1..].to_string();
            if op == "!" {
                return self.negated(recv, &con_name(&callee.self_ty));
            }
            if op == "neg" {
                let n = con_name(&callee.self_ty);
                return if is_int(&n) { format!("(-{}).{}", atom(recv), self.fitted(&n)) } else { format!("(-{})", atom(recv)) };
            }
            if op.ends_with('=') {
                let place = format!("{}.v", atom(recv));
                if !self.is_steady(recv) {
                    let v = self.arith(&op[..op.len() - 1], "cur", &args[0], &strip(&callee.self_ty));
                    return format!("{}.update {{ |cur| {} }}", atom(recv), v);
                }
                return format!("{} = {}", place, self.arith(&op[..op.len() - 1], &place, &args[0], &strip(&callee.self_ty)));
            }
            return format!("({})", self.arith(&op, recv, &args[0], &strip(&callee.self_ty)));
        }
        let picks = sig.owner == "Any" || sig.owner == "cmp" || sig.name == "select_unpredictable";
        if let ("max" | "min" | "clamp" | "max_by" | "min_by" | "max_by_key" | "min_by_key" | "select_unpredictable", true) = (sig.name.as_str(), picks) {
            // The type may have its own idea of this.
            let (t, x, rest) = if sig.owner == "Any" { (callee.self_ty.clone(), recv, &args[..]) } else { (callee.args[0].clone(), args[0].as_str(), &args[1..]) };
            if self.own_max.contains(&con_name(&t)) && matches!(t, Ty::Con(_, _)) {
                if let Some(c) = self.cx.callee(&t, &sig.name, &Vec::new()) {
                    return format!("{}.{}({})", atom(x), self.name_ref(&c), rest.join(", "));
                }
            }
            if self.needs_drop(&t) {
                // What was not picked is gone.
                self.tidies = true;
                let parts = self.drop_parts(&t).unwrap_or("true".to_string());
                if sig.name == "select_unpredictable" {
                    return format!("Rust.pick_guarded({}, {}, {}, {})", args[0], args[1], args[2], parts);
                }
                let keys = match callee.args.get(1) {
                    Some(k) if sig.name.ends_with("_by_key") && self.needs_drop(k) => format!(", {}", self.drop_parts(k).unwrap_or("true".to_string())),
                    _ => String::new(),
                };
                return if sig.name == "clamp" {
                    format!("Rust.clamp_tidily({}, {}, {})", x, rest.join(", "), parts)
                } else if sig.name.contains("_by") {
                    format!("Rust.pick_by(:{}, {}, {}, {}{})", sig.name, args[0], args[1], parts, keys)
                } else {
                    format!("Rust.pick({}, {}, {}) {{ |a, b| Rust.{}(a, b) }}", x, rest[0], parts, sig.name)
                };
            }
            if sig.name == "clamp" && self.has_order(&t) {
                return format!("Rust.clamp({}, {})", x, rest.join(", "));
            }
        }
        if sig.name == "clone_from" && !sig.user {
            let t = strip(&callee.self_ty);
            let found = if self.own_clone_from.contains(&con_name(&t)) { self.cx.callee(&t, "clone_from", &Vec::new()) } else { None };
            if let Some(c) = found {
                return if self.uses_me(&c) { format!("{}.v.{}({}, {})", atom(recv), self.name_ref(&c), recv, args[0]) } else { format!("{}.{}({})", atom(recv), self.name_ref(&c), args[0]) };
            }
            if self.compares_oddly(&t, &mut Vec::new(), &|g, n| g.own_clone_from.contains(n)) {
                let deque = if ["VecDeque", "HashMap", "HashSet"].contains(&con_name(&t).as_str()) { ", true" } else { "" };
                return if self.kind(&t) == Kind::InPlace { format!("Rust.refresh({}, {}{})", recv, args[0], deque) } else { format!("{}.v = Rust.refresh({}.v, {})", atom(recv), atom(recv), args[0]) };
            }
            if self.needs_drop(&t) {
                return format!("Rust.{}({}, {}.deep_dup)", if self.kind(&t) == Kind::InPlace { "overwrite" } else { "reset" }, recv, atom(&args[0]));
            }
            if self.kind(&t) == Kind::InPlace {
                return format!("{}.replace({}.deep_dup)", atom(recv), atom(&args[0]));
            }
        }
        let recv_ty = &con_name(&callee.self_ty);
        if sig.owner == "str" && ["from_utf8", "from_utf8_unchecked"].contains(&sig.name.as_str()) && !sig.user && self.is_known("str") {
            return sig.rb.replace("from_utf8($1)", &format!("text_in({})", strip_parens(&args[0])));
        }
        if (sig.owner == "str" && sig.name == "as_bytes" || sig.owner == "String" && sig.name == "from_utf8_lossy") && !sig.user && self.is_known("str") {
            return if sig.name == "as_bytes" { format!("Rust.bytes_of({})", strip_parens(recv)) } else { format!("Rust.lossy_in({})", strip_parens(&args[0])) };
        }
        if self.cx.low && !sig.user && ["as_ptr", "as_ptr_range", "substr_range", "subslice_range", "element_offset"].contains(&sig.name.as_str()) {
            if sig.owner == "str" {
                self.want("str".to_string());
            } else if sig.owner == "Vec" {
                self.want("[]".to_string());
            }
        }
        self.note_types(ret);
        // f32 borrows f64's methods and rounds the answer.
        let single = sig.owner == "Float" && recv_ty == "f32";
        let bits = sig.owner == "Any" && is_int(recv_ty) && is_signed(recv_ty) && ["fmt_LowerHex", "fmt_UpperHex", "fmt_Binary", "fmt_Octal"].contains(&sig.name.as_str());
        let recv = if bits { radix_view(recv, recv_ty, "x") } else if single { format!("{}.to_f", atom(recv)) } else { recv.to_string() };
        let args: Vec<String> = args.iter().map(|a| if single { format!("{}.to_f", atom(a)) } else { a.clone() }).collect();
        let mut out = String::new();
        let site = if sig.user { String::new() } else { self.sites.plant() };
        let t: Vec<char> = if args.len() == 1 { with_literal(sig, &args[0]) } else { sig.rb.clone() }.chars().collect();
        let mut i = 0;
        while i < t.len() {
            let c = t[i];
            let next = if i + 1 < t.len() { t[i + 1] } else { ' ' };
            if (c == '$' || c == '%') && next.is_ascii_digit() {
                let k = next.to_digit(10).unwrap() as usize;
                if k > args.len() {
                    die(self.line, &format!("`{}` is missing an argument", sig.name));
                }
                if k == 0 {
                    // A template that is nothing but the receiver passes it through untouched.
                    out.push_str(&if t.len() == 2 { recv.clone() } else { atom(&recv) });
                } else if c == '%' || (i == 0 && t.len() > 2) || !stands_alone(&t, i) {
                    out.push_str(&atom(&args[k - 1]));
                } else {
                    out.push_str(&args[k - 1]);
                }
                i += 2;
            } else if c == '$' && next == 'S' {
                out.push_str(recv_ty);
                i += 2;
            } else if c == '$' && next == 'D' {
                // `&Styles` may have a default that is not that of Styles.
                let t = if matches!(ret, Ty::Ref(x) if self.cx.is_user(&con_name(x))) { ret.clone() } else { strip(ret) };
                out.push_str(&self.default_of(&t));
                i += 2;
            } else if c == '$' && next == 'M' {
                // `_ref` when the caller needs a cell for what comes back.
                if self.wants_cell(ret) {
                    out.push_str("_ref");
                }
                i += 2;
            } else if c == '$' && next == 'H' {
                let (builder, cap) = (args[args.len() - 1].clone(), if args.len() > 1 { Some(args[0].clone()) } else { None });
                let plain = if con_name(ret) == "HashMap" { "{}" } else { "Set[]" };
                let plain = match &cap {
                    Some(n) if self.asks_capacity || !self.modest => format!("Rust.with_capacity({}, {}, {})", plain, n, self.item_size(&sig.owner, ret)),
                    _ => plain.to_string(),
                };
                let idle = self.is_inert(&builder) || builder.contains("RandomState");
                let plain = if idle { plain } else { format!("({}; {})", builder, plain) };
                out.push_str(&self.table(ret, Some(builder), cap).unwrap_or(plain));
                i += 2;
            } else if c == '$' && next == 'B' {
                let own = self.filling.as_ref().unwrap().self_ty.clone();
                out.push_str(&self.item_size(&sig.owner, &own).to_string());
                i += 2;
            } else if c == '$' && next == 'E' {
                let item = payload(&self.filling.as_ref().unwrap().self_ty).first().cloned();
                if item.map(|t| self.kind(&t) != Kind::InPlace).unwrap_or(false) {
                    out.push_str("_ref");
                }
                i += 2;
            } else if c == '$' && next == 'N' {
                let c = self.filling.as_ref().unwrap();
                let at = self.cx.sigs[c.sig].generics.iter().position(|g| g == "N").unwrap();
                out.push_str(&con_name(&c.args[at])[1..]);
                i += 2;
            } else if c == '$' && next == 'G' {
                out.push_str(&self.cx.has_drop_glue(&callee.args[0], 0).to_string());
                i += 2;
            } else if c == '$' && next == 'V' {
                // From a pointer to a reference, which is a cell only if it has to be.
                out.push_str(if self.wants_cell(ret) { ".cell" } else if find_mut(ret).is_some() { ".live" } else { ".v" });
                i += 2;
            } else if c == '$' && next == 'L' {
                let own = callee.args.first().cloned().unwrap_or(unit());
                let t = match t[i + 2] {
                    'r' => self.cx.exact(&payload(ret)[0]),
                    'p' => payload(&payload(ret)[0])[0].clone(),
                    'B' => con1("Box", own),
                    'U' => con1("MaybeUninit", own),
                    'V' => slice_of(own),
                    k => callee.args.get(k.to_digit(10).unwrap() as usize).cloned().unwrap_or_else(|| die(self.line, &format!("the type `{}` works on is not known here", sig.name))),
                };
                out.push_str(&self.type_ref(&t));
                i += 3;
            } else if c == '$' && next == 'K' {
                out.push_str(match con_name(ret).as_str() {
                    "Option" => "Some",
                    "ControlFlow" => "Rust::ControlFlow::Continue",
                    _ => "Ok",
                });
                i += 2;
            } else if c == '$' && next == 'C' {
                // Capacity is only worth remembering in programs that ask about it.
                let body = split_capacity(&sig.rb).0;
                if self.asks_capacity || !self.modest {
                    let size = self.item_size(&sig.owner, ret);
                    out.push_str(&format!("Rust.with_capacity({}, {}, {})", body, args[0], size));
                } else {
                    out.push_str(&body);
                }
                i = t.len();
            } else if c == '$' && next == 'R' {
                out.push_str(&con_name(payload(ret).first().unwrap_or(ret)));
                i += 2;
            } else {
                if call_at(&t, i) || (c == 'r' && sig.rb[..].starts_with("raise(") && i == 0) {
                    out.push_str(&site);
                }
                out.push(c);
                i += 1;
            }
        }
        if self.unchecked && ["pow", "abs", "next_power_of_two", "next_multiple_of"].contains(&sig.name.as_str()) && out.ends_with(&format!(".{}", recv_ty)) {
            out = format!("{}.as_{}", out.trim_end_matches(&format!(".{}", recv_ty)), recv_ty);
        }
        if let Some(whole) = out.strip_suffix(&format!(".as_{}", recv_ty)).filter(|_| sig.rb.ends_with(".as_$S")) {
            out = cut_to(whole, &recv_ty);
        }
        if single && con_name(ret) == "f32" { format!("{}.f32", atom(&out)) } else { out }
    }

    // Is there a reference in here that has to be a cell?
    pub fn wants_cell(&self, t: &Ty) -> bool {
        match t {
            Ty::Ref(x) => self.is_placed(x),
            Ty::RefMut(x) => self.kind(x) != Kind::InPlace,
            Ty::Con(_, args) => args.iter().any(|a| self.wants_cell(a)),
            Ty::Fn(args, r) => args.iter().any(|a| self.wants_cell(a)) || self.wants_cell(r),
            _ => false,
        }
    }

    // `impl Sink for &mut S`, with a number or another `&mut` for S: what is in the cell of self is a cell too.
    fn nested_cells(&self, c: &Callee) -> bool {
        match self.cx.shallow(&c.self_ty) {
            Ty::RefMut(x) => self.kind(&self.cx.full(&x)) != Kind::InPlace,
            _ => false,
        }
    }

    // `fn then<P: Parser>(self, next: P)` with a body: no trait object has that, but what `fn f() -> impl Parser`
    // returns has. It is compiled for that type, and lives in the trait's module. So is `fn wrap(self) -> impl Step`,
    // which for each type would bring another, and `fn by_ref(&mut self) -> &mut Self where Self: Sized`.
    pub fn is_generic_default(&self, sig: usize) -> bool {
        let s = &self.cx.sigs[sig];
        let generic = s.generics.len() > s.n_impl;
        if !s.in_trait || !s.has_body || !s.user || !generic && s.self_kind != SelfKind::Value && !self.cx.defs[sig].needs_sized {
            return false;
        }
        let replaced = self.trait_sigs.get(&s.trait_name).is_some_and(|l| l.iter().any(|i| self.cx.sigs[*i].name == s.name));
        if replaced && generic {
            die(self.line, &format!("`{}` of an `impl {}` is not supported if some impl has its own", s.name, s.trait_name));
        }
        !replaced
    }

    // Applies an already rendered receiver and arguments to a signature.
    fn call_sig(&mut self, c: &Callee, recv: &str, args: &Vec<String>, ret: &Ty) -> String {
        self.filling = Some(c.clone());
        let sig = self.cx.sigs[c.sig].clone();
        if let Some(tr) = sig.name.strip_prefix("fmt_").filter(|tr| sig.owner == "Any" && FORMATS.contains(tr)) {
            self.formats_as(tr, &c.self_ty);
        }
        if sig.rb.starts_with('?') {
            die(self.line, &format!("cannot call `{}`: {} is not supported", sig.name, &sig.rb[1..]));
        }
        if !sig.rb.is_empty() {
            return self.fill(&sig, recv, c, args, ret);
        }
        let name = if !sig.user {
            sig.name.clone()
        } else if is_dyn(&c.self_ty) && sig.in_trait && !self.is_generic_default(c.sig) && !self.cx.beside_table(c) {
            self.slot_of(&sig.trait_name, &c.args, &self.cx.rnames[c.sig].clone())
        } else {
            self.name_ref(c)
        };
        if args.is_empty() {
            return format!("{}.{}", atom(recv), name);
        }
        format!("{}.{}({})", atom(recv), name, args.join(", "))
    }

    // `it.sum()`, where `out` says what to make of the items.
    fn summed(&mut self, r: &str, name: &str, from: &Ty, out: &Ty) -> String {
        let n = con_name(out);
        if n == "Option" || n == "Result" {
            // Stops at the first None or Err.
            let inner = payload(out)[0].clone();
            let ok = if n == "Option" { "Some" } else { "Ok" };
            let item = payload(&strip(from)).first().map(|t| payload(t)).and_then(|p| p.first().cloned());
            let own = if self.cx.is_user(&con_name(&inner)) { item.and_then(|i| self.cx.callee(&inner, name, &vec![con1("Iter", i)])) } else { None };
            if let Some(c) = own {
                let class = self.class_ref(&inner);
                return format!("{}.try_collect({}, ->(all) {{ {}.{}(all) }})", atom(r), ok, class, self.name_ref(&c));
            }
            return format!("{}.try_collect({}, [:{}, :{}])", atom(r), ok, name, con_name(&inner));
        }
        if self.cx.is_user(&n) {
            let item = payload(&strip(from));
            if let Some(c) = self.cx.callee(out, name, &vec![con1("Iter", item[0].clone())]) {
                let class = self.class_ref(out);
                return format!("{}.{}({})", class, self.name_ref(&c), r);
            }
            let line = self.line;
            die(line, &format!("no `{}` of `{}` for `{}`", name, show(from), show(out)));
        }
        if is_int(&n) && self.unchecked {
            return format!("{}.{}.as_{}", atom(r), name, n);
        }
        let how = if is_int(&n) { format!("(:{})", n) } else if is_float(&n) { if n == "f64" { "(:f64)".to_string() } else { "(:f32)".to_string() } } else { String::new() };
        format!("{}.{}{}", atom(r), name, how)
    }

    // `Trait::method(recv, args)`, where finish_method would have seen `recv.method(args)`.
    fn call_path(&mut self, c: &Callee, recv: &str, from: &Ty, args: &Vec<String>, ret: &Ty, line: usize) -> String {
        let (user, name) = (self.cx.sigs[c.sig].user, self.cx.sigs[c.sig].name.clone());
        if !user {
            match name.as_str() {
                "into" => return self.convert(recv, from, ret, line),
                "collect" => return format!("{}.{}", atom(recv), self.collector(ret, &payload(from)[0], line)),
                "sum" | "product" => return self.summed(recv, &name, from, ret),
                "parse" => return format!("{}.parse(:{})", atom(recv), con_name(&payload(ret)[0])),
                "hash" => {
                    let ht = strip(&self.cx.full(&c.args[c.args.len() - 1]));
                    return self.hash_into(recv, from, &args[0], &ht);
                }
                "downcast_ref" | "downcast" => {
                    let t = match payload(ret)[0].clone() {
                        Ty::Ref(x) if name == "downcast_ref" => *x,
                        Ty::Con(n, of) if (n == "Rc" || n == "Arc") && is_con(&strip(from), "Rc") => of[0].clone(),
                        t => t,
                    };
                    return format!("{}.{}(\"{}\")", atom(recv), name, show(&identity(&t)));
                }
                "try_into" | "unzip" | "downcast_mut" | "is" | "or_default" | "concat" | "join" => {
                    die(line, &format!("`{}` through a path is not supported; write it as a method call, inside a closure if need be", name))
                }
                _ => {}
            }
        }
        self.call_sig(c, recv, args, ret)
    }

    fn static_call(&mut self, c: &Callee, args: &Vec<String>, ret: &Ty, line: usize) -> String {
        self.filling = Some(c.clone());
        let sig = self.cx.sigs[c.sig].clone();
        if !sig.user {
            if sig.name == "from_str" && self.cx.in_rust(&con_name(&c.self_ty)) {
                // `.map(FromStr::from_str)`: whose it is only came out later.
                if let Some(own) = self.cx.callee(&c.self_ty, "from_str", &Vec::new()).filter(|own| self.cx.sigs[own.sig].user) {
                    return self.static_call(&own, args, ret, line);
                }
            }
            if sig.name.ends_with("_in") && ["Box", "Vec"].contains(&sig.owner.as_str()) && !["System", "Global"].contains(&con_name(&c.args[c.args.len() - 1]).as_str()) {
                die(line, "Ruby allocates everything its own way, so an allocator of your own would never be asked");
            }
            if sig.owner == "Vec" && sig.name == "with_capacity" && payload(&self.cx.full(ret)).first() == Some(&unit()) && (!is_digits(&args[0]) || args[0].len() > 7) {
                return format!("Rust.room_for_units({})", args[0]);
            }
            if sig.owner == "String" && sig.name == "from" && args[0].starts_with('"') {
                return format!("+{}", args[0]);
            }
            if sig.owner == "any" {
                if let Some(name) = self.function_name(&c.args[0]) {
                    return format!("\"{}\"", name);
                }
                if let Some(what) = unclear(&c.args[0], true).or(unknown(&c.args[0], &self.cx.homes)) {
                    if ["a closure", "a function"].contains(&what.as_str()) {
                        // Generic code has this for every type, and may never ask.
                        return format!("Rust.unknowable(\"Verneuil does not know what rustc calls {}\")", what);
                    }
                    die(line, &format!("Verneuil does not know what rustc calls {}", what));
                }
                return format!("\"{}\"", full_name(&c.args[0], &self.cx.homes));
            }
            if sig.owner == "Int" && sig.name.ends_with("_value") {
                return int_const(&con_name(&c.self_ty), if sig.name == "max_value" { "MAX" } else { "MIN" });
            }
            if sig.name == "try_from" && c.args.len() == 1 {
                return self.try_convert(&args[0], &c.args[0], ret, line);
            }
            if self.cx.low && sig.owner == "Vec" && sig.name == "from" && matches!(c.args.last(), Some(Ty::Con(n, _)) if n == "VecDeque") {
                return format!("Rust.undeque({})", args[0]);
            }
            if sig.owner == "TypeId" {
                let t = c.args[0].clone();
                if let Ty::Fn(ps, _) = &peel(&t) {
                    if ps.iter().any(|p| matches!(p, Ty::Ref(_) | Ty::RefMut(_))) {
                        die(line, "Verneuil does not keep the lifetimes that tell such function types apart");
                    }
                }
                return type_id(&t);
            }
            if sig.name == "hash_slice" {
                let ht = strip(&c.args[c.args.len() - 1]);
                // `u8::hash_slice` says what it is a slice of, `Hash::hash_slice` does not.
                let own = strip(&self.cx.full(&c.self_ty));
                let item = if con_name(&own) == "Hash" { c.args[c.args.len() - 2].clone() } else { own };
                // (All but the length, which comes first.)
                let list = if self.is_steady(&args[0]) { args[0].clone() } else { self.temp() };
                let all = self.hash_into(&list, &con1("Vec", item), &args[1], &ht);
                let items = &all[all.find("; ").unwrap() + 2..];
                return if list == args[0] { items.to_string() } else { format!("({} = {}; {})", list, args[0], items) };
            }
            if sig.rb.is_empty() {
                let cell = find_mut(ret).map(|t| self.kind(&t) != Kind::InPlace).unwrap_or(false);
                return format!("Rust::{}.{}{}({})", sig.owner, sig.name, if cell { "_ref" } else { "" }, args.join(", "));
            }
            if sig.owner == "array" && sig.name == "from_fn" {
                let count = con_name(&payload(ret)[1]);
                return format!("Array.new({}, {})", &count[1..], args[0]).replace(", &->", ", &->");
            }
            if sig.name == "from" && !sig.user {
                if let Some(all) = self.gather(&args[0], &c.self_ty) {
                    return all;
                }
            }
            if sig.owner == "ManuallyDrop" && sig.name == "new" && con_name(&c.args[0]) == "Iter" {
                return format!("Rust::ManuallyDrop[Rust.leak({})]", args[0]);
            }
            if sig.owner == "Option" && sig.name == "from" {
                let given = c.args[c.args.len() - 1].clone();
                if con_name(&given) == "Option" {
                    let suffix = match find_mut(ret) {
                        Some(t) if self.kind(&t) == Kind::Value => ".as_mut_ref",
                        Some(_) => ".v",
                        None => "",
                    };
                    return format!("{}{}", atom(&args[0]), suffix);
                }
            }
            if sig.rb == "$1.$U" {
                // What collect() does.
                let items = payload(ret);
                let item = if sig.owner.ends_with("Map") { tuple(items.into_iter().take(2).collect()) } else { items[0].clone() };
                // `map(HashSet::from_iter)` passes what may not be an iterator yet.
                let from = if is_word(&args[0]) { format!("Rust.iter({})", args[0]) } else { atom(&args[0]) };
                return format!("{}.{}", from, self.collector(&strip(ret), &item, line));
            }
            if sig.owner == "mem" && sig.name == "drop" && self.any_drop {
                return self.drop_value(&args[0], &c.args[0]);
            }
            if sig.owner == "Layout" && sig.name == "for_value" && self.cx.is_unsized(&c.args[0]) {
                let name = if is_word(&args[0]) { args[0].clone() } else { self.temp() };
                let (size, align) = self.measure_value(&name, &c.args[0].clone(), line);
                let layout = format!("Rust::Layout.new({}, {})", size, align);
                return if name == args[0] { layout } else { format!("({} = {}; {})", name, args[0], layout) };
            }
            if sig.owner == "mem" && ["$Z", "$A", "$O", "$T"].contains(&sig.rb.as_str()) {
                let wide = c.args[0].clone();
                if sig.name.ends_with("_of_val") && self.cx.is_unsized(&wide) {
                    let (size, align) = self.measure_value(&args[0], &wide, line);
                    return if sig.name == "size_of_val" { size } else { align };
                }
                if sig.rb == "$O" {
                    return self.offset_of(&c.args[0], args[0].trim_matches('"'), line).to_string();
                }
                if sig.rb != "$T" {
                    let (size, align) = self.layout(&c.args[0], line);
                    return if sig.rb == "$Z" { size } else { align }.to_string();
                }
                return self.transmute(&args[0], &c.args[0], &c.args[1]);
            }
            return self.fill(&sig, "", c, args, ret);
        }
        if !sig.rb.is_empty() {
            return self.fill(&sig, "", c, args, ret);
        }
        if sig.in_trait && !sig.has_body {
            die(line, &format!("cannot tell which `{}` this means, for `{}`", sig.name, show(&c.self_ty)));
        }
        if sig.owner.is_empty() {
            return format!("{}({})", self.name_ref(c), args.join(", "));
        }
        let list = if args.is_empty() { String::new() } else { format!("({})", args.join(", ")) };
        let class = self.class_ref(&strip(&c.self_ty));
        format!("{}.{}{}", class, self.name_ref(c), list)
    }

    // The size and the alignment of a str, slice or trait object.
    fn measure_value(&mut self, x: &str, t: &Ty, line: usize) -> (String, String) {
        if is_mark(t, "str") {
            return (format!("{}.bytesize", atom(x)), "1".to_string());
        }
        if is_slice(t) {
            let (each, align) = self.layout(&payload(t)[0], line);
            return (format!("{}.size * {}", atom(x), each), align.to_string());
        }
        self.want("dyn".to_string());
        let ptr = format!("Rust::Ptr.of({}, {})", x, self.type_ref(t));
        (format!("{}.size_behind", ptr), format!("{}.align_behind", ptr))
    }

    // `type_name_of_val(&main)`: the path of a function of the program's.
    fn function_name(&self, t: &Ty) -> Option<String> {
        let Ty::Con(n, args) = t else { return None };
        let (true, Some(Ty::Con(of, gens))) = (n == "fnitem", args.get(1)) else { return None };
        let sig = &self.cx.sigs[of.strip_prefix('@')?.parse::<usize>().ok()?];
        let plain = sig.user && sig.owner.is_empty() && gens.iter().all(|g| *g == unit());
        self.cx.homes.paths.get(&sig.name).filter(|_| plain).cloned()
    }

    // A sort whose every step may show, or None if Ruby's own will do.
    fn sort(&mut self, r: &str, t: &Ty, name: &str, args: &Vec<Expr>, callee: &Callee, out: &Ty) -> Option<String> {
        let item = payload(t)[0].clone();
        let by = if name.contains("_by_key") { ":key" } else if name.contains("_by") { ":cmp" } else { "nil" };
        let loud = match args.last() {
            Some(f) if by != "nil" => self.is_loud(f),
            _ => self.cx.callee(&strip(&item), "cmp", &Vec::new()).map(|c| self.is_loud_fn(c.sig)).unwrap_or(false),
        };
        let keyed = match args.last().map(|f| self.own_ty(f)) {
            Some(Ty::Fn(_, key)) if by == ":key" => *key,
            _ => item.clone(),
        };
        let tossed = by == ":key" && self.needs_drop(&keyed);
        let loud = loud || tossed || by != ":cmp" && (self.has_order(&keyed) || self.has_loud_order(&keyed));
        let select = name.starts_with("select");
        let doubtful = match args.last() {
            Some(f) if by == ":cmp" => self.is_doubtful(f, 0),
            _ => self.orders_doubtfully(&keyed, &mut Vec::new()),
        };
        if !loud && !doubtful && (name.starts_with("sort_by") || name == "sort" || by == "nil" && !select && self.ties_are_equal(&item)) {
            return None;
        }
        self.sorts = true;
        let (size, _) = self.bytes_of(&item);
        let at = if select { self.val(&args[0]) } else { String::new() };
        // Names of their own: whatever the program calls its variables is in the closure and in the index.
        let (list, place) = if select { (self.temp(), self.temp()) } else { (String::new(), String::new()) };
        let how = if select { place.as_str() } else if name.contains("unstable") { ":unstable" } else { ":stable" };
        let site = self.sites.plant();
        let mut head = format!("{}{}.sort_exactly({}, {}, {}, {}, {}, {}", if select { list.clone() } else { atom(r) }, site, how, by, loud, size, self.cx.is_copy(&item), !self.has_cells(&item));
        if tossed {
            head.push_str(&format!(", {}", self.drop_parts(&keyed).unwrap_or("true".to_string())));
        }
        if by != "nil" && self.is_placed(&item) {
            // While it sorts, items are wherever std puts them, but no two are in the same place.
            let ty = self.type_ref(&item);
            head.push_str(&format!(", place: ->(x) {{ Rust::Ptr.temp({}, x).cell }}", ty));
        }
        if by != "nil" {
            let (inside, text) = self.block_arg(&args[args.len() - 1], false);
            if inside && text.contains("Rust.owning(") {
                // The call consumes the closure, and with it whatever the closure owned.
                let f = free_name("f", &head);
                head = format!("Rust.using({}) {{ |{}| {}, &{}) }}", &text[1..], f, head, f);
            } else {
                head = if inside { format!("{}, {})", head, text) } else { format!("{}){}", head, text) };
            }
        } else {
            head.push(')');
        }
        if !select {
            return Some(head);
        }
        let sig = self.cx.sigs[callee.sig].clone();
        self.filling = Some(callee.clone());
        let rest = self.fill(&sig, &list, callee, &vec![place.clone()], out);
        Some(format!("{}.then {{ |{}| ({} = {}; {}; {}) }}", atom(r), list, place, at, head, rest))
    }

    // Might this comparison contradict itself, as `a.partial_cmp(b).unwrap_or(Equal)` does for NaN? What
    // comes out then depends on which items get compared.
    fn is_doubtful(&self, e: &Expr, depth: usize) -> bool {
        match &e.kind {
            ExprKind::Closure(_, body, _) => self.is_doubtful_body(&Block { stmts: Vec::new(), tail: Some(body.clone()) }, depth),
            ExprKind::Path(_) => self.cx.calls.get(&e.id).and_then(|c| self.cx.defs[c.sig].body.as_ref()).is_some_and(|b| self.is_doubtful_body(b, depth)),
            _ => true,
        }
    }

    // The same for the order of a type.
    fn orders_doubtfully(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        let own = strip(t);
        let shown = show(&own);
        if seen.contains(&shown) {
            return false;
        }
        seen.push(shown);
        if !self.cx.is_user(&con_name(&own)) {
            return payload(&own).iter().any(|p| self.orders_doubtfully(p, seen));
        }
        match self.cx.callee(&own, "cmp", &Vec::new()) {
            Some(c) if self.cx.sigs[c.sig].user => self.cx.defs[c.sig].body.as_ref().is_some_and(|b| self.is_doubtful_body(b, 0)),
            _ => self.cx.field_types(&own).iter().any(|p| self.orders_doubtfully(p, seen)),
        }
    }

    fn is_doubtful_body(&self, body: &Block, depth: usize) -> bool {
        let mut partial = 0;
        let mut certain = 0;
        let mut other = depth > 3;
        walk_block(body, &mut |x| match &x.kind {
            ExprKind::Method(recv, m, _, _) => {
                partial += if m == "partial_cmp" { 1 } else { 0 };
                certain += if matches!((&recv.kind, m.as_str()), (ExprKind::Method(_, p, _, _), "unwrap" | "expect") if p == "partial_cmp") { 1 } else { 0 };
            }
            ExprKind::Binary(op, _, _) => other = other || ["<", ">", "<=", ">="].contains(&op.as_str()),
            ExprKind::Call(f, _) if !other => {
                if let Some(c) = self.cx.calls.get(&f.id) {
                    let sig = &self.cx.sigs[c.sig];
                    other = sig.name == "partial_cmp" || sig.user && self.cx.defs[c.sig].body.as_ref().is_some_and(|b| self.is_doubtful_body(b, depth + 1));
                }
            }
            _ => {}
        });
        other || partial > certain
    }

    // Does evaluating this do anything but compute? What a closure or function calls counts too.
    fn is_loud(&self, e: &Expr) -> bool {
        let body = match &e.kind {
            ExprKind::Closure(_, body, _) => &**body,
            ExprKind::Path(_) => return self.cx.calls.get(&e.id).map(|c| self.is_loud_fn(c.sig)).unwrap_or(true),
            _ => return true,
        };
        self.is_loud_body(body)
    }

    fn is_loud_body(&self, body: &Expr) -> bool {
        let mut loud = false;
        walk(body, &mut |x| {
            let made = matches!(&x.kind, ExprKind::Call(_, _) | ExprKind::Method(_, _, _, _) | ExprKind::Struct(_, _, _));
            loud = loud || made && self.destructors && self.cx.has_drop_glue(&self.own_ty(x), 0) || match &x.kind {
                ExprKind::Assign(_, _, _) => true,
                ExprKind::Macro(name, _) => name != "format" && name != "vec" && name != "matches",
                ExprKind::Method(_, m, _, _) => match self.cx.res.get(&x.id) {
                    Some(r) if self.cx.sigs[r.callee.sig].user => self.is_loud_fn(r.callee.sig),
                    Some(r) => {
                        let s = &self.cx.sigs[r.callee.sig];
                        s.self_kind == SelfKind::Mut || ["Cell", "RefCell", "Mutex"].contains(&s.owner.as_str()) || s.owner.starts_with("Atomic")
                    }
                    None => m != "cmp" && m != "partial_cmp",
                },
                ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                    Some(c) if self.cx.sigs[c.sig].user => self.is_loud_fn(c.sig),
                    Some(_) => false,
                    None => !matches!(&f.kind, ExprKind::Path(p) if p.canon[p.canon.len() - 1].starts_with(|c: char| c.is_uppercase())),
                },
                _ => false,
            };
        });
        loud
    }

    // A function's body is not checked here, so this one goes by the look of it.
    fn is_loud_fn(&self, sig: usize) -> bool {
        self.cx.defs[sig].body.as_ref().map(|b| self.audible.hears(b)).unwrap_or(false)
    }

    // Are two items of this type that compare as equal the same to anyone who looks?
    fn ties_are_equal(&self, t: &Ty) -> bool {
        let n = con_name(t);
        match t {
            Ty::Ref(x) => self.ties_are_equal(x),
            _ if is_int(&n) || ["bool", "char", "str", "String", "()"].contains(&n.as_str()) => true,
            Ty::Con(_, args) if ["tuple", "Vec", "Option", "Result", "Reverse"].contains(&n.as_str()) => args.iter().all(|a| con_name(a).starts_with('[') || self.ties_are_equal(a)),
            Ty::Con(_, args) if n == "Array" => self.ties_are_equal(&args[0]),
            _ => self.cx.is_user(&n) && self.cx.derives(&n, "Ord") && self.cx.derives(&n, "PartialOrd"),
        }
    }

    // Is there a cell right inside a value of this type?
    fn has_cells(&mut self, t: &Ty) -> bool {
        self.holds_cells(t, &mut Vec::new())
    }

    // `within`: the types it is inside of, for those that contain themselves.
    fn holds_cells(&mut self, t: &Ty, within: &mut Vec<String>) -> bool {
        let n = con_name(t);
        match t {
            Ty::Con(_, args) if ["Cell", "RefCell", "Mutex", "RwLock", "OnceCell", "UnsafeCell"].contains(&n.as_str()) || n.starts_with("Atomic") => !args.is_empty() || n.starts_with("Atomic"),
            Ty::Con(_, args) if ["tuple", "Option", "Result", "Reverse", "Array"].contains(&n.as_str()) => args.iter().any(|a| self.holds_cells(a, within)),
            Ty::Con(_, _) if self.cx.is_user(&n) && !self.cx.is_copy(t) => {
                let key = show(t);
                if within.contains(&key) {
                    return false;
                }
                within.push(key);
                let found = self.cx.field_types(t).iter().any(|f| self.holds_cells(f, within));
                within.pop();
                found
            }
            _ => false,
        }
    }

    // Size and alignment, for capacities: how far a Vec grows depends on them.
    // How many bytes one item of this collection takes.
    fn item_size(&mut self, owner: &str, t: &Ty) -> usize {
        let items = payload(t);
        match owner {
            "HashMap" => self.bytes_of(&tuple(items.iter().take(2).cloned().collect())).0,
            "Vec" | "VecDeque" | "BinaryHeap" | "HashSet" => self.bytes_of(&items[0]).0,
            _ => 1,
        }
    }

    // A number of items that needs no second look: it has no side effects, and memory would run out
    // long before it got too big.
    fn is_modest(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Int(n, _) => n.len() < 10,
            ExprKind::Path(_) => !self.huge,
            ExprKind::Field(b, _) => !self.huge && self.repeatable(b),
            ExprKind::Method(b, name, _, args) => name == "len" && args.is_empty() && self.repeatable(b) && !self.is_own_method(e),
            ExprKind::Binary(op, a, b) => match op.as_str() {
                "+" | "*" => self.is_modest(a) && self.is_modest(b),
                "/" | "%" => self.is_modest(a) && matches!(&b.kind, ExprKind::Int(n, _) if n != "0"),
                _ => false,
            },
            ExprKind::Cast(a, _) => self.is_modest(a) && !is_signed(&con_name(&self.own_ty(a))) && !is_float(&con_name(&self.own_ty(a))),
            _ => false,
        }
    }

    fn bytes_of(&mut self, t: &Ty) -> (usize, usize) {
        match self.cx.layout_of(t) {
            Ok(l) => (l.size, l.align),
            Err(_) => (8, 8),
        }
    }

    fn layout(&mut self, t: &Ty, line: usize) -> (usize, usize) {
        let layout = self.cx.layout_of(t);
        if let (Some(what), false) = (self.cx.made_up(t), self.in_crate) {
            die(line, &format!("the size of {} depends on internals of rustc that Verneuil does not model", what));
        }
        match layout {
            Ok(l) => (l.size, l.align),
            Err(what) => die(line, &format!("the size of `{}` depends on internals of rustc that Verneuil does not model", what)),
        }
    }

    // `offset_of!(T, a.b)`
    fn offset_of(&mut self, t: &Ty, path: &str, line: usize) -> usize {
        let mut t = t.clone();
        let mut at = 0;
        for field in path.split('.') {
            self.layout(&t, line);
            match self.cx.field_place(&t, field) {
                Some((offset, inner)) => {
                    at += offset;
                    t = inner;
                }
                None => die(line, &format!("cannot tell where `{}` is in `{}`", field, show(&t))),
            }
        }
        at
    }

    fn seen_as(&mut self, x: &str, from: &Ty, to: &Ty) -> String {
        if show(from) == show(to) { x.to_string() } else { self.transmute(x, from, to) }
    }

    fn transmute(&mut self, x: &str, from: &Ty, to: &Ty) -> String {
        if let (Ty::Ref(a) | Ty::RefMut(a), Ty::Ref(b) | Ty::RefMut(b)) = (from, to) {
            // `&[u8]` as the `&Name` of a `struct Name([u8])`, or back.
            if self.wraps(a, b).or(self.wraps(b, a)).is_some() {
                let ty = self.type_ref(a);
                return format!("{}.v", self.retype(format!("Rust::Ptr.of({}, {})", x, ty), a, b));
            }
        }
        if let (Ty::Fn(a, r), Ty::Fn(b, s)) = (peel(from), peel(to)) {
            // A function called as one of another type: what goes in and what comes out are seen as that.
            if a.len() == b.len() && a.iter().chain([&*r]).zip(b.iter().chain([&*s])).any(|(p, q)| show(p) != show(q)) {
                let names: Vec<String> = (0..a.len()).map(|i| format!("a{}", i)).collect();
                let given: Vec<String> = names.iter().enumerate().map(|(i, n)| self.seen_as(n, &b[i], &a[i])).collect();
                let made = self.seen_as(&format!("f.({})", given.join(", ")), &r, &s);
                return format!("{}.then {{ |f| ->({}) {{ {} }} }}", atom(x), names.join(", "), made);
            }
        }
        let mut parts = Vec::new();
        for t in [from, to] {
            let many = con_name(t) == "Array";
            let item = if many { payload(t)[0].clone() } else { t.clone() };
            let n = con_name(&item);
            if (is_int(&n) && int_bits(&n) < 128) || ["f32", "f64"].contains(&n.as_str()) {
                parts.push(format!(":{}, {}", n, many));
            }
        }
        if parts.len() == 2 {
            return format!("Rust.transmute({}, {})", x, parts.join(", "));
        }
        format!("Rust.reinterpret({}, {}, {})", x, self.type_ref(from), self.type_ref(to))
    }

    fn call(&mut self, e: &Expr, f: &Expr, args: &Vec<Expr>) -> String {
        let out = self.own_ty(e);
        if let ExprKind::Path(p) = &f.kind {
            let is_local = p.segs.len() == 1 && self.name_of(&p.segs[0]).is_some();
            if !is_local {
                let n = p.segs.len();
                if n > 1 && (p.segs[n - 2] == "Box" || p.segs[n - 2] == "Pin") && self.cx.calls.get(&f.id).is_none() {
                    if self.cx.expect.contains_key(&e.id) {
                        // The box itself gets coerced; its contents must not be, twice over.
                        self.cx.expect.remove(&args[0].id);
                    }
                    if !self.cx.low && ["leak", "into_raw"].contains(&p.segs[n - 1].as_str()) && self.kind(&self.own_ty(&args[0])) == Kind::Value {
                        self.wants_low = true;
                    }
                    if is_slice(&strip(&self.own_ty(e))) && con_name(&self.ty(&args[0])) == "str" {
                        return format!("{}.bytes", atom(&self.rv(&args[0])));
                    }
                    let v = self.val(&args[0]);
                    let copy = if p.segs[n - 1] == "from" { self.owned_list(&v, &self.own_ty(&args[0]), &strip(&out)) } else { None };
                    return copy.unwrap_or(v);
                }
                if self.cx.res.contains_key(&e.id) {
                    let name = p.canon[p.canon.len() - 1].clone();
                    return self.method(e, &args[0], &name, &args[1..].to_vec(), false);
                }
                if let Some(c) = self.cx.calls.get(&f.id).cloned() {
                    let c = self.cx.close(&c);
                    let sig = self.cx.sigs[c.sig].clone();
                    if sig.self_kind == SelfKind::Static {
                        if sig.owner == "mem" && ["swap", "replace", "take"].contains(&sig.name.as_str()) {
                            if let Some(s) = self.trade_boxes(&sig.name, args) {
                                return s;
                            }
                            if let Some(s) = self.trade_places(&sig.name, args) {
                                return s;
                            }
                        }
                        self.check_known(&sig, args, None, e.line);
                        self.watch_tree(&sig, &out, e.line);
                        if sig.owner == "Rc" && sig.name == "from" && !sig.user && con_name(&self.own_ty(&args[0])) == "Rc" {
                            // Rc<str> to Rc<[u8]>
                            return format!("{}.as_bytes", atom(&self.val(&args[0])));
                        }
                        let made = if !sig.user && sig.params.iter().any(|p| is_fn(p)) {
                            self.with_block(&c, "", args, &out)
                        } else {
                            self.lend_copies(&c, &args.iter().collect::<Vec<_>>(), None);
                            let mut vals = self.vals(args);
                            if self.cx.low && ["Rc", "Weak"].contains(&sig.owner.as_str()) {
                                // `Arc::strong_count(&x)`, where a reference to an Arc is a cell with the Arc in it.
                                for (a, v) in args.iter().zip(vals.iter_mut()) {
                                    if matches!(self.own_ty(a), Ty::Ref(x) if self.is_placed(&x)) {
                                        *v = format!("{}.v", atom(v));
                                    }
                                }
                            }
                            if sig.name == "from" && !sig.user && args.len() == 1 {
                                if let Some(copy) = self.owned_list(&vals[0], &self.own_ty(&args[0]), &out) {
                                    if sig.owner == "Vec" {
                                        return copy;
                                    }
                                    vals[0] = copy;
                                }
                            }
                            self.modest = !args.is_empty() && self.is_modest(&args[0]);
                            let mut made = self.static_call(&c, &vals, &out, e.line);
                            self.modest = false;
                            let room = |t: &Ty| matches!(peel(t), Ty::Con(n, _) if n == "String" || n == "VecDeque" || n == "Vec" && !is_slice(t));
                            if self.cx.low && sig.owner == "mem" && ["swap", "replace", "take"].contains(&sig.name.as_str()) && room(&c.args[0]) {
                                // What pointers into them lead to moves along.
                                made = if sig.name == "swap" { made.replacen("swap(", "trade_places(", 1) } else { made.replacen("replace(", "trade(", 1) };
                            }
                            // What asks only about the type still has its argument worked out.
                            if !sig.user && sig.name.ends_with("_of_val") && !made.contains(&vals[0]) && !self.is_idle(&args[0]) {
                                format!("({}; {})", vals[0], made)
                            } else {
                                made
                            }
                        };
                        let made = match iter_name(&sig.owner, &sig.name, &out) {
                            Some(called) if self.has_placed("iterators") => format!("{}.called(\"{}\")", atom(&made), called),
                            _ => made,
                        };
                        return if sig.user { made } else { self.owning(made, &out) };
                    }
                    let have = self.own_ty(&args[0]);
                    let twice = matches!(&have, Ty::RefMut(x) if matches!(&**x, Ty::RefMut(_)));
                    // `T::get(self)` in an `impl<T: Get> Get for &mut T`: more of a reference than the method wants.
                    let more = sig.user && layers(&self.cx.full(&have)) > layers(&self.cx.full(&c.self_ty)) + (sig.self_kind != SelfKind::Value) as usize;
                    let twice = twice && sig.user && (more || !self.uses_me(&c));
                    let recv = match &args[0].kind {
                        // `Access::next(&mut map)`, where map is itself a `&mut Map`.
                        ExprKind::Ref(true, inner) if twice => self.val(inner),
                        _ if twice => format!("{}.v", atom(&self.val(&args[0]))),
                        _ if more && matches!(&have, Ty::Ref(x) if matches!(&**x, Ty::RefMut(_))) && !self.uses_me(&c) => {
                            let recv = self.val(&args[0]);
                            self.coerce(recv, &strip_ref(&have), &c.self_ty)
                        }
                        // The method is one of Integer's, and a reference to a number may be a cell here.
                        ExprKind::Ref(false, inner) if matches!(&have, Ty::Ref(x) if self.is_placed(x)) => self.hold(inner),
                        _ if matches!(&have, Ty::Ref(x) if self.is_placed(x)) => format!("{}.v", atom(&self.val(&args[0]))),
                        _ => self.val(&args[0]),
                    };
                    let kept = |t: &Ty| is_con(&strip_ref(t), "ManuallyDrop") && !is_con(&c.self_ty, "ManuallyDrop");
                    let (recv, have) = if sig.user && kept(&have) { (format!("{}.v", atom(&recv)), peel(&payload(&strip_ref(&have))[0])) } else { (recv, have) };
                    let mut vals = self.vals(&args[1..].to_vec());
                    if sig.user && self.uses_me(&c) && (!is_word(&recv) || self.nested_cells(&c)) {
                        let given = vals.join(" ");
                        let (x, me) = (free_name("x", &given), free_name("me", &given));
                        vals.insert(0, me.clone());
                        return format!("Rust.on({}) {{ |{}, {}| {} }}", recv, x, me, self.call_sig(&c, &x, &vals, &out));
                    }
                    if sig.user && self.uses_me(&c) {
                        let tmp = if is_word(&recv) { recv.clone() } else { self.temp() };
                        let first = if tmp == recv { recv.clone() } else { format!("({} = {})", tmp, recv) };
                        vals.insert(0, tmp);
                        return self.call_sig(&c, &format!("{}{}", atom(&first), inside_of(&sig.recv)), &vals, &out);
                    }
                    if !sig.user && args.len() > 1 && is_fn(&sig.params[sig.params.len() - 1]) {
                        return self.with_block(&c, &recv, &args[1..].to_vec(), &out);
                    }
                    let holder = con_name(&strip_ref(&have));
                    // `Shape::area(&held)` with a ManuallyDrop<Rc<Square>>.
                    // `Slice::len(&list)` with a list of the program's own that derefs to a Slice.
                    let own = con_name(&c.self_ty);
                    let leads = self.cx.is_user(&holder) && self.cx.is_user(&own) && !is_dyn(&c.self_ty) && self.cx.deref_step(&strip_ref(&have)).is_some();
                    let held = (leads || ["Rc", "Guard", "Lazy", "Cow", "ManuallyDrop"].contains(&holder.as_str())) && holder != own;
                    let recv = if sig.user && !held { recv } else { self.coerce(recv, &strip_ref(&have), &c.self_ty) };
                    return self.call_path(&c, &recv, &have, &vals, &out, e.line);
                }
                if let Some(c) = self.cx.value_ctor(&p.canon) {
                    let name = self.ctor_name(&out, &c.variant, true);
                    return format!("{}[{}]", name, self.vals(args).join(", "));
                }
            }
        }
        let spent = match &f.kind {
            ExprKind::Path(p) if p.segs.len() == 1 => self.name_of(&p.segs[0]).map(|n| self.single_use.contains(&n)).unwrap_or(false),
            _ => false,
        };
        if self.any_drop && (spent || self.cx.once.contains(&e.id)) && !matches!(self.own_ty(f), Ty::Ref(_) | Ty::RefMut(_)) {
            // This uses the closure up, and what it owns goes with it. (Not where F is a `&mut` to one.)
            let mut vals = vec![self.val(f)];
            vals.extend(self.vals(args));
            return format!("Rust.call_once({})", vals.join(", "));
        }
        if self.any_drop && is_closure(f) {
            // `(move || eat(x))()` uses itself up as well.
            let outer = std::mem::replace(&mut self.eats, false);
            let mut made = self.val(f);
            let t = self.own_ty(f);
            if std::mem::replace(&mut self.eats, outer) {
                let args = self.vals(args);
                return format!("Rust.call_once({})", std::iter::once(made).chain(args).collect::<Vec<_>>().join(", "));
            }
            if self.needs_drop(&t) {
                let tmp = self.temp();
                self.temps.push(tmp.clone());
                self.on_exit(&tmp, &t);
                made = format!("{} = {}", tmp, made);
            }
            return format!("({}).({})", made, self.vals(args).join(", "));
        }
        let s = self.hold(f);
        let s = match self.cx.chains.get(&e.id).cloned() {
            Some(chain) => self.follow(s, &chain),
            None => s,
        };
        format!("{}.({})", atom(&s), self.vals(args).join(", "))
    }

    // Iterators that are values to Ruby, so that `&mut` to one is a cell: ranges and enums.
    fn steps_in_place(&self, t: &Ty) -> bool {
        let t = self.cx.full(t);
        is_range(&t) || self.cx.enums.contains_key(&con_name(&t)) && self.cx.has_impl(&t, "Iterator")
    }

    fn iter_cell(&self, cell: &str, t: &Ty) -> String {
        let t = self.cx.full(t);
        let item = payload(&t).first().map(|x| if is_nonzero(x) { payload(x)[0].clone() } else { x.clone() });
        if (con_name(&t) == "RangeInclusive" || con_name(&t) == "RangeFrom") && item.as_ref().is_some_and(|x| is_int(&con_name(x))) {
            return format!("Rust.range_iter({}, :{}{})", cell, con_name(&item.unwrap()), if self.unchecked { ", true" } else { "" });
        }
        format!("Rust.{}({})", if is_range(&t) { "range_iter" } else { "iter_cell" }, cell)
    }

    // A range that only says which part of a slice is meant: `..n` may as well start at 0.
    pub fn slice_range(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Range(None, Some(b), incl) => {
                let hi = self.rv(b);
                format!("(0{}{})", if *incl { ".." } else { "..." }, atom(&hi))
            }
            _ => {
                let s = self.rv(e);
                if is_range(&self.ty(e)) || is_bounds(&self.ty(e)) { s } else { format!("Rust.span_of({})", s) }
            }
        }
    }

    fn range_lit(&mut self, lo: Option<String>, hi: Option<String>, incl: bool, t: &Ty) -> String {
        let item = payload(t).first().map(|t| con_name(t)).unwrap_or("usize".to_string());
        let dots = if incl { ".." } else { "..." };
        if self.needs_drop(t) {
            let or_nil = |x: Option<String>| x.unwrap_or("nil".to_string());
            return format!("Rust::Span.new({}, {}, {})", or_nil(lo), or_nil(hi), !incl);
        }
        // Ruby will not make a range of things it cannot compare.
        let safe = is_int(&item) || ["char", "str", "String", "()"].contains(&item.as_str()) || lo.is_none() || hi.is_none();
        match (lo, hi) {
            (Some(a), Some(b)) if !safe && self.loud_order => format!("Rust::Span.new({}, {}, {})", a, b, !incl), // Range.new would compare
            (Some(a), Some(b)) if !safe => format!("Rust.range({}, {}, {})", a, b, !incl),
            (Some(a), Some(b)) => format!("({}{}{})", atom(&a), dots, atom(&b)),
            (Some(a), None) => format!("({}..)", atom(&a)),
            (None, Some(b)) => format!("(nil{}{})", dots, atom(&b)),
            (None, None) => "(nil..)".to_string(),
        }
    }

    fn receiver(&mut self, recv: &Expr, res: &Res, kind: SelfKind) -> String {
        let library = !self.cx.sigs[res.callee.sig].user;
        let outer = std::mem::replace(&mut self.borrowing, library);
        let s = self.receiver_of(recv, res, kind);
        self.borrowing = outer;
        s
    }

    fn receiver_of(&mut self, recv: &Expr, res: &Res, kind: SelfKind) -> String {
        let chain = &res.chain;
        let own = self.own_ty(recv);
        if kind == SelfKind::Mut {
            self.mark_written(recv);
        }
        let by_mut = kind == SelfKind::Mut && self.is_place(recv) || chain.len() > 1 && self.cx.is_mut(&chain[chain.len() - 2]);
        if res.to_iter && by_mut && self.steps_in_place(&chain[chain.len() - 1]) {
            // `r.next()` moves the range itself along.
            let cell = self.cell(recv, &chain);
            return self.iter_cell(&cell, &chain[chain.len() - 1]);
        }
        let mut s = if res.to_iter && !self.is_place(recv) && kind != SelfKind::Value {
            self.hold(recv)
        } else if chain.len() == 1 && kind == SelfKind::Value && matches!(res.recv, Ty::Ref(_)) && !matches!(self.cx.shallow(&chain[0]), Ty::Ref(_) | Ty::RefMut(_)) {
            self.hold(recv) // a method of `&T`, called on a T
        } else if chain.len() == 1 && kind == SelfKind::Value && matches!(res.recv, Ty::RefMut(_)) && !matches!(self.cx.shallow(&chain[0]), Ty::RefMut(_)) {
            self.mutref(recv)
        } else if chain.len() == 1 && kind == SelfKind::Value {
            self.val(recv)
        } else if kind == SelfKind::Mut && chain.len() == 1 {
            self.mutref(recv)
        } else {
            self.hold(recv)
        };
        let outer = std::mem::replace(&mut self.writing, kind == SelfKind::Mut);
        s = self.follow(s, &chain);
        self.writing = outer;
        let lent = chain.iter().any(|t| self.cx.is_mut(t));
        if lent && kind == SelfKind::Value && self.any_drop && is_con(&self.cx.full(&chain[chain.len() - 1]), "Iter") {
            // Whoever gets this may drop it, but it is only on loan.
            return format!("{}.lend", atom(&s));
        }
        if res.to_iter {
            let t = self.cx.full(&chain[chain.len() - 1]);
            let t = if chain.len() == 1 { own } else { t };
            s = self.to_iter(&s, &t);
            if lent && kind == SelfKind::Value && self.needs_drop(&t) && self.cx.has_impl(&strip(&t), "Iterator") {
                // `self.for_each(drop)` in a `&mut self` method: the same, for an iterator of the program's own.
                return format!("{}.lend", s);
            }
        }
        s
    }

    // The cell a value-typed receiver lives in, for `&mut self` methods.
    fn cell(&mut self, recv: &Expr, chain: &Vec<Ty>) -> String {
        if chain.len() == 1 {
            return self.mutref(recv);
        }
        let s = self.hold(recv);
        let mut upto = chain.clone();
        upto.pop();
        let outer = std::mem::replace(&mut self.writing, true);
        let s = self.follow(s, &upto);
        self.writing = outer;
        // `slot.take()`, where slot is a guard of the program's own: its deref_mut has the cell.
        let holder = self.cx.full(&upto[upto.len() - 1]);
        if self.cx.is_user(&con_name(&holder)) && matches!(&holder, Ty::Con(_, _)) {
            if let Some(c) = self.cx.callee(&holder, "deref_mut", &Vec::new()) {
                let t = self.cx.full(&chain[chain.len() - 1]);
                let twin = self.twin(&s, &c, &t);
                return twin.strip_suffix(".v").unwrap_or(&twin).to_string();
            }
        }
        s
    }

    // Renders the arguments of a library call; a trailing closure becomes a block.
    fn with_text(&mut self, sig: &Sig, c: &Callee, recv: &str, vals: &Vec<String>, out: &Ty, block: &str) -> String {
        self.filling = Some(c.clone());
        let mut call = self.fill(sig, recv, c, vals, out);
        match vals.last() {
            Some(f) if block.is_empty() => call.push_str(&format!("({})", f)),
            _ => call.push_str(block),
        }
        call
    }

    fn with_block(&mut self, c: &Callee, recv: &str, args: &Vec<Expr>, out: &Ty) -> String {
        let sig = self.cx.sigs[c.sig].clone();
        let item = payload(out).first().cloned();
        if let (true, Some(t)) = (sig.owner == "Iter" && (sig.name == "cloned" || sig.name == "copied"), &item) {
            match self.cx.dup_parts(t).as_deref() {
                Some("false") => return recv.to_string(),
                Some(_) => return format!("{}.map{}", atom(recv), self.dup_block(t)),
                None => {}
            }
        }
        let mark = self.drop_mark();
        let mut vals = Vec::new();
        let mut block = String::new();
        let mut in_parens = false;
        for (i, a) in args.iter().enumerate() {
            if takes_block(&sig, i) && i == args.len() - 1 {
                // Where the result goes anywhere, a closure without one has to say so.
                let hollow = wants_result(&sig, i) && self.is_procedure(a);
                self.outlived = outlives(&sig, out);
                let (inside, text) = self.block_arg(a, hollow);
                in_parens = inside;
                block = text;
            } else if is_con(&sig.params[i], "Range") && !sig.owner.starts_with("BTree") {
                if !cuts(&self.ty(a)) {
                    let k = self.val(a);
                    vals.push(k);
                    continue;
                }
                let k = self.slice_range(a);
                let (have, want) = (self.own_ty(a), sig.params[i].clone());
                let k = self.coerce(k, &have, &want);
                vals.push(strip_parens(&k).to_string());
            } else {
                vals.push(self.kept_val(a));
            }
        }
        if vals.len() > 1 {
            vals = self.guarded(&args.iter().take(vals.len()).collect(), vals, mark);
        }
        if !sig.user && sig.owner == "tuple" && sig.name == "extend" {
            // A part of the program's own gets its items one at a time.
            let item = self.cx.item_of(&self.cx.types[args[0].id]).map(|t| self.cx.full(&t));
            let to = strip(&self.cx.full(&c.self_ty));
            if let Some(how) = item.and_then(|item| self.extenders(&to, &strip(&item))) {
                return format!("Rust.extend_all({}, {}, {})", recv, vals[0], how);
            }
        }
        if !sig.user && args.len() == 1 && sig.name == "extend" {
            vals[0] = self.own_items(vals[0].clone(), &args[0], &c.self_ty);
        }
        if !sig.user && args.len() == 1 && sig.name == "copy_from_slice" {
            let whole = strip(&self.cx.full(&c.self_ty));
            let have = self.cx.item_of(&self.cx.types[args[0].id]).map(|t| self.cx.full(&t));
            if let (Some(have), Some(own)) = (have, self.cx.item_of(&whole)) {
                let own = self.cx.full(&own);
                if sig.name == "copy_from_slice" && !scalar(&own) {
                    vals[0] = self.dup_with(&vals[0], &whole, "deep_dup");
                }
            }
        }
        // These clone what they are given.
        let many = match sig.name.as_str() {
            "resize" | "fill" => payload(&strip(&self.cx.full(&c.self_ty))).first().cloned(),
            _ => None,
        };
        if let Some(t) = many {
            block = self.dup_block(&t);
        }
        let mut used_up = String::new();
        let mut before = String::new();
        let mut recv = recv.to_string();
        let keeps = ["Iter", "JoinHandle", "Lazy"].iter().any(|k| *k == con_name(out)) || sig.name.starts_with("spawn");
        if in_parens && block.contains("Rust.owning(") && !keeps && sig.name != "scope" {
            // The call consumes the closure, and with it whatever the closure owned.
            used_up = block[1..].to_string();
            block = "&f".to_string();
            // `this.get().unwrap_or_else(|e| drop(this))`: the closure takes `this` only after its use.
            let taken: Vec<&str> = used_up.split(".moved(").skip(1).filter_map(|t| t.split(',').next()).collect();
            if taken.iter().any(|n| mentions(&recv, n) || vals.iter().any(|v| mentions(v, n))) {
                for text in std::iter::once(&mut recv).chain(vals.iter_mut()) {
                    if !is_word(text) {
                        let t = self.temp();
                        before.push_str(&format!("{} = {}; ", t, text));
                        *text = t;
                    }
                }
            }
        }
        if in_parens {
            vals.push(block);
            block = String::new();
        }
        let shown = con_name(&c.self_ty);
        let mut sig = sig;
        // An array half made is dropped again.
        if (sig.owner == "Array" && sig.name == "map" || sig.owner == "array" && sig.name == "from_fn") && self.any_drop {
            let made = payload(out)[0].clone();
            let taken = if sig.name == "map" { payload(&self.cx.full(&c.self_ty))[0].clone() } else { unit() };
            if self.needs_drop(&made) || self.needs_drop(&taken) {
                let from = if sig.name == "map" { self.owning("$0.iter".to_string(), &con1("Iter", taken)) } else { "(0...$N).iter".to_string() };
                sig = Rc::new(Sig { rb: format!("{}.map", from), ..(*sig).clone() });
                let whole = self.with_text(&sig, c, &recv, &vals, out, &block);
                return format!("{}.to_a", self.owning(whole, &con1("Iter", made)));
            }
        }
        if sig.rb.is_empty() && shown == "f32" {
            let list: Vec<String> = (1..=vals.len()).map(|i| format!("${}", i)).collect();
            let rb = if list.is_empty() { format!("$0.{}", sig.name) } else { format!("$0.{}({})", sig.name, list.join(", ")) };
            sig = Rc::new(Sig { rb, ..(*sig).clone() });
        }
        if sig.rb.is_empty() {
            let list = if vals.is_empty() { String::new() } else { format!("({})", vals.join(", ")) };
            let call = format!("{}.{}{}{}", atom(&recv), sig.name, list, block);
            return if used_up.is_empty() { call } else { first_then(&before, using(&used_up, &call)) };
        }
        self.filling = Some(c.clone());
        let mut head = self.fill(&sig, &recv, c, &vals, out);
        if in_parens {
            let last = &vals[vals.len() - 1];
            head = if head.ends_with(')') && !head.contains(last.as_str()) && sig.rb.ends_with(')') && !sig.rb.starts_with('(') {
                format!("{}, {})", &head[..head.len() - 1], last)
            } else {
                format!("{}({})", head, last)
            };
        }
        let call = format!("{}{}", head, block);
        if used_up.is_empty() { call } else { first_then(&before, using(&used_up, &call)) }
    }

    fn method(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, elide: bool) -> String {
        if name == "take" && args.is_empty() && !self.is_own_method(e) && matches!(self.own_ty(recv), Ty::Con(n, _) if n == "Option") {
            let place = Expr { id: recv.id, line: recv.line, kind: ExprKind::Ref(true, Box::new(recv.clone())) };
            if let Some(s) = self.trade_places(name, &vec![place]) {
                return s;
            }
        }
        let s = self.method_call(e, recv, name, args, elide);
        if let (Some(text), "as_ref") = (s.strip_suffix(".bytes"), name) {
            return format!("{}.lent_bytes", text);
        }
        if name.starts_with("or_") {
            return self.without_entry(e, s);
        }
        if self.cx.low && name == "get" && args.len() == 1 && !self.is_own_method(e) {
            return self.get_linked(recv, args, s);
        }
        self.without_option(recv, name, args, s)
    }

    fn method_call(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, elide: bool) -> String {
        if let Some(place) = self.cx.derefs.get(&e.id).cloned() {
            return self.expr(&Expr { id: e.id, line: e.line, kind: ExprKind::Ref(name == "deref_mut", Box::new(place)) });
        }
        if self.cx.indexed.contains(&e.id) {
            let place = Expr { id: e.id, line: e.line, kind: ExprKind::Index(Box::new(recv.clone()), Box::new(args[0].clone())) };
            return if name == "index" { self.hold(&place) } else { self.mutref(&place) };
        }
        let mut res = self.cx.res[&e.id].clone();
        res.callee = self.cx.close(&res.callee);
        let mut sig = self.cx.sigs[res.callee.sig].clone();
        let recv_ty = self.cx.full(&res.recv);
        if !sig.user && !args.is_empty() {
            self.tell_closure(name, recv, args);
        }
        if ["eq", "ne", "cmp", "partial_cmp", "hash", "contains", "contains_key", "insert", "get", "dedup", "starts_with", "ends_with"].contains(&name) {
            self.compared(&recv_ty);
        }
        let rname = con_name(&recv_ty);
        let out = self.own_ty(e);
        let by_mut = sig.self_kind == SelfKind::Mut;
        let keyed = ["HashMap", "BTreeMap", "HashSet", "BTreeSet"].contains(&rname.as_str());
        if !sig.user && keyed && args.len() == 1 && ["get", "get_mut", "contains", "contains_key", "remove", "take", "get_key_value", "remove_entry"].contains(&name) {
            // `Rc<str>: Borrow<str>`: a map with such keys can be asked about a str.
            let key = payload(&recv_ty)[0].clone();
            if ["Rc", "Cow"].contains(&con_name(&key).as_str()) {
                self.cx.expect.insert(args[0].id, ref_to(key));
            }
        }
        if name == "into" && !sig.user && self.is_copied(recv) {
            // `x.into()` is `Of::from(x)`, see `convert`.
            let (from, to) = (peel(&self.own_ty(recv)), peel(&self.own_ty(e)));
            if self.cx.in_rust(&con_name(&to)) && show(&from) != show(&to) {
                if let Some(c) = self.cx.callee(&to, "from", &vec![from]) {
                    self.lend_copies(&c, &[recv], None);
                }
            }
        }
        if sig.user {
            match sig.self_kind {
                _ if sig.recv.is_some() => {}
                SelfKind::Value => self.lend_copies(&res.callee, &std::iter::once(recv).chain(args).collect::<Vec<_>>(), None),
                SelfKind::Mut => self.lend_copies(&res.callee, &args.iter().collect::<Vec<_>>(), Some(recv)),
                _ if args.iter().any(|a| self.is_copied(a)) && !self.may_change(recv) => self.lend_copies(&res.callee, &args.iter().collect::<Vec<_>>(), None),
                _ => {}
            }
            if sig.recv.is_some() {
                // self: Rc<Self>
                let mut me = if matches!(sig.recv, Some(Ty::Ref(_))) { self.hold(recv) } else { self.val(recv) };
                // `held.enumerate()` with a ManuallyDrop<Arc<Self>>.
                let mut at = strip(&self.cx.full(&res.chain[0]));
                while is_con(&at, "ManuallyDrop") {
                    me = format!("{}.v", atom(&me));
                    at = strip(&payload(&at)[0]);
                }
                let tmp = self.temp();
                let mut vals = vec![tmp.clone()];
                vals.extend(self.vals(args));
                return self.call_sig(&res.callee, &format!("({} = {}){}", tmp, me, inside_of(&sig.recv)), &vals, &out);
            }
            if self.takes_cell(&res.callee) {
                let own = matches!(self.own_ty(recv), Ty::RefMut(_));
                let me = if sig.self_kind == SelfKind::Shared {
                    self.receiver(recv, &res, SelfKind::Shared)
                } else if own {
                    self.val(recv)
                } else {
                    self.mutref(recv)
                };
                let mut vals = self.vals(args);
                let given = vals.join(" ");
                let (x, me2) = (free_name("x", &given), free_name("me", &given));
                vals.insert(0, me2.clone());
                return format!("Rust.on({}) {{ |{}, {}| {} }}", me, x, me2, self.call_sig(&res.callee, &x, &vals, &out));
            }
            if self.uses_me(&res.callee) {
                let cell = self.cell(recv, &res.chain);
                let mut vals = Vec::new();
                if is_word(&cell) && !self.nested_cells(&res.callee) {
                    vals.push(cell.clone());
                    vals.extend(self.vals(args));
                    return self.call_sig(&res.callee, &format!("{}.v", cell), &vals, &out);
                }
                let given = self.vals(args);
                let (x, me) = (free_name("x", &given.join(" ")), free_name("me", &given.join(" ")));
                vals.push(me.clone());
                vals.extend(given);
                return format!("Rust.on({}) {{ |{}, {}| {} }}", cell, x, me, self.call_sig(&res.callee, &x, &vals, &out));
            }
            let mark = self.drop_mark();
            let r = self.receiver(recv, &res, sig.self_kind);
            if sig.self_kind == SelfKind::Value && res.chain.len() == 1 && !args.is_empty() {
                let mut texts = vec![r];
                for a in args {
                    let v = self.kept_val(a);
                    texts.push(v);
                }
                let mut texts = self.guarded(&std::iter::once(recv).chain(args).collect(), texts, mark);
                let r = texts.remove(0);
                return self.call_sig(&res.callee, &r, &texts, &out);
            }
            let vals = self.vals(args);
            return self.call_sig(&res.callee, &r, &vals, &out);
        }
        if has_mut(&out) {
            self.poke(&recv_ty);
        }
        let mut wants_ref = false;
        if let Some(t) = self.cx.mut_inner.get(&e.id) {
            wants_ref = self.kind(&self.cx.full(t)) != Kind::InPlace;
        }
        let mut name = name;
        let twin = match name {
            "as_ref" => "as_mut".to_string(),
            "get_or_init" => "get_mut_or_init".to_string(),
            _ => format!("{}_mut", name),
        };
        let mut only_reads = false; // no reason to call a `deref_mut` on the way
        // The keys of a map have no place, so it is up to the values.
        let map = strip(&recv_ty);
        let wanted = match &map {
            Ty::Con(n, args) if n == "HashMap" || n == "BTreeMap" => self.is_placed(&args[1]),
            _ => !is_con(&out, "*ptr") && self.wants_cell(&out),
        };
        if self.cx.low && sig.self_kind == SelfKind::Shared && (wanted || has_slice(&out)) {
            // References that know their place come from the methods that hand out `&mut`.
            let id = self.cx.lookup(&recv_ty, &twin).into_iter().find(|i| !self.cx.sigs[*i].user && self.cx.sigs[*i].owner != "Any");
            if let Some(id) = id.filter(|_| wanted || self.is_known("[]")) {
                res.callee.sig = id;
                sig = self.cx.sigs[id].clone();
                name = &twin;
                wants_ref = wanted;
                only_reads = true;
                let holder = strip(&recv_ty);
                if wants_ref && self.kind(&holder) == Kind::Value && res.chain.len() > 1 && !self.is_placed(&holder) {
                    // `x.as_ref()` for an `x: &Option<u64>`: where the u64 is, only an x that knows its place can say.
                    self.place_type(&holder);
                }
            }
        }
        if wants_ref && name == "into_iter" {
            name = "iter_mut";
        }
        let by_mut = by_mut || sig.self_kind == SelfKind::Mut;
        if (name == "clone" || name == "cycle") && self.holds_code(&recv_ty) {
            self.clones_code = true;
        }
        if name == "clone" || name == "to_owned" {
            if let Ty::Ref(_) = &recv_ty {
                return self.hold(recv);
            }
            if let Ty::Ref(_) = self.cx.full(&res.recv) {
                return self.hold(recv);
            }
        }
        if sig.owner == "Iter" && ["eq", "ne", "partial_cmp", "lt", "le", "gt", "ge"].contains(&name) && args.len() == 1 {
            let (mine, theirs) = (self.cx.item_of(&recv_ty), self.cx.item_of(&self.own_ty(&args[0])));
            if let (Some(a), Some(b)) = (mine, theirs) {
                let (a, b) = (strip(&self.cx.full(&a)), strip(&self.cx.full(&b)));
                if show(&a) != show(&b) && self.cx.is_user(&con_name(&a)) {
                    die(e.line, &format!("comparing iterators over `{}` and `{}` is not supported", show(&a), show(&b)));
                }
            }
        }
        if sig.owner == "RefCell" && (name == "borrow" || name == "borrow_mut") {
            let r = self.receiver(recv, &res, SelfKind::Shared);
            return format!("{}.{}{}", atom(&r), name, if elide { "" } else { "!" });
        }
        if name.starts_with("as_deref") && !sig.user && (sig.owner == "Option" || sig.owner == "Result") {
            let from = strip(&payload(&self.cx.full(&res.recv))[0]);
            let by = if name == "as_deref" { "deref" } else { "deref_mut" };
            if self.cx.is_user(&con_name(&from)) && self.cx.has_impl(&from, "Deref") {
                let Some(c) = self.cx.callee(&from, by, &Vec::new()) else { die(self.line, &format!("no `{}` on `{}`", by, show(&from))) };
                if self.uses_me(&c) {
                    die(self.line, &format!("`{}` of `{}` is not supported", name, show(&from)));
                }
                let r = self.receiver(recv, &res, SelfKind::Shared);
                return format!("{}.map(&:{})", atom(&r), self.name_ref(&c));
            }
        }
        if (name == "as_mut" || name == "as_deref_mut") && sig.owner == "Result" && !sig.user {
            // Each side has its own kind: a String is its own reference, a number needs a cell.
            let sides = payload(&self.cx.full(&res.recv));
            let held = name == "as_deref_mut" && (matches!(self.cx.own(&sides[0]), Ty::RefMut(_)) || is_con(&sides[0], "Guard"));
            let (ok, err) = (!held && self.kind(&sides[0]) != Kind::InPlace, self.kind(&sides[1]) != Kind::InPlace);
            if ok != err {
                let outer = std::mem::replace(&mut self.borrowing, true);
                let cell = self.cell(recv, &res.chain);
                self.borrowing = outer;
                return format!("{}.as_mut_{}", atom(&cell), if ok { "ok" } else { "err" });
            }
            if !ok {
                return self.receiver(recv, &res, SelfKind::Shared);
            }
        }
        let r = if (name == "as_mut" || name == "as_deref_mut") && !wants_ref && sig.owner != "*ptr" && sig.owner != "NonNull" {
            // A `deref_mut` of the program's on the way there is called, and may do something.
            self.mark_written(recv);
            let own = res.chain[..res.chain.len() - 1].iter().any(|t| self.cx.is_user(&con_name(&strip(&self.cx.full(t)))));
            return self.receiver(recv, &res, if own { SelfKind::Mut } else { SelfKind::Shared });
        } else if by_mut && self.kind(&recv_ty) == Kind::Value && !res.to_iter {
            let outer = std::mem::replace(&mut self.borrowing, !sig.user);
            let cell = self.cell(recv, &res.chain);
            self.borrowing = outer;
            cell
        } else {
            self.receiver(recv, &res, if only_reads { SelfKind::Shared } else { sig.self_kind })
        };
        let fixed = if self.cx.low && (name == "as_ptr" || name == "as_ptr_range") { crate::memory::literal_bytes(recv) } else { None };
        let r = fixed.unwrap_or(r);
        let given = self.any_drop && ["unwrap_or", "map_or", "or", "and", "xor", "zip", "ok_or"].contains(&name) && ["Option", "Result"].contains(&sig.owner.as_str());
        let consumes = self.destructors && match sig.owner.as_str() {
            "Iter" => ["fold", "rfold", "chain", "zip", "take", "skip", "step_by", "scan"].contains(&name),
            "Option" | "Result" => ["expect", "expect_err"].contains(&name),
            "Any" => ["max", "min", "clamp"].contains(&name),
            _ => false,
        };
        let owned = if given || consumes { self.own_ty(recv) } else { unit() };
        let r = if (given || consumes && !sig.user && !args.is_empty()) && !is_closure(&args[0]) && res.chain.len() == 1 && args.iter().any(|a| !is_closure(a) && may_quit(a, &self.risky)) && self.needs_drop(&owned) {
            // It waits like any operand while the argument may still panic or return.
            let tmp = self.temp();
            self.on_exit(&tmp, &owned);
            self.operands.insert(tmp.clone());
            let last = args.iter().rposition(|a| !is_closure(a) && may_quit(a, &self.risky)).unwrap_or(0);
            self.waiting = Some((args[last].id, tmp.clone()));
            format!("({} = {})", tmp, r)
        } else {
            r
        };
        if let ExprKind::Str(_) = &recv.kind {
            if sig.owner == "str" && (name == "to_string" || name == "to_owned") {
                return format!("+{}", r);
            }
        }
        let r = if self.cx.low && ["Vec", "Array", "VecDeque"].contains(&rname.as_str()) {
            let item = if con_name(&out) == "Iter" || con_name(&out) == "Option" { payload(&out).first().cloned() } else { None };
            self.linked_items(r, item)
        } else {
            r
        };
        if self.repeatable(recv) {
            self.steady.insert(plain(&r));
        }
        let looks_up = ["get", "get_mut", "contains_key", "contains", "remove", "remove_entry", "get_key_value", "take"].contains(&name);
        let view = if looks_up && !args.is_empty() { self.key_view(&recv_ty, &args[0]) } else { None };
        let r = match view {
            Some(borrow) => {
                let map = if is_word(&r) { r.clone() } else { self.temp() };
                let r = if is_word(&r) { r } else { format!("({} = {})", map, r) };
                self.borrowed_key = Some((args[0].id, map, borrow));
                r
            }
            None => r,
        };
        // Does somebody ask where in a string another one starts?
        let shows = ["get", "get_unchecked", "chars", "char_indices"].contains(&name) || has_str(&out) && !["as_str", "to_str"].contains(&name);
        let whereabouts = sig.owner == "str" && shows && self.is_known("str");
        let own = if whereabouts && ["get", "get_unchecked"].contains(&name) {
            let k = self.slice_range(&args[0]);
            format!("Rust.part({}, :{}, {}) {{ |whole, range| whole.{}(range) }}", r, name, k, if name == "get" { "get_range" } else { "byte_slice" })
        } else if whereabouts && (name == "chars" || name == "char_indices") {
            format!("Rust.part({}, :{}, nil) {{ |whole| whole.{} }}", r, name, if name == "chars" { "chars_iter" } else { name })
        } else if sig.owner == "Iter" && name == "as_str" && self.is_known("str") {
            format!("Rust.rest_of({})", r)
        } else if whereabouts {
            let apart = match args.last() {
                Some(Expr { kind: ExprKind::Str(p), .. }) => p.len().to_string(),
                Some(p) if ["str", "String"].contains(&con_name(&self.ty(p)).as_str()) => {
                    let p = match &p.kind {
                        ExprKind::Ref(_, x) => x,
                        ExprKind::Method(x, m, _, _) if m == "as_str" && ["str", "String"].contains(&con_name(&self.ty(x)).as_str()) => x,
                        _ => p,
                    };
                    if self.repeatable(p) { format!("{}.bytesize", atom(&self.rv(p))) } else { ":unknown".to_string() }
                }
                _ => "nil".to_string(),
            };
            let call = self.finish_method(e, recv, name, args, &res, &sig, "whole", &out, wants_ref, &rname);
            format!("Rust.part({}, :{}, {}) {{ |whole| {} }}", r, name, apart, call)
        } else {
            // What an array can do itself needs no iterator.
            let direct = r.ends_with(".iter") && !self.cx.low && sig.owner == "Iter" && self.iterates_list(recv);
            let list = if direct { r[..r.len() - 5].to_string() } else { String::new() };
            if direct && (name == "any" || name == "all") {
                self.finish_method(e, recv, name, args, &res, &sig, &list, &out, wants_ref, &rname)
            } else {
                let call = self.finish_method(e, recv, name, args, &res, &sig, &r, &out, wants_ref, &rname);
                if direct && (name == "map" || name == "filter") && call.starts_with(&r) {
                    self.listed = Some((call.clone(), format!("{}{}", list, &call[r.len()..])));
                }
                call
            }
        };
        // Adapters over owned items have to drop the ones nobody looks at.
        let own = match args.first().map(|a| self.own_ty(a)) {
            Some(state) if name == "scan" && sig.owner == "Iter" && self.needs_drop(&state) => {
                format!("{}.holding({})", own, self.drop_parts(&state).unwrap_or("true".to_string()))
            }
            _ => own,
        };
        let own = match &out {
            Ty::Con(n, item) if n == "Iter" && !sig.user && self.has_placed("iterators") => match iter_name(&sig.owner, name, &item[0]) {
                Some(called) => format!("{}.called(\"{}\")", atom(&own), called),
                None => own,
            },
            _ => own,
        };
        let own = if name == "into_iter" && !sig.user {
            // Before the note of what std calls it, if somebody prints iterators.
            let at = own.rfind(".iter.called(").or(own.strip_suffix(".iter").map(|s| s.len()));
            let own = match at {
                Some(at) => format!("{}.{}{}", &own[..at], self.leaving(&self.own_ty(recv)), &own[at + 5..]),
                None => own,
            };
            self.keeping(own, &out)
        } else {
            own
        };
        let whose = own.len();
        let mut own = self.owning(own, &out);
        if self.destructors && name == "into_iter" && !sig.user && own.len() > whose && !["Vec", "Iter"].contains(&con_name(&self.own_ty(recv)).as_str()) {
            own.push_str(".fixed");
        }
        if !sig.user && self.asks_size {
            if let Some(how) = hint_of(&sig.owner, name) {
                return format!("{}.guessing{}", atom(&own), how);
            }
        }
        own
    }

    // A map or set from a list whose duplicates have to be dropped.
    fn gather(&mut self, list: &str, to: &Ty) -> Option<String> {
        let n = con_name(to);
        if !["HashMap", "HashSet", "BTreeMap", "BTreeSet"].contains(&n.as_str()) || !self.needs_drop(to) || self.cx.is_user(&n) {
            return None;
        }
        let items: Vec<Ty> = payload(to).into_iter().take(if n.ends_with("Map") { 2 } else { 1 }).collect();
        let item = if items.len() == 2 { tuple(items) } else { items[0].clone() };
        let how = self.collector(to, &unit(), 0);
        let all = self.owning(format!("{}.iter", atom(list)), &con1("Iter", item));
        Some(format!("{}.{}", all, how))
    }

    // What extend() is given: from references to Copy things, those that change in place are copied.
    fn own_items(&mut self, items: String, arg: &Expr, list: &Ty) -> String {
        let whole = strip(&self.cx.full(list));
        let have = self.cx.item_of(&self.cx.types[arg.id]).map(|t| self.cx.full(&t));
        if let (Some(have), Some(own)) = (have, self.cx.item_of(&whole)) {
            let own = self.cx.full(&own);
            if show(&peel(&have)) != show(&peel(&own)) && self.is_placed(&own) {
                return format!("{}.map {{ |x| Rust.deref(x) }}", atom(&items)); // the references know their place
            }
            if show(&peel(&have)) != show(&peel(&own)) && !scalar(&own) && con_name(&own) != "char" {
                return format!("{}.copied", atom(&items));
            }
        }
        items
    }

    // Whoever clones an iterator that has its items to itself clones the items.
    fn keeping(&mut self, s: String, t: &Ty) -> String {
        match t {
            Ty::Con(n, args) if n == "Iter" && self.clones && !self.cx.is_copy(&args[0]) && !s.contains(".owning") => format!("{}.mine", atom(&s)),
            _ => s,
        }
    }

    fn owning(&mut self, s: String, t: &Ty) -> String {
        match t {
            Ty::Con(n, args) if n == "Iter" && self.any_drop && self.needs_drop(&args[0]) => {
                let parts = self.drop_parts(&args[0]).map(|p| format!("({})", p)).unwrap_or_default();
                format!("{}.owning{}", atom(&s), parts)
            }
            _ => s,
        }
    }

    // How often a tree compares its keys only matters if somebody can tell: runtime/btree.rb.
    fn watch_tree(&mut self, sig: &Sig, t: &Ty, line: usize) {
        if sig.user || !["BTreeMap", "BTreeSet"].contains(&sig.owner.as_str()) {
            return;
        }
        self.trees = self.trees || self.loud_order && payload(&strip(t)).first().map(|k| self.has_loud_order(k)).unwrap_or(true);
        let whole = ["append", "split_off"];
        if self.loud_order && whole.contains(&sig.name.as_str()) {
            let key = payload(&strip(t)).first().cloned().unwrap_or(unit());
            if self.has_loud_order(&key) {
                die(line, &format!("the order of these keys does more than compare, and Verneuil does not know how often `{}` asks for it", sig.name));
            }
        }
    }

    fn has_loud_order(&mut self, t: &Ty) -> bool {
        self.compares_oddly(t, &mut Vec::new(), &|g, n| g.loud_orders.contains(n))
    }

    fn check_known(&mut self, sig: &Sig, args: &Vec<Expr>, recv: Option<&Ty>, line: usize) {
        if !self.any_drop || sig.user || crate::discards::is_known(sig) {
            return;
        }
        let parts = recv.map(|t| payload(t)).unwrap_or_default();
        let given: Vec<Ty> = args.iter().map(|a| self.own_ty(a)).filter(|t| matches!(t, Ty::Con(_, _))).collect();
        if parts.iter().chain(given.iter()).any(|t| self.needs_drop(t)) {
            die(line, &format!("Verneuil has not been taught what `{}` drops, and these values would notice", sig.name));
        }
    }

    // Items that notice when they are dropped, and that a plain `deep_dup` copies.
    fn dup_all(&mut self, item: &Ty) -> bool {
        self.needs_drop(item) && self.cx.dup_parts(item).is_none()
    }

    // Library calls that may throw away something droppable, held or given by value, go through
    // runtime/drops.rb: `.tidy`, with what to drop if not everything inside is owned.
    fn tidy(&mut self, sig: &Sig, args: &Vec<Expr>, recv_ty: &Ty) -> Option<String> {
        if !self.any_drop {
            return None;
        }
        let name = sig.name.as_str();
        let list = ["clear", "truncate", "retain_back", "retain", "retain_mut", "dedup", "dedup_by", "dedup_by_key", "resize", "resize_with", "fill", "fill_with"];
        let copies = name == "clone_from" || name == "clone_from_slice";
        let given = ["unwrap_or", "map_or", "or", "and", "xor", "zip", "ok_or"].contains(&name);
        let keyed = ["is_sorted_by_key", "binary_search_by_key", "dedup_by_key", "sort_by_cached_key"].contains(&name);
        let owner = if copies { con_name(recv_ty) } else { sig.owner.clone() };
        let fits = match owner.as_str() {
            "Vec" | "VecDeque" | "BinaryHeap" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" if copies => true,
            "BTreeMap" | "BTreeSet" if ["range", "range_mut"].contains(&name) => !matches!(&args[0].kind, ExprKind::Range(a, b, _) if a.iter().chain(b.iter()).any(|x| matches!(self.own_ty(x), Ty::Ref(_)))),
            "BinaryHeap" if name == "pop" => self.destructors && (self.risky.contains("cmp") || self.risky.contains("partial_cmp")),
            "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" => list.contains(&name) || keyed,
            "HashMap" | "BTreeMap" => ["insert", "remove", "entry", "retain", "clear", "append", "extend", "into_keys", "into_values"].contains(&name),
            "HashSet" | "BTreeSet" => ["insert", "remove", "retain", "clear", "append", "extend"].contains(&name),
            "Entry" => ["or_insert", "or_insert_with", "or_insert_with_key", "or_default", "insert_entry"].contains(&name),
            "OccupiedEntry" => name == "remove",
            "ControlFlow" => ["break_value", "continue_value"].contains(&name),
            "Iter" => self.destructors && ["fold", "rfold", "try_fold", "try_rfold"].contains(&name),
            "Option" => given || ["filter", "insert", "get_or_insert"].contains(&name),
            "Result" => given || ["ok", "err", "is_ok_and", "is_err_and", "unwrap_or_default", "into_iter"].contains(&name),
            _ => false,
        };
        if !fits {
            return None;
        }
        let mut held: Vec<Ty> = payload(recv_ty).into_iter().filter(|t| !con_name(t).starts_with('[')).collect();
        if sig.owner.contains("Set") {
            held.truncate(1);
        }
        if owner == "Iter" {
            held.clear();
        }
        let ranged = name == "range" || name == "range_mut";
        if ranged {
            held.clear();
        }
        if given || owner == "Iter" || ranged {
            held.push(self.own_ty(&args[0]));
        }
        if keyed {
            if let Some(Ty::Fn(_, key)) = args.last().map(|f| self.own_ty(f)) {
                held.push(*key);
            }
        }
        if !held.iter().any(|t| self.needs_drop(t)) {
            return None;
        }
        self.tidies = true;
        let parts: Vec<String> = held
            .iter()
            .map(|t| {
                let whole = if self.needs_drop(t) { "true" } else { "false" };
                self.drop_parts(t).unwrap_or(whole.to_string())
            })
            .collect();
        let plain = parts.iter().all(|p| p == "true");
        Some(if plain { ".tidy".to_string() } else { format!(".tidy({})", parts.join(", ")) })
    }

    #[allow(clippy::too_many_arguments)]
    // `list.iter()`, for a Vec, an array or a slice.
    fn iterates_list(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Method(list, name, _, _) => name == "iter" && con_name(&strip(&self.cx.full(&self.cx.types[list.id]))) == "Vec",
            _ => false,
        }
    }

    // The `s` of `s.as_bytes()`, where only a byte or the length of that is asked for: a list of all of them, each
    // time around a loop, would take forever.
    fn text_of_bytes(&self, recv: &Expr, s: &str) -> Option<String> {
        let ExprKind::Method(_, name, _, _) = &recv.kind else { return None };
        let std = self.cx.res.get(&recv.id).is_some_and(|r| !self.cx.sigs[r.callee.sig].user);
        if name == "as_bytes" && std { s.strip_suffix(".bytes").map(|s| s.to_string()) } else { None }
    }

    fn finish_method(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, res: &Res, sig: &Sig, r: &str, out: &Ty, wants_ref: bool, rname: &str) -> String {
        let recv_ty = self.cx.full(&res.recv);
        if let (Some(text), false) = (self.text_of_bytes(recv, r), sig.user || wants_ref) {
            match name {
                "len" => return format!("{}.bytesize", text),
                "is_empty" => return format!("{}.empty?", text),
                "first" => return format!("{}.byte_get(0)", text),
                "last" => return format!("{}.byte_get(-1)", text),
                "get" if !cuts(&self.ty(&args[0])) => return format!("{}.byte_get({})", text, strip_parens(&self.rv(&args[0]))),
                _ => {}
            }
        }
        if !sig.user && is_dyn(&strip(&recv_ty)) {
            let op = match name { "lt" => "<", "le" => "<=", "gt" => ">", "ge" => ">=", _ => "" };
            let tr = match name { "eq" | "ne" => "PartialEq", "as_ref" => "AsRef", "as_mut" => "AsMut", "partial_cmp" => "PartialOrd", _ if !op.is_empty() => "PartialOrd", _ => "" };
            let of = args.first().map_or(strip(out), |x| strip(&self.own_ty(x)));
            if let Some(slot) = self.std_slot(&recv_ty, tr, &of) {
                let given: Vec<String> = args.iter().map(|x| self.rv(x)).collect();
                let s = if given.is_empty() { format!("{}.{}", atom(r), slot) } else { format!("{}.{}({})", atom(r), slot, given.join(", ")) };
                return if name == "ne" { format!("!{}", s) } else if op.is_empty() { s } else { format!("Rust.holds?({}, :{})", s, op) };
            }
        }
        if !sig.user && ["lt", "le", "gt", "ge", "ne"].contains(&name) && sig.owner == "Any" {
            let op = match name {
                "lt" => "<",
                "le" => "<=",
                "gt" => ">",
                "ge" => ">=",
                _ => name,
            };
            let with = strip(&self.own_ty(&args[0]));
            if con_name(&with) != con_name(&strip(&recv_ty)) {
                // The type can be compared with others, but left this operator to its trait.
                if let Some(c) = self.cx.callee(&strip(&recv_ty), if name == "ne" { "eq" } else { "partial_cmp" }, &vec![with]) {
                    let x = self.rv(&args[0]);
                    let call = format!("{}.{}({})", atom(r), self.name_ref(&c), x);
                    return if name == "ne" { format!("!{}", call) } else { format!("Rust.holds?({}, :{})", call, op) };
                }
            }
            if name == "ne" && self.holds_ne(&recv_ty) {
                let x = self.rv(&args[0]);
                return format!("Rust.ne({}, {})", r, x);
            }
            if op != name && self.holds_order(&recv_ty) {
                let x = self.rv(&args[0]);
                return format!("Rust.ordered?({}, :{}, {})", r, op, x);
            }
        }
        if name.starts_with("clone_from") && !sig.user && !self.own_clone_from.is_empty() && self.compares_oddly(&recv_ty, &mut Vec::new(), &|g, n| g.own_clone_from.contains(n)) {
            let from = self.rv(&args[0]);
            if name == "clone_from_slice" {
                return format!("Rust.refresh_slice({}, {})", r, from);
            }
            return self.fill(sig, r, &res.callee, &vec![from], out);
        }
        if name == "max" || name == "min" {
            // Of owned items, these ask the items themselves.
            let item = payload(&recv_ty).first().cloned();
            if let (Some(t @ Ty::Con(_, _)), "Iter") = (&item, sig.owner.as_str()) {
                if self.own_max.contains(&con_name(t)) {
                    if let Some(c) = self.cx.callee(t, name, &Vec::new()) {
                        return format!("{}.reduce {{ |a, b| a.{}(b) }}", atom(r), self.name_ref(&c));
                    }
                }
            }
        }
        if self.may_refuse(sig, args, &recv_ty) {
            // Then it drops what it was given.
            let r = r.to_string();
            self.offered = args.iter().filter(|a| matches!(self.own_ty(a), Ty::Con(_, _)) && self.needs_drop(&self.own_ty(a))).map(|a| a.id).collect();
            if !self.offered.is_empty() {
                let outer = std::mem::take(&mut self.held);
                let call = self.take_call(e, recv, name, args, res, sig, &r, out, wants_ref, rname);
                let held = std::mem::replace(&mut self.held, outer);
                self.offered.clear();
                return if held.is_empty() { call } else { format!("Rust.moved({}, {} = nil)", call, held.join(" = ")) };
            }
        }
        self.take_call(e, recv, name, args, res, sig, r, out, wants_ref, rname)
    }

    // Can this library function panic before it has put away what it was given?
    fn may_refuse(&mut self, sig: &Sig, args: &Vec<Expr>, recv_ty: &Ty) -> bool {
        if !self.any_drop || sig.user || args.is_empty() || !self.offered.is_empty() {
            return false;
        }
        let first = matches!(&args[0].kind, ExprKind::Int(n, _) if n == "0");
        let compares = ["hash", "eq", "cmp", "partial_cmp"].iter().any(|f| self.risky.contains(*f));
        match (sig.owner.as_str(), sig.name.as_str()) {
            ("Vec" | "VecDeque", "insert") => !first,
            ("Vec", "splice") | ("RefCell", "replace") => true,
            ("HashSet" | "BTreeSet", "replace") => compares && !payload(recv_ty).is_empty(),
            _ => false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn take_call(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, res: &Res, sig: &Sig, r: &str, out: &Ty, wants_ref: bool, rname: &str) -> String {
        let recv_ty = self.cx.full(&res.recv);
        self.check_known(sig, args, Some(&recv_ty), e.line);
        self.watch_tree(sig, &recv_ty, e.line);
        if !sig.user && has_mut(&out) {
            self.poke(&recv_ty);
            for a in args {
                let t = self.own_ty(a);
                self.poke(&t);
            }
        }
        let tidied = self.tidy(sig, args, &recv_ty);
        let mut tidier = tidied.as_ref().map(|t| format!("{}{}", atom(r), t)).unwrap_or(r.to_string());
        if sig.owner == "Iter" && ["max_by_key", "min_by_key", "is_sorted_by_key"].contains(&name) {
            if let Ty::Fn(_, key) = self.own_ty(&args[0]) {
                if self.needs_drop(&key) {
                    tidier = format!("{}.keyed({})", atom(r), self.drop_parts(&key).unwrap_or("true".to_string()));
                }
            }
        }
        let r = tidier.as_str();
        let done = tidied.is_some() && name != "or_default";
        if name == "as_slices" && !self.asks_capacity {
            self.want("rings".to_string()); // std reads a VecDeque<u8> by halves
        }
        match if done { "" } else { name } {
            "collect" if con_name(out) == "String" && self.asks_capacity => {
                let item = con_name(&payload(&recv_ty)[0]);
                let kind = match item.as_str() {
                    "char" => ":chars",
                    "String" | "Cow" if !self.cx.full(&payload(&recv_ty)[0]).eq(&ref_to(con(&item))) => ":owned",
                    _ => ":texts",
                };
                return format!("{}.to_text({})", atom(r), kind);
            }
            "collect" => {
                if let Some(c) = self.from_iter(out, &recv_ty) {
                    let class = self.class_ref(out);
                    return format!("{}.{}({})", class, self.name_ref(&c), r);
                }
                let how = self.collector(out, &payload(&recv_ty)[0], e.line);
                if let Some((long, short)) = &self.listed {
                    if how == "to_a" && long == r {
                        return short.clone();
                    }
                }
                return format!("{}.{}", atom(r), how);
            }
            "flatten" | "flat_map" if sig.owner == "Iter" => {
                let inner = match args.first().map(|a| self.own_ty(a)) {
                    Some(Ty::Fn(_, r)) => *r,
                    _ => payload(&recv_ty)[0].clone(),
                };
                let inside = strip(&inner);
                let each = self.to_iter("x", &inner);
                let special = match &inner {
                    Ty::RefMut(_) => each != "x.iter_mut" && !is_con(&inside, "Iter"),
                    _ => self.cx.is_user(&con_name(&inside)) && !each.starts_with("Rust.iter(x)"),
                };
                if special {
                    // Runtime's flatten can only guess how to go through things.
                    let r = if name == "flatten" { r.to_string() } else { self.with_block(&res.callee, r, args, out).replacen(".flat_map", ".map", 1) };
                    return format!("{}.map {{ |x| {} }}.flatten", atom(&r), each);
                }
                let mut call = self.with_block(&res.callee, r, args, out);
                // What a closure makes counts, not that it is taken for an iterator.
                let inner = match args.first().map(|a| &a.kind) {
                    Some(ExprKind::Closure(_, body, _)) => self.own_ty(body),
                    _ => inner,
                };
                let held = strip(&inner);
                if con_name(&held) == "Array" && call[atom(r).len()..].starts_with('.') {
                    let at = atom(r).len() + 1 + name.len();
                    call.insert_str(at, &format!("({})", &con_name(&payload(&held)[1])[1..]));
                } else if self.asks_size && ["Option", "Result"].contains(&con_name(&inner).as_str()) {
                    call.insert_str(atom(r).len() + 1 + name.len(), "(:maybe)");
                }
                return call;
            }
            "next" if sig.owner == "Iter" && r.ends_with(".chars_iter") && !self.cx.low => return format!("{}.first_char", &r[..r.len() - 11]),
            "count" if sig.owner == "Iter" && r.ends_with(".chars_iter") && !self.cx.low => return format!("{}.length", &r[..r.len() - 11]),
            "then_some" if args.iter().all(|a| self.repeatable(a)) => {
                let x = self.val(&args[0]);
                return format!("({} ? Some[{}] : None)", atom(r), x);
            }
            "to_string" if self.asks_capacity && !is_int(&rname) && !["str", "String", "Cow", "char", "bool"].contains(&rname) => return format!("Rust.formatted(0, Rust::Arguments[[{}]])", r),
            "to_string" if self.asks_capacity && is_int(&rname) && is_signed(&rname) => {
                let digits = (int_bits(&rname) as f64 * 0.30103) as usize + 1;
                return format!("Rust.digits({}, {})", r, if rname == "i64" || rname == "isize" { 19 } else { digits });
            }
            "extend" if !self.asks_capacity && (self.catches || self.any_drop) && tidied.is_none() && self.works(&args[0]) && ["Vec", "VecDeque", "LinkedList", "String", "HashMap", "HashSet"].contains(&sig.owner.as_str()) => {
                // What came before a panic is there to stay.
                let items = self.val(&args[0]);
                let items = self.own_items(items, &args[0], &recv_ty);
                return format!("Rust.extend({}, {})", r, items);
            }
            "extend" if self.asks_capacity && ["Vec", "VecDeque", "String", "HashMap", "HashSet"].contains(&sig.owner.as_str()) => {
                let item = self.cx.item_of(&self.ty(&args[0])).map(|t| con_name(&self.cx.full(&t))).unwrap_or_default();
                let items = self.val(&args[0]);
                let items = self.own_items(items, &args[0], &recv_ty);
                let kind = match sig.owner.as_str() {
                    "String" if item == "char" => ", :chars".to_string(),
                    "String" if is_con(&self.own_ty(&args[0]), "Array") && matches!(self.cx.item_of(&self.own_ty(&args[0])), Some(Ty::Ref(_))) => ", :whole".to_string(),
                    "Vec" | "VecDeque" => {
                        let size = self.bytes_of(&payload(&recv_ty)[0]).0;
                        format!(", {}, {}", if sig.owner == "Vec" { ":vec" } else { ":deque" }, size)
                    }
                    _ => String::new(),
                };
                return format!("Rust.extend({}, {}{})", r, items, kind);
            }
            "into_iter" if self.asks_capacity && sig.owner == "Vec" && con_name(&recv_ty) == "Vec" && sig.self_kind == SelfKind::Value => {
                let (size, align) = self.bytes_of(&payload(&recv_ty)[0]);
                return format!("Rust::VecIter.new({}, {}, {})", r, size, align);
            }
            "clone_into" if self.asks_capacity && !sig.user && self.kind(&strip(&self.own_ty(&args[0]))) == Kind::InPlace && !self.needs_drop(&recv_ty) => {
                let to = self.rv(&args[0]);
                return format!("Rust.clone_from({}, {})", to, r);
            }
            "clone_from" if self.asks_capacity && tidied.is_none() && (self.kind(&recv_ty) == Kind::InPlace || is_con(&recv_ty, "Cow")) && !self.needs_drop(&recv_ty) => {
                let from = self.rv(&args[0]);
                return format!("Rust.clone_from({}, {})", r, from);
            }
            // The same operators as methods, and what goes by `==` in a list. See Rust.nan_in?.
            "eq" | "ne" | "lt" | "le" | "gt" | "ge" if !sig.user && sig.owner != "Iter" && self.nested_float(&recv_ty) && !self.holds_order(&recv_ty) && (name == "eq" || !self.holds_ne(&recv_ty)) => {
                let y = self.rv(&args[0]);
                let op = match name { "eq" => "==", "ne" => "!=", "lt" => "<", "le" => "<=", "gt" => ">", _ => ">=" };
                return format!("Rust.{}({}, {})", float_test(op), r, y);
            }
            "contains" | "starts_with" | "ends_with" | "dedup" if ["Vec", "Array", "VecDeque", "LinkedList", "Slice"].contains(&sig.owner.as_str()) && self.nested_float(&recv_ty) => {
                if name == "dedup" {
                    return format!("{}.dedup_by {{ |a, b| Rust.eq(a, b) }}", atom(r));
                }
                let y = self.rv(&args[0]);
                return format!("Rust.{}({}, {})", if name == "contains" { "holds" } else { name }, r, y);
            }
            "splice" if sig.owner == "Vec" && (self.splices || self.asks_capacity) => {
                let call = self.with_block(&res.callee, r, args, out);
                let call = if self.splices { call.replacen(".splice_at(", ".splice_later(", 1) } else { call };
                return format!("{}, {})", &call[..call.len() - 1], self.item_size("Vec", &recv_ty));
            }
            // What is in the way goes when the panic passes: `lock().unwrap()` lets go of a poisoned lock.
            "unwrap" | "expect" | "unwrap_err" | "expect_err" if sig.owner == "Result" && self.needs_drop(&payload(&recv_ty)[if name.ends_with("_err") { 0 } else { 1 }]) => {
                let other = payload(&recv_ty)[if name.ends_with("_err") { 0 } else { 1 }].clone();
                let parts = self.drop_parts(&other).map(|p| format!(", {}", p)).unwrap_or_default();
                let msg = args.first().map(|a| format!(", {}", self.val(a))).unwrap_or_default();
                return format!("{}.or_let_go(:{}{}{})", atom(r), name, if msg.is_empty() { ", nil" } else { &msg }, parts);
            }
            // Of an `Option<&mut i32>`, that is a reference to the number.
            "as_deref_mut" if wants_ref && matches!(self.cx.own(&payload(&recv_ty)[0]), Ty::RefMut(_)) || name == "as_deref_mut" && wants_ref && is_con(&payload(&recv_ty)[0], "Guard") => {
                return format!("{}.as_held_mut", atom(r));
            }
            "extend_from_slice" | "extend_from_within" if sig.owner == "Vec" && self.any_drop && self.dup_all(&payload(&recv_ty)[0]) => {
                self.tidies = true;
                let from = if name == "extend_from_within" { self.slice_range(&args[0]) } else { self.rv(&args[0]) };
                return format!("{}.tidy.{}({})", atom(r), name, strip_parens(&from));
            }
            "drain" if self.leaks && ["Vec", "VecDeque"].contains(&sig.owner.as_str()) => {
                return self.with_block(&res.callee, r, args, out).replacen(".drain(", ".drain_open(", 1);
            }
            // What is Copy is copied, whatever its `clone` would do.
            "get" | "clone" if is_con(&recv_ty, "Cell") && (name == "clone" || sig.owner == "Cell") && !sig.user && self.clones_itself(&payload(&recv_ty)[0]) => {
                let v = format!("{}.v.bit_dup", atom(r));
                return if name == "get" { v } else { format!("Rust::Cell.new({})", v) };
            }
            "set" if sig.owner == "Cell" && self.needs_drop(&recv_ty) => {
                let held = payload(&recv_ty)[0].clone();
                let x = self.val(&args[0]);
                return format!("Rust.reset({}, {}{})", r, x, self.drop_parts(&held).map(|p| format!(", {}", p)).unwrap_or_default());
            }
            "by_ref" if self.any_drop => return format!("{}.lend", atom(r)),
            "peekable" if !self.cx.is_copy(&payload(&recv_ty)[0]) => return format!("{}.peekable(true)", atom(r)),
            "partition" if con_name(&payload(out)[0]) != "Vec" => {
                let into = self.how(&payload(out)[0], &payload(&recv_ty)[0], e.line);
                let call = self.with_block(&res.callee, r, args, out);
                // Each half needs a table of its own.
                let both = if into.contains(".new(") { format!("{}, {}", into, into) } else { into };
                return call.replacen(".partition", &format!(".partition({})", both), 1);
            }
            "cloned" | "copied" | "sum" | "product" if self.cx.low && matches!(payload(&recv_ty).first(), Some(Ty::Ref(t)) if self.is_placed(t)) => {
                let plain = format!("{}.map {{ |x| Rust.deref(x) }}", atom(r));
                if name == "cloned" || name == "copied" {
                    return plain;
                }
                return format!("{}.{}(:{})", plain, name, con_name(out));
            }
            "cloned" | "copied" if matches!(payload(&recv_ty).first(), Some(Ty::RefMut(t)) if self.kind(t) == Kind::Value) => {
                return format!("{}.map {{ |x| x.v }}", atom(r));
            }
            "get" | "get_mut" | "get_unchecked" | "get_unchecked_mut" if !args.is_empty() && cuts(&self.ty(&args[0])) && sig.owner != "str" && sig.owner.starts_with("Vec") => {
                let k = self.slice_range(&args[0]);
                let got = format!("{}.get_slice({}, {})", atom(r), strip_parens(&k), name.ends_with("_mut"));
                return if name.contains("unchecked") { format!("{}.unwrap", got) } else { got };
            }
            "clone_from" if self.kind(&recv_ty) == Kind::InPlace && self.needs_drop(&recv_ty) => {
                let from = self.val(&args[0]);
                return format!("Rust.overwrite({}, {}.deep_dup)", r, atom(&from));
            }
            "clone_from" if self.kind(&recv_ty) == Kind::InPlace => {
                return format!("{}.replace({}.deep_dup)", atom(r), atom(&self.val(&args[0])));
            }
            "try_into" => {
                let from = self.cx.types[recv.id].clone();
                return self.try_convert(r, &from, out, e.line);
            }
            "sum" | "product" => return self.summed(r, name, &recv_ty, out),
            "into" => {
                let mut from = self.cx.full_own(&self.cx.types[recv.id]);
                // `s[1..].into()`: there are no values of type str or [T], so it is a reference that is converted.
                let part = matches!(&recv.kind, ExprKind::Index(_, i) if cuts(&self.ty(i)));
                if matches!(&from, Ty::Con(n, _) if n == "str") || part && !matches!(from, Ty::Ref(_) | Ty::RefMut(_)) {
                    from = ref_to(from);
                }
                let to = self.cx.full_own(&self.cx.types[e.id]);
                if let (Ty::Con(n, x), Ty::Ref(_) | Ty::RefMut(_)) = (&to, &from) {
                    if n == "NonNull" {
                        return self.pointer_to(recv, &x[0]);
                    }
                }
                return self.convert(r, &from, &to, e.line);
            }
            "parse" => {
                let target = payload(out)[0].clone();
                let n = con_name(&target);
                if self.cx.in_rust(&n) {
                    if let Some(c) = self.cx.callee(&target, "from_str", &Vec::new()) {
                        let class = self.class_ref(&target);
                        return format!("{}.{}({})", class, self.name_ref(&c), r);
                    }
                }
                return format!("{}.parse(:{})", atom(r), n);
            }
            "concat" | "join" | "connect" if sig.owner == "Vec" && self.lender(&recv_ty).is_some() => {
                let borrow = self.lender(&recv_ty).unwrap();
                let text = con_name(out) == "String";
                let sep = if name == "concat" { if text { "\"\"".to_string() } else { "[]".to_string() } } else { self.rv(&args[0]) };
                let all = format!("Rust.join_lent({}, {}, :{})", r, sep, borrow);
                return if text || scalar(&payload(out)[0]) { all } else { self.dup_with(&all, out, "deep_dup") };
            }
            "concat" if sig.owner == "Vec" => {
                if con_name(out) == "String" {
                    return format!("{}.join", atom(r));
                }
                let all = format!("{}.flatten(1)", atom(&unwrapped(r, &recv_ty)));
                return if scalar(&payload(out)[0]) { all } else { self.dup_with(&all, out, "deep_dup") };
            }
            "join" | "connect" if con_name(out) == "Vec" => {
                let sep = self.val(&args[0]);
                let all = format!("{}.join_slices({})", atom(&unwrapped(r, &recv_ty)), sep);
                return if scalar(&payload(out)[0]) { all } else { self.dup_with(&all, out, "deep_dup") };
            }
            "or_default" => {
                let v = payload(&recv_ty)[1].clone();
                let d = self.default_of(&v);
                let cell = if wants_ref { "_ref" } else { "" };
                if self.is_noticed(&d, &v) {
                    return format!("{}.or_insert_with{} {{ {} }}", atom(r), cell, d);
                }
                return format!("{}.or_insert{}({})", atom(r), cell, d);
            }
            "unwrap_or_default" | "map_or_default" if !sig.user => {
                let d = self.default_of(out);
                if self.is_noticed(&d, out) {
                    if name == "unwrap_or_default" {
                        return format!("{}.or_default {{ {} }}", atom(r), d);
                    }
                    let f = self.val(&args[0]);
                    let x = free_name("x", &f);
                    return format!("({}).then {{ |{}| {}.{}? ? {}.map(&{}).unwrap : {} }}", r, x, x, if sig.owner == "Option" { "some" } else { "ok" }, x, atom(&f), d);
                }
                return self.with_block(&res.callee, r, args, out);
            }
            "unzip" if sig.owner == "Iter" => {
                let two = payload(out);
                let items = payload(&payload(&recv_ty)[0]);
                let (a, b) = (self.how(&two[0], &items[0], e.line), self.how(&two[1], &items[1], e.line));
                return format!("{}.unzip({}, {})", atom(r), a, b);
            }
            "as_ref" if sig.owner == "Any" && is_con(&strip(&recv_ty), "Iter") => return format!("{}.{}", atom(r), if self.cx.low { "rest_slice" } else { "rest_array" }),
            "borrow" | "borrow_mut" if sig.owner == "Any" => {
                // `Arc<T>: Borrow<T>`, but also `T: Borrow<T>` for whatever T is.
                let (to, mut from, mut r) = (strip(out), strip(&recv_ty), r.to_string());
                while (is_con(&from, "Cow") || is_con(&from, "Rc")) && con_name(&from) != con_name(&to) {
                    let Some(next) = self.cx.deref_step(&from) else { break };
                    r = self.step(r, &from);
                    from = strip(&self.cx.full(&next));
                }
                return r;
            }
            "as_ref" if sig.owner == "Any" => {
                let to = con_name(out);
                // `Cow<str>` and `Rc<str>` lend what is in them.
                let (mut r, mut from) = (r.to_string(), strip(&recv_ty));
                while (is_con(&from, "Cow") || is_con(&from, "Rc")) && con_name(&from) != to {
                    let Some(next) = self.cx.deref_step(&from) else { break };
                    r = self.step(r, &from);
                    from = strip(&self.cx.full(&next));
                }
                return match (core_class(&con_name(&from)).as_str(), core_class(&to).as_str()) {
                    ("String", "Array") => format!("{}.bytes", atom(&r)),
                    ("String", "Rust::Path") => format!("Rust::Path[{}]", r),
                    ("Rust::Path", "String") => format!("{}.s", atom(&r)),
                    _ => r,
                };
            }
            "union" | "intersection" | "difference" | "symmetric_difference" if sig.owner == "HashSet" && (self.asks_size || payload(&recv_ty).len() > 1) => {
                let other = self.rv(&args[0]);
                return format!("{}.{}{}({})", atom(r), name, if self.asks_size { "_iter" } else { "" }, other);
            }
            "hasher" => {
                if self.table(&recv_ty, None, None).is_none() {
                    return self.default_of(&strip(out));
                }
                return format!("{}.hasher", atom(r));
            }
            "hash" => {
                let h = self.val(&args[0]);
                let ht = self.ty(&args[0]);
                return self.hash_into(r, &recv_ty, &h, &ht);
            }
            _ if sig.owner == "Vec" && (name.starts_with("sort") || name.starts_with("select_nth")) && name != "sort_by_cached_key" => {
                if let Some(s) = self.sort(r, &recv_ty, name, args, &res.callee, out) {
                    return s;
                }
            }
            "type_id" => {
                // A bare `dyn Any` is a boxed one: the box has a type of its own.
                let opened = match &recv.kind {
                    ExprKind::Unary(op, b) => op == "*" && !matches!(self.own_ty(b), Ty::Ref(_) | Ty::RefMut(_)),
                    _ => false,
                };
                let inside = (opened || matches!(self.own_ty(recv), Ty::Ref(_) | Ty::RefMut(_))) && rname.starts_with("dyn ");
                let own = match self.cx.exact(&self.cx.types[recv.id]) {
                    Ty::Ref(x) | Ty::RefMut(x) => *x,
                    t => t,
                };
                return if inside { format!("{}.type_id", atom(r)) } else { type_id(&own) };
            }
            "downcast_ref" | "is" | "downcast_mut" | "downcast" => {
                let t = if name == "is" { self.turbofish(e) } else { payload(out)[0].clone() };
                let t = match &t {
                    Ty::Ref(x) | Ty::RefMut(x) if name != "is" && name != "downcast" => *x.clone(),
                    Ty::Con(n, of) if name == "downcast" && (n == "Rc" || n == "Arc") && is_con(&strip(&recv_ty), "Rc") => of[0].clone(),
                    _ => t,
                };
                let how = if name == "is" { "is_type" } else if name == "downcast_mut" && wants_ref || name == "downcast_ref" && self.wants_cell(out) { "downcast_mut_ref" } else { name };
                return format!("{}.{}(\"{}\")", atom(r), how, show(&identity(&t)));
            }
            _ => {}
        }
        if sig.rb.is_empty() && wants_ref {
            let mut c = sig.clone();
            c.rb = format!("$0.{}_ref{}", name, "");
            let mut vals = Vec::new();
            for (i, a) in args.iter().enumerate() {
                if takes_block(&sig, i) && i == args.len() - 1 {
                    let hollow = wants_result(&sig, i) && self.is_procedure(a);
                    self.outlived = outlives(&sig, &out);
                    let (inside, text) = self.block_arg(a, hollow);
                    let list = if vals.is_empty() { String::new() } else { format!("({})", vals.join(", ")) };
                    if inside {
                        vals.push(text);
                        return format!("{}.{}_ref({})", atom(r), name, vals.join(", "));
                    }
                    return format!("{}.{}_ref{}{}", atom(r), name, list, text);
                }
                vals.push(self.kept_val(a));
            }
            let list = if vals.is_empty() { String::new() } else { format!("({})", vals.join(", ")) };
            return format!("{}.{}_ref{}", atom(r), name, list);
        }
        if done && name == "clone_from" {
            let from = self.rv(&args[0]);
            let deque = if con_name(&recv_ty) == "VecDeque" { "_deque" } else { "" };
            return format!("{}.clone_from{}({})", r, deque, from);
        }
        let call = self.with_block(&res.callee, r, args, out);
        if done && con_name(&recv_ty) == "VecDeque" && name.starts_with("retain") {
            return call.replacen(&format!(".tidy.{}", name), &format!(".tidy.{}_deque", name), 1);
        }
        if self.any_drop && sig.owner == "bool" && ["then_some", "ok_or"].contains(&name) {
            let t = self.own_ty(&args[0]);
            if self.needs_drop(&t) {
                self.tidies = true;
                let parts = self.drop_parts(&t).unwrap_or("true".to_string());
                return format!("{}, {})", &call[..call.len() - 1], parts);
            }
        }
        call
    }

    fn turbofish(&mut self, e: &Expr) -> Ty {
        match &e.kind {
            ExprKind::Method(_, _, gens, _) if !gens.is_empty() => self.cx.lower(&gens[0]),
            _ => unit(),
        }
    }

    fn from_iter(&mut self, t: &Ty, from: &Ty) -> Option<Callee> {
        if !self.cx.in_rust(&con_name(t)) {
            return None;
        }
        self.cx.from_iter(t, from)
    }

    // Feeds a value to a Hasher the way #[derive(Hash)] would, call for call. `ht` is the hasher's type.
    fn hash_into(&mut self, s: &str, t: &Ty, h: &str, ht: &Ty) -> String {
        if let Ty::Ref(x) | Ty::RefMut(x) = t {
            // Where somebody takes addresses, a reference to a number is a place.
            let inner = if self.wants_cell(t) { format!("Rust.deref({})", strip_parens(s)) } else { s.to_string() };
            return self.hash_into(&inner, x, h, ht);
        }
        let own = strip(t);
        let n = con_name(&own);
        if self.cx.has_impl(&own, "Hash") {
            if let Some(c) = self.cx.callee(&own, "hash", &vec![Ty::RefMut(Box::new(ht.clone()))]) {
                return format!("{}.{}({})", atom(s), self.name_ref(&c), h);
            }
        }
        let args = payload(&own);
        if is_int(&n) {
            return self.hash_write(h, ht, &n, s);
        }
        match n.as_str() {
            "bool" => return self.hash_write(h, ht, "u8", &format!("({} ? 1 : 0)", atom(s))),
            "char" => return self.hash_write(h, ht, "u32", &format!("{}.ord", atom(s))),
            "str" | "String" => return self.hash_write(h, ht, "str", s),
            "std::OsStr" | "std::OsString" => {
                let lead = self.hash_write(h, ht, "length_prefix", &format!("{}.bytesize", atom(s)));
                return format!("{}; {}", lead, self.hash_write(h, ht, "", &format!("{}.bytes", atom(s))));
            }
            "std::Path" | "std::PathBuf" => {
                let name = self.hash_write(h, ht, "", "name.bytes");
                let bits = self.hash_write(h, ht, "usize", "bits");
                return format!("{}.hash_chunks.then {{ |names, bits| names.each {{ |name| {} }}; {} }}", atom(s), name, bits);
            }
            "()" | "PhantomData" => return "nil".to_string(),
            "Rc" | "Cow" | "Guard" => return self.hash_into(&format!("{}.v", atom(s)), &args[0], h, ht),
            "Ordering" => return self.hash_write(h, ht, "i8", &format!("{}.discr", atom(s))),
            "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo" | "RangeToInclusive" => {
                let mut parts = Vec::new();
                if !n.starts_with("RangeTo") {
                    parts.push(self.hash_into(&format!("{}.start", atom(s)), &args[0], h, ht));
                }
                if n != "RangeFrom" {
                    parts.push(self.hash_into(&format!("{}.end", atom(s)), &args[0], h, ht));
                }
                if n == "RangeInclusive" {
                    parts.push(self.hash_write(h, ht, "u8", &format!("({}.is_a?(Rust::SpentRange) ? 1 : 0)", atom(s))));
                }
                return format!("({})", parts.join("; "));
            }
            "Discriminant" => return self.hash_write(h, ht, "isize", &format!("{}[1]", atom(s))),
            _ => {}
        }
        if n == "tuple" {
            let mut parts = Vec::new();
            for (i, a) in args.iter().enumerate() {
                parts.push(self.hash_into(&format!("{}[{}]", atom(s), i), a, h, ht));
            }
            return parts.join("; ");
        }
        let maps = n == "BTreeMap";
        if maps || ["Vec", "Array", "VecDeque", "LinkedList", "BTreeSet"].contains(&n.as_str()) {
            let lead = self.hash_write(h, ht, "length_prefix", &format!("{}.size", atom(s)));
            let item = con_name(&args[0]);
            if is_int(&item) && (n == "Vec" || n == "Array") {
                // A slice of numbers is written in one go.
                let bytes = format!("{}.flat_map {{ |x| x.to_bytes(:{}) }}", atom(s), item);
                return format!("{}; {}", lead, self.hash_write(h, ht, "", if item == "u8" { s } else { &bytes }));
            }
            let inner = self.hash_into("x", &if maps { tuple(args.clone()) } else { args[0].clone() }, h, ht);
            return format!("{}; {}.each {{ |x| {} }}", lead, atom(s), inner);
        }
        if n == "Option" {
            let inner = self.hash_into("x", &args[0], h, ht);
            let lead = self.hash_write(h, ht, "isize", &format!("{}.discr", atom(s)));
            return format!("{}; {}.map {{ |x| {} }}", lead, atom(s), inner);
        }
        // A type that contains itself takes a function that calls itself.
        let key = show(&own);
        if let Some(i) = self.hashing.iter().position(|(k, _)| *k == key) {
            self.hashing[i].1 = true;
            return format!("hash_{}.({})", i, s);
        }
        let depth = self.hashing.len();
        self.hashing.push((key.clone(), false));
        let mut text = self.hash_fields(s, &own, h, ht);
        if self.hashing[depth].1 {
            let x = format!("x_{}", depth);
            text = format!("(hash_{} = ->({}) {{ {} }}).({})", depth, x, self.hash_fields(&x, &own, h, ht), s);
        }
        self.hashing.truncate(depth);
        text
    }

    fn hash_fields(&mut self, s: &str, own: &Ty, h: &str, ht: &Ty) -> String {
        let n = con_name(own);
        let args = payload(own);
        let mut parts = Vec::new();
        if let Some(d) = self.cx.structs.get(&n).cloned() {
            for f in &d.fields {
                let ft = self.cx.field_ty(&d.generics, &args, &f.ty);
                let ft = self.cx.full(&ft);
                // Ruby's own ranges: `begin` and `end`.
                let part = if is_range(own) { format!("{}.{}", atom(s), if f.name == "start" { "begin" } else { "end" }) } else { format!("{}.instance_variable_get(:@{})", atom(s), ident(&f.name)) };
                parts.push(self.hash_into(&part, &ft, h, ht));
            }
            return format!("({})", parts.join("; "));
        }
        if let Some(d) = self.cx.enums.get(&n).cloned() {
            let class = if self.cx.is_user(&n) { type_name(&n) } else { self.ctor_name(own, "", false) };
            if d.variants.is_empty() {
                return "nil".to_string(); // nobody can have one
            }
            let lead = self.hash_write(h, ht, &crate::consteval::discr_type(&d.repr), &format!("{}.discr", atom(s)));
            let mut arms = Vec::new();
            for v in &d.variants {
                let mut acts = if d.variants.len() > 1 { vec![lead.clone()] } else { Vec::new() };
                for f in &v.fields {
                    let ft = self.cx.field_ty(&d.generics, &args, &f.ty);
                    let ft = self.cx.full(&ft);
                    acts.push(self.hash_into(&format!("{}.instance_variable_get(:@{})", atom(s), ident(&f.name)), &ft, h, ht));
                }
                let variant = if class.is_empty() { v.name.clone() } else { format!("{}::{}", class, type_name(&v.name)) };
                arms.push(format!("in {} then {}", variant, or_nil(acts.join("; "))));
            }
            return format!("(case {}\n{}\nend)", s, arms.join("\n"));
        }
        if n == "*ptr" || n == "NonNull" {
            return format!("{}.write_int({}.addr, :usize)", atom(h), atom(s));
        }
        if n == "ThreadId" {
            return format!("{}.write_int({}.n, :u64)", atom(h), atom(s));
        }
        die(self.line, &format!("cannot hash `{}`", show(own)))
    }

    // One `hasher.write_xyz(x)`.
    fn hash_write(&mut self, h: &str, ht: &Ty, what: &str, x: &str) -> String {
        if con_name(ht) == "DefaultHasher" {
            return match what {
                "" => format!("{}.write({})", atom(h), x),
                "str" => format!("{}.write_str({})", atom(h), x),
                "length_prefix" => format!("{}.write_int({}, :usize)", atom(h), x),
                _ => format!("{}.write_int({}, :{})", atom(h), x, what),
            };
        }
        let name = if what.is_empty() { "write".to_string() } else { format!("write_{}", what) };
        match self.cx.callee(ht, &name, &Vec::new()) {
            Some(c) => format!("{}.{}({})", atom(h), self.name_ref(&c), x),
            None => die(self.line, &format!("cannot hash into `{}`", show(ht))),
        }
    }

    // How a HashMap or HashSet comes to be. With std's RandomState it is a plain Hash or Set; with
    // anybody else's hasher it has to be laid out as std would, because then the order shows.
    fn table(&mut self, t: &Ty, builder: Option<String>, capacity: Option<String>) -> Option<String> {
        let args = payload(t);
        let is_map = con_name(t) == "HashMap";
        let s = args.get(if is_map { 2 } else { 1 })?.clone();
        if con_name(&s) == "std::RandomState" || !self.cx.is_user(&con_name(&s)) {
            return None;
        }
        let builder = builder.unwrap_or_else(|| self.default_of(&s));
        let make = self.cx.callee(&s, "build_hasher", &Vec::new())?;
        let ht = self.cx.project(&s, "Hasher", None).map(|t| self.cx.full(&t))?;
        let body = self.hash_into("k", &args[0], "h", &ht);
        let done = match self.cx.callee(&ht, "finish", &Vec::new()) {
            Some(c) => self.name_ref(&c),
            None => "finish".to_string(),
        };
        let made = if self.cx.sigs[make.sig].rb.is_empty() { format!("s.{}", self.name_ref(&make)) } else { "Rust::DefaultHasher.new(s.k0, s.k1)".to_string() };
        let hash = format!("->(s, k; h) {{ h = {}; {}; h.{} }}", made, body, done);
        let cap = capacity.map(|c| format!(", {}", c)).unwrap_or_default();
        Some(format!("Rust::Hash{}.new({}, {}{})", if is_map { "Table" } else { "TableSet" }, builder, hash, cap))
    }

    // The collector as an argument for public_send: `:to_a`, or `[:unzip, :to_a, :to_set]`.
    // The same as something to pass along. `item` is what will be collected.
    fn how(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        if self.cx.is_user(&con_name(t)) && self.kind(t) == Kind::InPlace {
            // The program's own, which has an `extend` for one item after another.
            if let Some(c) = self.cx.callee(t, "extend", &vec![con1("Option", item.clone())]) {
                return format!("Rust::Filled.new({}) {{ |list, x| list.{}(Some[x]) }}", self.default_of(t), self.name_ref(&c));
            }
        }
        let s = self.collector(t, item, line);
        match s.find('(') {
            Some(at) => format!("[:{}, {}]", &s[..at], &s[at + 1..s.len() - 1]),
            None => format!(":{}", s),
        }
    }

    // Only the likes of `Result<Tokens, E>` use from_iter for what is inside; unzip extends.
    fn how_within(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        if let Some(c) = self.from_iter(t, &con1("Iter", item.clone())) {
            let class = self.class_ref(t);
            return format!("->(all) {{ {}.{}(all) }}", class, self.name_ref(&c));
        }
        self.how(t, item, line)
    }

    fn collector(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        if let Ty::Con(n, args) = t {
            let s = match n.as_str() {
                "Vec" | "VecDeque" | "BinaryHeap" | "Rc" | "BTreeSet" | "BTreeMap" if self.asks_capacity => {
                    let item = if n == "BTreeMap" { tuple(args.clone()) } else if n == "Rc" { payload(&args[0])[0].clone() } else { args[0].clone() };
                    let (size, align) = self.bytes_of(&item);
                    let how = match n.as_str() {
                        "BinaryHeap" => "to_heap_of",
                        "Rc" => "to_rc_of",
                        "BTreeSet" => "to_btree_set_of",
                        "BTreeMap" => "to_btree_map_of",
                        _ => "to_vec",
                    };
                    return format!("{}({}, {})", how, size, align);
                }
                "Vec" | "VecDeque" | "LinkedList" => "to_a",
                "HashMap" | "HashSet" => match self.table(t, None, None) {
                    Some(new) => return format!("fill({})", new),
                    None if self.asks_capacity => if n == "HashMap" { "to_hash_map" } else { "to_hash_set" },
                    None => if n == "HashMap" { "to_h" } else { "to_set" },
                },
                "BTreeMap" | "BTreeSet" if self.loud_order && self.has_loud_order(&args[0]) => {
                    self.trees = true;
                    let item = if n == "BTreeMap" { tuple(args.clone()) } else { args[0].clone() };
                    let (size, _) = self.bytes_of(&item);
                    let name = if n == "BTreeMap" { "to_btree_map_by" } else { "to_btree_set_by" };
                    return format!("{}({}, {}, {})", name, size, self.cx.is_copy(&item), !self.has_cells(&item));
                }
                "BTreeMap" => "to_btree_map",
                "BTreeSet" => "to_btree_set",
                "BinaryHeap" => "to_heap",
                "String" => "to_string",
                "Rc" => "to_rc",
                "()" => "to_unit",
                "tuple" => {
                    let parts: Vec<String> = args.iter().zip(payload(item)).map(|(a, x)| self.how(a, &x, line)).collect();
                    return format!("unzip({})", parts.join(", "));
                }
                "Result" => return format!("try_collect(Ok, {})", self.how_within(&args[0], &payload(item)[0], line)),
                "Option" => return format!("try_collect(Some, {})", self.how_within(&args[0], &payload(item)[0], line)),
                _ => die(line, &format!("cannot collect into `{}`", show(t))),
            };
            return s.to_string();
        }
        die(line, "cannot tell what to collect into; add an annotation")
    }
}

// Iterators over hash tables are plain arrays here, but std does not vouch for their length.
// `self = self.arg(x)`, which Ruby allows for anything but self.
fn replaces_self(body: &Block) -> bool {
    let is_self = |e: &Expr| matches!(&e.kind, ExprKind::Path(p) if p.segs.len() == 1 && p.segs[0] == "self");
    let mut found = false;
    walk_block(body, &mut |e| match &e.kind {
        ExprKind::Assign(_, to, _) if is_self(to) => found = true,
        ExprKind::Ref(true, of) if is_self(of) => found = true, // `mem::replace(&mut self, ..)`
        _ => {}
    });
    found
}

// A field, a parameter: nothing here says which iterator that is.
fn has_no_source(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Ref(_, x) | ExprKind::Unary(_, x) => has_no_source(x),
        ExprKind::Path(_) | ExprKind::Field(_, _) => true,
        _ => false,
    }
}

// What std calls the iterators that its collections make.
// A function, or some of them in an Option, an array or the like: these are Copy if all in them is.
fn carries_code(t: &Ty) -> bool {
    match t {
        Ty::Fn(_, _) => true,
        Ty::Con(n, args) => ["Option", "Result", "tuple", "Array"].contains(&n.as_str()) && args.iter().any(carries_code),
        _ => false,
    }
}

// From what a method takes as `self` to the object that has the method: `Rc<Self>` is one step away.
fn inside_of(recv: &Option<Ty>) -> String {
    let mut steps = 0;
    let mut t = match recv {
        Some(t) => peel(t),
        None => return ".v".to_string(),
    };
    loop {
        t = match &t {
            Ty::Ref(x) | Ty::RefMut(x) => peel(x),
            Ty::Con(n, args) if n == "Rc" => {
                steps += 1;
                peel(&args[0])
            }
            _ => return ".v".repeat(steps.max(1)),
        };
    }
}

fn iter_name(owner: &str, name: &str, item: &Ty) -> Option<&'static str> {
    Some(match (owner, name) {
        ("Vec" | "Array", "iter" | "iter_mut" | "into_iter") => match item {
            Ty::Ref(_) => "Iter",
            Ty::RefMut(_) => "IterMut",
            _ => "IntoIter",
        },
        ("Vec", "drain") => "Drain",
        ("Option", "iter") => "option Iter",
        ("Option", "into_iter") if !matches!(item, Ty::Ref(_) | Ty::RefMut(_)) => "option IntoIter",
        ("str", "chars") => "Chars",
        ("str", "bytes") => "Bytes",
        ("str", "char_indices") => "CharIndices",
        ("BTreeMap" | "HashMap", "iter" | "keys" | "values" | "into_iter" | "range") | ("HashSet", "iter" | "into_iter") => "[]",
        ("BTreeSet", "iter") => "Iter",
        ("iter", "once") => "Once",
        ("iter", "empty") => "Empty",
        _ => return None,
    })
}

fn hint_of(owner: &str, name: &str) -> Option<&'static str> {
    let counted = ["iter", "iter_mut", "into_iter", "keys", "values", "values_mut", "into_keys", "into_values", "drain"];
    match owner {
        "HashMap" | "HashSet" if counted.contains(&name) => Some("(true)"),
        _ => None,
    }
}

// The Result inside a Poll or an Option.
fn result_in(t: &Ty) -> Option<Vec<Ty>> {
    match t {
        Ty::Con(n, args) if n == "Result" => Some(args.clone()),
        Ty::Con(n, args) if n == "Poll" || n == "Option" => result_in(&args[0]),
        _ => None,
    }
}

fn wrap_err(t: &Ty, err: &str) -> String {
    match t {
        Ty::Con(n, args) if n == "Poll" => format!("Rust::Poll::Ready[{}]", wrap_err(&args[0], err)),
        Ty::Con(n, args) if n == "Option" => format!("Some[{}]", wrap_err(&args[0], err)),
        _ => err.to_string(),
    }
}

// Might a closure given to this library function be called after that has returned?
fn outlives(sig: &Sig, out: &Ty) -> bool {
    ["Iter", "JoinHandle", "Lazy"].contains(&con_name(out).as_str()) || sig.name.starts_with("spawn")
}

// A closure in last place becomes a block, unless the template says where it goes.
fn takes_block(sig: &Sig, i: usize) -> bool {
    is_fn(&sig.params[i]) && !sig.rb.contains(&format!("${}", i + 1))
}

// Does this library function do anything with what the closure returns?
fn wants_result(sig: &Sig, i: usize) -> bool {
    let gives = |t: &Ty| matches!(t, Ty::Fn(_, r) if **r != unit());
    let bounds = sig.bounds.iter().find(|b| con(&b.name) == sig.params[i] || Ty::Param(b.name.clone()) == sig.params[i]);
    gives(&sig.params[i]) || bounds.map(|b| b.bounds.iter().any(gives)).unwrap_or(false)
}

// `format!("a{}", 5)` is `format!("a5")` before rustc ever counts characters.
fn folded(pieces: &[Piece]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut lit = String::new();
    for p in pieces {
        lit.push_str(&p.lit);
        match &p.arg {
            Some(Expr { kind: ExprKind::Str(s), .. }) if p.spec.is_empty() => lit.push_str(s),
            Some(Expr { kind: ExprKind::Int(n, _), .. }) if p.spec.is_empty() && fits_anywhere(n) => lit.push_str(n),
            Some(_) => out.push(Piece { lit: std::mem::take(&mut lit), ..p.clone() }),
            None => {}
        }
    }
    if !lit.is_empty() {
        out.push(Piece { lit, arg: None, spec: String::new(), spec_args: Vec::new() });
    }
    out
}

fn is_closure(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Closure(_, _, _))
}

fn is_fn(t: &Ty) -> bool {
    match t {
        Ty::Fn(_, _) => true,
        // Closure parameters are written `F: Fn(..)` in the library file.
        Ty::Param(n) => n == "F" || n == "G",
        _ => false,
    }
}

// The integers that describe a float type.
pub fn float_limit(single: bool, name: &str) -> &'static str {
    let (f32s, f64s) = match name {
        "RADIX" => ("2", "2"),
        "MANTISSA_DIGITS" => ("24", "53"),
        "DIGITS" => ("6", "15"),
        "MIN_EXP" => ("-125", "-1021"),
        "MAX_EXP" => ("128", "1024"),
        "MIN_10_EXP" => ("-37", "-307"),
        "MAX_10_EXP" => ("38", "308"),
        _ => ("", ""),
    };
    if single { f32s } else { f64s }
}

pub fn float_const(single: bool, name: &str) -> &'static str {
    match name {
        "MAX" => if single { "3.4028234663852886e38" } else { "Float::MAX" },
        "MIN" => if single { "-3.4028234663852886e38" } else { "-Float::MAX" },
        "EPSILON" => if single { "1.1920928955078125e-7" } else { "Float::EPSILON" },
        "MIN_POSITIVE" => if single { "1.1754943508222875e-38" } else { "Float::MIN" },
        "INFINITY" => "Float::INFINITY",
        "NEG_INFINITY" => "-Float::INFINITY",
        "NAN" => "Float::NAN",
        "PI" => "Math::PI",
        "E" => "Math::E",
        "TAU" => "(2.0 * Math::PI)",
        "FRAC_PI_2" => "(Math::PI / 2.0)",
        "FRAC_PI_3" => "1.0471975511965979",
        "FRAC_PI_4" => "(Math::PI / 4.0)",
        "FRAC_PI_6" => "0.5235987755982989",
        "FRAC_PI_8" => "(Math::PI / 8.0)",
        "SQRT_2" => "Math.sqrt(2.0)",
        "FRAC_1_SQRT_2" => "0.7071067811865476",
        "FRAC_1_PI" => "0.3183098861837907",
        "FRAC_2_PI" => "0.6366197723675814",
        "FRAC_2_SQRT_PI" => "1.1283791670955126",
        "GOLDEN_RATIO" => "1.618033988749895",
        "EULER_GAMMA" => "0.5772156649015329",
        "LN_2" => "0.6931471805599453",
        "LN_10" => "2.302585092994046",
        "LOG2_E" => "1.4426950408889634",
        "LOG10_E" => "0.4342944819032518",
        "LOG2_10" => "3.321928094887362",
        "LOG10_2" => "0.3010299956639812",
        _ => "",
    }
}

// A simple argument makes for simpler Ruby: evaluating it early does no harm, and a literal
// rules out the awkward cases some integer methods have to check for.
fn with_literal(sig: &Sig, arg: &str) -> String {
    let known = sig.owner == "Int" && is_digits(arg) && arg.len() < 3 && arg != "0";
    match sig.name.as_str() {
        "then_some" if is_digits(arg) => "($0 ? Some[$1] : None)",
        "pow" if known => "($0 ** $1).$S",
        "rem_euclid" | "wrapping_rem_euclid" if known => "($0 % $1)",
        "div_euclid" if known => "$0.div($1)",
        _ => &sig.rb,
    }
    .to_string()
}

// Ruby is fussier about underscores, and takes a leading zero for octal.
// What is left of a number in a type that is too small for it.
fn wrapped(v: u128, n: &str) -> String {
    let bits = int_bits(n);
    let v = if bits < 128 { v & ((1 << bits) - 1) } else { v };
    if is_signed(n) && v >> (bits - 1) == 1 { format!("-{}", if bits < 128 { (1 << bits) - v } else { (!v).wrapping_add(1) }) } else { v.to_string() }
}

// A literal that is the same number in every integer type, or is too long to look at.
fn fits_anywhere(text: &str) -> bool {
    is_digits(text) && (text.len() < 3 || text.len() == 3 && text <= "127")
}

fn ruby_number(text: &str) -> String {
    let odd = text.contains("__") || text.contains("_.") || text.contains("_e") || text.contains("e_") || text.contains("._");
    let s = if odd || text[1..].starts_with("b_") || text[1..].starts_with("x_") || text[1..].starts_with("o_") { text.replace("_", "") } else { text.to_string() };
    let plain = s.trim_start_matches(|c| c == '0' || c == '_');
    if s.starts_with('0') && plain.starts_with(|c: char| c.is_ascii_digit()) {
        plain.to_string()
    } else if s.len() > 1 && (plain.is_empty() || (plain.starts_with(['.', 'e']) && s.starts_with("00"))) {
        format!("0{}", plain)
    } else {
        s
    }
}

// `{:x}` and its like show a negative number's bits.
fn radix_view(s: &str, t: &str, spec: &str) -> String {
    if is_int(t) && is_signed(t) && ["x", "X", "b", "o", "x?", "X?"].iter().any(|k| spec.ends_with(k)) {
        return format!("{}.as_u{}", atom(s), &t[1..]);
    }
    s.to_string()
}

fn strip_ref(t: &Ty) -> Ty {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
        other => other.clone(),
    }
}

// "$C([], $1)" -> "[]"
fn in_turn(first: &str, then: String) -> String {
    if first.is_empty() { then } else { format!("({}{})", first, then) }
}

// How a template treats the order its arguments are written in.
#[derive(Clone, Copy, PartialEq)]
pub enum Order {
    Plain,
    Swapped, // the other way round, but each of them once
    Inside,  // in a block, whose own variables may have the same names
    Loose,   // more than once, not at all, or only sometimes
}

fn template_order(sig: &Sig) -> Order {
    let rb = &sig.rb;
    if rb.is_empty() || rb.starts_with(['=', '?']) || rb.starts_with("$C") || rb.starts_with("$H") {
        return Order::Plain;
    }
    let mut seen: Vec<usize> = Vec::new();
    for part in rb.split(['$', '%']).skip(1) {
        if let Some(k) = part.chars().next().and_then(|c| c.to_digit(10)) {
            seen.push(k as usize);
        }
    }
    let first = if sig.self_kind == SelfKind::Static { 1 } else { 0 };
    let last = sig.params.iter().filter(|t| !is_fn(t)).count();
    let once = (first..last + 1).all(|k| seen.iter().filter(|x| **x == k).count() == 1);
    if rb.contains("{ |") && last > 0 {
        return Order::Inside;
    }
    if !once || rb.contains("? %") {
        return Order::Loose;
    }
    if (1..seen.len()).any(|i| seen[i] < seen[i - 1]) { Order::Swapped } else { Order::Plain }
}

fn split_capacity(rb: &str) -> (String, String) {
    let inner = &rb[3..rb.len() - 1];
    let at = inner.rfind(", $1").unwrap();
    (inner[..at].to_string(), inner[at..].to_string())
}

// `Rc<RefCell<L>>` and `Rc<RefCell<dyn Listener>>`: the L and the `dyn Listener`.
fn cell_of_object(have: &Ty, want: &Ty) -> Option<(Ty, Ty)> {
    let (Ty::Con(n, a), Ty::Con(m, b)) = (peel(have), peel(want)) else { return None };
    if n != m || a.is_empty() || b.is_empty() {
        return None;
    }
    if n == "Rc" {
        return cell_of_object(&a[0], &b[0]);
    }
    let (x, y) = (peel(&a[0]), peel(&b[0]));
    let turns = ["RefCell", "Mutex", "RwLock"].contains(&n.as_str()) && con_name(&y).starts_with("dyn ") && !con_name(&x).starts_with("dyn ") && !matches!(y, Ty::Ref(_) | Ty::RefMut(_));
    if turns { Some((x, y)) } else { None }
}

// The two lambdas of a reference to a variable. The variable may be called `new` itself.
pub fn get_and_set(name: &str) -> String {
    let new = if name.contains("new") { "now" } else { "new" };
    format!("-> {{ {} }}, ->({}) {{ {} = {} }}", name, new, name, new)
}

// What a map with keys of type `key` finds something borrowed from one by.
fn as_key(s: &str, have: &Ty, key: &Ty) -> Option<String> {
    let have = con_name(have);
    match con_name(key).as_str() {
        "Rc" if have != "Rc" => Some(format!("Rust::Rc.new({})", s)),
        "Cow" if have != "Cow" => Some(format!("Rust::Cow::Borrowed[{}]", s)),
        _ => None,
    }
}

// What a reference or a Box leads to.
fn behind(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => Some(*x.clone()),
        Ty::Con(n, args) if n == "Box" => Some(args[0].clone()),
        _ => None,
    }
}

// A list of `Cow<[T]>` or `Rc<[T]>` as one of lists.
fn unwrapped(list: &str, t: &Ty) -> String {
    let inside = payload(t).first().map(|x| con_name(&strip(x))).unwrap_or_default();
    if inside == "Cow" || inside == "Rc" { format!("{}.map(&:v)", atom(list)) } else { list.to_string() }
}

fn first_then(before: &str, call: String) -> String {
    if before.is_empty() { call } else { format!("({}{})", before, call) }
}

// `call` gets the closure as `&f`, and nothing is left of what it owns afterwards.
fn using(closure: &str, call: &str) -> String {
    let at = call.rfind("&f").unwrap();
    let f = free_name("f", &format!("{} {}", &call[..at], &call[at + 2..]));
    format!("Rust.using({}) {{ |{}| {}&{}{} }}", closure, f, &call[..at], f, &call[at + 2..])
}

fn has_slice(t: &Ty) -> bool {
    match t {
        Ty::Ref(x) => is_slice(x) || has_slice(x),
        Ty::Con(_, args) => args.iter().any(has_slice),
        _ => false,
    }
}

fn instruction_in(body: &Block) -> Option<String> {
    let mut found = None;
    walk_block(body, &mut |e| {
        if let ExprKind::Path(p) = &e.kind {
            if p.canon.len() > 2 && p.canon[0] == "arch" {
                found = Some(p.canon[p.canon.len() - 1].clone());
            }
        }
    });
    found
}

fn has_str(t: &Ty) -> bool {
    match t {
        Ty::Ref(x) => is_mark(x, "str") || has_str(x),
        Ty::Con(_, args) => args.iter().any(has_str),
        _ => false,
    }
}

// Is the `$1` at `i` of a template all there is between two commas or brackets?
fn stands_alone(t: &[char], i: usize) -> bool {
    let before: Vec<char> = t[..i].iter().rev().filter(|c| **c != ' ').take(2).copied().collect();
    let after = t[i + 2..].iter().find(|c| **c != ' ');
    let opens = match before.as_slice() {
        [] => true,
        ['=', other, ..] => !"=<>!".contains(*other),
        [c, ..] => "([{|,:;".contains(*c),
    };
    opens && after.is_none_or(|c| ")]},;\"".contains(*c))
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

// How many references are around something.
fn layers(t: &Ty) -> usize {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => 1 + layers(x),
        _ => 0,
    }
}

// A path to a field, as `part` wants it.
fn path_text(mut path: Vec<String>) -> String {
    if path.len() == 1 { path.remove(0) } else { format!("[{}]", path.join(", ")) }
}

// The TypeId of a type that is not told apart from all others is only good for what is no such type.
fn type_id(t: &Ty) -> String {
    let doubt = match unclear(t, false) {
        Some(what) => format!(", \"{}\"", what),
        None => String::new(),
    };
    format!("Rust::TypeId.new(\"{}\"{})", show(&identity(t)), doubt)
}
