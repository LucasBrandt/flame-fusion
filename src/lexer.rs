use crate::ast::die;
use crate::expand::macro_attrs;
use crate::modules::{group_end, item_at, visibility};
use crate::unicode::{goes_on, normalized};

pub const GIVEN: usize = 1; // a macro matched it as `$i:ident`
pub const TYPED: usize = 4; // it begins what a macro matched as `$t:ty`
pub const JOINT: usize = 2; // as a `$t:tt` it had an operator right behind it, which procedural macros see wherever it is now
pub const HIDDEN: usize = 8; // ... or something else
pub const KIND: usize = 16; // times the number of what kind of fragment it begins: see macros::KINDS
pub const ENDS: usize = 256; // another fragment that began with the same token as the one it is in ends with it: this for each of them
pub const BLANK: usize = 4096; // an empty `$v:vis` came before it: this for each of them

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum T {
    Ident,
    Life,
    Int,
    Float,
    Str,
    Char,
    Punct,
    #[default]
    Eof,
}

#[derive(Clone, Debug, Default)]
pub struct Tok {
    pub kind: T,
    pub text: String,
    pub suffix: String,
    pub line: usize, // and which file: see ast::place
    pub mark: usize, // which macro expansion wrote this token, for hygiene
    pub whole: usize, // a macro matched this and what follows, so many tokens in all, as one expression, type or so
    pub krate: usize, // whose source it comes from
    pub gap: bool,    // whether white space comes after it
    pub edition: usize, // of the macro that wrote it, 0 for that of the crate; and 100 for each mark up to that of the macro whose `$x` it is: see `Words`
    pub past: usize,  // what shows in how it is printed: GIVEN, BLANK and so on
    pub col: usize,
    pub raw: String, // strings, chars and `r#name` as they were written
}

impl Tok {
    // How many empty `$v:vis` came before it?
    pub fn blanks(&self) -> usize {
        self.past / BLANK
    }

    // How many fragments that `whole` says nothing of end with it?
    pub fn ends(&self) -> usize {
        self.past % BLANK / ENDS
    }
}

pub struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize, // in bytes
    line: usize,
    krate: usize,
    old: bool, // no `c"text"` and no `'r#name` yet, before 2021
    toks: Vec<Tok>,
    c_bytes: bool,
}

// Which bytes can go on an identifier. What is not ASCII takes a closer look.
pub const WORD: [bool; 256] = words();

// And which can only be punctuation, whatever comes after them.
const PLAIN: [bool; 256] = plain();

const fn plain() -> [bool; 256] {
    let mut out = [false; 256];
    let all = b"(){}[];,.:=<>&|!?*+-#%^@$~";
    let mut i = 0;
    while i < all.len() {
        out[all[i] as usize] = true;
        i += 1;
    }
    out
}

const fn words() -> [bool; 256] {
    let mut out = [false; 256];
    let mut i = 0;
    while i < 128 {
        let b = i as u8;
        out[i] = b.is_ascii_alphanumeric() || b == b'_';
        i += 1;
    }
    out
}

// Operators of more than one character.
pub const JOINED: [&str; 25] = [
    "..=", "...", "<<=", ">>=", "::", "->", "<-", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "<<", ">>", "..",
];

