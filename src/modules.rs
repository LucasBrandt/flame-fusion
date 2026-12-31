// Which item does a path mean? Learns from the token stream, before parsing, what every module
// declares and imports. Items keep their own name unless two of them clash; a dependency's items
// always carry its crate's name.
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use crate::ast::{con, Within};
use crate::codegen::float_const;
use crate::crates::{Attrs, Crate};
use crate::infer::FMT_TRAITS;
use crate::lexer::{Tok, T};
use crate::library::is_lib;
use crate::parser::iter_item;

// How far a declaration can be seen: 0 its module, 1 its crate, 2 everywhere.
#[derive(Clone, Debug)]
pub struct Import {
    pub path: Vec<String>,
    pub vis: usize,
    pub std: usize, // where in the path is what comes after `std`; 0 if it does not begin with that. In 2015 there is a `::` before it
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
    pub vis: HashMap<String, usize>, // of items and children
    pub macros: HashMap<String, usize>,
    pub macro_uses: HashMap<String, Import>, // imports from macro crates, which can share a name with a trait
    pub exports: HashSet<String>, // macros other crates can see
}

#[derive(Default)]
pub struct Modules {
    pub list: Vec<Module>,
    pub variants: HashMap<String, Vec<String>>,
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

// What a path led to.
#[derive(Clone, Debug)]
pub enum Found {
    Item(Vec<String>),
    Module(usize),
}

// `r#async` and, in a crate from 2015, `async` are one name.
fn plain(name: &str) -> &str {
    if name.starts_with("r#") { &name[2..] } else { name }
}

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

