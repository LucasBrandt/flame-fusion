// macro_rules!: match an invocation against its rules and write out the tokens it stands for.
use std::collections::HashMap;

use crate::ast::die;
use crate::lexer::{Tok, T};
use crate::modules::group_end;
use crate::parser::Parser;

#[derive(Clone, Debug)]
pub struct Rule {
    pub pattern: Vec<Tok>,
    pub body: Vec<Tok>,
}

#[derive(Clone, Debug)]
enum Bound {
    One(Vec<Tok>, bool), // tokens, and whether they must stay one operand
    Many(Vec<HashMap<String, Bound>>),
}

struct Match {
    end: usize,
    vars: HashMap<String, Bound>,
}

fn is(t: &Tok, s: &str) -> bool {
    t.text == s && t.kind == T::Punct
}

// After `$( ... )`: an optional separator, then one of `*`, `+`, `?`. Returns (separator, op, next).
fn repeat_tail(toks: &Vec<Tok>, i: usize) -> (Option<Tok>, String, usize) {
    let t = &toks[i];
    if t.kind == T::Punct && ["*", "+", "?"].contains(&t.text.as_str()) {
        return (None, t.text.clone(), i + 1);
    }
    (Some(t.clone()), toks[i + 1].text.clone(), i + 2)
}

impl Parser {
    pub fn macro_def(&mut self) {
        self.pos += 2;
        let name = self.ident();
        let end = group_end(&self.toks, self.pos);
        let mut rules = Vec::new();
        self.pos += 1;
        while self.pos + 1 < end {
            let mid = group_end(&self.toks, self.pos);
            let pattern = self.toks[self.pos + 1..mid - 1].to_vec();
            self.pos = mid;
            self.expect("=>");
            let stop = group_end(&self.toks, self.pos);
            let body = self.toks[self.pos + 1..stop - 1].to_vec();
            self.pos = stop;
            self.eat(";");
            rules.push(Rule { pattern, body });
        }
        self.pos = end;
        self.eat(";");
        self.macros.insert(name, rules);
    }

    // The parser sits on the opening bracket of `name!(...)`. Replaces the whole call.
    pub fn expand(&mut self, name: &str, wrap: bool) {
        let line = self.line();
        let end = group_end(&self.toks, self.pos);
        let input = self.toks[self.pos + 1..end - 1].to_vec();
        self.marks += 1;
        if self.marks > 20000 {
            die(line, &format!("`{}!` expands forever", name));
        }
        let mark = self.marks;
        for r in self.macros[name].clone() {
            let found = self.match_seq(&r.pattern, &input, 0);
            if let Some(m) = found {
                if m.end < input.len() {
                    continue;
                }
                let mut out = Vec::new();
                transcribe(&r.body, &m.vars, mark, line, &mut out);
                if wrap {
                    while !out.is_empty() && is(&out[out.len() - 1], ";") {
                        out.pop();
                    }
                    out.insert(0, punct("(", line));
                    out.push(punct(")", line));
                }
                let tail = self.toks.split_off(end);
                self.toks.truncate(self.pos);
                self.toks.extend(out);
                self.toks.extend(tail);
                return;
            }
        }
        die(line, &format!("no rule of `{}!` matches this call", name));
    }

    fn match_seq(&mut self, pat: &Vec<Tok>, input: &Vec<Tok>, from: usize) -> Option<Match> {
        let mut vars: HashMap<String, Bound> = HashMap::new();
        let mut at = from;
        let mut i = 0;
        while i < pat.len() {
            if is(&pat[i], "$") && i + 1 < pat.len() && is(&pat[i + 1], "(") {
                let close = group_end(pat, i + 1);
                let inner = pat[i + 2..close - 1].to_vec();
                let (sep, op, next) = repeat_tail(pat, close);
                let mut rounds: Vec<HashMap<String, Bound>> = Vec::new();
                loop {
                    let mut start = at;
                    if !rounds.is_empty() {
                        if op == "?" {
                            break;
                        }
                        if let Some(s) = &sep {
                            if at >= input.len() || input[at].text != s.text {
                                break;
                            }
                            start += 1;
                        }
                    }
                    if start >= input.len() {
                        break;
                    }
                    match self.match_seq(&inner, input, start) {
                        Some(m) if m.end > start => {
                            at = m.end;
                            rounds.push(m.vars);
                        }
                        _ => break,
                    }
                }
                if op == "+" && rounds.is_empty() {
                    return None;
                }
                for n in names_in(&inner) {
                    vars.insert(n, Bound::Many(rounds.clone()));
                }
                i = next;
                continue;
            }
            if is(&pat[i], "$") && i + 3 < pat.len() + 1 && pat[i + 1].kind == T::Ident && i + 3 < pat.len() + 1 && is(&pat[i + 2], ":") {
                let kind = pat[i + 3].text.clone();
                let end = self.fragment(&kind, input, at)?;
                let group = kind == "expr" && end - at > 1;
                vars.insert(pat[i + 1].text.clone(), Bound::One(input[at..end].to_vec(), group));
                at = end;
                i += 4;
                continue;
            }
            if at >= input.len() || input[at].text != pat[i].text || input[at].kind != pat[i].kind {
                return None;
            }
            at += 1;
            i += 1;
        }
        Some(Match { end: at, vars })
    }

