// macro_rules!: match an invocation against its rules and write out the tokens it stands for.
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::die;
use crate::bridge::ProcKind;
use crate::lexer::{Tok, T};
use crate::modules::{group_end, item_at, visibility};
use crate::parser::Parser;

#[derive(Clone, Debug)]
pub struct Rule {
    pub pattern: Vec<Tok>,
    pub body: Vec<Tok>,
}

#[derive(Clone, Debug)]
pub struct MacroDef {
    pub name: String,
    pub rules: Vec<Rule>,
    pub krate: usize, // what `$crate` means
    pub local: bool,  // local_inner_macros: the macros it calls are its own crate's
    pub proc: Option<Proc>,
    pub since: usize, // inside a function: whatever has a higher id came later, and the macro does not see it
}

// A procedural macro: the one `krate`'s program calls number `index`.
#[derive(Clone, Debug)]
pub struct Proc {
    pub index: usize,
    pub kind: ProcKind,
    pub helpers: Vec<String>,
}

type Vars = HashMap<String, Bound>;

#[derive(Clone, Debug)]
enum Bound {
    One(Rc<Vec<Tok>>, Whole, bool), // the last says: another operator came right after it
    Many(Rc<Vec<Vars>>),
}

// A fragment of several tokens that has to stay one operand, or one type, where it lands.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Whole {
    No,
    Expr,
    Pat,
    Type,
    Single, // one token tree that is not even a group to a procedural macro
}

struct Match {
    end: usize,
    vars: Vars,
    // `$(,)?` at the end took something: where this would have ended without, and with which variables.
    without: Option<(usize, Vars)>,
}

fn is(t: &Tok, s: &str) -> bool {
    t.text == s && t.kind == T::Punct
}

// Is it the same word, as it was written? `async` from a crate of 2015 is a name there, but no `r#async`.
fn alike(a: &Tok, b: &Tok) -> bool {
    let written = |t: &Tok| if t.kind == T::Ident && !t.raw.is_empty() { t.raw.clone() } else { t.text.clone() };
    a.kind == b.kind && if a.kind == T::Ident && !(a.raw.is_empty() && b.raw.is_empty()) { written(a) == written(b) } else { a.text == b.text }
}

// After `$( ... )`: an optional separator, then one of `*`, `+`, `?`. Returns (separator, op, next).
fn repeat_tail(toks: &Vec<Tok>, i: usize) -> (Option<Tok>, String, usize) {
    let t = &toks[i];
    if t.kind == T::Punct && ["*", "+", "?"].contains(&t.text.as_str()) {
        return (None, t.text.clone(), i + 1);
    }
    if i + 1 >= toks.len() {
        die(t.line, "expected one of `*`, `+` or `?`");
    }
    (Some(t.clone()), toks[i + 1].text.clone(), i + 2)
}

// Words that cannot start an expression, a type or a pattern.
const RESERVED: [&str; 16] = [
    "as", "else", "enum", "in", "let", "mod", "pub", "struct", "trait", "type", "use", "where", "static", "fn", "impl", "extern",
];

fn may_start(kind: &str, t: &Tok) -> bool {
    let p = t.text.as_str();
    match t.kind {
        T::Eof => false,
        T::Punct => match kind {
            "expr" | "expr_2021" | "stmt" => ["(", "[", "{", "!", "-", "*", "|", "||", "&", "&&", "..", "..=", "<", "<<", "::", "#"].contains(&p),
            "ty" => ["(", "[", "!", "*", "&", "&&", "?", "<", "<<", "::"].contains(&p),
            "path" => ["<", "<<", "::"].contains(&p),
            _ => ["(", "[", "&", "&&", "-", "..", "..=", "<", "<<", "::", "|"].contains(&p),
        },
        T::Ident => match kind {
            "ty" | "path" => p == "_" || ["fn", "impl", "extern"].contains(&p) || !RESERVED.contains(&p) && !["if", "match", "loop", "while", "return", "break", "mut", "ref", "move", "const", "true", "false"].contains(&p),
            "expr" => p != "mut" && p != "ref" && !RESERVED.contains(&p),
            "expr_2021" => p != "_" && p != "const" && p != "mut" && p != "ref" && !RESERVED.contains(&p),
            "stmt" => p != "_",
            _ => !RESERVED.contains(&p) && !["if", "match", "loop", "while", "return", "break"].contains(&p),
        },
        T::Life => kind.starts_with("expr") || kind == "stmt",
        _ => kind != "ty" && kind != "path",
    }
}

