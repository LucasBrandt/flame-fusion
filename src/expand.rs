// Reads a crate's source into one stream of tokens, ready to parse: pulls in the files its `mod`
// items name, leaves out what a cfg turned off, and expands the macros that write items. What is
// inside function bodies is left for the parser.
use std::collections::HashSet;
use std::rc::Rc;

use crate::ast::{add_file, die, file_path, note_text, read_text};
use crate::crates::{Attr, Attrs};
use crate::bridge::{Call, Export, ProcKind};
use crate::lexer::{lex_for, older_word, Tok, BLANK, GIVEN, T};
use crate::macros::{caller, is_hidden, punct, settle, shown_only, whole_operand, EXACT};
use crate::modules::{group_end, item_at, off_inside, visibility};
use crate::prelude::words;
use crate::parser::{parent_dir, Parser, DERIVES};
use crate::tokens::KEYWORDS;

// Where a module's children live, and what a #[path] on them is relative to.
#[derive(Clone)]
pub struct Place {
    children: String,
    beside: String,
    file: String, // that all of this was read from
    in_block: bool,
}

impl Place {
    pub fn next_to(file: &str) -> Place {
        let dir = parent_dir(file);
        Place { children: dir.clone(), beside: dir, file: file.to_string(), in_block: false }
    }

    // What a `#[path]` in here means.
    fn at(&self, path: &str) -> String {
        if path.starts_with('/') { path.to_string() } else { format!("{}/{}", self.beside, path) }
    }

    // `mod name { .. }` in here. A `#[path]` on that one is a directory.
    fn inside(&self, name: &str, path: Option<String>) -> Place {
        let in_block = self.in_block && path.is_none();
        let dir = match path {
            Some(p) => self.at(&p),
            None => format!("{}/{}", self.children, name),
        };
        Place { children: dir.clone(), beside: dir, file: self.file.clone(), in_block }
    }

    // The file of `mod name;`, if there is one, and the place that is.
    fn file_of(&self, name: &str, path: Option<String>) -> Option<Place> {
        if let Some(p) = path {
            return Some(Place::next_to(&self.at(&p)));
        }
        let nested = format!("{}/{}", self.children, name);
        let flat = format!("{}.rs", nested);
        if std::path::Path::new(&flat).is_file() {
            return Some(Place { children: nested, beside: self.children.clone(), file: flat, in_block: false });
        }
        let file = format!("{}/mod.rs", nested);
        if std::path::Path::new(&file).is_file() { Some(Place::next_to(&file)) } else { None }
    }
}

fn is(toks: &Vec<Tok>, i: usize, s: &str) -> bool {
    i < toks.len() && toks[i].text == s && (toks[i].kind == T::Punct || toks[i].kind == T::Ident)
}

// Which of `Parser::places` a module has, by the bracket that opens it, once it has been walked.
pub fn place_of(open: &Tok) -> Option<usize> {
    if open.suffix.is_empty() { None } else { open.suffix.parse().ok() }
}

// Does the module that starts here say `#![macro_use]`?
fn lifts_macros(toks: &Vec<Tok>, from: usize) -> bool {
    let mut i = from;
    while is(toks, i, "#") && is(toks, i + 1, "!") {
        if is(toks, i + 3, "macro_use") {
            return true;
        }
        i = group_end(toks, i + 2);
    }
    false
}

fn word(s: &str, line: usize) -> Tok {
    let mut t = punct(s, line);
    t.kind = T::Ident;
    t
}

// Attributes the compiler knows itself. No macro can take these names.
const BUILTIN: [&str; 53] = [
    "allow", "automatically_derived", "bench", "cfg", "cfg_attr", "cold", "crate_name", "crate_type", "debugger_visualizer", "default", "deny", "deprecated",
    "derive", "doc", "expect", "export_name", "feature", "forbid", "global_allocator", "ignore", "inline", "instruction_set", "link", "link_name",
    "link_ordinal", "link_section", "macro_export", "macro_use", "must_use", "naked", "no_builtins", "no_core", "no_implicit_prelude", "no_main", "no_mangle",
    "no_std", "non_exhaustive", "panic_handler", "path", "proc_macro", "proc_macro_attribute", "proc_macro_derive", "recursion_limit", "repr", "rb", "should_panic",
    "target_feature", "test", "track_caller", "type_length_limit", "used", "warn", "windows_subsystem",
];

// The tools rustc lets annotate code: `#[rustfmt::skip]`.
fn tool(name: &str) -> bool {
    ["rustfmt::", "clippy::", "diagnostic::", "miri::", "rust_analyzer::"].iter().any(|t| name.starts_with(t))
}

// Where the attributes from `i` on end, and whether any of them could be a procedural macro.
pub fn macro_attrs(toks: &Vec<Tok>, i: usize) -> (usize, bool) {
    let mut i = i;
    let mut asks = false;
    while is(toks, i, "#") && i + 1 < toks.len() {
        let open = if is(toks, i + 1, "!") { i + 2 } else { i + 1 };
        let end = group_end(toks, open);
        let name = toks[open + 1].text.as_str();
        asks = asks || match name {
            "derive" | "cfg_attr" => toks[open + 2..end].iter().any(|t| t.kind == T::Ident && !DERIVES.contains(&t.text.as_str())),
            _ => !BUILTIN.contains(&name),
        };
        i = end;
    }
    (i, asks)
}

// What an item's attributes came to.
enum Ran {
    Nothing,
    Later, // some macro is not known yet
    Made(Vec<Tok>, usize), // tokens to put in its place, and where it ended
}

// An attribute as it could have been written.
// What a walk over tokens leaves: some of them, and new ones.
enum Part {
    Kept(usize, usize),
    Made(Vec<Tok>),
}

fn written(a: &Attr, line: usize, out: &mut Vec<Tok>) {
    let mut hash = punct("#", line);
    hash.gap = false;
    let mut open = punct("[", line);
    open.gap = false;
    out.extend([hash, open]);
    out.extend(a.path.iter().cloned());
    out.extend(a.args.iter().cloned());
    out.push(punct("]", line));
}

