// Procedural macros. A macro crate is compiled to a Ruby program of its own beforehand (whose main is
// `proc_macro::serve`, in src/std/proc_macro.rs). The first time one of its macros is used that
// program is started, and it stays around to answer every later call.
//
// Both sides speak lines of text. Every token sent to a macro gets a number, in the order they are
// sent; tokens that come back say which one they were, or stand where. So nothing about files, lines
// or hygiene has to cross, and a stream that comes back untouched is just two numbers.
//
//   env NAME VALUE        to the macro: the environment of the crate being compiled
//   call N BASE           run export N on the tokens that follow, numbered from BASE, each stream
//                         closed by a bracket
//   done ... end          from the macro: what it made
//   panic MESSAGE
//   print ... end         questions it may ask first: these tokens as text;
//   lex TEXT              tokens for this text; is this one literal?
//   literal TEXT
//   span N WHOLE          where is this token, and what does it say?
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::ast::{die, file_of, file_path, line_in_file};
use crate::lexer::{lex, lex_docs, lex_for, raw_name, Tok, BLANK, HIDDEN, JOINT, T, JOINED};
use crate::macros::{hidden, is_hidden, joins, punct, settled, shown_only, unwrap_lone, EXACT};
use crate::modules::group_end;
use crate::tokens::tokens_text;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ProcKind {
    Bang,
    Attribute,
    Derive,
}

// One macro of a compiled macro crate.
#[derive(Clone, Debug)]
pub struct Export {
    pub kind: ProcKind,
    pub name: String,
    pub function: String,
    pub helpers: Vec<String>, // the attributes a derive macro reads
}

const HEADER: &str = "# procedural macros:";

// The line that tells a program using these macros what there is.
pub fn header(exports: &Vec<Export>) -> String {
    let mut out = HEADER.to_string();
    for e in exports {
        let kind = match e.kind {
            ProcKind::Bang => "bang",
            ProcKind::Attribute => "attribute",
            ProcKind::Derive => "derive",
        };
        out.push_str(&format!(" {}:{}:{}", kind, e.name, e.helpers.join(",")));
    }
    out
}

pub fn read_header(path: &str) -> Vec<Export> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let Some(line) = text.lines().find(|l| l.starts_with(HEADER)) else {
        die(0, &format!("{} is not a compiled macro crate", path));
    };
    let mut out = Vec::new();
    for word in line[HEADER.len()..].split_whitespace() {
        let parts: Vec<&str> = word.split(':').collect();
        let kind = match parts[0] {
            "bang" => ProcKind::Bang,
            "attribute" => ProcKind::Attribute,
            _ => ProcKind::Derive,
        };
        let helpers = parts[2].split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
        out.push(Export { kind, name: parts[1].to_string(), function: String::new(), helpers });
    }
    out
}

// The main function of a macro crate.
pub fn main_of(exports: &Vec<Export>) -> String {
    let list: Vec<String> = exports.iter().map(|e| format!("::proc_macro::Export::{:?}({})", e.kind, e.function)).collect();
    format!("fn serve_macros() {{ ::proc_macro::serve(vec![{}]) }}", list.join(", "))
}

struct Server {
    krate: usize,
    _child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
    env_of: usize, // the crate whose environment it has
}

struct Made {
    asked: String,
    answer: Vec<Tok>,
}

#[derive(Default)]
pub struct Bridge {
    servers: Vec<Server>,
    table: Vec<Tok>, // by number, the first two being the call itself
    made: Vec<Made>, // so far, in case the compiler starts over: a macro runs once
    next: usize,
}

pub struct Call<'a> {
    pub krate: usize,
    pub program: &'a str,
    pub index: usize,
    pub kind: ProcKind,
    pub at: Tok, // the macro's name, where it is used
    pub mark: usize, // for names only the macro itself can see
    pub user: usize, // the crate that uses it
    pub edition: usize, // of the crate that has it
    pub env: &'a HashMap<String, String>,
}

