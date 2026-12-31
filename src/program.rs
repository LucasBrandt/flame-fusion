// The whole-program half of code generation: which functions exist, in how many versions, and
// what each version is called.
//
// Generic functions are compiled once per set of concrete types. Most of the time every version
// comes out as the same Ruby, and then only one is kept, under its own name. When they differ,
// they get suffixes (`largest_i32`), or the generic type splits into subclasses.
//
// Names are only settled at the end, so generated text refers to things by number:
//   \u{1}N\u{2}         the name of function instance N
//   \u{3}N\u{2}         the class for generic type N
//   \u{5}N\u{6}x\u{7}   x, turned into trait object N
use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::codegen::{Gen, Kind};
use crate::findings::ELSEWHERE;
use crate::infer::*;
use crate::facts::FORMATS;
use crate::library::is_lib_line;
use crate::names::*;
use crate::places::{plain, FIRST_MARK};
use crate::prelude::Missing;
use crate::unicode::in_name;

// See Gen::all_includes. The numbers say which impl it was.
#[derive(Default)]
struct Includes {
    by_name: HashMap<String, Vec<(usize, String)>>,
    all: Vec<(usize, String)>,
}

#[derive(Clone, Debug)]
pub struct Instance {
    pub callee: Callee,
    pub text: String,
    pub base: String,
    pub name: String,
    pub home: String,      // the Ruby class it lives in, or "" for a plain function
    pub self_args: String, // which version of a generic type it belongs to
    pub is_static: bool,
    pub consts: Vec<String>, // the constants its text mentions
}

#[derive(Clone, Debug)]
pub struct ConstJob {
    pub id: String,
    pub name: String,
    pub value: Expr,
    pub ty: Ty,
    pub env: HashMap<String, Ty>,
    pub at: Option<ConstAt>,
}

#[derive(Clone, Debug)]
pub struct TypeUse {
    pub canon: String,
    pub args: String,
}

#[derive(Clone, Debug)]
pub struct VTable {
    pub slots: Vec<Slot>,
    pub tag: String,
    pub traits: Vec<String>, // the trait of the object, and those above it
    pub force: bool,
    pub is_error: bool,
    pub is_any: bool,
    pub is_guard: bool, // what is in there is a guard itself, not the place that it leads to
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub base: String,
    pub instance: usize,
    pub native: &'static str, // or a method that Ruby or the runtime has anyway
    pub how: &'static str, // see `Rust::Dyn`
}

// Traits of std that say what for, and that a trait object can have: with their method, and what the runtime
// calls it for types of std's.
const PENDING: [char; 3] = ['\u{1}', '\u{3}', '\u{5}']; // what `resolve` fills in
const ITSELF: &str = "="; // what a slot has in `native` if the object inside is one that has the same slot
const ASKED_OF_ITERATORS: [&str; 5] = ["size_hint", "nth", "next_back", "nth_back", "len"];
const STD_SLOTS: [(&str, &str, &str); 4] = [("PartialEq", "eq", "=="), ("PartialOrd", "partial_cmp", "partial_cmp"), ("AsRef", "as_ref", "itself"), ("AsMut", "as_mut", "itself")];

// What hands a method that takes the cell of its `self` both.
pub fn on(c: &Callee) -> &'static str {
    if is_guard(&con_name(&c.self_ty)) { "Rust.within" } else { "Rust.on" }
}

const RUNTIME_TRAITS: [&str; 14] = [
    "Display", "Debug", "PartialEq", "PartialOrd", "Ord", "Hash", "Clone", "Iterator", "Drop", "Error", "Future",
    "Pointer", "DoubleEndedIterator", "ExactSizeIterator",
];

// What Ruby and the runtime ask an object for, whichever reference led there.
const BY_NAME: [&str; 6] = ["PartialEq", "PartialOrd", "Ord", "Hash", "Display", "Debug"];

// What leads to `t` as `by` leads to a type like it: `&t` for a `&Dog`.
fn held_by(by: &Ty, t: &Ty) -> Ty {
    match by {
        Ty::Ref(x) => ref_to(held_by(x, t)),
        Ty::RefMut(x) => mut_to(held_by(x, t)),
        Ty::Con(n, args) if unmark(by).is_some() => Ty::Con(n.clone(), std::iter::once(held_by(&args[0], t)).chain(args[1..].iter().cloned()).collect()),
        _ => t.clone(),
    }
}

// Can both be one type, whatever their parameters are?
fn may_meet(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Con(n, x), Ty::Con(m, y)) => n == m && x.len() == y.len() && x.iter().zip(y).all(|(x, y)| may_meet(x, y)),
        (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => may_meet(x, y),
        (Ty::Ref(_) | Ty::RefMut(_), Ty::Con(_, _)) | (Ty::Con(_, _), Ty::Ref(_) | Ty::RefMut(_)) | (Ty::Ref(_), Ty::RefMut(_)) | (Ty::RefMut(_), Ty::Ref(_)) => false,
        _ => true,
    }
}

// Of what else an iterator may do its own way, who in std goes by it. (By itself, of course, too.)
pub const UNSEEN: [(&str, &[&str]); 3] = [("eq", &["ne"]), ("partial_cmp", &["lt", "le", "gt", "ge"]), ("map", &["max_by_key", "min_by_key", "is_sorted_by_key"])];

// What std's other methods, its adapters and its collections call of an iterator, if that has its own.
pub const WAYS: [&str; 11] = ["fold", "rfold", "count", "last", "for_each", "reduce", "find", "rfind", "find_map", "all", "is_sorted_by"];

// Whether a class that is not the program's may have constants in it. Most of Ruby's own have none.
fn has_names(home: &str) -> bool {
    home.starts_with("Rust::") || home.starts_with("Std::") || home == "Float"
}