// Where `name !` is called. In `$name!(..)`, whoever named the macro does not call it.
pub fn caller(name: &Tok, bang: &Tok) -> Tok {
    let from = if bang.mark == name.mark { name } else { bang };
    Tok { line: from.line, col: from.col, ..name.clone() }
}

impl Parser {
    // On `macro_rules! name { ... }`. Returns the name.
    pub fn macro_def(&mut self) -> String {
        let krate = self.toks[self.pos].krate;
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
        self.macro_list.push(Rc::new(MacroDef { name: name.clone(), rules, krate, local: false, proc: None, since: if self.mods.here.is_empty() { 0 } else { self.next_id } }));
        self.set_macro(&name, self.macro_list.len() - 1);
        name
    }

    // Textual scope: a definition lasts until its module or block ends.
    pub fn set_macro(&mut self, name: &str, id: usize) {
        let old = self.macros.insert(name.to_string(), id);
        self.macro_log.push((name.to_string(), old));
    }

    pub fn forget_macros(&mut self, mark: usize) {
        while self.macro_log.len() > mark {
            if let Some((name, old)) = self.macro_log.pop() {
                match old {
                    Some(id) => self.macros.insert(name, id),
                    None => self.macros.remove(&name),
                };
            }
        }
    }

    pub fn find_macro(&self, segs: &Vec<String>) -> Option<usize> {
        if segs.len() == 1 {
            if let Some(id) = self.macros.get(&segs[0]) {
                return Some(*id);
            }
        }
        self.mods.find_macro(self.cur, segs)
    }

    // Is there a call of one of the program's macros at `at`? Its number, and where its `!` is.
    pub fn macro_at(&self, at: usize) -> Option<(usize, usize)> {
        let toks = &self.toks;
        let mut i = at;
        let mut segs = Vec::new();
        if is(&toks[i], "::") {
            segs.push("::".to_string());
            i += 1;
        }
        loop {
            if toks[i].kind != T::Ident {
                return None;
            }
            segs.push(toks[i].text.clone());
            i += 1;
            if !is(&toks[i], "::") {
                break;
            }
            i += 1;
        }
        if !is(&toks[i], "!") || !["(", "[", "{"].contains(&toks[i + 1].text.as_str()) || toks[i + 1].kind != T::Punct {
            return None;
        }
        self.find_macro(&segs).map(|id| (id, i))
    }

    // The parser sits on the opening bracket of `name!(...)`. Replaces the whole call. False if
    // it only stepped over it, because nothing but the length of this fragment matters.
    pub fn expand(&mut self, id: usize, wrap: bool) -> bool {
        if self.dry {
            self.pos = group_end(&self.toks, self.pos);
            return false;
        }
        let line = self.line();
        self.call = caller(&self.toks[self.pos - 2], &self.toks[self.pos - 1]);
        let end = group_end(&self.toks, self.pos);
        let input = self.toks[self.pos + 1..end - 1].to_vec();
        let mut out = self.expansion(id, input, line);
        if wrap {
            while !out.is_empty() && is(&out[out.len() - 1], ";") {
                out.pop();
            }
            out.insert(0, hidden("(", line));
            out.push(hidden(")", line));
        }
        let tail = self.toks.split_off(end);
        self.toks.truncate(self.pos);
        self.toks.extend(out);
        self.toks.extend(tail);
        true
    }