fn is(t: &Tok, s: &str) -> bool {
    t.kind == T::Punct && t.text == s
}

fn one_line(text: &str) -> String {
    text.replace("\n", "\r")
}

fn bracket(t: &Tok) -> bool {
    t.kind == T::Punct && ["(", ")", "[", "]", "{", "}"].contains(&t.text.as_str())
}

// How rustc writes down the text of a doc comment for a macro.
fn doc_text(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        out.extend(c.escape_debug());
    }
    out.push('"');
    out
}

fn literal_text(t: &Tok) -> String {
    if t.kind == T::Str && t.suffix == "///" {
        doc_text(&t.text)
    } else if !t.raw.is_empty() {
        t.raw.clone()
    } else {
        format!("{}{}", t.text, t.suffix)
    }
}

// Doc comments are shown as such, as long as the macro has not taken them apart.
fn with_comments(toks: Vec<Tok>) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let mut t = toks[i].clone();
        let at = if toks.get(i + 1).is_some_and(|x| is(x, "!")) { i + 5 } else { i + 4 }; // `# ! [ doc = r" x" ]`
        let text = if is(&t, "#") && !t.raw.is_empty() { toks.get(at).filter(|s| s.kind == T::Str && s.suffix == "///") } else { None };
        if let Some(s) = text {
            t.text = format!("{}{}{}", t.raw, s.text, if t.raw.starts_with("/*") { "*/" } else { "" });
            t.suffix = String::new();
            t.gap = true;
            i = at + 1;
        } else if t.kind == T::Str && t.suffix == "///" {
            t.raw = doc_text(&t.text);
        }
        out.push(t);
        i += 1;
    }
    out
}

fn is_literal(t: &Tok) -> bool {
    [T::Int, T::Float, T::Str, T::Char].contains(&t.kind)
}

// Where the token starts and ends, if it is on one line.
fn describe(first: &Tok, last: &Tok) -> String {
    let (from, to) = (line_in_file(first.line), line_in_file(last.line));
    let file = file_of(first.line);
    let written = std::fs::read_to_string(file_path(first.line)).unwrap_or_default();
    let lines: Vec<&str> = written.lines().collect();
    let width = if last.kind == T::Life { last.text.chars().count() + 1 } else if is_literal(last) { literal_text(last).chars().count() } else { last.text.chars().count() };
    let end = last.col + width;
    let mut text = String::new();
    for n in from..=to {
        if n == 0 || n > lines.len() {
            break;
        }
        let start = if n == from { first.col.max(1) - 1 } else { 0 };
        let stop = if n == to { end.max(1) - 1 } else { usize::MAX };
        if n > from {
            text.push('\r');
        }
        text.extend(lines[n - 1].chars().skip(start).take(stop - start.min(stop)));
    }
    format!("{}\t{}\t{}\t{}\t{}\t{}", from, first.col, to, end, file, text)
}

// Text a macro made up, as tokens that stand where the macro was called, or what is wrong with it.
fn lexed(text: &str, at: &Tok) -> Result<Vec<Tok>, String> {
    let mut depth = Vec::new();
    let mut toks = lex_docs(text, at.krate, at.line, at.edition % 100 < 21);
    toks.pop();
    for t in toks.iter_mut() {
        t.line = at.line;
        t.edition = at.edition;
        t.col = at.col;
        t.mark = at.mark;
        if t.kind == T::Punct {
            match t.text.as_str() {
                "(" => depth.push(")"),
                "[" => depth.push("]"),
                "{" => depth.push("}"),
                ")" | "]" | "}" => match depth.pop() {
                    Some(open) if open == t.text => {}
                    Some(_) => return Err(format!("mismatched closing delimiter: `{}`", t.text)),
                    None => return Err(format!("unexpected closing delimiter: `{}`", t.text)),
                },
                _ => {}
            }
        }
    }
    if depth.is_empty() { Ok(toks) } else { Err("this file contains an unclosed delimiter".to_string()) }
}

