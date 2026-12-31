use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

// Box is erased while parsing types: Ruby is boxes all the way down. Shared references cost
// nothing at runtime either, but the checker keeps them, because owning a value is what
// decides who drops it.
#[derive(Clone, PartialEq, Debug)]
pub enum Ty {
    Var(usize),
    Param(String),
    Con(String, Vec<Ty>),
    Ref(Box<Ty>),
    RefMut(Box<Ty>),
    Fn(Vec<Ty>, Box<Ty>),
    Proj(Box<Ty>, String, Option<Box<Ty>>), // <T as Trait>::Name; the trait, if it is known
    Tag(String, Box<Ty>), // what a type parameter stands for, and its name: see select.rs
}

#[derive(Clone, Debug)]
pub struct Path {
    pub segs: Vec<String>, // as written, for locals
    pub canon: Vec<String>, // after module resolution
    pub gens: Vec<Ty>,
    pub owner_gens: Vec<Ty>,
    pub owner: Option<Ty>, // <Owner as Trait>::name
}

impl Path {
    // (`self::NAME` is something else.)
    pub fn is_self(&self) -> bool {
        self.segs.len() == 1 && self.segs[0] == "self"
    }
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub id: usize,
    pub line: usize,
    pub kind: ExprKind,
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub lit: String,
    pub arg: Option<Expr>,
    pub spec: String,
    pub spec_args: Vec<Expr>,
}

#[derive(Clone, Debug)]
pub struct Arm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Int(String, String),
    Float(String),
    Str(String),
    Char(char),
    Bool(bool),
    Path(Path),
    Unary(String, Box<Expr>),
    Ref(bool, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Assign(String, Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Method(Box<Expr>, String, Vec<Ty>, Vec<Expr>),
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Range(Option<Box<Expr>>, Option<Box<Expr>>, bool),
    Cast(Box<Expr>, Ty),
    Try(Box<Expr>),
    If(Box<Expr>, Block, Option<Box<Expr>>),
    Let(Pat, Box<Expr>),
    Match(Box<Expr>, Vec<Arm>),
    Block(Block),
    While(String, Box<Expr>, Block),
    Loop(String, Block),
    For(String, Pat, Box<Expr>, Block),
    Break(String, Option<Box<Expr>>),
    Continue(String),
    Return(Option<Box<Expr>>),
    Closure(Vec<ParamDef>, Box<Expr>, bool),
    Async(Block, Takes),
    Await(Box<Expr>),
    Labeled(String, Block),
    Tuple(Vec<Expr>),
    Array(Vec<Expr>, bool),
    Repeat(Box<Expr>, Box<Expr>, bool),
    Struct(Path, Vec<FieldInit>, Option<Box<Expr>>),
    Format(Vec<Piece>),
    Macro(String, Vec<Expr>),
}

// What of the variables it mentions an `async` block makes its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Takes {
    UsedUp, // no `move`
    Params, // the body of an async closure: the closure has the rest
    All,
}

#[derive(Clone, Debug)]
pub struct FieldInit {
    pub name: String,
    pub value: Expr,
}

#[derive(Clone, Debug)]
pub struct ParamDef {
    pub pat: Pat,
    pub ty: Option<Ty>,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Let(Pat, Option<Ty>, Option<Expr>, Option<Block>),
    Expr(Expr),
}

#[derive(Clone, Debug)]
pub struct Pat {
    pub id: usize,
    pub line: usize,
    pub kind: PatKind,
}

impl Pat {
    // The patterns right inside this one.
    pub fn parts(&self) -> Vec<&Pat> {
        match &self.kind {
            PatKind::Tuple(ps) | PatKind::Slice(ps) | PatKind::TupleStruct(_, ps) | PatKind::Or(ps) => ps.iter().collect(),
            PatKind::Struct(_, fs) => fs.iter().map(|f| &f.pat).collect(),
            PatKind::Ref(p) | PatKind::Bind(_, _, _, Some(p)) => vec![p],
            _ => Vec::new(),
        }
    }

    // Is this one, or one anywhere inside it, `wanted`?
    pub fn has(&self, wanted: &dyn Fn(&Pat) -> bool) -> bool {
        wanted(self) || self.parts().into_iter().any(|p| p.has(wanted))
    }
}

