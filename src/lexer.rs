use crate::ast::die;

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
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// `line` is the number of the first line, in the file that `ast::add_file` numbered.
pub fn lex(src: &str, krate: usize, line: usize) -> Vec<Tok> {
    let mut lx = Lexer { src: src.chars().collect(), pos: 0, line, krate, toks: Vec::new() };
    if lx.peek(0) == '\u{feff}' {
        lx.pos = 1;
    }
    if src.starts_with("#!") && !src[2..].trim_start().starts_with('[') {
        while lx.pos < lx.src.len() && lx.peek(0) != '\n' {
            lx.pos += 1;
        }
    }
    lx.run();
    lx.toks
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
                if t.kind == T::Str || t.kind == T::Char || self.src[from] == 'b' && t.kind == T::Int {
                    t.raw = self.src[from..self.pos].iter().collect();
                }
                end = self.pos;
            }
            if let Some(k) = self.src[from..self.pos].iter().rposition(|c| *c == '\n') {
                bol = from + k + 1;
            }
        }
        self.push(T::Eof, String::new());
    }

    // One token, or one stretch of white space or comment.
    fn step(&mut self) {
        let c = self.peek(0);
        if c == '\n' {
            self.line += 1;
            self.pos += 1;
        } else if c.is_whitespace() {
            self.pos += 1;
        } else if c == '/' && self.peek(1) == '/' {
            while self.pos < self.src.len() && self.peek(0) != '\n' {
                self.pos += 1;
            }
        } else if c == '/' && self.peek(1) == '*' {
            self.block_comment();
        } else if c == 'r' && (self.peek(1) == '"' || (self.peek(1) == '#' && (self.peek(2) == '"' || self.peek(2) == '#'))) {
            self.raw_string();
        } else if c == 'r' && self.peek(1) == '#' && is_ident_start(self.peek(2)) {
            self.pos += 2;
            let mut s = "r#".to_string();
            while is_ident(self.peek(0)) {
                s.push(self.peek(0));
                self.pos += 1;
            }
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
            self.string();
            let last = self.toks.len() - 1;
            self.toks[last].suffix = c.to_string();
        } else if (c == 'b' || c == 'c') && self.peek(1) == 'r' && (self.peek(2) == '"' || (self.peek(2) == '#' && (self.peek(3) == '"' || self.peek(3) == '#'))) {
            self.pos += 1;
            self.raw_string();
            let last = self.toks.len() - 1;
            self.toks[last].suffix = c.to_string();
        } else if is_ident_start(c) {
            let mut s = String::new();
            while is_ident(self.peek(0)) {
                s.push(self.peek(0));
                self.pos += 1;
            }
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
                char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap()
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
            let c = self.char_body();
            s.push(c);
        }
        self.pos += 1;
        self.push(T::Str, s);
    }

    fn quote(&mut self) {
        if self.peek(1) != '\\' && self.peek(2) != '\'' {
            self.pos += 1;
            let mut s = String::new();
            while is_ident(self.peek(0)) {
                s.push(self.peek(0));
                self.pos += 1;
            }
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
        if ["..=", "...", "<<=", ">>="].contains(&three.as_str()) {
            s = three;
        } else if ["::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "<<", ">>", ".."].contains(&two.as_str()) {
            s = two;
        }
        self.pos += s.len();
        self.push(T::Punct, s);
    }
}