    // `found` knows nothing of blocks.
    pub fn changes(&mut self, m: usize) {
        if !self.list[m].is_block {
            self.found.get_mut().clear();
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
        while i < to {
            if start && is(toks, i, "#") {
                let mut attrs = Attrs::default();
                i = attrs.read(toks, i, &self.crates[self.krate].cfgs);
                if attrs.off {
                    let (_, at) = visibility(toks, i);
                    if let Some(it) = item_at(toks, at) {
                        i = it.end;
                    }
                }
                continue;
            }
            if start && toks[i].kind == T::Ident {
                let (vis, at) = visibility(toks, i);
                if let Some(it) = item_at(toks, at) {
                    if off_inside(toks, at, &self.crates[self.krate].cfgs) {
                        i = it.end;
                        continue;
                    }
                    self.declare(toks, &it, at, vis, m);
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

    pub fn declare(&mut self, toks: &Vec<Tok>, it: &ItemAt, at: usize, vis: usize, m: usize) {
        self.changes(m);
        let name = plain(&toks[it.name].text).to_string();
        match it.kind.as_str() {
            "mod" => {
                let child = self.child(m, &toks[it.name]);
                if is(toks, it.name + 1, "{") {
                    self.scan(toks, it.name + 2, it.end - 1, child);
                }
                self.unread = self.unread || toks[it.name + 1].suffix.is_empty();
                self.list[m].vis.insert(name, vis);
            }
            "fn" | "struct" | "trait" | "enum" | "union" | "const" | "static" | "type" => {
                if name == "_" {
                    return;
                }
                let value = ["fn", "const", "static"].contains(&it.kind.as_str());
                let canon = self.define(m, &name, value);
                self.list[m].vis.insert(name, vis);
                if value {
                    self.values.insert(canon.clone());
                }
                if it.kind == "const" || it.kind == "static" || it.kind == "struct" && is(toks, it.name + 1, ";") {
                    self.constants.insert(canon.clone());
                }
                if it.kind == "trait" {
                    self.traits.insert(canon.clone());
                }
                if ["struct", "enum", "union", "type"].contains(&it.kind.as_str()) {
                    self.types.insert(canon.clone());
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
                    let (vis, start) = visibility(toks, k);
                    let start = if is(toks, start, "safe") { start + 1 } else { start };
                    match item_at(toks, start) {
                        Some(inner) => {
                            self.declare(toks, &inner, start, vis, m);
                            k = inner.end;
                        }
                        None => k += 1,
                    }
                }
            }
            "use" => {
                self.scan_use(toks, it.name, m, &Vec::new(), vis);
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
                    self.list[m].uses.insert(new, import(path, vis));
                }
            }
            _ => {}
        }
    }

    fn scan_variants(&mut self, toks: &Vec<Tok>, from: usize, end: usize, canon: &str) {
        let mut i = from;
        while !is(toks, i, "{") {
            i += 1;
        }
        i += 1;
        let mut names = Vec::new();
        let mut fresh = true;
        while i + 1 < end {
            if is(toks, i, "#") {
                i = group_end(toks, i + 1);
                continue;
            }
            if fresh && toks[i].kind == T::Ident {
                names.push(toks[i].text.clone());
            }
            fresh = is(toks, i, ",");
            i = if toks[i].kind == T::Punct && opens(&toks[i].text) { group_end(toks, i) } else { i + 1 };
        }
        self.variants.insert(canon.to_string(), names);
    }

    // Returns the index after the tree.
    pub fn scan_use(&mut self, toks: &Vec<Tok>, from: usize, m: usize, prefix: &Vec<String>, vis: usize) -> usize {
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
        loop {
            if is(toks, i, "{") {
                i += 1;
                while !is(toks, i, "}") {
                    let next = if path.is_empty() { Vec::new() } else { path.clone() };
                    i = self.scan_use(toks, i, m, &next, vis);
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
                if !self.list[m].globs.iter().any(|g| g.path == path) {
                    self.list[m].globs.push(import(path, vis));
                }
                return i + 1;
            }
            let seg = plain(&toks[i].text).to_string();
            i += 1;
            if !(seg == "self" && !path.is_empty()) {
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
        let before = list.insert(name.clone(), import(path, vis));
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
        let mut seen = HashSet::new();
        let mut m = s.home;
        loop {
            self.gather_traits(m, m, &mut seen, &mut out);
            if !self.list[m].is_block {
                break;
            }
            m = self.list[m].parent;
        }
        for k in s.from..s.to {
            self.gather_traits(k, k, &mut seen, &mut out);
        }
        out
    }

    // What `m` has to offer to a glob import in `by`, or to itself.
    fn gather_traits(&self, by: usize, m: usize, seen: &mut HashSet<usize>, out: &mut HashSet<String>) {
        if !seen.insert(m) {
            return;
        }
        let module = &self.list[m];
        out.extend(module.items.iter().filter(|(name, c)| self.traits.contains(*c) && (by == m || self.sees(by, m, name))).map(|(_, c)| c.clone()));
        for u in module.uses.values().filter(|u| by == m || self.reaches(by, m, u.vis)) {
            if let Some(Found::Item(r)) = self.lookup(m, &u.path, false, &mut Vec::new()) {
                if r.len() == 1 && self.traits.contains(&r[0]) {
                    out.insert(r[0].clone());
                } else if r.len() > 1 && module.krate != self.main + 1 {
                    out.insert(r[r.len() - 1].clone()); // `std::ops::Deref`, which no file declares
                }
            }
        }
        for g in module.globs.iter().filter(|g| by == m || self.reaches(by, m, g.vis)) {
            if let Some(target) = self.module(m, &g.path) {
                self.gather_traits(by, target, seen, out);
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
                out.extend(has.iter().map(|t| t.to_string()));
            }
        }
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

    // Where the block starts that declares what `name` stands for in `m`, if a block does.
    pub fn block_of(&self, m: usize, name: &str) -> Option<usize> {
        let mut k = m;
        while self.list[k].is_block {
            let b = &self.list[k];
            if b.items.contains_key(name) || b.vals.contains_key(name) || b.uses.contains_key(name) {
                return Some(b.since);
            }
            k = b.parent;
        }
        None
    }

    pub fn is_type(&self, name: &str) -> bool {
        self.types.contains(name)
    }

    pub fn known(&self, m: usize, segs: &Vec<String>) -> Option<Vec<String>> {
        match self.lookup(m, segs, false, &mut Vec::new()) {
            Some(Found::Item(r)) => Some(r),
            _ => None,
        }
    }

    pub fn module(&self, m: usize, segs: &Vec<String>) -> Option<usize> {
        match self.lookup(m, segs, true, &mut Vec::new()) {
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
    fn external(&self, m: usize, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>) -> Option<Found> {
        let krate = &self.crates[self.list[m].krate];
        // (What is in front of the last name in `use ::name;` is nothing.)
        if let Some(d) = krate.deps.get(segs.first()?) {
            let root = self.crates[*d].root;
            return if segs.len() == 1 { Some(Found::Module(root)) } else { self.find(root, &segs[1..], as_mod, seen) };
        }
        if segs[0] == "proc_macro" {
            // `proc_macro::Span` is `std::proc_macro::Span` in here.
            let mut inside = vec!["std".to_string()];
            inside.extend(segs.to_vec());
            return self.external(m, &inside, as_mod, seen);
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
        if segs[1..] == ["fmt", "Error"] {
            return Some(Found::Item(vec!["FmtError".to_string()]));
        }
        if segs.len() > 3 && segs[2].starts_with("hash_") && ["RandomState", "DefaultHasher"].contains(&segs[3].as_str()) {
            let mut moved = vec!["std".to_string(), "hash".to_string()];
            moved.extend(segs[3..].to_vec());
            return self.external(m, &moved, as_mod, seen);
        }
        self.has_arch.set(self.has_arch.get() || segs[1] == "arch");
        let found = self.find(own, &segs[1..], as_mod, seen);
        if found.is_some() { found } else { Some(Found::Item(segs[1..].to_vec())) }
    }

    // `Err(Err::Failure(e))`, where `Err` was imported and is an enum: the first one is still Result's.
    fn is_weak(&self, found: &Option<Found>) -> bool {
        match found {
            Some(Found::Item(r)) => self.want_value.get() && r.len() == 1 && self.no_value.contains(&r[0]),
            _ => false,
        }
    }

    fn lookup(&self, m: usize, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>) -> Option<Found> {
        if segs.is_empty() || self.list.is_empty() {
            return None;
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
                        let found = self.find(self.crates[krate].root, &segs[i + 1..], as_mod, seen);
                        if found.is_some() {
                            return found;
                        }
                    }
                    return self.external(k, &segs[i + 1..], as_mod, seen);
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
                }
                if n == segs.len() {
                    return Some(Found::Module(at));
                }
            }
            return self.find(k, &segs[i..], as_mod, seen);
        }
        let mut second = None;
        loop {
            if !self.list[k].is_block {
                return self.at_home(k, segs, as_mod, seen, second);
            }
            let found = self.find(k, segs, as_mod, seen);
            if self.is_weak(&found) {
                second = second.or(found);
            } else if found.is_some() {
                return found;
            }
            k = self.list[k].parent;
        }
    }

    // The same from a module that is no block. The same few names are looked up there again and again.
    fn at_home(&self, m: usize, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>, second: Option<Found>) -> Option<Found> {
        if !self.all_declared || as_mod || second.is_some() || !seen.is_empty() {
            return self.find_at_home(m, segs, as_mod, seen, second);
        }
        let name = if segs.len() == 1 { segs[0].clone() } else { segs.join("::") };
        let of = (m, self.want_value.get());
        if let Some(known) = self.found.borrow().get(&of).and_then(|names| names.get(&name)) {
            return known.clone();
        }
        let out = self.find_at_home(m, segs, as_mod, seen, second);
        self.found.borrow_mut().entry(of).or_default().insert(name, out.clone());
        out
    }

    fn find_at_home(&self, m: usize, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>, second: Option<Found>) -> Option<Found> {
        let mut second = second;
        let found = self.find(m, segs, as_mod, seen);
        if self.is_weak(&found) {
            second = second.or(found);
        } else if found.is_some() {
            return found;
        }
        if second.is_some() {
            return if segs.len() == 1 && ["Some", "None", "Ok", "Err"].contains(&segs[0].as_str()) { None } else { second };
        }
        self.external(m, segs, as_mod, seen)
    }

    // `segs` starting from what module `m` itself declares or imports.
    fn find(&self, m: usize, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>) -> Option<Found> {
        if segs.is_empty() {
            return as_mod.then_some(Found::Module(m)); // `use *;` and `use ::*;`
        }
        let name = &plain(&segs[0]).to_string();
        let through = segs.len() > 1 || as_mod;
        // The same name with something else behind it is no circle: `packed::Searcher` can be a
        // `use crate::packed::api::Searcher`. One that keeps growing is.
        let key = (m, segs.join("::"), through);
        if seen.len() > 50 || seen.contains(&key) {
            return None;
        }
        seen.push(key);
        let found = self.find_inner(m, name, segs, as_mod, seen);
        seen.pop();
        found
    }

    fn find_inner(&self, m: usize, name: &String, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>) -> Option<Found> {
        let module = &self.list[m];
        if segs.len() > 1 || as_mod {
            if let Some(c) = module.children.get(name) {
                return if segs.len() == 1 { Some(Found::Module(*c)) } else { self.find(*c, &segs[1..], as_mod, seen) };
            }
        }
        if segs.len() == 1 && !as_mod && self.want_value.get() {
            if let Some(c) = module.vals.get(name) {
                return Some(Found::Item(vec![c.clone()]));
            }
        }
        let mut second = None;
        // A function can share its name with a crate or module, but nothing is inside it.
        let inside = segs.len() > 1 || as_mod;
        if let Some(c) = module.items.get(name).filter(|c| !inside || !self.values.contains(*c)) {
            let mut out = vec![c.clone()];
            out.extend(segs[1..].to_vec());
            second = Some(Found::Item(out));
            // `fn Ident` does not hide the type that `use other::Ident` brings in.
            if (self.want_value.get() || !self.values.contains(c)) && !self.is_weak(&second) {
                return second;
            }
        }
        // Next to `use std::thread_local;`, a macro, `thread_local::ThreadLocal` is still the crate's, and
        // `format::Format` what `use crate::format;` brought in next to `use alloc::format;`.
        let brought = module.uses.get(name).filter(|u| {
            let from_std = u.std > 0 && u.path.len() == u.std + 1 && !STD_MODULES.contains(&u.path[u.path.len() - 1].as_str());
            !(inside && from_std && (self.crates[module.krate].deps.contains_key(name) || module.other_uses.contains_key(name)))
        });
        if let Some(p) = brought {
            let mut full = p.path.clone();
            full.extend(segs[1..].to_vec());
            if full != *segs {
                let found = self.lookup(m, &full, as_mod, seen);
                // `use a::Pair; use b::Pair`, a struct and a function.
                let function = matches!(&found, Some(Found::Item(c)) if c.len() == 1 && self.values.contains(&c[0]));
                if self.is_weak(&found) || function && !self.want_value.get() {
                    second = second.or(found);
                } else if found.is_some() {
                    return found;
                } else if p.path.len() == 1 && !as_mod && p.path[0] != *name {
                    return Some(Found::Item(full)); // `use Vec as List;`, from the prelude
                }
            } else {
                let found = self.external(m, segs, as_mod, seen);
                return if found.is_some() { found } else { second };
            }
        }
        for p in module.other_uses.get(name).unwrap_or(&Vec::new()) {
            let mut full = p.path.clone();
            full.extend(segs[1..].to_vec());
            if full != *segs {
                let found = self.lookup(m, &full, as_mod, seen);
                if self.is_weak(&found) {
                    second = second.or(found);
                } else if found.is_some() {
                    return found;
                }
            }
        }
        // `use rstest_reuse;`, after which `crate::rstest_reuse::merge_attrs!` is a macro.
        if let Some(p) = module.macro_uses.get(name).filter(|_| inside) {
            let mut full = p.path.clone();
            full.extend(segs[1..].to_vec());
            let found = if full == *segs { self.external(m, segs, as_mod, seen) } else { self.lookup(m, &full, as_mod, seen) };
            if found.is_some() {
                return found;
            }
        }
        if !module.globs.iter().any(|g| g.path[0] == *name) {
            return self.through_globs(m, name, segs, as_mod, seen, second);
        }
        // What `use std::a::*` brings in may depend on what `std` is, and that on `use std::b::*`; but
        // looking for `std` in there again while doing so gets nowhere, and takes n! steps for n of them.
        let key = (m, format!("{}*", name), false);
        if seen.contains(&key) {
            return second;
        }
        seen.push(key);
        let found = self.through_globs(m, name, segs, as_mod, seen, second);
        seen.pop();
        found
    }

    fn through_globs(&self, m: usize, name: &String, segs: &[String], as_mod: bool, seen: &mut Vec<(usize, String, bool)>, second: Option<Found>) -> Option<Found> {
        let mut second = second;
        for g in &self.list[m].globs {
            // `use std::thread::*;`
            let of = &g.path[g.path.len() - 1];
            let from_std = g.std > 0;
            if from_std && segs.len() == 1 && self.std_fns.contains(&format!("{}::{}", of, name)) {
                second = second.or(Some(Found::Item(vec![of.clone(), name.clone()])));
                continue;
            }
            // There is another Weak in std, another Ordering, and more than one Error.
            let one = match (of.as_str(), name.as_str()) {
                ("fmt", "Error") if segs.len() == 1 => Some(vec!["FmtError".to_string()]),
                ("fmt", "Result") if segs.len() == 1 && !self.want_value.get() => Some(vec![of.clone(), name.clone()]),
                ("sync", "Weak") | ("atomic", "Ordering") if segs.len() == 1 => Some(vec![of.clone(), name.clone()]),
                ("sync", "atomic") if segs.len() > 1 => Some([vec![of.clone()], segs.to_vec()].concat()),
                _ => None,
            };
            if let (true, Some(one)) = (from_std, one) {
                second = second.or(Some(Found::Item(one)));
                continue;
            }
            // `use std::iter::*;`, for the name of an iterator: here those are types only by way of their module.
            if from_std && name.starts_with(|c: char| c.is_uppercase()) && iter_item(of, name, &vec![con("_"), con("_")]).is_some() {
                second = second.or(Some(Found::Item([vec![of.clone()], segs.to_vec()].concat())));
                continue;
            }
            match self.lookup(m, &g.path, true, seen) {
                Some(Found::Module(target)) => {
                    if target != m && self.sees(m, target, name) {
                        let found = self.find(target, segs, as_mod, seen);
                        let from = &self.list[target];
                        if found.is_none() && self.want_value.get() && segs.len() == 1 && from.krate == self.main + 1 && from.path.contains("::arch::") && is_instruction(&g.path, name) {
                            // One that src/std/arch.rs does not have.
                            self.has_arch.set(true);
                            second = second.or(Some(Found::Item([vec!["arch".to_string(), from.path.clone()], segs.to_vec()].concat())));
                            continue;
                        }
                        if self.is_weak(&found) {
                            second = second.or(found);
                        } else if found.is_some() {
                            return found;
                        }
                    } else if target != m && segs.len() == 1 && self.hides_other(target, name) {
                        // (Two modules may have globs for each other.)
                        let key = (target, format!("*{}", name), as_mod);
                        if seen.contains(&key) {
                            continue;
                        }
                        seen.push(key);
                        let found = self.through_globs(target, name, segs, as_mod, seen, None);
                        seen.pop();
                        if found.is_some() && !self.is_weak(&found) {
                            return found;
                        }
                    }
                    // `use std::*;`, where most of std is no module of ours.
                    if self.main + 1 < self.crates.len() && target == self.crates[self.main + 1].root && STD_MODULES.contains(&name.as_str()) {
                        if segs == ["fmt", "Error"] {
                            return Some(Found::Item(vec!["FmtError".to_string()]));
                        }
                        return Some(Found::Item(segs.to_vec()));
                    }
                }
                Some(Found::Item(e)) => {
                    if e[0] == "arch" && self.want_value.get() && segs.len() == 1 && is_instruction(&e, name) {
                        self.has_arch.set(true);
                        second = second.or(Some(Found::Item([e, segs.to_vec()].concat())));
                        continue;
                    }
                    if e.len() > 1 && e[e.len() - 1] == "consts" && !float_const(false, name).is_empty() {
                        return Some(Found::Item(vec![e[e.len() - 2].clone(), "consts".to_string(), name.clone()]));
                    }
                    let known = match self.variants.get(&e[e.len() - 1]) {
                        Some(names) => names.contains(name),
                        None => false,
                    };
                    if known {
                        let mut out = vec![e[e.len() - 1].clone()];
                        out.extend(segs.to_vec());
                        return Some(Found::Item(out));
                    }
                    // `use super::Entry::Vacant`, where `super` has a `pub use std::collections::hash_map::*`.
                    if from_std && segs.len() == 2 && self.variants.get(name).is_some_and(|v| v.contains(&segs[1])) {
                        second = second.or(Some(Found::Item(segs.to_vec())));
                    }
                }
                // `use Ordering::*`, where the Ordering came with a `use std::sync::atomic::*`.
                None if g.path.len() == 1 && segs.len() == 1 && self.variants.get(&g.path[0]).is_some_and(|v| v.contains(name)) => {
                    return Some(Found::Item(vec![g.path[0].clone(), name.clone()]));
                }
                None => {}
            }
        }
        second
    }

    // Is the private item of that name a value where a type is wanted, or the other way round? Then what a glob import there
    // brings in is not hidden by it.
    fn hides_other(&self, target: usize, name: &str) -> bool {
        let t = &self.list[target];
        !t.globs.is_empty() && t.items.get(name).is_some_and(|c| if self.want_value.get() { self.no_value.contains(c) } else { self.values.contains(c) })
    }

    // Does a glob import in `m` bring in what `target` calls `name`?
    fn sees(&self, m: usize, target: usize, name: &str) -> bool {
        let t = &self.list[target];
        let vis = if let Some(v) = t.vis.get(name) {
            if let Some(u) = t.uses.get(name) { u.vis.max(*v) } else { *v }
        } else if let Some(u) = t.uses.get(name) {
            u.vis
        } else {
            return t.globs.iter().any(|g| self.reaches(m, target, g.vis)) || t.items.contains_key(name);
        };
        self.reaches(m, target, vis)
    }

    fn reaches(&self, m: usize, target: usize, vis: usize) -> bool {
        if vis == 2 || (vis == 1 && self.list[m].krate == self.list[target].krate) {
            return true;
        }
        let mut k = m;
        loop {
            if k == target {
                return true;
            }
            if self.list[k].parent == k || self.list[k].krate != self.list[target].krate {
                return false;
            }
            k = self.list[k].parent;
        }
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
            return self.macro_in(at, name, &mut Vec::new());
        }
        let mut k = m;
        loop {
            let found = self.macro_in(k, name, &mut Vec::new());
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

    fn macro_in(&self, m: usize, name: &String, seen: &mut Vec<(usize, String)>) -> Option<usize> {
        if seen.iter().any(|(k, n)| *k == m && n == name) {
            return None;
        }
        seen.push((m, name.clone()));
        let module = &self.list[m];
        if let Some(k) = module.macros.get(name) {
            return Some(*k);
        }
        let others = module.other_uses.get(name).into_iter().flatten();
        for u in [module.macro_uses.get(name), module.uses.get(name)].into_iter().flatten().chain(others) {
            let last = &u.path[u.path.len() - 1];
            if u.path.len() > 1 {
                if let Some(at) = self.module(m, &u.path[..u.path.len() - 1].to_vec()) {
                    let found = self.macro_in(at, last, seen);
                    if found.is_some() {
                        return found;
                    }
                }
            } else if last != name {
                // `pub use anyhow as format_err;`
                let found = self.find_macro(m, &vec![last.clone()]);
                if found.is_some() {
                    return found;
                }
            }
        }
        for g in &module.globs {
            if let Some(at) = self.module(m, &g.path) {
                let found = self.macro_in(at, name, seen);
                if found.is_some() {
                    return found;
                }
            }
        }
        None
    }

    // The macros at the root of a crate: its own, and what it passes on, as in `pub use darling_macro::*`.
    pub fn macros_at(&self, m: usize, by: usize, seen: &mut Vec<usize>) -> Vec<(String, usize)> {
        if seen.contains(&m) {
            return Vec::new();
        }
        seen.push(m);
        let module = &self.list[m];
        let mut out = Vec::new();
        for g in module.globs.iter().filter(|g| self.reaches(by, m, g.vis)) {
            if let Some(at) = self.module(m, &g.path) {
                out.extend(self.macros_at(at, by, seen));
            }
        }
        for (name, _) in module.macro_uses.iter().chain(&module.uses).filter(|(_, u)| self.reaches(by, m, u.vis)) {
            if let Some(id) = self.macro_in(m, name, &mut Vec::new()) {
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
fn import(path: Vec<String>, vis: usize) -> Import {
    let at = usize::from(path[0].starts_with("::"));
    let std = if path.get(at).is_some_and(|s| ["std", "core", "alloc"].contains(&s.as_str())) { at + 1 } else { 0 };
    Import { path, vis, std }
}

fn is_instruction(from: &Vec<String>, name: &str) -> bool {
    match from[from.len() - 1].as_str() {
        "x86" | "x86_64" => name.starts_with('_'),
        "arm" | "aarch64" => name.starts_with("__") || name.starts_with('v') && name.contains('_'),
        "wasm32" | "wasm64" => name.contains("x2_") || name.contains("x4_") || name.contains("x8_") || name.contains("x16_") || name.starts_with("v128_"),
        _ => false,
    }
}