    // How far a `$x:kind` reaches. Like rustc, committing to a fragment means it has to parse.
    fn fragment(&mut self, kind: &str, input: &Vec<Tok>, at: usize) -> Option<usize> {
        if kind == "vis" {
            if at < input.len() && input[at].text == "pub" {
                return Some(if at + 1 < input.len() && is(&input[at + 1], "(") { group_end(input, at + 1) } else { at + 1 });
            }
            return Some(at);
        }
        if at >= input.len() {
            return None;
        }
        let t = input[at].clone();
        let literal = [T::Int, T::Float, T::Str, T::Char].contains(&t.kind) || t.text == "true" || t.text == "false";
        let opens = is(&t, "(") || is(&t, "[") || is(&t, "{");
        match kind {
            "ident" => return if t.kind == T::Ident && t.text != "_" { Some(at + 1) } else { None },
            "lifetime" => return if t.kind == T::Life { Some(at + 1) } else { None },
            "tt" => return Some(if opens { group_end(input, at) } else { at + 1 }),
            "block" => return if is(&t, "{") { Some(group_end(input, at)) } else { None },
            "literal" => {
                if literal {
                    return Some(at + 1);
                }
                let negative = is(&t, "-") && at + 1 < input.len() && (input[at + 1].kind == T::Int || input[at + 1].kind == T::Float);
                return if negative { Some(at + 2) } else { None };
            }
            _ => {}
        }
        if t.kind == T::Punct && [")", "]", "}", ",", ";", "=>", "=", ".", ">"].contains(&t.text.as_str()) {
            return None;
        }
        let mut toks = input.clone();
        toks.push(Tok { kind: T::Eof, text: String::new(), suffix: String::new(), line: t.line, mark: 0 });
        let saved_toks = std::mem::replace(&mut self.toks, toks);
        let saved_pos = self.pos;
        self.pos = at;
        match kind {
            "expr" => {
                self.expr();
            }
            "ty" | "path" => {
                self.ty();
            }
            "pat" | "pat_param" => {
                self.pat();
            }
            "stmt" => {
                if self.eat("let") {
                    self.pat();
                    if self.eat(":") {
                        self.ty();
                    }
                    if self.eat("=") {
                        self.expr();
                    }
                } else {
                    self.expr();
                }
            }
            _ => die(t.line, &format!("macro fragment `{}` is not supported", kind)),
        }
        let end = self.pos;
        self.toks = saved_toks;
        self.pos = saved_pos;
        Some(end)
    }
}

pub fn punct(s: &str, line: usize) -> Tok {
    Tok { kind: T::Punct, text: s.to_string(), suffix: String::new(), line, mark: 0 }
}

fn hidden(s: &str, line: usize) -> Tok {
    let mut t = punct(s, line);
    t.suffix = "~".to_string();
    t
}

fn names_in(pat: &Vec<Tok>) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..pat.len() {
        if is(&pat[i], "$") && i + 1 < pat.len() && pat[i + 1].kind == T::Ident {
            out.push(pat[i + 1].text.clone());
        }
    }
    out
}

fn transcribe(body: &Vec<Tok>, vars: &HashMap<String, Bound>, mark: usize, line: usize, out: &mut Vec<Tok>) {
    let mut i = 0;
    while i < body.len() {
        let t = &body[i];
        if is(t, "$") && i + 1 < body.len() {
            let n = &body[i + 1];
            if n.text == "crate" {
                let mut c = n.clone();
                c.line = line;
                out.push(c);
                i += 2;
                continue;
            }
            if is(n, "(") {
                let close = group_end(body, i + 1);
                let inner = body[i + 2..close - 1].to_vec();
                let (sep, _, next) = repeat_tail(body, close);
                let mut rounds: Vec<HashMap<String, Bound>> = Vec::new();
                for name in names_in(&inner) {
                    if let Some(Bound::Many(r)) = vars.get(&name) {
                        if rounds.is_empty() {
                            rounds = r.clone();
                        } else {
                            for (a, b) in rounds.iter_mut().zip(r.iter()) {
                                for (k, v) in b {
                                    a.insert(k.clone(), v.clone());
                                }
                            }
                        }
                    }
                }
                for (k, r) in rounds.iter().enumerate() {
                    if k > 0 {
                        if let Some(s) = &sep {
                            out.push(s.clone());
                        }
                    }
                    let mut all = vars.clone();
                    for (name, v) in r {
                        all.insert(name.clone(), v.clone());
                    }
                    transcribe(&inner, &all, mark, line, out);
                }
                i = next;
                continue;
            }
            if let Some(Bound::One(toks, group)) = vars.get(&n.text) {
                if *group {
                    out.push(hidden("(", line));
                }
                out.extend(toks.clone());
                if *group {
                    out.push(hidden(")", line));
                }
                i += 2;
                continue;
            }
        }
        let mut c = t.clone();
        if c.mark == 0 {
            c.mark = mark;
        }
        c.line = line;
        out.push(c);
        i += 1;
    }
}
