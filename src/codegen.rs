// The function-at-a-time half of code generation: checked Rust in, Ruby text out.
mod survey;
mod blocks;
mod drops;
pub(crate) mod patterns;
mod values;
mod assign;
mod ops;
mod text;
mod closures;
mod calls;
mod methods;
mod compares;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::bounds::calm;
use crate::cuts::Cut;
use crate::leaks::Leak;
use crate::bounds::{covers, type_span, Known, Span};
use crate::facts::FORMATS;
use crate::findings::{Findings, ELSEWHERE};
use crate::infer::*;
use crate::memory::{c_kind, unbox, Seen};
use crate::library::{is_lib, is_lib_line, is_plain, makers};
use crate::loud::Loud;
use crate::names::*;
use crate::options::last_call;
use crate::parser::int_value;
use crate::places::{call_at, clone_place, own_place, plain, Sites};
use crate::typename::{full_name, is_vague, unclear, unknown, with_nevers, with_paths};
use crate::program::{ConstJob, Instance, TypeUse, VTable};

use survey::*;
use blocks::*;
use drops::*;
pub use patterns::*;
use values::*;
pub use values::behind;
pub use assign::*;
pub use ops::*;
use text::*;
use closures::*;
pub use calls::*;
use methods::*;
use crate::unicode::in_name;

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