#[derive(Clone, Debug)]
pub struct FieldPat {
    pub name: String,
    pub pat: Pat,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RefKind {
    Move,
    Ref,
    Mut,
}

#[derive(Clone, Debug)]
pub enum PatKind {
    Wild,
    Rest,
    Bind(String, bool, RefKind, Option<Box<Pat>>),
    Ref(Box<Pat>),
    Lit(Box<Expr>),
    Range(Option<Box<Expr>>, Option<Box<Expr>>, bool),
    Tuple(Vec<Pat>),
    Slice(Vec<Pat>),
    Path(Path),
    TupleStruct(Vec<String>, Vec<Pat>),
    Struct(Vec<String>, Vec<FieldPat>),
    Or(Vec<Pat>),
}

#[derive(Clone, Debug)]
pub struct Generic {
    pub name: String,
    pub bounds: Vec<Ty>,
    pub const_ty: Option<Ty>,
    pub default: Option<Ty>,
    pub maybe_unsized: bool, // `T: ?Sized`, which keeps the last field of a struct last
    pub called: String, // Fn, FnMut or FnOnce, if it is one of these
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelfKind {
    Static,
    Value,
    Shared,
    Mut,
}

#[derive(Clone, Debug)]
pub struct FnDef {
    pub name: String,
    pub generics: Vec<Generic>,
    pub wheres: Vec<Ty>, // bounds of a function without parameters of its own
    pub self_kind: SelfKind,
    pub self_is_mut: bool,
    pub params: Vec<ParamDef>,
    pub rest: Option<Pat>, // `args: ...`, as in C: all that is given beyond those, as a VaList
    pub ret: Ty,
    pub body: Option<Block>,
    pub rb: String,
    pub has_closure: bool,
    pub closures: Vec<Written>, // in the order they are written in
    pub is_async: bool,
    pub is_const: bool,
    pub needs_sized: bool, // `where Self: Sized`: trait objects do without it
    pub self_ty: Option<Ty>, // self: Rc<Self>
    pub pins: usize, // self: Pin<&mut Self>, and how many of them
    pub line: usize,
    pub foreign: bool, // from a dependency: compiled only if something uses it
    pub tracked: bool, // #[track_caller]
    pub keeps_panics: bool, // `extern "C"`: no panic gets out of it, the program is aborted
    pub seen_in: Option<usize>, // as for fields, if this is a method that belongs to no trait
    pub col: usize,
    pub path: String, // the full one, as `type_name` has it
    pub at: String, // for std's: where in the real one it panics, if that is not the caller's place
    pub scope: Within,
    pub early: usize, // for `type_name`: how many of its lifetimes rustc counts among its type arguments
    pub home: String, // the same: the path of the module that its impl is in
    pub quiet: (usize, usize), // the ids of what is written in it, if no RefCell is borrowed there
}

// A closure or an `async` block that is there in the source.
#[derive(Clone, Debug, Default)]
pub struct Written {
    pub id: usize,
    pub inside: usize, // how many of those that follow are in this one
    pub calls: Vec<usize>, // of macros that it came out of
}

// Where a function is written: its module (or block), and the blocks in it, from one to before the other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Within {
    pub home: usize,
    pub from: usize,
    pub to: usize, // 0 if nobody knows
}

#[derive(Clone, Debug)]
pub struct FieldDef {
    pub name: String,
    pub ty: Ty,
    pub seen_in: Option<usize>, // the only module that sees it, with those inside
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Unit,
    Tuple,
    Named,
}

#[derive(Clone, Debug)]
pub struct StructDef {
    pub name: String,
    pub generics: Vec<Generic>,
    pub shape: Shape,
    pub fields: Vec<FieldDef>,
    pub derives: Vec<String>,
    pub cloned_at: (usize, usize), // the `Clone` among those, by line and column: a panic in there comes from it
    pub repr: Vec<String>, // `C`, `packed(2)`, `align(16)`, `u8`...
    pub is_union: bool,
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub name: String,
    pub shape: Shape,
    pub fields: Vec<FieldDef>,
    pub discr: Option<Expr>,
    pub is_default: bool,
}

pub const NEVER: &str = "std::Never"; // `!`, if the program has an impl for it

#[derive(Clone, Debug)]
pub struct EnumDef {
    pub name: String,
    pub generics: Vec<Generic>,
    pub variants: Vec<Variant>,
    pub derives: Vec<String>,
    pub cloned_at: (usize, usize),
    pub repr: Vec<String>,
    pub open: bool, // #[non_exhaustive]: there may be more variants than anyone sees
}

#[derive(Clone, Debug)]
pub struct ConstDef {
    pub name: String,
    pub is_static: bool,
    pub is_mut: bool,
    pub line: usize,
    pub ty: Ty,
    pub value: Option<Expr>,
}

#[derive(Clone, Debug)]
pub struct ImplDef {
    pub generics: Vec<Generic>,
    pub trait_ty: Option<Ty>,
    pub self_ty: Ty,
    pub fns: Vec<Rc<FnDef>>,
    pub assoc: Vec<FieldDef>,
    pub decls: Vec<Generic>, // `type X: Bounds;` in a trait
    pub consts: Vec<ConstDef>,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct TraitDef {
    pub name: String,
    pub generics: Vec<Generic>,
    pub supers: Vec<Ty>,
    pub about: Vec<Ty>, // `trait Tr: Iterator<Item: Show>` as `about<Item, Show>`, see `Cx::promises`
    pub assoc: Vec<Generic>, // associated types, with their bounds and defaults
    pub fns: Vec<Rc<FnDef>>,
    pub consts: Vec<ConstDef>,
}

#[derive(Clone, Debug)]
pub struct AliasDef {
    pub name: String,
    pub generics: Vec<Generic>,
    pub lives: Vec<String>, // its lifetime parameters
    pub ty: Ty,
}

#[derive(Clone, Debug, Default)]
pub struct Program {
    pub fns: Vec<Rc<FnDef>>,
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    pub impls: Vec<ImplDef>,
    pub traits: Vec<TraitDef>,
    pub consts: Vec<ConstDef>,
    pub aliases: Vec<AliasDef>,
    pub homes: crate::typename::Homes, // the full paths of what the program declares
    pub of_std: HashMap<usize, &'static str>, // for `Into::into(x)` as a method call: of which trait it is, whatever else x has by that name
    pub called_on: HashMap<usize, Ty>, // `<Vec<u8> as IntoIterator>::into_iter(x)` as a method call: what x is
    pub trait_blocks: HashMap<usize, usize>, // for method calls and paths in a block that declares or imports something: that block; for `u8::LIMIT` also a module
    pub macro_since: HashMap<usize, usize>, // for what macros defined in functions wrote: see MacroDef
    pub fmt_scopes: HashMap<usize, Vec<String>>, // by `x.fmt(f)` expression: the formatting traits in scope
    pub lengths: Vec<Expr>, // array lengths and const arguments, by index
    pub pinned: HashSet<usize>, // the `&mut x` that a `pin!(x)` became
    pub editions: HashMap<usize, usize>, // by expression, where it is not 2021 and could matter
    pub new_tails: HashSet<usize>, // what a block ends with if the block is from 2024 or later; it may be of another edition itself
    pub pat_gens: HashMap<usize, Vec<Ty>>, // `Pair::<u8, _> { a, .. }`, by pattern
    pub closure_rets: HashMap<usize, Ty>, // `|x| -> T { .. }`, by the body
    pub early: Vec<String>, // the static with the function that runs before `main`
    pub any_memory: bool, // there is a `Vec<T, A>`, where A is a type parameter, and it was taken for a Vec<T>
    pub own_memory: bool, // there is an allocator that is not std's
    pub dyn_fns: bool, // is there a `dyn Fn`?
    pub dares: bool, // is there an `unsafe { .. }`, other than in the library?
    pub allocator: Option<usize>, // the line of a `#[global_allocator]`
    pub global: String, // and its name
    pub externs: Vec<(usize, String)>, // C functions: which of `fns`, and what the linker calls it
    pub exports: HashMap<String, Path>, // functions the linker sees, by what it calls them
    pub tests: Vec<TestDef>,
    pub places: HashMap<usize, (usize, usize)>, // by expression: line and column
    pub const_blocks: HashSet<usize>, // `const { .. }`: what is borrowed at its end is there for good, and as the item of an array nobody works it out if there are none
    pub not_written: HashSet<usize>, // closures that stand for a function, if somebody asks for names
    pub changed_by_calls: HashSet<String>, // types with `type Target = dyn FnMut()`: a call goes by way of deref_mut
    pub async_bodies: HashMap<(usize, usize), (usize, usize)>, // of an async fn, by its own place
    pub starts: HashMap<usize, (usize, usize)>, // the same for what stands in parentheses: where they open
    pub foreign: HashSet<String>, // the dependencies' types, traits and constants
}

// A `#[test]` function, for the runner.
#[derive(Clone, Debug)]
pub struct TestDef {
    pub path: String,
    pub name: String,
    pub ignore: Option<String>,
    pub panics: Option<String>, // what a should_panic message must contain
    pub at: (usize, usize), // the line and column of its name
}

pub fn con(name: &str) -> Ty {
    Ty::Con(name.to_string(), Vec::new())
}

pub fn con1(name: &str, arg: Ty) -> Ty {
    Ty::Con(name.to_string(), vec![arg])
}

// A slice is an Array in Ruby like a Vec is, and mostly the same thing to the checker too. The
// extra argument is there for the few places where it matters.
pub fn slice_of(t: Ty) -> Ty {
    Ty::Con("Vec".to_string(), vec![t, con("[]")])
}

pub fn is_slice(t: &Ty) -> bool {
    match t {
        Ty::Con(n, args) => n == "Vec" && args.len() == 2,
        _ => false,
    }
}

pub fn tuple(args: Vec<Ty>) -> Ty {
    Ty::Con("tuple".to_string(), args)
}

pub fn unit() -> Ty {
    con("()")
}

// A line number says which file it is in too: `file * LINES + line`.
pub const LINES: usize = 1 << 20;

static FILES: Mutex<Vec<String>> = Mutex::new(Vec::new());

// What the outcome depends on besides the plan: files and the environment. For --notes.
pub static USED: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn note_used(line: String) {
    let mut used = USED.lock().unwrap();
    if !used.contains(&line) {
        used.push(line);
    }
}

// Whatever a program is compiled from is read with one of these.
pub fn read_text(path: &str) -> std::io::Result<String> {
    note_used(format!("read {}", path));
    std::fs::read_to_string(path)
}

pub fn read_bytes(path: &str) -> std::io::Result<Vec<u8>> {
    note_used(format!("read {}", path));
    std::fs::read(path)
}

pub fn read_env(name: &str) -> Option<String> {
    let value = std::env::var(name).ok();
    note_used(format!("env {}", value.as_ref().map_or(name.to_string(), |v| format!("{}={}", name, v))));
    value
}

// Numbers the file that is always first, unless it has its number already.
pub fn first_file(path: &str) -> usize {
    if FILES.lock().unwrap().is_empty() { add_file(path) } else { 0 }
}

// Numbers a source file. Returns what to add to its line numbers.
pub fn add_file(path: &str) -> usize {
    let mut files = FILES.lock().unwrap();
    files.push(path.to_string());
    (files.len() - 1) * LINES
}

// The text of files with a tab or anything beyond ASCII in them, by what `add_file` said.
static UNEVEN: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());

pub fn note_text(base: usize, text: &str) {
    if !text.is_ascii() || text.contains('\t') {
        UNEVEN.lock().unwrap().push((base, text.to_string()));
    }
}

// The lines of such a file; of any other, None.
pub fn uneven_lines(base: usize) -> Option<Vec<String>> {
    let texts = UNEVEN.lock().unwrap();
    let (_, text) = texts.iter().find(|(b, _)| *b == base)?;
    Some(text.lines().map(|l| l.to_string()).collect())
}

pub fn forget_files() {
    UNEVEN.lock().unwrap().clear();
    TRAIL.lock().unwrap().clear();
    now_compiling(0);
    FILES.lock().unwrap().clear();
}

// Where cargo would have started rustc; the names of files below it leave it out.
pub static ROOT: Mutex<String> = Mutex::new(String::new());

// The file as messages name it.
pub fn file_of(line: usize) -> String {
    let path = file_path(line);
    match path.strip_prefix(ROOT.lock().unwrap().as_str()) {
        Some(rest) => rest.to_string(),
        None => path,
    }
}

pub fn file_path(line: usize) -> String {
    let files = FILES.lock().unwrap();
    match files.get(line / LINES) {
        Some(f) => f.clone(),
        None => "?".to_string(),
    }
}

pub fn line_in_file(line: usize) -> usize {
    line % LINES
}

// With --keep-going, code that cannot be compiled fails when it is reached instead.
pub static KEEP_GOING: AtomicBool = AtomicBool::new(false);

// Every function that was asked for, with the one that asked, and the one being compiled: an error in
// a generic function makes little sense without the types it is compiled for.
static TRAIL: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());
static COMPILING: AtomicUsize = AtomicUsize::new(0);