// What rustc has against this as a literal; "" if nothing.
fn no_literal(text: &str, at: &Tok) -> &'static str {
    let toks = lex_for(text, at.krate, at.line, false, at.edition % 100 < 21);
    let minus = is(&toks[0], "-");
    let lit = &toks[minus as usize];
    if !is_literal(lit) {
        return "not a literal";
    }
    if text.starts_with(char::is_whitespace) || text.starts_with("/*") || lit.gap || toks.len() != minus as usize + 2 || text.ends_with(char::is_whitespace) {
        return "comment or whitespace around literal";
    }
    if minus && toks[0].gap {
        return "comment or whitespace after minus";
    }
    if minus && ![T::Int, T::Float].contains(&lit.kind) {
        return "non-numeric literal may not be negated";
    }
    ""
}

impl Bridge {
    // The compiler starts over: hand out what the macros already made.
    pub fn rewind(&mut self) {
        self.next = 0;
    }

    pub fn call(&mut self, c: Call, args: Option<Vec<Tok>>, input: Vec<Tok>) -> Vec<Tok> {
        let mut asked = format!("{} {} {}\n", c.krate, c.index, c.at.line);
        for t in args.iter().flatten().chain(input.iter()) {
            asked.push_str(&t.text);
            asked.push(' ');
        }
        if self.next < self.made.len() {
            if self.made[self.next].asked == asked {
                self.next += 1;
                return self.made[self.next - 1].answer.clone();
            }
            self.made.truncate(self.next);
        }
        let answer = self.ask(&c, args, input);
        self.made.push(Made { asked, answer: answer.clone() });
        self.next += 1;
        answer
    }

    // The process that serves this macro crate, by its place in the list.
    fn start(&mut self, c: &Call) -> usize {
        if let Some(i) = self.servers.iter().position(|s| s.krate == c.krate) {
            return i;
        }
        let ruby = std::env::var("FLAME_FUSION_RUBY").unwrap_or("ruby".to_string());
        let child = Command::new(&ruby).arg(c.program).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn();
        let mut child = match child {
            Ok(x) => x,
            Err(e) => die(c.at.line, &format!("cannot start `{}` to run a procedural macro: {}", ruby, e)),
        };
        let to = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        self.servers.push(Server { krate: c.krate, _child: child, to, from, env_of: usize::MAX });
        self.servers.len() - 1
    }

    fn ask(&mut self, c: &Call, args: Option<Vec<Tok>>, input: Vec<Tok>) -> Vec<Tok> {
        let i = self.start(c);
        self.table.resize(self.table.len().max(2), Tok::default());
        let at = Tok { edition: c.edition - 2000, ..c.at.clone() };
        let mut inside = at.clone();
        inside.mark = c.mark;
        self.table[0] = at.clone();
        self.table[1] = inside;
        let mut out = String::new();
        if self.servers[i].env_of != c.user {
            let mut names: Vec<&String> = c.env.keys().collect();
            names.sort();
            for n in names {
                out.push_str(&format!("env {} {}\n", n, one_line(&c.env[n])));
            }
        }
        out.push_str(&format!("call {} {}\n", c.index, self.table.len()));
        if let Some(a) = args {
            self.send(a, &mut out);
        }
        self.send(input, &mut out);
        let server = &mut self.servers[i];
        server.env_of = c.user;
        let mut said = server.to.write_all(out.as_bytes()).is_ok() && server.to.flush().is_ok();
        while said {
            let line = self.hear(i);
            let (word, rest) = line.split_once(' ').unwrap_or((line.as_str(), ""));
            let reply = match word {
                "done" => return self.receive(i, false).0,
                "panic" => {
                    let what = match c.kind {
                        ProcKind::Bang => "proc macro",
                        ProcKind::Attribute => "custom attribute",
                        ProcKind::Derive => "proc-macro derive",
                    };
                    let help = if rest.is_empty() { String::new() } else { format!(": {}", rest.replace("\r", "\n")) };
                    die(c.at.line, &format!("{} panicked{}", what, help));
                }
                "print" => {
                    let (toks, blanks) = self.receive(i, true);
                    one_line(&tokens_text(&with_comments(toks), blanks))
                }
                "lex" => match lexed(&rest.replace("\r", "\n"), &at) {
                    Ok(mut toks) => {
                        if let Some(last) = toks.last_mut() {
                            last.gap = true; // nothing came right behind it
                        }
                        let mut out = format!("{}\n", self.table.len());
                        self.send(toks, &mut out);
                        out.trim_end().to_string()
                    }
                    Err(why) => why,
                },
                "literal" => no_literal(&rest.replace("\r", "\n"), &at).to_string(),
                "span" => {
                    let (n, whole) = rest.split_once(' ').unwrap();
                    let first: usize = n.parse().unwrap();
                    let last = if whole == "1" { group_end(&self.table, first) - 1 } else { first };
                    describe(&self.table[first], &self.table[last])
                }
                _ => break,
            };
            let server = &mut self.servers[i];
            said = writeln!(server.to, "{}", reply).is_ok() && server.to.flush().is_ok();
        }
        die(c.at.line, "the procedural macro's process ended before it answered")
    }

