// Which item does a path mean? Walks the token stream once, before parsing, to learn what every
// module declares and imports. Items keep their own name unless two of them clash.
use std::collections::{HashMap, HashSet};

use crate::codegen::float_const;
use crate::lexer::{Tok, T};
use crate::library::is_lib;

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub parent: usize,
    pub is_block: bool,
    pub path: String,
    pub items: HashMap<String, String>,
    pub uses: HashMap<String, Vec<String>>,
    pub globs: Vec<Vec<String>>,
    pub children: HashMap<String, usize>,
}

#[derive(Default)]
pub struct Modules {
    pub list: Vec<Module>,
    pub variants: HashMap<String, Vec<String>>,
    pub taken: HashSet<String>,
    pub std: HashSet<String>,
}

fn opens(s: &str) -> bool {
    s == "(" || s == "[" || s == "{"
}

fn closes(s: &str) -> bool {
    s == ")" || s == "]" || s == "}"
}

// The index just past the group that opens at `i`.
pub fn group_end(toks: &Vec<Tok>, i: usize) -> usize {
    let mut depth = 0;
    let mut k = i;
    while k < toks.len() {
        if toks[k].kind == T::Punct {
            if opens(&toks[k].text) {
                depth += 1;
            } else if closes(&toks[k].text) {
                depth -= 1;
                if depth == 0 {
                    return k + 1;
                }
            }
        }
        k += 1;
    }
    k
}

fn is(toks: &Vec<Tok>, i: usize, s: &str) -> bool {
    i < toks.len() && toks[i].text == s && (toks[i].kind == T::Punct || toks[i].kind == T::Ident)
}

// Skips to just past the first `;` or, if `braces`, the first `{...}` at this level.
fn item_end(toks: &Vec<Tok>, from: usize, braces: bool) -> usize {
    let mut i = from;
    while i < toks.len() {
        if is(toks, i, ";") {
            return i + 1;
        }
        if is(toks, i, "{") && braces {
            return group_end(toks, i);
        }
        if is(toks, i, "(") || is(toks, i, "[") || is(toks, i, "{") {
            i = group_end(toks, i);
        } else {
            i += 1;
        }
    }
    i
}

impl Modules {
    pub fn add(&mut self, parent: usize, is_block: bool, path: &str) -> usize {
        self.list.push(Module { parent, is_block, path: path.to_string(), ..Module::default() });
        self.list.len() - 1
    }

