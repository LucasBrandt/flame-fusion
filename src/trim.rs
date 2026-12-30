// Leaves out what a program cannot reach of the runtime.
//
// The runtime is cut into pieces by its indentation: classes and modules, and inside those methods,
// constants and other statements. A piece stays if something that stays mentions its name, starting
// from the program. Names are all that counts, not whose method it is: Ruby decides that when it runs.
//
//   - `x.name`, a bare `name` that is no variable, and `:name` keep every method of that name in the
//     classes that stay. `Rust.name` keeps only the function of the module Rust, and nothing but that
//     and `:name` (or a bare `name` in there) does.
//   - `Name` keeps the class. Where only its instances are asked for (`is_a?(Name)`, `when Name`), or it
//     is on the way to something else (`Name::Other`), it stays without its methods, because then
//     nobody can have made one. A module always stays as if mentioned, and so does a class that makes
//     constants with const_set.
//   - Statements stay with the class or module they are in, and so do constants that a function of the
//     class makes (`Less = unit(:Less)`), whose order may matter. Other constants need a mention.
//   - Methods Ruby calls by itself stay with their class: HOOKS.
//
// `LocalKey.finish if defined?(LocalKey)` does not make the class stay: that line has thought of it.
//
// A name that a piece makes up while it runs (`:"as_#{type}"`) has to be in a comment in that piece,
// `# names: as_i8, as_u8`. dev/reach checks all of this against Ruby's own parser.
use std::collections::{HashMap, HashSet};
use crate::lexer::WORD;

// What Ruby's syntax and its own classes call without anybody saying so.
const HOOKS: &[&str] = &[
    "initialize", "initialize_copy", "initialize_dup", "initialize_clone", "inherited", "included", "extended", "prepended", "method_added",
    "singleton_method_added", "const_missing", "method_missing", "respond_to", "respond_to_missing", "hash", "eql", "equal", "each", "coerce", "succ",
    "to_s", "to_str", "to_ary", "to_a", "to_proc", "to_hash", "to_h", "to_i", "to_int", "to_f", "to_r", "to_c", "to_sym", "to_path", "to_io", "to_open", "to_enum",
    "inspect", "deconstruct", "deconstruct_keys", "call", "begin", "end", "size", "exception", "message", "detailed_message", "full_message", "backtrace",
    "backtrace_locations", "set_backtrace", "cause", "write", "flush", "freeze", "dup", "clone", "not", "marshal_dump", "marshal_load",
];

// Ruby's own classes, which are there whatever happens. What the runtime adds to one stays as if it had been mentioned.
const CORE: &[&str] = &[
    "Object", "BasicObject", "Kernel", "Module", "Class", "Comparable", "Enumerable", "Integer", "Float", "Numeric", "Rational", "String", "Symbol", "Array",
    "Hash", "Set", "Range", "Proc", "Method", "NilClass", "TrueClass", "FalseClass", "Exception", "StandardError", "Thread", "IO", "Rust", "Std",
];

// Between words. (Not all of what may be: anything else only makes for a word nobody has heard of.)
const APART: [char; 33] = [
    ' ', '\n', '.', ',', '(', ')', '[', ']', '{', '}', ':', ';', '"', '\'', '`', '=', '<', '>', '+', '-', '*', '/', '%', '&', '|', '^', '~', '!', '?', '#', '@', '$', '\\',
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Def,
    Const,
    Class,
    Module,
    Other,
}

// How much of a piece stays.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Stay {
    No,
    Shell,
    Whole,
}

pub struct Piece {
    pub kind: Kind,
    pub name: String, // "" if it needs none to stay
    pub path: String, // the classes and modules around it
    pub lead: usize,  // where the comments above it start
    pub from: usize,
    pub inside: usize, // where the first and the last line of a class or module end and start
    pub until: usize,
    pub to: usize,
    parent: usize,
    kids: Vec<usize>,
    opened: bool,
    stay: Stay,
}

