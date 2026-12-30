// The crates of one program, and what each was compiled with. A lone file makes a graph of one;
// for a package, bin/verneuil-cargo works the graph out and writes it down as a plan:
//
//   cfg unix                       before the first crate: true everywhere
//   root DIR                       where cargo would run rustc: paths are shown from here
//   crate NAME EDITION PATH        dependencies first, the program itself last
//   cfg feature="std"              each of these belongs to the crate above it
//   dep EXTERN_NAME INDEX
//   env NAME=VALUE
//   proc-macro                     PATH is what this macro crate was compiled to, for the compiler to
//                                  run; or, if it is the last crate, its source, to be compiled
//   blocked REASON                 cannot be compiled; an error only if something needs it
//   test                           build the test runner instead of main
use std::collections::{HashMap, HashSet};

use crate::macros::is_hidden;
use crate::ast::{die, ROOT};
use crate::lexer::{Tok, T};
use crate::modules::group_end;

#[derive(Clone, Debug, Default)]
pub struct Crate {
    pub name: String,
    pub edition: usize,
    pub path: String,
    pub cfgs: HashSet<String>,
    pub wraps: Option<bool>, // whether its integers wrap around on overflow, if that is not as in the rest
    pub deps: HashMap<String, usize>,
    pub env: HashMap<String, String>,
    pub proc_macro: bool,
    pub hosts: bool, // it can reach procedural macros, directly or through another crate
    pub test: bool,
    pub only: HashSet<String>, // of the tests, if that is not all of them
    pub blocked: String,
    pub root: usize, // its module
    pub loaded: bool,
}

pub fn read_plan(text: &str) -> Vec<Crate> {
    let mut shared: HashSet<String> = HashSet::new();
    let mut list: Vec<Crate> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let (word, rest) = match line.find(' ') {
            Some(i) => (&line[..i], &line[i + 1..]),
            None => (line, ""),
        };
        if word.is_empty() {
            continue;
        }
        if word == "crate" {
            let parts: Vec<&str> = rest.splitn(3, ' ').collect();
            let edition = parts[1].parse().unwrap_or(2021);
            list.push(Crate { name: parts[0].to_string(), edition, path: parts[2].to_string(), cfgs: shared.clone(), ..Crate::default() });
            continue;
        }
        if list.is_empty() {
            if word == "root" {
                *ROOT.lock().unwrap() = format!("{}/", rest);
                continue;
            }
            if word != "cfg" {
                die(0, &format!("line {} of the build plan comes before any crate", n + 1));
            }
            shared.insert(rest.to_string());
            continue;
        }
        let k = list.len() - 1;
        if word == "dep" {
            let (name, number) = rest.split_once(' ').unwrap();
            let d: usize = number.parse().unwrap();
            let hosts = list[d].proc_macro || list[d].hosts;
            list[k].hosts = list[k].hosts || hosts;
            list[k].deps.insert(name.to_string(), d);
            continue;
        }
        let c = &mut list[k];
        match word {
            "cfg" => {
                c.cfgs.insert(rest.to_string());
            }
            "env" => {
                let at = rest.find('=').unwrap();
                c.env.insert(rest[..at].to_string(), rest[at + 1..].replace("\\n", "\n"));
            }
            "overflow-checks" => c.wraps = Some(rest == "off"),
            "proc-macro" => c.proc_macro = true,
            "blocked" => c.blocked = rest.replace("\\n", "\n"),
            "only" => {
                c.only.insert(rest.to_string());
            }
            "test" => {
                c.test = true;
                c.cfgs.insert("test".to_string());
            }
            _ => die(0, &format!("line {} of the build plan makes no sense", n + 1)),
        }
    }
    list
}

// `all(unix, not(feature = "std"))`. Leaves `i` after the predicate.
fn cfg_at(toks: &Vec<Tok>, i: &mut usize, cfgs: &HashSet<String>) -> bool {
    while is_hidden(&toks[*i]) {
        *i += 1;
    }
    let key = toks[*i].text.clone();
    let line = toks[*i].line;
    if toks[*i].kind != T::Ident {
        die(line, "this is not a cfg predicate");
    }
    *i += 1;
    if *i < toks.len() && toks[*i].text == "(" {
        let end = group_end(toks, *i);
        *i += 1;
        let mut each = Vec::new();
        while *i + 1 < end {
            each.push(cfg_at(toks, i, cfgs));
            if toks[*i].text == "," {
                *i += 1;
            }
        }
        *i = end;
        return match key.as_str() {
            "all" => each.iter().all(|x| *x),
            "any" => each.iter().any(|x| *x),
            "not" => !each[0],
            _ => false, // target(...), version(...), accessible(...): not on stable
        };
    }
    if *i + 1 < toks.len() && toks[*i].text == "=" && toks[*i + 1].kind == T::Str {
        *i += 2;
        return cfgs.contains(&format!("{}=\"{}\"", key, toks[*i - 1].text));
    }
    key == "true" || cfgs.contains(&key)
}