fn strip_brackets(args: &Vec<Tok>) -> Vec<Tok> {
    if args.len() > 2 { args[1..args.len() - 1].to_vec() } else { Vec::new() }
}

// The type that these tokens begin with, without its attributes: what a derive goes by. All types without fields are the same to it.
fn shape_of(toks: &Vec<Tok>, cfgs: &HashSet<String>) -> Option<Vec<String>> {
    let toks = configured(toks, cfgs);
    let at = visibility(&toks, macro_attrs(&toks, 0).0).1;
    let it = item_at(&toks, at).filter(|it| ["struct", "enum", "union"].contains(&it.kind.as_str()))?;
    let mut out = Vec::new();
    let mut i = at;
    while i < it.end {
        if is(&toks, i, "#") && is(&toks, i + 1, "[") {
            i = group_end(&toks, i + 1);
            continue;
        }
        out.push(toks[i].text.clone());
        i += 1;
    }
    let none = [&["(", ")", ";"][..], &["{", "}"], &[";"]].into_iter().find(|n| it.kind == "struct" && out.ends_with(&n.iter().map(|s| s.to_string()).collect::<Vec<_>>()));
    if let Some(none) = none {
        out.truncate(out.len() - none.len());
    }
    Some(out)
}

// A type as a derive macro gets to see it: without what a cfg turned off.
fn configured(toks: &Vec<Tok>, cfgs: &HashSet<String>) -> Vec<Tok> {
    if !toks.iter().any(|t| t.kind == T::Ident && (t.text == "cfg" || t.text == "cfg_attr")) {
        return toks.clone();
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        if !is(toks, i, "#") || !is(toks, i + 1, "[") {
            out.push(toks[i].clone());
            i += 1;
            continue;
        }
        let mut attrs = Attrs::default();
        let start = i;
        i = attrs.read(toks, start, cfgs);
        if attrs.off {
            let mut angles = 0;
            while i < toks.len() && !is(toks, i, ")") && !is(toks, i, "}") {
                if is(toks, i, ",") && angles <= 0 {
                    i += 1;
                    break;
                }
                angles += match toks[i].text.as_str() {
                    "<" | "<-" => 1,
                    ">" => -1,
                    ">>" => -2,
                    _ => 0,
                };
                i = if is(toks, i, "(") || is(toks, i, "[") || is(toks, i, "{") { group_end(toks, i) } else { i + 1 };
            }
            continue;
        }
        // A cfg that holds stays where it is.
        let mut k = start;
        while k < i {
            let end = group_end(toks, k + 1);
            if is(toks, k + 2, "cfg_attr") {
                let mut some = Attrs::default();
                some.read(&toks[k..end].to_vec(), 0, cfgs);
                for a in &some.list {
                    written(a, toks[k].line, &mut out);
                }
            } else {
                out.extend(toks[k..end].iter().cloned());
            }
            k = end;
        }
    }
    out
}

// Where those end that `Tok.ends` counts and that began at `at`, the longest first.
fn shorter(toks: &[Tok], at: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let end = toks.len().min(at + toks[at].whole);
    let mut i = at;
    while i < end {
        i = if i > at && toks[i].whole > 0 { i + toks[i].whole } else { i + 1 };
        if i < end {
            out.extend((0..toks[i - 1].ends()).map(|_| i));
        }
    }
    out.reverse();
    out
}

// What a macro was given as `$t:ty` or so is a group, also if it came by way of other macros, and a `$v:vis` that was nothing is one with
// nothing in it. `end`: so many of those are at the end.
fn grouped(toks: Vec<Tok>, end: usize) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut open: Vec<usize> = Vec::new(); // where those that are not over yet end
    let empty = |line: usize| [shown_only("(", line), Tok { past: BLANK, ..shown_only(")", line) }];
    let lengths: Vec<usize> = (0..toks.len()).map(|i| if toks[i].whole > 0 && is_hidden(&toks[i]) { group_end(&toks, i) - i } else { 0 }).collect();
    let more: Vec<Vec<usize>> = if toks.iter().any(|t| t.ends() > 0) { (0..toks.len()).map(|i| shorter(&toks, i)).collect() } else { Vec::new() };
    for (i, t) in toks.into_iter().enumerate() {
        while open.last() == Some(&i) {
            open.pop();
            out.push(shown_only(")", t.line));
        }
        let had = out.last().is_some_and(|b| b.suffix.starts_with('~') && ["(", "<"].contains(&b.text.as_str()));
        let itself = had && t.suffix == EXACT && t.text == ")";
        let at = out.len() - itself as usize;
        for _ in itself as usize..t.blanks() {
            out.splice(at..at, empty(t.line));
        }
        let whole = if t.kind == T::Life && t.past & GIVEN > 0 { 1 } else { t.whole };
        // (Its own brackets do if there is no more to it.)
        if whole > 0 && !had && whole != lengths[i] {
            out.push(shown_only("(", t.line));
            open.push(i + whole);
        }
        for end in more.get(i).into_iter().flatten() {
            out.push(shown_only("(", t.line));
            open.push(*end);
        }
        out.push(Tok { past: t.past % BLANK + itself as usize * BLANK, ..t });
    }
    out.extend(open.iter().map(|_| shown_only(")", 0)));
    out.extend((0..end).flat_map(|_| empty(0)));
    out
}

// An item that was a macro's `$i:item` is not a group any more once an attribute has been read with it.
fn bare_item(toks: &[Tok]) -> Vec<Tok> {
    let all = toks.to_vec();
    let grouped = all.first().is_some_and(|t| t.suffix == EXACT && t.text == "(") && group_end(&all, 0) == all.len();
    let mut out = if grouped { all[1..all.len() - 1].to_vec() } else { all };
    let len = out.len();
    if let Some(first) = out.first_mut().filter(|t| t.whole == len) {
        first.whole = 0;
    }
    out
}