// Whose arrays, for `find_cuts`.
enum Body<'a> {
    Of(&'a FnDef),
    Closure(&'a Expr),
}

#[derive(Default)]
pub struct Gen {
    pub cx: Cx,
    own_types: RefCell<HashMap<usize, Ty>>, // what `own_ty` has said since `types_of` bodies had been inferred
    types_of: Cell<usize>,
    pub release: bool, // compiled with --unchecked
    pub lines: bool, // and with -g: every call says where it is
    pub unchecked: bool, // what that comes to in the crate at hand
    in_crate: bool, // is that one of the program's dependencies?
    pub known: Known, // see src/bounds.rs
    pub lent: HashSet<usize>, // arguments that need no copy, see src/copies.rs
    pub keepers: HashMap<usize, bool>,
    pub takers: HashMap<String, bool>, // is every method of the program by this name one that takes its `self`?
    pub readers: HashMap<usize, bool>,
    pub changed: Vec<usize>, // variables that were assigned to so far
    pub aborts: bool, // compiled with -C panic=abort
    pub changed_by_calls: HashSet<String>, // see ast::Program
    written: HashSet<usize>, // expressions that something is changed through: if one goes through a Deref or Index of the program's, that is deref_mut or index_mut
    writing: bool,           // the step being generated is one of them
    borrowed_key: Option<(usize, String, String)>, // an argument that looks like the map's keys, the map, how they look like it
    ahead: Vec<String>,          // what a format string needs done before it
    settled: Vec<(usize, String)>, // format arguments that are in a variable by now
    pub test: bool,
    pub asked: bool, // there is an allocator that wants to see everything: see src/heap.rs
    noisy: HashSet<String>, // types whose own Display or Debug prints something itself, or may panic
    brittle: HashSet<String>, // types whose own Display or Debug may panic by accident, with a line half printed
    spawns: bool, // there are other threads
    interrupts: bool, // some Display or Debug prints, or panics on purpose: what is printed goes piece by piece, too
    streams: bool, // some formatting may fail or be watched, so `write!` has to go piece by piece
    fails: bool,   // the program makes a fmt::Error somewhere
    sinks: bool,   // the program has its own fmt::Write
    pub instances: Vec<Instance>,
    pub by_key: HashMap<String, usize>,
    pub only_one: HashSet<usize>, // functions of impls that no other impl can be taken for, see tell_twins
    pub on_cells: Vec<(usize, String, String)>, // methods for `&i32` as a place: which, the class of a bare number, such a place for one
    pub queue: Vec<usize>,
    pub type_uses: Vec<TypeUse>,
    pub use_at: HashMap<String, usize>, // where in there a type is
    pub by_closure: HashMap<String, (String, usize)>, // type arguments that name closures or kinds of iterators: the same without, and how many they name
    pub vtables: Vec<VTable>,
    pub vtable_keys: HashMap<String, usize>,
    pub trait_sigs: HashMap<String, Vec<usize>>,
    pub heads: Vec<String>, // by signature: see runtime_methods
    pub rnames: HashMap<String, Vec<usize>>,
    pub unnamed: HashMap<String, (usize, String, bool, bool)>, // see `tell_apart`: how many of these get names of their own, and what they share
    pub clashes: HashSet<String>,
    pub iterators: HashSet<String>, // the types of the program's own that are one
    comparing: usize, // one more than the number of the call of `eq` for two iterators that is being written, if their items are of two types
    pub eq_by_ref: bool, // the program compares some `&T` with something in a way of its own
    pub for_refs: HashMap<String, Vec<(&'static str, Ty)>>, // by type: which of what Ruby asks for by name a `&` or a Box of it has instead, see `is_lent`
    pub doubled: HashSet<String>, // traits that another one has twice as a supertrait, for different types
    pub core_traits: HashSet<String>,
    pub members: HashSet<String>, // every method and field name in the program
    pub split: HashSet<String>,
    pub places: HashMap<usize, (usize, usize)>,
    pub starts: HashMap<usize, (usize, usize)>,
    pub const_blocks: HashSet<usize>,
    pub async_bodies: HashMap<(usize, usize), (usize, usize)>,
    pub polls: bool, // the program polls futures itself, and may do so too often
    pub sites: Sites,
    destructors: bool, // the program has a Drop of its own
    pub tracked: bool, // in a #[track_caller] function, panics come from where the call was
    pub def_at: (usize, usize), // where the function being generated is
    quiet_ids: (usize, usize), // see `FnDef::quiet`
    pub def_sig: usize,
    pub numbered: usize, // the last function whose closures have got their numbers
    pub passed: HashMap<usize, usize>, // functions given to something generic over them, by expression: see note_passed
    pub dyn_fns: bool, // see `Program`
    pub dares: bool, // see there
    pub items: HashSet<usize>, // functions in variables of their very own type: see note_items
    pub def_std: String, // or where in the real std, if it is std's and says so
    pub c_main: String, // how to call main, if it is one for C
    pub reports: HashMap<String, String>, // Termination::report, if main or a test returns something unusual
    pub used_types: HashSet<String>,
    pub foreign: HashSet<String>, // see Program: written out only if used
    pub globals: HashSet<String>,
    pub recursive: bool,
    moves_about: bool, // see `staying`
    pub asks_capacity: bool,
    pub empties: bool, // an empty list may be one that has room
    pub huge: bool,  // the program has ways to come by numbers no collection has room for
    pub templates: HashMap<String, Order>, // see template_order
    pub modest: bool, // what the next `with_capacity` asks for is nothing special
    offered: Vec<usize>, // arguments to keep a hold of until the call has succeeded
    held: Vec<String>, // the variables they are in
    risky: HashSet<String>, // the program's functions that may panic, and "calm f" for all
    iters: HashMap<String, Expr>, // variables that hold iterators, and what made those
    pub numbers: bool, // zips, so that iterators which only seem to have numbers have to say so
    splices: bool, // the program notices when a Splice asks for its items
    leaks: bool,   // what is lent may never come back: `mem::forget(v.drain(..))`
    pub whole_place: bool, // the place itself is wanted of the `Index` that comes next
    pub loud_order: bool, // some comparison does more than compare
    loud_orders: HashSet<String>,
    pub odd_order: bool, // some order may not say `Equal` of one and the same value, or does more than compare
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
    pub boxes: HashMap<String, Vec<Seen>>, // see box_seen
    pub casts_refs: bool,
    borrowing: bool, // a library method is about to be called on a place, which leaves Boxes where they are
    pub lending: bool, // a place is only wanted as a cell
    pub fn_count: usize,
    given: HashMap<String, usize>, // closures in variables that were moved, or copied, and by which expression
    own_order: HashSet<String>, // types with an Ord or PartialOrd of their own, not made from the other
    own_operators: HashSet<String>, // types that say what `<`, `<=`, `>` or `>=` mean themselves
    own_max: HashSet<String>,   // types with a `max`, `min` or `clamp` that is not made from `<`
    own_clone_from: HashSet<String>,
    own_clones: HashSet<String>, // what has a Clone that is not derived, in a Box or by itself
    boxes_clone: bool, // is there an `impl Clone for Box<dyn Tr>`?
    own_ne: HashSet<String>,    // types that say what `!=` means themselves
    one_order: HashSet<String>, // types where one of the two uses the other
    keeps: bool, // some closure lives on with something from outside, and may have to have its own
    pub stateful: bool, // some closure has variables of its own that change
    outside: usize, // how many scopes there are around the closure we are in
    pub reused: bool, // a closure is used after it was given away
    shared_enums: RefCell<HashSet<String>>, // types copied without a copy being made
    pub for_objects: HashSet<String>, // traits with something compiled for their trait objects: see `boxed`
    pub long_labels: RefCell<HashMap<String, usize>>, // those cut short, by what they would be
    pub labels: RefCell<HashMap<String, Vec<String>>>, // the type arguments that were given each name
    poked: HashSet<String>,                 // types changed from the inside
    pub changed_enums: HashSet<String>,     // the same for what no copy may share: see `shares_clones`
    looked_in: String,                      // where the fields are of what a pattern is about to look at, if that has a name
    parent: Option<(Vec<String>, bool)>,    // the enums around a part of a pattern whose clones may be one, and whether there is one and right around it
    pub clones_code: bool, // something that may hold a closure is cloned
    pub tables: bool, // some map or set has a hasher that is not std's, and so another class
    pub tidies: bool, // some call throws away things to drop, and needs runtime/drops.rb
    pub sorts: bool, // some sort needs runtime/sort.rb
    asks_size: bool, // size_hint, or anything else that shows it
    pub const_deps: Vec<String>,
    pub const_done: HashMap<String, String>, // what each constant is called
    pub const_names: HashSet<String>,
    pub class_names: HashSet<String>, // of the program's types, in Ruby
    pub const_queue: Vec<ConstJob>,
    pub const_text: HashMap<String, (String, Vec<String>)>,
    pub unsure_consts: HashSet<String>, // those that may stop for some types
    pub const_classes: HashMap<String, String>, // of those that are objects of the program's own
    pub type_names: HashMap<String, String>, // constants in Rust::T
    pub type_defs: Vec<String>,
    pub type_queue: Vec<Ty>,
    pub found: Findings,
    pub complete: bool, // and need not be compiled again
    fn_items: bool, // see `fn_item`
    same_fns: HashMap<String, usize>,
    compared_types: HashMap<String, Ty>,
    zips: bool, // somebody could count how often `zip` asks its left side
    pub trusted: HashSet<String>, // types that an Rc need not ask whether they equal themselves, see `trust`
    pub output: String,
    pub wants_low: bool, // this does something only programs with `cx.low` can
    pub says_names: bool, // it has something that prints the name of a type with `{:?}`
    pub wants_fine: usize, // the same for `types::is_fine`
    pub statics: HashSet<String>,
    glue: usize,
    cloner: usize, // the same for `deep_dup` and `bit_dup`
    copier: usize,
    iterer: usize, // `iterated`: see iter_glue
    // What an iterator of the program's does its own way, by the type, that nobody in Ruby would find out; and who calls it.
    unseen_ways: HashMap<String, Vec<(String, String)>>,
    std_args: HashSet<usize>, // what is handed to a function: no `impl Iterator` comes of that
    pub own_iters: bool, // the program has iterators of its own
    pub own_ways: bool, // some iterator of the program's has a `fold` of its own, or another of WAYS
    pub owning_iters: bool, // some iterator is given a closure that may own something
    asks_error: bool, // some error's real type matters
    pub any_drop: bool, // something in this program notices when it is dropped
    counts: bool,   // reference counts are observable
    pub tracks: bool,   // there is anything at all to drop: guards count too
    drop_memo: HashMap<String, bool>,
    found_inside: RefCell<HashMap<String, bool>>, // answers of `inside`
    only_test_with: usize, // a constant in a pattern
    ends: HashSet<usize>, // see `ends_here`
    closure_body: usize, // of the closure that was begun last: what is made for that ends with it, in every edition
    anew: String, // what `Gen::anew` says of the list that is made next
    kept: String, // what `hold` has written that ends with keeping something: `(tmp = x)`
    unseen: Vec<Leak>, // what rustc takes for empty although it may not be, see src/leaks.rs
    cuts: Vec<Cut>, // the arrays that patterns take apart in this function or closure, see `find_cuts`
    cut_temps: HashMap<usize, String>, // the temporaries among them, for the expressions that they are of
    whole: HashSet<usize>, // the places that are assigned to while what they had is still there
    seen_at: HashSet<usize>, // and somebody has the address
    empty: HashSet<usize>, // and those from which it has gone, or may have: see `Renewed`
    leaving: HashSet<(usize, usize)>, // where it does, and what
    behind: HashSet<(usize, usize)>, // where it does and nothing comes
    vacated: HashSet<usize>, // those of these expressions that have seen to it
    cut_from: usize, // which has its variables in the scopes from this one on
    pub in_const: Option<Rc<Block>>, // what is compiled now, if that is no function
    pub single: RefCell<(usize, HashMap<usize, usize>)>, // the same for `is_last_use`
    pub owners: HashSet<usize>, // variables that have their value to themselves, by their pattern
    pub looks: RefCell<(usize, HashSet<usize>)>, // for which function this was found out, see `only_looked_at`
    pub formatted: HashSet<String>, // what has been formatted as what, see `formats_as`
    listed: Option<(String, String)>, // the last `list.iter.map { .. }`, and `list.map { .. }`
    loud: HashSet<String>, // functions that may borrow a RefCell
    scopes: Vec<Scope>,
    taken: HashSet<String>,
    // Variables that a `let` fills and its scope drops, whether or not the `let` got that far. So nothing else may be left in
    // them: no other variable has such a name, nor one from a pattern that is only tried, which may bind it and fail.
    dropped: HashSet<String>,
    copied_code: HashSet<String>, // variables with a closure that is Copy
    dropping: Vec<String>, // the same, one after the other, where destructors can panic
    let_from: usize, // where in there the `let` at hand begins
    drops_it: bool, // the variable being declared is one
    trying: bool,   // in a pattern that need not fit
    unique: bool,
    hashing: Vec<(String, bool)>, // the types being hashed, and whether they turned up inside themselves
    prologue: Vec<String>, // bindings a pattern cannot express, run before the arm
    takes: Vec<String>,    // fields a pattern moved out of, cleared before the arm
    fresh: bool, // what the pattern being generated takes apart was made for it, see `is_made`
    keep_whole: bool,
    lasting: HashSet<String>, // temporaries that live as long as a variable
    open_tail: bool, // see open_block
    only_tests: HashSet<usize>, // the patterns of `matches!`: nothing can be moved out by those
    only_read: HashSet<usize>,  // variables of patterns, see `note_read`
    only_test: bool, // while one of those is written
    in_matches: bool, // in `matches!(..)`, where nothing comes after the test
    chained: bool, // in `if let .. && ..`, where what a pattern took may be given up again
    extended: HashMap<usize, usize>, // see extend_temps; and which scope they belong to, `FOREVER` for none
    temps: Vec<String>, // temporaries to drop at the end of the current statement
    quiet: bool,        // nothing in this statement can run into a RefCell borrow
    elide: bool,
    standing: usize,    // the expression that is a statement: nobody waits for its value
    live: bool, // the next `*p` is about to be changed
    flat: bool, // whoever gets the next format_args! only wants the text
    saw_return: bool,
    pub self_name: String,
    rets: Vec<Ty>,
    loops: Vec<LoopCtx>,
    temp_count: usize,
    ends_clean: bool,
    used: Vec<String>,
    waiting: Option<(usize, String)>, // an argument, and the variable its receiver is in until then
    steady: HashSet<String>, // the texts of places that can be looked at twice
    outlived: bool, // the next block given to a call may be called after that has returned
    pub line: usize, // for error messages
    under_ref: bool, // inside a `&pattern`, whose target cannot change meanwhile
    shapes: HashMap<String, String>, // see drop_parts
    same_names: bool, // alternatives of one pattern bind the same variables
}

// More variables than this in one function, and YJIT may end the process on ARM where it compiles a call of that function: it cannot
// reach over more than 511 of them and what the caller and the function itself have on Ruby's stack, up to 126 values each.
const MANY: usize = 240;
pub(crate) const FOREVER: usize = usize::MAX; // where in `scopes` something is that nobody drops

// The same with a line in it that keeps YJIT away (`Rust.wide` in the runtime), and one in each closure or loop inside that is as large.
fn widened(text: &str) -> String {
    let never = format!("Rust.wide({}) unless self", vec!["0"; 127].join(", "));
    // (In a body that carries its `ensure` itself, all lines are indented.)
    let (start, body) = match text.strip_prefix("ensure!") {
        Some(rest) => ("ensure!", rest),
        None => ("", text),
    };
    let lines: Vec<&str> = body.split('\n').collect();
    let mut out = Vec::new();
    if count_names(&lines) > MANY {
        out.push(format!("{}{}", " ".repeat(indentation(lines[0])), never));
    }
    for (i, line) in lines.iter().enumerate() {
        out.push(line.to_string());
        let seen = plain(line);
        if !(seen.ends_with('{') || seen.ends_with('|') || seen.ends_with(" do")) {
            continue;
        }
        let depth = indentation(line);
        let size = lines[i + 1..].iter().take_while(|l| l.is_empty() || indentation(l) > depth).count();
        if count_names(&lines[i + 1..i + 1 + size]) > MANY {
            out.push(format!("{}{}", " ".repeat(depth + 2), never));
        }
    }
    format!("{}{}", start, out.join("\n"))
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

// How many variables these lines may have: all words that are not methods, constants or the like. That is more than there are.
fn count_names(lines: &[&str]) -> usize {
    let mut names = HashSet::new();
    for line in lines {
        let mut from = None;
        let mut before = ' ';
        for (i, c) in line.char_indices().chain([(line.len(), ' ')]) {
            let inside = c == '_' || c.is_ascii_alphanumeric();
            if inside && from.is_none() && (c == '_' || c.is_ascii_lowercase()) && !(before == '_' || before.is_ascii_alphanumeric()) && !".:@$".contains(before) {
                from = Some(i);
            } else if let (false, Some(start)) = (inside, from) {
                names.insert(&line[start..i]);
                from = None;
            }
            before = c;
        }
    }
    names.len()
}

// Do these two mention the same functions and types, in the same order?
fn same_names(a: &str, b: &str) -> bool {
    let names = |s: &str| s.split(['\u{1}', '\u{3}']).skip(1).map(|x| x.split('\u{2}').next().unwrap_or_default().to_string()).collect::<Vec<String>>();
    names(a) == names(b)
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

const BORROWS: [&str; 6] = ["borrow", "borrow_mut", "try_borrow", "try_borrow_mut", "with_borrow", "with_borrow_mut"];

fn is_empty(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Block(b) if b.stmts.is_empty() && b.tail.as_ref().is_none_or(|x| is_empty(x)))
}

impl Gen {
    // ---- functions ----

    pub fn reset(&mut self) {
        self.scopes = vec![Scope::default()];
        self.known = Known::default();
        self.changed.clear();
        self.lent.clear();
        self.owners.clear();
        self.taken = HashSet::new();
        self.dropped = HashSet::new();
        self.dropping.clear();
        self.copied_code.clear();
        self.let_from = 0;
        self.prologue = Vec::new();
        self.takes = Vec::new();
        self.cuts.clear();
        self.unseen.clear();
        self.cut_temps.clear();
        self.whole.clear();
        self.seen_at.clear();
        self.empty.clear();
        self.leaving.clear();
        self.behind.clear();
        self.vacated.clear();
        self.in_const = None;
        self.ends.clear();
        self.fn_count += 1;
        self.temps = Vec::new();
        self.operands.clear();
        self.lasting.clear();
        self.iters.clear();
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
        if c.sig == self.iterer {
            return self.iter_text(&c.self_ty, id);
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
            if self.asked {
                crate::heap::check(&self.cx, c, b, self.test);
            }
        }
        let sig = self.cx.sigs[c.sig].clone();
        self.reset();
        self.unique = f.has_closure || f.is_async;
        if let Some(b) = &f.body {
            self.note_shot(c, b);
        }
        self.tracked = self.is_tracked(c.sig);
        self.def_at = (f.line, f.col);
        self.quiet_ids = f.quiet;
        self.def_sig = c.sig;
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
        self.find_cuts(Body::Of(&f));
        if self.uses_me(c) {
            self.self_name = "me".to_string();
            params.push("me".to_string());
            self.taken.insert("me".to_string());
            let t = self.cx.self_param(c);
            if self.needs_drop(&t) {
                self.on_exit("me", &t);
            }
        } else if self.may_take_place(c) {
            self.self_name = "me".to_string();
            self.taken.insert("me".to_string());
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
            } else if f.self_is_mut && (self.kind(&t) == Kind::Value || f.body.as_ref().is_some_and(replaces_self)) || self.is_placed(&t) {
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
        let mut rest = String::new();
        if let Some(p) = &f.rest {
            let name = self.param(p, &mut lines);
            lines.insert(0, format!("{} = Rust::VaList.new({}_all)", name, name));
            rest = format!("*{}_all", name);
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
        if f.keeps_panics && !body.is_empty() {
            // (Nothing in here is dropped before that.)
            lines.push(format!("begin\n{}\nrescue *Rust::PANICS\n  Rust.no_unwind($!)\nend", indent(&body)));
        } else if !body.is_empty() {
            lines.push(body);
        }
        let mut text = self.close_scope(lines.join("\n"), !f.is_async);
        self.check_vacated(f.line);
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
                let t = match (&p.pat.kind, self.cx.exact(&self.cx.types[p.pat.id])) {
                    (PatKind::Bind(_, _, RefKind::Ref | RefKind::Mut, _), Ty::Ref(t) | Ty::RefMut(t)) => *t,
                    (_, t) => t,
                };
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
            let inner = self.sites.closure_mark("{closure#0}", 0, 0);
            text = format!("Rust::Future{}.new(-> {{{}\n{}\n}}{})", site, inner, indent(&text), unused);
        }
        let prefix = if f.self_kind == SelfKind::Static && !sig.owner.is_empty() { "self." } else { "" };
        if self.may_take_place(c) {
            params.push("me = self".to_string());
        }
        params.extend(Some(rest).filter(|r| !r.is_empty()));
        let mut list = if params.is_empty() { String::new() } else { format!("({})", params.join(", ")) };
        let tracked = self.is_tracked(c.sig);
        list.push_str(&self.def_mark(c.sig, &f, tracked));
        if text.is_empty() {
            return format!("def {}\u{1}{}\u{2}{}\nend", prefix, id, list);
        }
        if self.taken.len() + self.temp_count > MANY {
            text = widened(&text);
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
        if self.types_of.get() != self.cx.inferred {
            self.own_types.borrow_mut().clear();
            self.types_of.set(self.cx.inferred);
        }
        if let Some(t) = self.own_types.borrow().get(&e.id) {
            return t.clone();
        }
        let t = self.cx.full(&self.cx.types[e.id]);
        self.own_types.borrow_mut().insert(e.id, t.clone());
        t
    }

    // Is that `()`?
    pub fn gives_unit(&self, e: &Expr) -> bool {
        match self.cx.root(&self.cx.types[e.id]) {
            Ty::Con(n, args) if args.is_empty() => n == "()",
            Ty::Ref(_) | Ty::RefMut(_) => false,
            _ => is_unit(&self.own_ty(e)),
        }
    }

    // The same for something that is written to: see `replaceable`.
    pub fn place_ty(&self, e: &Expr) -> Ty {
        self.cx.lent(&self.cx.types[e.id])
    }

    // A closure or function known to give nothing back.
    fn is_procedure(&self, f: &Expr) -> bool {
        match (&f.kind, strip(&self.cx.shallow(&self.cx.types[f.id]))) {
            (ExprKind::Closure(_, body, _), Ty::Fn(_, r)) => self.is_hollow(body) || !matches!(&body.kind, ExprKind::Match(_, _) | ExprKind::If(_, _, _) | ExprKind::Block(_)) && is_unit(&self.cx.shallow(&r)),
            (_, Ty::Fn(_, r)) => is_unit(&self.cx.shallow(&r)),
            _ => false,
        }
    }

    // Has no value, by the look of it, though in Ruby it will have one.
    fn is_hollow(&self, e: &Expr) -> bool {
        if self.cx.expr_diverges(e) || !self.gives_unit(e) {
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
            ExprKind::If(c, b, els) => match els {
                None => true,
                Some(y) => self.is_hollow_block(b) || self.is_hollow(y) || has_let(c) && b.stmts.is_empty() && b.tail.is_none(),
            },
            ExprKind::Match(_, arms) => arms.iter().any(|a| self.is_hollow(&a.body) || is_empty(&a.body) && !matches!(a.pat.kind, PatKind::Wild)),
            _ => false,
        }
    }

    fn is_hollow_block(&self, b: &Block) -> bool {
        match &b.tail {
            // `{ let a = 1; {} }`: nothing is written for the last part.
            Some(x) => self.is_hollow(x) || !b.stmts.is_empty() && is_empty(x),
            None => !b.stmts.is_empty() && !self.cx.diverges(b),
        }
    }

    // Only a Debug that somebody wrote can end in a newline.
    fn debugs_plainly(&self, t: &Ty) -> bool {
        let t = strip(t);
        let n = con_name(&t);
        if is_guard(&n) || ["Rc", "Cow", "Lazy"].contains(&n.as_str()) {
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
        if self.cx.is_value(t) { Kind::Value } else { Kind::InPlace }
    }

    // Can it change behind a shared reference, without a heap block in between?
    fn shifts(&self, t: &Ty) -> bool {
        let parts = |x: &Ty| match x {
            Ty::Con(n, args) if n != "Rc" && n != "Vec" && n != "LocalKey" => [args.clone(), self.cx.field_types(x)].concat(),
            _ => Vec::new(),
        };
        self.remembered("shifts", t, &|| self.leads_to(t, &parts, &|x| matches!(x, Ty::Con(n, _) if self.cx.is_cell(n))))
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
        let known = self.found.is_known(&key);
        self.shared_enums.borrow_mut().insert(key);
        known
    }

    // A `#[derive(Clone)] enum` of numbers, texts, lists and the like: cloning a value that nobody changes from the inside gives that
    // value itself. Whoever takes it apart and wants to keep a part asks whether it has been cloned (`shared?`), and then copies that.
    // Only for what `clone` does nothing else with: no Rc to count, no Cell to keep apart, no `impl Clone`.
    pub fn shares_clones(&mut self, name: &str) -> bool {
        if self.cx.low || !self.cx.is_user(name) || !self.cx.enums.get(name).is_some_and(|e| e.generics.is_empty() && e.variants.iter().any(|v| !v.fields.is_empty())) {
            return false;
        }
        let t = Ty::Con(name.to_string(), Vec::new());
        if self.cx.is_copy(&t) || self.needs_drop(&t) {
            return false;
        }
        const PLAIN: [&str; 14] = ["Vec", "VecDeque", "Array", "Option", "Result", "Box", "tuple", "String", "str", "HashMap", "BTreeMap", "HashSet", "BTreeSet", "()"];
        let fine = |x: &Ty| match x {
            Ty::Con(n, _) if self.cx.is_user(n) => self.cx.derives(n, "Clone") && !self.cx.has_impl(x, "Clone"),
            Ty::Con(n, _) => is_int(n) || is_float(n) || ["bool", "char"].contains(&n.as_str()) || PLAIN.contains(&n.as_str()),
            Ty::Ref(x) => matches!(&**x, Ty::Con(n, _) if n == "str"),
            _ => false,
        };
        let parts = |x: &Ty| if let Ty::Con(_, args) = x { [self.cx.field_types(x), args.clone()].concat() } else { Vec::new() };
        self.remembered("shares clones", &t, &|| !self.leads_to(&t, &parts, &|x| !fine(x)))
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

    pub fn binds_mut(&self, p: &Pat) -> bool {
        p.has(&|x| matches!(x.kind, PatKind::Bind(_, _, _, _)) && self.cx.ref_binds.get(&x.id) == Some(&RefKind::Mut))
    }

    // Does something that is kept: what it asks is not only asked for the function being written.
    pub fn for_all<T, F: FnOnce(&mut Gen) -> T>(&mut self, f: F) -> T {
        let at = self.found.move_to(ELSEWHERE);
        let out = f(self);
        self.found.move_to(at);
        out
    }

    // What only shows once all of the program has been seen. Is everything known that is wanted?
    fn is_settled(&mut self) -> bool {
        if (self.stateful || self.keeps) && self.clones_code {
            self.found.want("closures".to_string());
        }
        if self.any_drop && self.reused {
            self.found.want("copied closures".to_string());
        }
        if self.compares_fns() {
            self.found.want("functions".to_string());
        }
        for k in self.poked.iter().filter(|k| self.shared_enums.borrow().contains(*k)) {
            self.found.want(k.clone());
        }
        self.found.is_complete()
    }

    // Writes the functions again that went by a wrong answer. False if that is not enough, and the whole program has to
    // be compiled again: something else asked, too, or one of them now needs other functions, types or constants than
    // before. So what comes out is what compiling it all again would have made.
    pub fn mend(&mut self) -> bool {
        while !self.is_settled() {
            let again = self.found.learn();
            if self.wants_low && !self.cx.low || again.last() == Some(&ELSEWHERE) || again.len() * 2 > self.instances.len() {
                return false;
            }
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

    // Is there something in this type, itself included, that is `wanted`? Looks no further where `on` says no.
    // Lists as nested types mention the same parts over and over, so each is looked at once.
    fn inside(&self, question: &str, t: &Ty, on: &dyn Fn(&Ty) -> bool, wanted: &dyn Fn(&Ty) -> bool) -> bool {
        let on = |x: &Ty| matches!(peel(x), Ty::Con(_, _)) && on(x);
        self.remembered(question, t, &|| self.leads_to(t, &|x| if on(x) { [self.cx.field_types(x), payload(x)].concat() } else { Vec::new() }, &|x| on(x) && wanted(x)))
    }

    // The answer to this question about this type: worked out once, so two questions must not have the same name.
    fn remembered(&self, question: &str, t: &Ty, find: &dyn Fn() -> bool) -> bool {
        let key = format!("{} {}", question, show(t));
        if let Some(known) = self.found_inside.borrow().get(&key) {
            return *known;
        }
        let found = find();
        self.found_inside.borrow_mut().insert(key, found);
        found
    }

    // Is something `wanted` in this type, or is it that itself? `parts` says where to look further.
    fn leads_to(&self, t: &Ty, parts: &dyn Fn(&Ty) -> Vec<Ty>, wanted: &dyn Fn(&Ty) -> bool) -> bool {
        let mut seen: HashSet<String> = HashSet::new();
        let mut todo = vec![t.clone()];
        while let Some(x) = todo.pop() {
            // (Some types go on for ever.)
            if seen.len() > 5000 || !seen.insert(show(&x)) {
                continue;
            }
            if wanted(&x) {
                return true;
            }
            todo.extend(parts(&x));
        }
        false
    }

    // What a value of this type has in it, whether by itself or behind references.
    fn insides(&self, t: &Ty) -> Vec<Ty> {
        payload(t).iter().chain(&self.cx.field_types(t)).map(|x| strip(x)).collect()
    }

    // ---- expressions ----

    pub fn expr(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        let standing = self.standing == e.id;
        let at = self.enter_site(e);
        let s = self.plain_expr(e);
        let s = self.leave_site(at, s);
        let leaves = match &e.kind {
            ExprKind::Path(_) | ExprKind::Method(_, _, _, _) | ExprKind::Field(_, _) | ExprKind::Str(_) => false, // most of them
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
            ExprKind::Path(p) => {
                let s = self.path(e, p);
                if self.given.get(&s).is_some_and(|by| *by != e.id) {
                    self.clones_code = true;
                    self.reused = true;
                }
                s
            }
            ExprKind::Method(recv, name, _, args) => self.method(e, recv, name, args, elide),
            ExprKind::Str(s) => format!("\"{}\"", escape(s)),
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
                if self.found.is_known("tails") && is_dyn(&strip(&self.own_ty(e))) && self.cx.is_user(&con_name(&t)) {
                    return format!("Rust.tail({}, :@{})", strip_parens(&s), ident(name));
                }
                self.read_field(&s, name, &t)
            }
            ExprKind::Binary(op, a, b) => self.binary(e, op, a, b),
            ExprKind::Ref(is_mut, inner) => if let Some(s) = self.linked(inner).or_else(|| self.linked_behind(inner, *is_mut)) {
                s
            } else if *is_mut && matches!(inner.kind, ExprKind::Closure(_, _, _)) && matches!(self.cx.expect.get(&e.id), Some(Ty::RefMut(f)) if matches!(**f, Ty::Fn(_, _))) {
                format!("Rust::Cell.temp({})", self.hold(inner)) // nobody can put another there, through a `&mut dyn FnMut()`
            } else if *is_mut {
                self.mutref(inner)
            } else if self.is_placed(&self.own_ty(inner)) {
                format!("{}.cell", self.place(inner, false))
            } else {
                // Somebody may want to see the guard itself, and not only what it guards.
                let seen = is_guard(&con_name(&self.own_ty(inner))) && self.cx.expect.get(&e.id).is_none_or(|t| is_guard(&con_name(&strip(&self.cx.full(t)))));
                let quiet = self.quiet;
                self.quiet = quiet && !seen;
                let s = self.hold(inner);
                self.quiet = quiet;
                if self.cx.low { self.with_a_place(inner, s) } else { s }
            },
            ExprKind::Call(f, args) => self.call(e, f, args),
            ExprKind::Int(text, _) => match con_name(&self.ty(e)).as_str() {
                "f64" => format!("{}.0", text.trim_end_matches('_')),
                // `0xffff_ffff_i32`, where somebody allowed that, is what its bits say.
                n if text.len() > 2 && is_int(n) && wrapped(int_value(text), n) != int_value(text).to_string() => wrapped(int_value(text), n),
                _ => ruby_number(text),
            },
            ExprKind::Float(text) => {
                let text = ruby_number(text.trim_end_matches("f32").trim_end_matches("f64"));
                let s = if text.contains('.') { text.clone() } else { text.replace("e", ".0e") };
                if con_name(&self.ty(e)) != "f32" {
                    return s;
                }
                // Straight to 24 bits: by way of a double it could round twice.
                let digits = text.replace("_", "");
                let (once, twice) = (digits.parse::<f32>().unwrap(), digits.parse::<f64>().unwrap() as f32);
                if once == twice { format!("{}.f32", s) } else { format!("{:?}.f32", once as f64) }
            }
            ExprKind::Char(c) => char_lit(*c),
            ExprKind::Bool(b) => b.to_string(),
            ExprKind::Unary(op, inner) => self.unary(e, op, inner),
            ExprKind::Assign(op, a, b) => {
                let s = self.assignment(e, op, a, b);
                self.assigned_to(a);
                s
            }
            ExprKind::Index(base, i) => self.index_expr(e, base, i),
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
                let taken = std::mem::take(&mut self.takes);
                let depth = self.scopes.len() - 1;
                let had = self.scopes[depth].drops.clone();
                let test = if spread(p).iter().any(|p| self.binds_cell(p)) {
                    let (s, cell) = self.subject_cell(inner);
                    self.test_cell(&s, p, &cell)
                } else {
                    let s = self.subject(inner, p);
                    let outer = std::mem::replace(&mut self.only_test, self.only_tests.contains(&e.id));
                    let test = self.test_item(inner, &s, p);
                    self.only_test = outer;
                    self.takes_whole(inner, &s, p);
                    test
                };
                let test = if self.chained || self.in_matches { self.opened(test, p) } else { test };
                let mut acts = std::mem::replace(&mut self.prologue, before);
                let takes = std::mem::replace(&mut self.takes, taken);
                if self.chained && !self.in_matches {
                    // What it took is its own from here on, whatever becomes of the rest of the condition.
                    acts.extend(takes);
                    let own: Vec<String> = self.scopes[depth].drops.iter().filter(|d| !had.contains(d) && self.scopes[depth].names.iter().any(|n| n.ruby == **d)).cloned().collect();
                    if !own.is_empty() {
                        acts.push("true".to_string());
                        return format!("({} ? ({}) : ({} = nil))", test, acts.join("; "), own.join(" = "));
                    }
                } else {
                    self.takes.extend(takes);
                }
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
                if self.any_drop && self.const_blocks.contains(&e.id) {
                    self.extend_temps(e);
                }
                let s = self.open_block(b);
                if s.starts_with("begin\n") && s.matches("\nbegin").count() == 0 && s.ends_with("\nend") && s.contains("\nensure\n") {
                    return s;
                }
                format!("begin\n{}\nend", indent(&s))
            }
            ExprKind::Labeled(label, b) => {
                self.loops.push(LoopCtx { label: label.clone(), throwing: false, shares: false });
                let mark = self.temps.len();
                let had = self.lasting.clone();
                let s = self.open_block(b);
                self.loops.pop();
                let s = format!("catch(:{}) do\n{}\nend", label, indent(&s));
                // What outlives a block of Ruby has to be there before it.
                let mut lasting: Vec<&String> = self.lasting.difference(&had).collect();
                lasting.sort();
                let late: Vec<String> = self.temps[mark..].iter().chain(lasting).map(|t| format!("{} = nil", t)).collect();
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
                let outer = self.find_cuts(Body::Closure(e));
                let body = self.block_body(b);
                let body = self.close_scope(body, false);
                (self.cuts, self.unseen, self.cut_from) = outer;
                let body = self.polled_unit(b, body);
                self.loops = loops;
                self.rets.pop();
                // (Where the future of an async closure begins and ends is for `own_captures` to know.)
                let body = if *takes == Takes::Params { format!("\u{5}{}\u{6}", body) } else { body };
                let from = self.places.get(&e.id).copied();
                let code = format!("Rust::Future{}.new(-> {})", self.future_site(from), self.closure_braces(e, "", &body));
                self.lends = false;
                if *takes != Takes::Params {
                    let taken = self.takes_along(e);
                    return self.own_captures(code, mark, 0, depth, *takes == Takes::All, false, taken);
                }
                // The arguments go along even if nothing in there mentions them.
                let from = self.outside;
                let mut types: HashMap<String, Ty> = HashMap::new();
                walk(e, &mut |x| if let ExprKind::Path(p) = &x.kind {
                    types.extend(self.variable(p).map(|n| (n, self.own_ty(x))));
                });
                let mut names: Vec<String> = Vec::new();
                for n in self.used[mark..].iter().chain(&self.scopes[from].drops) {
                    if !names.contains(n) {
                        names.push(n.clone());
                    }
                }
                let taken = names.into_iter().map(|n| Taken::whole(&n, types.remove(&n).unwrap_or(unit()))).collect();
                self.own_captures(code, mark, from, depth, true, false, taken)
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
                        if layers(&have) > 1 {
                            // `(&mut pinned).await`: down to the one reference that `poll` takes.
                            let s = self.coerce(s, &have, &mut_to(own));
                            return format!("Rust.await({}, true)", s);
                        } else if layers(&have) == 0 && self.uses_me(&c) {
                            return format!("Rust.await(Rust::Cell.new({}))", s); // an enum, whose `poll` wants the place where it is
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
                let cond = if let ExprKind::Let(p, _) = &c.kind { self.opened(cond, p) } else { cond };
                self.learn(c, e);
                let mut lead = std::mem::take(&mut self.prologue);
                lead.extend(std::mem::take(&mut self.takes));
                // Nothing but waiting for another thread, which gets nowhere while this one runs.
                if b.stmts.is_empty() && b.tail.is_none() && [".load(", ".compare_exchange", ".swap("].iter().any(|look| cond.contains(look)) {
                    lead.push("::Thread.pass".to_string());
                }
                // What `while let` looked at lives until the end of each pass.
                let done = self.drop_condition(c, mark, 0);
                let depth = self.scopes.len() - 1;
                self.raise_temps(c, true);
                let per_pass = std::mem::take(&mut self.scopes[depth].drops);
                let mut s = self.loop_text(label, &format!("while {}", cond), b, &lead, &per_pass);
                self.back_to(known);
                self.scopes.pop();
                done.into_iter().for_each(|d| s.push_str(&format!("\n{}", d)));
                s
            }
            ExprKind::Loop(label, b) => {
                self.enter_loop(e);
                self.loop_text(label, "while true", b, &Vec::new(), &Vec::new())
            }
            ExprKind::For(label, p, it, b) => {
                let told = self.range_told(it, true);
                self.enter_loop(e);
                let known = self.mark();
                let mark = self.temps.len();
                let mut s = self.for_expr(label, p, it, b, told);
                self.back_to(known);
                // Whatever the head needed ends with the loop, wherever that stands.
                self.operands.extend(self.temps[mark..].iter().cloned());
                self.drop_temps(mark).into_iter().for_each(|d| s.push_str(&format!("\n{}", d)));
                s
            }
            ExprKind::Break(label, v) => {
                let v = match v {
                    Some(x) => jump_value(self.val(x)),
                    None => String::new(),
                };
                let v = self.way_out(e.id, &v);
                self.jump(label, "break", &v)
            }
            ExprKind::Continue(label) => {
                let v = self.way_out(e.id, "");
                self.jump(label, "next", &v)
            }
            ExprKind::Return(v) => {
                let v = match v {
                    Some(x) => jump_value(self.val(x)),
                    None => String::new(),
                };
                self.saw_return = true;
                format!("return {}", self.way_out(e.id, &v)).trim_end().to_string()
            }
            ExprKind::Closure(params, body, is_move) => self.lambda(e, params, body, *is_move),
            ExprKind::Tuple(items) => {
                if items.is_empty() { "nil".to_string() } else { format!("Tuple[{}]", self.vals(items).join(", ")) }
            }
            ExprKind::Array(items, _) => format!("[{}]", self.vals(items).join(", ")),
            ExprKind::Repeat(x, n, _) if matches!(&n.kind, ExprKind::Path(p) if p.segs[0] == "_") => {
                let len = con_name(&payload(&self.own_ty(e))[1]);
                let Some(len) = len.strip_prefix('#') else { die(e.line, "nothing says how long this array is") };
                let n = Expr { id: n.id, line: n.line, kind: ExprKind::Int(len.to_string(), String::new()) };
                self.expr(&Expr { id: e.id, line: e.line, kind: ExprKind::Repeat(x.clone(), Box::new(n), false) })
            }
            // `[LIST; 3]` makes a new one each time.
            ExprKind::Repeat(x, n, false) if matches!(&x.kind, ExprKind::Path(p) if self.variable(p).is_none()) && self.cx.has_drop_glue(&self.own_ty(x), 0) => {
                let (n, x) = (self.rv(n), (self.val(x), matches!(&x.kind, ExprKind::Path(p) if self.is_const(p))));
                if n == "0" && !x.1 { format!("(Rust.drop({}); [])", x.0) } else { format!("Array.new({}) {{ {} }}", n, x.0) }
            }
            ExprKind::Repeat(x, n, false) if self.const_blocks.contains(&x.id) => format!("Array.new({}) {{ {} }}", self.rv(n), self.val(x)),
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
                if is_unit(&t) && (!is_digits(&n) || n.len() > 7) {
                    return in_turn(&first, format!("Rust.units({})", n));
                }
                let object = match &t {
                    Ty::Con(name, _) => !is_int(name) && !is_float(name) && !["bool", "char", "()"].contains(&name.as_str()),
                    _ => false,
                };
                if object {
                    let how = self.dup_block_at(&t, "alloc/src/vec/spec_extend_with.rs:39:44");
                    if !self.needs_drop(&t) {
                        return in_turn(&first, format!("Rust.repeat({}, {}){}", v, n, how));
                    }
                    self.tidies = true;
                    let parts = self.drop_parts(&t).unwrap_or("true".to_string());
                    return in_turn(&first, format!("Rust.repeat({}, {}, {}){}", v, n, parts, how));
                }
                in_turn(&first, format!("Array.new({}, {})", n, v))
            }
            ExprKind::Struct(p, fields, base) => self.struct_expr(e, p, fields, base),
            ExprKind::Format(pieces) => format!("\"{}\"", self.interp(pieces)),
            ExprKind::Macro(name, args) => self.macro_call(e, name, args),
        }
    }

    fn struct_expr(&mut self, e: &Expr, p: &Path, fields: &Vec<FieldInit>, base: &Option<Box<Expr>>) -> String {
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
        // `P { a: x?, ..make() }`: without an a, nothing is made.
        let busy = busy || base.as_ref().is_some_and(|b| {
            let matters = !self.is_place(b) && (self.destructors && self.needs_drop(&t) || self.disturbs(b) || self.is_loud_body(b));
            matters && values.iter().any(|v| may_quit(v, &self.risky))
        });
        // `P { n: h.tick(), ..*h.at(1) }`, or `P { n: { p = q; 1 }, ..p }`
        let busy = busy || base.as_ref().is_some_and(|b| self.is_place(b) && values.iter().any(|v| self.disturbs(v) || !self.simple_place(b) && (self.reads(v) || self.is_loud_body(v))));
        let (mut values, mut texts) = (values, texts);
        let last = base.as_ref().filter(|b| busy && !self.is_place(b) && self.needs_drop(&t));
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
                    let given = if busy { std::mem::take(&mut parts) } else { Vec::new() };
                    for (i, d) in rest {
                        let name = ident(&d.name);
                        let old = self.read_field(&base, &d.name, &t); // a method may have the same name
                        parts.push(format!("{}: {}", name, self.copied(&old, &whole[i])));
                    }
                    if base != from {
                        from = format!("({} = {})", base, from);
                    }
                    if busy {
                        from = format!("Rust.with({}, {{ {} }})", from, parts.join(", "));
                        parts = given;
                    }
                }
            }
            return if busy { format!("Rust.with_last({{ {} }}, {})", parts.join(", "), from) } else { format!("Rust.with({}, {{ {} }})", from, parts.join(", ")).replace("{  }", "{}") };
        }
        if let Some(b) = base {
            let how = if moved { "with_moved" } else { "with" };
            let from = if moved { let from = self.hold(b); self.noted(b, from) } else { self.expr(b) };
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

    fn index_expr(&mut self, e: &Expr, base: &Expr, i: &Expr) -> String {
        let place = std::mem::replace(&mut self.whole_place, false);
        if let (Some(c), true) = (self.cx.calls.get(&e.id).cloned(), self.written.contains(&e.id)) {
            let c = self.cx.close(&c);
            let it = self.own_ty(i);
            if self.cx.sigs[c.sig].user && self.cx.callee(&c.self_ty, "index_mut", &vec![it]).is_some() {
                let r = self.index_mut(e, base, i);
                let t = self.place_ty(e);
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
            if self.found.is_known("str") {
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
        if self.cx.low && n != "VecDeque" && self.written.contains(&e.id) && self.kind(&self.own_ty(e)) == Kind::InPlace {
            // `words[2][0] = 1` or `&mut pairs[2]`, where words and pairs are something else to somebody else.
            return format!("{}.live_at({})", atom(&s), strip_parens(&k));
        }
        if n != "VecDeque" && self.is_there(base, i) {
            return format!("{}[{}]", atom(&s), strip_parens(&k));
        }
        format!("{}.{}({})", atom(&s), if n == "VecDeque" { "pick" } else { "fetch" }, k)
    }

    fn unary(&mut self, e: &Expr, op: &str, inner: &Expr) -> String {
        if op == "*" {
            if self.is_boxed(inner) {
                let s = self.hold(inner);
                return self.unhoused(s, e);
            }
            let live = std::mem::replace(&mut self.live, false) || self.cx.low && self.written.contains(&e.id) && is_mark(&self.exact_ty(inner), "*ptr");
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

    // What has to be dropped if a condition does not hold: its temporaries, and in `if let Some(x) = make() && ready()` the x.
    fn drop_condition(&mut self, cond: &Expr, mark: usize, owned: usize) -> Vec<String> {
        if !matches!(cond.kind, ExprKind::Binary(_, _, _)) || !has_let(cond) {
            return self.drop_temps(mark);
        }
        self.temps.truncate(mark);
        let all = self.scopes[self.scopes.len() - 1].drops[owned..].to_vec();
        all.iter().rev().flat_map(|d| self.drop_temp(d)).collect()
    }

    // The temporaries of a condition belong to what is around the `if` or `while`, should the condition itself panic. Do
    // they end with the scope in there all the same (`stay`)?
    fn raise_temps(&mut self, cond: &Expr, stay: bool) {
        let depth = self.scopes.len() - 1;
        // Operands wait before there is a branch whose end could drop them.
        let order = std::mem::take(&mut self.scopes[depth].drops);
        let (operands, all): (Vec<String>, Vec<String>) = order.iter().cloned().partition(|d| self.operands.contains(d));
        let from = self.scopes[depth - 1].drops.len();
        self.scopes[depth - 1].drops.extend(operands);
        let (mine, made): (Vec<String>, Vec<String>) = all.iter().cloned().partition(|d| self.scopes[depth].names.iter().any(|n| n.ruby == *d));
        self.scopes[depth].drops = if stay { all.clone() } else { mine };
        let chain = matches!(cond.kind, ExprKind::Binary(_, _, _)) && has_let(cond);
        // (Those that are gone by the end of this matter only if the condition panics: then they were the last ones made.)
        self.operands.extend(made.iter().filter(|d| stay || !self.temps.contains(d)).cloned());
        self.scopes[depth - 1].drops.extend(if chain { all } else { made });
        self.scopes[depth - 1].drops[from..].sort_by_key(|d| order.iter().position(|x| x == d));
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
        let mut head = head.to_string();
        if let Some(scope) = self.scopes.last_mut().filter(|s| !s.places.is_empty() && head.ends_with('|')) {
            // Each pass of a `for` has a variable of its own, and that a place of its own, whatever else is called like it.
            scope.places.dedup();
            head = format!("{}; {}|", &head[..head.len() - 1], scope.places.join(", "));
        }
        let text = format!("{}\n{}\nend", head, indent(&body));
        let stop = format!("throw :{}", label);
        let thrown = !label.is_empty() && ["\n", ",", " ", ";"].iter().any(|c| text.contains(&format!("{}{}", stop, c)));
        if thrown {
            // What is first assigned in a block of Ruby's stays in there, and what the head made has to be dropped out here.
            let made: String = head.match_indices("(tmp_").filter_map(|(i, _)| head[i + 1..].split_once(" = ")).filter(|(n, _)| is_word(n)).map(|(n, _)| format!("{} = nil\n", n)).collect();
            return format!("{}catch(:{}) do\n{}\nend", made, label, indent(&text));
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
            ExprKind::Method(from, name, _, args) if name == "filter" && !owned && !self.cx.low && !self.own_ways && !self.is_own_method(it) => match (&args[0].kind, &p.kind) {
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
        let direct = if owned || picked.is_some() || self.cx.low { None } else { self.direct_loop(it, &s, &param) };
        let head = direct.unwrap_or_else(|| format!("{}.each do |{}|", atom(&s), param));
        let text = self.loop_text(label, &head, b, &lines, &drops);
        self.scopes.pop();
        format!("{}{}", text, after)
    }

    // `for x in list.iter().rev()`, `for (i, x) in list.iter().enumerate()` and `for (x, y) in list.iter().zip(&other)` need no iterator.
    fn direct_loop(&self, it: &Expr, s: &str, param: &str) -> Option<String> {
        let ExprKind::Method(from, name, _, args) = &it.kind else { return None };
        let is_list = |x: &Expr| ["Vec", "Array"].contains(&con_name(&strip(&self.own_ty(x))).as_str());
        // `list.iter()` of a list
        let items = |x: &Expr| matches!(&x.kind, ExprKind::Method(list, name, _, args) if name == "iter" && args.is_empty() && is_list(list) && !self.is_own_method(x));
        if self.is_own_method(it) || !items(from) {
            return None;
        }
        let two = param.split_once(", ").filter(|(first, _)| is_word(first));
        match name.as_str() {
            "rev" => Some(format!("{}.reverse_each do |{}|", s.strip_suffix(".iter.rev")?, param)),
            "enumerate" => {
                let (i, x) = two?;
                Some(format!("{}.each_with_index do |{}, {}|", s.strip_suffix(".iter.enumerate")?, x, i))
            }
            "zip" => {
                let (list, other) = s.strip_suffix(')')?.split_once(".iter.zip(")?;
                let other = if items(&args[0]) { other.strip_suffix(".iter")? } else if is_list(&args[0]) && matches!(self.own_ty(&args[0]), Ty::Ref(_)) { other.strip_suffix(".iter").unwrap_or(other) } else { return None };
                // (Not cut in the middle of something: neither of the two has another call in it.)
                let plain = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || "_@.".contains(c));
                if !plain(list) || !plain(other) || !param.contains(", ") || param.contains('*') {
                    return None;
                }
                Some(format!("Rust.side_by_side({}, {}) do |{}|", list, other, param))
            }
            _ => None,
        }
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
            if self.is_placed(&x) && ["Vec", "Array", "VecDeque", "Option", "Result"].contains(&n.as_str()) {
                return format!("{}.iter_mut_ref", atom(&s));
            }
        }
        if self.cx.is_user(&n) || is_dyn(&own) || is_guard(&n) || ["Option", "Result", "Rc", "Receiver", "BinaryHeap"].contains(&n.as_str()) || self.needs_drop(t) {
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

}

// `self = self.arg(x)`, which Ruby allows for anything but self.
fn replaces_self(body: &Block) -> bool {
    let is_self = |e: &Expr| matches!(&e.kind, ExprKind::Path(p) if p.is_self());
    let mut found = false;
    walk_block(body, &mut |e| match &e.kind {
        ExprKind::Assign(_, to, _) if is_self(to) => found = true,
        ExprKind::Ref(true, of) if is_self(of) => found = true, // `mem::replace(&mut self, ..)`
        _ => {}
    });
    found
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
