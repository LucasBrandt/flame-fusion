// Which item does a path mean? Learns from the token stream, before parsing, what every module
// declares and imports. Items keep their own name unless two of them clash; a dependency's items
// always carry its crate's name.
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::{con, Within};
use crate::codegen::float_const;
use crate::crates::{Attrs, Crate};
use crate::infer::FMT_TRAITS;
use crate::lexer::{Tok, T};
use crate::library::is_lib;
use crate::parser::iter_item;

// How far something can be seen, `scope` everywhere in here: 0 is everywhere, and n is module n - 1 with all that is in it. As a
// module comes after the one it is in, the larger of two scopes that both hold in one place is the narrower one.
#[derive(Clone, Debug)]
pub struct Import {
    pub path: Vec<String>,
    pub scope: usize,
    pub std: usize, // where in the path is what comes after `std`; 0 if it does not begin with that. In 2015 there is a `::` before it
    pub only_type: bool, // `use a::b::{self}`: no function of that name
    pub order: usize, // the first in the program is 1
    pub late: bool, // written by a macro, see `Modules::late`
    leads: Cell<usize>, // to module n - 1, if it is a glob import and that is known
}

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub parent: usize,
    pub is_block: bool,
    pub for_miri: bool, // there only because crates from crates.io are told that this is Miri
    pub since: usize, // for a block, the first id in it
    pub krate: usize,
    pub path: String,
    pub said: String, // `path` as `module_path!` has it, with `r#type` for `type`; nothing for a block
    pub inside: String, // for a block, the function it is in
    pub items: HashMap<String, String>,
    pub vals: HashMap<String, String>, // values whose name a type here has too
    pub uses: HashMap<String, Import>,
    pub other_uses: HashMap<String, Vec<Import>>, // `use a::Error; use b::Error`, where one is a macro and the other a type
    pub globs: Vec<Import>,
    pub children: HashMap<String, usize>,
    pub scope: usize, // where the module itself can be seen
    pub late: bool, // written by a macro
    pub macros: HashMap<String, usize>,
    pub macro_uses: HashMap<String, Import>, // imports from macro crates, which can share a name with a trait
    pub exports: HashSet<String>, // macros other crates can see
}

impl Module {
    // Is there anything of that name, but for what glob imports bring? Or, `inside`, something to go on into?
    fn has(&self, name: &String, inside: bool) -> bool {
        self.items.contains_key(name) || self.uses.contains_key(name) || if inside { self.children.contains_key(name) || self.macro_uses.contains_key(name) } else { self.vals.contains_key(name) }
    }
}

#[derive(Default)]
pub struct Modules {
    pub list: Vec<Module>,
    pub variants: HashMap<String, Vec<String>>,
    mod_names: HashSet<String>, // what modules are called
    renamed: Vec<(String, String)>, // the last name on the path of an import, and what is after its `as`
    shared: HashSet<String>, // what both a module and a type are called somewhere
    type_names: HashSet<String>, // what types are called, wherever they are
    braced: HashMap<String, Vec<String>>, // those of them that are no functions or constants: `V { x: u8 }`
    scopes: HashMap<String, usize>, // of items that are not seen everywhere, by full name
    late: HashMap<String, usize>, // items that rustc sees only after it has followed all imports a first time: macros write them, or have to read them first; numbered with `imports`
    makers: HashMap<String, usize>, // the same for `S(..)`, if a field is seen less far than S
    imports: usize, // how many there have been
    pub clashes: Cell<bool>, // some name came from two glob imports: what it leads to is called `name?`
    pub in_call: bool, // what is read is in `println!(..)` or the like
    trait_lists: RefCell<HashMap<usize, Rc<Vec<Named>>>>, // what `traits_in` found for whole modules
    pub taken: HashSet<String>,
    pub homes: crate::typename::Homes,
    pub here: String, // the full path of the function being parsed
    pub traits: HashSet<String>,
    pub values: HashSet<String>, // functions, constants and statics
    pub constants: HashSet<String>, // what a pattern compares with: constants and unit structs
    pub types: HashSet<String>, // full names of structs, enums and unions
    pub no_value: HashSet<String>, // types and traits whose bare name means nothing in an expression
    pub std: HashSet<String>,
    pub unread: bool, // the last scan met a module that `Parser::walk` has not been through
    pub all_declared: bool, // nothing will be added to a module any more, only to blocks
    crate_macros: RefCell<HashMap<String, Option<usize>>>, // what `$crate::..` stands for, by module and path
    crate_values: RefCell<HashMap<String, Vec<String>>>,
    pub std_fns: HashSet<String>, // "thread::spawn"
    pub crates: Vec<Crate>,
    pub mixed: bool, // are they of more than one edition?
    pub editions: HashMap<usize, usize>, // of the macro behind a mark, if they are
    pub firsts: HashMap<(usize, usize), usize>, // by mark and number, whose `$x` a word was first: see SPOT
    pub spots: usize,
    pub krate: usize, // the one being read
    pub main: usize,  // the program itself
    pub has_arch: Cell<bool>, // some path leads to `core::arch`
    found: RefCell<HashMap<(usize, bool), HashMap<String, Option<Found>>>>, // what `at_home` has found, once all is declared
    want_value: Cell<bool>, // the path being resolved is in an expression or a pattern
}

// One go through modules for the traits that they have, see `Modules::traits_of`.
#[derive(Default)]
struct Round {
    done: HashMap<usize, Rc<Vec<Named>>>,
    before: HashMap<usize, Rc<Vec<Named>>>, // what the last one found
    open: HashSet<usize>,
    cyclic: bool,
}

// A trait that a module has.
#[derive(Clone, PartialEq)]
struct Named {
    name: String, // here
    canon: String,
    scope: usize,
    order: usize, // of the import that brought it from where it is declared; 0 there
    under: Option<usize>, // the scope of what hides it from all but those who had it before, see `Modules::late`
    took: Option<String>, // something late, in the place of that trait
}

// Added to the order of what macros write, and twice to that of imports which have to wait for them.
const LATE: usize = 1 << 40;
const ASKED: usize = 1 << 39; // in `Trail::when`: by an import that names it
const ROUND: usize = 1 << 30; // an import of what another import brings has to wait for that
const EXACT: usize = 1 << 38; // .. and: whether it was late over there does not matter

// How a path was followed.
#[derive(Default)]
struct Trail {
    seen: Vec<(usize, String, bool)>, // where we are, to notice circles
    scopes: Vec<usize>, // where the names on the path can be seen, by how many come after each
    early: usize, // as if no late imports or modules were there yet in crate n - 1..
    upto: usize,  // .. and of late items only those before that one
    by: usize,    // who asks: crate n - 1
    done: HashMap<(usize, String, bool), Option<(Found, Vec<usize>, usize)>>, // what has been looked up on the way, with its scopes and `when`
    before: HashMap<(usize, String, bool), Option<(Found, Vec<usize>, usize)>>, // the same as the last round left it, see `Modules::find`
    cut: bool, // was there a circle?
    when: usize, // when the last thing found came to be where it was found, see `Modules::arrived`
}

impl Trail {
    // The same answer as before.
    fn again(&mut self, known: Option<(Found, Vec<usize>, usize)>) -> Option<Found> {
        let (found, scopes, when) = known?;
        for (at, scope) in scopes.iter().enumerate() {
            self.put(at, *scope);
        }
        self.when = when;
        Some(found)
    }

    fn put(&mut self, at: usize, scope: usize) {
        while self.scopes.len() <= at {
            self.scopes.push(0);
        }
        self.scopes[at] = scope;
    }
}

// What a path led to.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Item(Vec<String>),
    Module(usize),
}

// How much later than others an import comes whose target arrived at `when`, see `Modules::arrived`.
fn waited(when: usize) -> usize {
    if when == 0 || when >= LATE { 0 } else { ((when % EXACT) / ROUND + 1).min(99) * ROUND }
}

// `r#async` and, in a crate from 2015, `async` are one name.
fn plain(name: &str) -> &str {
    if name.starts_with("r#") { &name[2..] } else { name }
}

// Functions and variants that nobody has to import.
pub const PRELUDE_VALUES: [&str; 9] = ["Some", "None", "Ok", "Err", "drop", "size_of", "size_of_val", "align_of", "align_of_val"];

pub const STD_MODULES: [&str; 49] = [
    "alloc", "any", "arch", "array", "ascii", "backtrace", "borrow", "boxed", "cell", "char", "clone", "cmp", "collections", "convert", "default", "env",
    "error", "f32", "f64", "ffi", "fmt", "fs", "future", "hash", "hint", "intrinsics", "io", "iter", "marker", "mem", "net", "num", "ops", "option", "os", "panic", "path",
    "pin", "prelude", "process", "ptr", "rc", "result", "slice", "str", "string", "sync", "task", "vec",
];

fn opens(s: &str) -> bool {
    s == "(" || s == "[" || s == "{"
}

// The index just past the group that opens at `i`.
pub fn group_end(toks: &Vec<Tok>, i: usize) -> usize {
    let mut depth = 0;
    for k in i..toks.len() {
        let t = &toks[k];
        if t.kind == T::Punct {
            match t.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => {
                    depth -= 1;
                    if depth == 0 {
                        return k + 1;
                    }
                }
                _ => {}
            }
        }
    }
    i.max(toks.len())
}

// How many `<` this opens, or closes.
fn angle(t: &Tok) -> i32 {
    match t.text.as_str() {
        "<" if t.kind == T::Punct => 1,
        ">" if t.kind == T::Punct => -1,
        ">>" if t.kind == T::Punct => -2,
        _ => 0,
    }
}

fn is(toks: &Vec<Tok>, i: usize, s: &str) -> bool {
    i < toks.len() && toks[i].text == s && (toks[i].kind == T::Punct || toks[i].kind == T::Ident)
}