// Writes `Name` as `::Name` for these names, wherever they are code and not text.
fn unhide(text: &str, names: &Vec<String>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut open: Vec<char> = Vec::new(); // the strings and `#{` we are in
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let quoted = open.last() == Some(&'"');
        if quoted && c == '\\' && i + 1 < chars.len() {
            out.push(c);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if quoted && c == '#' && i + 1 < chars.len() && chars[i + 1] == '{' {
            open.push('{');
            out.push_str("#{");
            i += 2;
            continue;
        }
        if c == '"' {
            if quoted {
                open.pop();
            } else {
                open.push('"');
            }
        } else if !quoted && c == '{' {
            open.push('{');
        } else if !quoted && c == '}' {
            open.pop();
        } else if !quoted && (c.is_alphabetic() || c == '_') {
            let mut end = i;
            while end < chars.len() && in_name(chars[end]) {
                end += 1;
            }
            let word: String = chars[i..end].iter().collect();
            let free = i == 0 || ![':', '.', '@', '$'].contains(&chars[i - 1]);
            let key = end < chars.len() && chars[end] == ':' && !(end + 1 < chars.len() && chars[end + 1] == ':');
            if free && !key && names.contains(&word) {
                out.push_str("::");
            }
            out.push_str(&word);
            i = end;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn number_after(s: &str, from: usize) -> (usize, usize) {
    let end = from + s[from..].find('\u{2}').unwrap();
    (s[from..end].parse().unwrap(), end + 1)
}

// Is there a `MaybeUninit<MaybeUninit<MaybeUninit<..>>>` in this type?
fn overly_uninit(t: &Ty, depth: usize) -> bool {
    match t {
        Ty::Con(n, args) => {
            let depth = if n == "MaybeUninit" { depth + 1 } else { 0 };
            depth > 2 || args.iter().any(|a| overly_uninit(a, depth))
        }
        Ty::Ref(x) | Ty::RefMut(x) => overly_uninit(x, 0),
        _ => false,
    }
}

// The class, if this is `Class[..]` and nothing else.
fn one_object(made: &str) -> Option<&str> {
    let (class, _) = made.split_once('[')?;
    if class.is_empty() || !made.ends_with(']') || class.contains(|c: char| c == '(' || c == '"' || c == '.' || c.is_whitespace()) {
        return None;
    }
    let mut depth = 0;
    for (i, c) in made.char_indices() {
        if c == '[' {
            depth += 1;
        }
        if c == ']' {
            depth -= 1;
            if depth == 0 && i + 1 < made.len() {
                return None;
            }
        }
    }
    Some(class)
}

// The functions a piece of text refers to.
fn mentions(text: &str) -> Vec<usize> {
    text.split('\u{1}').skip(1).filter_map(|s| s[..s.find('\u{2}')?].parse().ok()).collect()
}

const LONGEST: usize = 120; // letters of a type in a name

impl Gen {
    fn register(&mut self, p: &Program, user: bool) {
        self.cx.reading = true;
        self.cx.own_from = self.cx.sigs.len();
        self.register_all(p, user);
        self.tell_apart();
        self.cx.reading = false;
        if user {
            self.cx.infer_wanted();
        }
        self.cx.name_constants(true);
    }

    fn register_all(&mut self, p: &Program, user: bool) {
        let none = Vec::new();
        // What a signature can mention comes before the signatures: constants, and what impls say
        // about associated types.
        for c in &p.consts {
            if let Some(v) = &c.value {
                self.cx.const_vals.insert(c.name.clone(), v.clone());
            }
        }
        for f in p.fns.iter().filter(|f| f.is_const) {
            self.cx.const_fns.insert(f.name.clone(), std::rc::Rc::clone(f));
        }
        for im in &p.impls {
            self.register_impl(im, user, true);
        }
        for f in &p.fns {
            self.cx.open(&none, &unit());
            let user = user && !(is_lib_line(f.line) && (f.body.is_none() || !f.rb.is_empty()));
            let id = self.cx.add_sig(f, "", "", &Vec::new(), &none, user, false);
            // Inside a class, `total()` would find a method or field called `total` first.
            let name = if f.name == "crate::main" { "macro_main".to_string() } else { free_ident(&f.name) };
            self.cx.rnames[id] = if name != "main" && self.members.contains(&name) { format!("fn_{}", name) } else { name };
        }
        for t in &p.traits {
            self.cx.open(&t.generics, &Ty::Param("Self".to_string()));
            let targs = t.generics.iter().map(|g| Ty::Param(g.name.clone())).collect();
            for f in &t.fns {
                let id = self.cx.add_sig(f, &t.name, &t.name, &targs, &t.generics, user, true);
                self.cx.rnames[id] = self.slot_name(&t.name, &f.name);
            }
            for c in &t.consts {
                let ty = self.cx.lower(&c.ty);
                let key = format!("{}::{}", t.name, c.name);
                self.cx.consts.insert(key.clone(), ty);
                if let Some(v) = &c.value {
                    let at = ConstAt { key: key.clone(), trait_name: t.name.clone(), trait_args: Vec::new(), asked: Vec::new(), self_ty: unit(), bounds: self.cx.lower_bounds(&t.generics, true), in_trait: true };
                    self.cx.const_list.entry(c.name.clone()).or_insert_with(Vec::new).push(at);
                    self.cx.const_vals.insert(key, v.clone());
                }
            }
        }
        for im in &p.impls {
            self.register_impl(im, user, false);
        }
        self.cx.open(&none, &unit());
        for c in &p.consts {
            let ty = self.cx.lower(&c.ty);
            self.cx.consts.insert(c.name.clone(), ty);
            if c.is_static {
                self.statics.insert(c.name.clone());
            }
            if c.is_mut {
                self.globals.insert(c.name.clone());
            }
        }
    }

    // Two rounds: first the facts about an impl, then its methods.
    fn register_impl(&mut self, im: &ImplDef, user: bool, facts: bool) {
        let written = con_name(&im.self_ty);
        self.cx.open(&im.generics, &unit());
        let pseudo = ["Int", "UInt", "Float", "Any", "PtrTo"].contains(&written.as_str()) && !user;
        // Functions of Box itself; its methods are those of what is in it.
        let of_box = is_mark(&im.self_ty, "Box") && !user;
        let self_ty = if pseudo { Ty::Param("Self".to_string()) } else { self.cx.lower(&im.self_ty) };
        self.cx.open(&im.generics, &self_ty);
        let owner = if of_box { "Box".to_string() } else if pseudo { written } else { owner_key(&self_ty) };
        let trait_name = match &im.trait_ty {
            Some(t) => con_name(t),
            None => String::new(),
        };
        let targs = match &im.trait_ty {
            Some(Ty::Con(_, args)) => args.iter().map(|a| self.cx.lower(a)).collect(),
            _ => Vec::new(),
        };
        if !facts {
            for f in &im.fns {
                let user = user && !(is_lib_line(f.line) && (f.body.is_none() || !f.rb.is_empty()));
                // An impl for Box<T> is looked up as one, though its methods live in T's class.
                let key = if user { key_of(&self_ty) } else { owner.clone() };
                let id = self.cx.add_sig(f, &key, &trait_name, &targs, &im.generics, user, false);
                if user {
                    self.name_method(id, f, &owner, &trait_name, im);
                }
            }
            return;
        }
        for c in &im.consts {
            let ty = self.cx.lower(&c.ty);
            // Two traits, or two impls of one, can each give a type an `ID`.
            let mut key = format!("{}::{}", con_name(&self_ty), c.name);
            if self.cx.consts.contains_key(&key) {
                key = format!("{}_{}", key, self.label(&im.trait_ty.as_ref().map(|t| show(t)).unwrap_or_default()).to_uppercase());
            }
            let base = key.clone();
            let mut n = 2;
            while self.cx.consts.contains_key(&key) {
                key = format!("{}_{}", base, n);
                n += 1;
            }
            self.cx.consts.insert(key.clone(), ty);
            let at = ConstAt { key: key.clone(), trait_name: trait_name.clone(), trait_args: targs.clone(), asked: Vec::new(), self_ty: self_ty.clone(), bounds: self.cx.lower_bounds(&im.generics, true), in_trait: false };
            self.cx.const_list.entry(c.name.clone()).or_insert_with(Vec::new).push(at);
            if let Some(v) = &c.value {
                self.cx.const_vals.insert(key, v.clone());
            }
        }
        if !trait_name.is_empty() {
            self.cx.add_impl(im, &trait_name, &self_ty, user);
        }
    }

    // The name a trait method has inside every class that implements the trait. Two traits that
    // share a method name must not overwrite each other when one type implements both.
    fn slot_name(&self, trait_name: &str, method: &str) -> String {
        if self.clashes.contains(&format!("{}::{}", trait_name, method)) {
            return format!("{}_{}", label(trait_name), method);
        }
        if self.core_traits.contains(trait_name) { self.core_method(method) } else { method_ident(method) }
    }

    fn core_method(&self, name: &str) -> String {
        if self.cx.low && OF_POINTERS.contains(&name) { format!("x_{}", name) } else { core_method_ident(name) }
    }

    fn find_clashes(&mut self, p: &Program) {
        for t in &p.traits {
            let args = t.generics.iter().map(|g| Ty::Param(g.name.clone())).collect::<Vec<_>>();
            let mut seen: HashMap<String, String> = HashMap::new();
            let mut todo = vec![(t.name.clone(), args)];
            for _ in 0..100 {
                let Some((tr, args)) = todo.pop() else { break };
                let shown = args.iter().filter(|a| !crate::parser::is_binding(a)).map(show).collect::<Vec<_>>().join(", ");
                if seen.insert(tr.clone(), shown.clone()).is_some_and(|other| other != shown) {
                    self.doubled.insert(tr.clone());
                }
                todo.extend(self.cx.supers_of(&tr, &args));
            }
        }
        for s in &p.structs {
            self.members.extend(s.fields.iter().map(|f| ident(&f.name)));
        }
        for e in &p.enums {
            for v in &e.variants {
                self.members.extend(v.fields.iter().map(|f| ident(&f.name)));
            }
        }
        // A trait that also covers Ruby's own classes has to stay clear of their methods.
        for im in &p.impls {
            if let Some(t) = &im.trait_ty {
                if !self.cx.is_user(&con_name(&im.self_ty)) {
                    self.core_traits.insert(con_name(t));
                }
            }
        }
        for f in p.impls.iter().flat_map(|i| i.fns.iter()).chain(p.traits.iter().flat_map(|t| t.fns.iter())) {
            self.members.insert(method_ident(&f.name));
        }
        let mut seen: HashMap<String, String> = HashMap::new();
        for t in &p.traits {
            for f in &t.fns {
                match seen.get(&f.name) {
                    Some(other) => {
                        self.clashes.insert(format!("{}::{}", t.name, f.name));
                        self.clashes.insert(format!("{}::{}", other, f.name));
                    }
                    None => {
                        seen.insert(f.name.clone(), t.name.clone());
                    }
                }
            }
        }
        // What std's Iterator asks a type for by these names is no method of another trait, nor one of the type's own.
        let named = |tr: &str| p.impls.iter().filter(|im| im.trait_ty.as_ref().is_some_and(|t| is_con(t, tr))).map(|im| con_name(&im.self_ty)).collect::<HashSet<String>>();
        self.iterators = named("Iterator");
        if !self.iterators.is_empty() {
            for im in &p.impls {
                let Some(t) = im.trait_ty.as_ref().map(con_name).filter(|t| self.cx.own_trait(t)) else { continue };
                let name = con_name(&im.self_ty);
                if self.iterators.contains(&name) || im.generics.iter().any(|g| g.name == name) {
                    self.clashes.extend(ASKED_OF_ITERATORS.iter().filter(|f| seen.contains_key(**f)).map(|f| format!("{}::{}", t, f)));
                }
            }
        }
        // A default method comes from a module, and the reader of a field `id` would hide its `id`.
        let mut fields: HashMap<&str, HashSet<&str>> = HashMap::new();
        for s in &p.structs {
            fields.entry(s.name.as_str()).or_default().extend(s.fields.iter().map(|f| f.name.as_str()));
        }
        for e in &p.enums {
            fields.entry(e.name.as_str()).or_default().extend(e.variants.iter().flat_map(|v| v.fields.iter().map(|f| f.name.as_str())));
        }
        let traits: HashMap<&str, &TraitDef> = p.traits.iter().map(|t| (t.name.as_str(), t)).collect();
        for im in &p.impls {
            if im.trait_ty.is_none() {
                for f in &im.fns {
                    if let Some(t) = seen.get(&f.name) {
                        self.clashes.insert(format!("{}::{}", t, f.name));
                    }
                }
            }
            if let Some(def) = im.trait_ty.as_ref().and_then(|t| traits.get(con_name(t).as_str())) {
                let name = con_name(&im.self_ty);
                let blanket = im.generics.iter().any(|g| g.name == name);
                for f in def.fns.iter().filter(|f| f.body.is_some() && im.fns.iter().all(|g| g.name != f.name)) {
                    if blanket && fields.values().any(|l| l.contains(f.name.as_str())) || fields.get(name.as_str()).is_some_and(|l| l.contains(f.name.as_str())) {
                        self.clashes.insert(format!("{}::{}", def.name, f.name));
                    }
                }
            }
        }
    }

    // `impl PartialEq for &Dog` (or Box<Dog>): then Dog has none of its own, or it would have two with what std has for every `&T`.
    // So what Ruby asks the Dog for by name, wherever it is, can be this one: it is the same object. But only if there is one for all
    // that lead to it, and not if the `&mut` leads to something that needs a cell for that.
    fn is_lent(&mut self, id: usize, trait_name: &str, line: usize) -> bool {
        let t = &self.cx.sigs[id].self_ty;
        if !matches!(t, Ty::Ref(_) | Ty::RefMut(_)) && unmark(t).is_none() {
            return false;
        }
        let t = t.clone();
        let bare = strip(&t);
        let n = con_name(&bare);
        if !self.cx.is_user(&n) && !is_dyn(&bare) {
            return false;
        }
        let other = |i: &&ImplInfo| i.user && i.self_ty != t && con_name(&i.self_ty) == n && i.args.iter().all(|a| *a == i.self_ty) && may_meet(&strip(&i.self_ty), &bare);
        if let Some(i) = self.cx.impls.get(trait_name).and_then(|l| l.iter().find(other)) {
            die(line, &format!("`{}` for `{}` and another for `{}` are not supported: here both are the same object", trait_name, show(&t), show(&i.self_ty)));
        }
        if self.cx.derives(&n, trait_name) {
            die(line, &format!("`{}` for `{}` next to a derived one is not supported", trait_name, show(&t)));
        }
        if matches!(behind_refs(&t), Ty::RefMut(_)) && self.kind(&bare) == Kind::Value {
            die(line, &format!("`{}` for `{}` is not supported, where that is a cell", trait_name, show(&t)));
        }
        let name = BY_NAME.iter().find(|x| **x == trait_name).unwrap();
        self.for_refs.entry(n).or_insert_with(Vec::new).push((name, t));
        true
    }

    fn name_method(&mut self, id: usize, f: &FnDef, owner: &str, trait_name: &str, im: &ImplDef) {
        let with_itself = im.trait_ty.as_ref().is_some_and(|t| payload(t).iter().all(|a| con_name(a) == "Self" || show(a) == show(&im.self_ty)));
        let lent = with_itself && BY_NAME.contains(&trait_name) && !is_lib_line(im.line) && self.is_lent(id, trait_name, im.line);
        if owner.trim_start_matches("&mut ").trim_start_matches('&').starts_with("dyn ") {
            // The class is Object, so the name has to say whose method it is.
            self.cx.rnames[id] = format!("{}_on_{}", method_ident(&f.name), label(owner));
            return;
        }
        let by_ref = owner.starts_with('&');
        if trait_name.starts_with("Partial") && !is_lib_line(im.line) {
            let borrowed = |t: &Ty| matches!(t, Ty::Ref(_) | Ty::RefMut(_));
            self.eq_by_ref = self.eq_by_ref || borrowed(&self.cx.sigs[id].self_ty) || self.cx.sigs[id].trait_args.iter().any(borrowed);
        }
        let on_user = self.cx.is_user(owner) || lent && !["Display", "Debug", "Hash"].contains(&trait_name);
        let op = if on_user { operator(trait_name) } else { "" };
        let base = match (trait_name, f.name.as_str()) {
            ("Display", _) => "fmt".to_string(),
            ("Debug", _) => "fmt_debug".to_string(),
            ("LowerHex", _) => "fmt_x".to_string(),
            ("UpperHex", _) => "fmt_X".to_string(),
            ("Binary", _) => "fmt_b".to_string(),
            ("Octal", _) => "fmt_o".to_string(),
            ("LowerExp", _) => "fmt_e".to_string(),
            ("UpperExp", _) => "fmt_E".to_string(),
            ("Pointer", _) => "fmt_p".to_string(),
            ("Clone", "clone") => "deep_dup".to_string(),
            // An enum's `&mut self` is the cell it lives in, and it may put something else there.
            ("Drop", _) if self.cx.enums.contains_key(owner) => "drop_in!".to_string(),
            ("Drop", _) => "drop!".to_string(),
            ("Hash", _) => "hash_into".to_string(),
            ("Iterator", "next") => "next".to_string(),
            // `impl Iterator for &mut Words`
            ("Iterator" | "DoubleEndedIterator" | "ExactSizeIterator", _) if by_ref && self.cx.is_user(owner.trim_start_matches("&mut ")) => method_ident(&f.name),
            ("Error", "description" | "cause") => format!("{}!", f.name), // many have a field of that name
            ("Error", _) | ("Ord", "cmp") | ("PartialOrd", "partial_cmp") => f.name.clone(),
            ("PartialEq", "ne") if on_user => "!=".to_string(),
            ("PartialOrd", "lt") if on_user => "<".to_string(),
            ("PartialOrd", "le") if on_user => "<=".to_string(),
            ("PartialOrd", "gt") if on_user => ">".to_string(),
            ("PartialOrd", "ge") if on_user => ">=".to_string(),
            _ => {
                if !op.is_empty() {
                    op.to_string()
                } else if self.cx.traits.contains_key(trait_name) {
                    self.slot_name(trait_name, &f.name)
                } else if trait_name.is_empty() && ASKED_OF_ITERATORS.contains(&f.name.as_str()) && self.iterators.contains(owner) {
                    format!("own_{}", f.name)
                } else if on_user {
                    method_ident(&f.name)
                } else {
                    self.core_method(&f.name)
                }
            }
        };
        self.cx.rnames[id] = base.clone();
        // From<A> and From<B>, or `V * f64` and `V * V`: one Ruby name each.
        let mut bare = owner.replace("&mut ", "").replace("&", "");
        if bare.starts_with("Range") && !self.cx.is_user(&bare) {
            bare = "Range".to_string();
        }
        let key = format!("{}::{}::{}", core_or_user(self.cx.is_user(&bare), &bare), base, f.self_kind == SelfKind::Static);
        let ids = self.rnames.entry(key.clone()).or_insert_with(Vec::new);
        ids.push(id);
        let count = ids.len();
        let foreign = trait_name == "PartialEq" || trait_name == "PartialOrd";
        // `impl<S: AsRef<str>, T: AsRef<str>> PartialEq<T> for Name<S>`: another Name is a T, too.
        let any = im.trait_ty.as_ref().is_some_and(|t| payload(t).iter().any(|a| im.generics.iter().any(|g| g.name == con_name(a) && !tells(&im.self_ty, &g.name))));
        if foreign && !any && im.trait_ty.as_ref().map(|t| payload(t).iter().any(|a| con_name(a) != "Self" && (con_name(a) != con_name(&self.cx.sigs[id].self_ty) || matches!(a, Ty::Ref(_) | Ty::RefMut(_)) != by_ref))).unwrap_or(false) {
            // `impl PartialEq<Other>`, or `PartialEq<&Name> for Name`: `==` itself belongs to Self against Self.
            let shown = show(&self.cx.sigs[id].params[0]);
            let refs = if by_ref { "from_ref_" } else if shown.starts_with("&&") { "ref_" } else { "" };
            let arg = format!("{}{}", refs, self.label(&shown));
            self.cx.rnames[id] = format!("{}_{}", f.name, arg);
            return;
        }
        let plain_eq = base == "==" && im.trait_ty.as_ref().map(|t| payload(t).is_empty()).unwrap_or(false);
        if count > 1 && !plain_eq && !base.starts_with("drop") {
            self.unnamed.insert(key, (count, base, on_user, by_ref));
        }
    }

    // Names for methods that would otherwise all go by one, once all of them are known: for some there are hundreds.
    fn tell_apart(&mut self) {
        for (key, (count, base, on_user, by_ref)) in std::mem::take(&mut self.unnamed) {
            let ids: Vec<usize> = self.rnames[&key][..count].to_vec();
            // `impl Iterator for Zip<(A, B)>` and for `Zip<(A, B, C)>` never meet: each version of the
            // class gets its own `next`.
            let versions: Vec<Option<(String, Vec<String>, String)>> = ids.iter().map(|i| {
                let s = &self.cx.sigs[*i];
                let one = on_user && !by_ref && !is_own(&s.self_ty);
                one.then(|| (s.trait_name.clone(), s.trait_args.iter().map(|t| show(t)).collect(), show(&s.self_ty)))
            }).collect();
            let mut used: HashSet<String> = HashSet::new();
            for (at, i) in ids.iter().enumerate() {
                let i = *i;
                let apart = versions[at].as_ref().is_some_and(|(of, args, me)| {
                    versions.iter().enumerate().all(|(k, v)| k == at || v.as_ref().is_some_and(|(o, a, it)| !self.cx.sigs[ids[k]].owner.starts_with('&') && o == of && a == args && it != me))
                });
                if apart {
                    self.cx.rnames[i] = base.clone();
                    continue;
                }
                let s = &self.cx.sigs[i];
                // Ruby's own operators and collections go by these names.
                if ["==", "partial_cmp"].contains(&self.cx.rnames[i].as_str()) && s.params.first() == Some(&ref_to(s.self_ty.clone())) {
                    continue;
                }
                let arg = match (s.params.first(), on_user || by_ref) {
                    (Some(t), true) => show(t),
                    _ => show(&s.self_ty),
                };
                let lead = if s.owner.starts_with('&') { "ref_" } else { "" };
                let first = if arg.starts_with('&') && lead == "ref_" { "ref_" } else { "" };
                let mut name = format!("{}_{}{}{}", method_ident(&s.name), lead, first, self.label(&arg));
                if used.contains(&name) && !s.trait_args.is_empty() {
                    // `Distribution<u32>` and `Distribution<u64>` both sample from an `&mut R`.
                    let of: Vec<String> = s.trait_args.iter().map(|t| self.label(&show(t))).collect();
                    name = format!("{}_{}", method_ident(&s.name), of.join("_"));
                }
                let plain = name.clone();
                let mut n = 2;
                while !used.insert(name.clone()) {
                    name = format!("{}_{}", plain, n);
                    n += 1;
                }
                self.cx.rnames[i] = name;
            }
        }
    }

    // ---- instances ----

    // An impl for one of std's iterators, for which it is not known that this is the one.
    fn refuse_rivals(&self, c: &Callee) {
        let sig = &self.cx.sigs[c.sig];
        let Ty::Con(n, a) = unborrowed(&c.self_ty) else { return };
        if n != "Iter" || a.len() > 2 || !sig.user || sig.in_trait {
            return;
        }
        let rival = |id: &usize| *id != c.sig && self.cx.sigs[*id].trait_name == sig.trait_name && self.cx.matches(&self.cx.sigs[*id].self_ty, &c.self_ty, &mut HashMap::new());
        if self.cx.under("Iter", &sig.name).iter().any(rival) {
            die(self.line, &format!("cannot tell which of std's iterators this is, and `{}` is not the same for all of them", sig.name));
        }
    }

    // `impl Tr for *const T` and `impl Tr for *mut T`: a type here does not say which pointer it is, as long as nobody has to
    // know. Nor is there a difference between `dyn Error` and `dyn Error + Send`, a `Pin<&mut T>` and a `&mut T`, or function types
    // with other lifetimes. If the two do the same, as they mostly do, that is no matter.
    fn tell_twins(&mut self, id: usize) {
        if self.cx.fine && tells_apart() || !self.cx.sigs[id].user || !self.only_one.insert(id) {
            return;
        }
        let sig = &self.cx.sigs[id];
        if sig.in_trait || sig.trait_name.is_empty() {
            return;
        }
        let all = self.cx.under(&sig.owner, &sig.name);
        for i in self.cx.impls.get(&sig.trait_name).into_iter().flatten() {
            // One that leaves this method to the trait does something else.
            let twin = i.user && name_in(&i.self_ty) == name_in(&sig.self_ty) && (i.self_ty != sig.self_ty || i.args != sig.trait_args) && alike(&i.self_ty, &i.args, self.cx.low) == alike(&sig.self_ty, &sig.trait_args, self.cx.low);
            if twin && !all.iter().any(|s| self.cx.sigs[*s].trait_name == sig.trait_name && self.cx.sigs[*s].self_ty == i.self_ty && self.cx.sigs[*s].trait_args == i.args) {
                finer(APART);
            }
        }
        for i in all {
            let s = &self.cx.sigs[i];
            if i != id && !s.in_trait && s.trait_name == sig.trait_name && alike(&s.self_ty, &s.trait_args, self.cx.low) == alike(&sig.self_ty, &sig.trait_args, self.cx.low) && (self.gist(i) != self.gist(id) || alike(&s.ret, &s.params, self.cx.low) != alike(&sig.ret, &sig.params, self.cx.low)) && !self.passes_on(i) && !self.passes_on(id) {
                finer(APART);
            }
        }
    }

    // The same for `<*mut T>::NAME`.
    pub fn tell_twin_consts(&self, at: &ConstAt, name: &str) {
        if tells_apart() || at.in_trait || at.trait_name.is_empty() {
            return;
        }
        let what = |key: &String| self.cx.const_vals.get(key).map(|v| gist_of(v));
        for c in &self.cx.const_list[name] {
            if c.key != at.key && !c.in_trait && c.trait_name == at.trait_name && alike(&c.self_ty, &c.trait_args, self.cx.low) == alike(&at.self_ty, &at.trait_args, self.cx.low) && what(&c.key) != what(&at.key) {
                finer(APART);
            }
        }
    }

    fn passes_on(&self, id: usize) -> bool {
        hands_on(&self.cx.defs[id])
    }

    fn gist(&self, id: usize) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(b) = &self.cx.defs[id].body {
            walk_block(b, &mut |e| out.push(gist_part(e)));
        }
        out
    }

    pub fn instance(&mut self, c: &Callee) -> usize {
        let args: Vec<String> = c.args.iter().map(|a| show(a)).collect();
        let key = format!("{}|{}|{}", c.sig, args.join(","), show(&c.self_ty));
        if let Some(i) = self.by_key.get(&key) {
            return *i;
        }
        let sig = self.cx.sigs[c.sig].clone();
        if self.cx.iter_kinds {
            self.refuse_rivals(c);
        }
        let own = strip(&c.self_ty);
        let name = con_name(&own);
        let outside = self.found.move_to(ELSEWHERE);
        // A clone may panic, and then those made for the same list are to go.
        self.tidies = self.tidies || self.any_drop && sig.name == "clone" && sig.trait_name == "Clone" && sig.user && !crate::library::is_lib(&name);
        // `speak` of a trait object is whatever is in it; a Box of one may have a `speak` of its own.
        // (And a `&mut Box<dyn Read>` is a cell, unlike the object in there, which may have been given the same method.)
        let own_impl = is_own(&c.self_ty) || matches!(&c.self_ty, Ty::RefMut(x) if is_boxed_dyn(x)) || !is_dyn(&c.self_ty) && (!sig.in_trait || self.cx.borrow_has_its_own(&c.self_ty, &sig.trait_name));
        let of_box = is_own(&strip(&c.self_ty));
        let rname = self.cx.rnames[c.sig].clone();
        let base = if own_impl && sig.user && rname.ends_with(in_name) && name.starts_with("dyn ") {
            format!("{}_on_{}", rname, if is_own(&c.self_ty) { "box" } else if of_box { "box_ref" } else { "ref" })
        } else if self.cx.beside_table(c) || self.is_for_all(c) && rname.ends_with(in_name) {
            format!("{}_on_{}", rname, label(&name)) // in Object, next to those of what is in the box
        } else {
            rname
        };
        let in_cell = if self.cx.low && sig.self_kind != SelfKind::Static { self.cell_types(&self.cx.exact(&c.self_ty)) } else { Vec::new() };
        if !in_cell.is_empty() && self.has_for_ref(&c.self_ty, &sig.trait_name) && (!["fmt", "fmt_debug", "hash_into"].contains(&base.as_str()) || self.instances.iter().any(|x| x.home == "Rust::Cellular" && x.base == base && x.self_args != show(&own))) {
            // All cells have one `==`, that of what is in them, and it could not say where that is. Nor can two types have a `fmt` there.
            die(self.line, &format!("`{}` for `{}` is not supported in a program that asks where a `{}` is", sig.trait_name, show(&sig.self_ty), name));
        }
        // Not what a bare number has by that name: both can be asked of a number, see `on_cells`.
        let base = if in_cell.is_empty() || !sig.user || RUNTIME_TRAITS.contains(&sig.trait_name.as_str()) || !base.ends_with(in_name) {
            base
        } else {
            let mut at = format!("{}_at", base);
            while self.cx.rnames.contains(&at) {
                at.push('_');
            }
            at
        };
        let (home, self_args) = if sig.owner.is_empty() {
            (String::new(), String::new())
        } else if !in_cell.is_empty() {
            // `impl Trait for &T`, where a reference to a number is a place: whatever that is.
            ("Rust::Cellular".to_string(), show(&own))
        } else if leads_to_held(unpinned(&c.self_ty)) {
            (self.core_home(HELD), show(&own))
        } else if self.cx.is_user(&name) {
            (name, self.args_in(&own))
        } else {
            (self.core_home(&name), show(&own))
        };
        if home == "Rust::Cellular" {
            let class = if leads_to_held(&self.cx.exact(&c.self_ty)) { self.core_home(HELD) } else if self.cx.is_user(&con_name(&own)) { self.class_ref(&own) } else { self.core_home(&con_name(&own)) };
            let cell = in_cell.iter().fold("self".to_string(), |x, t| format!("Rust::Ptr.temp({}, {}).cell", self.type_ref(t), x));
            self.on_cells.push((self.instances.len(), class, cell));
        }
        self.found.move_to(outside);
        let id = self.instances.len();
        let owner = if sig.owner.is_empty() { String::new() } else { format!("{}::", show(&c.self_ty)) };
        asked_for(if args.is_empty() { format!("{}{}", owner, sig.name) } else { format!("{}{} for {}", owner, sig.name, args.join(", ")) });
        self.by_key.insert(key, id);
        self.instances.push(Instance {
            callee: c.clone(),
            text: String::new(),
            base: base.clone(),
            name: base,
            home,
            self_args,
            is_static: sig.self_kind == SelfKind::Static,
            consts: Vec::new(),
        });
        self.queue.push(id);
        id
    }

    // `impl<T: ?Sized> Tr for T`, for a `dyn Shape`: not what the object in there has by that name, unless Tr is in its table.
    fn is_for_all(&self, c: &Callee) -> bool {
        let sig = &self.cx.sigs[c.sig];
        let object = con_name(&c.self_ty);
        is_dyn(&c.self_ty) && sig.user && !sig.in_trait && !sig.trait_name.is_empty() && !is_dyn(&sig.self_ty) && !self.cx.trait_reaches(&object[4..], &sig.trait_name)
    }

    pub fn name_ref(&mut self, c: &Callee) -> String {
        self.tell_twins(c.sig);
        format!("\u{1}{}\u{2}", self.instance(c))
    }

    // The Ruby class of a user type.
    pub fn class_ref(&mut self, t: &Ty) -> String {
        let (name, args) = match t {
            Ty::Con(n, a) => (n.clone(), a.clone()),
            _ => (con_name(t), Vec::new()),
        };
        if !self.cx.is_user(&name) {
            return core_class(&name);
        }
        self.use_type(t);
        if args.is_empty() {
            return type_name(&name);
        }
        let shown = self.args_in(t);
        let key = format!("{}<{}", name, shown);
        let at = match self.use_at.get(&key) {
            Some(at) => *at,
            None => {
                let at = self.type_uses.len();
                self.type_uses.push(TypeUse { canon: name, args: shown });
                self.use_at.insert(key, at);
                self.touch(t);
                at
            }
        };
        format!("\u{3}{}\u{2}", at)
    }

    fn args_in(&mut self, t: &Ty) -> String {
        let plain = args_of(t);
        let parts: Vec<String> = payload(t).iter().map(|a| show(&unlabelled(a, true))).collect();
        let shown = parts.join(", ");
        if shown != plain {
            let named = payload(t).iter().map(names_in).sum();
            self.by_closure.insert(shown.clone(), (plain, named));
        }
        shown
    }

    // Not everybody who knows a type knows which closures it is made of, or which of std's iterators. Where somebody
    // did not, all types that differ only in those are one class.
    fn merge_closures(&mut self) {
        if self.by_closure.is_empty() {
            return;
        }
        let known = std::mem::take(&mut self.by_closure);
        let all: Vec<(String, String)> = self.type_uses.iter().map(|u| (u.canon.clone(), u.args.clone())).chain(self.instances.iter().map(|i| (i.home.clone(), i.self_args.clone()))).collect();
        let mut most: HashMap<(String, String), (usize, usize)> = HashMap::new();
        for (name, args) in all {
            let (plain, n) = known.get(&args).cloned().unwrap_or((args, 0));
            let seen = most.entry((name, plain)).or_insert((n, n));
            *seen = (seen.0.min(n), seen.1.max(n));
        }
        let merged = |name: &str, args: &str| known.get(args).map(|(p, _)| p).filter(|p| most.get(&(name.to_string(), p.to_string())).is_some_and(|(a, b)| a != b)).cloned();
        for u in &mut self.type_uses {
            if let Some(p) = merged(&u.canon, &u.args) {
                u.args = p;
            }
        }
        self.use_at = self.type_uses.iter().enumerate().map(|(i, u)| (format!("{}<{}", u.canon, u.args), i)).collect();
        for i in &mut self.instances {
            if let Some(p) = merged(&i.home, &i.self_args) {
                i.self_args = p;
            }
        }
    }

    // The first mention of a type brings in what its class needs.
    pub fn use_type(&mut self, t: &Ty) {
        let t = strip(t);
        if self.used_types.insert(con_name(&t)) && args_of(&t).is_empty() && self.cx.is_user(&con_name(&t)) {
            self.touch(&t);
        }
    }

    // The runtime calls some methods behind our back (`{}`, `==`, `drop`), so once a type is
    // built, its implementations of those traits have to exist.
    // `{:x}` of a `t`. Unlike the others this is compiled only where somebody formats like that: the LowerHex of a
    // `GenericArray<u8, N>` makes a `GenericArray<u8, N + N>`, which has a LowerHex.
    pub fn formats_as(&mut self, tr: &str, t: &Ty) {
        let t = strip(&peel(t));
        if !self.formatted.insert(format!("{} {}", tr, show(&t))) {
            return;
        }
        self.for_all(|g| g.runtime_methods(tr, &t));
        for a in payload(&t) {
            self.formats_as(tr, &a); // of a Wrapping, a Ref
        }
    }

    // Ruby calls these by name, so they have to be there.
    fn runtime_methods(&mut self, tr: &str, t: &Ty) {
        let of = match t {
            Ty::Con(n, _) if self.cx.is_user(n) => n.clone(),
            _ => String::new(),
        };
        let mut wanted = Vec::new();
        if let Some(list) = self.trait_sigs.get(tr) {
            for id in list {
                if !of.is_empty() && !self.heads[*id].is_empty() && self.heads[*id] != of {
                    continue;
                }
                let s = &self.cx.sigs[*id];
                let mut map = HashMap::new();
                // `fn hash<H: Hasher>` is generic, but only ever meets one Hasher.
                let free = if tr == "Hash" { con("DefaultHasher") } else { unit() };
                if !s.user || (s.generics.len() != s.n_impl && tr != "Hash") || !self.cx.matches(&s.self_ty, t, &mut map) {
                    continue;
                }
                // `impl<A, B> PartialEq<Small<B>> for Small<A>`: Ruby's own `==` compares like with like.
                let own = s.generics.iter().all(|g| map.contains_key(g));
                if let (false, true, Some(rhs)) = (own, tr.starts_with("Partial"), s.trait_args.first()) {
                    let rhs = subst(rhs, &map);
                    if !self.cx.matches(&rhs, t, &mut map) {
                        continue;
                    }
                }
                if !own {
                    self.cx.settle_map(&s.bounds, &mut map); // `impl<O, F: Parser<Output = O>> Iterator for Words<F>`
                }
                // `()` can also mean that inference never found out; it gets the benefit of the doubt.
                // Not if it had to be a function or a pointer, though.
                let calls = |g: &String| s.bounds.iter().any(|b| b.name == *g && b.bounds.iter().any(|b| matches!(b, Ty::Fn(_, _)) || is_con(b, "Deref")));
                let known = map.iter().filter(|(g, t)| !is_unit(t) || calls(g)).map(|(g, t)| (g.clone(), t.clone())).collect();
                if self.cx.bounds_hold(&s.bounds, &known) {
                    let args = s.generics.iter().map(|g| map.get(g).cloned().unwrap_or(free.clone())).collect();
                    wanted.push(Callee { sig: *id, args, self_ty: t.clone() });
                }
            }
        }
        for c in wanted {
            self.instance(&c);
        }
    }

    // Those of WAYS that the program's iterator `t` has of its own, for whoever goes through it in Ruby. What they fold into is
    // a `()`: it cannot tell, and Ruby keeps the real thing in the closure.
    pub fn ways_of(&mut self, t: &Ty) -> Vec<(String, Callee)> {
        let Some(item) = self.cx.item_of(t).map(|x| self.cx.full(&x)) else { return Vec::new() };
        let mut found = Vec::new();
        for id in ["Iterator", "DoubleEndedIterator"].iter().flat_map(|tr| self.trait_sigs.get(*tr).cloned().unwrap_or_default()) {
            let s = self.cx.sigs[id].clone();
            let mut map = HashMap::new();
            if s.in_trait || !s.user || !WAYS.contains(&s.name.as_str()) || !self.cx.matches(&s.self_ty, t, &mut map) {
                continue;
            }
            let bool = con("bool");
            let given = match s.name.as_str() {
                "fold" | "rfold" => vec![unit(), Ty::Fn(vec![unit(), item.clone()], Box::new(unit()))],
                "for_each" => vec![Ty::Fn(vec![item.clone()], Box::new(unit()))],
                "reduce" => vec![Ty::Fn(vec![item.clone(), item.clone()], Box::new(item.clone()))],
                "find" | "rfind" => vec![Ty::Fn(vec![ref_to(item.clone())], Box::new(bool))],
                "find_map" => vec![Ty::Fn(vec![item.clone()], Box::new(con1("Option", unit())))],
                "all" => vec![Ty::Fn(vec![item.clone()], Box::new(bool))],
                "is_sorted_by" => vec![Ty::Fn(vec![ref_to(item.clone()), ref_to(item.clone())], Box::new(bool))],
                _ => Vec::new(),
            };
            for (p, x) in s.params.iter().zip(&given) {
                if let Ty::Param(name) = p {
                    map.insert(name.clone(), x.clone());
                }
            }
            self.cx.settle_map(&s.bounds, &mut map);
            let known = map.iter().map(|(g, t)| (g.clone(), t.clone())).collect();
            if self.cx.bounds_hold(&s.bounds, &known) {
                let args = s.generics.iter().map(|g| map.get(g).cloned().unwrap_or(unit())).collect();
                found.push((s.name.clone(), Callee { sig: id, args, self_ty: t.clone() }));
            }
        }
        found
    }

    fn touch(&mut self, t: &Ty) {
        self.for_all(|g| g.touch_all(t))
    }

    fn touch_all(&mut self, t: &Ty) {
        // The clone of an `Array<MaybeUninit<T>>` may be made in an `Array<MaybeUninit<MaybeUninit<T>>>`, which has a clone, too,
        // and so on for ever. Nobody comes that far without saying so, and what is said is compiled in any case.
        if self.cx.low && overly_uninit(t, 0) {
            return;
        }
        // So may an `Either<Pin<&mut A>, Pin<&mut B>>`, which is a future itself, in whose `poll` there are the same around a `&mut` more.
        let far = matches!(t, Ty::Con(_, args) if args.iter().any(|x| layers(&peel(x)) > 2));
        for tr in RUNTIME_TRAITS {
            if far && tr == "Future" {
                continue;
            }
            self.runtime_methods(tr, t);
        }
        for (tr, by) in self.for_refs.get(&con_name(t)).cloned().unwrap_or_default() {
            self.runtime_methods(tr, &held_by(&by, t));
        }
        let by_mut = self.cx.only_by_mut(&mut_to(t.clone()));
        if by_mut {
            self.runtime_methods("Iterator", &mut_to(t.clone()));
        }
        if self.own_ways && (by_mut || self.cx.is_user(&con_name(t)) && self.cx.has_impl(t, "Iterator")) {
            self.iter_glue(&if by_mut { mut_to(t.clone()) } else { t.clone() });
        }
        if self.needs_drop(t) {
            self.drop_glue(t);
        }
        if self.cx.is_user(&con_name(t)) {
            self.clone_glue(t);
        }
    }

    // The name under which a trait object has a method that its trait calls `base`.
    pub fn slot_of(&self, trait_name: &str, args: &[Ty], base: &str) -> String {
        if !self.doubled.contains(trait_name) {
            return base.to_string();
        }
        let count = self.cx.traits[trait_name].generics.len().min(args.len());
        let of: Vec<String> = args[..count].iter().map(show).collect();
        format!("{}_for_{}", base, self.label(&of.join(" ")))
    }

    // `trait Shape: PartialEq<Foo>`: the method with which a `dyn Shape` compares with a Foo.
    pub fn std_slot(&self, t: &Ty, tr: &str, arg: &Ty) -> Option<String> {
        let t = peel(t);
        if !is_dyn(&t) {
            return None;
        }
        let method = STD_SLOTS.iter().find(|s| s.0 == tr)?.1;
        let found = self.cx.seen_as(&t, tr);
        let of = if found.len() == 1 { &found[0] } else { found.iter().find(|x| show(x) == show(arg))? };
        Some(format!("{}_for_{}", method, self.label(&show(of))))
    }

    // How `t` answers as a `dyn Trait<X>`, of which `of` is the `Trait<X>`. It may be another `Trait<Y>` as well.
    pub fn vtable(&mut self, t: &Ty, of: &Ty) -> usize {
        self.for_all(|g| g.vtable_of(t, of))
    }

    fn vtable_of(&mut self, t: &Ty, of: &Ty) -> usize {
        let trait_name = &con_name(of);
        let key = format!("{} as {}", show(t), show(of));
        if let Some(k) = self.vtable_keys.get(&key) {
            return *k;
        }
        self.keep_guard(t);
        let inside = strip(t);
        let mut slots: Vec<Slot> = Vec::new();
        let mut todo = vec![(trait_name.to_string(), payload(of))];
        let mut done = HashSet::new();
        let mut above = Vec::new();
        let mut steps = false; // (a range is stepped where it is kept, so that takes an object with a place in it)
        while let Some((tr, args)) = todo.pop() {
            if !done.insert(format!("{}<{}>", tr, args.iter().filter(|a| !crate::parser::is_binding(a)).map(show).collect::<Vec<_>>().join(", "))) {
                continue;
            }
            steps = steps || tr == "Iterator";
            if FORMATS.contains(&tr.as_str()) {
                self.formats_as(&tr, t);
            }
            if let (Some((method, native)), false) = (STD_SLOTS.iter().find(|s| s.0 == tr).map(|s| (s.1, s.2)), args.is_empty()) {
                let base = format!("{}_for_{}", method, self.label(&show(&args[0])));
                let slot = match self.cx.callee_in(t, &Ty::Con(tr.clone(), args.clone()), method).filter(|c| self.cx.sigs[c.sig].user) {
                    Some(c) => {
                        Slot { base, instance: self.instance(&c), native: "", how: self.how_called(&c) }
                    }
                    None => {
                        // A String as an `AsRef<[u8]>` is its bytes.
                        let held = is_con(&strip(t), "Rc") || is_con(&strip(t), "Cow");
                        let native = match (native, core_class(&con_name(&strip(t))).as_str(), core_class(&con_name(&args[0])).as_str()) {
                            ("itself", "String", "Array") => "bytes",
                            ("itself", "String", "Rust::Path") => "as_path",
                            ("itself", "Rust::Path", "String") => "s",
                            ("itself", _, _) if held => "v",
                            _ => native,
                        };
                        Slot { base, instance: 0, native, how: "false" }
                    }
                };
                slots.push(slot);
            }
            if let Some(def) = self.cx.traits.get(&tr).cloned() {
                above.push(tr.clone());
                todo.extend(self.cx.supers_of(&tr, &args));
                for f in &def.fns {
                    if f.self_kind == SelfKind::Static || f.needs_sized || !f.generics.is_empty() || !self.cx.is_user_trait(&tr) {
                        continue;
                    }
                    if let Some(c) = self.cx.callee_in(t, &Ty::Con(tr.clone(), args.clone()), &f.name) {
                        if self.is_generic_default(c.sig) {
                            continue;
                        }
                        // `fn broken(&self) where Self::Assoc: Foo`, and it is not: nobody can call that.
                        let s = &self.cx.sigs[c.sig];
                        if s.user && s.in_trait && !s.has_body && self.cx.has_impl(t, &tr) {
                            continue;
                        }
                        let base = self.slot_of(&tr, &args, &self.slot_name(&tr, &f.name));
                        // A `Box<dyn Both>` as another `dyn Both`: std's `impl<R: Read + ?Sized> Read for Box<R>` asks the one inside for everything.
                        if s.in_trait && is_dyn(&inside) && !self.cx.own_trait(&tr) {
                            slots.push(Slot { base, instance: 0, native: ITSELF, how: "false" });
                            continue;
                        }
                        slots.push(Slot { base, instance: self.instance(&c), native: "", how: self.how_called(&c) });
                    }
                }
            }
        }
        // `impl Display for dyn Shape` is not what the value itself would print.
        let object = &Ty::Con(format!("dyn {}", trait_name), payload(of));
        let mut own = false;
        for (tr, method, base) in [("Display", "fmt", "fmt"), ("Debug", "fmt", "fmt_debug"), ("PartialEq", "eq", "=="), ("PartialOrd", "partial_cmp", "partial_cmp"), ("Ord", "cmp", "cmp"), ("Hash", "hash", "hash_into")] {
            let found = if self.cx.has_impl(object, tr) { self.cx.select(object, tr, &Vec::new(), method) } else { None };
            let mut found = found.map(|id| (id, object.clone()));
            for (_, by) in self.for_refs.get(&con_name(object)).into_iter().flatten().filter(|(of, _)| *of == tr) {
                let t = held_by(by, object);
                let with = if tr.starts_with("Partial") { vec![t.clone()] } else { Vec::new() };
                found = found.or_else(|| self.cx.select(&t, tr, &with, method).map(|id| (id, t)));
            }
            if let Some((id, object)) = found {
                let free = self.cx.sigs[id].generics.iter().map(|_| con("DefaultHasher")).collect();
                let instance = self.instance(&Callee { sig: id, args: free, self_ty: object });
                slots.push(Slot { base: base.to_string(), instance, native: "", how: ":self" });
                own = true;
            }
        }
        // `Box<dyn Error>` made from a string is not a String to downcast_ref, but a private type.
        let upcast = self.found.is_known_for_all(&format!("upcast from {}", trait_name));
        let tag = if trait_name == "Any" || upcast { self.known_by(t) } else { show(&identity(t)) };
        let tag = match tag.as_str() {
            "str" | "String" if trait_name == "Error" => "StringError".to_string(),
            shown => shown.to_string(),
        };
        // Somebody asks how big the thing behind a trait object is, or where it is.
        let sized = self.found.is_known_for_all("dyn") || self.cx.low && self.found.is_known_for_all(&show(&peel(object)));
        if sized {
            let ty = self.type_ref(t);
            let line = format!("BEHIND[\"{}\"] = {}", tag, &ty[9..]);
            if !self.type_defs.contains(&line) {
                self.type_defs.push(line);
            }
        }
        self.vtables.push(VTable { slots, tag, traits: above, force: steps && is_range(&inside) || self.cx.holds_boxes && self.kind(t) == Kind::Value || trait_name == "Any" || sized || own || upcast || trait_name == "Error", is_error: trait_name == "Error", is_any: trait_name == "Any", is_guard: matches!(peel(t), Ty::Con(n, _) if is_guard(&n)) });
        self.vtable_keys.insert(key, self.vtables.len() - 1);
        self.vtables.len() - 1
    }

    // `impl IntoIterator for &mut Fields`, where Fields is an enum: its `self` is a cell, and so is
    // that of `impl Name for &mut T` in `fn name(&self)`.
    pub fn takes_cell(&self, c: &Callee) -> bool {
        let sig = &self.cx.sigs[c.sig];
        let of = behind_refs(&c.self_ty);
        sig.user && matches!(sig.self_kind, SelfKind::Value | SelfKind::Shared) && matches!(of, Ty::RefMut(x) if self.kind(x) == Kind::Value)
            || self.cx.low && self.wants_self(c.sig) && self.is_bare(&c.self_ty) && self.found.is_known_for_all(&show(&peel(&self.cx.exact(&c.self_ty)))) && self.found.is_known_for_all(&format!("self {}", c.sig))
    }

    // For a table of methods: what does it take, and what is the object? See `Rust::Dyn`.
    fn how_called(&self, c: &Callee) -> &'static str {
        match self.how_reached(c) {
            how if !is_guard(&con_name(&c.self_ty)) => how,
            "true" => ":guard",
            ":value" => ":guard_value",
            ":rc" => ":guard_rc",
            ":held" => ":guard_held",
            ":held_cell" => ":guard_held_cell",
            how => how,
        }
    }

    fn how_reached(&self, c: &Callee) -> &'static str {
        let sig = &self.cx.sigs[c.sig];
        if self.by_box(c) {
            return if self.takes_cell(c) { ":held_cell" } else { ":held" };
        }
        if sig.recv.as_ref().is_some_and(|t| is_con(&strip(t), "Rc")) {
            return ":rc";
        }
        let placed = self.cx.low && self.found.is_known_for_all(&show(&peel(&self.cx.exact(&c.self_ty))));
        let shared = sig.self_kind == SelfKind::Shared;
        if self.takes_cell(c) && matches!(behind_refs(&c.self_ty), Ty::RefMut(_)) && !(placed && shared) {
            return ":value";
        }
        if placed && shared && !self.cell_types(&self.cx.exact(&c.self_ty)).is_empty() {
            return ":place";
        }
        if self.uses_me(c) { "true" } else { "false" }
    }

    // A number, an enum: what Ruby knows no more of than what it is. An Rc or a pointer is an object.
    fn is_bare(&self, t: &Ty) -> bool {
        let t = self.cx.exact(t);
        matches!(t, Ty::Con(_, _)) && {
            let n = con_name(&t);
            is_held(&t) || self.cx.enums.contains_key(&n) || is_int(&n) || is_float(&n) || n == "bool" || n == "char" || n == "()"
        }
    }

    // Might it matter to this method where a `&self` is that is a number or an enum? (std's traits are called by the runtime, too.)
    fn wants_self(&self, sig: usize) -> bool {
        let sig = &self.cx.sigs[sig];
        sig.user && sig.self_kind == SelfKind::Shared && sig.recv.is_none() && (sig.trait_name.is_empty() || self.cx.is_user_trait(&sig.trait_name))
    }

    // `self`, handed on by such a method, or by an `eq`.
    pub fn hand_on_self(&mut self, e: &Expr) {
        if self.cx.low && self.self_name == "self" && matches!(&e.kind, ExprKind::Path(p) if p.is_self()) && (self.wants_self(self.def_sig) || self.is_eq(self.def_sig)) {
            if matches!(self.own_ty(e), Ty::Ref(t) if self.is_placed(&t) && self.is_bare(&t)) {
                self.found.want(format!("self {}", self.def_sig));
            }
        }
    }

    fn is_eq(&self, sig: usize) -> bool {
        let sig = &self.cx.sigs[sig];
        sig.user && sig.name == "eq" && sig.trait_name == "PartialEq" && sig.recv.is_none()
    }

    // `fn eq(&self, other: &Self) -> bool { ptr::eq(self, other) }` for an enum: the runtime calls that with nothing but the enum,
    // and whoever knows more than that says where it is. See `eq_in_place`.
    pub fn may_take_place(&self, c: &Callee) -> bool {
        self.cx.low && self.is_eq(c.sig) && self.found.is_known_for_all(&format!("self {}", c.sig)) && self.kind(&c.self_ty) == Kind::Value
    }

    // `self: Box<Self>`, where that is an object of its own.
    pub fn by_box(&self, c: &Callee) -> bool {
        self.cx.holds_boxes && self.cx.sigs[c.sig].boxed && is_held(&self.cx.exact(&con1("Box", c.self_ty.clone())))
    }

    // `&mut self` on an enum or an integer: Ruby cannot change those in place, so the method
    // takes the cell the value lives in as an extra argument.
    pub fn uses_me(&self, c: &Callee) -> bool {
        let sig = &self.cx.sigs[c.sig];
        if sig.recv.is_some() || self.by_box(c) || self.takes_cell(c) {
            return true;
        }
        sig.user && sig.self_kind == SelfKind::Mut && self.kind(&c.self_ty) == Kind::Value
    }

    // ---- compiling ----

    pub fn compile(&mut self, prelude: &Program, user: &Program) -> String {
        self.cx.declare(prelude, false);
        self.cx.declare(user, true);
        self.foreign = user.foreign.clone();
        self.places = user.places.clone();
        self.starts = user.starts.clone();
        self.changed_by_calls = user.changed_by_calls.clone();
        self.async_bodies = user.async_bodies.clone();
        self.const_blocks = user.const_blocks.clone();
        self.cx.any_memory = user.any_memory;
        self.dyn_fns = user.dyn_fns;
        self.dares = user.dares;
        self.asked = !crate::heap::given().is_empty();
        self.cx.asked = self.asked;
        self.find_clashes(user);
        self.register(prelude, false);
        self.register(user, true);
        self.survey(user);

        // Which of the program's types each is about, if there is just one.
        self.heads = self.cx.sigs.iter().map(|s| match &s.self_ty {
            Ty::Con(n, _) if self.cx.is_user(n) => n.clone(),
            _ => String::new(),
        }).collect();
        for (id, s) in self.cx.sigs.iter().enumerate() {
            if !s.trait_name.is_empty() && !s.in_trait {
                self.trait_sigs.entry(s.trait_name.clone()).or_insert_with(Vec::new).push(id);
            }
        }
        // The program's own code is compiled whether or not it is used, unless it is generic;
        // a dependency's, or a test's, only when something calls it.
        let mut roots = Vec::new();
        let tests: HashSet<String> = user.tests.iter().map(|t| t.name.clone()).collect();
        for (id, s) in self.cx.sigs.iter().enumerate() {
            let wanted = if self.test { s.owner.is_empty() && tests.contains(&s.name) } else { !self.cx.defs[id].foreign };
            // (With `where String: Missing` it cannot be called.)
            if s.user && wanted && s.generics.is_empty() && !s.in_trait && s.has_body && self.cx.can_be_called(id) {
                roots.push(Callee { sig: id, args: Vec::new(), self_ty: self.cx.exact(&s.self_ty) });
            }
        }
        // `fn main() -> impl Termination`, and tests like that, are called by nobody else.
        let starts: Vec<String> = if self.test { user.tests.iter().map(|t| t.name.clone()).collect() } else { vec!["main".to_string()] };
        for id in starts.iter().filter_map(|n| self.cx.fns.get(n).copied()).collect::<Vec<_>>() {
            if !self.cx.sigs[id].generics.is_empty() {
                let of = vec![self.cx.returned(id)];
                roots.push(Callee { sig: id, args: of, self_ty: unit() });
            }
        }
        for c in &roots {
            self.instance(c);
        }
        if let (false, Some(id)) = (self.test, self.cx.fns.get("main").copied()) {
            // `#![no_main]`, and the C kind of main instead.
            let sig = self.cx.sigs[id].clone();
            let pat = self.cx.defs[id].params.get(1).map(|p| p.pat.kind.clone());
            self.c_main = match (&sig.params[..], pat) {
                ([_, args, ..], _) if self.cx.low => format!("exit(main(ARGV.size + 1, Rust::Ptr.args({}, Rust::Sys.args)) & 255)", self.type_ref(&payload(args)[0])),
                ([_, _, ..], pat) => {
                    self.wants_low = self.wants_low || !matches!(pat, Some(PatKind::Bind(n, _, _, _)) if n.starts_with('_'));
                    "exit(main(ARGV.size + 1, nil) & 255)".to_string()
                }
                _ if is_int(&con_name(&sig.ret)) => "exit(main & 255)".to_string(),
                _ => String::new(),
            };
        }
        for name in &user.early {
            self.const_ref(name, None);
        }
        if !self.test {
            for (name, bare) in user.structs.iter().map(|s| (&s.name, s.generics.is_empty())).chain(user.enums.iter().map(|e| (&e.name, e.generics.is_empty()))) {
                if !user.foreign.contains(name) {
                    self.used_types.insert(name.clone());
                    if bare {
                        self.touch(&con(name));
                    }
                }
            }
        }
        self.drain();
        for c in &user.consts {
            if !self.test && !user.foreign.contains(&c.name) {
                self.const_ref(&c.name, None);
            }
        }
        self.drain();
        // `fn main() -> ExitCode`, or anything else that can say how the program went. Tests do that, too.
        for name in &starts {
            let Some(id) = self.cx.fns.get(name).copied() else { continue };
            let ret = self.cx.returned(id);
            let plain = match &ret {
                Ty::Con(n, args) => n == "()" || (n == "Result" && is_unit(&args[0])),
                _ => true,
            };
            if !plain {
                if let Some(c) = self.cx.callee_in(&ret, &con("std::Termination"), "report") {
                    let report = self.name_ref(&c);
                    self.reports.insert(name.clone(), report);
                }
                self.drain();
            }
        }
        self.compile_consts();
        let mut heads: HashMap<String, String> = HashMap::new();
        loop {
            let before = heads.len();
            for s in &user.structs {
                if self.used_types.contains(&s.name) && !heads.contains_key(&s.name) {
                    let head = self.struct_head(s);
                    heads.insert(s.name.clone(), head);
                }
            }
            for e in &user.enums {
                if self.used_types.contains(&e.name) && !heads.contains_key(&e.name) {
                    let head = self.enum_head(e);
                    heads.insert(e.name.clone(), head);
                }
            }
            self.drain();
            self.compile_consts();
            if heads.len() == before {
                break;
            }
        }
        self.complete = self.mend();
        if !self.complete {
            return String::new(); // nobody will see it
        }
        self.merge_closures();
        if self.cx.low {
            self.melt();
        }
        self.settle_names();
        self.part_names();
        self.assemble(user, &heads)
    }

    // Runs one step of the compiler. With --keep-going, a failure comes back as its message.
    fn attempt<F: FnOnce(&mut Gen) -> String>(&mut self, f: F) -> Result<String, String> {
        // (With `f` in two places, Flame Fusion thinks that it may be copied, and compiles itself twice.)
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self)));
        if done.as_ref().is_err_and(|why| !KEEP_GOING.load(std::sync::atomic::Ordering::Relaxed) || why.is::<Missing>() || why.is::<Finer>() || why.is::<Unsaid>()) {
            std::panic::resume_unwind(done.unwrap_err());
        }
        done.map_err(|why| match why.downcast_ref::<String>() {
            Some(s) => s.clone(),
            None => "the compiler panicked".to_string(),
        })
    }

    fn drain(&mut self) {
        while let Some(id) = self.queue.pop() {
            self.write_instance(id);
        }
    }

    pub fn write_instance(&mut self, id: usize) {
        let c = self.instances[id].callee.clone();
        let outer = std::mem::take(&mut self.const_deps);
        let outside = self.found.move_to(id);
        now_compiling(id);
        let text = self.attempt(|g| g.fn_def(&c, id));
        self.found.move_to(outside);
        self.instances[id].consts = std::mem::replace(&mut self.const_deps, outer);
        self.instances[id].text = match text {
            Ok(text) => text,
            Err(why) => {
                let sig = &self.cx.sigs[c.sig];
                eprintln!("cannot compile {}{}{}: {}", sig.owner, if sig.owner.is_empty() { "" } else { "::" }, sig.name, why);
                self.refusing(&c, id, "Rust::NotCompiled", &why)
            }
        };
    }

    // Makes sure a constant gets compiled, and returns how to refer to it. An associated constant
    // is compiled once for every type that has it.
    pub fn const_ref(&mut self, key: &str, owner: Option<(ConstAt, Ty)>) -> String {
        if let Some(ExprKind::Macro(what, _)) = self.cx.const_vals.get(key).map(|v| &v.kind) {
            if let Some(name) = what.strip_prefix(crate::parser::FOREIGN).map(|n| n.to_string()) {
                // Looked at wherever it is mentioned: C may change it.
                self.wants_low = true;
                let ty = self.cx.consts[key].clone();
                return if self.cx.low { format!("Rust.ffi_static(\"{}\", {}).v", name, self.type_ref(&ty)) } else { "nil".to_string() };
            }
        }
        let at = key.rfind("::").map(|i| i + 2).unwrap_or(0);
        let mut id = key.to_string();
        let last = &if key[at..].starts_with(|c: char| c.is_uppercase()) { key[at..].to_string() } else { format!("N{}", &key[at..]) };
        let mut name = key.replace("crate::", "").replace("::", "_").to_uppercase();
        if let Some((at, t)) = &owner {
            let plain = con_name(t);
            id = format!("{}|{}", key, show(t));
            // `impl Tr<4> for S` and `impl Tr<5> for S` can each leave it to the trait.
            id.push_str(&at.for_whom());
            name = format!("{}_{}", self.label(&show(t)).to_uppercase(), last);
            if self.cx.is_user(&plain) && !is_own(t) {
                self.class_ref(t);
                let args = self.args_label(&plain, &args_of(t));
                name = format!("{}::{}{}{}", type_name(&plain), last, if args.is_empty() { "" } else { "_" }, args);
            }
        }
        if self.globals.contains(key) {
            name = format!("${}", name.to_lowercase());
        } else if !name.starts_with(|c: char| c.is_ascii_uppercase()) && !name.contains("::") {
            name = format!("N{}", name); // `_LIMIT` is no constant to Ruby
        }
        self.const_deps.push(id.clone());
        if let Some(name) = self.const_done.get(&id) {
            return name.clone();
        }
        // `a::B_C` and `a_b::C` cannot both be A_B_C, nor `s` and `struct S` both S.
        if owner.is_none() && self.class_names.is_empty() {
            // (In order: of two types whose names come to the same in Ruby, the first one asked about has it.)
            let mut types: Vec<&String> = self.cx.structs.keys().chain(self.cx.enums.keys()).filter(|t| self.cx.is_user(t)).collect();
            types.sort();
            self.class_names = types.into_iter().map(|t| type_name(t)).collect();
        }
        while is_taken(&name) || self.const_names.contains(&name) || owner.is_none() && self.class_names.contains(&name) {
            name.push('_');
        }
        self.const_names.insert(name.clone());
        self.const_done.insert(id.clone(), name.clone());
        if let (Some(v), Some(ty)) = (self.cx.const_vals.get(key).cloned(), self.cx.consts.get(key).cloned()) {
            let env = match &owner {
                Some((at, t)) => self.cx.const_env(at, t),
                None => HashMap::new(),
            };
            self.const_queue.push(ConstJob { id, name: name.clone(), value: v, ty: self.cx.renormalize(&subst(&ty, &env)), env, at: owner.map(|x| x.0) });
        }
        name
    }

    // Constants are compiled between functions, because checking one resets the checker.
    fn compile_consts(&mut self) {
        while let Some(job) = self.const_queue.pop() {
            self.const_deps = Vec::new();
            let value = self.attempt(|g| {
                g.cx.enter_const(&job.id, &job.env, job.at.as_ref());
                g.cx.infer_const(&job.value, &job.ty);
                let body = std::rc::Rc::new(Block { stmts: Vec::new(), tail: Some(Box::new(job.value.clone())) });
                g.cx.note_closures(&body);
                g.reset();
                g.in_const = Some(body);
                // Whatever the function before was.
                g.tracked = false;
                g.cx.in_lib = is_lib_line(job.value.line);
                let value = g.val(&job.value);
                match &strip(&job.ty) {
                    Ty::Con(n, args) if n == "LocalKey" => {
                        let drops = if g.needs_drop(&args[0]) { "(true)" } else { "" };
                        format!("Rust::LocalKey.new{} {}", drops, braces("", &value))
                    }
                    // Nobody can change it, and Ruby may as well know.
                    Ty::Con(n, args) if ["Vec", "Array"].contains(&n.as_str()) && value.starts_with('[') && value.ends_with(']') && !g.cx.low && !g.globals.contains(&job.id) && ["char", "str"].contains(&con_name(&strip(&args[0])).as_str()) => {
                        format!("{}.freeze", value)
                    }
                    _ => value,
                }
            });
            let ty = strip(&job.ty);
            if self.cx.structs.contains_key(&con_name(&ty)) && self.cx.is_user(&con_name(&ty)) && self.kind(&ty) == Kind::InPlace {
                let class = self.class_ref(&ty);
                self.const_classes.insert(job.id.clone(), class);
            }
            let text = match value {
                Ok(v) => format!("{} = {}", job.name, v),
                Err(why) => {
                    eprintln!("cannot compile {}: {}", job.id, why);
                    format!("Rust.not_compiled(:{}, {})", job.name, quoted(&why))
                }
            };
            let deps = std::mem::take(&mut self.const_deps);
            // What stands for each type apart may be out of the question for some, and nobody comes there then: rustc has looked.
            if !job.env.is_empty() && text.split_once(" = ").is_some_and(|(_, value)| !value.starts_with('"') && value.contains([' ', '(', '.'])) {
                self.unsure_consts.insert(job.id.clone());
            }
            self.const_text.insert(job.id, (text, deps));
            self.drain();
        }
    }

    // Does the value of constant `from` mention `to`, itself or by way of others?
    fn reaches(&self, from: &str, to: &str, seen: &mut HashSet<String>) -> bool {
        let Some((_, deps)) = self.const_text.get(from) else { return false };
        deps.iter().any(|d| d == to || seen.insert(d.clone()) && self.reaches(d, to, seen))
    }

    fn emit_const(&self, key: &str, done: &mut HashSet<String>, out: &mut Vec<String>) {
        if done.contains(key) {
            return;
        }
        done.insert(key.to_string());
        if let Some((text, deps)) = self.const_text.get(key) {
            // Tables that point at each other: the name comes first, what is in it later.
            let (made, frozen) = match text.strip_suffix(".freeze") {
                Some(made) => (made.trim_end_matches(|c| c >= FIRST_MARK), ".freeze"),
                None => (text.as_str(), ""),
            };
            let split = match made.split_once(" = [") {
                Some((name, rest)) if is_word(name.trim_start_matches('$')) && rest.ends_with(']') && self.reaches(key, key, &mut HashSet::new()) => Some((name, rest)),
                _ => None,
            };
            if let Some((name, rest)) = split {
                out.push(format!("{} = []", name));
                for d in deps {
                    self.emit_const(d, done, out);
                }
                out.push(self.resolve(&format!("{}.replace([{}){}", name, rest, frozen), usize::MAX));
                return;
            }
            // The same for `static EMPTY: Chunk = Chunk { prev: &EMPTY }`, or `Chunk::new(&EMPTY)`.
            let object = match text.split_once(" = ") {
                Some((name, made)) if is_word(name.trim_start_matches('$')) && self.reaches(key, key, &mut HashSet::new()) => {
                    one_object(made).or(self.const_classes.get(key).map(|c| c.as_str())).map(|class| (name, class, made))
                }
                _ => None,
            };
            if let Some((name, class, _)) = &object {
                out.push(self.resolve(&format!("{} = {}.allocate", name, class), usize::MAX));
            }
            for d in deps {
                self.emit_const(d, done, out);
            }
            // ... and whatever the functions it calls will want.
            let mut calls = mentions(text);
            let mut seen: HashSet<usize> = HashSet::new();
            while let Some(n) = calls.pop() {
                if seen.insert(n) {
                    for d in &self.instances[n].consts {
                        self.emit_const(d, done, out);
                    }
                    calls.extend(mentions(&self.instances[n].text));
                }
            }
            out.push(match object {
                Some((name, _, made)) => self.resolve(&format!("Rust.fill_with({}, {})", name, made), usize::MAX),
                None if self.unsure_consts.contains(key) => format!("Rust.if_it_can do\n{}\nend", indent(&self.resolve(text, usize::MAX))),
                None => self.resolve(text, usize::MAX),
            });
        }
    }

    // ---- names ----

    // Two versions of a method that go by one name as things are: a call from one to the other reads like
    // one to itself.
    fn twins(&self, a: usize, b: usize) -> bool {
        let Some(y) = self.instances.get(b) else { return false };
        let x = &self.instances[a];
        x.name == y.name && x.home == y.home && x.is_static == y.is_static && x.self_args == y.self_args
    }

    // Fills in the numbered references. `me` is the instance the text belongs to, whose own name
    // is irrelevant when comparing versions.
    pub fn resolve(&self, text: &str, me: usize) -> String {
        if !text.contains(&PENDING) {
            return text.to_string();
        }
        let mut out = String::new();
        let mut i = 0;
        while i < text.len() {
            let rest = &text[i..];
            let next = rest.find(&PENDING);
            let at = match next {
                Some(k) => i + k,
                None => {
                    out.push_str(rest);
                    break;
                }
            };
            out.push_str(&text[i..at]);
            if text[at..].starts_with('\u{5}') {
                let mid = at + text[at..].find('\u{6}').unwrap();
                let k: usize = text[at + 1..mid].parse().unwrap();
                let mut depth = 1;
                let mut end = mid + 1;
                for c in text[mid + 1..].chars() {
                    if c == '\u{5}' {
                        depth += 1;
                    } else if c == '\u{7}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    end += c.len_utf8();
                }
                let inner = self.resolve(&text[mid + 1..end], me);
                out.push_str(&self.boxed(k, &inner));
                i = end + 1;
                continue;
            }
            let (n, end) = number_after(text, at + 1);
            if text[at..].starts_with('\u{1}') {
                out.push_str(if n == me || self.twins(n, me) { "\u{1}" } else { &self.instances[n].name });
            } else {
                out.push_str(&self.class_name(&self.type_uses[n]));
            }
            i = end;
        }
        out
    }

    fn class_name(&self, u: &TypeUse) -> String {
        if self.split.contains(&u.canon) {
            return format!("{}_{}", type_name(&u.canon), self.args_label(&u.canon, &u.args));
        }
        type_name(&u.canon)
    }

    // `label`, but no longer than anyone would read: of what is longer only the beginning is said, and which one it is.
    // (No other label is that long, so this is none of them.)
    fn label(&self, types: &str) -> String {
        let whole = label(types);
        if whole.len() <= LONGEST {
            return whole;
        }
        let start = whole[..LONGEST].to_string();
        let mut long = self.long_labels.borrow_mut();
        let next = long.len() + 1;
        format!("{}_{}", start, long.entry(whole).or_insert(next))
    }

    // `I32_UNIT` for `Map<i32, ()>`. Without the punctuation `<(i32, i32)>` and `<i32, i32>` read the same,
    // so whoever comes second gets a number.
    fn args_label(&self, canon: &str, args: &str) -> String {
        let base = self.label(&args.replace("&mut ", "mut ").replace("&", "ref ")).to_uppercase();
        let mut taken = self.labels.borrow_mut();
        let all = taken.entry(format!("{} {}", canon, base)).or_insert_with(Vec::new);
        let k = match all.iter().position(|a| a == args) {
            Some(k) => k,
            None => {
                all.push(args.to_string());
                all.len() - 1
            }
        };
        if k == 0 { base } else { format!("{}_V{}", base, k + 1) }
    }

    fn boxed(&self, k: usize, x: &str) -> String {
        let v = &self.vtables[k];
        let direct = !v.force && v.slots.iter().all(|s| s.how == "false" && (s.native == ITSELF || s.native.is_empty() && self.instances[s.instance].name == s.base));
        if let Some(cell) = x.strip_prefix('\u{8}') {
            if let Some(lock) = cell.strip_prefix("lock ") {
                if !direct {
                    die(0, &format!("a Mutex or RwLock with a `{}` as one with a trait object is not supported: its methods have other names here", v.tag));
                }
                return lock.to_string();
            }
            let rc = cell.strip_prefix("rc ");
            let cell = rc.unwrap_or(cell);
            return match rc {
                _ if direct => cell.to_string(),
                Some(rc) => format!("{}.unsize {{ |c| Rust::ObjectCell.new(c) {{ |x| {} }} }}", atom(rc), self.boxed(k, "x")),
                None => format!("Rust::ObjectCell.new({}) {{ |x| {} }}", cell, self.boxed(k, "x")),
            };
        }
        if direct {
            return x.to_string();
        }
        let x = &if v.is_guard { format!("Rust::Guard.placed({})", x) } else { x.to_string() };
        let mut parts = Vec::new();
        for s in &v.slots {
            parts.push(format!("{}: [:{}, {}]", if is_word(&s.base) { s.base.clone() } else { quoted(&s.base) }, if s.native == ITSELF { &s.base } else if s.native.is_empty() { &self.instances[s.instance].name } else { s.native }, s.how));
        }
        let class = if v.is_error { "Rust::DynError" } else if v.is_any { "Rust::DynAny" } else { "Rust::Dyn" };
        // What is compiled for the object itself, like `bytes(self)` of a `&mut dyn Read`, lives with the trait.
        let modules: String = v.traits.iter().filter(|t| self.for_objects.contains(*t)).map(|t| format!(", {}", type_name(t))).collect();
        let sorts = v.slots.iter().any(|s| s.how == ":self" && ["partial_cmp", "cmp", "hash_into"].contains(&s.base.as_str()));
        let split = sorts && v.traits.iter().any(|t| self.splits_order(&format!("dyn {}", t)));
        let modules = if split { format!(", Rust::Keyed, Rust::SplitOrder{}", modules) } else if sorts { format!(", Rust::Keyed{}", modules) } else { modules };
        if parts.is_empty() && modules.is_empty() {
            return format!("{}.new({}, \"{}\")", class, x, v.tag);
        }
        // Tables that say the same have the same number, and one class: see `Dyn.of`.
        let table = format!("[{{ {} }}, \"{}\"{}]", parts.join(", "), v.tag, modules).replace("{  }", "{}");
        let known = format!("{} {}", class, table);
        let mut labels = self.labels.borrow_mut();
        let all = labels.entry("dyn".to_string()).or_insert_with(Vec::new);
        let number = match all.iter().position(|t| *t == known) {
            Some(k) => k,
            None => {
                all.push(known);
                all.len() - 1
            }
        };
        format!("{}.of({}, {}) {{ {} }}", class, number, x, table)
    }

    fn settle_names(&mut self) {
        let objects = self.instances.iter().filter(|x| is_dyn(&strip(&x.callee.self_ty)) && self.is_generic_default(x.callee.sig));
        self.for_objects = objects.map(|x| self.cx.sigs[x.callee.sig].owner.clone()).collect();
        for round in 0..30 {
            let mut changed = false;
            let apart = self.split.len();
            let mut families: HashMap<String, Vec<usize>> = HashMap::new();
            let mut order = Vec::new();
            let mut texts = Vec::new();
            for (i, x) in self.instances.iter().enumerate() {
                texts.push(String::new());
                let key = format!("{}|{}|{}", x.home, x.base, x.is_static);
                if !families.contains_key(&key) {
                    order.push(key.clone());
                }
                families.entry(key).or_insert_with(Vec::new).push(i);
            }
            // Only relatives are compared.
            // (In this order, not the map's: numbers in names go to whoever comes first, see `args_label`.)
            for i in order.iter().map(|key| &families[key]).filter(|f| f.len() > 1).flatten() {
                texts[*i] = self.sites.told_apart(&self.resolve(&self.instances[*i].text, *i));
            }
            // Which families of a class have a name already.
            let mut owners: HashMap<String, Vec<String>> = HashMap::new();
            for key in &order {
                for i in &families[key] {
                    let x = &self.instances[*i];
                    let list = owners.entry(format!("{}|{}|{}", x.home, x.name, x.is_static)).or_insert_with(Vec::new);
                    if list.last() != Some(key) {
                        list.push(key.clone());
                    }
                }
            }
            for key in &order {
                let family = families[key].clone();
                let home = self.instances[family[0]].home.clone();
                let user = self.cx.is_user(&home);
                if user && !self.split.contains(&home) {
                    let differs = family.iter().any(|i| {
                        family.iter().any(|j| {
                            let (a, b) = (&self.instances[*i], &self.instances[*j]);
                            a.self_args != b.self_args && a.callee.sig == b.callee.sig && self.own_args(*i) == self.own_args(*j) && texts[*i] != texts[*j]
                        })
                    });
                    if differs {
                        self.split.insert(home.clone());
                        changed = true;
                        continue;
                    }
                }
                let mut rooms: Vec<(String, Vec<usize>)> = Vec::new();
                for i in &family {
                    let room = if user { self.instances[*i].self_args.clone() } else { String::new() };
                    match rooms.iter_mut().find(|(r, _)| *r == room) {
                        Some((_, all)) => all.push(*i),
                        None => rooms.push((room, vec![*i])),
                    }
                }
                for (_, room) in &rooms {
                    // (What had to be told apart once stays so, or names could go back and forth for ever.)
                    let kind = |i: usize, all: &Vec<Instance>| (all[i].name.clone(), texts[i].clone());
                    let mut kinds: Vec<(String, String)> = Vec::new();
                    for i in room {
                        let k = kind(*i, &self.instances);
                        if !kinds.contains(&k) {
                            kinds.push(k);
                        }
                    }
                    if kinds.len() < 2 {
                        continue;
                    }
                    let mut used: Vec<String> = Vec::new();
                    let mut names: Vec<String> = Vec::new();
                    for (k, this) in kinds.iter().enumerate() {
                        let first = room.iter().find(|i| kind(**i, &self.instances) == *this).unwrap();
                        let own = self.own_args(*first);
                        let tail = if user || home.is_empty() { self.label(&own) } else { self.label(&format!("{} {}", self.instances[*first].self_args, own)) };
                        let mut name = format!("{}_{}", method_word(&self.instances[*first].base, &self.cx.sigs[self.instances[*first].callee.sig].name), tail);
                        if self.likes(*first) {
                            name = self.instances[*first].base.clone();
                        } else if tail.is_empty() || used.contains(&name) {
                            name = format!("{}_v{}", name.trim_end_matches('_'), k + 1);
                        }
                        // `n` for a `&str` next to the `n_str` that `impl Tr for str` and `impl Tr for String` led to.
                        let own = &self.instances[*first];
                        while !self.likes(*first) && (used.contains(&name) || owners.get(&format!("{}|{}|{}", own.home, name, own.is_static)).is_some_and(|l| l.iter().any(|k| k != key))) {
                            name.push('_');
                        }
                        used.push(name.clone());
                        names.push(name);
                    }
                    for i in room {
                        let k = kinds.iter().position(|t| *t == kind(*i, &self.instances)).unwrap();
                        if self.instances[*i].name != names[k] {
                            self.instances[*i].name = names[k].clone();
                            // Or `decode<Vec<u8>>` and `decode_vec<u8>` would make way for each other for ever.
                            let own = &self.instances[*i];
                            owners.entry(format!("{}|{}|{}", own.home, own.name, own.is_static)).or_insert_with(Vec::new).push(key.clone());
                            changed = true;
                        }
                    }
                }
                // Versions of a generic type that still do not agree on what a name means.
                if user && !self.split.contains(&home) {
                    let mut seen: HashMap<&str, usize> = HashMap::new();
                    let clash = family.iter().any(|i| {
                        let first = *seen.entry(self.instances[*i].name.as_str()).or_insert(*i);
                        texts[first] != texts[*i]
                    });
                    if clash {
                        self.split.insert(home.clone());
                        changed = true;
                    }
                }
            }
            if !changed {
                return;
            }
            if round == 29 {
                die(0, "the names of the functions here do not settle, which is a bug of Flame Fusion's");
            }
            if self.split.len() > apart {
                // What only differed until those classes were told apart goes back to one name: two versions
                // of a method that calls itself would never meet again.
                for x in &mut self.instances {
                    x.name = x.base.clone();
                }
            }
        }
    }

    // Functions of no class whose name some method ended up with: inside of that class, the method is what
    // Ruby would find.
    fn part_names(&mut self) {
        let methods: HashSet<String> = self.instances.iter().filter(|x| !x.home.is_empty()).map(|x| x.name.clone()).collect();
        let all: HashSet<String> = self.instances.iter().map(|x| x.name.clone()).collect();
        for i in 0..self.instances.len() {
            if self.instances[i].home.is_empty() && methods.contains(&self.instances[i].name) {
                let mut name = format!("fn_{}", self.instances[i].name);
                while all.contains(&name) {
                    name.insert_str(0, "fn_");
                }
                self.instances[i].name = name;
            }
        }
    }

    // Whether this is the comparison of a type with itself, which Ruby's collections call by name.
    fn likes(&self, i: usize) -> bool {
        let c = &self.instances[i].callee;
        let sig = &self.cx.sigs[c.sig];
        let map: HashMap<String, Ty> = sig.generics.iter().cloned().zip(c.args.iter().cloned()).collect();
        sig.trait_name.starts_with("Partial") && sig.params.first().map(|p| strip(&subst(p, &map)) == strip(&c.self_ty)).unwrap_or(false)
    }

    // The type arguments that belong to the function itself, not to its type.
    fn own_args(&self, i: usize) -> String {
        let c = &self.instances[i].callee;
        let sig = &self.cx.sigs[c.sig];
        let skip = if sig.owner.is_empty() { 0 } else { sig.n_impl };
        let parts: Vec<String> = c.args.iter().skip(skip).map(|a| show(a)).collect();
        parts.join(" ")
    }

    // ---- output ----

    // Versions of a function that differ in nothing but where they can panic are one function, and
    // the one that can panic in the most places speaks for all.
    fn unite(&self, done: &mut Vec<String>) {
        let mut best: HashMap<String, usize> = HashMap::new();
        let keys: Vec<String> = (0..done.len()).map(|i| format!("{}|{}", self.instances[i].home, self.sites.told_apart(&done[i]))).collect();
        for (i, key) in keys.iter().enumerate() {
            if best.get(key).map(|k| done[*k].len() < done[i].len()).unwrap_or(true) {
                best.insert(key.clone(), i);
            }
        }
        for (i, key) in keys.iter().enumerate() {
            if best[key] != i {
                done[i] = done[best[key]].clone();
            }
        }
    }

    fn assemble(&mut self, user: &Program, heads: &HashMap<String, String>) -> String {
        // Inside `enum Shape { Circle(Circle) }`, `Circle` is the variant to Ruby.
        let tops: HashSet<String> = user.structs.iter().map(|s| type_name(&s.name)).chain(user.enums.iter().map(|e| type_name(&e.name))).collect();
        let mut hidden: Vec<(String, Vec<String>)> = Vec::new();
        for e in &user.enums {
            let names: Vec<String> = e.variants.iter().map(|v| type_name(&v.name)).filter(|n| tops.contains(n)).collect();
            if !names.is_empty() {
                hidden.push((type_name(&e.name), names));
            }
        }
        // And inside a class of std's or of the runtime there is what that has: `Rust::Cow::Owned`.
        let all: Vec<String> = tops.iter().cloned().chain(user.traits.iter().map(|t| type_name(&t.name))).chain(self.const_names.iter().cloned()).collect();
        let mut done: Vec<String> = Vec::new();
        for (i, x) in self.instances.iter().enumerate() {
            let own = format!("\u{1}{}\u{2}", i);
            let text = self.resolve(&x.text.replace(&own, &x.name), usize::MAX);
            let home = if self.cx.is_user(&x.home) { type_name(&x.home) } else { x.home.clone() };
            let hidden = hidden.iter().find(|(e, _)| home == *e || home.starts_with(&format!("{}_", e)));
            done.push(match hidden {
                Some((_, names)) => unhide(&text, names),
                None if !self.cx.is_user(&x.home) && has_names(&home) => unhide(&text, &all),
                None => text,
            });
        }
        self.unite(&mut done);
        // A default method that looks the same everywhere lives in the trait's module.
        let mut shared: HashMap<usize, bool> = HashMap::new();
        for (i, x) in self.instances.iter().enumerate() {
            if !self.cx.sigs[x.callee.sig].in_trait {
                continue;
            }
            // (Not without a self: including a module does not bring those.)
            // Nor for a tuple, if Ruby finds one by that name in Array first, which Tuple comes from.
            let nearer = |y: &Instance| y.home == "Array" && y.name == x.base && !y.is_static;
            let for_tuples = || self.instances.iter().any(|y| y.callee.sig == x.callee.sig && y.home == "Tuple");
            let hidden = || for_tuples() && self.instances.iter().zip(&done).any(|(y, text)| nearer(y) && *text != done[i]);
            let same = !x.is_static && !hidden() && self.instances.iter().enumerate().all(|(j, y)| y.callee.sig != x.callee.sig || (done[j] == done[i] && y.name == x.base));
            shared.insert(i, same);
            let home = &self.cx.sigs[x.callee.sig].owner;
            let of_object = is_dyn(&strip(&x.callee.self_ty)) && self.is_generic_default(x.callee.sig);
            if (same || of_object) && user.foreign.contains(home) {
                self.used_types.insert(home.clone());
            }
        }
        let mut out: Vec<String> = Vec::new();
        for t in supers_first(&user.traits) {
            if self.foreign.contains(&t.name) && !self.used_types.contains(&t.name) {
                continue;
            }
            let mut parts = Vec::new();
            for s in &t.supers {
                let unused = self.foreign.contains(&con_name(s)) && !self.used_types.contains(&con_name(s));
                if self.cx.is_user_trait(&con_name(s)) && !unused {
                    parts.push(format!("include {}", type_name(&con_name(s))));
                }
            }
            for f in &t.fns {
                let mut text = String::new();
                for (i, same) in &shared {
                    let sig = &self.cx.sigs[self.instances[*i].callee.sig];
                    if *same && sig.owner == t.name && sig.name == f.name {
                        text = done[*i].clone();
                    }
                }
                if !text.is_empty() {
                    parts.push(text);
                } else if f.body.is_none() && !self.foreign.contains(&t.name) {
                    parts.push(format!("# fn {} is required", f.name));
                }
            }
            for (i, x) in self.instances.iter().enumerate() {
                let sig = &self.cx.sigs[x.callee.sig];
                if sig.owner == t.name && shared.get(&i) == Some(&false) && is_dyn(&strip(&x.callee.self_ty)) && self.is_generic_default(x.callee.sig) && !parts.contains(&done[i]) {
                    parts.push(done[i].clone());
                }
            }
            let body = parts.join("\n\n");
            out.push(if body.is_empty() { format!("module {}\nend", type_name(&t.name)) } else { format!("module {}\n{}\nend", type_name(&t.name), indent(&body)) });
        }
        let from = self.all_includes(user);
        let mut types: Vec<String> = user.structs.iter().map(|s| s.name.clone()).collect();
        types.extend(user.enums.iter().map(|e| e.name.clone()));
        let mut by_home: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, x) in self.instances.iter().enumerate() {
            if shared.get(&i) != Some(&true) {
                by_home.entry(&x.home).or_default().push(i);
            }
        }
        for name in types.iter().filter(|n| heads.contains_key(*n)) {
            out.push(self.class_text(name, &heads[name], &from, user, &done, &by_home));
        }
        out.extend(self.core_classes(&from, user, &done, &shared));
        let mut trusted: Vec<String> = types.iter().filter(|n| heads.contains_key(*n) && self.trusted.contains(*n)).map(|n| type_name(n)).collect();
        trusted.sort();
        if !trusted.is_empty() {
            out.push(format!("Rust::Rc.trust({})", trusted.join(", ")));
        }
        let mut written = HashSet::new();
        for (i, x) in self.instances.iter().enumerate() {
            if x.home.is_empty() && !written.contains(&done[i]) {
                written.insert(done[i].clone());
                out.push(done[i].clone());
            }
        }
        if !self.type_defs.is_empty() {
            let defs: Vec<String> = self.type_defs.iter().map(|d| self.resolve(d, usize::MAX)).collect();
            // The program may have a `Unit` of its own, and runtime/memory.rb has one in there.
            let theirs = ["U8", "I8", "U16", "I16", "U32", "I32", "U64", "I64", "Usize", "Isize", "F64", "U128", "I128", "F32", "Bool", "Char", "Unit", "Str", "BYTES", "BEHIND"];
            let hidden = theirs.iter().map(|n| n.to_string()).filter(|n| self.cx.is_user(n)).collect();
            out.push(format!("module Rust::T\n{}\nend", indent(&unhide(&defs.join("\n"), &hidden))));
        }
        let mut consts = Vec::new();
        let mut seen = HashSet::new();
        let mut keys: Vec<String> = user.consts.iter().filter(|c| !self.foreign.contains(&c.name)).map(|c| c.name.clone()).collect();
        let mut rest: Vec<String> = self.const_text.keys().cloned().collect();
        rest.sort();
        keys.extend(rest);
        for k in &keys {
            self.emit_const(k, &mut seen, &mut consts);
        }
        if !consts.is_empty() {
            out.push(consts.join("\n"));
        }
        let mut start = None;
        if self.test {
            let mut rows = Vec::new();
            for t in &user.tests {
                let fallible = self.reports.contains_key(&t.name) || con_name(&self.cx.returned(self.cx.fns[&t.name])) == "Result";
                let ignore = t.ignore.as_ref().map(|s| quoted(s)).unwrap_or("nil".to_string());
                let panics = t.panics.as_ref().map(|s| quoted(s)).unwrap_or("nil".to_string());
                let id = self.instances.iter().find(|i| i.callee.sig == self.cx.fns[&t.name]).unwrap();
                let at = match &t.panics {
                    Some(_) => quoted(&format!("{}:{}:{}", crate::ast::file_of(t.at.0), crate::ast::line_in_file(t.at.0), t.at.1)),
                    None => "nil".to_string(),
                };
                let mut call = format!("{}{}", id.name, if id.name.starts_with(|c: char| c.is_uppercase()) { "()" } else { "" });
                if let Some(name) = self.reports.get(&t.name) {
                    call = format!("{}.{}.code", call, self.resolve(name, usize::MAX));
                }
                rows.push(format!("  [{}, {}, {}, {}, {}, -> {{ {} }}],", quoted(&t.path), ignore, panics, at, fallible, call));
            }
            start = Some(format!("Rust.run_tests([\n{}\n])", rows.join("\n")));
        } else if user.fns.iter().any(|f| f.name == "main") {
            let mut how = Vec::new();
            if self.recursive {
                how.push("deep: true");
            }
            if self.aborts {
                how.push("aborts: true");
            }
            let body = match self.reports.get("main") {
                Some(name) => format!("Rust.exit(main.{}.code)", self.resolve(name, usize::MAX)),
                None if con_name(&self.cx.returned(self.cx.fns["main"])) == "Result" => "Rust.finish(main)".to_string(),
                None => "main".to_string(),
            };
            let body = if self.c_main.is_empty() { body } else { self.c_main.clone() };
            start = Some(if how.is_empty() { format!("Rust.run {{ {} }}", body) } else { format!("Rust.run({}) {{ {} }}", how.join(", "), body) });
        }
        for name in &user.early {
            let first = format!("{}.()", self.const_ref(name, None));
            start = start.map(|s| if self.test { format!("{}\n{}", first, s) } else { s.replacen(" { ", &format!(" {{ {}; ", first), 1) });
        }
        let body = crate::codegen::patterns::settle_shared(out.join("\n\n"), &mut |name| self.has_shared_clones(name));
        let (body, places) = self.strip(&body);
        // A constant that says where it is made needs the table before the rest of the program.
        let ahead = body.contains("Location.caller") && body.lines().any(|l| l.starts_with(|c: char| c.is_ascii_uppercase()) && l.contains(" = "));
        if ahead && !places.is_empty() {
            return format!("{}\n\n{}\n\n{}", places.replacen("Rust.places ", "Rust.places -", 1), body, start.unwrap_or_default()).trim_end().to_string();
        }
        let end = [places, start.unwrap_or_default()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("\n");
        format!("{}\n\n{}", body, end).trim_end().to_string()
    }

    // Which classes include which modules: by the name of the type, and for every type there is.
    fn all_includes(&self, user: &Program) -> Includes {
        let mut out = Includes::default();
        let generics: HashSet<String> = user.impls.iter().flat_map(|i| i.generics.iter().map(|g| g.name.clone())).collect();
        for (at, im) in user.impls.iter().enumerate() {
            let Some(t) = &im.trait_ty else { continue };
            let name = con_name(t);
            if (!self.foreign.contains(&name) || self.used_types.contains(&name)) && self.cx.is_user_trait(&name) {
                let line = (at, format!("include {}", type_name(&name)));
                let of = con_name(&im.self_ty);
                if generics.contains(&of) {
                    out.all.push(line.clone());
                }
                if leads_to_held(unpinned(&self.cx.exact(&im.self_ty))) {
                    out.by_name.entry(HELD.to_string()).or_insert_with(Vec::new).push(line.clone());
                }
                out.by_name.entry(of).or_insert_with(Vec::new).push(line);
            }
        }
        out
    }

    fn includes(&self, from: &Includes, names: &[&String]) -> Vec<String> {
        let mut lines: Vec<&(usize, String)> = from.all.iter().collect();
        for n in names {
            lines.extend(from.by_name.get(*n).into_iter().flatten());
        }
        lines.sort();
        let mut out: Vec<String> = Vec::new();
        for (_, line) in lines {
            if !out.contains(line) {
                out.push(line.clone());
            }
        }
        out
    }

    fn class_text(&self, name: &str, head: &str, from: &Includes, user: &Program, done: &Vec<String>, by_home: &HashMap<&str, Vec<usize>>) -> String {
        let mut parts = vec![self.resolve(head, usize::MAX)];
        let inc = self.includes(from, &[&name.to_string()]);
        if !inc.is_empty() {
            // A variant can go by the name of a trait.
            let hidden: Vec<String> = match user.enums.iter().find(|e| e.name == name) {
                Some(e) => e.variants.iter().map(|v| type_name(&v.name)).collect(),
                None => Vec::new(),
            };
            parts.push(indent(&unhide(&inc.join("\n"), &hidden)));
        }
        let none = Vec::new();
        let mine = by_home.get(name).unwrap_or(&none);
        // (Of a type a thousand deep there are a thousand versions, so each of them is looked at once.)
        let mut versions: Vec<&str> = Vec::new();
        let mut of_version: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut having: HashMap<&str, HashSet<&str>> = HashMap::new(); // the versions that have a method with this text
        for i in mine {
            let a = self.instances[*i].self_args.as_str();
            let all = of_version.entry(a).or_insert_with(Vec::new);
            if all.is_empty() {
                versions.push(a);
            }
            all.push(*i);
            having.entry(done[*i].as_str()).or_insert_with(HashSet::new).insert(a);
        }
        for u in &self.type_uses {
            if u.canon == name && !of_version.contains_key(u.args.as_str()) {
                of_version.insert(&u.args, Vec::new());
                versions.push(&u.args);
            }
        }
        let split = self.split.contains(name);
        let mut written: HashSet<&str> = HashSet::new();
        let mut special: Vec<String> = Vec::new();
        for i in mine {
            let text = done[*i].as_str();
            let common = !split || having[text].len() == versions.len();
            if common && written.insert(text) && !text.is_empty() {
                parts.push(indent(text));
            }
        }
        if split {
            for v in &versions {
                let body: Vec<&str> = of_version[v].iter().map(|i| done[*i].as_str()).filter(|d| !d.is_empty() && !written.contains(d)).collect();
                let class = self.class_name(&TypeUse { canon: name.to_string(), args: v.to_string() });
                special.push(format!("{} = {}.specialize do\n{}\nend", class, type_name(name), indent(&body.join("\n\n"))));
            }
        }
        let mut text = format!("{}\nend", parts.join("\n\n"));
        for s in special {
            text.push_str(&format!("\n\n{}", s));
        }
        text
    }

    // The class of a type of std's. `char` is `::Symbol` if the program has a Symbol of its own.
    fn core_home(&self, name: &str) -> String {
        let class = core_class(name);
        if self.cx.is_user(&class) { format!("::{}", class) } else { class }
    }

    // Does the program have a method that changes the slice it is called on?
    fn changes_slices(&self, user: &Program) -> bool {
        user.impls.iter().any(|im| {
            let of_trait = im.trait_ty.as_ref().and_then(|t| self.cx.traits.get(&con_name(t)));
            let inherited = of_trait.is_some_and(|t| t.fns.iter().any(|f| f.self_kind == SelfKind::Mut));
            is_slice(&im.self_ty) && (inherited || im.fns.iter().any(|f| f.self_kind == SelfKind::Mut))
        })
    }

    fn core_classes(&self, from: &Includes, user: &Program, done: &Vec<String>, shared: &HashMap<usize, bool>) -> Vec<String> {
        let mut homes: Vec<String> = Vec::new();
        if from.by_name.contains_key(HELD) {
            homes.push(self.core_home(HELD));
        }
        for im in &user.impls {
            let n = con_name(&im.self_ty);
            let generic = im.generics.iter().any(|g| g.name == n);
            // A vector register is no class of Ruby's.
            let real = self.core_home(&n).rsplit("::").next().is_some_and(|w| w.starts_with(|c: char| c.is_uppercase()));
            if real && !self.cx.is_user(&n) && !generic && !homes.contains(&self.core_home(&n)) {
                homes.push(self.core_home(&n));
            }
        }
        for x in &self.instances {
            if !x.home.is_empty() && !self.cx.is_user(&x.home) && !homes.contains(&x.home) {
                homes.push(x.home.clone());
            }
        }
        // An impl for something std has and the runtime does not, like `uint8x16_t`: nobody can have one.
        homes.retain(|h| h.rsplit("::").next().unwrap().starts_with(|c: char| c.is_uppercase()));
        let mut out = Vec::new();
        for (id, class, cell) in &self.on_cells {
            // The library may hand out the bare number: `range.start()`.
            if !done[*id].is_empty() {
                let word = if class == "Rust::Bool" { "module" } else { "class" };
                let name = &self.instances[*id].name;
                for class in [class.as_str(), match class.as_str() { "Array" => "Rust::Slice", "Proc" => "Method", _ => "" }] {
                    let text = format!("{} {}\n  def {}(...) = {}.{}(...)\nend", word, class, name, cell, name);
                    if !class.is_empty() && !out.contains(&text) {
                        out.push(text);
                    }
                }
            }
        }
        for h in &homes {
            let mut parts = Vec::new();
            let names: Vec<&String> = from.by_name.keys().filter(|n| self.core_home(n) == *h).collect();
            let mut inc = self.includes(from, &names);
            if h == "Rust::Cellular" {
                // `impl Tr for &&String`: a method that is left to the trait is in its module.
                for (id, _, _) in &self.on_cells {
                    let sig = &self.cx.sigs[self.instances[*id].callee.sig];
                    let line = format!("include {}", type_name(&sig.trait_name));
                    if sig.in_trait && sig.user && self.cx.is_user_trait(&sig.trait_name) && !inc.contains(&line) {
                        inc.push(line);
                    }
                }
            }
            if !inc.is_empty() {
                let traits = || user.traits.iter().map(|t| type_name(&t.name)).collect();
                parts.push(if has_names(h) { unhide(&inc.join("\n"), &traits()) } else { inc.join("\n") });
            }
            let mut only = Vec::new();
            for (i, x) in self.instances.iter().enumerate() {
                if x.home == *h && shared.get(&i) != Some(&true) && !parts.contains(&done[i]) && !done[i].is_empty() {
                    parts.push(done[i].clone());
                    let of = con_name(&peel(&x.callee.self_ty));
                    if h == "Rust::Held" && !x.is_static && self.cx.is_user(&of) && !self.cx.is_user_trait(&self.cx.sigs[x.callee.sig].trait_name) {
                        only.push(format!("only ::{}, :{}, :{}", type_name(&of), x.base, x.name));
                    }
                }
            }
            if !only.is_empty() {
                parts.push(only.join("\n")); // what std asks a Box for
            }
            if !parts.is_empty() {
                // (And where every object has a method by some name, a part of a list no longer asks the list for its own.)
                if h == "Array" && (self.cx.low || homes.iter().any(|h| h == "Object") || self.changes_slices(user)) {
                    // `v[1..3].fill_with(0)` has to reach v, and `v[1..3].at()` to say where that is: part of a list is a class of its own.
                    let (own, parts): (Vec<String>, Vec<String>) = parts.into_iter().partition(|p| plain(p).starts_with("def self."));
                    if !own.is_empty() {
                        out.push(format!("class Array\n{}\nend", indent(&own.join("\n\n"))));
                    }
                    if !parts.is_empty() {
                        let both = "class Array\n  include Rust::OnSlices\nend\n\nclass Rust::Slice\n  include Rust::OnSlices\nend";
                        out.push(format!("# For lists and for parts of them.\nmodule Rust::OnSlices\n{}\nend\n\n{}", indent(&parts.join("\n\n")), both));
                    }
                    continue;
                }
                if self.tables && (*h == self.core_home("HashMap") || *h == self.core_home("HashSet")) {
                    // With another hasher than std's, a map is of a class of the runtime.
                    let (own, parts): (Vec<String>, Vec<String>) = parts.into_iter().partition(|p| plain(p).starts_with("def self."));
                    if !own.is_empty() {
                        out.push(format!("class {}\n{}\nend", h, indent(&own.join("\n\n"))));
                    }
                    if !parts.is_empty() {
                        let (all, table) = if *h == self.core_home("HashMap") { ("Rust::OnMaps", "Rust::HashTable") } else { ("Rust::OnSets", "Rust::HashTableSet") };
                        let both = [h.as_str(), table].map(|c| format!("class {}\n  include {}\nend", c, all)).join("\n\n");
                        out.push(format!("# With std's hasher and with others.\nmodule {}\n{}\nend\n\n{}", all, indent(&parts.join("\n\n")), both));
                    }
                    continue;
                }
                let word = if ["Rust::Bool", "Rust::Bounds", "Rust::Cellular"].contains(&h.as_str()) { "module" } else { "class" };
                out.push(format!("{} {}\n{}\nend", word, h, indent(&parts.join("\n\n"))));
                // Ruby has two classes for what Rust calls functions.
                if h == "Proc" && done.iter().any(|t| t.contains("method(:")) {
                    out.push(format!("class Method\n{}\nend", indent(&parts.join("\n\n"))));
                }
            }
        }
        out
    }

    fn struct_head(&mut self, s: &StructDef) -> String {
        if s.is_union {
            return format!("class {} < Rust::Union", type_name(&s.name));
        }
        let names: Vec<String> = s.fields.iter().map(|f| format!(":{}", ident(&f.name))).collect();
        let macro_name = if s.shape == Shape::Named { "fields" } else { "tuple_fields" };
        let head = format!("class {} < Rust::Struct\n  {} {}", type_name(&s.name), macro_name, names.join(", "));
        let head = head.trim_end().to_string();
        // (Not what it is called here: with a `const X` next to it, a `struct X` is `X_2`.)
        let homes = &self.cx.homes.paths;
        let own = homes.get(&s.name).unwrap_or(&s.name);
        let raw = own.rsplit("::").next().unwrap().trim_start_matches("r#");
        let head = if type_name(&s.name).trim_start_matches("Std::") == raw { head } else { format!("{}\n  named_in_rust \"{}\"", head, raw) };
        let head = match self.order_of(&s.name) {
            Some(how) => format!("{}\n  include Rust::{}", head, how),
            None => head,
        };
        match written_names(&s.fields) {
            Some(names) => format!("{}\n  debug_names {}", head, names),
            None => head,
        }
    }

    fn has_shared_clones(&mut self, name: &str) -> bool {
        !self.asks_capacity && !self.changed_enums.contains(name) && self.shares_clones(name)
    }

    fn enum_head(&mut self, e: &EnumDef) -> String {
        let mut lines = vec![format!("class {} < Rust::Enum", type_name(&e.name))];
        if let Some(how) = self.order_of(&e.name) {
            lines.push(format!("  include Rust::{}", how));
        }
        if self.has_shared_clones(&e.name) {
            lines.push("  clones_are_shared".to_string());
        }
        let discrs = self.cx.discriminants(&e.name);
        for (v, d) in e.variants.iter().zip(discrs) {
            let name = type_name(&v.name);
            let discr = if v.discr.is_some() { format!(", {}", d) } else { String::new() };
            let said = v.name.trim_start_matches("r#");
            let line = match v.shape {
                Shape::Unit => format!("  {} = unit(:{}{})", name, said, discr),
                Shape::Tuple => format!("  {} = tuple(:{}, {}{})", name, said, v.fields.len(), discr),
                Shape::Named => {
                    let names: Vec<String> = v.fields.iter().map(|f| format!(":{}", ident(&f.name))).collect();
                    format!("  {} = named(:{}, {}{})", name, said, names.join(", "), discr.replace(", ", ", discr: "))
                }
            };
            lines.push(line);
            if let Some(names) = written_names(&v.fields) {
                lines.push(format!("  {}.debug_names {}", name, names));
            }
        }
        lines.join("\n")
    }
}