    pub fn expansion(&mut self, id: usize, input: Vec<Tok>, line: usize) -> Vec<Tok> {
        let def = Rc::clone(&self.macro_list[id]);
        self.marks += 1;
        if self.marks > 200000 {
            die(line, &format!("`{}!` expands forever", def.name));
        }
        if def.proc.is_some() {
            return self.run_proc(id, None, input);
        }
        let mark = self.marks;
        let mut toks = input;
        for t in toks.iter_mut().filter(|t| t.kind == T::Str && t.suffix == "///") {
            t.suffix.clear(); // no longer a comment
        }
        let hosts = self.mods.crates[def.krate].hosts;
        toks.push(Tok { kind: T::Eof, text: String::new(), line, krate: 0, gap: true, ..Tok::default() });
        // Fragments are measured by parsing them, which must leave no trace.
        let outer = std::mem::replace(&mut self.toks, toks);
        let (pos, next_id, was_dry, lengths) = (self.pos, self.next_id, self.dry, self.prog.lengths.len());
        self.dry = true;
        let mut out = None;
        for r in &def.rules {
            if let Some(m) = self.match_seq(&r.pattern, 0) {
                if m.end + 1 == self.toks.len() {
                    let mut made = Vec::new();
                    let from = Origin { mark, marks: Vec::new(), line, col: self.call.col, krate: def.krate, local: def.local };
                    let marks = self.deeper(&r.body, mark);
                    if def.since > 0 {
                        self.prog.macro_since.insert(mark, def.since);
                        self.prog.macro_since.extend(marks.iter().map(|m| (m.1, def.since)));
                    }
                    let from = Origin { marks, ..from };
                    let body = if hosts { self.tag_exact(&r.body) } else { r.body.clone() };
                    transcribe(&body, &m.vars, &from, &mut made);
                    out = Some(made);
                    break;
                }
            }
        }
        self.toks = outer;
        self.pos = pos;
        self.next_id = next_id;
        self.dry = was_dry;
        self.prog.lengths.truncate(lengths);
        match out {
            Some(made) => made,
            None => die(line, &format!("no rule of `{}!` matches this call", def.name)),
        }
    }