pub fn asked_for(name: String) {
    TRAIL.lock().unwrap().push((COMPILING.load(Ordering::Relaxed), name));
}

pub fn now_compiling(id: usize) {
    COMPILING.store(id, Ordering::Relaxed);
}

fn print_trail() {
    let trail = TRAIL.lock().unwrap();
    let mut id = COMPILING.load(Ordering::Relaxed);
    let steps = if std::env::var("FLAME_FUSION_TRAIL").is_ok() { 40 } else { 3 };
    for _ in 0..steps {
        let Some((from, name)) = trail.get(id) else { return };
        eprintln!("  while compiling {}", name);
        if *from == id {
            return;
        }
        id = *from;
    }
}

pub fn die(line: usize, msg: &str) -> ! {
    let msg = &crate::heap::explained(msg);
    if KEEP_GOING.load(Ordering::Relaxed) {
        std::panic::resume_unwind(Box::new(format!("{} ({}:{})", msg, file_of(line), line_in_file(line))));
    }
    eprintln!("error: {}", msg);
    if line > 0 {
        eprintln!("  --> {}:{}", file_of(line), line_in_file(line));
    }
    print_trail();
    std::process::exit(1)
}

// Calls `f` on every expression below `e`, outermost first, closures included.
pub fn compares(op: &str) -> bool {
    matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=")
}