fn spelled(name: &str) -> String {
    if name.is_ascii() { name.to_string() } else { normalized(name) }
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

// `line` is the number of the first line, in the file that `ast::add_file` numbered.
pub fn lex(src: &str, krate: usize, line: usize) -> Vec<Tok> {
    lex_for(src, krate, line, false, false)
}

// With doc comments as the attributes they are, for a macro that reads its own text.
pub fn lex_docs(src: &str, krate: usize, line: usize, old: bool) -> Vec<Tok> {
    let mut lx = Lexer { src, bytes: src.as_bytes(), pos: 0, line, krate, old, toks: Vec::new(), c_bytes: false };
    lx.run();
    for t in lx.toks.iter_mut().filter(|t| t.kind == T::Punct) {
        t.suffix.clear();
    }
    lx.toks
}

// What is left of the text after white space and comments: `#!` with a `[` after that begins an attribute.
fn past_comments(src: &str) -> &str {
    let rest = src.trim_start();
    if rest.starts_with("//") {
        return rest.find('\n').map_or("", |i| past_comments(&rest[i..]));
    }
    if !rest.starts_with("/*") {
        return rest;
    }
    let (mut depth, mut i) = (0, 0);
    while i < rest.len() {
        if rest[i..].starts_with("/*") || rest[i..].starts_with("*/") {
            depth = if rest[i..].starts_with("/*") { depth + 1 } else { depth - 1 };
            i += 2;
            if depth == 0 {
                return past_comments(&rest[i..]);
            }
        } else {
            i += rest[i..].chars().next().map_or(1, |c| c.len_utf8());
        }
    }
    ""
}

// The same for a crate that uses procedural macros, if `hosts`: they can tell more.
pub fn lex_for(src: &str, krate: usize, line: usize, hosts: bool, old: bool) -> Vec<Tok> {
    let mut lx = Lexer { src, bytes: src.as_bytes(), pos: 0, line, krate, old, toks: Vec::new(), c_bytes: false };
    if src.starts_with('\u{feff}') {
        lx.pos = 3;
    }
    if src.starts_with("#!") && !past_comments(&src[2..]).starts_with('[') {
        lx.to_line_end();
    }
    lx.run();
    without_docs(lx.toks, hosts)
}

// `r"text"`, with as many hashes as it takes.
fn raw_text(text: &str) -> String {
    let mut most = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '"' { 1 } else if c == '#' && run > 0 { run + 1 } else { 0 };
        most = most.max(run);
    }
    let hashes = "#".repeat(most);
    format!("r{}\"{}\"{}", hashes, text, hashes)
}

// Only macros can tell a doc comment from no comment, so it stays only in what a macro is given.
fn without_docs(toks: Vec<Tok>, hosts: bool) -> Vec<Tok> {
    if !toks.iter().any(|t| t.suffix == "///") {
        return toks;
    }
    let mut toks = toks;
    let mut gone = Vec::new();
    let mut i = 0;
    let mut macro_end = 0;
    let mut attrs_end = 0;
    let mut rules: Vec<(usize, usize)> = Vec::new(); // what a macro takes: rustc sees no doc comments in there
    while i < toks.len() {
        let t = &toks[i];
        if t.kind != T::Punct {
            i += 1;
            continue;
        }
        let doc = t.suffix == "///";
        if hosts && t.text == "#" && i >= macro_end && i >= attrs_end {
            let (end, asks) = macro_attrs(&toks, i);
            attrs_end = end;
            if asks {
                macro_end = match item_at(&toks, visibility(&toks, end).1) {
                    Some(it) => it.end,
                    None => end,
                };
            }
        }
        if doc && (i >= macro_end || rules.iter().any(|r| i > r.0 && i < r.1)) {
            let end = group_end(&toks, if toks[i + 1].text == "!" { i + 2 } else { i + 1 });
            gone.push((i, end));
            i = end;
            continue;
        }
        if t.text == "!" && i > 0 && toks[i - 1].kind == T::Ident && i >= macro_end && i + 2 < toks.len() {
            let open = if toks[i + 1].kind == T::Ident { i + 2 } else { i + 1 };
            if toks[open].kind == T::Punct && ["(", "[", "{"].contains(&toks[open].text.as_str()) {
                macro_end = group_end(&toks, open);
                if toks[i - 1].text == "macro_rules" && open == i + 2 {
                    let mut at = open + 1;
                    while at + 3 < macro_end {
                        let end = group_end(&toks, at);
                        rules.push((at, end));
                        at = group_end(&toks, end + 1) + 1; // past `=>`, what it writes, and `;`
                    }
                }
            }
        }
        if doc {
            toks[i].suffix = String::new();
        }
        i += 1;
    }
    let mut out: Vec<Tok> = Vec::new();
    let mut from = 0;
    let mut rest = toks.into_iter();
    for (a, b) in gone {
        out.extend(rest.by_ref().take(a - from));
        rest.by_ref().take(b - a).for_each(drop);
        from = b;
    }
    out.extend(rest);
    out
}