    // The body of a macro that another macro wrote has marks already. What it writes gets new ones, which
    // remember those: `x` is first what this expansion calls so, and then what the other one does.
    fn deeper(&mut self, body: &Vec<Tok>, mark: usize) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for t in body.iter().filter(|t| t.mark > 0) {
            if !out.iter().any(|m| m.0 == t.mark) {
                let new = if out.is_empty() { mark } else {
                    self.marks += 1;
                    self.marks
                };
                self.mark_parents.insert(new, t.mark);
                out.push((t.mark, new));
            }
        }
        if !out.is_empty() && body.iter().any(|t| t.mark == 0) {
            self.marks += 1;
            out.push((0, self.marks));
        }
        out
    }

    // Matches `pat` against the tokens from `from` on.
    fn match_seq(&mut self, pat: &Vec<Tok>, from: usize) -> Option<Match> {
        let mut vars: Vars = HashMap::new();
        let mut at = from;
        let mut i = 0;
        let mut without = None;
        while i < pat.len() {
            let here = self.toks[at].kind == T::Eof;
            if is(&pat[i], "$") && i + 1 < pat.len() && is(&pat[i + 1], "(") {
                let close = group_end(pat, i + 1);
                let inner = pat[i + 2..close - 1].to_vec();
                let (sep, op, next) = repeat_tail(pat, close);
                let mut rounds: Vec<Vars> = Vec::new();
                let mut starts = Vec::new();
                let mut spare: Option<(usize, Vars)> = None; // the last round, if it had left a comma to the next
                loop {
                    if let (Some((end, _)), None) = (&spare, &sep) {
                        // `$(, $p:ident $(,)?)*` with `, a, b`: the second comma begins a round.
                        let again = self.toks[at].kind != T::Eof && !self.closes_here(at) && self.match_seq(&inner, at).is_some_and(|m| m.end > at);
                        if !again && self.match_seq(&inner, *end).is_some_and(|m| m.end > at) {
                            let (end, vars) = spare.take().unwrap();
                            at = end;
                            rounds.pop();
                            rounds.push(vars);
                        }
                    }
                    let mut start = at;
                    if !rounds.is_empty() {
                        if op == "?" {
                            break;
                        }
                        if let Some(s) = &sep {
                            if !alike(&self.toks[at], s) {
                                break;
                            }
                            start += 1;
                        }
                    }
                    if self.toks[start].kind == T::Eof || self.closes_here(start) {
                        break;
                    }
                    match self.match_seq(&inner, start) {
                        Some(m) if m.end > start => {
                            starts.push(at);
                            at = m.end;
                            rounds.push(m.vars);
                            spare = m.without;
                        }
                        _ => break,
                    }
                }
                if op == "+" && rounds.is_empty() {
                    return None;
                }
                // `$(a)? a` leaves the only `a` to what comes after.
                if next < pat.len() && !is(&pat[next], "$") {
                    let goes_on = |k: usize| alike(&self.toks[k], &pat[next]);
                    let least = (op == "+") as usize;
                    if !goes_on(at) {
                        if let Some(k) = (least..starts.len()).rev().find(|k| goes_on(starts[*k])) {
                            at = starts[k];
                            rounds.truncate(k);
                        }
                    }
                }
                if op == "?" && next == pat.len() && rounds.len() == 1 {
                    let mut fewer = vars.clone();
                    for n in names_in(&inner) {
                        fewer.insert(n, Bound::Many(Rc::new(Vec::new())));
                    }
                    without = Some((starts[0], fewer));
                }
                let rounds = Rc::new(rounds);
                for n in names_in(&inner) {
                    vars.insert(n, Bound::Many(Rc::clone(&rounds)));
                }
                i = next;
                continue;
            }
            if is(&pat[i], "$") && i + 3 < pat.len() && pat[i + 1].kind == T::Ident && is(&pat[i + 2], ":") {
                let mut kind = pat[i + 3].text.clone();
                if kind == "pat" && self.mods.crates[pat[i + 3].krate].edition < 2021 {
                    kind = "pat_param".to_string(); // `$p:pat | $q` was two patterns
                }
                if kind == "expr" && self.mods.crates[pat[i + 3].krate].edition < 2024 {
                    kind = "expr_2021".to_string(); // no `_`, and no `const { .. }`
                }
                let end = self.fragment(&kind, at)?;
                let whole = match kind.as_str() {
                    "expr" | "expr_2021" | "literal" if end - at > 1 || is(&self.toks[at], "..") => Whole::Expr,
                    "pat" | "pat_param" if self.has_choice(at, end) => Whole::Pat,
                    "ty" => Whole::Type,
                    "ident" | "tt" => Whole::Single,
                    _ => Whole::No,
                };
                let mut toks = self.toks[at..end].to_vec();
                let tight = end > at && !self.toks[end - 1].gap && joins(&self.toks[end]);
                if let (Some(t), false) = (toks.last_mut(), kind == "tt") {
                    t.gap = true;
                }
                if !["tt", "ident", "lifetime"].contains(&kind.as_str()) && !toks.is_empty() {
                    toks[0].whole = toks.len();
                }
                vars.insert(var_name(&pat[i + 1]), Bound::One(Rc::new(toks), whole, tight));
                at = end;
                i += 4;
                continue;
            }
            if here {
                return None;
            }
            let (t, p) = (&self.toks[at], &pat[i]);
            if t.kind != p.kind || (t.suffix != p.suffix && p.kind != T::Str) {
                return None;
            }
            // What came as `$e:expr` is an expression from now on, and no longer a `1`.
            if !alike(t, p) || t.whole > 0 {
                return None;
            }
            at += 1;
            i += 1;
        }
        Some(Match { end: at, vars, without })
    }

    // Is there an `a | b` in this pattern that is in no brackets?
    fn has_choice(&self, from: usize, end: usize) -> bool {
        let mut i = from;
        while i < end {
            let t = &self.toks[i];
            if is(t, "|") {
                return true;
            }
            i = if is(t, "(") || is(t, "[") || is(t, "{") { group_end(&self.toks, i) } else { i + 1 };
        }
        false
    }

    // Inside a nested group the pattern has its own closing bracket to match.
    fn closes_here(&self, at: usize) -> bool {
        let t = &self.toks[at];
        is(t, ")") || is(t, "]") || is(t, "}")
    }

    // Turns one operator token into two, the first `n` characters long.
    pub fn split(&mut self, at: usize, n: usize) {
        let mut second = self.toks[at].clone();
        second.text = second.text[n..].to_string();
        self.toks[at].text.truncate(n);
        self.toks[at].gap = false;
        self.toks.insert(at + 1, second);
    }

    // How far a `$x:kind` reaches. Like rustc, committing to a fragment means it has to parse.
    fn fragment(&mut self, kind: &str, at: usize) -> Option<usize> {
        let t = self.toks[at].clone();
        if kind == "vis" {
            return Some(visibility(&self.toks, at).1);
        }
        if t.kind == T::Eof {
            return None;
        }
        let word = t.kind == T::Ident;
        let literal = [T::Int, T::Float, T::Str, T::Char].contains(&t.kind) || (word && (t.text == "true" || t.text == "false"));
        let opens = is(&t, "(") || is(&t, "[") || is(&t, "{");
        match kind {
            "ident" | "lifetime" if t.whole > 0 => return None,
            "expr" if word && t.text == "_" => return Some(at + 1),
            "ident" => return if word && t.text != "_" { Some(at + 1) } else { None },
            "lifetime" => return if t.kind == T::Life { Some(at + 1) } else { None },
            "tt" => return if self.closes_here(at) { None } else { Some(if t.whole > 0 { at + t.whole } else if opens { group_end(&self.toks, at) } else { at + 1 }) },
            "block" => return if is(&t, "{") || (is(&t, "(") && t.suffix == "~") { Some(group_end(&self.toks, at)) } else { None },
            "literal" => {
                if literal {
                    return Some(at + 1);
                }
                let negative = is(&t, "-") && (self.toks[at + 1].kind == T::Int || self.toks[at + 1].kind == T::Float);
                return if negative { Some(at + 2) } else { None };
            }
            "item" => {
                let mut k = at;
                while is(&self.toks[k], "#") {
                    k = group_end(&self.toks, k + 1);
                }
                let (_, k) = visibility(&self.toks, k);
                if let Some(it) = item_at(&self.toks, k) {
                    return Some(it.end);
                }
                // A macro call is an item too.
                let mut i = k;
                while self.toks[i].kind == T::Ident || is(&self.toks[i], "::") {
                    i += 1;
                }
                if i == k || !is(&self.toks[i], "!") {
                    return None;
                }
                let end = group_end(&self.toks, i + 1);
                return Some(if is(&self.toks[end], ";") { end + 1 } else { end });
            }
            "meta" => {
                if is_hidden(&t) && opens {
                    return Some(group_end(&self.toks, at)); // one that another macro has matched
                }
                let mut k = at;
                while self.toks[k].kind == T::Ident || is(&self.toks[k], "::") {
                    k += 1;
                }
                if k == at {
                    return None;
                }
                if is(&self.toks[k], "(") || is(&self.toks[k], "[") || is(&self.toks[k], "{") {
                    return Some(group_end(&self.toks, k));
                }
                if !is(&self.toks[k], "=") {
                    return Some(k);
                }
                return self.fragment("expr", k + 1);
            }
            _ => {}
        }
        if !may_start(kind, &t) {
            return None;
        }
        self.pos = at;
        match kind {
            "expr" | "expr_2021" => {
                self.expr();
            }
            "ty" | "path" => {
                self.ty();
            }
            "pat" => {
                self.pat();
            }
            "pat_param" => {
                self.pat_one();
            }
            "stmt" => {
                if let Some(it) = item_at(&self.toks, visibility(&self.toks, at).1) {
                    return Some(it.end);
                }
                if self.eat("let") {
                    self.pat();
                    if self.eat(":") {
                        self.ty();
                    }
                    if self.eat("=") {
                        self.expr();
                    }
                    if self.eat("else") {
                        self.block();
                    }
                } else {
                    self.expr();
                }
            }
            _ => die(t.line, &format!("macro fragment `{}` is not supported", kind)),
        }
        Some(self.pos)
    }
}