// Skips to just past the first `;` or, if `braces`, the first `{...}` at this level.
fn item_end(toks: &Vec<Tok>, from: usize, braces: bool) -> usize {
    let mut i = from;
    let mut angles = 0;
    while i < toks.len() {
        let text = if toks[i].kind == T::Punct { toks[i].text.as_str() } else { "" };
        match text {
            ";" => return i + 1,
            "<" | "<-" => angles += 1,
            ">" => angles -= 1,
            ">>" => angles -= 2,
            "(" | "[" | "{" => {
                // `Foo<{ N + 1 }>` is not a body, nor is the default in `struct Foo<const N: usize = { 1 }>;`
                let argument = i > 0 && (is(toks, i - 1, "<") || (angles > 0 && (is(toks, i - 1, ",") || is(toks, i - 1, "="))));
                let end = group_end(toks, i);
                if text == "{" && braces && !argument {
                    return end;
                }
                i = end;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    i
}

// The item whose first word (past attributes and visibility) is at `i`: what it is, where its
// name is, and where it ends. None if this is no item, or a macro call.
pub struct ItemAt {
    pub kind: String,
    pub name: usize,
    pub end: usize,
}

// Is what starts here turned off from the inside: `impl A { #![cfg(windows)] .. }`?
pub fn off_inside(toks: &Vec<Tok>, from: usize, cfgs: &HashSet<String>) -> bool {
    let mut i = from;
    while i < toks.len() {
        let t = &toks[i];
        if t.kind == T::Punct {
            match t.text.as_str() {
                ";" | "}" => return false,
                "{" if !(i > from && ["<", ",", "="].contains(&toks[i - 1].text.as_str())) => break,
                "(" | "[" | "{" => {
                    i = group_end(toks, i);
                    continue;
                }
                _ => {}
            }
        }
        i += 1;
    }
    i += 1;
    while is(toks, i, "#") && is(toks, i + 1, "!") {
        let end = group_end(toks, i + 2);
        let mut attrs = Attrs::default();
        attrs.read(&toks[i..end].to_vec(), 0, cfgs);
        if attrs.off {
            return true;
        }
        i = end;
    }
    false
}

pub fn item_at(toks: &Vec<Tok>, at: usize) -> Option<ItemAt> {
    if at >= toks.len() || toks[at].kind != T::Ident {
        return None;
    }
    let first = toks[at].text.as_str();
    let made = |kind: &str, name: usize, braces: bool| Some(ItemAt { kind: kind.to_string(), name, end: item_end(toks, at, braces) });
    let word = |k: usize| k < toks.len() && toks[k].kind == T::Ident;
    match first {
        "const" | "unsafe" | "async" | "extern" | "safe" | "default" => {
            let mut k = at + 1;
            while k < toks.len() && (["unsafe", "async", "extern", "const", "safe"].contains(&toks[k].text.as_str()) || toks[k].kind == T::Str) {
                k += 1;
            }
            if is(toks, k, "fn") && word(k + 1) {
                return made("fn", k + 1, true);
            }
            if first == "const" && word(at + 1) && (is(toks, at + 2, ":") || is(toks, at + 2, "=")) {
                return made("const", at + 1, false);
            }
            if first == "unsafe" && is(toks, k, "impl") {
                return made("impl", k, true);
            }
            if first == "unsafe" && is(toks, k, "trait") {
                return made("trait", k + 1, true);
            }
            if first == "extern" && is(toks, at + 1, "crate") {
                return made("extern crate", at + 2, false);
            }
            if (first == "extern" || is(toks, at + 1, "extern")) && is(toks, k, "{") {
                return made("extern", k, true);
            }
            None
        }
        "union" if !(word(at + 1) && (is(toks, at + 2, "{") || is(toks, at + 2, "<"))) => None,
        "fn" | "struct" | "enum" | "trait" | "mod" | "union" if word(at + 1) => made(first, at + 1, true),
        "static" if word(at + 1) => made(first, if is(toks, at + 1, "mut") { at + 2 } else { at + 1 }, false),
        "type" if word(at + 1) => made(first, at + 1, false),
        "impl" => made(first, at, true),
        "auto" if is(toks, at + 1, "trait") => made("trait", at + 2, true),
        "macro" if word(at + 1) && (is(toks, at + 2, "(") || is(toks, at + 2, "{")) => made(first, at + 1, true),
        "use" => made(first, at + 1, false),
        "macro_rules" if is(toks, at + 1, "!") && word(at + 2) => {
            let end = group_end(toks, at + 3);
            Some(ItemAt { kind: first.to_string(), name: at + 2, end: if is(toks, end, ";") { end + 1 } else { end } })
        }
        _ => None,
    }
}

// Past `pub`, `pub(crate)`, `pub(in a::b)`: how visible, and where the item starts.
pub fn visibility(toks: &Vec<Tok>, i: usize) -> (usize, usize) {
    if !is(toks, i, "pub") {
        return (0, i);
    }
    // `struct A(pub (crate::B))` is a field in parentheses.
    let scoped = is(toks, i + 1, "(") && (is(toks, i + 2, "in") || is(toks, i + 3, ")") && ["crate", "super", "self"].contains(&toks[i + 2].text.as_str()));
    if scoped { (if is(toks, i + 2, "self") { 0 } else { 1 }, group_end(toks, i + 1)) } else { (2, i + 1) }
}

// `fmt::Error`, or what is in it: `fmt::Error::default`. There is more than one Error in std.
fn fmt_error(segs: &[String]) -> Option<Found> {
    let it = segs.len() > 1 && segs[0] == "fmt" && segs[1] == "Error";
    it.then(|| Found::Item([vec!["FmtError".to_string()], segs[2..].to_vec()].concat()))
}

impl Modules {
    // What `async`, `c"text"` or `$e:expr` mean goes by whose words they are.
    pub fn edition_of(&self, t: &Tok) -> usize {
        if t.edition % 100 > 0 { 2000 + t.edition % 100 } else { self.crates[t.krate].edition }
    }

    // A name the way rustc prints one, whoever wrote it how: with `r#` if it takes that in the edition it was written in.
    pub fn name_said(&self, t: &Tok) -> String {
        let name = plain(&t.text);
        let marked = match name {
            "async" | "await" | "dyn" | "try" => self.edition_of(t) >= 2018,
            "gen" => self.edition_of(t) >= 2024,
            "union" => false,
            _ => name.len() < t.text.len(),
        };
        if marked { format!("r#{}", name) } else { name.to_string() }
    }

    // The path of a module as `module_path!` has it, but for the name of the crate.
    pub fn said_path(&self, mut m: usize) -> &str {
        while self.list[m].is_block {
            m = self.list[m].parent;
        }
        &self.list[m].said
    }

    // What a path begins with that begins with `t`, a `::` or a name in a `use` of 2015. In 2015 that is the root of the crate, since
    // then it is all crates. In a crate from later, the words of a macro from 2015 mean either, and its own come first.
    pub fn root_for(&self, t: &Tok) -> String {
        if !self.mixed {
            return "::".to_string();
        }
        let (old, here) = (self.edition_of(t) < 2018, self.crates[self.krate].edition < 2018);
        (if old == here { "::" } else if old { "::either" } else { "::crates" }).to_string()
    }

    pub fn add(&mut self, parent: usize, is_block: bool, path: &str) -> usize {
        self.list.push(Module { parent, is_block, krate: self.krate, path: path.to_string(), inside: self.here.clone(), ..Module::default() });
        self.list.len() - 1
    }

    // Past `pub`, `pub(crate)`, `pub(in a::b)` in module `m`: the scope, and where the item starts.
    pub fn scope(&self, toks: &Vec<Tok>, i: usize, m: usize) -> (usize, usize) {
        if !is(toks, i, "pub") {
            return (m + 1, i);
        }
        let (vis, at) = visibility(toks, i);
        (if vis == 2 { 0 } else if vis == 0 { m + 1 } else { self.seen_in(toks, i, at, m).unwrap_or(m) + 1 }, at)
    }

    // The module that `pub(crate)`, `pub(super)` or `pub(in crate::a::b)` names.
    pub fn seen_in(&self, toks: &Vec<Tok>, from: usize, to: usize, m: usize) -> Option<usize> {
        if is(toks, from + 2, "crate") && to == from + 4 {
            return Some(self.crates[self.list[m].krate].root);
        }
        let mut path: Vec<String> = toks[from + 2..to - 1].iter().filter(|t| t.text != "::").map(|t| t.text.clone()).collect();
        if path[0] == "in" {
            path.remove(0);
            if self.edition_of(&toks[from]) < 2018 && !["crate", "self", "super"].contains(&path[0].as_str()) {
                path.insert(0, "crate".to_string());
            }
        }
        self.module(m, &path)
    }

    // `found` knows nothing of blocks.
    pub fn changes(&mut self, m: usize) {
        if !self.list[m].is_block {
            self.found.get_mut().clear();
        }
    }

    // Everything that stands in a module is known now.
    pub fn complete(&mut self) {
        self.all_declared = true;
        self.shared = self.mod_names.iter().filter(|name| self.type_names.contains(*name)).cloned().collect();
        for (last, name) in std::mem::take(&mut self.renamed) {
            self.share(&last, &name);
        }
    }

    // `use some::module as Name;`, and `Name` may be a type elsewhere.
    fn share(&mut self, last: &String, name: &String) {
        if self.mod_names.contains(last) {
            self.shared.insert(name.clone());
        }
    }

    // The module `name` inside `m`, made if it is new.
    // The module in `m` that is called this.
    pub fn child(&mut self, m: usize, called: &Tok) -> usize {
        let name = plain(&called.text);
        if let Some(c) = self.list[m].children.get(name) {
            return *c;
        }
        let path = &self.list[m].path;
        let path = if path.is_empty() { name.to_string() } else { format!("{}::{}", path, name) };
        self.changes(m);
        let c = self.add(m, false, &path);
        let (around, said) = (self.said_path(m), self.name_said(called));
        self.list[c].said = if around.is_empty() { said } else { format!("{}::{}", around, said) };
        self.list[m].children.insert(name.to_string(), c);
        self.mod_names.insert(name.to_string());
        c
    }

    // Types and values live apart: `struct LAZY` and `static LAZY` can share a module.
    pub fn define(&mut self, m: usize, name: &str, value: bool) -> String {
        let name = plain(name);
        if let (Some(c), true) = (self.list[m].vals.get(name), value) {
            return c.clone();
        }
        if let Some(c) = self.list[m].items.get(name).cloned() {
            let other = if value { self.types.contains(&c) || self.traits.contains(&c) } else { self.values.contains(&c) };
            if !other {
                return c;
            }
            if !value {
                self.list[m].vals.insert(name.to_string(), c);
            }
        }
        let mut canon = if self.krate == self.main { name.to_string() } else { format!("{}::{}", self.crates[self.krate].name, name) };
        let path = &self.list[m].path;
        if is_lib(path) {
            // `std::Duration` for types, unless std has two of them; full paths for the rest.
            let is_type = name.starts_with(|c: char| c.is_uppercase()) && name.contains(|c: char| c.is_lowercase());
            canon = format!("std::{}", name);
            if !is_type || path == "std::fmt" || self.std.contains(name) || self.taken.contains(&canon) {
                canon = format!("{}::{}", path, name);
            }
        } else if self.crates[self.krate].proc_macro && self.krate == self.main && m == self.crates[self.krate].root && ["main", "serve_macros"].contains(&name) {
            // What starts a macro crate is `bridge::main_of`; one like tokio's has a macro called `main`.
            canon = if name == "main" { "crate::main" } else { "main" }.to_string();
        } else if self.taken.contains(&canon) || (name == "main" && m != self.crates[self.krate].root) {
            // `main` is the program's own, whatever comes before it.
            if !path.is_empty() {
                canon = format!("{}::{}", path, name);
            } else if self.std.contains(name) {
                canon = format!("crate::{}", name);
            }
        }
        let base = canon.clone();
        let mut n = 2;
        while self.taken.contains(&canon) {
            canon = format!("{}_{}", base, n);
            n += 1;
        }
        self.changes(m);
        self.taken.insert(canon.clone());
        let clash = value && self.list[m].items.contains_key(name);
        let map = if clash { &mut self.list[m].vals } else { &mut self.list[m].items };
        map.insert(name.to_string(), canon.clone());
        let home = format!("{}::{}", self.path_of(m), name);
        self.homes.paths.insert(canon.clone(), home.trim_start_matches("::").to_string());
        canon
    }

    // The full path of a module, or of the function a block is in.
    pub fn path_of(&self, m: usize) -> String {
        let at = &self.list[m];
        if at.is_block && !at.inside.is_empty() {
            return at.inside.clone();
        }
        // A module may be in a function.
        let mut up = m;
        while !self.list[up].is_block && !self.list[up].path.is_empty() && self.list[up].parent != up {
            up = self.list[up].parent;
        }
        if up != m && self.list[up].is_block && !self.list[up].inside.is_empty() {
            return format!("{}::{}", self.list[up].inside, at.path[self.list[up].path.len()..].trim_start_matches("::"));
        }
        let first = if self.krate == self.main { self.crates[self.krate].name.as_str() } else { "" };
        [first, at.path.as_str()].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join("::")
    }

    // Declares every item between two token positions. Returns how many were found.
    pub fn scan(&mut self, toks: &Vec<Tok>, from: usize, to: usize, m: usize) -> usize {
        let mut i = from;
        let mut found = 0;
        let mut start = true;
        let (mut closed, mut late) = (false, false); // is there a `#[non_exhaustive]` in front, or work for a macro?
        while i < to {
            if start && is(toks, i, "#") {
                let mut attrs = Attrs::default();
                i = attrs.read(toks, i, &self.crates[self.krate].cfgs);
                for a in &attrs.list {
                    match a.name.as_str() {
                        "derive" | "test" | "bench" | "global_allocator" => late = true,
                        "non_exhaustive" => closed = true,
                        _ => {}
                    }
                }
                if attrs.off {
                    let (_, at) = visibility(toks, i);
                    if let Some(it) = item_at(toks, at) {
                        i = it.end;
                    }
                }
                continue;
            }
            if start && toks[i].kind == T::Ident {
                let (scope, at) = self.scope(toks, i, m);
                if let Some(it) = item_at(toks, at) {
                    if off_inside(toks, at, &self.crates[self.krate].cfgs) {
                        i = it.end;
                        continue;
                    }
                    self.declare(toks, &it, at, scope, m);
                    if late && ["struct", "enum", "union", "fn", "static"].contains(&it.kind.as_str()) {
                        let canon = self.define(m, &toks[it.name].text, ["fn", "static"].contains(&it.kind.as_str()));
                        self.imports += 1;
                        self.late.insert(canon, self.imports);
                    }
                    late = false;
                    if closed && it.kind == "struct" {
                        let canon = self.define(m, &toks[it.name].text, false);
                        let scope = self.makers.get(&canon).copied().unwrap_or(scope).max(self.crates[self.krate].root + 1);
                        self.makers.insert(canon, scope);
                    }
                    closed = false;
                    if it.kind != "impl" && it.kind != "macro_rules" {
                        found += 1;
                    }
                    i = it.end;
                    continue;
                }
            }
            if let Some(at) = if start { self.thread_local_at(toks, i, m) } else { None } {
                i = at;
                let end = group_end(toks, i + 2);
                found += self.scan(toks, i + 3, end - 1, m);
                i = end;
                continue;
            }
            if toks[i].kind == T::Punct && opens(&toks[i].text) {
                let brace = is(toks, i, "{");
                i = group_end(toks, i);
                start = brace && !is(toks, i, ".") && !is(toks, i, "?");
                continue;
            }
            start = is(toks, i, ";");
            i += 1;
        }
        found
    }

    pub fn declare(&mut self, toks: &Vec<Tok>, it: &ItemAt, at: usize, scope: usize, m: usize) {
        self.changes(m);
        let name = plain(&toks[it.name].text).to_string();
        let late = self.in_call || toks[at].mark > 0 || self.list[m].late;
        match it.kind.as_str() {
            "mod" => {
                let child = self.child(m, &toks[it.name]);
                if is(toks, it.name + 1, "{") {
                    self.scan(toks, it.name + 2, it.end - 1, child);
                }
                self.unread = self.unread || toks[it.name + 1].suffix.is_empty();
                self.list[child].scope = scope;
                self.list[child].late |= late;
            }
            "fn" | "struct" | "trait" | "enum" | "union" | "const" | "static" | "type" => {
                if name == "_" {
                    return;
                }
                let value = ["fn", "const", "static"].contains(&it.kind.as_str());
                let canon = self.define(m, &name, value);
                if scope > 0 {
                    self.scopes.insert(canon.clone(), scope);
                }
                if late {
                    self.imports += 1;
                    self.late.insert(canon.clone(), self.imports);
                }
                if it.kind == "struct" {
                    let maker = self.maker_scope(toks, it, scope, m);
                    if maker != scope {
                        self.makers.insert(canon.clone(), maker);
                    }
                }
                if value {
                    self.values.insert(canon.clone());
                }
                if it.kind == "const" || it.kind == "struct" && is(toks, it.name + 1, ";") {
                    self.constants.insert(canon.clone());
                }
                if it.kind == "trait" {
                    self.traits.insert(canon.clone());
                }
                if ["struct", "enum", "union", "type"].contains(&it.kind.as_str()) {
                    self.types.insert(canon.clone());
                    self.type_names.insert(name.clone());
                }
                if ["struct", "enum", "union", "type", "trait"].contains(&it.kind.as_str()) {
                    if is(toks, it.name + 1, "<") {
                        // In `<'a, 'b: 'a, T>` there are two.
                        let from = it.name + 2;
                        let end = (from..).find(|k| toks[*k].kind != T::Life && !is(toks, *k, ",") && !is(toks, *k, ":") && !is(toks, *k, "+")).unwrap();
                        let free = (from..end).filter(|k| toks[*k].kind == T::Life && (*k == from || is(toks, *k - 1, ","))).count();
                        self.homes.lifetimes.insert(canon.clone(), free);
                    }
                }
                if ["trait", "enum", "union", "type"].contains(&it.kind.as_str()) || it.kind == "struct" && is(toks, it.end - 1, "}") {
                    self.no_value.insert(canon.clone());
                }
                if it.kind == "enum" {
                    self.scan_variants(toks, at, it.end, &canon);
                }
            }
            "extern" => {
                let mut k = it.name + 1;
                while k < it.end - 1 {
                    k = Attrs::default().read(toks, k, &HashSet::new());
                    let (scope, start) = self.scope(toks, k, m);
                    let start = if is(toks, start, "safe") { start + 1 } else { start };
                    match item_at(toks, start) {
                        Some(inner) => {
                            self.declare(toks, &inner, start, scope, m);
                            k = inner.end;
                        }
                        None => k += 1,
                    }
                }
            }
            "use" => {
                self.scan_use(toks, it.name, m, &Vec::new(), scope);
            }
            "extern crate" => {
                let new = if is(toks, it.name + 1, "as") { toks[it.name + 2].text.clone() } else { name.clone() };
                let path = if name == "self" { vec!["crate".to_string()] } else { vec!["::".to_string(), name] };
                // At the root it also joins the names every module can start a path with.
                let krate = self.krate;
                if m == self.crates[krate].root {
                    let known = if path.len() == 1 { Some(krate) } else { self.crates[krate].deps.get(&path[1]).copied() };
                    if let Some(d) = known {
                        self.crates[krate].deps.insert(new.clone(), d);
                    }
                }
                if new != "_" {
                    self.imports += 1;
                    self.list[m].uses.insert(new, import(path, scope, true, self.imports, late));
                }
            }
            _ => {}
        }
    }

    // Where `S(..)` can be written: wherever all the fields can be seen.
    fn maker_scope(&self, toks: &Vec<Tok>, it: &ItemAt, scope: usize, m: usize) -> usize {
        let mut i = it.name + 1;
        let mut angles = 0;
        while i < it.end && (angles > 0 || !is(toks, i, "(")) {
            if angles <= 0 && ["{", ";", "where"].contains(&toks[i].text.as_str()) {
                return scope;
            }
            angles += angle(&toks[i]);
            i += 1;
        }
        let end = group_end(toks, i) - 1;
        let mut out = scope;
        i += 1;
        while i < end {
            while is(toks, i, "#") {
                i = group_end(toks, i + 1);
            }
            if i >= end {
                break;
            }
            let (field, at) = self.scope(toks, i, m);
            out = out.max(field);
            i = at;
            angles = 0;
            while i < end && (angles > 0 || !is(toks, i, ",")) {
                angles += angle(&toks[i]);
                i = if toks[i].kind == T::Punct && opens(&toks[i].text) { group_end(toks, i) } else { i + 1 };
            }
            i += 1;
        }
        out
    }

    fn scan_variants(&mut self, toks: &Vec<Tok>, from: usize, end: usize, canon: &str) {
        let mut i = from;
        while !is(toks, i, "{") {
            i += 1;
        }
        i += 1;
        let mut names = Vec::new();
        let mut braced = Vec::new();
        let mut fresh = true;
        while i + 1 < end {
            if is(toks, i, "#") {
                i = group_end(toks, i + 1);
                continue;
            }
            if fresh && toks[i].kind == T::Ident {
                names.push(toks[i].text.clone());
                if is(toks, i + 1, "{") {
                    braced.push(toks[i].text.clone());
                }
            }
            fresh = is(toks, i, ",");
            i = if toks[i].kind == T::Punct && opens(&toks[i].text) { group_end(toks, i) } else { i + 1 };
        }
        self.variants.insert(canon.to_string(), names);
        if !braced.is_empty() {
            self.braced.insert(canon.to_string(), braced);
        }
    }

    // Returns the index after the tree.
    pub fn scan_use(&mut self, toks: &Vec<Tok>, from: usize, m: usize, prefix: &Vec<String>, scope: usize) -> usize {
        self.changes(m);
        let mut path = prefix.clone();
        let mut i = from;
        if prefix.is_empty() {
            // Before 2018 every `use` started from the crate root.
            let anchored = ["crate", "self", "super", "{", "*"].contains(&toks[i].text.as_str()) || toks[i].text.starts_with('$');
            if is(toks, i, "::") || !anchored && self.edition_of(&toks[i]) < 2018 {
                path.push(self.root_for(&toks[i]));
            }
        }
        if is(toks, i, "::") {
            i += 1;
        }
        let mut only_type = false;
        let late = self.in_call || from > 0 && toks[from - 1].mark > 0 || self.list[m].late;
        loop {
            if is(toks, i, "{") {
                i += 1;
                while !is(toks, i, "}") {
                    let next = if path.is_empty() { Vec::new() } else { path.clone() };
                    i = self.scan_use(toks, i, m, &next, scope);
                    if is(toks, i, ",") {
                        i += 1;
                    }
                }
                return i + 1;
            }
            if is(toks, i, "*") {
                if path.is_empty() {
                    path.push("crate".to_string());
                }
                self.imports += 1;
                let order = self.imports;
                match self.list[m].globs.iter_mut().find(|g| g.path == path) {
                    Some(g) => g.scope = g.scope.min(scope), // `use a::*; pub use a::*;`
                    None => self.list[m].globs.push(import(path, scope, false, order, late)),
                }
                return i + 1;
            }
            let seg = plain(&toks[i].text).to_string();
            i += 1;
            if seg == "self" && !path.is_empty() {
                only_type = true;
            } else {
                path.push(seg);
            }
            if !is(toks, i, "::") {
                break;
            }
            i += 1;
        }
        let mut name = path[path.len() - 1].clone();
        if is(toks, i, "as") {
            name = plain(&toks[i + 1].text).to_string();
            self.type_names.insert(name.clone());
            if self.all_declared {
                self.share(&path[path.len() - 1], &name);
            } else {
                self.renamed.push((path[path.len() - 1].clone(), name.clone()));
            }
            i += 2;
        }
        if name == "_" {
            // Nobody can say this name, but a trait imported this way still counts.
            name = format!("_ {}", path.join("::"));
        }
        // A macro crate has nothing but macros.
        let head = if path[0].starts_with("::") { path.get(1) } else { path.first() };
        let from_macros = head.and_then(|h| self.crates[self.krate].deps.get(h)).is_some_and(|d| self.crates[*d].proc_macro);
        let list = if from_macros { &mut self.list[m].macro_uses } else { &mut self.list[m].uses };
        let same = list.get(&name).is_none_or(|u| u.path == path);
        self.imports += 1;
        let order = list.get(&name).filter(|_| same).map_or(self.imports, |u| u.order);
        let before = list.insert(name.clone(), import(path, scope, only_type, order, late));
        if let (Some(u), false) = (before, same || from_macros) {
            self.list[m].other_uses.entry(name).or_default().push(u);
        }
        i
    }

    // Which of std's own items the program can use without naming their module.
    pub fn imported(&self) -> HashSet<String> {
        let mut out = HashSet::new();
        for (m, module) in self.list.iter().enumerate().filter(|(_, x)| x.krate != self.main + 1) {
            for u in module.uses.values().chain(module.other_uses.values().flatten()) {
                out.extend(self.resolve(m, &u.path).into_iter().filter(|s| is_lib(s)));
            }
            for g in &module.globs {
                if let Some(target) = self.module(m, &g.path) {
                    let from = &self.list[target];
                    for name in from.items.keys().chain(from.uses.keys()) {
                        out.extend(self.resolve(target, &vec![name.clone()]).into_iter().filter(|s| is_lib(s)));
                    }
                }
            }
        }
        out
    }

    // The traits whose methods can be called in a function: what its module and the blocks around and
    // in it declare or import.
    pub fn traits_at(&self, s: &Within) -> HashSet<String> {
        let mut out = HashSet::new();
        let mut m = s.home;
        loop {
            self.add_traits(m, &mut out);
            if !self.list[m].is_block {
                break;
            }
            m = self.list[m].parent;
        }
        for k in s.from..s.to {
            self.add_traits(k, &mut out);
        }
        out
    }

    fn add_traits(&self, m: usize, out: &mut HashSet<String>) {
        out.extend(self.traits_of(m).iter().filter(|t| t.under.is_none()).map(|t| t.canon.clone()));
    }

    fn traits_of(&self, m: usize) -> Rc<Vec<Named>> {
        let mut round = Round::default();
        let mut left = 20;
        loop {
            let out = self.traits_in(m, &mut round);
            left -= 1;
            // Modules that import each other: once more with what is known now, until that brings nothing new.
            if !round.cyclic || round.done == round.before || left == 0 {
                self.trait_lists.borrow_mut().extend(round.done.into_iter().filter(|(k, _)| !self.list[*k].is_block));
                return out;
            }
            round = Round { before: round.done, ..Round::default() };
        }
    }

    // The traits that `m` declares or imports. What is explicit hides what a glob import brings, and of two of those with one
    // name only that counts which rustc comes across first: it goes through all imports in order, and hands on what each finds.
    fn traits_in(&self, m: usize, round: &mut Round) -> Rc<Vec<Named>> {
        if let Some(known) = round.done.get(&m) {
            return Rc::clone(known);
        }
        if let Some(known) = self.trait_lists.borrow().get(&m) {
            return Rc::clone(known);
        }
        if !round.open.insert(m) {
            round.cyclic = true;
            return round.before.get(&m).cloned().unwrap_or_default();
        }
        let module = &self.list[m];
        let scope_of = |c: &String| self.scopes.get(c).copied().unwrap_or(0);
        let mut out: Vec<Named> = module.items.iter().filter(|(_, c)| self.traits.contains(*c)).map(|(name, c)| Named { name: name.clone(), canon: c.clone(), scope: scope_of(c), order: 0, under: None, took: None }).collect();
        for (name, u) in module.uses.iter().chain(module.other_uses.iter().flat_map(|(name, all)| all.iter().map(move |u| (name, u)))) {
            let mut trail = Trail::default();
            trail.put(0, 0);
            let Some(Found::Item(r)) = self.lookup(m, &u.path, false, &mut trail) else { continue };
            let last = &r[r.len() - 1];
            // (`std::ops::Deref` is one that no file declares.)
            if self.reaches(m, trail.scopes[0]) && if r.len() == 1 { self.traits.contains(last) } else { module.krate != self.main + 1 } {
                out.push(Named { name: name.clone(), canon: last.clone(), scope: u.scope.max(trail.scopes[0]), order: if u.late || self.late.contains_key(last) { 2 * LATE + u.order } else { waited(trail.when) + u.order }, under: None, took: None });
            }
        }
        let mut gone = vec![];
        for g in &module.globs {
            if let Some(target) = self.target(m, g) {
                let theirs = self.traits_in(target, round);
                for t in theirs.iter().filter(|t| self.reaches(m, t.scope)) {
                    let near = self.list[target].krate == module.krate;
                    let mut order = if !near || t.order == 0 { g.order } else { t.order };
                    if let Some(at) = self.late.get(&t.canon).filter(|_| near && t.order == 0) {
                        order = LATE + at;
                    }
                    let mut old = None;
                    if t.under.is_some_and(|by| g.late || !near || self.reaches(m, by)) {
                        if near && !g.late && self.type_scope(m, &t.name).is_none_or(|(_, since)| order < since) {
                            gone.push(Named { scope: g.scope.max(t.scope), order, under: Some(0), took: None, ..t.clone() });
                        }
                        continue;
                    }
                    if g.late {
                        order = order.max(2 * LATE + g.order);
                    } else if let Some(o) = theirs.iter().find(|o| o.under.is_some() && t.under.is_none() && near && o.name == t.name && self.reaches(m, o.scope)) {
                        old = Some((o.canon.clone(), o.order));
                    } else if near && t.took.is_some() {
                        old = t.took.clone().map(|canon| (canon, t.order));
                    }
                    if let Some((canon, there)) = &old {
                        // It takes the place of what this import had brought before, if that was not there already by another one.
                        let since = |by: &Import, o: usize| if o == 0 { (by.order, 0) } else { (o, if o == by.order { 0 } else { 1 }) };
                        let mut others = module.globs.iter().filter(|h| h.order != g.order && !h.late).filter_map(|h| Some((h, self.target(m, h)?)));
                        if others.any(|(h, k)| self.traits_in(k, round).iter().any(|a| a.canon == *canon && self.reaches(m, a.scope) && since(h, a.order) < since(g, *there))) {
                            order = LATE + self.late.get(&t.canon).copied().unwrap_or(LATE);
                            old = None;
                        } else {
                            order = *there;
                        }
                    }
                    let really = if old.is_some() { LATE + self.late.get(&t.canon).copied().unwrap_or(LATE) } else { order };
                    let mut new = Named { scope: g.scope.max(t.scope), order, under: None, took: old.map(|(canon, _)| canon), ..t.clone() };
                    if self.type_names.contains(&t.name) || self.mod_names.contains(&t.name) {
                        // Next to a type of that name the trait still counts in here, but how far it is seen says the first of the two.
                        // (Who may not name the trait does not have it, either.)
                        new.scope = self.type_before(m, g, order, &t.name).unwrap_or(new.scope).max(scope_of(&t.canon));
                    }
                    if !t.name.starts_with("_ ") {
                        if let Some((by, since)) = self.type_scope(m, &t.name) {
                            if really >= since {
                                continue;
                            }
                            new.under = Some(by);
                        }
                    }
                    if let Some(same) = out.iter_mut().find(|o| o.name == t.name && o.canon == t.canon && o.under == new.under) {
                        same.scope = new.scope.min(same.scope);
                        same.order = order.min(same.order);
                        continue;
                    }
                    if !t.name.starts_with("_ ") {
                        let other = |o: &Named| o.name == t.name && o.canon != t.canon && o.under.is_none() == new.under.is_none();
                        if out.iter().any(|o| other(o) && o.order < order) {
                            continue;
                        }
                        out.retain(|o| !other(o));
                    }
                    out.push(new);
                }
            }
            if g.std > 0 && g.path.len() > g.std {
                // No file declares these either.
                let has: &[&str] = match g.path[g.path.len() - 1].as_str() {
                    "convert" | "rust_2021" | "rust_2024" => &["TryInto"],
                    "ops" => &["Deref", "DerefMut", "Index", "IndexMut", "Neg", "Not", "Add", "Sub", "Mul", "Div", "Rem", "BitAnd", "BitOr", "BitXor", "Shl", "Shr", "RangeBounds", "AddAssign", "SubAssign", "MulAssign", "DivAssign", "RemAssign", "BitAndAssign", "BitOrAssign", "BitXorAssign", "ShlAssign", "ShrAssign"],
                    "borrow" => &["Borrow", "BorrowMut"],
                    "any" => &["Any"],
                    "hash" => &["Hash"],
                    _ => &[],
                };
                out.extend(has.iter().map(|t| Named { name: t.to_string(), canon: t.to_string(), scope: g.scope, order: g.order, under: None, took: None }));
            }
        }
        // One of two imports that bring the same trait has lost it again to something late. If that was the first it is gone, or else
        // it is still seen as far as that one made it.
        for lost in gone {
            if let Some(at) = out.iter().position(|o| o.canon == lost.canon && o.name == lost.name && o.order > 0 && o.under != Some(0)) {
                if lost.order < out[at].order {
                    out.remove(at);
                } else {
                    out[at].scope = out[at].scope.min(lost.scope);
                    continue;
                }
            }
            if !out.iter().any(|o| o.canon == lost.canon && o.under == Some(0) && o.name == lost.name) {
                out.push(lost); // whoever imports that has to know
            }
        }
        let out = Rc::new(out);
        round.done.insert(m, Rc::clone(&out));
        out
    }

    // The scope of the first thing that glob imports bring under that name, if it is no trait and arrives before the trait that
    // `with` brings.
    fn type_before(&self, m: usize, with: &Import, since: usize, name: &String) -> Option<usize> {
        let mut first = since;
        let mut scope = None;
        for g in self.list[m].globs.iter().filter(|g| g.order != with.order) {
            let mut trail = Trail { by: usize::MAX, ..Trail::default() }; // the first, and not a clash
            trail.put(0, 0);
            let Some((found, true)) = self.through_glob(m, g, name, &[name.clone()], true, &mut trail) else { continue };
            let when = self.arrived(&found, self.when(m, g, trail.when));
            if when < first {
                first = when;
                scope = match &found {
                    Found::Item(r) if self.traits.contains(&r[r.len() - 1]) => None,
                    _ => Some(g.scope.max(trail.scopes[0])),
                };
            }
        }
        scope
    }

    // Does `m` itself declare or import a type, trait or module of that name? This is its scope, and since when: 0 is from the start.
    fn type_scope(&self, m: usize, name: &String) -> Option<(usize, usize)> {
        let module = &self.list[m];
        if let Some(c) = module.items.get(name).filter(|c| !self.values.contains(*c)) {
            return Some((self.scopes.get(c).copied().unwrap_or(0), self.late.get(c).map_or(0, |at| LATE + at)));
        }
        if module.children.contains_key(name) {
            return Some((0, 0));
        }
        let others = module.other_uses.get(name).into_iter().flatten();
        let found = module.uses.get(name).into_iter().chain(others).find(|u| match self.lookup(m, &u.path, false, &mut Trail::default()) {
            Some(Found::Item(r)) => !self.values.contains(&r[r.len() - 1]),
            _ => false,
        });
        found.map(|u| (u.scope, if u.late { 2 * LATE + u.order } else { 0 }))
    }

    // The full name of an item, or the path as it was if it is not one of the program's.
    pub fn resolve(&self, m: usize, segs: &Vec<String>) -> Vec<String> {
        match self.known(m, segs) {
            Some(r) => r,
            None => segs.clone(),
        }
    }

    // For paths that begin with `$crate`, once everything is declared: a macro writes the same ones over and over.
    fn crate_key(&self, m: usize, segs: &Vec<String>) -> Option<String> {
        if self.all_declared && segs.len() > 1 && segs[0].starts_with("$crate#") { Some(format!("{} {}", self.home(m), segs.join("::"))) } else { None }
    }

    pub fn resolve_value(&self, m: usize, segs: &Vec<String>) -> Vec<String> {
        let Some(key) = self.crate_key(m, segs) else { return self.find_value(m, segs) };
        if let Some(known) = self.crate_values.borrow().get(&key) {
            return known.clone();
        }
        let out = self.find_value(m, segs);
        self.crate_values.borrow_mut().insert(key, out.clone());
        out
    }

    fn find_value(&self, m: usize, segs: &Vec<String>) -> Vec<String> {
        self.want_value.set(true);
        let out = self.resolve(m, segs);
        self.want_value.set(false);
        out
    }

    // Where the block starts that declares or imports the value `name`, if a block does.
    pub fn block_of(&self, m: usize, name: &str) -> Option<usize> {
        let mut k = m;
        while self.list[k].is_block {
            let b = &self.list[k];
            if b.items.contains_key(name) || b.vals.contains_key(name) || b.uses.contains_key(name) || !b.globs.is_empty() {
                let was = self.want_value.replace(true);
                let found = self.find(k, &[name.to_string()], false, &mut Trail::default());
                let known = found.is_some_and(|f| !self.lacks(&f));
                self.want_value.set(was);
                if known {
                    return Some(b.since);
                }
            }
            k = b.parent;
        }
        None
    }

    // What a path is that stands where a pattern does, unless it names nothing that is a value.
    pub fn known_value(&self, m: usize, segs: &Vec<String>) -> Option<Vec<String>> {
        self.want_value.set(true);
        let found = self.lookup(m, segs, false, &mut Trail::default()).filter(|f| !self.lacks(f));
        self.want_value.set(false);
        match found {
            Some(Found::Item(r)) => Some(r),
            _ => None,
        }
    }

    pub fn is_type(&self, name: &str) -> bool {
        self.types.contains(name)
    }

    pub fn known(&self, m: usize, segs: &Vec<String>) -> Option<Vec<String>> {
        match self.lookup(m, segs, false, &mut Trail::default()) {
            Some(Found::Item(r)) => Some(r),
            _ => None,
        }
    }

    pub fn module(&self, m: usize, segs: &Vec<String>) -> Option<usize> {
        match self.lookup(m, segs, true, &mut Trail::default()) {
            Some(Found::Module(k)) => Some(k),
            _ => None,
        }
    }

    fn home(&self, m: usize) -> usize {
        let mut k = m;
        while self.list[k].is_block {
            k = self.list[k].parent;
        }
        k
    }

    // A crate by the name `m`'s crate knows it under.
    fn external(&self, m: usize, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<Found> {
        let found = self.elsewhere(m, segs, as_mod, trail);
        trail.when = 0; // other crates are complete
        found
    }

    fn elsewhere(&self, m: usize, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<Found> {
        let krate = &self.crates[self.list[m].krate];
        // (What is in front of the last name in `use ::name;` is nothing.)
        if let Some(d) = krate.deps.get(segs.first()?) {
            let root = self.crates[*d].root;
            let found = if segs.len() == 1 { Some(Found::Module(root)) } else { self.find(root, &segs[1..], as_mod, trail) };
            trail.put(segs.len() - 1, 0);
            return found;
        }
        if segs[0] == "proc_macro" {
            // `proc_macro::Span` is `std::proc_macro::Span` in here.
            let mut inside = vec!["std".to_string()];
            inside.extend(segs.to_vec());
            return self.elsewhere(m, &inside, as_mod, trail);
        }
        if ["Option", "Result"].contains(&segs[0].as_str()) {
            return Some(Found::Item(segs.to_vec())); // `use Option::{None as Done}`: from the prelude
        }
        if !["std", "core", "alloc"].contains(&segs[0].as_str()) {
            return None;
        }
        if self.main + 1 >= self.crates.len() {
            return None; // std.rsi itself
        }
        // The parts of std that are written in Rust are a crate too, the one after the program.
        let own = self.crates[self.main + 1].root;
        if segs.len() == 1 {
            return Some(Found::Module(own));
        }
        if segs[1] == "prelude" && segs.len() > 3 && ["Some", "None", "Ok", "Err"].contains(&segs[3].as_str()) {
            return Some(Found::Item(segs[3..].to_vec())); // no module has these: they are variants
        }
        if let Some(found) = fmt_error(&segs[1..]) {
            return Some(found);
        }
        if segs.len() > 3 && segs[2].starts_with("hash_") && ["RandomState", "DefaultHasher"].contains(&segs[3].as_str()) {
            let mut moved = vec!["std".to_string(), "hash".to_string()];
            moved.extend(segs[3..].to_vec());
            return self.elsewhere(m, &moved, as_mod, trail);
        }
        self.has_arch.set(self.has_arch.get() || segs[1] == "arch");
        let found = self.find(own, &segs[1..], as_mod, trail);
        // (Not what a file of ours has imported for itself: `std::num::FpCategory` is in std.rsi.)
        if found.is_some() && trail.scopes.iter().take(segs.len() - 1).all(|s| self.reaches(m, *s)) {
            trail.put(segs.len() - 1, 0);
            return found;
        }
        for at in 0..segs.len() {
            trail.put(at, 0);
        }
        Some(Found::Item(segs[1..].to_vec()))
    }

    // Types and values live apart. Is this nothing that a value can be, or, if a type is wanted, nothing that a type can?
    // Then what has the name is still to be found, further out or behind a glob import: `Err(Err::Failure(e))`, where
    // `Err` was imported and is an enum.
    fn lacks(&self, found: &Found) -> bool {
        let value = self.want_value.get();
        let Found::Item(r) = found else { return value };
        let last = &r[r.len() - 1];
        if r.len() == 1 {
            return if value { self.no_value.contains(last) } else { self.values.contains(last) };
        }
        if value && r.len() == 2 && self.braced.get(&r[0]).is_some_and(|b| b.contains(last)) {
            return true;
        }
        // One of std's that no file declares: `["cell", "Cell"]`, `["consts", "E"]`.
        let small = |c: char| c.is_lowercase();
        let of = &r[r.len() - 2];
        if !of.starts_with(small) || of.contains("::") || last.starts_with(small) {
            return false;
        }
        last.contains(small) == value && !(value && ["Wrapping", "Saturating", "Reverse", "PhantomData", "PhantomPinned", "RangeFull", "AssertUnwindSafe", "Error", "Global", "System"].contains(&last.as_str()))
    }

    fn lookup(&self, m: usize, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<Found> {
        if segs.is_empty() || self.list.is_empty() {
            return None;
        }
        if trail.by == 0 {
            trail.by = self.list[m].krate + 1;
        }
        let mut k = m;
        let mut i = 0;
        while i < segs.len() {
            match segs[i].as_str() {
                "crate" => k = self.crates[self.list[k].krate].root,
                "self" => k = self.home(k),
                "super" => {
                    let h = self.home(k);
                    k = self.home(self.list[h].parent);
                }
                root @ ("::" | "::either" | "::crates") => {
                    let krate = self.list[k].krate;
                    if root == "::either" || root == "::" && self.crates[krate].edition < 2018 {
                        let found = self.find(self.crates[krate].root, &segs[i + 1..], as_mod, trail);
                        if found.is_some() {
                            return found;
                        }
                    }
                    return self.external(k, &segs[i + 1..], as_mod, trail);
                }
                s if s.starts_with("$crate#") => k = self.crates[s[7..].parse::<usize>().unwrap()].root,
                _ => break,
            }
            i += 1;
        }
        if i == segs.len() {
            return Some(Found::Module(k));
        }
        if i > 0 {
            if as_mod {
                // Mostly each part names a module in the last one.
                let (mut at, mut n) = (k, i);
                while n < segs.len() {
                    let Some(c) = self.list[at].children.get(plain(&segs[n])) else { break };
                    at = *c;
                    n += 1;
                    trail.put(segs.len() - n, self.list[at].scope);
                }
                if n == segs.len() {
                    return Some(Found::Module(at));
                }
            }
            let found = self.find(k, &segs[i..], as_mod, trail);
            trail.put(segs.len() - i, 0);
            return found;
        }
        let mut second = None;
        loop {
            if !self.list[k].is_block {
                return self.at_home(k, segs, as_mod, trail, second);
            }
            if let Some(found) = self.find(k, segs, as_mod, trail) {
                if segs.len() > 1 || as_mod || !self.lacks(&found) {
                    return Some(found);
                }
                second = second.or(Some((found, trail.scopes[0])));
            }
            k = self.list[k].parent;
        }
    }

    // The same from a module that is no block. The same few names are looked up there again and again.
    fn at_home(&self, m: usize, segs: &[String], as_mod: bool, trail: &mut Trail, second: Option<(Found, usize)>) -> Option<Found> {
        if !self.all_declared || as_mod || second.is_some() || !trail.seen.is_empty() {
            return self.find_at_home(m, segs, as_mod, trail, second);
        }
        let name = if segs.len() == 1 { segs[0].clone() } else { segs.join("::") };
        let of = (m, self.want_value.get());
        if let Some(known) = self.found.borrow().get(&of).and_then(|names| names.get(&name)) {
            return known.clone();
        }
        let out = self.find_at_home(m, segs, as_mod, trail, second);
        self.found.borrow_mut().entry(of).or_default().insert(name, out.clone());
        out
    }

    fn find_at_home(&self, m: usize, segs: &[String], as_mod: bool, trail: &mut Trail, second: Option<(Found, usize)>) -> Option<Found> {
        let mut second = second;
        if let Some(found) = self.find(m, segs, as_mod, trail) {
            if segs.len() > 1 || as_mod || !self.lacks(&found) {
                return Some(found);
            }
            second = second.or(Some((found, trail.scopes[0])));
        }
        let Some((found, scope)) = second else { return self.external(m, segs, as_mod, trail) };
        // There may be one in the prelude that is what is wanted.
        if if self.want_value.get() { PRELUDE_VALUES.contains(&segs[0].as_str()) } else { self.std.contains(&segs[0]) } {
            return None;
        }
        trail.put(0, scope);
        Some(found)
    }

    // `segs` starting from what module `m` itself declares or imports.
    fn find(&self, m: usize, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<Found> {
        if segs.is_empty() {
            return as_mod.then_some(Found::Module(m)); // `use *;` and `use ::*;`
        }
        let name = &plain(&segs[0]).to_string();
        let through = segs.len() > 1 || as_mod;
        if !self.shared.is_empty() && (through || !self.want_value.get()) && !(as_mod && segs.len() == 1) && self.shared.contains(name) {
            // A module hides a type as another type does, whatever is in it.
            let found = self.find(m, &segs[..1], true, trail);
            if !through {
                return match found {
                    Some(Found::Item(found)) => Some(Found::Item(found)),
                    _ => self.find_named(m, name, segs, as_mod, trail).filter(|f| self.lacks(f) || !self.is_own(f)),
                };
            }
            if let Some(found) = found.filter(|f| self.is_own(f)) {
                let (scope, when) = (trail.scopes[0], trail.when);
                let found = match found {
                    Found::Module(c) => self.find(c, &segs[1..], as_mod, trail),
                    Found::Item(one) => Some(Found::Item([one, segs[1..].to_vec()].concat())),
                };
                trail.put(segs.len() - 1, scope);
                trail.when = when;
                return found;
            }
        }
        self.find_named(m, name, segs, as_mod, trail)
    }

    fn find_named(&self, m: usize, name: &String, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<Found> {
        let through = segs.len() > 1 || as_mod;
        // The same name with something else behind it is no circle: `packed::Searcher` can be a
        // `use crate::packed::api::Searcher`. One that keeps growing is.
        let name_of = segs.join("::");
        let key = (m, if trail.early > 0 { format!("{} {}", trail.upto, name_of) } else { name_of }, through);
        if trail.seen.len() > 50 || trail.seen.contains(&key) {
            trail.cut = true;
            let known = trail.before.get(&key).cloned();
            return trail.again(known?);
        }
        // Many modules that have globs for each other are many ways to the same place.
        let far = trail.seen.len() > 1 && !self.list[m].globs.is_empty();
        if far {
            if let Some(known) = trail.done.get(&key).cloned() {
                return trail.again(known);
            }
        }
        if !trail.seen.is_empty() {
            trail.seen.push(key);
            let found = self.find_inner(m, name, segs, as_mod, trail);
            let key = trail.seen.pop().unwrap();
            if far {
                let known = found.as_ref().map(|f| (f.clone(), trail.scopes.iter().take(segs.len()).copied().collect(), trail.when));
                trail.done.insert(key, known);
            }
            return found;
        }
        let (mut key, mut left) = (key, 10);
        loop {
            trail.cut = false;
            trail.seen.push(key);
            let found = self.find_inner(m, name, segs, as_mod, trail);
            key = trail.seen.pop().unwrap();
            left -= 1;
            // In a circle something may have been asked for before it was known: once more, until that brings nothing new.
            if trail.done.is_empty() {
                return found;
            }
            let done = std::mem::take(&mut trail.done);
            if !trail.cut || left == 0 || done.values().all(|f| f.is_none()) || done == trail.before {
                trail.before.clear();
                return found;
            }
            trail.before = done;
        }
    }

    // Whatever is found leaves its scope in `trail`, for each name on the path. Who imports something asks that first: a glob
    // import brings nothing that cannot be seen there, but what is explicit in a module, private or not, hides what the
    // module's own glob imports bring under that name, from everybody.
    fn is_there(&self, late: &String, trail: &Trail) -> bool {
        self.late.get(late).is_none_or(|at| *at < trail.upto)
    }

    fn find_inner(&self, m: usize, name: &String, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<Found> {
        let module = &self.list[m];
        let at = segs.len() - 1;
        let inside = at > 0 || as_mod;
        let early = trail.early > 0 && trail.early == module.krate + 1;
        if inside {
            if let Some(c) = module.children.get(name) {
                if !early || !self.list[*c].late {
                    let found = if at == 0 { Some(Found::Module(*c)) } else { self.find(*c, &segs[1..], as_mod, trail) };
                    trail.put(at, self.list[*c].scope);
                    if at == 0 {
                        trail.when = 0;
                    }
                    return found;
                }
            }
        }
        let value = self.want_value.get() && !inside;
        let scope_of = |c: &String| self.scopes.get(c).copied().unwrap_or(0);
        if value {
            if let Some(c) = module.vals.get(name).filter(|c| !early || self.is_there(c, trail)) {
                trail.put(at, scope_of(c));
                trail.when = 0;
                return Some(Found::Item(vec![c.clone()]));
            }
        }
        let mut second = None;
        // A function can share its name with a crate or module, but nothing is inside it.
        if let Some(c) = module.items.get(name).filter(|c| (!inside || !self.values.contains(*c)) && (!early || self.is_there(c, trail))) {
            let mut out = vec![c.clone()];
            out.extend(segs[1..].to_vec());
            let found = Found::Item(out);
            let scope = if value { self.makers.get(c).copied().unwrap_or(scope_of(c)) } else { scope_of(c) };
            // `fn Ident` does not hide the type that `use other::Ident` brings in.
            if inside || !self.lacks(&found) {
                for k in 0..at + 1 {
                    trail.put(k, scope); // a variant is seen as far as its enum
                }
                trail.when = 0;
                return Some(found);
            }
            second = Some((found, scope));
        }
        // Next to `use std::thread_local;`, a macro, `thread_local::ThreadLocal` is still the crate's, and
        // `format::Format` what `use crate::format;` brought in next to `use alloc::format;`.
        let brought = module.uses.get(name).filter(|u| {
            let from_std = u.std > 0 && u.path.len() == u.std + 1 && !STD_MODULES.contains(&u.path[u.path.len() - 1].as_str());
            !(inside && from_std && (self.crates[module.krate].deps.contains_key(name) || module.other_uses.contains_key(name)))
        });
        let others = module.other_uses.get(name);
        let uses = if brought.is_none() && others.is_none() { 0 } else { 1 + others.map_or(0, |o| o.len()) };
        for n in 0..uses {
            let Some(p) = (if n == 0 { brought } else { others.map(|o| &o[n - 1]) }) else { continue };
            if value && p.only_type || early && p.late {
                continue;
            }
            let mut full = p.path.clone();
            full.extend(segs[1..].to_vec());
            let same = full == *segs;
            if same && n > 0 {
                continue;
            }
            trail.put(at, 0);
            let upto = trail.upto;
            trail.upto = 0; // an import has to wait for what is late
            let found = if same { self.external(m, segs, as_mod, trail) } else { self.lookup(m, &full, as_mod, trail) };
            trail.upto = upto;
            let scope = trail.scopes[at];
            match found.filter(|_| self.reaches(m, scope)) {
                Some(found) if !inside && self.lacks(&found) => second = second.or(Some((found, scope.max(p.scope)))),
                Some(found) => {
                    trail.put(at, scope.max(p.scope));
                    trail.when = if p.late { 2 * LATE + p.order } else { ASKED + waited(trail.when) + p.order };
                    return Some(found);
                }
                None if n == 0 && !same && p.path.len() == 1 && !as_mod && p.path[0] != *name && !module.macros.contains_key(name) => {
                    trail.put(at, p.scope);
                    return Some(Found::Item(full)); // `use Vec as List;`, from the prelude
                }
                None => {}
            }
            if early {
                // What an import still waits for, it hides already.
                trail.early = 0;
                let later = self.lookup(m, &full, as_mod, trail);
                (trail.early, trail.upto) = (module.krate + 1, upto);
                if later.is_some_and(|f| self.reaches(m, trail.scopes[at]) && (inside || !self.lacks(&f))) {
                    return None;
                }
            }
            if same && !value {
                let (found, scope) = second?;
                trail.put(at, scope);
                return Some(found);
            }
        }
        // `use rstest_reuse;`, after which `crate::rstest_reuse::merge_attrs!` is a macro.
        if let Some(p) = module.macro_uses.get(name).filter(|_| inside) {
            let mut full = p.path.clone();
            full.extend(segs[1..].to_vec());
            let found = if full == *segs { self.external(m, segs, as_mod, trail) } else { self.lookup(m, &full, as_mod, trail) };
            if found.is_some() {
                trail.put(at, p.scope);
                return found;
            }
        }
        // What `use std::a::*` brings in may depend on what `std` is, and that on `use std::b::*`; but
        // looking for `std` in there again while doing so gets nowhere, and takes n! steps for n of them.
        let mut found = None;
        if module.globs.iter().any(|g| g.path[0] == *name) {
            let key = (m, format!("{}*", name), false);
            if !trail.seen.contains(&key) {
                trail.seen.push(key);
                found = self.through_globs(m, name, segs, as_mod, trail, &mut second);
                trail.seen.pop();
            }
        } else if !module.globs.is_empty() {
            found = self.through_globs(m, name, segs, as_mod, trail, &mut second);
        }
        let Some((found, scope, when)) = found else {
            let (found, scope) = second?;
            trail.put(at, scope);
            return Some(found);
        };
        trail.put(at, scope);
        trail.when = when;
        Some(found)
    }

    // What the glob imports of `m` bring under that name, and its scope. `second` is for what will do if there is nothing better.
    fn through_globs(&self, m: usize, name: &String, segs: &[String], as_mod: bool, trail: &mut Trail, second: &mut Option<(Found, usize)>) -> Option<(Found, usize, usize)> {
        let at = segs.len() - 1;
        let mut first: Option<(Found, usize, usize)> = None;
        let Some(mut by) = self.list[m].globs.first() else { return None }; // the one that brought it
        for g in &self.list[m].globs {
            if g.late && trail.early == self.list[m].krate + 1 {
                continue;
            }
            let Some((found, sure)) = self.through_glob(m, g, name, segs, as_mod, trail) else { continue };
            let scope = trail.scopes[at].max(g.scope);
            if !sure || at == 0 && !as_mod && self.lacks(&found) {
                if second.is_none() {
                    *second = Some((found, scope));
                }
                continue;
            }
            let when = self.when(m, g, trail.when);
            match &mut first {
                // The same thing may come once more, for more to see: `use a::*; pub use b::*;`.
                Some((one, seen, since)) => {
                    let same = match (&*one, &found) {
                        (Found::Item(a), Found::Item(b)) => a == b,
                        (Found::Module(a), Found::Module(b)) => a == b,
                        _ => false,
                    };
                    if same {
                        *seen = scope.min(*seen);
                        if self.arrived(&found, when) < self.arrived(one, *since) {
                            *since = when;
                        }
                    } else if self.is_own(one) && self.is_own(&found) {
                        // Something late takes the place of what the same import had brought before, if that was the first to bring it.
                        let (old, new) = (self.place(m, by, name, segs, as_mod, (&*one, *since), trail), self.place(m, g, name, segs, as_mod, (&found, when), trail));
                        if new.1.as_ref() == Some(&*one) && new.0 < old.0 {
                            (*one, *seen, *since) = (found, scope, EXACT + new.0.0);
                            by = g;
                            continue;
                        }
                        if old.1.as_ref() == Some(&found) && old.0 < new.0 {
                            continue;
                        }
                        // Two things of one name are an error for whoever sees the first, but another crate gets that.
                        let was = if old.1.as_ref() == Some(&found) { self.arrived(one, *since) } else { old.0.0 };
                        let is = if new.1.as_ref() == Some(&*one) { self.arrived(&found, when) } else { new.0.0 };
                        if is < was {
                            (*one, *seen, *since) = (found, scope, when);
                            by = g;
                        }
                        if trail.by == 0 || trail.by == self.list[m].krate + 1 {
                            *one = Found::Item([vec![format!("{}?", name)], segs[1..].to_vec()].concat());
                            self.clashes.set(true);
                        }
                    }
                }
                None => {
                    first = Some((found, scope, when));
                    by = g;
                }
            }
        }
        first
    }

    // The same for what the glob import `g` of `m` has brought.
    fn when(&self, m: usize, g: &Import, there: usize) -> usize {
        let to = g.leads.get();
        if g.late {
            2 * LATE + g.order
        } else if to > 0 && self.list[to - 1].krate != self.list[m].krate {
            EXACT + g.order
        } else if there == 0 {
            g.order
        } else {
            there
        }
    }

    // When that arrived in `m`, by the glob import `g`. For something late, if there was something else before by the same import,
    // that is since when, and what that was. The second number is 0 if it stands where `g` looks.
    fn place(&self, m: usize, g: &Import, name: &String, segs: &[String], as_mod: bool, what: (&Found, usize), trail: &Trail) -> ((usize, usize), Option<Found>) {
        let since = |found: &Found, when: usize| {
            let at = self.arrived(found, when);
            (at, if at == g.order { 0 } else { 1 })
        };
        let now = since(what.0, what.1);
        if now.0 < LATE || now.0 >= 2 * LATE || g.late || trail.early > 0 {
            return (now, None);
        }
        let mut then = Trail { by: trail.by, seen: trail.seen.clone(), early: self.list[m].krate + 1, upto: now.0 - LATE, ..Trail::default() };
        then.put(segs.len() - 1, 0);
        match self.through_glob(m, g, name, segs, as_mod, &mut then) {
            Some((found, true)) => (since(&found, self.when(m, g, then.when)), Some(found)),
            _ => (now, None),
        }
    }

    // Of several things of one name that glob imports bring the first to arrive says how far that name is seen. All imports are
    // gone through in order, and what one brings is handed on at once: what counts is the first import on the way, not the last.
    // Then comes what macros have written, in the order of where it stands, and what imports were still waiting for.
    fn arrived(&self, found: &Found, when: usize) -> usize {
        if when >= LATE {
            return when;
        }
        if when & EXACT > 0 {
            return when - EXACT;
        }
        let late = match found {
            Found::Module(k) => if self.list[*k].late { Some(1) } else { None },
            Found::Item(r) => self.late.get(&r[0]).copied(),
        };
        match (when & ASKED > 0, late) {
            (true, None) => when - ASKED,
            (true, _) => LATE + when - ASKED + LATE,
            (false, None) => when,
            (false, Some(at)) => LATE + at,
        }
    }

    // Is this something of the program's, known by its one full name? (Or a clash of such.)
    fn is_own(&self, found: &Found) -> bool {
        match found {
            Found::Module(k) => self.list[*k].krate != self.main + 1,
            Found::Item(r) => !is_lib(&r[0]) && (r[0].ends_with('?') || self.types.contains(&r[0]) || self.values.contains(&r[0]) || self.traits.contains(&r[0])),
        }
    }

    // Where that glob import leads, if to a module.
    fn target(&self, m: usize, g: &Import) -> Option<usize> {
        let known = g.leads.get();
        if known > 0 { Some(known - 1) } else { self.module(m, &g.path) }
    }

    // The same for one of them. False if another one may know better.
    fn through_glob(&self, m: usize, g: &Import, name: &String, segs: &[String], as_mod: bool, trail: &mut Trail) -> Option<(Found, bool)> {
        let at = segs.len() - 1;
        let from_std = g.std > 0;
        let value = self.want_value.get();
        if from_std {
            trail.put(at, 0);
            // `use std::thread::*;`
            let of = &g.path[g.path.len() - 1];
            if at == 0 && self.std_fns.contains(&format!("{}::{}", of, name)) {
                return Some((Found::Item(vec![of.clone(), name.clone()]), false));
            }
            // There is another Weak in std, another Ordering, and more than one Error.
            let one = match (of.as_str(), name.as_str()) {
                ("fmt", "Error") => Some([vec!["FmtError".to_string()], segs[1..].to_vec()].concat()),
                ("fmt", "Result") if at == 0 && !value => Some(vec![of.clone(), name.clone()]),
                ("sync", "Weak") | ("atomic", "Ordering") if at == 0 => Some(vec![of.clone(), name.clone()]),
                ("sync", "atomic") if at > 0 => Some([vec![of.clone()], segs.to_vec()].concat()),
                _ => None,
            };
            if let Some(one) = one {
                return Some((Found::Item(one), false));
            }
            // `use std::iter::*;`, for the name of an iterator: here those are types only by way of their module.
            if name.starts_with(|c: char| c.is_uppercase()) && iter_item(of, name, &vec![con("_"), con("_")]).is_some() {
                return Some((Found::Item([vec![of.clone()], segs.to_vec()].concat()), false));
            }
        }
        let known = if trail.early == 0 { g.leads.get() } else { 0 };
        let to = if known > 0 { Some(Found::Module(known - 1)) } else { self.lookup(m, &g.path, true, trail) };
        match to {
            Some(Found::Module(target)) => {
                if known == 0 && trail.early == 0 && self.all_declared && !self.list[m].is_block {
                    g.leads.set(target + 1);
                }
                if target != m {
                    let from = &self.list[target];
                    let found = if from.globs.is_empty() && !from.has(name, at > 0 || as_mod) { None } else { self.find(target, segs, as_mod, trail) };
                    if found.is_none() && from.krate <= self.main {
                        return None; // (std comes after the program)
                    }
                    if found.is_none() && value && at == 0 && !from.globs.is_empty() && from.krate == self.main + 1 && from.path.contains("::arch::") && is_instruction(&g.path, name) {
                        // One that src/std/arch.rs does not have.
                        self.has_arch.set(true);
                        trail.put(0, 0);
                        return Some((Found::Item([vec!["arch".to_string(), from.path.clone()], segs.to_vec()].concat()), false));
                    }
                    let hidden = found.is_some() && !self.reaches(m, trail.scopes[at]);
                    if found.is_some() && !hidden {
                        return found.map(|f| (f, true));
                    }
                    // What a macro writes hides what came by a glob import from those who ask later, but who has that by a glob import
                    // of its own keeps it.
                    if hidden && !from.globs.is_empty() && !g.late && trail.early == 0 && from.krate == self.list[m].krate {
                        trail.early = from.krate + 1;
                        trail.upto = match &found {
                            Some(Found::Item(r)) => self.late.get(&r[0]).copied().unwrap_or(usize::MAX),
                            _ => usize::MAX,
                        };
                        let found = self.find(target, segs, as_mod, trail);
                        trail.early = 0;
                        if let Some(found) = found.filter(|_| self.reaches(m, trail.scopes[at])) {
                            return Some((found, true));
                        }
                    }
                }
                // `use std::*;`, where most of std is no module of ours.
                if self.main + 1 < self.crates.len() && target == self.crates[self.main + 1].root && STD_MODULES.contains(&name.as_str()) {
                    trail.put(segs.len() - 1, 0);
                    return Some((fmt_error(segs).unwrap_or(Found::Item(segs.to_vec())), true));
                }
                None
            }
            Some(Found::Item(e)) => {
                trail.put(segs.len() - 1, 0);
                if e[0] == "arch" && value && segs.len() == 1 && is_instruction(&e, name) {
                    self.has_arch.set(true);
                    return Some((Found::Item([e, segs.to_vec()].concat()), false));
                }
                if e.len() > 1 && e[e.len() - 1] == "consts" && !float_const(false, name).is_empty() {
                    return Some((Found::Item(vec![e[e.len() - 2].clone(), "consts".to_string(), name.clone()]), true));
                }
                if self.variants.get(&e[e.len() - 1]).is_some_and(|names| names.contains(name)) && !(trail.early == self.list[m].krate + 1 && self.late.contains_key(&e[e.len() - 1])) {
                    let mut out = vec![e[e.len() - 1].clone()];
                    trail.put(segs.len() - 1, self.scopes.get(&out[0]).copied().unwrap_or(0));
                    out.extend(segs.to_vec());
                    return Some((Found::Item(out), true));
                }
                // `use super::Entry::Vacant`, where `super` has a `pub use std::collections::hash_map::*`.
                if from_std && segs.len() == 2 && self.variants.get(name).is_some_and(|v| v.contains(&segs[1])) {
                    return Some((Found::Item(segs.to_vec()), false));
                }
                None
            }
            // `use Ordering::*`, where the Ordering came with a `use std::sync::atomic::*`.
            None if g.path.len() == 1 && segs.len() == 1 && self.variants.get(&g.path[0]).is_some_and(|v| v.contains(name)) => {
                trail.put(0, 0);
                Some((Found::Item(vec![g.path[0].clone(), name.clone()]), true))
            }
            None => None,
        }
    }

    // Is what has this scope seen in `m`?
    fn reaches(&self, m: usize, scope: usize) -> bool {
        if scope == 0 {
            return true;
        }
        let mut k = m;
        while k + 1 > scope && self.list[k].parent != k {
            k = self.list[k].parent;
        }
        k + 1 == scope
    }

    // The macro a path names, if it is one of the program's.
    pub fn find_macro(&self, m: usize, segs: &Vec<String>) -> Option<usize> {
        let Some(key) = self.crate_key(m, segs) else { return self.search_macro(m, segs) };
        if let Some(known) = self.crate_macros.borrow().get(&key) {
            return *known;
        }
        let out = self.search_macro(m, segs);
        self.crate_macros.borrow_mut().insert(key, out);
        out
    }

    fn search_macro(&self, m: usize, segs: &Vec<String>) -> Option<usize> {
        let name = &segs[segs.len() - 1];
        if segs.len() > 1 {
            let at = self.module(m, &segs[..segs.len() - 1].to_vec())?;
            return self.macro_in(at, name, &mut Vec::new()).map(|f| f.0);
        }
        let mut k = m;
        loop {
            let found = self.macro_in(k, name, &mut Vec::new()).map(|f| f.0);
            if found.is_some() || !self.list[k].is_block {
                return found;
            }
            k = self.list[k].parent;
        }
    }

    // Where the name is in `std::thread_local! {`, `crate::sync::thread_local! {` and the like, unless it is a macro of
    // the program's.
    pub fn thread_local_at(&self, toks: &Vec<Tok>, from: usize, m: usize) -> Option<usize> {
        let mut at = if is(toks, from, "::") { from + 1 } else { from };
        while is(toks, at + 1, "::") && toks[at].kind == T::Ident {
            at += 2;
        }
        if !is(toks, at, "thread_local") || !is(toks, at + 1, "!") {
            return None;
        }
        let segs: Vec<String> = toks[from..=at].iter().filter(|t| t.kind == T::Ident).map(|t| t.text.clone()).collect();
        if segs.len() > 1 && !is(toks, from, "::") && self.find_macro(m, &segs).is_some() { None } else { Some(at) }
    }

    // With its scope. `seen` has what is known of the modules that were asked already: nothing, while they are being asked.
    fn macro_in(&self, m: usize, name: &String, seen: &mut Vec<(usize, String, Option<(usize, usize)>)>) -> Option<(usize, usize)> {
        let module = &self.list[m];
        let own = module.macros.get(name);
        if own.is_none() {
            if module.globs.is_empty() && !module.uses.contains_key(name) && !module.macro_uses.contains_key(name) {
                return None;
            }
            for (k, n, known) in seen.iter() {
                if *k == m && n == name {
                    return *known;
                }
            }
        }
        let others = module.other_uses.get(name).map_or(&[][..], |all| all);
        let uses = [module.macro_uses.get(name), module.uses.get(name)];
        if let Some(k) = own {
            // `pub(crate) use name;`, or it is there for other crates.
            let mut all = uses.into_iter().flatten().chain(others);
            let lifted = if module.exports.contains(name) { None } else { all.find(|u| u.path.len() == 1) };
            return Some((*k, lifted.map_or(0, |u| u.scope)));
        }
        let n = seen.len();
        seen.push((m, name.clone(), None));
        for k in 0..2 + others.len() {
            let Some(u) = (if k < 2 { uses[k] } else { Some(&others[k - 2]) }) else { continue };
            if u.only_type {
                continue;
            }
            let last = &u.path[u.path.len() - 1];
            let found = if u.path.len() > 1 {
                self.module(m, &u.path[..u.path.len() - 1].to_vec()).and_then(|at| self.macro_in(at, last, seen))
            } else if last != name {
                self.find_macro(m, &vec![last.clone()]).map(|id| (id, 0)) // `pub use anyhow as format_err;`
            } else {
                None
            };
            if let Some((id, scope)) = found.filter(|f| self.reaches(m, f.1)) {
                seen[n].2 = Some((id, scope.max(u.scope)));
                return seen[n].2;
            }
        }
        let mut first: Option<(usize, usize)> = None;
        for g in &module.globs {
            if let Some(at) = self.target(m, g) {
                if let Some((id, scope)) = self.macro_in(at, name, seen).filter(|f| self.reaches(m, f.1)) {
                    let scope = scope.max(g.scope);
                    first = match first {
                        Some((one, seen)) => Some((one, if one == id { seen.min(scope) } else { seen })),
                        None => Some((id, scope)),
                    };
                    if first.is_some_and(|f| f.1 == 0) || n == 0 {
                        break;
                    }
                }
            }
        }
        seen[n].2 = first;
        first
    }

    // The macros at the root of a crate: its own, and what it passes on, as in `pub use darling_macro::*`.
    pub fn macros_at(&self, m: usize, by: usize, seen: &mut Vec<usize>) -> Vec<(String, usize)> {
        if seen.contains(&m) {
            return Vec::new();
        }
        seen.push(m);
        let module = &self.list[m];
        let mut out = Vec::new();
        for g in module.globs.iter().filter(|g| self.reaches(by, g.scope)) {
            if let Some(at) = self.module(m, &g.path) {
                out.extend(self.macros_at(at, by, seen));
            }
        }
        for (name, _) in module.macro_uses.iter().chain(&module.uses).filter(|(_, u)| self.reaches(by, u.scope)) {
            if let Some((id, _)) = self.macro_in(m, name, &mut Vec::new()).filter(|f| self.reaches(by, f.1)) {
                out.push((name.clone(), id));
            }
        }
        // Its own last: they come first.
        out.extend(module.exports.iter().map(|n| (n.clone(), module.macros[n])));
        out
    }

    // `pub use std::eprintln as warn;`: what std calls the macro that this path leads to.
    pub fn std_macro(&self, m: usize, segs: &Vec<String>) -> Option<String> {
        let name = &segs[segs.len() - 1];
        let mut at = if segs.len() > 1 { self.module(m, &segs[..segs.len() - 1].to_vec())? } else { m };
        for _ in 0..20 {
            let module = &self.list[at];
            let others = module.other_uses.get(name).into_iter().flatten();
            for u in [module.macro_uses.get(name), module.uses.get(name)].into_iter().flatten().chain(others) {
                let last = &u.path[u.path.len() - 1];
                if u.std > 0 && u.path.len() == u.std + 1 {
                    return Some(last.clone());
                }
                if u.path.len() == 1 && last != name {
                    return Some(self.std_macro(at, &u.path).unwrap_or(last.clone())); // `use format_args as f;`
                }
                if u.path.len() > 1 && (u.path.len() != segs.len() || at != m || last != name) {
                    if let Some(found) = self.std_macro(at, &u.path) {
                        return Some(found);
                    }
                }
            }
            if segs.len() > 1 || !module.is_block {
                return None;
            }
            at = module.parent;
        }
        None
    }

    // Which of the formatting traits `use` has brought in here, and so could lend `x.fmt(f)` its `fmt`.
    pub fn fmt_traits(&self, m: usize) -> Vec<String> {
        let mut out = Vec::new();
        let mut k = m;
        loop {
            for import in self.list[k].uses.values() {
                let path = &import.path;
                if path.len() > 2 && path[path.len() - 2] == "fmt" && FMT_TRAITS.contains(&path[path.len() - 1].as_str()) {
                    out.push(path[path.len() - 1].clone());
                }
            }
            if !self.list[k].is_block {
                return out;
            }
            k = self.list[k].parent;
        }
    }
}

// Does this look like something `use core::arch::aarch64::*` brings in? There are thousands, and none
// that Ruby could run.
fn import(path: Vec<String>, scope: usize, only_type: bool, order: usize, late: bool) -> Import {
    let at = usize::from(path[0].starts_with("::"));
    let std = if path.get(at).is_some_and(|s| ["std", "core", "alloc"].contains(&s.as_str())) { at + 1 } else { 0 };
    Import { path, scope, std, only_type, order, late, leads: Cell::new(0) }
}

fn is_instruction(from: &Vec<String>, name: &str) -> bool {
    match from[from.len() - 1].as_str() {
        "x86" | "x86_64" => name.starts_with('_'),
        "arm" | "aarch64" => name.starts_with("__") || name.starts_with('v') && name.contains('_'),
        "wasm32" | "wasm64" => name.contains("x2_") || name.contains("x4_") || name.contains("x8_") || name.contains("x16_") || name.starts_with("v128_"),
        _ => false,
    }
}
