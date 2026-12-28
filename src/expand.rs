// Reads a crate's source into one stream of tokens, ready to parse: pulls in the files its `mod`
// items name, leaves out what a cfg turned off, and expands the macros that write items. What is
// inside function bodies is left for the parser.
use std::rc::Rc;

use crate::ast::{add_file, die, file_of};
use crate::crates::Attrs;
use crate::lexer::{lex, Tok, T};
use crate::macros::punct;
use crate::modules::{group_end, item_at, visibility};
use crate::parser::{parent_dir, Parser};

// Where a module's children live, and what a #[path] on them is relative to.
#[derive(Clone)]
struct Place {
    children: String,
    beside: String,
}

fn is(toks: &Vec<Tok>, i: usize, s: &str) -> bool {
    i < toks.len() && toks[i].text == s && (toks[i].kind == T::Punct || toks[i].kind == T::Ident)
}

fn word(s: &str, line: usize) -> Tok {
    let mut t = punct(s, line);
    t.kind = T::Ident;
    t
}

impl Parser {
    fn read_source(&mut self, path: &str) -> Vec<Tok> {
        let text = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("error: cannot read {}", path);
                std::process::exit(1)
            }
        };
        let base = add_file(path);
        let mut toks = lex(&text, self.mods.krate, base + 1);
        toks.pop();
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
        let place = Place { children: parent_dir(&path), beside: parent_dir(&path) };
        let mut toks = match given {
            Some(toks) => toks,
            None => self.read_source(&path),
        };
        let mut stuck = usize::MAX;
        loop {
            // `use` can bring a macro in before the item it names has been seen, so whatever
            // could not be found is tried again now that every module is known.
            self.unresolved = Vec::new();
            self.macros.clear();
            self.macro_log.clear();
            let mut out = Vec::new();
            self.walk(&toks, &place, &mut out);
            toks = out;
            if self.unresolved.is_empty() {
                break;
            }
            if self.unresolved.len() == stuck {
                let (name, line) = self.unresolved[0].clone();
                die(line, &format!("cannot find macro `{}!`, or Verneuil has not learned it yet", name));
            }
            stuck = self.unresolved.len();
        }
        toks.push(Tok { kind: T::Eof, text: String::new(), line: 0, krate: k, gap: true, ..Tok::default() });
        toks
    }

    // `#[macro_use] extern crate name;`
    pub fn use_macros(&mut self, name: &str) {
        if let Some(root) = self.mods.module(self.cur, &vec!["::".to_string(), name.to_string()]) {
            let names: Vec<String> = self.mods.list[root].exports.iter().cloned().collect();
            for n in names {
                let id = self.mods.list[root].macros[&n];
                self.set_macro(&n, id);
            }
        }
    }

    // The items of module `self.cur`. False if an inner cfg turns the whole module off.
    fn walk(&mut self, toks: &Vec<Tok>, place: &Place, out: &mut Vec<Tok>) -> bool {
        let mut i = 0;
        while is(toks, i, "#") && is(toks, i + 1, "!") {
            let end = group_end(toks, i + 2);
            let mut inner = Attrs::default();
            inner.read(&toks[i..end].to_vec(), 0, &self.mods.crates[self.mods.krate].cfgs);
            if inner.off {
                return false;
            }
            i = end;
        }
        while i < toks.len() {
            let mut attrs = Attrs::default();
            let start = attrs.read(toks, i, &self.mods.crates[self.mods.krate].cfgs);
            let (vis, at) = visibility(toks, start);
            if is(toks, at, ";") {
                i = at + 1;
                continue;
            }
            let found = item_at(toks, at);
            let line = if at < toks.len() { toks[at].line } else { 0 };
            if found.is_none() {
                i = self.walk_macro(toks, at, &attrs, place, out);
                continue;
            }
            let it = found.unwrap();
            i = it.end;
            if attrs.off {
                continue;
            }
            let begin = out.len();
            for a in &attrs.list {
                out.push(punct("#", line));
                out.push(punct("[", line));
                out.push(word(&a.name, line));
                out.extend(a.args.iter().cloned());
                out.push(punct("]", line));
            }
            out.extend(toks[start..at].iter().cloned());
            match it.kind.as_str() {
                "mod" => {
                    let name = toks[it.name].text.clone();
                    let saved = self.cur;
                    self.cur = self.mods.child(saved, &name);
                    self.mods.list[saved].vis.insert(name.clone(), vis);
                    let mark = self.macro_log.len();
                    out.extend([toks[at].clone(), toks[it.name].clone(), punct("{", line)]);
                    let plain = name.trim_start_matches("r#");
                    let on = if is(toks, it.name + 1, ";") {
                        let (body, inside) = self.module_file(plain, attrs.text("path"), place, line);
                        self.walk(&body, &inside, out)
                    } else {
                        let dir = match attrs.text("path") {
                            Some(p) => format!("{}/{}", place.beside, p),
                            None => format!("{}/{}", place.children, plain),
                        };
                        let body = toks[it.name + 2..it.end - 1].to_vec();
                        self.walk(&body, &Place { children: dir.clone(), beside: dir }, out)
                    };
                    out.push(punct("}", line));
                    if !on {
                        out.truncate(begin);
                        self.mods.list[saved].children.remove(&name);
                    }
                    if !attrs.has("macro_use") {
                        self.forget_macros(mark);
                    }
                    self.cur = saved;
                    continue;
                }
                "macro_rules" => {
                    let mut def = toks[at..it.end].to_vec();
                    def.push(punct("", line));
                    let outer = std::mem::replace(&mut self.toks, def);
                    let pos = std::mem::replace(&mut self.pos, 0);
                    let name = self.macro_def();
                    self.toks = outer;
                    self.pos = pos;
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
                    self.mods.declare(toks, &it, at, vis, self.cur);
                    if attrs.has("macro_use") {
                        self.use_macros(&toks[it.name].text);
                    }
                }
                "use" => {
                    self.mods.scan_use(toks, it.name, self.cur, &Vec::new(), vis);
                    // `pub(crate) use name;` lifts a macro out of textual scope.
                    if toks[it.name].kind == T::Ident {
                        if let Some(id) = self.macros.get(&toks[it.name].text) {
                            let new = if is(toks, it.name + 1, "as") { it.name + 2 } else { it.name };
                            if is(toks, new + 1, ";") {
                                self.mods.list[self.cur].macros.insert(toks[new].text.clone(), *id);
                            }
                        }
                    }
                }
                _ => {}
            }
            out.extend(toks[at..it.end].iter().cloned());
        }
        true
    }

    // `name! { ... }` where items go. Returns where it ends.
    fn walk_macro(&mut self, toks: &Vec<Tok>, at: usize, attrs: &Attrs, place: &Place, out: &mut Vec<Tok>) -> usize {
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
        if let Some(id) = self.find_macro(&segs) {
            let made = self.expansion(id, input, line);
            self.walk(&made, place, out);
            return end;
        }
        match name.as_str() {
            "thread_local" => out.extend(toks[at..end].iter().cloned()),
            "compile_error" => die(line, &input[0].text),
            "include" => {
                let body = self.included(input, line);
                self.walk(&body, place, out);
            }
            "cfg_select" => {
                let outer = std::mem::replace(&mut self.toks, toks[i + 1..close].to_vec());
                let pos = std::mem::replace(&mut self.pos, 0);
                let body = self.cfg_select(line);
                self.toks = outer;
                self.pos = pos;
                self.walk(&body, place, out);
            }
            _ => {
                self.unresolved.push((name, line));
                out.extend(toks[at..end].iter().cloned());
            }
        }
        end
    }

    // The tokens of the file `include!(..)` names.
    pub fn included(&mut self, name: Vec<Tok>, line: usize) -> Vec<Tok> {
        let path = self.const_text(&name, line);
        let path = if path.starts_with('/') { path } else { format!("{}/{}", parent_dir(&file_of(line)), path) };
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

    fn module_file(&mut self, name: &str, path: Option<String>, place: &Place, line: usize) -> (Vec<Tok>, Place) {
        if let Some(p) = path {
            let file = format!("{}/{}", place.beside, p);
            let dir = parent_dir(&file);
            return (self.read_source(&file), Place { children: dir.clone(), beside: dir });
        }
        let flat = format!("{}/{}.rs", place.children, name);
        let nested = format!("{}/{}", place.children, name);
        if std::fs::read_to_string(&flat).is_ok() {
            return (self.read_source(&flat), Place { children: nested, beside: place.children.clone() });
        }
        let file = format!("{}/mod.rs", nested);
        if std::fs::read_to_string(&file).is_err() {
            die(line, &format!("file not found for module `{}`: neither {} nor {} exists", name, flat, file));
        }
        (self.read_source(&file), Place { children: nested.clone(), beside: nested })
    }
}
