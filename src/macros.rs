// macro_rules!: match an invocation against its rules and write out the tokens it stands for.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::die;
use crate::bridge::ProcKind;
use crate::lexer::{Tok, BLANK, ENDS, GIVEN, HIDDEN, JOINT, KIND, TYPED, T};
use crate::modules::{group_end, item_at, visibility};
use crate::parser::Parser;
use crate::tokens::text_of;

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

// A rule, taken to pieces once: every token of a `quote!` is a call that goes through a dozen of them.
// Variables are numbers, places in `Vars`.
#[derive(Debug)]
pub enum Piece {
    Word(Tok),
    Fragment(usize, String),                            // which variable, and `expr`, `ty` ..
    // The separator, one of `*+?`, the variables inside, and the words that may come next once it stops.
    Repeat(Vec<Piece>, Option<Tok>, String, Vec<usize>, Vec<Tok>),
}

#[derive(Debug)]
pub enum Step {
    Put(Tok),
    Crate(Tok),
    Var(usize, Tok, Tok, After),
    Repeat(Vec<Step>, Option<Tok>, Vec<usize>, bool), // the last: is it `$($x)*`?
}

// What follows a variable, if that matters.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum After {
    Colons,
    Angle,
    Other,
}

#[derive(Debug)]
pub struct Pattern {
    pieces: Vec<Piece>,
    names: Vec<String>,
}

#[derive(Debug)]
pub struct Body {
    steps: Vec<Step>,
    marks: Vec<usize>, // those its tokens have, in order
    unmarked: bool,    // some have none
}

type Vars = Vec<Bound>; // what each variable matched

#[derive(Clone, Debug)]
enum Bound {
    Nothing,
    One(Part),
    Many(Rc<Vec<Vars>>),
}

// The tokens a variable matched, by where they are in the macro's input.
#[derive(Clone, Copy, Debug)]
struct Part {
    from: usize,
    end: usize,
    whole: Whole,
    tight: bool, // another operator came right after it
    apart: bool, // whatever came after it, there is a gap now
    marked: bool, // see Tok.whole
    given: usize, // GIVEN, TYPED or nothing, and BLANK
    echo: Echo,
}

// See Parser::echo.
#[derive(Clone, Copy, Debug, Default)]
struct Echo {
    from: usize, // the attributes that are there twice
    to: usize,
    more: bool, // the token after it belongs to it
    flat: usize, // another fragment there is none any more, now that it has attributes; and they are lost on a `;`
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
}

// What a macro matched as one of these is that to the next macro, too, whatever it looks like: `1` as an `$e:expr` is no literal pattern's
// beginning, no type and no path. A `literal` is also what an `$e:expr` is that is nothing else. The number is in `Tok.past`, times KIND.
const KINDS: [&str; 11] = ["expr", "ty", "path", "pat", "stmt", "item", "block", "meta", "vis", "number", "literal"];

pub fn given_as(t: &Tok) -> &str {
    let n = t.past % ENDS / KIND;
    if n == 0 { "" } else { KINDS[n - 1] }
}

fn has_kind(t: &Tok) -> bool {
    t.past % ENDS >= KIND
}

fn as_given(kind: &str) -> usize {
    let name = match kind {
        "expr_2021" => "expr",
        "pat_param" => "pat",
        _ => kind,
    };
    KINDS.iter().position(|k| *k == name).map_or(0, |i| (i + 1) * KIND)
}

// `may_start` for what another macro has matched.
fn may_be_given(kind: &str, given: &str) -> bool {
    let fits: &[&str] = match kind {
        "expr" | "expr_2021" | "any" => &["block", "expr", "number", "literal", "path"],
        "ty" => &["ty", "path"],
        "pat" | "pat_param" | "range" => &["expr", "number", "literal", "pat", "path", "ty"],
        "path" | "meta" => &["stmt", "pat", "expr", "number", "ty", "literal", "meta", "path"],
        "literal" => &["literal", "number"],
        "block" => &["block", "stmt", "expr", "number", "literal"],
        "lifetime" | "ident" => &[],
        _ => &KINDS,
    };
    fits.contains(&given)
}

fn is(t: &Tok, s: &str) -> bool {
    t.text == s && t.kind == T::Punct
}