pub fn punct(s: &str, line: usize) -> Tok {
    Tok { kind: T::Punct, text: s.to_string(), line, krate: 0, gap: true, ..Tok::default() }
}

// A bracket nobody wrote, around an operand that arrived in one piece.
pub fn hidden(s: &str, line: usize) -> Tok {
    let mut t = punct(s, line);
    t.suffix = "~".to_string();
    t
}

// The suffix of brackets that only procedural macros get to see, and of a `$` whose fragment has them.
pub const EXACT: &str = "~0";

fn shown_only(s: &str, line: usize) -> Tok {
    let mut t = punct(s, line);
    t.suffix = EXACT.to_string();
    t
}

// Can it be the second half of an operator? Whatever comes before it is `Joint` then.
pub fn joins(t: &Tok) -> bool {
    t.kind == T::Punct && !["(", ")", "[", "]", "{", "}"].contains(&t.text.as_str())
}

pub fn is_hidden(t: &Tok) -> bool {
    t.kind == T::Punct && t.suffix.starts_with('~')
}

// Takes out hidden brackets that the parser has no use for: those, and any around a single token.
pub fn settle(toks: &[Tok]) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    for t in toks.iter().filter(|t| t.suffix != EXACT) {
        let n = out.len();
        let lone = is_hidden(t) && t.text == ")" && n > 1 && is_hidden(&out[n - 2]) && out[n - 2].text == "(";
        if lone && !(out[n - 1].kind == T::Punct && [")", "]", "}"].contains(&out[n - 1].text.as_str())) {
            out.remove(n - 2);
        } else {
            out.push(t.clone());
        }
    }
    out
}

fn names_in(pat: &Vec<Tok>) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..pat.len() {
        if is(&pat[i], "$") && i + 1 < pat.len() && pat[i + 1].kind == T::Ident {
            out.push(var_name(&pat[i + 1]));
        }
    }
    out
}