    fn hear(&mut self, i: usize) -> String {
        let mut line = String::new();
        let server = &mut self.servers[i];
        if server.from.read_line(&mut line).is_err() {
            return String::new();
        }
        if line.ends_with('\n') {
            line.pop();
        }
        line
    }

    // Writes tokens down for the macro, and in the table.
    fn send(&mut self, toks: Vec<Tok>, out: &mut String) {
        for (i, t) in toks.iter().enumerate() {
            let next = toks.get(i + 1);
            match t.kind {
                T::Ident if t.text.starts_with("$crate#") => out.push_str("i$crate"),
                T::Ident => {
                    out.push('i');
                    out.push_str(if t.raw.is_empty() { &t.text } else { &t.raw });
                }
                T::Life => {
                    out.push('q');
                    out.push_str(&t.text);
                }
                T::Punct if is_hidden(t) => out.push(if ["(", "<"].contains(&t.text.as_str()) { '<' } else { '>' }),
                T::Punct if bracket(t) => out.push_str(&t.text),
                T::Punct => {
                    let inner = t.text == "#" && toks.get(i + 5).is_some_and(|s| s.kind == T::Str && s.suffix == "///"); // `//! x`
                    let joins = |n: &Tok| t.past & HIDDEN == 0 && (joins(n) || is_hidden(n) && n.text == ")");
                    let joint = !inner && (t.past & JOINT > 0 || !t.gap && next.is_some_and(joins));
                    // (`h` could have gone on, had there been something to go on with.)
                    out.push(if joint { 'P' } else if t.gap || inner { 'p' } else { 'h' });
                    out.push_str(&t.text);
                }
                _ => {
                    out.push('l');
                    out.push_str(&one_line(&literal_text(t)));
                }
            }
            out.push('\n');
        }
        out.push_str(")\n");
        self.table.extend(toks);
        self.table.push(punct(")", 0));
    }