// A module has to exist before another includes it.
fn supers_first(traits: &Vec<TraitDef>) -> Vec<&TraitDef> {
    fn visit<'a>(t: &'a TraitDef, all: &HashMap<&str, &'a TraitDef>, done: &mut HashSet<String>, out: &mut Vec<&'a TraitDef>) {
        if !done.insert(t.name.clone()) {
            return;
        }
        for s in &t.supers {
            if let Some(s) = all.get(con_name(s).as_str()) {
                visit(s, all, done, out);
            }
        }
        out.push(t);
    }
    let all: HashMap<&str, &TraitDef> = traits.iter().map(|t| (t.name.as_str(), t)).collect();
    let mut done = HashSet::new();
    let mut out = Vec::new();
    for t in traits {
        visit(t, &all, &mut done, &mut out);
    }
    out
}

// Field names that Ruby made us change, as `{:?}` should still print them.
fn written_names(fields: &Vec<FieldDef>) -> Option<String> {
    if fields.iter().all(|f| ident(&f.name) == f.name) {
        return None;
    }
    let names: Vec<String> = fields.iter().map(|f| format!("\"{}\"", f.name.trim_start_matches("r#"))).collect();
    Some(names.join(", "))
}

fn core_or_user(is_user: bool, name: &str) -> String {
    if is_user { name.to_string() } else { core_class(name) }
}