pub fn walk<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
    f(e);
    // The common ones come first, since this is asked of everything.
    match &e.kind {
        ExprKind::Path(_) => {}
        ExprKind::Method(a, _, _, args) | ExprKind::Call(a, args) => {
            walk(a, f);
            for x in args {
                walk(x, f);
            }
        }
        ExprKind::Field(a, _) | ExprKind::Ref(_, a) => walk(a, f),
        ExprKind::Str(_) | ExprKind::Int(_, _) => {}
        ExprKind::Binary(_, a, b) => {
            walk(a, f);
            walk(b, f);
        }
        ExprKind::Unary(_, a) | ExprKind::Cast(a, _) | ExprKind::Try(a) | ExprKind::Await(a) | ExprKind::Let(_, a) | ExprKind::Closure(_, a, _) => walk(a, f),
        ExprKind::Assign(_, a, b) => {
            walk(b, f);
            walk(a, f);
        }
        ExprKind::Index(a, b) | ExprKind::Repeat(a, b, _) => {
            walk(a, f);
            walk(b, f);
        }
        ExprKind::Tuple(args) | ExprKind::Array(args, _) | ExprKind::Macro(_, args) => {
            for x in args {
                walk(x, f);
            }
        }
        ExprKind::Range(a, b, _) => {
            for x in [a, b] {
                if let Some(x) = x {
                    walk(x, f);
                }
            }
        }
        ExprKind::If(c, t, els) => {
            walk(c, f);
            walk_block(t, f);
            if let Some(x) = els {
                walk(x, f);
            }
        }
        ExprKind::Match(s, arms) => {
            walk(s, f);
            for a in arms {
                if let Some(g) = &a.guard {
                    walk(g, f);
                }
                walk(&a.body, f);
            }
        }
        ExprKind::Block(b) | ExprKind::Async(b, _) | ExprKind::Labeled(_, b) | ExprKind::Loop(_, b) => walk_block(b, f),
        ExprKind::While(_, c, b) | ExprKind::For(_, _, c, b) => {
            walk(c, f);
            walk_block(b, f);
        }
        ExprKind::Break(_, v) | ExprKind::Return(v) => {
            if let Some(x) = v {
                walk(x, f);
            }
        }
        ExprKind::Struct(_, fields, base) => {
            for x in fields {
                walk(&x.value, f);
            }
            if let Some(x) = base {
                walk(x, f);
            }
        }
        ExprKind::Format(pieces) => {
            for p in pieces {
                if let Some(x) = &p.arg {
                    walk(x, f);
                }
                for x in &p.spec_args {
                    walk(x, f);
                }
            }
        }
        _ => {}
    }
}

// All of them as a list, for those who ask more than once, or want to stop at the first.
pub fn inside(b: &Block) -> Vec<&Expr> {
    let mut out = Vec::new();
    walk_block(b, &mut |e| out.push(e));
    out
}

pub fn walk_block<'a>(b: &'a Block, f: &mut dyn FnMut(&'a Expr)) {
    for s in &b.stmts {
        match s {
            Stmt::Let(_, _, init, els) => {
                if let Some(x) = init {
                    walk(x, f);
                }
                if let Some(x) = els {
                    walk_block(x, f);
                }
            }
            Stmt::Expr(x) => walk(x, f),
        }
    }
    if let Some(x) = &b.tail {
        walk(x, f);
    }
}