    // Reads the tokens of an answer or a question, up to `end`, and how many empty `$v:vis` are behind them. Only what is
    // printed shows groups without brackets that the macro itself left empty: a parser does not see them.
    fn receive(&mut self, i: usize, print: bool) -> (Vec<Tok>, usize) {
        let krate = self.servers[i].krate;
        let mut out: Vec<Tok> = Vec::new();
        let mut joint = false; // could the last token go on?
        let mut blanks = 0;
        loop {
            let line = self.hear(i);
            if line == "end" || line.is_empty() {
                return (out, blanks);
            }
            let kind = line.as_bytes()[0] as char;
            if print && [">", "N"].contains(&&line[..1]) && out.last().is_some_and(|t| t.suffix == EXACT && t.text == "(") {
                blanks += 1;
            }
            let (place, text) = line[1..].split_once(' ').unwrap();
            if kind == '=' {
                let (from, to): (usize, usize) = (place.parse().unwrap(), text.parse().unwrap());
                let (mut toks, more) = settled(&self.table[from..to]);
                if let Some(first) = toks.first_mut() {
                    first.past += std::mem::take(&mut blanks) * BLANK;
                }
                blanks += more;
                if let (true, Some(last), Some(first)) = (joint, out.last_mut(), toks.first()) {
                    let both = format!("{}{}", last.text, first.text);
                    if first.kind == T::Punct && first.blanks() == 0 && JOINED.contains(&both.as_str()) {
                        last.text = both;
                        last.gap = first.gap;
                        toks.remove(0);
                    }
                }
                out.extend(toks);
                joint = blanks == 0 && out.last().is_some_and(|t| t.kind == T::Punct && !t.gap && !bracket(t) && !is_hidden(t));
                continue;
            }
            let (at, names) = place.split_once('/').unwrap_or((place, place));
            let from = &self.table[at.parse::<usize>().unwrap()];
            let scope = &self.table[names.parse::<usize>().unwrap()];
            let mut t = Tok { kind: T::Punct, line: from.line, col: from.col, krate: scope.krate, edition: scope.edition, mark: scope.mark, gap: true, ..Tok::default() };
            t.past = std::mem::take(&mut blanks) * BLANK;
            let was_joint = std::mem::replace(&mut joint, false);
            if let ('>' | 'N', Some(last)) = (kind, out.last_mut().filter(|t| !t.suffix.starts_with('~') || t.text != "(")) {
                last.gap = true; // whatever comes next is not in there
            }
            match kind {
                'i' => {
                    t.kind = T::Ident;
                    t.text = if text == "$crate" { if scope.text.starts_with("$crate#") { scope.text.clone() } else { format!("$crate#{}", krate) } } else { text.to_string() };
                    if let Some(word) = text.strip_prefix("r#") {
                        t.text = raw_name(word);
                        t.raw = text.to_string();
                    }
                    if was_joint && out.last().is_some_and(|p| is(p, "'")) {
                        out.pop();
                        t.kind = T::Life;
                    }
                }
                'l' => {
                    let (minus, digits) = if text.starts_with('-') { (true, &text[1..]) } else { (false, text) };
                    if minus {
                        t.text = "-".to_string();
                        t.gap = false;
                        out.push(t.clone());
                        t.gap = true;
                        t.past = 0;
                    }
                    if !digits.is_empty() && digits.len() < 10 && digits.bytes().all(|b| b.is_ascii_digit()) {
                        t.kind = T::Int;
                        t.text = digits.to_string();
                    } else {
                        let read = lex(&digits.replace("\r", "\n"), t.krate, t.line)[0].clone();
                        t.kind = read.kind;
                        t.text = read.text;
                        t.suffix = read.suffix;
                        t.raw = read.raw;
                    }
                }
                'p' | 'P' => {
                    joint = kind == 'P';
                    t.gap = !joint;
                    t.text = text.to_string();
                    if let (true, Some(last)) = (was_joint, out.last_mut()) {
                        let both = format!("{}{}", last.text, text);
                        if JOINED.contains(&both.as_str()) {
                            last.text = both;
                            last.gap = !joint;
                            continue;
                        }
                    }
                }
                // The parser needs no brackets around a type or so, or must not see them.
                'n' | 'N' => t = Tok { past: t.past, ..shown_only(if kind == 'n' { "(" } else { ")" }, t.line) },
                '<' | '>' if from.suffix == EXACT => t = Tok { past: t.past, ..shown_only(if kind == '<' { "(" } else { ")" }, t.line) },
                '<' => t = Tok { past: t.past, ..hidden("(", t.line) },
                '>' => {
                    out.push(hidden(")", t.line));
                    let from = out.len() - out.len().min(3);
                    let end = unwrap_lone(out.split_off(from).into_iter());
                    out.extend(end);
                    continue;
                }
                _ => t.text = kind.to_string(),
            }
            out.push(t);
        }
    }
}