// `+` cannot take a suffix; `add` can.
fn method_word(base: &str, name: &str) -> String {
    if is_word(base) { base.to_string() } else { method_ident(name) }
}

fn args_of(t: &Ty) -> String {
    let parts: Vec<String> = payload(t).iter().map(|a| show(&unlabelled(a, false))).collect();
    parts.join(", ")
}

// How many closures and kinds of iterators are still known in there.
fn names_in(t: &Ty) -> usize {
    match t {
        Ty::Con(n, args) => (n == "closure" && args.len() == 2 && !is_con(&args[1], "?") || n == "Iter" && args.len() > 2) as usize + args.iter().map(names_in).sum::<usize>(),
        Ty::Ref(x) | Ty::RefMut(x) => names_in(x),
        Ty::Fn(args, ret) => args.iter().map(names_in).sum::<usize>() + names_in(ret),
        _ => 0,
    }
}

fn owner_key(t: &Ty) -> String {
    match t {
        Ty::Ref(t) => format!("&{}", owner_key(t)),
        Ty::RefMut(t) => format!("&mut {}", owner_key(t)),
        Ty::Param(_) => "*".to_string(),
        other => con_name(other),
    }
}

// What this does, but for the types in it.
fn gist_of(e: &Expr) -> Vec<String> {
    let mut out = Vec::new();
    walk(e, &mut |e| out.push(gist_part(e)));
    out
}