// A macro that writes macros can write two `$arg` that are not the same.
fn var_name(t: &Tok) -> String {
    if t.mark == 0 { t.text.clone() } else { format!("{}#{}", t.text, t.mark) }
}

struct Origin {
    mark: usize,
    marks: Vec<(usize, usize)>, // what tokens get that have a mark: see Parser::deeper
    line: usize,
    col: usize,
    krate: usize,
    local: bool,
}

fn transcribe(body: &Vec<Tok>, vars: &Vars, from: &Origin, out: &mut Vec<Tok>) {
    let mut i = 0;
    while i < body.len() {
        let t = &body[i];
        if is(t, "$") && i + 1 < body.len() {
            let n = &body[i + 1];
            if n.text == "crate" {
                let mut c = n.clone();
                c.text = format!("$crate#{}", from.krate);
                c.line = from.line;
                c.gap = true;
                out.push(c);
                i += 2;
                continue;
            }
            if is(n, "(") {
                let close = group_end(body, i + 1);
                let inner = body[i + 2..close - 1].to_vec();
                let (sep, _, next) = repeat_tail(body, close);
                let mut many: Vec<(String, Rc<Vec<Vars>>)> = Vec::new();
                for name in names_in(&inner) {
                    if let Some(Bound::Many(r)) = vars.get(&name) {
                        many.push((name, Rc::clone(r)));
                    }
                }
                let rounds = match many.first() {
                    Some((_, r)) => r.len(),
                    None => 0,
                };
                if many.iter().any(|(_, r)| r.len() != rounds) {
                    die(from.line, "variables in one macro repetition repeat a different number of times");
                }
                for k in 0..rounds {
                    if k > 0 {
                        if let Some(s) = &sep {
                            out.push(Tok { gap: true, ..s.clone() });
                        }
                    }
                    let mut all = vars.clone();
                    for (name, r) in &many {
                        if let Some(v) = r[k].get(name) {
                            all.insert(name.clone(), v.clone());
                        }
                    }
                    transcribe(&inner, &all, from, out);
                }
                i = next;
                continue;
            }
            if let Some(Bound::One(toks, fragment, tight)) = vars.get(&var_name(n)) {
                let whole = match fragment {
                    // `$t::new()` is `<Vec<u8>>::new()`, and in `x as $t << 1` nothing can join the type.
                    Whole::Type if i + 2 < body.len() && (toks.len() > 1 && is(&body[i + 2], "::") || is(&body[i + 2], "<") || is(&body[i + 2], "<<")) => Some(("<", ">")),
                    Whole::Expr | Whole::Pat => Some(("(", ")")),
                    _ => None,
                };
                // A procedural macro gets to see every fragment as a group.
                let shown = t.suffix == EXACT && *fragment != Whole::Single && whole != Some(("(", ")"));
                if shown {
                    out.push(shown_only("(", from.line));
                }
                if let Some((open, _)) = whole {
                    out.push(hidden(open, from.line));
                }
                out.extend(toks.iter().cloned());
                if let Some((_, close)) = whole {
                    out.push(hidden(close, from.line));
                }
                if shown {
                    let n = out.len() - 1;
                    out[n].gap = out[n].gap && !tight;
                    out.push(shown_only(")", from.line));
                }
                i += 2;
                continue;
            }
        }
        let call = t.kind == T::Ident && i + 2 < body.len() && is(&body[i + 1], "!") && ["(", "[", "{"].contains(&body[i + 2].text.as_str());
        if from.local && call && !(i > 0 && is(&body[i - 1], "::")) {
            let mut c = t.clone();
            c.text = format!("$crate#{}", from.krate);
            c.line = from.line;
            out.push(c);
            out.push(punct("::", from.line));
        }
        let mut c = t.clone();
        c.mark = from.marks.iter().find(|m| m.0 == c.mark).map(|m| m.1).unwrap_or(from.mark);
        c.line = from.line;
        c.col = from.col;
        // How a macro's own tokens stood is forgotten, except for some brackets. Next to what is filled in, and at the end
        // of a repetition, rustc does not know how close things stood.
        c.gap = c.gap || t.kind != T::Punct || joins(t) || t.text == "]" || i + 1 == body.len() || is(&body[i + 1], "$") && !is(&c, "{");
        out.push(c);
        i += 1;
    }
}