impl Parser {
    // Has a procedural macro do its work. The call is `self.call`.
    pub fn run_proc(&mut self, id: usize, args: Option<Vec<Tok>>, mut input: Vec<Tok>) -> Vec<Tok> {
        if self.blank_end > 0 || input.iter().any(|t| t.blanks() > 0 || t.whole > 0 || t.kind == T::Life) {
            input = grouped(input, std::mem::take(&mut self.blank_end));
        }
        let def = Rc::clone(&self.macro_list[id]);
        let proc = def.proc.as_ref().unwrap();
        if self.local_marks.contains_key(&self.call.mark) {
            // What it makes up looks like the caller's, but no such macro wrote it.
            self.marks += 1;
            self.mark_parents.insert(self.marks, self.call.mark);
            self.call.mark = self.marks;
        }
        self.marks += 1;
        let user = self.mods.krate;
        let call = Call {
            krate: def.krate,
            program: &self.mods.crates[def.krate].path,
            index: proc.index,
            kind: proc.kind,
            at: self.call.clone(),
            mark: self.marks,
            user,
            edition: self.mods.crates[def.krate].edition,
            env: &self.mods.crates[user].env,
        };
        let mut out = self.bridge.call(call, args, input);
        for t in out.iter_mut().filter(|t| t.kind == T::Ident && t.raw.is_empty()) {
            if self.mods.edition_of(t) < 2018 {
                older_word(t);
            }
        }
        if out.iter().any(|t| t.suffix == EXACT) {
            let seen = self.for_macros(&out);
            let mut blanks = 0;
            let mut left = Vec::new();
            let mut quoted = 0; // up to where `stringify!` is given something: it shows that a group is there
            for i in 0..out.len() {
                let mut t = out[i].clone();
                if i > 1 && is(&out, i - 1, "!") && out[i - 2].text == "stringify" && t.kind == T::Punct {
                    quoted = quoted.max(group_end(&out, i));
                }
                if t.suffix != EXACT || seen.iter().any(|(from, to)| *from <= i && i < *to) {
                    t.past += blanks * BLANK;
                    blanks = 0;
                    left.push(t);
                } else {
                    blanks += t.blanks() + (i < quoted && t.text == "(" && out[i + 1].suffix == EXACT && out[i + 1].text == ")") as usize;
                }
            }
            out = left;
        }
        out
    }

    // The procedural macro a path of tokens names, if it is one of this kind.
    fn proc_named(&self, path: &Vec<Tok>, kind: ProcKind) -> Option<usize> {
        let mut segs: Vec<String> = path.iter().filter(|t| t.kind == T::Ident).map(|t| t.text.clone()).collect();
        if !path.is_empty() && path[0].text == "::" {
            segs.insert(0, self.mods.root_for(&path[0]));
        }
        if segs.is_empty() {
            return None;
        }
        let id = self.find_macro(&path[0], &segs)?;
        if self.macro_list[id].proc.as_ref().is_some_and(|p| p.kind == kind) { Some(id) } else { None }
    }

    // The body of a macro_rules! rule, with every `$` marked that a procedural macro will see.
    pub fn tag_exact(&self, body: &Vec<Tok>) -> Vec<Tok> {
        let mut out = body.clone();
        for (from, to) in self.for_macros(body) {
            for t in out[from..to].iter_mut().filter(|t| t.kind == T::Punct && t.text == "$") {
                t.suffix = EXACT.to_string();
            }
        }
        out
    }