    pub fn define(&mut self, m: usize, name: &str) -> String {
        if let Some(c) = self.list[m].items.get(name) {
            return c.clone();
        }
        let mut canon = name.to_string();
        let path = &self.list[m].path;
        if is_lib(path) {
            // `std::Duration` for types, unless std has two of them; full paths for the rest.
            let is_type = name.starts_with(|c: char| c.is_uppercase()) && name.contains(|c: char| c.is_lowercase());
            canon = format!("std::{}", name);
            if !is_type || self.std.contains(name) || self.taken.contains(&canon) {
                canon = format!("{}::{}", path, name);
            }
        } else if self.taken.contains(&canon) {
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
        self.taken.insert(canon.clone());
        self.list[m].items.insert(name.to_string(), canon.clone());
        canon
    }

    // Declares every item between two token positions. Returns how many were found.
    pub fn scan(&mut self, toks: &Vec<Tok>, from: usize, to: usize, m: usize) -> usize {
        let mut i = from;
        let mut found = 0;
        let mut start = true;
        let mut test_only = false;
        while i < to {
            let word = toks[i].kind == T::Ident;
            let text = toks[i].text.clone();
            if start && is(toks, i, "#") {
                let open = if is(toks, i + 1, "!") { i + 2 } else { i + 1 };
                let end = group_end(toks, open);
                if is(toks, open + 1, "cfg") && (open..end).any(|k| is(toks, k, "test")) {
                    test_only = true;
                }
                i = end;
                continue;
            }
            if start && word && text == "pub" {
                i += 1;
                if is(toks, i, "(") {
                    i = group_end(toks, i);
                }
                continue;
            }
            let qualifier = ["unsafe", "async", "extern", "const"].contains(&text.as_str());
            if start && word && qualifier && !is(toks, i + 1, "{") {
                let mut k = i + 1;
                while k < to && (["unsafe", "async", "extern", "fn"].contains(&toks[k].text.as_str()) || toks[k].kind == T::Str) {
                    if toks[k].text == "fn" {
                        break;
                    }
                    k += 1;
                }
                if is(toks, k, "fn") || (text == "unsafe" && (is(toks, k, "impl") || is(toks, k, "trait"))) {
                    i = k;
                    continue;
                }
            }
            if start && word {
                let named = i + 1 < to && toks[i + 1].kind == T::Ident;
                let mut end = 0;
                match text.as_str() {
                    "mod" if named => {
                        end = item_end(toks, i, true);
                        if !test_only {
                            let name = toks[i + 1].text.clone();
                            let path = &self.list[m].path;
                            let path = if path.is_empty() { name.clone() } else { format!("{}::{}", path, name) };
                            let child = self.add(m, false, &path);
                            self.list[m].children.insert(name, child);
                            self.scan(toks, i + 3, end - 1, child);
                            found += 1;
                        }
                    }
                    "fn" | "struct" | "trait" | "enum" if named => {
                        end = item_end(toks, i, true);
                        if !test_only {
                            let canon = self.define(m, &toks[i + 1].text);
                            found += 1;
                            if text == "enum" {
                                self.scan_variants(toks, i, end, &canon);
                            }
                        }
                    }
                    "const" | "static" | "type" if named => {
                        end = item_end(toks, i, false);
                        let at = if is(toks, i + 1, "mut") { i + 2 } else { i + 1 };
                        if !test_only {
                            self.define(m, &toks[at].text);
                            found += 1;
                        }
                    }
                    "impl" => end = item_end(toks, i, true),
                    "macro_rules" => end = group_end(toks, i + 3),
                    "use" => {
                        self.scan_use(toks, i + 1, m, &Vec::new());
                        end = item_end(toks, i, false);
                        found += 1;
                    }
                    _ => {}
                }
                if end > 0 {
                    i = end;
                    test_only = false;
                    continue;
                }
            }
            if toks[i].kind == T::Punct && opens(&text) {
                i = group_end(toks, i);
                start = text == "{" && !is(toks, i, ".") && !is(toks, i, "?");
                continue;
            }
            start = toks[i].kind == T::Punct && text == ";";
            i += 1;
        }
        found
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
    fn scan_use(&mut self, toks: &Vec<Tok>, from: usize, m: usize, prefix: &Vec<String>) -> usize {
        let mut path = prefix.clone();
        let mut i = from;
        if is(toks, i, "::") {
            i += 1;
        }
        loop {
            if is(toks, i, "{") {
                i += 1;
                while !is(toks, i, "}") {
                    i = self.scan_use(toks, i, m, &path);
                    if is(toks, i, ",") {
                        i += 1;
                    }
                }
                return i + 1;
            }
            if is(toks, i, "*") {
                self.list[m].globs.push(path);
                return i + 1;
            }
            let seg = toks[i].text.clone();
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
            name = toks[i + 1].text.clone();
            i += 2;
        }
        if name != "_" {
            self.list[m].uses.insert(name, path);
        }
        i
    }

    pub fn resolve(&self, m: usize, segs: &Vec<String>) -> Vec<String> {
        match self.resolve_in(m, segs, 0) {
            Some(r) => r,
            None => segs.clone(),
        }
    }

    fn home(&self, m: usize) -> usize {
        let mut k = m;
        while self.list[k].is_block {
            k = self.list[k].parent;
        }
        k
    }

    fn resolve_in(&self, m: usize, segs: &Vec<String>, depth: usize) -> Option<Vec<String>> {
        if depth > 12 || segs.is_empty() || self.list.is_empty() {
            return None;
        }
        let mut k = m;
        let mut i = 0;
        let mut exact = false;
        while i < segs.len() {
            match segs[i].as_str() {
                "std" | "core" | "alloc" if i == 0 && segs.len() > 1 => {
                    let rest = segs[1..].to_vec();
                    let own = self.list[0].children.get("std").and_then(|s| self.find(*s, &rest, depth + 1));
                    return Some(own.unwrap_or(rest));
                }
                "crate" => k = 0,
                "self" => k = self.home(k),
                "super" => {
                    let h = self.home(k);
                    k = self.list[h].parent;
                }
                _ => break,
            }
            exact = true;
            i += 1;
        }
        let rest = segs[i..].to_vec();
        if exact {
            return self.find(k, &rest, depth + 1);
        }
        loop {
            let found = self.find(k, &rest, depth + 1);
            if found.is_some() || !self.list[k].is_block {
                return found;
            }
            k = self.list[k].parent;
        }
    }

    fn find(&self, m: usize, segs: &Vec<String>, depth: usize) -> Option<Vec<String>> {
        if depth > 12 || segs.is_empty() {
            return None;
        }
        let module = &self.list[m];
        let name = &segs[0];
        if segs.len() > 1 {
            if let Some(c) = module.children.get(name) {
                return self.find(*c, &segs[1..].to_vec(), depth + 1);
            }
        }
        if let Some(c) = module.items.get(name) {
            let mut out = vec![c.clone()];
            out.extend(segs[1..].to_vec());
            return Some(out);
        }
        if let Some(p) = module.uses.get(name) {
            let mut full = p.clone();
            full.extend(segs[1..].to_vec());
            if full != *segs {
                return self.resolve_in(m, &full, depth + 1);
            }
        }
        for g in &module.globs {
            if g[g.len() - 1] == "consts" && g.len() > 1 && !float_const(false, name).is_empty() {
                return Some(vec![g[g.len() - 2].clone(), "consts".to_string(), name.clone()]);
            }
            let mut full = g.clone();
            full.push(name.clone());
            if let Some(target) = self.module_at(m, g, depth + 1) {
                let found = if target == m { None } else { self.find(target, segs, depth + 1) };
                if found.is_some() {
                    return found;
                }
            } else if let Some(e) = self.resolve_in(m, g, depth + 1) {
                let known = match self.variants.get(&e[e.len() - 1]) {
                    Some(names) => names.contains(name),
                    None => false,
                };
                if known {
                    let mut out = vec![e[e.len() - 1].clone()];
                    out.extend(segs.clone());
                    return Some(out);
                }
            }
        }
        None
    }

    fn module_at(&self, m: usize, path: &Vec<String>, depth: usize) -> Option<usize> {
        if depth > 12 {
            return None;
        }
        let mut k = self.home(m);
        for (i, s) in path.iter().enumerate() {
            match s.as_str() {
                "crate" => k = 0,
                "std" | "core" | "alloc" if i == 0 => k = *self.list[0].children.get("std")?,
                "self" => {}
                "super" => k = self.list[k].parent,
                _ => {
                    if let Some(c) = self.list[k].children.get(s) {
                        k = *c;
                    } else if let Some(p) = self.list[k].uses.get(s) {
                        if i > 0 || p.len() == 1 {
                            return None;
                        }
                        k = self.module_at(k, p, depth + 1)?;
                    } else {
                        return None;
                    }
                }
            }
        }
        Some(k)
    }
}