impl Lexer<'_> {
    // The byte `n` further on; 0 past the end.
    fn peek(&self, n: usize) -> u8 {
        let at = self.pos + n;
        if at < self.bytes.len() { self.bytes[at] } else { 0 }
    }

    fn char_here(&self) -> char {
        let b = self.peek(0);
        if b < 128 { b as char } else { self.src[self.pos..].chars().next().unwrap() }
    }

    fn to_line_end(&mut self) {
        self.pos = match self.src[self.pos..].find('\n') {
            Some(n) => self.pos + n,
            None => self.bytes.len(),
        };
    }

    // Moves past the identifier, or the rest of one, that goes on here, and returns it.
    fn word(&mut self) -> &str {
        let from = self.pos;
        let bytes = self.bytes;
        let mut at = from;
        loop {
            while at < bytes.len() && WORD[bytes[at] as usize] {
                at += 1;
            }
            self.pos = at;
            if at == bytes.len() || bytes[at] < 128 {
                return &self.src[from..at];
            }
            let c = self.char_here();
            if !goes_on(c) {
                return &self.src[from..at];
            }
            at += c.len_utf8();
        }
    }

    fn at_word(&self, n: usize) -> bool {
        let b = self.peek(n);
        if b < 128 { WORD[b as usize] && !b.is_ascii_digit() } else { is_ident_start(self.src[self.pos + n..].chars().next().unwrap()) }
    }

    fn push(&mut self, kind: T, text: String) {
        self.toks.push(Tok { kind, text, line: self.line, krate: self.krate, ..Tok::default() });
    }

    fn run(&mut self) {
        let ascii = self.src.is_ascii();
        let mut end = 0;
        let mut bol = 0;
        let bytes = self.bytes;
        while self.pos < bytes.len() {
            let mut from = self.pos;
            // What there is most of goes first: spaces, line ends, and then words that cannot be anything else.
            if bytes[from] == b' ' {
                while from < bytes.len() && bytes[from] == b' ' {
                    from += 1;
                }
                self.pos = from;
                if from == bytes.len() {
                    break;
                }
            }
            let b = bytes[from];
            if b == b'\n' {
                self.line += 1;
                self.pos += 1;
                bol = self.pos;
                continue;
            }
            let (n, line) = (self.toks.len(), self.line);
            if b < 128 && WORD[b as usize] && b > b'9' && b != b'r' && b != b'b' && b != b'c' {
                let text = if ascii { self.word().to_string() } else { spelled(self.word()) };
                let col = if ascii { from - bol + 1 } else { self.src[bol..from].chars().count() + 1 };
                if n > 0 {
                    self.toks[n - 1].gap = from > end;
                }
                self.toks.push(Tok { kind: T::Ident, text, line, krate: self.krate, col, ..Tok::default() });
                end = self.pos;
                continue;
            }
            if self.lone(b) {
                // Most of the rest.
                if n > 0 {
                    self.toks[n - 1].gap = from > end;
                }
                let col = if ascii { from - bol + 1 } else { self.src[bol..from].chars().count() + 1 };
                self.toks.push(Tok { kind: T::Punct, text: (b as char).to_string(), line, krate: self.krate, col, ..Tok::default() });
                self.pos = from + 1;
                end = self.pos;
                continue;
            }
            self.step();
            if self.toks.len() > n {
                if n > 0 {
                    self.toks[n - 1].gap = from > end;
                }
                let read = &self.toks[n];
                if (read.kind == T::Str && read.suffix != "///" || read.kind == T::Char || read.kind == T::Int && self.bytes[from] == b'b') && self.at_word(0) {
                    self.word(); // `"12"px`, which only a macro can take: its `raw` says so
                }
                let col = if ascii { from - bol + 1 } else { self.src[bol..from].chars().count() + 1 };
                let t = &mut self.toks[n];
                t.col = col;
                if t.kind != T::Ident && t.kind != T::Punct {
                    let number = t.kind == T::Int || t.kind == T::Float;
                    let odd = number && (self.pos - from != t.text.len() + t.suffix.len() || self.bytes[from] == b'b' || self.src[from..self.pos].contains('E'));
                    if odd || t.kind == T::Str || t.kind == T::Char {
                        t.raw = self.src[from..self.pos].to_string();
                    }
                }
                if self.toks.len() > n + 1 {
                    for t in self.toks[n + 1..].iter_mut() {
                        t.col = col; // the rest of a doc comment
                    }
                }
                end = if self.toks[n].suffix == "///" { 0 } else { self.pos }; // a doc comment has a gap after it, `/** a */b` too
            }
            if self.line > line {
                if let Some(k) = self.src[from..self.pos].rfind('\n') {
                    bol = from + k + 1;
                }
            }
        }
        self.push(T::Eof, String::new());
    }

    // One token, or one stretch of white space or comment.
    fn step(&mut self) {
        let c = self.peek(0);
        if PLAIN[c as usize] {
            self.punct();
        } else if c == b'\n' {
            self.line += 1;
            self.pos += 1;
        } else if c == b' ' || c == b'\t' || c == b'\r' {
            let mut at = self.pos + 1;
            while at < self.bytes.len() && self.bytes[at] == b' ' {
                at += 1;
            }
            self.pos = at;
        } else if c == b'r' && (self.peek(1) == b'"' || (self.peek(1) == b'#' && (self.peek(2) == b'"' || self.peek(2) == b'#'))) {
            self.raw_string();
        } else if c == b'r' && self.peek(1) == b'#' && self.at_word(2) {
            self.pos += 2;
            let word = spelled(self.word());
            self.push(T::Ident, raw_name(&word));
            let last = self.toks.len() - 1;
            self.toks[last].raw = format!("r#{}", word);
        } else if c == b'b' && self.peek(1) == b'\'' {
            self.pos += 2;
            let ch = self.char_body();
            self.pos += 1;
            self.push(T::Int, (ch as u32).to_string());
            let last = self.toks.len() - 1;
            self.toks[last].suffix = "u8".to_string();
        } else if (c == b'b' || c == b'c' && !self.old) && self.peek(1) == b'"' {
            self.pos += 1;
            self.c_bytes = c == b'c';
            self.string();
            self.c_bytes = false;
            let last = self.toks.len() - 1;
            self.toks[last].suffix = (c as char).to_string();
        } else if (c == b'b' || c == b'c' && !self.old) && self.peek(1) == b'r' && (self.peek(2) == b'"' || (self.peek(2) == b'#' && (self.peek(3) == b'"' || self.peek(3) == b'#'))) {
            self.pos += 1;
            self.raw_string();
            let last = self.toks.len() - 1;
            if c == b'c' {
                self.toks[last].text = self.toks[last].text.bytes().map(|b| b as char).collect();
            }
            self.toks[last].suffix = (c as char).to_string();
        } else if c < 128 && WORD[c as usize] && !c.is_ascii_digit() || c >= 128 && self.at_word(0) {
            let s = spelled(self.word());
            self.push(T::Ident, s);
        } else if c == b'/' && self.at_doc() {
            self.doc();
        } else if c == b'/' && self.peek(1) == b'/' {
            self.to_line_end();
        } else if c == b'/' && self.peek(1) == b'*' {
            self.block_comment();
        } else if c.is_ascii_digit() {
            self.number();
        } else if c == b'"' {
            self.string();
        } else if c == b'\'' {
            self.quote();
        } else if c >= 128 || c.is_ascii_whitespace() || c == 11 {
            let c = self.char_here();
            if !c.is_whitespace() && c != '\u{200E}' && c != '\u{200F}' {
                die(self.line, &format!("unknown start of token: {}", c));
            }
            self.pos += c.len_utf8();
        } else {
            self.punct();
        }
    }

    // `///`, `//!`, `/**` and `/*!`, but not `////`, `/***` or `/**/`.
    fn at_doc(&self) -> bool {
        if self.peek(0) != b'/' {
            return false;
        }
        let (a, b, c) = (self.peek(1), self.peek(2), self.peek(3));
        (a == b'/' && (b == b'!' || (b == b'/' && c != b'/'))) || (a == b'*' && (b == b'!' || (b == b'*' && c != b'*' && c != b'/')))
    }

    // To a macro, a doc comment is `#[doc = "..."]`.
    fn doc(&mut self) {
        let line = self.line;
        let start = self.pos + 3;
        let block = self.peek(1) == b'*';
        let inner = self.peek(2) == b'!';
        if block {
            self.block_comment();
        } else {
            self.to_line_end();
        }
        let end = if block { self.pos - 2 } else { self.pos };
        let text = self.src[start..end.max(start)].trim_end_matches('\r').to_string();
        let after = std::mem::replace(&mut self.line, line);
        self.push(T::Punct, "#".to_string());
        let last = self.toks.len() - 1;
        self.toks[last].suffix = "///".to_string();
        let mark = self.src[start - 3..start].to_string();
        self.toks[last].raw = mark.clone(); // see `with_comments` in src/bridge.rs
        if inner {
            self.push(T::Punct, "!".to_string());
        }
        self.push(T::Punct, "[".to_string());
        self.push(T::Ident, "doc".to_string());
        self.push(T::Punct, "=".to_string());
        self.toks[last + 3 + inner as usize].raw = mark;
        self.push(T::Str, text);
        let last = self.toks.len() - 1;
        self.toks[last].raw = raw_text(&self.toks[last].text);
        self.toks[last].suffix = "///".to_string();
        self.push(T::Punct, "]".to_string());
        // `#[doc = r" text"]`, says rustc.
        let n = self.toks.len();
        self.toks[n - 4].gap = true;
        self.toks[n - 3].gap = true;
        self.line = after;
    }

    fn block_comment(&mut self) {
        let mut depth = 0;
        loop {
            // Nothing in between matters.
            let Some(n) = self.src[self.pos..].find(['/', '*', '\n']) else {
                die(self.line, "unterminated block comment");
            };
            self.pos += n;
            let (a, b) = (self.peek(0), self.peek(1));
            if a == b'/' && b == b'*' {
                depth += 1;
                self.pos += 2;
            } else if a == b'*' && b == b'/' {
                depth -= 1;
                self.pos += 2;
                if depth == 0 {
                    break;
                }
            } else {
                if a == b'\n' {
                    self.line += 1;
                }
                self.pos += 1;
            }
        }
    }

    fn raw_string(&mut self) {
        self.pos += 1;
        let mut hashes = 0;
        while self.peek(0) == b'#' {
            hashes += 1;
            self.pos += 1;
        }
        self.pos += 1;
        let close = format!("\"{}", "#".repeat(hashes));
        let Some(n) = self.src[self.pos..].find(close.as_str()) else {
            die(self.line, "unterminated raw string");
        };
        let s = self.src[self.pos..self.pos + n].to_string();
        self.pos += n + close.len();
        self.line += s.matches('\n').count();
        self.push(T::Str, s);
    }

    fn number(&mut self) {
        let mut s = String::new();
        let mut kind = T::Int;
        let mut suffix = String::new();
        let radix = self.peek(0) == b'0' && [b'x', b'b', b'o'].contains(&self.peek(1));
        if radix {
            let hex = self.peek(1) == b'x';
            s.push('0');
            s.push(self.peek(1) as char);
            self.pos += 2;
            while self.peek(0) == b'_' || self.peek(0).is_ascii_digit() || (hex && self.peek(0).is_ascii_hexdigit()) {
                s.push(self.peek(0) as char);
                self.pos += 1;
            }
        } else {
            self.digits(&mut s);
            // (In `x.0. y`, too, `0.` is a number: whoever reads a field thinks again.)
            if self.peek(0) == b'.' && self.peek(1) != b'.' && !self.at_word(1) {
                kind = T::Float;
                self.pos += 1;
                s.push('.');
                if self.peek(0).is_ascii_digit() { self.digits(&mut s) } else { s.push('0') }
            }
            if self.peek(0) == b'e' || self.peek(0) == b'E' {
                kind = T::Float;
                s.push('e');
                self.pos += 1;
                if self.peek(0) == b'-' || self.peek(0) == b'+' {
                    s.push(self.peek(0) as char);
                    self.pos += 1;
                }
                self.digits(&mut s);
            }
        }
        if self.at_word(0) {
            suffix = self.word().to_string();
        }
        if suffix == "f64" || suffix == "f32" {
            // `1f32` is a float even without a dot.
            if kind == T::Int {
                while s.ends_with('_') {
                    s.pop();
                }
                s.push_str(".0");
            }
            kind = T::Float;
        }
        while s.ends_with('_') {
            s.pop();
        }
        self.push(kind, s);
        let last = self.toks.len() - 1;
        self.toks[last].suffix = suffix;
    }

    fn digits(&mut self, s: &mut String) {
        let from = self.pos;
        while self.peek(0).is_ascii_digit() || self.peek(0) == b'_' {
            self.pos += 1;
        }
        s.push_str(&self.src[from..self.pos]);
    }

    // Reads one possibly escaped char and leaves pos after it.
    fn char_body(&mut self) -> char {
        let c = self.char_here();
        self.pos += c.len_utf8();
        if c != '\\' {
            return c;
        }
        let e = self.char_here();
        self.pos += e.len_utf8();
        match e {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '0' => '\0',
            'x' => {
                let hex = self.src[self.pos..self.pos + 2].to_string();
                self.pos += 2;
                char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap()
            }
            'u' => {
                let mut hex = String::new();
                self.pos += 1;
                while self.peek(0) != b'}' {
                    hex.push(self.peek(0) as char);
                    self.pos += 1;
                }
                self.pos += 1;
                char::from_u32(u32::from_str_radix(&hex.replace("_", ""), 16).unwrap()).unwrap()
            }
            other => other,
        }
    }

    fn string(&mut self) {
        let start = self.line;
        self.pos += 1;
        let mut s = String::new();
        loop {
            // Everything up to the next quote, escape or line end is as it looks.
            let Some(n) = self.src[self.pos..].find(['"', '\\', '\n']) else {
                die(start, "unterminated string");
            };
            let plain = &self.src[self.pos..self.pos + n];
            if self.c_bytes {
                s.extend(plain.bytes().map(|b| b as char));
            } else {
                s.push_str(plain);
            }
            self.pos += n;
            let b = self.peek(0);
            if b == b'"' {
                break;
            }
            if b == b'\n' {
                self.line += 1;
                self.pos += 1;
                s.push('\n');
                continue;
            }
            if self.peek(1) == b'\n' {
                self.pos += 1;
                while [b' ', b'\t', b'\n', b'\r'].contains(&self.peek(0)) {
                    if self.peek(0) == b'\n' {
                        self.line += 1;
                    }
                    self.pos += 1;
                }
                continue;
            }
            // C strings are kept as one char for each byte.
            let raw = self.peek(1) == b'x';
            let c = self.char_body();
            if self.c_bytes && !raw {
                s.extend(c.to_string().bytes().map(|b| b as char));
            } else {
                s.push(c);
            }
        }
        self.pos += 1;
        self.push(T::Str, s);
    }

    fn quote(&mut self) {
        // `'a` is a lifetime unless another quote follows its first character.
        let first = if self.peek(1) < 128 { 1 } else { self.src[self.pos + 1..].chars().next().unwrap().len_utf8() };
        self.pos += 1;
        if self.peek(0) != b'\\' && self.peek(first) != b'\'' {
            let raw = !self.old && self.peek(0) == b'r' && self.peek(1) == b'#' && self.at_word(2);
            self.pos += if raw { 2 } else { 0 };
            let s = if raw { raw_name(&spelled(self.word())) } else { spelled(self.word()) };
            self.push(T::Life, s);
            return;
        }
        let c = self.char_body();
        self.pos += 1;
        self.push(T::Char, c.to_string());
    }

    // How many characters make one token, for two that can; 0 if these do not.
    fn joined(&self, a: u8, b: u8) -> usize {
        let more = self.peek(2);
        match b {
            b'.' if a == b'.' => if more == b'=' || more == b'.' { 3 } else { 2 },
            b'<' | b'>' if a == b => if more == b'=' { 3 } else { 2 },
            b'>' if a == b'-' || a == b'=' => 2,
            b':' | b'&' | b'|' if a == b => 2,
            b'-' if a == b'<' => 2, // means nothing, but is one token
            b'=' if b"=!<>+-*/%^|&".contains(&a) => 2,
            _ => 0,
        }
    }

    // Is this punctuation of one character?
    fn lone(&self, a: u8) -> bool {
        PLAIN[a as usize] && self.pos + 1 < self.bytes.len() && {
            let b = self.bytes[self.pos + 1];
            WORD[b as usize] || matches!(b, b' ' | b'\n' | b';' | b',' | b')')
        }
    }

    // See JOINED.
    fn punct(&mut self) {
        let (a, b) = (self.peek(0), self.peek(1));
        let n = match b {
            b'.' | b'<' | b'>' | b':' | b'&' | b'|' | b'=' | b'-' => self.joined(a, b),
            _ => 0,
        };
        let n = if n > 0 { n } else if a < 128 { 1 } else { self.src[self.pos..].chars().next().map(|c| c.len_utf8()).unwrap_or(1) };
        let s = self.src[self.pos..self.pos + n].to_string();
        self.pos += n;
        self.push(T::Punct, s);
    }
}

