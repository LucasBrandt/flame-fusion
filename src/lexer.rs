use crate::ast::die;
use crate::expand::macro_attrs;
use crate::modules::{group_end, item_at, visibility};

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
    pub krate: usize, // whose source it comes from
    pub gap: bool,    // whether white space comes after it
    pub col: usize,
    pub raw: String, // strings and chars as they were written
}

pub struct Lexer {
    src: Vec<char>,
    pos: usize,
    line: usize,
    krate: usize,
    toks: Vec<Tok>,
    c_bytes: bool,
}

// Operators of more than one character.
pub const JOINED: [&str; 24] = [
    "..=", "...", "<<=", ">>=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "<<", ">>", "..",
];

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// `line` is the number of the first line, in the file that `ast::add_file` numbered.
pub fn lex(src: &str, krate: usize, line: usize) -> Vec<Tok> {
    lex_for(src, krate, line, false)
}

// The same for a crate that uses procedural macros, if `hosts`: they can tell more.
pub fn lex_for(src: &str, krate: usize, line: usize, hosts: bool) -> Vec<Tok> {
    let mut lx = Lexer { src: src.chars().collect(), pos: 0, line, krate, toks: Vec::new(), c_bytes: false };
    if lx.peek(0) == '\u{feff}' {
        lx.pos = 1;
    }
    if src.starts_with("#!") && !src[2..].trim_start().starts_with('[') {
        while lx.pos < lx.src.len() && lx.peek(0) != '\n' {
            lx.pos += 1;
        }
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
        if doc && i >= macro_end {
            let end = group_end(&toks, if toks[i + 1].text == "!" { i + 2 } else { i + 1 });
            gone.push((i, end));
            i = end;
            continue;
        }
        if t.text == "!" && i > 0 && toks[i - 1].kind == T::Ident && i >= macro_end && i + 2 < toks.len() {
            let open = if toks[i + 1].kind == T::Ident { i + 2 } else { i + 1 };
            if toks[open].kind == T::Punct && ["(", "[", "{"].contains(&toks[open].text.as_str()) {
                macro_end = group_end(&toks, open);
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

impl Lexer {
    fn peek(&self, n: usize) -> char {
        if self.pos + n < self.src.len() { self.src[self.pos + n] } else { '\0' }
    }

    fn push(&mut self, kind: T, text: String) {
        self.toks.push(Tok { kind, text, line: self.line, krate: self.krate, ..Tok::default() });
    }

    fn run(&mut self) {
        let mut end = 0;
        let mut bol = 0;
        while self.pos < self.src.len() {
            let (from, n) = (self.pos, self.toks.len());
            self.step();
            if self.toks.len() > n {
                if n > 0 {
                    self.toks[n - 1].gap = from > end;
                }
                let t = &mut self.toks[n];
                t.col = from - bol + 1;
                let odd = [T::Int, T::Float].contains(&t.kind) && (self.pos - from != t.text.len() + t.suffix.len() || self.src[from..self.pos].contains(&'E'));
                if odd || t.kind == T::Str || t.kind == T::Char {
                    t.raw = self.src[from..self.pos].iter().collect();
                }
                for t in self.toks[n + 1..].iter_mut() {
                    t.col = from - bol + 1; // the rest of a doc comment
                }
                end = self.pos;
            }
            if let Some(k) = self.src[from..self.pos].iter().rposition(|c| *c == '\n') {
                bol = from + k + 1;
            }
        }
        self.push(T::Eof, String::new());
    }

    // The rest of the word that starts here.
    fn word(&mut self) -> String {
        let start = self.pos;
        let n = self.src[start..].iter().position(|c| !is_ident(*c)).unwrap_or(self.src.len() - start);
        self.pos += n;
        self.src[start..self.pos].iter().collect()
    }

    fn to_line_end(&mut self) {
        self.pos += self.src[self.pos..].iter().position(|c| *c == '\n').unwrap_or(self.src.len() - self.pos);
    }

    // One token, or one stretch of white space or comment.
    fn step(&mut self) {
        let c = self.peek(0);
        if c == '\n' {
            self.line += 1;
            self.pos += 1;
        } else if c.is_whitespace() {
            self.pos += 1;
        } else if self.at_doc() {
            self.doc();
        } else if c == '/' && self.peek(1) == '/' {
            self.to_line_end();
        } else if c == '/' && self.peek(1) == '*' {
            self.block_comment();
        } else if c == 'r' && (self.peek(1) == '"' || (self.peek(1) == '#' && (self.peek(2) == '"' || self.peek(2) == '#'))) {
            self.raw_string();
        } else if c == 'r' && self.peek(1) == '#' && is_ident_start(self.peek(2)) {
            self.pos += 2;
            let s = format!("r#{}", self.word());
            self.push(T::Ident, s);
        } else if c == 'b' && self.peek(1) == '\'' {
            self.pos += 2;
            let ch = self.char_body();
            self.pos += 1;
            self.push(T::Int, (ch as u32).to_string());
            let last = self.toks.len() - 1;
            self.toks[last].suffix = "u8".to_string();
        } else if (c == 'b' || c == 'c') && self.peek(1) == '"' {
            self.pos += 1;
            self.c_bytes = c == 'c';
            self.string();
            self.c_bytes = false;
            let last = self.toks.len() - 1;
            self.toks[last].suffix = c.to_string();
        } else if (c == 'b' || c == 'c') && self.peek(1) == 'r' && (self.peek(2) == '"' || (self.peek(2) == '#' && (self.peek(3) == '"' || self.peek(3) == '#'))) {
            self.pos += 1;
            self.raw_string();
            let last = self.toks.len() - 1;
            if c == 'c' {
                self.toks[last].text = self.toks[last].text.bytes().map(|b| b as char).collect();
            }
            self.toks[last].suffix = c.to_string();
        } else if is_ident_start(c) {
            let s = self.word();
            self.push(T::Ident, s);
        } else if c.is_ascii_digit() {
            self.number();
        } else if c == '"' {
            self.string();
        } else if c == '\'' {
            self.quote();
        } else {
            self.punct();
        }
    }

    // `///`, `//!`, `/**` and `/*!`, but not `////`, `/***` or `/**/`.
    fn at_doc(&self) -> bool {
        if self.peek(0) != '/' {
            return false;
        }
        let (a, b, c) = (self.peek(1), self.peek(2), self.peek(3));
        (a == '/' && (b == '!' || (b == '/' && c != '/'))) || (a == '*' && (b == '!' || (b == '*' && c != '*' && c != '/')))
    }

    // To a macro, a doc comment is `#[doc = "..."]`.
    fn doc(&mut self) {
        let line = self.line;
        let start = self.pos + 3;
        let block = self.peek(1) == '*';
        let inner = self.peek(2) == '!';
        if block {
            self.block_comment();
        } else {
            while self.pos < self.src.len() && self.peek(0) != '\n' {
                self.pos += 1;
            }
        }
        let end = if block { self.pos - 2 } else { self.pos };
        let text: String = self.src[start..end.max(start)].iter().collect();
        let text = text.trim_end_matches('\r').to_string();
        let after = std::mem::replace(&mut self.line, line);
        self.push(T::Punct, "#".to_string());
        let last = self.toks.len() - 1;
        self.toks[last].suffix = "///".to_string();
        if inner {
            self.push(T::Punct, "!".to_string());
        }
        self.push(T::Punct, "[".to_string());
        self.push(T::Ident, "doc".to_string());
        self.push(T::Punct, "=".to_string());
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
            if self.pos >= self.src.len() {
                die(self.line, "unterminated block comment");
            }
            if self.peek(0) == '/' && self.peek(1) == '*' {
                depth += 1;
                self.pos += 2;
            } else if self.peek(0) == '*' && self.peek(1) == '/' {
                depth -= 1;
                self.pos += 2;
                if depth == 0 {
                    break;
                }
            } else {
                if self.peek(0) == '\n' {
                    self.line += 1;
                }
                self.pos += 1;
            }
        }
    }

    fn raw_string(&mut self) {
        self.pos += 1;
        let mut hashes = 0;
        while self.peek(0) == '#' {
            hashes += 1;
            self.pos += 1;
        }
        self.pos += 1;
        let mut s = String::new();
        loop {
            if self.pos >= self.src.len() {
                die(self.line, "unterminated raw string");
            }
            if self.peek(0) == '"' {
                let mut n = 0;
                while n < hashes && self.peek(n + 1) == '#' {
                    n += 1;
                }
                if n == hashes {
                    self.pos += hashes + 1;
                    break;
                }
            }
            if self.peek(0) == '\n' {
                self.line += 1;
            }
            s.push(self.peek(0));
            self.pos += 1;
        }
        self.push(T::Str, s);
    }

    fn number(&mut self) {
        let mut s = String::new();
        let mut kind = T::Int;
        let mut suffix = String::new();
        let radix = self.peek(0) == '0' && (self.peek(1) == 'x' || self.peek(1) == 'b' || self.peek(1) == 'o');
        if radix {
            let hex = self.peek(1) == 'x';
            s.push('0');
            s.push(self.peek(1));
            self.pos += 2;
            while self.peek(0) == '_' || self.peek(0).is_ascii_digit() || (hex && self.peek(0).is_ascii_hexdigit()) {
                s.push(self.peek(0));
                self.pos += 1;
            }
        } else {
            self.digits(&mut s);
            if self.peek(0) == '.' && self.peek(1) != '.' && !is_ident_start(self.peek(1)) {
                kind = T::Float;
                self.pos += 1;
                s.push('.');
                if self.peek(0).is_ascii_digit() { self.digits(&mut s) } else { s.push('0') }
            }
            if self.peek(0) == 'e' || self.peek(0) == 'E' {
                kind = T::Float;
                s.push('e');
                self.pos += 1;
                if self.peek(0) == '-' || self.peek(0) == '+' {
                    s.push(self.peek(0));
                    self.pos += 1;
                }
                self.digits(&mut s);
            }
        }
        while is_ident(self.peek(0)) {
            suffix.push(self.peek(0));
            self.pos += 1;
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
        while self.peek(0).is_ascii_digit() || self.peek(0) == '_' {
            s.push(self.peek(0));
            self.pos += 1;
        }
    }

    // Reads one possibly escaped char and leaves pos after it.
    fn char_body(&mut self) -> char {
        let c = self.peek(0);
        self.pos += 1;
        if c != '\\' {
            return c;
        }
        let e = self.peek(0);
        self.pos += 1;
        match e {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '0' => '\0',
            'x' => {
                let hex: String = vec![self.peek(0), self.peek(1)].iter().collect();
                self.pos += 2;
                char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap()
            }
            'u' => {
                let mut hex = String::new();
                self.pos += 1;
                while self.peek(0) != '}' {
                    hex.push(self.peek(0));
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
        while self.peek(0) != '"' {
            if self.pos >= self.src.len() {
                die(start, "unterminated string");
            }
            if self.peek(0) == '\\' && self.peek(1) == '\n' {
                self.pos += 1;
                while self.peek(0).is_whitespace() {
                    if self.peek(0) == '\n' {
                        self.line += 1;
                    }
                    self.pos += 1;
                }
                continue;
            }
            if self.peek(0) == '\n' {
                self.line += 1;
            }
            // C strings are kept as one char for each byte.
            let raw = self.peek(0) == '\\' && self.peek(1) == 'x';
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
        if self.peek(1) != '\\' && self.peek(2) != '\'' {
            self.pos += 1;
            let s = self.word();
            self.push(T::Life, s);
            return;
        }
        self.pos += 1;
        let c = self.char_body();
        self.pos += 1;
        self.push(T::Char, c.to_string());
    }

    fn punct(&mut self) {
        let three: String = vec![self.peek(0), self.peek(1), self.peek(2)].iter().collect();
        let two: String = vec![self.peek(0), self.peek(1)].iter().collect();
        let mut s = self.peek(0).to_string();
        if JOINED.contains(&three.as_str()) {
            s = three;
        } else if JOINED.contains(&two.as_str()) {
            s = two;
        }
        self.pos += s.len();
        self.push(T::Punct, s);
    }
}