fn gist_part(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Path(p) => p.segs.join("::"),
        ExprKind::Int(s, _) | ExprKind::Float(s) | ExprKind::Str(s) | ExprKind::Method(_, s, _, _) | ExprKind::Field(_, s) => s.clone(),
        ExprKind::Unary(s, _) | ExprKind::Binary(s, _, _) | ExprKind::Assign(s, _, _) | ExprKind::Macro(s, _) => s.clone(),
        ExprKind::Char(c) => c.to_string(),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Format(pieces) => pieces.iter().map(|p| format!("{}{{{}}}", p.lit, p.spec)).collect(),
        _ => String::new(),
    }
}

// `fn addr(self) -> usize { (self as *const T).addr() }`: this leaves it to the other one.
pub fn hands_on(f: &FnDef) -> bool {
    let name = &f.name;
    let (mut on, mut else_what) = (false, false);
    let opens = |n: &str| ["cast_const", "cast_mut", "cast", "as_ref", "as_mut", "get_mut", "as_deref_mut", "pin_as_deref_mut"].contains(&n);
    if let Some(b) = &f.body {
        walk_block(b, &mut |e| match &e.kind {
            ExprKind::Method(_, n, _, _) if n == name => on = true,
            ExprKind::Path(p) if p.segs.len() > 1 && p.segs[p.segs.len() - 1] == *name => on = true,
            ExprKind::Method(_, n, _, _) => else_what = else_what || !opens(n),
            ExprKind::Path(p) => else_what = else_what || p.segs.len() > 1 && p.segs[0] != "Pin" && !opens(&p.segs[p.segs.len() - 1]),
            ExprKind::Unary(op, _) => else_what = else_what || op != "*",
            ExprKind::Cast(_, _) | ExprKind::Block(_) | ExprKind::Call(_, _) | ExprKind::Ref(_, _) | ExprKind::Return(_) => {}
            _ => else_what = true,
        });
    }
    on && !else_what
}