pub fn cfg_true(toks: &Vec<Tok>, cfgs: &HashSet<String>) -> bool {
    // `#[cfg($p)]` in a macro brings brackets along that nobody wrote.
    let toks: Vec<Tok> = toks.iter().filter(|t| !is_hidden(t)).cloned().collect();
    cfg_at(&toks, &mut 0, cfgs)
}

// The attributes in front of something, `cfg_attr` already opened up.
#[derive(Clone, Debug, Default)]
pub struct Attrs {
    pub off: bool, // a cfg said no
    pub for_miri: bool, // a cfg said yes only because it was told that this is Miri
    pub list: Vec<Attr>,
}

#[derive(Clone, Debug)]
pub struct Attr {
    pub name: String,
    pub path: Vec<Tok>,
    pub args: Vec<Tok>, // `= "x"`, or `(...)` with its brackets
}

impl Attrs {
    pub fn get(&self, name: &str) -> Option<&Attr> {
        self.list.iter().find(|a| a.name == name)
    }

    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    // `int` of `#[at(int)]`
    pub fn word(&self, name: &str) -> Option<String> {
        let a = self.get(name)?;
        a.args.iter().find(|t| t.kind == T::Ident).map(|t| t.text.clone())
    }

    // The string in `#[name = "text"]`.
    pub fn text(&self, name: &str) -> Option<String> {
        let a = self.get(name)?;
        a.args.iter().find(|t| t.kind == T::Str).map(|t| t.text.clone())
    }

    // Reads what is between the brackets.
    fn add(&mut self, toks: &Vec<Tok>, cfgs: &HashSet<String>) {
        if !toks.is_empty() && is_hidden(&toks[0]) {
            // `#[$outer]`, where the macro got it from another one.
            return self.add(&toks.iter().filter(|t| !is_hidden(t)).cloned().collect(), cfgs);
        }
        let mut i = 0;
        let mut name = String::new();
        while i < toks.len() && (toks[i].kind == T::Ident || toks[i].text == "::") {
            name.push_str(&toks[i].text);
            i += 1;
        }
        let mut args = toks[i..].to_vec();
        if name == "unsafe" && args.len() > 2 {
            args.pop();
            args.remove(0);
            return self.add(&args, cfgs);
        }
        if name == "cfg" {
            args.pop();
            args.remove(0);
            self.off = self.off || !cfg_true(&args, cfgs);
            if !self.off && cfgs.contains("miri") && args.iter().any(|t| t.text == "miri") {
                self.for_miri = self.for_miri || !cfg_true(&args, &cfgs.iter().filter(|c| *c != "miri").cloned().collect());
            }
            return;
        }
        if name == "cfg_attr" {
            args.pop();
            args.remove(0);
            args.retain(|t| !is_hidden(t));
            let mut k = 0;
            let on = cfg_at(&args, &mut k, cfgs);
            while on && k < args.len() {
                k += 1;
                let start = k;
                while k < args.len() && args[k].text != "," {
                    k = if args[k].text == "(" || args[k].text == "[" { group_end(&args, k) } else { k + 1 };
                }
                if k > start {
                    self.add(&args[start..k].to_vec(), cfgs);
                }
            }
            return;
        }
        self.list.push(Attr { name, path: toks[..i].to_vec(), args });
    }

    // Reads every `#[...]` (and `#![...]`) from `i` on; returns where they stop.
    pub fn read(&mut self, toks: &Vec<Tok>, from: usize, cfgs: &HashSet<String>) -> usize {
        let mut i = from;
        while i + 1 < toks.len() && toks[i].kind == T::Punct && toks[i].text == "#" {
            let open = if toks[i + 1].text == "!" { i + 2 } else { i + 1 };
            let end = group_end(toks, open);
            self.add(&toks[open + 1..end - 1].to_vec(), cfgs);
            i = end;
        }
        i
    }
}