// What is a word of the language since 2018 was a name like any other in 2015. Whether it is the `dyn` before a trait shows where a type goes: `says_dyn`.
pub fn older_word(t: &mut Tok) {
    if t.kind == T::Ident && t.raw.is_empty() && ["async", "await", "dyn", "try"].contains(&t.text.as_str()) {
        t.raw = std::mem::take(&mut t.text);
        t.text = format!("r#{}", t.raw);
    }
}

// Does the first of these begin `dyn Trait`? In 2015 only if a trait follows.
pub fn says_dyn(toks: &[Tok]) -> bool {
    let t = &toks[0];
    if t.kind != T::Ident || t.text != "dyn" && (t.text != "r#dyn" || t.raw != "dyn") {
        return false;
    }
    t.text == "dyn" || toks.get(1).is_some_and(|next| match next.kind {
        T::Ident => {
            const NO: [&str; 28] = [
                "as", "break", "const", "continue", "else", "enum", "extern", "false", "fn", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
                "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use",
            ];
            next.past & TYPED == 0 && !NO.contains(&next.text.as_str()) && !["where", "while"].contains(&next.text.as_str())
        }
        T::Life => true,
        _ => ["(", "?"].contains(&next.text.as_str()),
    })
}

// `r#gen` and `gen` are the same name; the mark only matters on what is a word of the language.
// (`self`, `Self`, `super` and `crate` cannot be written like that.)
pub fn raw_name(word: &str) -> String {
    const WORDS: [&str; 48] = [
        "as", "break", "const", "continue", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
        "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn",
        "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "union",
    ];
    if WORDS.contains(&word) { format!("r#{}", word) } else { word.to_string() }
}