fn line_at(text: &str, at: usize) -> &str {
    let rest = &text[at..];
    match rest.find('\n') {
        Some(n) => &rest[..n],
        None => rest,
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// The name at the start of this.
fn word_at(s: &str) -> &str {
    &s[..s.find(&APART).unwrap_or(s.len())]
}

// Does this line belong to what the line before it started, at the same indentation?
fn goes_on(line: &str) -> bool {
    // Most lines begin with something else, and that is quick to see.
    let first = line.as_bytes().first().copied().unwrap_or(0);
    b"}])".contains(&first) || b"ewirR".contains(&first) && ["end", "else", "elsif", "when", "in", "rescue", "ensure", "RUBY"].contains(&word_at(line))
}

// `Less = unit(:Less)`: a constant that a function of the class itself makes, which may count them.
fn made_here(line: &str) -> bool {
    line[line.find(" = ").unwrap() + 3..].starts_with(|c: char| c.is_ascii_lowercase())
}

pub struct Trimmer<'a> {
    text: &'a str,
    lines: Vec<&'a str>,
    starts: Vec<usize>, // where they are
    pub pieces: Vec<Piece>,
    known: HashSet<String>,
    waiting: HashMap<String, Vec<(usize, Stay)>>,
    todo: Vec<(usize, Stay)>,
}

impl<'a> Trimmer<'a> {
    pub fn new(text: &'a str) -> Trimmer<'a> {
        let whole = Piece {
            kind: Kind::Module, name: String::new(), path: String::new(), lead: 0, from: 0, inside: 0, until: text.len(), to: text.len(), parent: 0, kids: Vec::new(), opened: false,
            stay: Stay::Whole,
        };
        let lines: Vec<&str> = text.split('\n').collect();
        let mut starts = Vec::with_capacity(lines.len() + 1);
        let mut at = 0;
        for l in &lines {
            starts.push(at);
            at += l.len() + 1;
        }
        starts.push(at);
        Trimmer { text, lines, starts, pieces: vec![whole], known: HashSet::new(), waiting: HashMap::new(), todo: Vec::new() }
    }

    // Finds the pieces inside a class or module.
    pub fn open(&mut self, id: usize) -> Vec<usize> {
        if self.pieces[id].opened {
            return self.pieces[id].kids.clone();
        }
        let text = self.text;
        let (mut at, end) = (self.pieces[id].inside, self.pieces[id].until);
        let depth = if id == 0 { 0 } else { self.pieces[id].path.matches('/').count() + 1 };
        let pad = "  ".repeat(depth);
        let deeper = format!("{}  ", pad);
        let path = if id == 0 { String::new() } else { format!("{}{}/", self.pieces[id].path, self.pieces[id].name) };
        let whose = self.pieces[id].kind;
        let mut kids = Vec::new();
        let mut lead = at;
        // Line by line, and past what is inside a class.
        let mut n = self.starts.partition_point(|s| *s < at);
        while at < end {
            let line = self.lines[n];
            n += 1;
            let next = at + line.len() + 1;
            let head = line.trim_start();
            if head.is_empty() || head.starts_with('#') {
                at = next;
                continue;
            }
            let head = &line[pad.len()..];
            let bare = head.trim_start_matches("private ").trim_start_matches("protected ");
            let boxed = (head.starts_with("class ") || head.starts_with("module ")) && !head.ends_with("; end");
            let mut to = next;
            let mut until = next;
            if boxed {
                until = at + text[at..].find(&format!("\n{}end\n", pad)).map(|k| k + 1).unwrap_or(text.len() - at - pad.len() - 3);
                to = (until + pad.len() + 4).min(text.len());
                n = self.starts.partition_point(|s| *s < to);
            } else {
                // It goes on as long as lines are further in, or close something.
                let mut k = next;
                while k < end {
                    let l = self.lines[n];
                    let more = l.starts_with(&deeper) || (l.starts_with(&pad) && goes_on(&l[pad.len()..]));
                    if more {
                        to = k + l.len() + 1;
                    } else if !l.is_empty() {
                        break;
                    }
                    n += 1;
                    k += l.len() + 1;
                }
                to = to.min(text.len());
            }
            let (kind, name) = if head.starts_with("class ") || head.starts_with("module ") {
                let name = head[head.find(' ').unwrap() + 1..].trim_start_matches("<< ").trim_start_matches("::");
                let name = name[..name.find([' ', ';', '\n']).unwrap_or(name.len())].rsplit("::").next().unwrap();
                (if head.starts_with("class ") { Kind::Class } else { Kind::Module }, name)
            } else if bare.starts_with("def ") {
                (Kind::Def, word_at(bare[4..].trim_start_matches("self.")))
            } else if head.starts_with("alias ") {
                (Kind::Def, word_at(&head[6..]))
            } else if head.starts_with(|c: char| c.is_ascii_uppercase()) {
                let place = &head[..head.find(' ').unwrap_or(0)];
                let last = place.rsplit("::").next().unwrap();
                if head[place.len()..].starts_with(" = ") && word_at(last) == last { (Kind::Const, last) } else { (Kind::Other, "") }
            } else {
                (Kind::Other, "")
            };
            // Functions of the module Rust are apart from everybody's methods.
            let of_rust = path == "Rust/self/" || (path == "Rust/" && bare.starts_with("def self."));
            let name = if kind == Kind::Def && of_rust && !name.is_empty() {
                format!("Rust.{}", name)
            } else if kind == Kind::Def && HOOKS.contains(&name) || kind == Kind::Const && whose == Kind::Class && made_here(head) {
                String::new()
            } else {
                name.to_string()
            };
            kids.push(self.pieces.len());
            self.pieces.push(Piece {
                kind, name, path: path.clone(), lead, from: at, inside: if boxed { next } else { to }, until: if boxed { until } else { to }, to, parent: id, kids: Vec::new(), opened: !boxed,
                stay: Stay::No,
            });
            lead = to;
            at = self.starts[n].max(to);
        }
        self.pieces[id].opened = true;
        self.pieces[id].kids = kids.clone();
        kids
    }

    // Everything this piece says itself, in the way it is looked for.
    pub fn mentions(&self, id: usize) -> HashSet<String> {
        let p = &self.pieces[id];
        let mut out = HashSet::new();
        match p.kind {
            // What it is called is no reason to keep it.
            Kind::Class | Kind::Module => {
                let head = line_at(self.text, p.from);
                if let Some(k) = head.find(" < ") {
                    Scan::over(&head[k + 3..], false).run(&mut out);
                }
            }
            _ => {
                // A module may be mixed into anything, and that includes Rust.
                let of_rust = p.path == "Rust/self/" || self.pieces[p.parent].kind == Kind::Module;
                Scan::over(&self.text[p.from..p.to], of_rust).run(&mut out);
            }
        }
        out
    }

    fn want(&mut self, id: usize, stay: Stay) {
        if self.pieces[id].stay < stay {
            self.pieces[id].stay = stay;
            self.todo.push((id, stay));
        }
    }

    fn await_name(&mut self, name: String, id: usize, stay: Stay) {
        if id != 0 && self.pieces[id].path.is_empty() && self.pieces[id].kind != Kind::Def && !name.contains("::") {
            let last = name.rfind(' ').map(|k| k + 1).unwrap_or(0);
            self.await_name(format!("{}::{}", &name[..last], &name[last..]), id, stay);
        }
        if self.known.contains(&name) {
            self.want(id, stay);
        } else {
            self.waiting.entry(name).or_insert_with(Vec::new).push((id, stay));
        }
    }

    fn know(&mut self, words: HashSet<String>) {
        for w in words {
            if self.known.contains(&w) {
                continue;
            }
            for (id, stay) in self.waiting.remove(&w).unwrap_or_default() {
                self.want(id, stay);
            }
            self.known.insert(w);
        }
    }

    // Works out what stays for a program that mentions these.
    fn settle(&mut self, words: HashSet<String>) {
        self.know(words);
        self.todo.push((0, Stay::Whole));
        while let Some((id, stay)) = self.todo.pop() {
            let mut words = if id == 0 { HashSet::new() } else { self.mentions(id) };
            if stay == Stay::Shell {
                words = words.into_iter().map(|w| if w.starts_with("? ") { w } else { format!("? {}", w) }).collect();
            }
            let is_class = self.pieces[id].kind == Kind::Class;
            if stay == Stay::Whole && (is_class || self.pieces[id].kind == Kind::Module) {
                // It may be opened again elsewhere.
                words.insert(self.pieces[id].name.clone());
            }
            self.know(words);
            // A constant or a class in here is no use without what is around it.
            let parent = self.pieces[id].parent;
            self.want(parent, if self.pieces[id].kind == Kind::Const && self.pieces[parent].kind == Kind::Class { Stay::Whole } else { Stay::Shell });
            for k in self.open(id) {
                let kid = &self.pieces[k];
                let (kind, name, kid_at) = (kid.kind, kid.name.clone(), (kid.from, kid.to));
                match kind {
                    Kind::Class | Kind::Module => {
                        let always = CORE.contains(&name.as_str()) || name == "self";
                        if always && (stay == Stay::Whole || !is_class) {
                            self.want(k, Stay::Whole);
                        } else if name != "self" {
                            let shell = if kind == Kind::Module || self.text[kid_at.0..kid_at.1].contains("const_set") { Stay::Whole } else { Stay::Shell };
                            self.await_name(name.clone(), k, Stay::Whole);
                            self.await_name(format!("? {}", name), k, shell);
                        }
                    }
                    Kind::Const if stay == Stay::Shell || !name.is_empty() => {
                        let name = if name.is_empty() { word_at(&self.text[kid.from..].trim_start()).to_string() } else { name };
                        self.await_name(format!("? {}", name), k, Stay::Whole);
                        self.await_name(name, k, Stay::Whole);
                    }
                    _ if stay == Stay::Shell => {}
                    _ if name.is_empty() => self.want(k, Stay::Whole),
                    _ => {
                        if self.pieces[id].kind == Kind::Module && !name.starts_with("Rust.") {
                            self.await_name(format!("Rust.{}", name), k, Stay::Whole);
                        }
                        self.await_name(name, k, Stay::Whole);
                    }
                }
            }
        }
    }

    fn write(&self, id: usize, out: &mut String) {
        let mut heading = "";
        let mut first = true;
        for k in &self.pieces[id].kids {
            let p = &self.pieces[*k];
            let lead = &self.text[p.lead..p.from];
            // `# ---- numbers ----` is about everything that follows.
            if let Some(i) = lead.find("# ---- ") {
                heading = &lead[lead[..i].rfind('\n').map(|k| k + 1).unwrap_or(0)..];
                heading = &heading[..heading.find('\n').map(|k| k + 1).unwrap_or(heading.len())];
            }
            if p.stay == Stay::No {
                continue;
            }
            if !heading.is_empty() && !lead.contains(heading) {
                out.push_str(if first { "" } else { "\n" });
                out.push_str(heading);
                out.push('\n');
                out.push_str(lead.trim_start_matches('\n'));
            } else {
                out.push_str(if first { lead.trim_start_matches('\n') } else { lead });
            }
            heading = "";
            first = false;
            if p.opened && p.inside < p.until || !p.kids.is_empty() {
                out.push_str(&self.text[p.from..p.inside]);
                self.write(*k, out);
                out.push_str(&self.text[p.until..p.to]);
            } else {
                out.push_str(&self.text[p.from..p.to]);
            }
        }
    }
}

// Reads Ruby just well enough to tell names from variables, text and comments.
struct Scan<'a> {
    s: &'a str,
    bytes: &'a [u8],
    at: usize,
    of_rust: bool, // might `self` be the module Rust?
    params: bool, // in the `(..)` after a method's own name
    asks: bool, // among classes that something is only compared with
    names: Vec<(&'a str, char)>, // bare names, to go through once the variables are known, and what follows
    vars: HashSet<&'a str>,
    asked: Vec<&'a str>, // `defined?(Name)`, in this line
    classes: Vec<(&'a str, bool)>, // mentioned in this line, and whether only to compare with
}

impl<'a> Scan<'a> {
    fn over(s: &'a str, of_rust: bool) -> Scan<'a> {
        Scan { s, bytes: s.as_bytes(), at: 0, of_rust, params: false, asks: false, names: Vec::new(), vars: HashSet::new(), asked: Vec::new(), classes: Vec::new() }
    }

    fn peek(&self, n: usize) -> u8 {
        let at = self.at + n;
        if at < self.bytes.len() { self.bytes[at] } else { b'\n' }
    }

    fn run(mut self, out: &mut HashSet<String>) {
        self.code(b'\0', out);
        self.end_line(out);
        for (name, after) in &self.names {
            if after != &'(' && self.vars.contains(name) {
                continue;
            }
            out.insert(name.to_string());
            if self.of_rust {
                out.insert(format!("Rust.{}", name));
            }
        }
    }

    // Code, up to the bracket that closes what is around it.
    fn code(&mut self, close: u8, out: &mut HashSet<String>) {
        let mut heredoc: Option<&'a str> = None;
        let around = std::mem::replace(&mut self.asks, false);
        let mut operand = true; // could a value start here?
        let mut list: Vec<&'a str> = Vec::new(); // `a, b` so far, which `=` makes variables
        let mut depth = 0;
        let mut outside = 0; // the depth around a method's parameters
        while self.at < self.bytes.len() {
            let c = self.bytes[self.at];
            if c == close && depth == 0 {
                self.at += 1;
                self.asks = around;
                return;
            }
            // Words first, being the most of it; then what is always the same, which is one look into a table.
            if c >= 128 || WORD[c as usize] {
                if !self.params {
                    outside = depth;
                }
                operand = self.word(&mut list, self.params && depth > outside, out);
                continue;
            }
            match c {
                b' ' => {
                    self.at += 1;
                    continue;
                }
                b'.' => {
                    list.clear();
                    self.asks = false;
                    operand = true;
                    self.at += 1;
                    continue;
                }
                b',' => {
                    operand = true;
                    self.at += 1;
                    continue;
                }
                b'(' | b'[' | b'{' => {
                    depth += 1;
                    list.clear();
                    self.asks = self.asks && c == b'(';
                    operand = true;
                    self.at += 1;
                    continue;
                }
                b')' | b']' | b'}' => {
                    depth -= 1;
                    self.params = self.params && depth > outside;
                    if c != b')' {
                        list.clear();
                    }
                    self.asks = false;
                    operand = false;
                    self.at += 1;
                    continue;
                }
                _ => {}
            }
            match c {
                b'\n' => {
                    self.at += 1;
                    self.end_line(out);
                    if let Some(tag) = heredoc {
                        heredoc = None;
                        // Code to be evaluated: any word may matter.
                        let end = self.s[self.at..].find(&format!("{}\n", tag)).map(|k| self.at + k).unwrap_or(self.s.len());
                        for w in self.s[self.at..end].split(&APART) {
                            self.both(w, out);
                        }
                        self.at = (end + tag.len()).min(self.s.len());
                    }
                    list.clear();
                    self.asks = false;
                    operand = true;
                }
                b'#' => {
                    let line = line_at(self.s, self.at);
                    if let Some(k) = line.find("# names:") {
                        for w in line[k + 8..].split([',', ' ']) {
                            self.both(w.trim_end_matches(['?', '!', '=']), out);
                        }
                    }
                    self.at += line.len();
                }
                b'"' | b'`' => {
                    self.at += 1;
                    self.text(c, out);
                    operand = false;
                }
                b'\'' => {
                    self.at += 1;
                    self.plain_text(b'\'');
                    operand = false;
                }
                b'/' if operand || (self.at > 0 && self.bytes[self.at - 1] == b' ' && self.peek(1) != b' ' && self.peek(1) != b'=') => {
                    self.at += 1;
                    self.text(b'/', out);
                    operand = false;
                }
                b'?' if operand && self.peek(1) > b' ' && !is_word_byte(self.peek(2)) => {
                    self.at += 2;
                    operand = false;
                }
                b'%' if operand && b"wWiI".contains(&self.peek(1)) => {
                    let open = self.peek(2);
                    let end = if open == b'[' { ']' } else if open == b'(' { ')' } else if open == b'{' { '}' } else { open as char };
                    let from = self.at + 3;
                    let to = self.s[from..].find(end).map(|k| from + k).unwrap_or(self.s.len());
                    for w in self.s[from..to].split([' ', '\n']) {
                        self.both(w.trim_end_matches(['?', '!', '=']), out);
                    }
                    self.at = to + 1;
                    operand = false;
                }
                b'<' if self.s[self.at..].starts_with("<<~") => {
                    heredoc = Some(word_at(&self.s[self.at + 3..]));
                    self.at += 3 + heredoc.unwrap().len();
                    operand = false;
                }
                b'@' | b'$' => {
                    self.at += 1;
                    while self.peek(0) == b'@' {
                        self.at += 1;
                    }
                    let rest = &self.s[self.at..];
                    self.at += rest.find(&APART).unwrap_or(rest.len()).max(1);
                    operand = false;
                }
                b':' if self.peek(1) == b':' => {
                    self.at += 2;
                    operand = true;
                }
                b':' if self.peek(1) == b'"' => {
                    self.at += 2;
                    let from = self.at;
                    self.text(b'"', out);
                    self.both(&self.s[from..self.at - 1].trim_end_matches(['?', '!', '=']), out);
                    operand = false;
                }
                b':' if is_word_byte(self.peek(1)) && !self.peek(1).is_ascii_digit() => {
                    self.at += 1;
                    let w = word_at(&self.s[self.at..]);
                    self.both(w, out);
                    self.at += w.len();
                    self.suffix();
                    operand = false;
                }
                b'|' if self.at > 0 && (self.before(" {") || self.before("do") || self.before("(") || self.before("{")) => {
                    // The parameters of a block.
                    let end = self.s[self.at + 1..].find('|').map(|k| self.at + 1 + k).unwrap_or(self.at);
                    for w in self.s[self.at + 1..end].split(&APART) {
                        self.vars.insert(w);
                    }
                    self.at = end + 1;
                    operand = true;
                }
                _ => {
                    let next = self.peek(1);
                    let compares = c == b'=' && (next == b'=' || next == b'~' || next == b'>') || c == b'=' && self.at > 0 && b"=<>!".contains(&self.bytes[self.at - 1]) && !self.follows(self.at, "<<") && !self.follows(self.at, ">>");
                    if c == b'=' && !compares {
                        // `a, b = ..`, `a ||= ..`
                        for w in list.drain(..) {
                            self.vars.insert(w);
                        }
                    }
                    if !b"*+-|&/<>=%".contains(&c) {
                        list.clear();
                    }
                    self.asks = self.asks && c == b'|';
                    operand = true;
                    self.at += 1;
                    if c == b'=' && next == b'=' || c == b'=' && next == b'>' || c == b'=' && next == b'~' {
                        self.at += 1;
                    }
                }
            }
        }
    }

    // A name, a keyword or a number. Says whether an operand may follow.
    fn word(&mut self, list: &mut Vec<&'a str>, param: bool, out: &mut HashSet<String>) -> bool {
        let s = self.s;
        let from = self.at;
        let w = word_at(&s[from..]);
        self.at += w.len();
        let called = from > 0 && self.bytes[from - 1] == b'.' && !(from > 1 && self.bytes[from - 2] == b'.');
        let suffixed = self.suffix();
        let after = self.peek(0);
        if w.as_bytes()[0].is_ascii_digit() {
            return false;
        }
        if called {
            let rust = self.follows(from - 1, "Rust");
            if rust || self.of_rust && self.follows(from - 1, "self") {
                out.insert(format!("Rust.{}", w));
            }
            if !rust {
                out.insert(w.to_string());
            }
            self.asks = after == b'(' && ["is_a", "kind_of", "instance_of"].contains(&w);
            list.clear();
            return self.argument();
        }
        if w.as_bytes()[0].is_ascii_uppercase() {
            let inside = self.follows(from, "::");
            if from > 1 && !inside {
                list.clear();
            }
            // `::Struct` is not Rust::Struct.
            let w = if inside && !s[..from - 2].ends_with(|c: char| is_word_char(c) || c == ')') { &s[from - 2..from + w.len()] } else { w };
            // `Name::Other`, `Name === x`
            let passing = after == b':' && self.peek(1) == b':' && self.peek(2) != b' ';
            let only = passing || self.asks || after == b' ' && s[self.at..].starts_with(" === ");
            if after == b':' && !passing && self.peek(1) != b':' {
                return true; // a label
            }
            if self.follows(from, "defined?(") {
                self.asked.push(w);
            } else {
                self.classes.push((w, only));
            }
            return false;
        }
        if after == b':' && self.peek(1) != b':' && !self.follows(from, "? ") {
            // `name: value`, or `name:` for `name: name`
            self.at += 1;
            if param {
                self.vars.insert(w);
            } else if b",)}\n".contains(&self.peek(0)) || self.peek(0) == b' ' && b"}|".contains(&self.peek(1)) {
                self.names.push((w, ' '));
            }
            return true;
        }
        match w {
            "when" | "rescue" | "in" => {
                self.asks = true;
                return true;
            }
            "def" => {
                // The method's own name.
                let head = s[self.at..].trim_start().trim_start_matches("self.");
                let n = head.find(['(', ' ', '\n', ';']).unwrap_or(head.len());
                self.at = s.len() - head.len() + n;
                self.params = self.peek(0) == b'(';
                return true;
            }
            "alias" => {
                // The new name, which this gives.
                let head = s[self.at..].trim_start();
                self.at = s.len() - head.len() + head.find(' ').unwrap_or(0);
                return true;
            }
            "if" | "unless" | "while" | "until" | "and" | "or" | "not" | "return" | "then" | "else" | "elsif" | "do" | "yield" | "case" | "puts" | "raise" => {
                if ["yield", "puts", "raise"].contains(&w) {
                    self.names.push((w, '('));
                }
                self.asks = false;
                list.clear();
                return true;
            }
            "self" | "nil" | "true" | "false" | "end" | "super" | "begin" | "ensure" | "class" | "module" | "private" | "defined" => return w == "begin",
            _ => {}
        }
        if param && b",)= ".contains(&after) {
            self.vars.insert(w);
            return after == b' ';
        }
        list.push(w);
        self.names.push((w, if suffixed || after == b'(' { '(' } else { after as char }));
        self.argument()
    }

    // `name x`, and not `name / x`?
    fn argument(&self) -> bool {
        self.peek(0) == b' ' && !b"=+-*/<>?%&|".contains(&self.peek(1))
    }

    fn end_line(&mut self, out: &mut HashSet<String>) {
        for (name, only) in std::mem::take(&mut self.classes) {
            if !self.asked.contains(&name) {
                out.insert(if only { format!("? {}", name) } else { name.to_string() });
            }
        }
        self.asked.clear();
    }

    // Past the `?` or `!` that a method's name may end in.
    fn suffix(&mut self) -> bool {
        let c = self.peek(0);
        let found = (c == b'?' || c == b'!') && self.peek(1) != b'=' && !(c == b'?' && self.peek(1) == b'"');
        if found {
            self.at += 1;
        }
        found
    }

    fn before(&self, what: &str) -> bool {
        self.follows(self.at, what) || self.at > 0 && self.bytes[self.at - 1] == b' ' && self.follows(self.at - 1, what)
    }

    // Is this what stands right before `at`? (The runtime is all ASCII, which dev/reach checks: any place in it can be cut.)
    fn follows(&self, at: usize, what: &str) -> bool {
        at >= what.len() && &self.s[at - what.len()..at] == what
    }

    // A name that may be meant either way.
    fn both(&self, w: &str, out: &mut HashSet<String>) {
        if w.starts_with(|c: char| is_word_char(c)) {
            out.insert(w.to_string());
            out.insert(format!("Rust.{}", w));
        }
    }

    fn plain_text(&mut self, close: u8) {
        while self.at < self.bytes.len() && self.bytes[self.at] != close {
            self.at += if self.bytes[self.at] == b'\\' { 2 } else { 1 };
        }
        self.at += 1;
    }

    // Text up to `close`, and the code in it.
    fn text(&mut self, close: u8, out: &mut HashSet<String>) {
        let mut set = false; // in the `[..]` of a regular expression
        while self.at < self.bytes.len() {
            let c = self.bytes[self.at];
            if c == b'\\' {
                self.at += 2;
            } else if c == close && !set {
                break;
            } else if c == b'#' && self.peek(1) == b'{' {
                self.at += 2;
                self.code(b'}', out);
            } else {
                if close == b'/' {
                    set = c == b'[' || set && c != b']';
                }
                self.at += 1;
            }
        }
        self.at += 1;
    }
}

fn is_word_byte(b: u8) -> bool {
    b >= 128 || WORD[b as usize]
}

// Every word in the program counts, wherever it is.
fn words_of(body: &str) -> HashSet<String> {
    // `Rust.name` as one word: \u{1} keeps it together.
    let marked = body.replace("Rust.", "\u{1}");
    let once: HashSet<&str> = marked.split(&APART).collect(); // most words come up again and again
    let mut out: HashSet<String> = once.into_iter().map(|w| if w.starts_with('\u{1}') { format!("Rust.{}", &w[1..]) } else { w.to_string() }).collect();
    for rest in body.split(':').skip(1) {
        let w = word_at(rest);
        if !w.is_empty() {
            out.insert(format!("Rust.{}", w));
        }
    }
    out
}

pub fn trim(runtime: &str, body: &str) -> String {
    let runtime = format!("{}\n", runtime.trim_end());
    let mut t = Trimmer::new(&runtime);
    t.settle(words_of(body));
    let mut out = String::new();
    t.write(0, &mut out);
    out.trim_end().to_string()
}

// For dev/reach: every piece, and what it mentions.
pub fn audit(runtime: &str) {
    let runtime = format!("{}\n", runtime.trim_end());
    let mut t = Trimmer::new(&runtime);
    let starts: Vec<usize> = runtime.match_indices('\n').map(|(i, _)| i).collect();
    let line = |at: usize| starts.partition_point(|s| *s < at) + 1;
    let mut todo = vec![0];
    while let Some(id) = todo.pop() {
        for k in t.open(id) {
            todo.push(k);
            let p = &t.pieces[k];
            let mut words: Vec<String> = t.mentions(k).into_iter().collect();
            words.sort();
            println!("{}\t{}\t{:?}\t{}\t{}\t{}", p.path, p.name, p.kind, line(p.from), line(p.to) - 1, words.join(","));
        }
    }
}

pub fn audit_lists() {
    println!("{}", HOOKS.join(" "));
    println!("{}", CORE.join(" "));
}