// Is it the same word, as it was written? `async` from a crate of 2015 is a name there, but no `r#async`. Nor is `1u8` a `1`,
// `0x1` or `1.0` a `1.00`.
fn alike(a: &Tok, b: &Tok) -> bool {
    let written = |t: &Tok| if t.kind == T::Ident && !t.raw.is_empty() { t.raw.clone() } else { t.text.clone() };
    if matches!(a.kind, T::Int | T::Float | T::Str | T::Char) {
        return a.kind == b.kind && text_of(a) == text_of(b);
    }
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

const RESERVED: [&str; 51] = [
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "_", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "async", "await", "dyn", // the last three are names in 2015, see `older_words`
];

// Can a fragment of this kind start here? If not, the rule does not fit and the next one has its turn; if it can, it has to be there
// whole, or that is an error. The same lists as rustc's (`nonterminal_may_be_start`), or another rule would be taken. `any` is an expression after
// `return` and the like, `range` the end of a range that is a pattern.
pub fn may_start(kind: &str, t: &Tok, edition: usize) -> bool {
    if has_kind(t) {
        return may_be_given(kind, given_as(t));
    }
    let p = t.text.as_str();
    let segment = ["self", "Self", "super", "crate"].contains(&p); // of a path
    match t.kind {
        T::Eof => false,
        T::Punct => match kind {
            "expr" | "expr_2021" | "any" => ["(", "[", "{", "!", "-", "*", "|", "||", "&", "&&", "..", "..=", "<", "<<", "::", "#"].contains(&p),
            "stmt" => ["(", "[", "{", "!", "-", "*", "|", "||", "&", "&&", "..", "..=", "<", "<<", "::", "#", ";"].contains(&p),
            "ty" | "vis" => ["(", "[", "!", "*", "&", "&&", "?", "<", "<<", "::"].contains(&p) || p == "," && kind == "vis",
            "path" | "meta" => p == "::" || p == "(" && is_hidden(t),
            "range" => ["-", "<", "<<", "::"].contains(&p) || p == "(" && is_hidden(t),
            _ => ["(", "[", "&", "&&", "-", "..", "<", "<<", "::"].contains(&p) || p == "|" && kind == "pat",
        },
        T::Ident => match kind {
            "stmt" | "vis" => true,
            _ if edition == 2015 && ["async", "await", "dyn"].contains(&p) => true,
            _ if !RESERVED.contains(&p) && !(p == "try" && edition >= 2018) && !(p == "gen" && edition >= 2024 && t.raw.is_empty()) => true,
            "ty" => segment || ["_", "for", "impl", "fn", "unsafe", "extern", "typeof", "dyn"].contains(&p),
            "path" | "meta" => segment || p == "unsafe" && kind == "meta",
            "range" => segment || ["true", "false", "const"].contains(&p),
            "expr" | "expr_2021" | "any" => segment || p == "_" && kind == "expr" || p == "const" && kind != "expr_2021" || ["async", "break", "continue", "false", "for", "if", "loop", "match", "move", "return", "true", "try", "unsafe", "while", "static", "gen"].contains(&p),
            _ => segment || ["_", "mut", "ref", "true", "false", "const", "box"].contains(&p),
        },
        T::Life => ["expr", "expr_2021", "any", "stmt", "ty"].contains(&kind),
        _ => !["ty", "path", "meta", "vis"].contains(&kind),
    }
}

// Where `name !` is called. In `$name!(..)`, whoever named the macro does not call it.
pub fn caller(name: &Tok, bang: &Tok) -> Tok {
    let from = if bang.mark == name.mark { name } else { bang };
    Tok { line: from.line, col: from.col, ..name.clone() }
}

// The attributes that are rustc's own, apart from those that begin with `rustc_`. (`derive`, `test` and `cfg_attr` are something else.)
const KNOWN: [&str; 87] = [
    "allow", "allow_internal_unsafe", "allow_internal_unstable", "automatically_derived", "cfg", "cfi_encoding", "cold", "collapse_debuginfo",
    "compiler_builtins", "const_continue", "coroutine", "coverage", "crate_name", "crate_type", "custom_mir", "debugger_visualizer",
    "default_lib_allocator", "deny", "deprecated", "doc", "expect", "export_name", "export_stable", "feature", "ffi_const", "ffi_pure", "forbid",
    "force_target_feature", "fundamental", "ignore", "inline", "instruction_set", "instrument_fn", "lang", "link", "link_name", "link_ordinal",
    "link_section", "linkage", "loop_match", "macro_escape", "macro_export", "macro_use", "marker", "may_dangle", "move_size_limit",
    "must_not_suspend", "must_use", "naked", "needs_allocator", "needs_panic_runtime", "no_builtins", "no_core", "no_implicit_prelude", "no_link",
    "no_main", "no_mangle", "no_std", "non_exhaustive", "optimize", "panic_handler", "panic_runtime", "patchable_function_entry", "path",
    "pattern_complexity_limit", "pin_v2", "prelude_import", "proc_macro", "proc_macro_attribute", "proc_macro_derive", "profiler_runtime",
    "recursion_limit", "reexport_test_harness_main", "register_tool", "repr", "sanitize", "should_panic", "stable", "target_feature", "thread_local",
    "track_caller", "type_length_limit", "unstable", "unstable_feature_bound", "used", "warn", "windows_subsystem",
];

// Does rustc keep no tokens because of the attribute that begins so?
fn is_known(name: &Tok, rest: &[Tok]) -> bool {
    if name.text == "unsafe" && is(&rest[0], "(") {
        return is_known(&rest[1], &rest[2..]);
    }
    !is(&rest[0], "::") && (KNOWN.contains(&name.text.as_str()) || name.text.starts_with("rustc_"))
}

// Whose words something is: rustc's `SyntaxContext`, and what `Span::to` makes of two of them. A program with crates of several
// editions can put an `if` together from the words of two, and rustc goes by one: that of the macro, mostly.
#[derive(Clone, Copy)]
struct Words {
    mark: usize,
    made: usize, // with the caller's mark: the edition of the procedural macro that wrote it, 0 if the caller did
    edition: usize,
    var: usize,  // the mark of the macro where it is a `$x`, that is, one of its words as well
    root: bool, // no macro wrote it
}

// The `edition` of `t`, the first or last word of what goes in for a `$x` of the macro behind `mark`. Whose `$x` a word was first is what
// counts, unless this macro is of the crate at hand.
fn as_var(t: &Tok, mark: usize, from: &Origin, single: bool) -> usize {
    if t.edition < 100 || from.near && single {
        return t.edition % 100 + 100 * mark;
    }
    if t.edition / 100 >= SPOT {
        from.firsts.borrow_mut().entry((t.mark, t.edition / 100)).or_insert(mark);
    }
    t.edition
}

// `macro_rules! all { ($($m:ident)*) => { $(new::$m!(if);)* } }` hands the same `if` to several macros, and to rustc it is the `$x` of the first
// alone. So words that something can begin with are numbered in the bodies of macros, from here on: `Tok.edition` has that, and `firsts` whose they were.
const SPOT: usize = 1000000;
const LEADS: [&str; 14] = ["if", "async", "move", "static", "unsafe", "|", "||", "panic", "unreachable", "assert", "debug_assert", "std", "core", "macro_rules"];

impl Parser {
    // On `macro_rules! name { ... }`. Returns the name.
    pub fn macro_def(&mut self) -> String {
        let start = self.pos;
        let krate = self.toks[start].krate;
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
        if self.mods.mixed {
            self.settle(&mut rules, krate, self.edition_from(start, self.pos - 1));
        }
        self.macro_list.push(Rc::new(MacroDef { name: name.clone(), rules, krate, local: false, proc: None, since: if self.mods.here.is_empty() { 0 } else { self.next_id } }));
        self.set_macro(&name, self.macro_list.len() - 1);
        name
    }

    fn words_at(&self, at: usize) -> Words {
        let t = &self.toks[at];
        let (at, edition) = (t.edition / 100, self.mods.edition_of(t));
        let var = if at < SPOT { at } else { self.mods.firsts.get(&(t.mark, at)).copied().unwrap_or(0) };
        if at > 0 && at < SPOT && t.past & GIVEN > 0 {
            // A `$x:ident` is the macro's in every way, except for what it is called and what is a keyword.
            return Words { mark: var, made: 0, edition: self.mods.editions.get(&var).copied().unwrap_or(edition), var: 0, root: false };
        }
        let made = t.edition % 100;
        Words { mark: t.mark, made, edition, var, root: t.mark == 0 && made == 0 && t.krate == self.mods.krate }
    }

    fn joined(&self, a: Words, b: Words) -> Words {
        if a.mark == b.mark && a.made == b.made && a.root == b.root {
            Words { var: if a.var == b.var { a.var } else { 0 }, ..a }
        } else if b.var > 0 && b.var == a.mark {
            Words { var: 0, ..a }
        } else if a.var > 0 && a.var == b.mark {
            Words { var: 0, ..b }
        } else if a.var > 0 && a.var == b.var {
            Words { mark: a.var, made: 0, edition: self.mods.editions.get(&a.var).copied().unwrap_or(a.edition), var: 0, root: false }
        } else if a.root {
            b
        } else {
            a
        }
    }

    // The edition of what goes from the token `a` to the token `b`.
    pub fn edition_from(&self, a: usize, b: usize) -> usize {
        if self.mods.mixed { self.joined(self.words_at(a), self.words_at(b)).edition } else { self.mods.edition_of(&self.toks[a]) }
    }

    // The same for a closure or a macro call: something that ends with something of its own, from `c` to `b`.
    pub fn edition_with(&self, a: usize, c: usize, b: usize) -> usize {
        if !self.mods.mixed {
            return self.mods.edition_of(&self.toks[a]);
        }
        let end = self.joined(self.words_at(c), self.words_at(b));
        self.joined(self.words_at(a), end).edition
    }

    // Whatever a macro writes is of the edition of the macro, also if its own words came from elsewhere.
    fn settle(&mut self, rules: &mut Vec<Rule>, krate: usize, edition: usize) {
        let own = if edition == self.mods.crates[krate].edition { 0 } else { edition - 2000 };
        for r in rules.iter_mut() {
            for t in r.pattern.iter_mut() {
                let var = t.edition / 100;
                if var > 0 && var < SPOT && t.past & GIVEN > 0 {
                    t.edition = self.mods.editions.get(&var).copied().unwrap_or(edition) - 2000;
                } else if t.mark == 0 && t.krate != krate {
                    t.edition = edition - 2000;
                }
            }
            for t in r.body.iter_mut() {
                t.edition = if t.krate == krate { own } else { edition - 2000 };
                if LEADS.contains(&t.text.as_str()) {
                    self.mods.spots += 1;
                    t.edition += 100 * (SPOT + self.mods.spots);
                }
            }
        }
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

    // `first` is the first word of the path.
    pub fn find_macro(&self, first: &Tok, segs: &Vec<String>) -> Option<usize> {
        if segs.len() == 1 {
            // A macro that is a local_inner_macros one wrote this name, whoever makes the call.
            if let Some(k) = self.local_marks.get(&first.mark) {
                let own = self.mods.find_macro(self.cur, &vec![format!("$crate#{}", k), segs[0].clone()]);
                if own.is_some() {
                    return own;
                }
            }
            if let Some(id) = self.macros.get(&segs[0]) {
                return Some(*id);
            }
        }
        // What `#[macro_use] extern crate` brings is there in the whole crate, also before that.
        let lent = || if segs.len() == 1 { self.lent_macros.get(&(self.mods.krate, segs[0].clone())).copied() } else { None };
        self.mods.find_macro(self.cur, segs).or_else(lent)
    }

    // Is there a call of one of the program's macros at `at`? Its number, and where its `!` is.
    pub fn macro_at(&self, at: usize) -> Option<(usize, usize)> {
        let toks = &self.toks;
        let mut i = at;
        let mut segs = Vec::new();
        if is(&toks[i], "::") {
            segs.push(self.mods.root_for(&toks[i]));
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
        self.find_macro(&toks[at], &segs).map(|id| (id, i))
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
        self.note_call(self.toks.len() - end);
        self.plain = false; // there may be items in what it writes
        let tail = self.toks.split_off(end);
        let mut input = self.toks.split_off(self.pos);
        let last = input.pop().unwrap_or_default();
        self.blank_end = last.blanks();
        input.remove(0);
        let mut out = self.expansion(id, input, line);
        if wrap {
            while !out.is_empty() && is(&out[out.len() - 1], ";") {
                out.pop();
            }
            // Whose words these are is whose the call is.
            for (at, s) in [(0, "("), (out.len() + 1, ")")] {
                out.insert(at, Tok { mark: last.mark, krate: last.krate, edition: last.edition, ..hidden(s, line) });
            }
        }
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
        let past = std::mem::take(&mut self.blank_end) * BLANK;
        let mut toks = input;
        for t in toks.iter_mut().filter(|t| t.kind == T::Str && t.suffix == "///") {
            t.suffix.clear(); // no longer a comment
        }
        let hosts = self.mods.crates[def.krate].hosts;
        toks.push(Tok { kind: T::Eof, text: String::new(), line, krate: 0, gap: true, past, ..Tok::default() });
        // Fragments are measured by parsing them, which must leave no trace.
        let outer = std::mem::replace(&mut self.toks, toks);
        let written = std::mem::take(&mut self.written);
        let (pos, next_id, was_dry, lengths) = (self.pos, self.next_id, self.dry, self.prog.lengths.len());
        self.dry = true;
        let mut out = None;
        for (k, r) in def.rules.iter().enumerate() {
            let pattern = self.pattern_of(id, k, &r.pattern);
            if let Some(Piece::Word(p)) = pattern.pieces.first() {
                if p.kind != self.toks[0].kind {
                    continue;
                }
            }
            if let Some(m) = self.match_rule(&pattern) {
                let body = if hosts { Rc::new(body_of(&self.tag_exact(&r.body), &pattern.names)) } else { self.body_for(id, k, &r.body, &pattern.names) };
                let marks = self.deeper(&body, mark);
                if def.since > 0 {
                    self.prog.macro_since.insert(mark, def.since);
                    self.prog.macro_since.extend(marks.iter().map(|m| (m.1, def.since)));
                }
                if def.local {
                    self.local_marks.insert(mark, def.krate);
                    self.local_marks.extend(marks.iter().map(|m| (m.1, def.krate)));
                }
                let mixed = self.mods.mixed;
                if mixed {
                    let edition = r.body.first().map_or(2021, |t| self.mods.edition_of(t));
                    self.mods.editions.insert(mark, edition);
                    self.mods.editions.extend(marks.iter().map(|m| (m.1, edition)));
                }
                let from = Origin { mark, marks, line, col: self.call.col, krate: def.krate, mixed, near: def.krate == self.mods.krate, firsts: RefCell::new(std::mem::take(&mut self.mods.firsts)) };
                let mut made = Vec::new();
                let mut vars = m.vars;
                let mut blanks = Vec::new();
                transcribe(&body.steps, &mut vars, &from, &self.toks, &mut made, &mut blanks, false);
                self.mods.firsts = from.firsts.into_inner();
                for at in blanks {
                    if at < made.len() {
                        made[at].past += BLANK;
                    }
                }
                out = Some(made);
                break;
            }
        }
        self.toks = outer;
        self.written = written;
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
    fn deeper(&mut self, body: &Body, mark: usize) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for old in &body.marks {
            let new = if out.is_empty() { mark } else {
                self.marks += 1;
                self.marks
            };
            self.mark_parents.insert(new, *old);
            out.push((*old, new));
        }
        if !out.is_empty() && body.unmarked {
            self.marks += 1;
            out.push((0, self.marks));
        }
        out
    }

    fn pattern_of(&mut self, id: usize, k: usize, toks: &Vec<Tok>) -> Rc<Pattern> {
        if let Some(p) = self.patterns.get(&(id * 4096 + k)) {
            return Rc::clone(p);
        }
        let mut names = Vec::new();
        let mut pieces = self.pieces_of(toks, &mut names);
        note_next(&mut pieces, Vec::new());
        let made = Rc::new(Pattern { pieces, names });
        self.patterns.insert(id * 4096 + k, Rc::clone(&made));
        made
    }

    fn body_for(&mut self, id: usize, k: usize, toks: &Vec<Tok>, names: &Vec<String>) -> Rc<Body> {
        if let Some(b) = self.bodies.get(&(id * 4096 + k)) {
            return Rc::clone(b);
        }
        let made = Rc::new(body_of(toks, names));
        self.bodies.insert(id * 4096 + k, Rc::clone(&made));
        made
    }

    fn pieces_of(&self, pat: &Vec<Tok>, names: &mut Vec<String>) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < pat.len() {
            if is(&pat[i], "$") && i + 1 < pat.len() && is(&pat[i + 1], "(") {
                let close = group_end(pat, i + 1);
                let inner = pat[i + 2..close - 1].to_vec();
                let (sep, op, next) = repeat_tail(pat, close);
                let pieces = self.pieces_of(&inner, names);
                out.push(Piece::Repeat(pieces, sep, op, slots_in(&inner, names), Vec::new()));
                i = next;
            } else if is(&pat[i], "$") && i + 3 < pat.len() && pat[i + 1].kind == T::Ident && is(&pat[i + 2], ":") {
                let edition = self.mods.edition_of(&pat[i + 3]);
                let kind = match pat[i + 3].text.as_str() {
                    "pat" if edition < 2021 => "pat_param", // `$p:pat | $q` was two patterns
                    "expr" if edition < 2024 => "expr_2021", // no `_`, and no `const { .. }`
                    kind => kind,
                };
                let name = var_name(&pat[i + 1]);
                let slot = names.iter().position(|n| *n == name).unwrap_or(names.len());
                if slot == names.len() {
                    names.push(name);
                }
                out.push(Piece::Fragment(slot, kind.to_string()));
                i += 4;
            } else {
                out.push(Piece::Word(pat[i].clone()));
                i += 1;
            }
        }
        out
    }

    // rustc looks at all ways to match at once. Here a repetition goes on for as long as it can, and where it could just as
    // well have stopped that is written down: if nothing comes of it, the last such place is where to try the other way.
    fn match_rule(&mut self, pattern: &Pattern) -> Option<Match> {
        self.forks.clear();
        self.halves.clear();
        for _ in 0..1000 {
            self.fork = 0;
            self.blank_had = (0, 0);
            let found = self.match_seq(&pattern.pieces, 0, pattern.names.len()).filter(|m| m.end + 1 == self.toks.len() && !self.blank_at(m.end));
            if found.is_some() {
                return found;
            }
            self.mend();
            self.forks.truncate(self.fork);
            let last = self.forks.iter().rposition(|on| *on)?;
            self.forks.truncate(last);
            self.forks.push(false);
        }
        None
    }

    // At a fork: the way that was decided on, or else further.
    fn goes_on(&mut self) -> bool {
        self.fork += 1;
        if self.fork > self.forks.len() {
            self.forks.push(true);
        }
        self.forks[self.fork - 1]
    }

    // An empty `$v:vis` that a macro passes on is still something: a `$t:tt` or another `$v:vis`, and no word is found past it.
    fn blank_at(&self, at: usize) -> bool {
        self.blanks_at(at) > 0
    }

    // How many of them are still to be matched there?
    fn blanks_at(&self, at: usize) -> usize {
        let (place, had) = self.blank_had;
        self.toks[at].blanks() - if place == at { had } else { 0 }
    }

    // Matches `pat` against the tokens from `from` on. `n` is how many variables the rule has.
    fn match_seq(&mut self, pat: &Vec<Piece>, from: usize, n: usize) -> Option<Match> {
        let mut vars: Vars = Vec::new();
        let mut at = from;
        for piece in pat {
            match piece {
                Piece::Word(p) => {
                    let t = &self.toks[at];
                    if t.kind != p.kind || t.kind == T::Eof || t.suffix != p.suffix && p.kind != T::Str || !alike(t, p) || t.whole > 0 || self.blank_at(at) {
                        return None;
                    }
                    at += 1;
                }
                Piece::Fragment(slot, kind) => {
                    let blanks = self.blanks_at(at);
                    let blank = blanks > 0;
                    let end = match kind.as_str() {
                        "tt" | "vis" if blank => {
                            self.blank_had = (at, self.toks[at].blanks() - blanks + 1);
                            at
                        }
                        "item" | "stmt" => self.fragment(kind, at)?,
                        _ if blank => return None,
                        _ => self.fragment(kind, at)?,
                    };
                    let whole = match kind.as_str() {
                        _ if end == at => Whole::No,
                        "tt" | "ident" => Whole::Single,
                        "expr" | "expr_2021" | "literal" if end - at > 1 || is(&self.toks[at], "..") => Whole::Expr,
                        "pat" | "pat_param" if self.has_choice(at, end) => Whole::Pat,
                        "ty" => Whole::Type,
                        _ => Whole::No,
                    };
                    let tight = end > at && !self.toks[end - 1].gap && joins(&self.toks[end]);
                    let marked = !["tt", "ident", "lifetime"].contains(&kind.as_str());
                    if vars.is_empty() {
                        vars = vec![Bound::Nothing; n];
                    }
                    let past = if blank && end > at {
                        blanks * BLANK
                    } else if kind == "ident" || kind == "lifetime" || kind == "tt" && self.toks[at].past & GIVEN > 0 {
                        GIVEN
                    } else if kind == "ty" {
                        TYPED
                    } else {
                        0
                    };
                    let echo = if marked && is(&self.toks[at], "#") {
                        self.echo(kind, at, end)
                    } else if kind == "literal" && is_hidden(&self.toks[at]) && is(&self.toks[at + 1], "#") {
                        self.echo(kind, at + 1, end)
                    } else {
                        Echo::default()
                    };
                    let (tight, last) = if echo.more { (!self.toks[end].gap && joins(&self.toks[end + 1]), end + 1) } else { (tight, end) };
                    let given = past + as_given(if kind.starts_with("expr") && self.is_number(at, end) { "number" } else { kind });
                    vars[*slot] = Bound::One(Part { from: if echo.flat > 0 && is(&self.toks[echo.flat], ";") { echo.flat } else { at }, end: last, whole, tight, apart: kind != "tt", marked, given, echo });
                    at = end;
                }
                Piece::Repeat(inner, sep, op, slots, next) => {
                    let mut rounds: Vec<Vars> = Vec::new();
                    loop {
                        let mut start = at;
                        if !rounds.is_empty() {
                            if op == "?" {
                                break;
                            }
                            if let Some(s) = sep {
                                if !alike(&self.toks[at], s) || self.blank_at(at) {
                                    break;
                                }
                                start += 1;
                            }
                        }
                        let blank = self.blank_at(start);
                        if !blank && (self.toks[start].kind == T::Eof || self.closes_here(start) || next.iter().any(|w| alike(&self.toks[at], w)) && !self.goes_on()) {
                            break;
                        }
                        let had = self.blank_had;
                        match self.match_seq(inner, start, n) {
                            Some(m) if m.end > start || blank && self.blank_had != had => {
                                at = m.end;
                                rounds.push(m.vars);
                            }
                            _ => {
                                self.blank_had = had;
                                break;
                            }
                        }
                    }
                    if op == "+" && rounds.is_empty() {
                        return None;
                    }
                    if vars.is_empty() {
                        vars = vec![Bound::Nothing; n];
                    }
                    let rounds = Rc::new(rounds);
                    for slot in slots {
                        vars[*slot] = Bound::Many(Rc::clone(&rounds));
                    }
                }
            }
        }
        Some(Match { end: at, vars })
    }

    // Past the attributes at `at`, but not those of another fragment that comes after them.
    fn own_attrs(&self, at: usize) -> usize {
        let mut k = at;
        while is(&self.toks[k], "#") && (k == at || !has_kind(&self.toks[k])) && is(&self.toks[k + 1], "[") {
            k = group_end(&self.toks, k + 1);
        }
        k
    }

    // rustc keeps the tokens of an expression that has attributes, and at times others than it was written with: `stringify!` and
    // procedural macros get to see those. If it knows all of the attributes, what a `$s:stmt` was given has them twice, and if not, the
    // comma or semicolon after it belongs to it. Neither if they are those of a part: `#[a] x + 1`.
    fn echo(&mut self, kind: &str, at: usize, end: usize) -> Echo {
        let none = Echo::default();
        let stmt = kind == "stmt";
        if !stmt && kind != "literal" && !kind.starts_with("expr") || given_as(&self.toks[at]) == "item" {
            return none;
        }
        let k = self.own_attrs(at);
        let mut known = true;
        let mut i = at;
        while i < k {
            known = known && is_known(&self.toks[i + 2], &self.toks[i + 3..]);
            i = group_end(&self.toks, i + 1);
        }
        if kind == "literal" {
            return if known { Echo { from: at, to: k, ..none } } else { none }; // it was an `$e:expr`
        }
        if stmt && given_as(&self.toks[at]) == "stmt" {
            let out = self.echo_inside(at);
            return Echo { more: false, ..out };
        }
        if stmt && given_as(&self.toks[k]) == "stmt" {
            let out = if is(&self.toks[k], "#") { self.echo_inside(k) } else { none };
            return Echo { flat: k, ..out };
        }
        if ["expr", "number", "item"].contains(&given_as(&self.toks[k])) && self.given_end(k) == end {
            return Echo { flat: k, ..none }; // its tokens are kept already
        }
        if stmt && (is(&self.toks[k], ";") || self.toks[k].text == "let" || item_at(&self.toks, visibility(&self.toks, k).1).is_some()) {
            return none;
        }
        let t = &self.toks[k];
        let path = stmt && if has_kind(t) { given_as(t) == "path" } else { (t.kind == T::Ident || is(t, "::")) && may_start("path", t, self.mods.edition_of(t)) };
        self.pos = k;
        self.stmt_at = if stmt { k } else { usize::MAX };
        let mut call = false;
        if path {
            self.eat("::");
            self.past_name();
            call = is(&self.toks[self.pos], "!");
        }
        self.pos = k;
        if stmt && self.at_blocky() && given_as(&self.toks[k]) == "" {
            self.primary();
            if self.is(".") || self.is("?") {
                self.pos = k;
                self.prefixed();
            }
        } else if !(path && self.ends_with_braces()) {
            self.prefixed();
        } else if group_end(&self.toks, self.toks[k..].iter().position(|t| is(t, "{")).map_or(k, |n| k + n)) == end {
            self.pos = end;
        }
        if self.pos < end {
            return none;
        }
        let next = &self.toks[end];
        if known {
            return if stmt { Echo { from: at, to: k, ..none } } else { none };
        }
        Echo { more: if path { call && is(next, ";") } else { is(next, ",") || stmt && is(next, ";") }, ..none }
    }

    // The same for the `$s:stmt` at `at`, which is over where it is over, whatever comes next.
    fn echo_inside(&mut self, at: usize) -> Echo {
        let end = self.given_end(at);
        let rest = self.toks.split_off(end);
        self.toks.push(Tok::default());
        self.toks[at].past -= as_given("stmt");
        let out = self.echo("stmt", at, end);
        self.toks[at].past += as_given("stmt");
        self.toks.truncate(end);
        self.toks.extend(rest);
        out
    }

    // Is this expression a literal and nothing else?
    fn is_number(&self, from: usize, end: usize) -> bool {
        let mut from = from;
        while is(&self.toks[from], "#") && !has_kind(&self.toks[from]) {
            from = group_end(&self.toks, from + 1);
        }
        let t = &self.toks[from];
        if has_kind(&t) {
            return ["number", "literal"].contains(&given_as(t)) && self.given_end(from) == end;
        }
        let t = if is(t, "-") && from + 2 == end { &self.toks[from + 1] } else { t };
        (from + 1 == end || is(&self.toks[from], "-") && from + 2 == end) && (matches!(t.kind, T::Int | T::Float | T::Str | T::Char) || t.kind == T::Ident && (t.text == "true" || t.text == "false"))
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
        if self.dry {
            self.halves.push(at);
        }
    }

    // The next rule, or the next way through this one, sees the `>>` that was there.
    fn mend(&mut self) {
        while let Some(at) = self.halves.pop() {
            let second = self.toks.remove(at + 1);
            self.toks[at].text += &second.text;
            self.toks[at].gap = second.gap;
        }
    }

    // Past what a macro matched.
    pub fn given_end(&self, at: usize) -> usize {
        let t = &self.toks[at];
        if t.whole > 0 {
            at + t.whole
        } else if is(t, "<") {
            at + self.toks[at + 1].whole + 2
        } else {
            group_end(&self.toks, at)
        }
    }

    // Steps over it, if it is one of `kinds`.
    pub fn eat_given(&mut self, kinds: &[&str]) -> bool {
        let t = &self.toks[self.pos];
        if !has_kind(t) || !kinds.contains(&given_as(t)) {
            return false;
        }
        self.pos = self.given_end(self.pos);
        true
    }

    // How far a `$x:kind` reaches. Like rustc, committing to a fragment means it has to parse.
    fn fragment(&mut self, kind: &str, at: usize) -> Option<usize> {
        if kind == "tt" || kind == "ident" {
            let t = &self.toks[at];
            return match (kind, t.kind) {
                (_, T::Eof) => None,
                ("ident", T::Ident) if t.whole == 0 && t.text != "_" => Some(at + 1),
                ("ident", _) => None,
                (_, T::Punct) if self.closes_here(at) => None,
                _ if t.whole > 0 || has_kind(t) => Some(self.given_end(at)),
                (_, T::Punct) if ["(", "[", "{"].contains(&t.text.as_str()) => Some(group_end(&self.toks, at)),
                _ => Some(at + 1),
            };
        }
        let t = self.toks[at].clone();
        if t.kind == T::Eof || kind == "vis" && self.closes_here(at) {
            return None; // even a visibility that is nothing needs something behind it
        }
        if kind == "vis" {
            let nothing = !may_start(kind, &t, 0) && !is_hidden(&t); // at the end not even an empty one fits
            return match given_as(&t) {
                "vis" => Some(self.given_end(at)),
                "" if nothing => None,
                "" => Some(visibility(&self.toks, at).1),
                _ => Some(at), // the `pub` of an item is the item's
            };
        }
        if has_kind(&t) {
            let given = given_as(&t);
            if !may_be_given(kind, given) {
                return None;
            }
            if given == kind && kind != "expr" && kind != "pat" || given == "item" || ["literal", "block", "path"].contains(&kind) {
                return Some(self.given_end(at));
            }
        }
        let word = t.kind == T::Ident;
        let literal = [T::Int, T::Float, T::Str, T::Char].contains(&t.kind) || (word && (t.text == "true" || t.text == "false"));
        let opens = is(&t, "(") || is(&t, "[") || is(&t, "{");
        match kind {
            "lifetime" if t.whole > 0 => return None,
            "lifetime" => return if t.kind == T::Life { Some(at + 1) } else { None },
            "block" => return if is(&t, "{") || (is(&t, "(") && t.suffix == "~") { Some(group_end(&self.toks, at)) } else { None },
            "literal" => {
                if is_hidden(&t) && opens && is(&self.toks[at + 1], "-") {
                    return self.fragment("literal", at + 1).map(|end| end + 1).filter(|end| *end == group_end(&self.toks, at)); // what another `$a:literal` was
                }
                if literal {
                    return Some(at + 1);
                }
                if !is(&t, "-") {
                    return None;
                }
                let next = &self.toks[at + 1];
                if is_hidden(next) && ["number", "literal"].contains(&given_as(next)) && !is(&self.toks[self.given_end(at + 1) - 3], "-") {
                    return Some(self.given_end(at + 1)); // `#[a] 1`
                }
                if !matches!(next.kind, T::Int | T::Float | T::Str | T::Char) && next.text != "true" && next.text != "false" {
                    die(t.line, &format!("expected a literal, found `{}`", next.text));
                }
                return Some(at + 2);
            }
            "item" => {
                let mut k = at;
                while is(&self.toks[k], "#") {
                    k = group_end(&self.toks, k + 1);
                }
                let (_, k) = visibility(&self.toks, k);
                if let Some(it) = item_at(&self.toks, k) {
                    let more = it.kind == "macro_rules" && is(&self.toks[it.end - 2], "}") && is(&self.toks[it.end - 1], ";");
                    return Some(if more { it.end - 1 } else { it.end });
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
                return Some(if is(&self.toks[end], ";") && !is(&self.toks[i + 1], "{") { end + 1 } else { end });
            }
            "meta" => {
                if is_hidden(&t) && opens {
                    return Some(group_end(&self.toks, at)); // one that another macro has matched
                }
                if !may_start(kind, &t, self.mods.edition_of(&t)) {
                    return None;
                }
                if word && t.text == "unsafe" {
                    return Some(group_end(&self.toks, at + 1));
                }
                let mut k = if is(&t, "::") { at + 1 } else { at };
                if has_kind(&t) {
                    k = self.given_end(at);
                } else {
                    while self.toks[k].kind == T::Ident && is(&self.toks[k + 1], "::") && !is(&self.toks[k + 2], "{") && !is(&self.toks[k + 2], "*") {
                        k += 2;
                    }
                    if self.toks[k].kind != T::Ident {
                        die(t.line, &format!("expected identifier, found `{}`", self.toks[k].text));
                    }
                    k += 1;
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
        if !may_start(kind, &t, self.mods.edition_of(&t)) {
            return None;
        }
        self.pos = at;
        self.stmt_at = usize::MAX;
        match kind {
            "expr" | "expr_2021" => {
                self.expr();
            }
            "ty" | "path" => {
                if (t.text == "dyn" || t.text == "impl") && t.kind == T::Ident && self.toks[at + 1].kind != T::Eof {
                    // Alone it is a type as far as macros go, but not in front of something that is no bound.
                    let next = &self.toks[at + 1];
                    let bound = next.kind == T::Ident || next.kind == T::Life || ["(", "<", "::", "?", "~", "for"].contains(&next.text.as_str()) || [")", "]", "}"].contains(&next.text.as_str());
                    if !bound || next.past & TYPED > 0 {
                        return None;
                    }
                }
                if kind == "ty" || is(&t, "<") || is(&t, "(") {
                    self.ty();
                } else {
                    self.eat("::");
                    self.past_path();
                }
            }
            "pat" => {
                self.pat();
            }
            "pat_param" => {
                self.pat_one();
            }
            "stmt" => {
                if self.eat(";") {
                    return Some(at + 1); // an empty one
                }
                self.pos = self.own_attrs(at);
                if ["item", "stmt"].contains(&given_as(&self.toks[self.pos])) {
                    return Some(self.given_end(self.pos));
                }
                if let Some(it) = item_at(&self.toks, visibility(&self.toks, self.pos).1) {
                    return Some(it.end);
                }
                if self.eat("let") {
                    self.pat();
                    if self.eat(":") {
                        self.ty();
                    }
                    if self.eat("=") {
                        self.expr();
                        if self.eat("else") {
                            self.block();
                        }
                    }
                } else if self.ends_with_braces() {
                    self.past_path_expr();
                } else {
                    self.stmt_expr();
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

// Past the `$body` at `at`, if that came as `if x { .. }` in one piece and what follows is the next statement.
pub fn whole_operand(toks: &Vec<Tok>, at: usize) -> Option<usize> {
    if at >= toks.len() || toks[at].text != "(" || toks[at].suffix != "~" {
        return None;
    }
    let end = crate::modules::group_end(toks, at);
    let next = toks.get(end)?;
    let another = next.kind == T::Ident && next.text != "as" || ["#", "}"].contains(&next.text.as_str());
    if another { Some(end) } else { None }
}

// The suffix of brackets that only procedural macros get to see, and of a `$` whose fragment has them.
pub const EXACT: &str = "~0";

pub fn shown_only(s: &str, line: usize) -> Tok {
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
    settled(toks).0
}

// ... and how many empty `$v:vis` stood at the end.
pub fn settled(toks: &[Tok]) -> (Vec<Tok>, usize) {
    let mut blanks = 0;
    let mut out: Vec<Tok> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if t.suffix != EXACT {
            out.push(Tok { past: t.past + blanks * BLANK, ..t.clone() });
            blanks = 0;
            continue;
        }
        blanks += t.blanks();
        if let (")", false, Some(last)) = (t.text.as_str(), i > 0 && toks[i - 1].suffix == EXACT, out.last_mut()) {
            last.gap = true; // Something may follow a fragment closely, but that is not where it ended.
        }
    }
    (unwrap_lone(out.into_iter()), blanks)
}

pub fn unwrap_lone(toks: impl Iterator<Item = Tok>) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    for t in toks {
        let n = out.len();
        let lone = is_hidden(&t) && t.text == ")" && n > 1 && is_hidden(&out[n - 2]) && out[n - 2].text == "(";
        if lone && !(out[n - 1].kind == T::Punct && [")", "]", "}"].contains(&out[n - 1].text.as_str())) {
            let open = out.remove(n - 2);
            out[n - 2].past += open.blanks() * BLANK;
        } else {
            out.push(t);
        }
    }
    out
}

// The variables that come up in this part of a rule.
fn slots_in(toks: &Vec<Tok>, names: &Vec<String>) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for i in 0..toks.len() {
        if is(&toks[i], "$") && i + 1 < toks.len() && toks[i + 1].kind == T::Ident {
            let name = var_name(&toks[i + 1]);
            out.extend(names.iter().position(|n| *n == name).filter(|k| !out.contains(k)));
        }
    }
    out
}

// Tells every repetition which words may follow it, given those that may follow `pieces`. Returns those it may begin with.
fn note_next(pieces: &mut Vec<Piece>, after: Vec<Tok>) -> Vec<Tok> {
    let mut next = after;
    for p in pieces.iter_mut().rev() {
        next = match p {
            Piece::Word(t) => vec![t.clone()],
            Piece::Fragment(_, _) => Vec::new(),
            Piece::Repeat(inner, sep, op, _, then) => {
                *then = next.clone();
                let first = note_next(inner, Vec::new());
                let mut over = if op == "?" { Vec::new() } else { sep.as_ref().map(|s| vec![s.clone()]).unwrap_or(first.clone()) };
                over.extend(next.iter().cloned());
                note_next(inner, over);
                if op == "+" { first } else { [first, next].concat() }
            }
        };
    }
    next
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
    mixed: bool, // see `Words`
    near: bool, // the macro is one of the crate that calls it
    firsts: RefCell<HashMap<(usize, usize), usize>>,
}

fn body_of(toks: &Vec<Tok>, names: &Vec<String>) -> Body {
    let mut marks: Vec<usize> = Vec::new();
    for t in toks.iter().filter(|t| t.mark > 0) {
        if !marks.contains(&t.mark) {
            marks.push(t.mark);
        }
    }
    Body { steps: steps_of(toks, names), marks, unmarked: toks.iter().any(|t| t.mark == 0) }
}

fn steps_of(body: &Vec<Tok>, names: &Vec<String>) -> Vec<Step> {
    // How a macro's own tokens stood is forgotten, except for some brackets: `)` and `}` keep it always. Next to what is
    // filled in, and at the end of a repetition, rustc does not know how close anything else stood.
    let put = |i: usize| {
        let t = &body[i];
        let open = i + 1 == body.len() || is(&body[i + 1], "$") && !is(t, "{");
        let gap = t.gap || t.kind != T::Punct || joins(t) || t.text == "]" || open && !is(t, ")") && !is(t, "}");
        Tok { gap, ..t.clone() }
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < body.len() {
        if is(&body[i], "$") && i + 1 < body.len() {
            let n = &body[i + 1];
            if n.text == "crate" {
                out.push(Step::Crate(n.clone()));
                i += 2;
                continue;
            }
            if is(n, "(") {
                let close = group_end(body, i + 1);
                let inner = body[i + 2..close - 1].to_vec();
                let (sep, op, next) = repeat_tail(body, close);
                let bare = sep.is_none() && op != "?" && inner.len() == 2;
                out.push(Step::Repeat(steps_of(&inner, names), sep, slots_in(&inner, names), bare));
                i = next;
                continue;
            }
            let name = var_name(n);
            if let Some(slot) = names.iter().position(|n| *n == name) {
                let after = match body.get(i + 2) {
                    Some(t) if is(t, "::") => After::Colons,
                    Some(t) if is(t, "<") || is(t, "<<") || is(t, "<-") => After::Angle,
                    _ => After::Other,
                };
                out.push(Step::Var(slot, put(i), put(i + 1), after));
                i += 2;
                continue;
            }
        }
        out.push(Step::Put(put(i)));
        i += 1;
    }
    out
}

// `input` is what the variables' places are about, `blanks` where one of them was nothing at all. `bare`: this is what `$($x)*` repeats.
fn transcribe(steps: &Vec<Step>, vars: &mut Vars, from: &Origin, input: &Vec<Tok>, out: &mut Vec<Tok>, blanks: &mut Vec<usize>, bare: bool) {
    let own = |t: &Tok| {
        let mark = if from.marks.is_empty() { from.mark } else { from.marks.iter().find(|m| m.0 == t.mark).map(|m| m.1).unwrap_or(from.mark) };
        Tok { mark, line: from.line, col: from.col, ..t.clone() }
    };
    for step in steps {
        match step {
            Step::Put(t) => out.push(own(t)),
            Step::Crate(t) => out.push(Tok { text: format!("$crate#{}", from.krate), line: from.line, gap: true, ..t.clone() }),
            Step::Repeat(inner, sep, slots, bare) => {
                let mut many: Vec<(usize, Rc<Vec<Vars>>)> = Vec::new();
                for slot in slots {
                    if let Some(Bound::Many(r)) = vars.get(*slot) {
                        many.push((*slot, Rc::clone(r)));
                    }
                }
                let rounds = many.first().map_or(0, |(_, r)| r.len());
                if many.iter().any(|(_, r)| r.len() != rounds) {
                    die(from.line, "variables in one macro repetition repeat a different number of times");
                }
                for k in 0..rounds {
                    if let (Some(s), true) = (sep, k > 0) {
                        out.push(Tok { gap: true, ..s.clone() });
                    }
                    for (slot, r) in &many {
                        vars[*slot] = r[k].get(*slot).cloned().unwrap_or(Bound::Nothing);
                    }
                    transcribe(inner, vars, from, input, out, blanks, *bare);
                }
                for (slot, r) in many {
                    vars[slot] = Bound::Many(r);
                }
            }
            Step::Var(slot, dollar, name, after) => {
                let Some(Bound::One(part)) = vars.get(*slot) else {
                    out.push(own(dollar));
                    out.push(own(name));
                    continue;
                };
                // `$t::new()` is `<Vec<u8>>::new()`, and in `x as $t << 1` nothing can join the type.
                let whole = match part.whole {
                    Whole::Type if *after == After::Colons && part.end > part.from + 1 || part.whole == Whole::Type && *after == After::Angle => Some(("<", ">")),
                    Whole::Expr | Whole::Pat => Some(("(", ")")),
                    _ => None,
                };
                // A procedural macro gets to see every fragment as a group.
                let one = part.end > part.from && input[part.from].suffix == "~" && input[part.from].text == "(" && group_end(input, part.from) == part.end;
                let shown = dollar.suffix == EXACT && part.whole != Whole::Single && whole != Some(("(", ")")) && !one;
                if shown {
                    out.push(shown_only("(", from.line));
                }
                // (Another macro may have had it before, and put it in brackets.)
                let had = one && whole == Some(("(", ")"));
                let whole = whole.filter(|_| !had);
                if let Some((open, _)) = whole {
                    out.push(hidden(open, from.line));
                }
                let first = out.len();
                out.extend_from_slice(&input[part.from..part.end]);
                if part.end > part.from {
                    let last = out.len() - 1;
                    if !out[last].gap && out[last].past & (JOINT | HIDDEN) == 0 {
                        out[last].past |= if part.tight { JOINT } else { HIDDEN };
                    }
                    out[last].gap = out[last].gap || part.apart;
                    if part.echo.flat > 0 {
                        let at = first + part.echo.flat - part.from;
                        if is_hidden(&out[at]) && group_end(out, at) == out.len() {
                            out.pop();
                            out.remove(at);
                            out.last_mut().unwrap().gap = true;
                        }
                        out[at].whole = 0;
                    }
                    if part.echo.to > 0 {
                        let mut again = input[part.echo.from..part.echo.to].to_vec();
                        again[0].past %= KIND;
                        again[0].whole = 0;
                        let at = first + part.echo.from - part.from;
                        out[at].whole = 0;
                        out.splice(at..at, again);
                    }
                    let mut past = out[first].past % BLANK;
                    if part.marked {
                        let (had, len) = (out[first].whole, out.len() - first);
                        out[first].whole = len;
                        past = past / ENDS * ENDS + past % KIND;
                        if 0 < had && had < len {
                            out[first + had - 1].past += ENDS;
                            past += if had == 1 { ENDS } else { 0 };
                        }
                    }
                    out[first].past = past | part.given;
                    if whole.is_some() {
                        out[first - 1].past = part.given % ENDS / KIND * KIND;
                    }
                } else {
                    blanks.push(first);
                }
                if let Some((_, close)) = whole {
                    out.push(hidden(close, from.line));
                }
                if from.mixed && part.end > part.from && (part.apart || !bare) {
                    let (dollar, end) = (if from.marks.is_empty() { from.mark } else { own(dollar).mark }, out.len() - 1);
                    if whole.is_some() {
                        // The brackets stand for what is in them.
                        for (at, by) in [(first - 1, first), (end, end - 1)] {
                            out[at] = Tok { mark: out[by].mark, krate: out[by].krate, edition: as_var(&out[by], dollar, from, false), ..out[at].clone() };
                        }
                    } else {
                        out[first].edition = if part.given & GIVEN > 0 && part.apart { out[first].edition % 100 + 100 * dollar } else { as_var(&out[first], dollar, from, !part.apart) };
                        if end > first {
                            out[end].edition = as_var(&out[end], dollar, from, !part.apart);
                        }
                    }
                }
                if shown {
                    let n = out.len() - 1;
                    out[n].gap = out[n].gap && !part.tight;
                    out.push(shown_only(")", from.line));
                }
            }
        }
    }
}