    // Which of these tokens procedural macros will get.
    fn for_macros(&self, body: &Vec<Tok>) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < body.len() {
            let mut end = i;
            if is(body, i, "!") && i + 1 < body.len() {
                let mut from = i;
                while from > 0 && (body[from - 1].kind == T::Ident || is(body, from - 1, "::")) {
                    from -= 1;
                }
                if self.proc_named(&body[from..i].to_vec(), ProcKind::Bang).is_some() {
                    end = group_end(body, i + 1);
                }
            } else if is(body, i, "#") && is(body, i + 1, "[") {
                let (past, asks) = macro_attrs(body, i);
                if asks && self.any_proc(&body[i..past].to_vec()) {
                    end = self.item_end(body, past);
                }
                end = end.max(past);
            }
            if end > i {
                out.push((i, end));
            }
            i = end.max(i + 1);
        }
        out
    }

    // Is there a procedural macro among these attributes?
    fn any_proc(&self, toks: &Vec<Tok>) -> bool {
        let mut i = 0;
        while i + 2 < toks.len() {
            let end = group_end(toks, i + 1);
            let inside = toks[i + 2..end - 1].to_vec();
            if is(&inside, 0, "derive") {
                let args = strip_brackets(&inside[1..].to_vec());
                if args.split(|t| t.text == ",").any(|p| self.proc_named(&p.to_vec(), ProcKind::Derive).is_some()) {
                    return true;
                }
            }
            let path: Vec<Tok> = inside.iter().take_while(|t| t.kind == T::Ident || t.text == "::").cloned().collect();
            if self.proc_named(&path, ProcKind::Attribute).is_some() {
                return true;
            }
            i = end;
        }
        false
    }

    // Runs the first procedural macro among the attributes at `at`.
    fn run_attributes(&mut self, toks: &Vec<Tok>, at: usize) -> Ran {
        let (start, asks) = macro_attrs(toks, at);
        let test = (at..start).any(|i| is(toks, i, "test"));
        if !asks && !test {
            return Ran::Nothing;
        }
        let cfgs = self.mods.crates[self.mods.krate].cfgs.clone();
        let mut attrs = Attrs::default();
        attrs.read(toks, at, &cfgs);
        if attrs.off {
            return Ran::Nothing;
        }
        let line = if start < toks.len() { toks[start].line } else { return Ran::Nothing };
        let end = self.item_end(toks, start);
        let item = bare_item(&toks[start..end]);
        let mut later = false;
        for (k, a) in attrs.list.iter().enumerate() {
            if a.name == "derive" {
                match self.run_derives(&attrs.list, k, &item, line) {
                    Ran::Nothing => continue,
                    Ran::Later => return Ran::Later,
                    Ran::Made(made, _) => return Ran::Made(made, end),
                }
            }
            if a.name != "test" && BUILTIN.contains(&a.name.as_str()) || tool(&a.name) || self.helpers.contains(&a.name) {
                continue;
            }
            let Some(id) = self.proc_named(&a.path, ProcKind::Attribute) else {
                later = later || a.name != "test";
                continue;
            };
            let mut rest = Vec::new();
            // `#[test]` and `#[derive(Clone)]` are macros like any other, and have had their turn if they came first.
            let early = |a: &Attr| a.name == "test" || a.name == "derive";
            let had: Vec<&Attr> = attrs.list[..k].iter().filter(|a| early(a)).collect();
            for (n, other) in attrs.list.iter().enumerate() {
                if n != k && !(n < k && early(other)) {
                    let at = rest.len();
                    written(other, line, &mut rest);
                    rest[at].raw = other.args.first().map_or(String::new(), |t| t.raw.clone()); // still a comment
                }
            }
            rest.extend(item.iter().cloned());
            self.call = a.path[a.path.len() - 1].clone();
            if !a.args.is_empty() && a.args[0].text == "=" {
                die(self.call.line, "key-value macro attributes are not supported");
            }
            let derived = had.iter().any(|a| a.name == "derive");
            let before = if derived { shape_of(&item, &cfgs) } else { None };
            let out = self.run_proc(id, Some(strip_brackets(&a.args)), rest);
            let mut made = Vec::new();
            if derived && (before.is_none() || shape_of(&out, &cfgs) != before) {
                // They have seen it as it was.
                let item = configured(&item, &cfgs);
                made.extend(out);
                for d in had.iter().filter(|a| a.name == "derive").flat_map(|a| a.args.iter()).filter(|t| t.kind == T::Ident && !["std", "core", "fmt", "cmp", "clone", "marker", "hash", "default"].contains(&t.text.as_str())) {
                    match crate::derived::derived(&item, &d.text, self.mods.krate) {
                        Some(code) => made.extend(code),
                        None => die(line, &format!("`{}` derived above a macro that changes the item is not supported; put it below", d.text)),
                    }
                }
                return Ran::Made(made, end);
            }
            for t in had {
                written(t, line, &mut made);
            }
            made.extend(out);
            return Ran::Made(made, end);
        }
        if later { Ran::Later } else { Ran::Nothing }
    }

    // Runs the procedural macros in the `#[derive(..)]` that is attribute `k`, and leaves the others.
    fn run_derives(&mut self, list: &Vec<Attr>, k: usize, item: &Vec<Tok>, line: usize) -> Ran {
        let mut kept: Vec<Tok> = Vec::new();
        let mut found = Vec::new();
        for path in strip_brackets(&list[k].args).split(|t| t.text == ",") {
            let path = path.to_vec();
            if path.is_empty() {
                continue;
            }
            let last = path[path.len() - 1].clone();
            if let Some(id) = self.proc_named(&path, ProcKind::Derive) {
                found.push((id, last));
            } else if DERIVES.contains(&last.text.as_str()) {
                kept.extend(path);
                kept.push(punct(",", line));
            } else {
                let name: String = path.iter().map(|t| t.text.as_str()).collect();
                self.unresolved.push((format!("derive macro `{}`", name), last.line));
                return Ran::Later;
            }
        }
        if found.is_empty() {
            return Ran::Nothing;
        }
        let cfgs = self.mods.crates[self.mods.krate].cfgs.clone();
        let mut input = Vec::new();
        for (n, a) in list.iter().enumerate() {
            if n > k || n < k && a.name != "derive" {
                written(a, line, &mut input);
            }
        }
        input.extend(configured(item, &cfgs));
        let mut out = Vec::new();
        if !kept.is_empty() {
            out.extend([punct("#", line), punct("[", line), word("derive", line), punct("(", line)]);
            out.extend(kept);
            out.extend([punct(")", line), punct("]", line)]);
        }
        for a in list.iter().enumerate().filter(|(n, _)| *n != k).map(|x| x.1) {
            written(a, line, &mut out);
        }
        out.extend(item.iter().cloned());
        out = settle(&out);
        for (id, name) in found {
            let helpers = self.macro_list[id].proc.as_ref().unwrap().helpers.clone();
            self.helpers.extend(helpers);
            self.call = name;
            out.extend(self.run_proc(id, None, input.clone()));
        }
        Ran::Made(out, 0)
    }

    // The end of the item, macro call or statement that starts at `at`, past its attributes.
    fn item_end(&self, toks: &Vec<Tok>, at: usize) -> usize {
        if is(toks, at, "(") && toks[at].suffix == EXACT && item_at(toks, visibility(toks, at + 1).1).is_some() {
            return group_end(toks, at);
        }
        let at = visibility(toks, at).1;
        if let Some(it) = item_at(toks, at) {
            return it.end;
        }
        if let Some(end) = whole_operand(toks, at) {
            return end;
        }
        let mut i = at;
        while i < toks.len() && !is(toks, i, ";") && !is(toks, i, "}") {
            let brace = is(toks, i, "{");
            i = if brace || is(toks, i, "(") || is(toks, i, "[") { group_end(toks, i) } else { i + 1 };
            if brace {
                return i;
            }
        }
        if is(toks, i, ";") { i + 1 } else { i }
    }

    // Runs the attributes on the items of a block, or of the part of it that ends at `end`. Returns where it ends then.
    fn block_attributes(&mut self, outer: usize, end: usize) -> usize {
        let mut end = end;
        let mut i = self.pos;
        let mut start = true;
        while i < end {
            if start && is(&self.toks, i, "#") {
                let toks = std::mem::take(&mut self.toks);
                let ran = self.run_attributes(&toks, i);
                self.toks = toks;
                if let Ran::Made(made, stop) = ran {
                    let n = made.len();
                    self.toks.splice(i..stop, made);
                    end = end + n + i - stop;
                    self.scan_expansion(outer, end);
                    continue;
                }
                i = macro_attrs(&self.toks, i).0;
            }
            if i < end && start {
                if let Some(it) = item_at(&self.toks, visibility(&self.toks, i).1) {
                    i = it.end;
                    continue;
                }
            }
            start = is(&self.toks, i, ";") || is(&self.toks, i, "{");
            let group = is(&self.toks, i, "(") || is(&self.toks, i, "[") || is(&self.toks, i, "{");
            i = if group { group_end(&self.toks, i) } else { i + 1 };
        }
        end
    }

    // What is left to do for the items of a block, or of a part of it, once their names are known.
    pub fn block_items(&mut self, outer: usize, end: usize) {
        let mut end = end;
        if self.mods.crates[self.mods.krate].hosts {
            end = self.block_attributes(outer, end);
        }
        if !std::mem::take(&mut self.mods.unread) {
            return;
        }
        // As in `load_crate`. By now the macros on the modules here have seen them, and the block's own macros are known.
        self.patient = true;
        let mut stuck = usize::MAX;
        loop {
            self.unresolved.clear();
            self.waiting = 0;
            let mark = self.macro_log.len();
            end = self.block_modules(end);
            self.forget_macros(mark);
            let left = self.unresolved.len() + self.waiting;
            if left == 0 || left == stuck && !self.patient {
                break;
            }
            self.patient = left != stuck;
            stuck = left;
        }
        self.mods.scan(&self.toks, self.pos, end, self.cur);
        self.mods.unread = false;
    }

    // Puts what `walk` makes of the modules among the statements up to `end` in their place.
    fn block_modules(&mut self, end: usize) -> usize {
        let (mut i, mut start, mut end) = (self.pos, true, end);
        while i < end {
            let from = i;
            let mut attrs = Attrs::default();
            if start && is(&self.toks, i, "#") {
                i = attrs.read(&self.toks, i, &self.mods.crates[self.mods.krate].cfgs);
            }
            let at = visibility(&self.toks, i).1;
            let Some(it) = item_at(&self.toks, at).filter(|_| start) else {
                let brace = is(&self.toks, i, "{");
                let group = brace || is(&self.toks, i, "(") || is(&self.toks, i, "[");
                start = is(&self.toks, i, ";") || brace;
                i = if group { group_end(&self.toks, i) } else { i + 1 };
                continue;
            };
            i = it.end;
            if attrs.off || it.kind != "macro_rules" && it.kind != "mod" {
                continue;
            }
            let toks = std::mem::take(&mut self.toks);
            if it.kind == "macro_rules" {
                self.macro_def_in(&toks, at, it.end);
                self.toks = toks;
                continue;
            }
            // In a block, only `#[path]` says where a file is, and the way there does not go through the name of the file at hand.
            let mut place = self.places[self.place].clone();
            let file = file_path(toks[at].line);
            if file != place.file && self.included.contains(&file) {
                place = Place::next_to(&file);
            }
            place.children = place.beside.clone();
            place.in_block = true;
            let mut made = Vec::new();
            self.walk(toks[from..it.end].to_vec(), &place, &mut made);
            self.toks = toks;
            let Some(Part::Made(made)) = made.pop() else { continue };
            i = from + made.len();
            end = end + i - it.end;
            self.toks.splice(from..it.end, made);
        }
        end
    }

    // On an item of an impl or a trait: runs the first macro among its attributes, if there is one.
    pub fn assoc_attributes(&mut self) -> bool {
        let toks = std::mem::take(&mut self.toks);
        let ran = self.run_attributes(&toks, self.pos);
        self.toks = toks;
        if let Ran::Made(made, end) = ran {
            self.plain = false;
            self.toks.splice(self.pos..end, made);
            return true;
        }
        false
    }

    // Notes a macro that a macro crate defines.
    fn export(&mut self, attrs: &Attrs, function: &str) {
        let mut e = Export { kind: ProcKind::Bang, name: function.to_string(), function: function.to_string(), helpers: Vec::new() };
        if attrs.has("proc_macro_attribute") {
            e.kind = ProcKind::Attribute;
        } else if let Some(a) = attrs.get("proc_macro_derive") {
            // `(Name, attributes(a, b))`
            let words: Vec<&Tok> = a.args.iter().filter(|t| t.kind == T::Ident).collect();
            e.kind = ProcKind::Derive;
            e.name = words[0].text.clone();
            e.helpers = words.iter().skip(2).map(|t| t.text.clone()).collect();
        } else if !attrs.has("proc_macro") {
            return;
        }
        self.exports.push(e);
    }

    fn read_source(&mut self, path: &str) -> Vec<Tok> {
        let text = match read_text(path) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("error: cannot read {}", path);
                std::process::exit(1)
            }
        };
        // rustc does not see these either.
        let text = text.trim_start_matches('\u{FEFF}').replace("\r\n", "\n");
        self.rich_fns = self.rich_fns || ["  mod ", "{ mod ", "] mod ", "  pub mod ", " #[macro_export]", ".rs\""].iter().any(|s| text.contains(s));
        let base = add_file(path);
        note_text(base, &text);
        let krate = &self.mods.crates[self.mods.krate];
        let mut toks = lex_for(&text, self.mods.krate, base + 1, krate.hosts, krate.edition < 2021);
        toks.pop();
        if self.mods.crates[self.mods.krate].edition < 2018 {
            toks.iter_mut().for_each(older_word);
        }
        let deps = self.mods.crates[self.mods.krate].deps.clone();
        for t in &toks {
            if t.kind == T::Ident {
                if let Some(d) = deps.get(&t.text) {
                    if !self.mods.crates[*d].loaded {
                        self.declare_crate(*d, None);
                    }
                }
            }
        }
        toks
    }

    pub fn load_crate(&mut self, k: usize, given: Option<Vec<Tok>>) -> Vec<Tok> {
        let path = self.mods.crates[k].path.clone();
        let place = Place::next_to(&path);
        let mut toks = match given {
            Some(toks) => toks,
            None => self.read_source(&path),
        };
        self.patient = true;
        let mut stuck = usize::MAX;
        loop {
            // `use` can bring a macro in before the item it names has been seen, so whatever
            // could not be found is tried again now that every module is known.
            self.unresolved = Vec::new();
            self.macros.clear();
            self.macro_log.clear();
            if k == self.mods.main {
                self.exports.clear();
            }
            self.waiting = 0;
            let mut out = Vec::new();
            self.walk(toks, &place, &mut out);
            toks = match out.pop() {
                Some(Part::Made(made)) => made,
                _ => Vec::new(),
            };
            let left = self.unresolved.len() + self.waiting;
            if left == stuck && self.patient && self.waiting > 0 {
                self.patient = false;
                stuck = usize::MAX;
                continue;
            }
            if left == 0 || (left == stuck && self.unresolved.is_empty()) {
                break;
            }
            if left == stuck {
                let (name, line) = self.unresolved[0].clone();
                let excuse = if name.starts_with("derive") { "" } else { ", or Flame Fusion has not learned it yet" };
                die(line, &format!("cannot find {} in this scope{}", name, excuse));
            }
            stuck = left;
        }
        toks.push(Tok { kind: T::Eof, text: String::new(), line: 0, krate: k, gap: true, ..Tok::default() });
        toks
    }

    // `#[macro_use] extern crate name;`
    pub fn use_macros(&mut self, name: &str) {
        if let Some(root) = self.mods.module(self.cur, &vec!["::".to_string(), name.to_string()]) {
            for (n, id) in self.mods.macros_at(root, self.cur, &mut Vec::new()) {
                self.set_macro(&n, id);
                self.lent_macros.insert((self.mods.krate, n), id);
            }
        }
    }

    // The items of module `self.cur`. False if an inner cfg turns the whole module off.
    fn walk(&mut self, toks: Vec<Tok>, place: &Place, out: &mut Vec<Part>) -> bool {
        let mut parts = Vec::new();
        let on = self.walk_in(&toks, 0, toks.len(), place, &mut parts);
        // What stays is cut off from the end on, many tokens at a time.
        let mut toks = toks;
        let mut pieces = Vec::new();
        for p in parts.into_iter().rev() {
            pieces.push(match p {
                Part::Kept(from, to) => {
                    toks.truncate(to);
                    toks.split_off(from)
                }
                Part::Made(made) => made,
            });
        }
        let mut made = Vec::new();
        while let Some(piece) = pieces.pop() {
            made.extend(piece);
        }
        out.push(Part::Made(made));
        on
    }

    // The same for some of these tokens.
    fn walk_in(&mut self, toks: &Vec<Tok>, from: usize, to: usize, place: &Place, out: &mut Vec<Part>) -> bool {
        let mut i = from;
        while is(toks, i, "#") && is(toks, i + 1, "!") {
            let end = group_end(toks, i + 2);
            let mut inner = Attrs::default();
            inner.read(&toks[i..end].to_vec(), 0, &self.mods.crates[self.mods.krate].cfgs);
            if inner.off {
                return false;
            }
            i = end;
        }
        let hosts = self.mods.crates[self.mods.krate].hosts;
        while i < to {
            if is(toks, i, "(") && toks[i].suffix.starts_with('~') {
                // A `$x:item` that came through a procedural macro still has a group around it that nobody wrote.
                let end = group_end(toks, i);
                self.walk_in(toks, i + 1, end - 1, place, out);
                i = end;
                continue;
            }
            if hosts && is(toks, i, "#") {
                match self.run_attributes(toks, i) {
                    Ran::Made(made, end) => {
                        self.walk(made, place, out);
                        i = end;
                        continue;
                    }
                    Ran::Later => {
                        self.waiting += 1;
                        if self.patient {
                            // Once its macro is known, that has to see all of this as it was written.
                            let end = self.item_end(toks, macro_attrs(toks, i).0);
                            out.push(Part::Kept(i, end));
                            i = end;
                            continue;
                        }
                    }
                    Ran::Nothing => {}
                }
            }
            let mut attrs = Attrs::default();
            let start = attrs.read(toks, i, &self.mods.crates[self.mods.krate].cfgs);
            let (scope, at) = self.mods.scope(toks, start, self.cur);
            if at >= to {
                break;
            }
            if is(toks, at, ";") {
                i = at + 1;
                continue;
            }
            let found = item_at(toks, at);
            let line = toks[at].line;
            if found.is_none() {
                i = self.walk_macro(toks, at, &attrs, place, out);
                continue;
            }
            let it = found.unwrap();
            i = it.end;
            if attrs.off || off_inside(toks, at, &self.mods.crates[self.mods.krate].cfgs) {
                continue;
            }
            let begin = out.len();
            if !attrs.list.is_empty() {
                let mut made = Vec::new();
                for a in &attrs.list {
                    written(a, line, &mut made);
                }
                out.push(Part::Made(made));
            }
            out.push(Part::Kept(start, at));
            match it.kind.as_str() {
                "mod" => {
                    let name = toks[it.name].text.clone();
                    let saved = self.cur;
                    self.cur = self.mods.child(saved, &toks[it.name]);
                    let for_miri = attrs.for_miri || self.mods.list[saved].for_miri;
                    self.mods.list[self.cur].for_miri |= for_miri; // (all of this may be walked again, and then no cfg is left)
                    self.mods.list[self.cur].scope = scope;
                    self.mods.list[self.cur].late |= toks[at].mark > 0 || self.mods.list[saved].late;
                    let mark = self.macro_log.len();
                    let plain = name.trim_start_matches("r#");
                    let mut lifts = attrs.has("macro_use");
                    let mut open = punct("{", line);
                    let brace = it.name + 1;
                    let mut body = None;
                    if is(toks, brace, ";") {
                        if place.in_block && attrs.text("path").is_none() {
                            die(line, "cannot declare a file module inside a block unless it has a path attribute");
                        }
                        let Some(inside) = place.file_of(plain, attrs.text("path")) else {
                            let nested = format!("{}/{}", place.children, name);
                            die(line, &format!("file not found for module `{}`: neither {}.rs nor {}/mod.rs exists", name, nested, nested));
                        };
                        body = Some(self.read_source(&inside.file));
                        self.places.push(inside);
                    } else if toks[brace].suffix.is_empty() {
                        let mut inner = Attrs::default(); // `mod a { #![path = "b"]`
                        if is(toks, brace + 1, "#") && is(toks, brace + 2, "!") {
                            inner.read(toks, brace + 1, &self.mods.crates[self.mods.krate].cfgs);
                        }
                        self.places.push(place.inside(plain, attrs.text("path").or_else(|| inner.text("path"))));
                    } else {
                        open = toks[brace].clone(); // been here
                    }
                    if open.suffix.is_empty() {
                        open.suffix = (self.places.len() - 1).to_string();
                    }
                    let inside = self.places[place_of(&open).unwrap()].clone();
                    out.push(Part::Made(vec![toks[at].clone(), toks[it.name].clone(), open]));
                    let on = match body {
                        Some(body) => {
                            lifts = lifts || lifts_macros(&body, 0);
                            self.walk(body, &inside, out)
                        }
                        None => {
                            lifts = lifts || lifts_macros(toks, brace + 1);
                            self.walk_in(toks, brace + 1, it.end - 1, &inside, out)
                        }
                    };
                    out.push(Part::Made(vec![punct("}", line)]));
                    if !on {
                        out.truncate(begin);
                        self.mods.changes(saved);
                        self.mods.list[saved].children.remove(&name);
                    }
                    if !lifts {
                        self.forget_macros(mark);
                    } else if on && !attrs.has("macro_use") {
                        // What stands in front of the module is all the parser gets to see of it.
                        let said = ["#", "[", "macro_use", "]"].map(|s| if s == "macro_use" { word(s, line) } else { punct(s, line) });
                        out.insert(begin, Part::Made(said.to_vec()));
                    }
                    self.cur = saved;
                    continue;
                }
                "macro_rules" => {
                    words(&toks[at..it.end], &mut self.words);
                    let name = self.macro_def_in(toks, at, it.end);
                    if let Some(a) = attrs.get("macro_export") {
                        if a.args.iter().any(|t| t.text == "local_inner_macros") {
                            let last = self.macro_list.len() - 1;
                            let mut def = (*self.macro_list[last]).clone();
                            def.local = true;
                            self.macro_list[last] = Rc::new(def);
                        }
                        let root = self.mods.crates[self.mods.krate].root;
                        self.mods.list[root].macros.insert(name.clone(), self.macro_list.len() - 1);
                        self.mods.list[root].exports.insert(name);
                    }
                }
                "extern crate" => {
                    self.mods.declare(toks, &it, at, scope, self.cur);
                    if attrs.has("macro_use") {
                        self.use_macros(&toks[it.name].text);
                    }
                }
                "fn" if self.mods.krate == self.mods.main && self.mods.crates[self.mods.krate].proc_macro => {
                    let name = toks[it.name].text.clone();
                    self.export(&attrs, &name);
                }
                "use" => {
                    self.mods.scan_use(toks, it.name, self.cur, &Vec::new(), scope);
                    self.lift_used(toks, it.name, it.end);
                }
                // `extern "C" { functions!(); }`
                "extern" if (it.name..it.end).any(|i| is(toks, i, "!")) => {
                    out.push(Part::Kept(at, it.name + 1));
                    self.walk_in(toks, it.name + 1, it.end - 1, place, out);
                    out.push(Part::Kept(it.end - 1, it.end));
                    continue;
                }
                "fn" | "impl" | "const" | "static" | "struct" | "enum" | "union" | "trait" | "type" if self.rich_fns => {
                    let place = Place { children: place.beside.clone(), in_block: true, ..place.clone() };
                    self.look_ahead(toks, at, it.end, &place);
                }
                _ => {}
            }
            out.push(Part::Kept(at, it.end));
        }
        true
    }

    fn macro_def_in(&mut self, toks: &Vec<Tok>, at: usize, end: usize) -> String {
        let mut def = toks[at..end].to_vec();
        def.push(punct("", toks[at].line));
        let outer = std::mem::replace(&mut self.toks, def);
        let pos = std::mem::replace(&mut self.pos, 0);
        let name = self.macro_def();
        self.toks = outer;
        self.pos = pos;
        name
    }

    // `pub(crate) use name;` and `use {name, other as third};` lift macros out of textual scope.
    fn lift_used(&mut self, toks: &Vec<Tok>, from: usize, end: usize) {
        let mut k = if is(toks, from, "{") { from + 1 } else { from };
        while k + 1 < end {
            let new = if is(toks, k + 1, "as") { k + 2 } else { k };
            if [";", ",", "}"].contains(&toks[new + 1].text.as_str()) {
                if let Some(id) = self.macros.get(&toks[k].text) {
                    self.mods.list[self.cur].macros.insert(toks[new].text.clone(), *id);
                }
            }
            // On to the next one in the list.
            while k < end && !is(toks, k, ",") {
                k = if is(toks, k, "{") { group_end(toks, k) } else { k + 1 };
            }
            k += 1;
        }
    }

    // The same for the items of a block, which may be used above the place where they are.
    pub fn lift_in_block(&mut self, toks: &Vec<Tok>, from: usize, to: usize) {
        let (mut i, mut start) = (from, true);
        while i < to {
            let mut attrs = Attrs::default();
            if start && is(toks, i, "#") {
                i = attrs.read(toks, i, &self.mods.crates[self.mods.krate].cfgs);
            }
            let at = visibility(toks, i).1;
            let Some(it) = item_at(toks, at).filter(|_| start && toks[i].kind == T::Ident) else {
                if toks[i].kind == T::Punct && ["(", "[", "{"].contains(&toks[i].text.as_str()) {
                    let brace = is(toks, i, "{");
                    i = group_end(toks, i);
                    start = brace && !is(toks, i, ".") && !is(toks, i, "?");
                } else {
                    start = is(toks, i, ";");
                    i += 1;
                }
                continue;
            };
            i = it.end;
            if attrs.off {
                continue;
            }
            match it.kind.as_str() {
                "macro_rules" => {
                    self.macro_def_in(toks, at, it.end);
                }
                "use" => self.lift_used(toks, it.name, it.end),
                "mod" if is(toks, it.name + 1, "{") => {
                    let (mark, inside) = (self.macro_log.len(), self.mods.child(self.cur, &toks[it.name]));
                    let outer = std::mem::replace(&mut self.cur, inside);
                    self.lift_in_block(toks, it.name + 2, it.end - 1);
                    self.cur = outer;
                    if !attrs.has("macro_use") {
                        self.forget_macros(mark);
                    }
                }
                _ => {}
            }
        }
    }

    // Modules in functions are for `block_items` to walk, once the macros around them have seen them. But what there is of macros for everybody is
    // needed now, and so is whatever the files of such modules mention, or of an `include!`. Any other macro may do the same with a file's name.
    fn look_ahead(&mut self, toks: &Vec<Tok>, from: usize, to: usize, place: &Place) {
        let mut i = from;
        while i < to {
            match toks[i].text.as_str() {
                "#" | "mod" => {}
                "!" => {
                    // What a macro is given means nothing before it is expanded.
                    let name = &toks[i - 1];
                    let open = if toks.get(i + 1).is_some_and(|t| t.kind == T::Ident) { i + 2 } else { i + 1 };
                    i += 1;
                    if name.kind == T::Ident && !KEYWORDS.contains(&name.text.as_str()) && ["(", "[", "{"].iter().any(|b| is(toks, open, b)) {
                        let only_text = name.text == "include_str" || name.text == "include_bytes";
                        i = group_end(toks, open);
                        for t in toks[open..i].iter().filter(|t| !only_text && t.kind == T::Str && t.text.ends_with(".rs")) {
                            i = open;
                            self.read_ahead(Place::next_to(&place.at(&t.text)));
                            self.read_ahead(Place::next_to(&format!("{}/{}", parent_dir(&file_path(t.line)), t.text)));
                        }
                    }
                    continue;
                }
                _ => {
                    i += 1;
                    continue;
                }
            }
            let start = macro_attrs(toks, i).0;
            let at = visibility(toks, start).1;
            let brace = at + 2;
            let file = is(toks, at, "mod") && is(toks, brace, ";");
            if !file && !is(toks, at, "macro_rules") && !(is(toks, at, "mod") && is(toks, brace, "{")) {
                i = start.max(i + 1);
                continue;
            }
            let mut attrs = Attrs::default();
            attrs.read(toks, i, &self.mods.crates[self.mods.krate].cfgs);
            let end = item_at(toks, at).map_or(at + 1, |it| it.end);
            if is(toks, at, "macro_rules") && attrs.has("macro_export") && !attrs.off {
                // Here it stays where it is.
                let mark = self.macro_log.len();
                self.walk_in(toks, i, end, place, &mut Vec::new());
                self.forget_macros(mark);
            } else if is(toks, at, "mod") && !attrs.off {
                let name = toks[at + 1].text.trim_start_matches("r#");
                if !file {
                    self.look_ahead(toks, brace + 1, end - 1, &place.inside(name, attrs.text("path")));
                } else if let Some(inside) = place.file_of(name, attrs.text("path")) {
                    self.read_ahead(inside);
                }
            }
            i = end;
        }
    }

    fn read_ahead(&mut self, inside: Place) {
        if std::path::Path::new(&inside.file).is_file() && !self.ahead.iter().any(|a| a.0 == inside.file) {
            let body = self.read_source(&inside.file);
            self.ahead.push((inside.file.clone(), body.clone()));
            self.look_ahead(&body, 0, body.len(), &inside);
        }
    }

    // `name! { ... }` where items go. Returns where it ends.
    fn walk_macro(&mut self, toks: &Vec<Tok>, at: usize, attrs: &Attrs, place: &Place, out: &mut Vec<Part>) -> usize {
        let mut i = at;
        let mut segs = Vec::new();
        while i < toks.len() && (toks[i].kind == T::Ident || is(toks, i, "::")) {
            if toks[i].kind == T::Ident || segs.is_empty() {
                segs.push(toks[i].text.clone());
            }
            i += 1;
        }
        if segs.is_empty() || !is(toks, i, "!") {
            if at >= toks.len() {
                return at;
            }
            die(toks[at].line, &format!("unsupported item starting with `{}`", toks[at].text));
        }
        let line = toks[at].line;
        let close = group_end(toks, i + 1);
        let end = if is(toks, close, ";") { close + 1 } else { close };
        if attrs.off {
            return end;
        }
        let input = toks[i + 2..close - 1].to_vec();
        let name = segs[segs.len() - 1].clone();
        if let Some(id) = self.find_macro(&toks[at], &segs) {
            self.call = caller(&toks[i - 1], &toks[i]);
            self.blank_end = toks[close - 1].blanks();
            let made = self.expansion(id, input, self.call.line);
            self.walk(made, place, out);
            return end;
        }
        match name.as_str() {
            "thread_local" => out.push(Part::Kept(at, end)),
            "compile_error" => match input.first() {
                Some(t) => die(line, &t.text),
                None => die(line, "compile_error! takes 1 argument"),
            },
            "include" => {
                let body = self.included(input, line);
                // Its modules are next to it.
                let file = body.first().map(|t| file_path(t.line)).unwrap_or_default();
                self.walk(body, &Place::next_to(&file), out);
            }
            "cfg_select" => {
                let outer = std::mem::replace(&mut self.toks, toks[i + 1..close].to_vec());
                let pos = std::mem::replace(&mut self.pos, 0);
                let body = self.cfg_select(line);
                self.toks = outer;
                self.pos = pos;
                self.walk(body, place, out);
            }
            "global_asm" if crate::parser::does_nothing(toks, i + 1) => {}
            "global_asm" => die(line, "there is no assembler in Ruby"),
            _ => {
                self.unresolved.push((format!("macro `{}!`", name), line));
                out.push(Part::Kept(at, end));
            }
        }
        end
    }

    // The tokens of the file `include!(..)` names.
    pub fn included(&mut self, name: Vec<Tok>, line: usize) -> Vec<Tok> {
        let path = self.const_text(&name, line);
        let path = if path.starts_with('/') { path } else { format!("{}/{}", parent_dir(&file_path(line)), path) };
        self.included.insert(path.clone());
        self.read_source(&path)
    }

    // A string built from literals, concat! and env!.
    fn const_text(&mut self, toks: &Vec<Tok>, line: usize) -> String {
        let mut toks = toks.clone();
        toks.push(Tok { kind: T::Eof, text: String::new(), line, krate: self.mods.krate, gap: true, ..Tok::default() });
        let outer = std::mem::replace(&mut self.toks, toks);
        let pos = std::mem::replace(&mut self.pos, 0);
        let text = self.expr().kind;
        self.toks = outer;
        self.pos = pos;
        match text {
            crate::ast::ExprKind::Str(s) => s,
            _ => die(line, "expected a string literal"),
        }
    }
}
