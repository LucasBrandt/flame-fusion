// The `proc_macro` crate. A macro crate is compiled to a program of its own, whose main is `serve`
// below: it answers the compiler's calls, one after another. Tokens cross as one line each, a letter
// saying what they are, then where they come from, then their text; see src/bridge.rs.
use std::cell::Cell;
use std::ffi::CStr;
use std::fmt;
use std::iter::FromIterator;
use std::path::PathBuf;
use std::rc::Rc;
use std::str::FromStr;

// A line from the compiler, "" once there are no more.
#[rb("Rust::Sys.macro_line")]
fn receive() -> String;
#[rb("Rust::Sys.macro_say($1)")]
fn send(text: &str);
#[rb("Rust::Sys.macro_open")]
fn open();
#[rb("Rust::Sys.macro_env($1, $2)")]
fn set_env(name: &str, value: &str);

thread_local! {
    static SERVING: Cell<bool> = const { Cell::new(false) };
}

pub fn is_available() -> bool {
    SERVING.with(|s| s.get())
}

fn needs_compiler() {
    if !is_available() {
        panic!("procedural macro API is used outside of a procedural macro");
    }
}

fn ask(question: &str) -> String {
    needs_compiler();
    send(question);
    receive()
}

// Line breaks inside a token travel as carriage returns, which Rust source cannot contain.
fn one_line(text: &str) -> String {
    text.replace("\n", "\r")
}

fn unfold(text: &str) -> String {
    text.replace("\r", "\n")
}

pub enum Export {
    Bang(fn(TokenStream) -> TokenStream),
    Attribute(fn(TokenStream, TokenStream) -> TokenStream),
    Derive(fn(TokenStream) -> TokenStream),
}

fn run(export: &Export, base: usize) -> TokenStream {
    let mut next = base;
    match export {
        Export::Bang(f) | Export::Derive(f) => f(read(&mut next)),
        Export::Attribute(f) => {
            let args = read(&mut next);
            f(args, read(&mut next))
        }
    }
}

pub fn serve(exports: Vec<Export>) {
    open();
    std::panic::set_hook(Box::new(|_| {}));
    loop {
        let line = receive();
        let words: Vec<&str> = line.splitn(3, ' ').collect();
        match words[0] {
            "env" => set_env(words[1], &unfold(words[2])),
            "call" => {
                let export = &exports[words[1].parse::<usize>().unwrap()];
                let base: usize = words[2].parse().unwrap();
                SERVING.with(|s| s.set(true));
                let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let made = run(export, base);
                    let mut out = String::from("done\n");
                    made.write(&mut out);
                    out
                }));
                SERVING.with(|s| s.set(false));
                match made {
                    Ok(out) => send(&(out + "end")),
                    Err(e) => {
                        let text = if let Some(s) = e.downcast_ref::<&str>() {
                            format!("panic {}", one_line(s))
                        } else if let Some(s) = e.downcast_ref::<String>() {
                            format!("panic {}", one_line(s))
                        } else {
                            "panic".to_string()
                        };
                        send(&text);
                    }
                }
            }
            _ => return,
        }
    }
}

// Reads tokens up to a closing bracket. They are numbered as they come, from `next` on.
fn read(next: &mut usize) -> TokenStream {
    let from = *next;
    let mut trees = Vec::new();
    loop {
        let line = receive();
        let at = *next;
        *next += 1;
        let span = Span::token(at);
        let kind = &line[..1];
        let text = &line[1..];
        match kind {
            "i" => trees.push(TokenTree::Ident(Ident { text: text.to_string(), span })),
            "l" => trees.push(TokenTree::Literal(Literal { text: unfold(text), span })),
            "p" | "P" | "h" => {
                let mut left = text.len();
                for ch in text.chars() {
                    left -= 1;
                    let spacing = if left > 0 || kind == "P" { Spacing::Joint } else { Spacing::Alone };
                    trees.push(TokenTree::Punct(Punct { ch, spacing, span, open: left == 0 && kind == "h" }));
                }
            }
            "q" => {
                trees.push(TokenTree::Punct(Punct { ch: '\'', spacing: Spacing::Joint, span, open: false }));
                trees.push(TokenTree::Ident(Ident { text: text.to_string(), span }));
            }
            "(" | "[" | "{" | "<" => {
                let stream = read(next);
                let close = Span::token(*next - 1);
                trees.push(TokenTree::Group(Group { delimiter: Delimiter::of(kind), stream, open: span, close, taken: false }));
            }
            _ => {
                let copied = if trees.is_empty() { Vec::new() } else { vec![Copied { at: 0, len: trees.len(), from, to: at }] };
                return TokenStream { trees: Rc::new(trees), copied };
            }
        }
    }
}

#[derive(Clone)]
pub struct TokenStream {
    trees: Rc<Vec<TokenTree>>,
    copied: Vec<Copied>, // the parts that came as a stream, not tree by tree
}

// `len` of the trees, from `at` on, are the compiler's own tokens with the numbers `from..to`, which know what came behind them.
#[derive(Clone)]
struct Copied {
    at: usize,
    len: usize,
    from: usize,
    to: usize,
}

impl TokenStream {
    pub fn new() -> TokenStream {
        TokenStream { trees: Rc::new(Vec::new()), copied: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }

    fn of(trees: Vec<TokenTree>) -> TokenStream {
        TokenStream { trees: Rc::new(trees), copied: Vec::new() }
    }

    // More may come after what is there.
    fn change(&mut self) -> &mut Vec<TokenTree> {
        Rc::make_mut(&mut self.trees)
    }

    fn write(&self, out: &mut String) {
        let mut copied = self.copied.iter().peekable();
        let mut i = 0;
        while i < self.trees.len() {
            if let Some(c) = copied.next_if(|c| c.at == i) {
                out.push_str(&format!("={} {}\n", c.from, c.to));
                i += c.len;
                continue;
            }
            let t = &self.trees[i];
            i += 1;
            match t {
                TokenTree::Ident(i) => {
                    out.push('i');
                    i.span.write(out);
                    out.push_str(&i.text);
                }
                TokenTree::Punct(p) => {
                    out.push(if p.spacing == Spacing::Joint { 'P' } else { 'p' });
                    p.span.write(out);
                    out.push(p.ch);
                }
                TokenTree::Literal(l) => {
                    out.push('l');
                    l.span.write(out);
                    out.push_str(&one_line(&l.text));
                }
                TokenTree::Group(g) => {
                    let (open, close) = if g.taken && g.delimiter == Delimiter::None { ("n", "N") } else { g.delimiter.brackets() };
                    out.push_str(open);
                    g.open.write(out);
                    out.push('\n');
                    g.stream.write(out);
                    out.push_str(close);
                    g.close.write(out);
                }
            }
            out.push('\n');
        }
    }
}

impl Default for TokenStream {
    fn default() -> TokenStream {
        TokenStream::new()
    }
}

impl fmt::Display for TokenStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.trees.is_empty() {
            return Ok(());
        }
        let mut out = String::from("print\n");
        self.write(&mut out);
        f.write_str(&unfold(&ask(&(out + "end"))))
    }
}

impl fmt::Debug for TokenStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenStream ")?;
        f.debug_list().entries(self.trees.iter()).finish()
    }
}

impl FromStr for TokenStream {
    type Err = LexError;
    fn from_str(src: &str) -> Result<TokenStream, LexError> {
        let answer = ask(&format!("lex {}", one_line(src)));
        match answer.parse::<usize>() {
            Ok(base) => {
                let mut next = base;
                Ok(read(&mut next))
            }
            Err(_) => Err(LexError(answer)),
        }
    }
}

impl From<TokenTree> for TokenStream {
    fn from(tree: TokenTree) -> TokenStream {
        TokenStream::of(vec![given(tree)])
    }
}

// A tree that comes by itself says all there is to know about it.
fn given(mut tree: TokenTree) -> TokenTree {
    if let TokenTree::Punct(p) = &mut tree {
        p.open = false;
    }
    tree
}

const JOINED: [&str; 25] = [
    "..=", "...", "<<=", ">>=", "::", "->", "<-", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "<<", ">>", "..",
];

// The operator that a run of characters starts with, by its length.
fn operator(run: &[char]) -> usize {
    (2..4).rev().find(|n| run.len() >= *n && JOINED.contains(&run[..*n].iter().collect::<String>().as_str())).unwrap_or(1)
}

// Where one stream ends in `<` and what comes next starts with `=`, rustc makes one operator of the two, so that the `<` is `Joint`.
fn join(mine: &mut Vec<TokenTree>, next: &[TokenTree]) {
    let n = mine.len();
    let (Some(TokenTree::Punct(Punct { open: true, .. })), Some(TokenTree::Punct(_))) = (mine.last(), next.first()) else { return };
    let joint = |t: &TokenTree| match t {
        TokenTree::Punct(p) if p.spacing == Spacing::Joint => Some(p.ch),
        _ => None,
    };
    let ch = |t: &TokenTree| match t {
        TokenTree::Punct(p) => Some(p.ch),
        _ => None,
    };
    let from = (0..n - 1).rev().find(|i| joint(&mine[*i]).is_none()).map_or(0, |i| i + 1);
    let run: Vec<char> = mine[from..].iter().filter_map(ch).collect();
    let mut at = 0;
    while at + operator(&run[at..]) < run.len() {
        at += operator(&run[at..]);
    }
    let after = next.iter().position(|t| joint(t).is_none()).map_or(next.len(), |i| i + 1);
    let more: Vec<char> = next[..after].iter().filter_map(ch).collect();
    let both: String = run[at..].iter().chain(&more[..operator(&more)]).collect();
    if let (true, Some(TokenTree::Punct(p))) = (JOINED.contains(&both.as_str()), mine.last_mut()) {
        p.spacing = Spacing::Joint;
        p.open = false;
    }
}

impl FromIterator<TokenTree> for TokenStream {
    fn from_iter<I: IntoIterator<Item = TokenTree>>(trees: I) -> Self {
        TokenStream::of(trees.into_iter().map(given).collect())
    }
}

impl FromIterator<TokenStream> for TokenStream {
    fn from_iter<I: IntoIterator<Item = TokenStream>>(streams: I) -> Self {
        let mut out = TokenStream::new();
        out.extend(streams);
        out
    }
}

impl Extend<TokenTree> for TokenStream {
    fn extend<I: IntoIterator<Item = TokenTree>>(&mut self, trees: I) {
        let mine = self.change();
        for t in trees {
            let t = given(t);
            join(mine, std::slice::from_ref(&t));
            mine.push(t);
        }
    }
}

impl Extend<TokenStream> for TokenStream {
    fn extend<I: IntoIterator<Item = TokenStream>>(&mut self, streams: I) {
        for s in streams {
            if self.trees.is_empty() {
                *self = s;
            } else if !s.trees.is_empty() {
                let at = self.trees.len();
                self.copied.extend(s.copied.iter().map(|c| Copied { at: at + c.at, ..c.clone() }));
                let mine = self.change();
                join(mine, &s.trees);
                mine.extend(s.trees.iter().cloned());
            }
        }
    }
}

macro_rules! extend_items {
    ($($item:ident)*) => {
        $(impl Extend<$item> for TokenStream {
            fn extend<I: IntoIterator<Item = $item>>(&mut self, items: I) {
                self.extend(items.into_iter().map(TokenTree::$item));
            }
        })*
    };
}
extend_items!(Group Ident Punct Literal);

impl IntoIterator for TokenStream {
    type Item = TokenTree;
    type IntoIter = token_stream::IntoIter;
    fn into_iter(self) -> token_stream::IntoIter {
        token_stream::IntoIter { trees: self.trees, at: 0 }
    }
}

pub mod token_stream {
    pub use super::TokenStream;
    use super::TokenTree;
    use std::rc::Rc;

    #[derive(Clone)]
    pub struct IntoIter {
        pub(super) trees: Rc<Vec<TokenTree>>,
        pub(super) at: usize,
    }

    impl Iterator for IntoIter {
        type Item = TokenTree;

        fn next(&mut self) -> Option<TokenTree> {
            let mut t = self.trees.get(self.at)?.clone();
            self.at += 1;
            if let TokenTree::Group(g) = &mut t {
                g.taken = true;
            }
            Some(t)
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            let n = self.trees.len() - self.at;
            (n, Some(n))
        }

        fn count(self) -> usize {
            self.trees.len() - self.at
        }
    }
}

pub struct LexError(String);

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LexError").field(&self.0).finish()
    }
}

impl std::error::Error for LexError {}

const SITE: u64 = 1 << 32;
const WHOLE: u64 = 1 << 30;
const END: u64 = 1 << 31;

// Two numbers: which token it points at, and, from bit 32 on, whose names it sees. 0 is the call
// itself, 1 the call as macro_rules! would have it, and the rest are the compiler's tokens. Pointing
// at a bracket can mean all up to the other one, and pointing at anything can mean just past it.
#[derive(Clone, Copy)]
pub struct Span(u64);

impl Span {
    fn token(at: usize) -> Span {
        Span(at as u64 * (SITE + 1))
    }

    fn write(&self, out: &mut String) {
        let (at, names) = (self.0 % SITE % WHOLE, self.0 / SITE);
        out.push_str(&at.to_string());
        if names != at {
            out.push('/');
            out.push_str(&names.to_string());
        }
        out.push(' ');
    }

    pub fn call_site() -> Span {
        needs_compiler();
        Span(0)
    }

    pub fn mixed_site() -> Span {
        needs_compiler();
        Span(SITE)
    }

    // First line and column, last line and column, file, text.
    fn place(&self) -> Vec<String> {
        let at = self.0 % SITE;
        let end = at >= END;
        let at = at % END;
        let answer = ask(&format!("span {} {}", at % WHOLE, if at >= WHOLE { 1 } else { 0 }));
        let mut parts: Vec<String> = answer.splitn(6, '\t').map(|s| s.to_string()).collect();
        if end {
            parts[0] = parts[2].clone();
            parts[1] = parts[3].clone();
            parts[5] = String::new();
        }
        parts
    }

    pub fn start(&self) -> Span {
        Span(self.0 - self.0 % SITE % END / WHOLE * WHOLE)
    }

    pub fn end(&self) -> Span {
        if self.0 % SITE >= END { *self } else { Span(self.0 + END) }
    }

    pub fn line(&self) -> usize {
        self.place()[0].parse().unwrap()
    }

    pub fn column(&self) -> usize {
        self.place()[1].parse().unwrap()
    }

    pub fn file(&self) -> String {
        self.place()[4].clone()
    }

    pub fn local_file(&self) -> Option<PathBuf> {
        Some(PathBuf::from(self.file()))
    }

    pub fn resolved_at(&self, other: Span) -> Span {
        Span(self.0 % SITE + other.0 / SITE * SITE)
    }

    pub fn located_at(&self, other: Span) -> Span {
        other.resolved_at(*self)
    }

    pub fn source_text(&self) -> Option<String> {
        Some(unfold(&self.place()[5]))
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} bytes({}..{})", self.0 / SITE, self.0 % SITE, self.0 % SITE)
    }
}

#[derive(Clone)]
pub enum TokenTree {
    Group(Group),
    Ident(Ident),
    Punct(Punct),
    Literal(Literal),
}

impl TokenTree {
    pub fn span(&self) -> Span {
        match self {
            TokenTree::Group(t) => t.span(),
            TokenTree::Ident(t) => t.span,
            TokenTree::Punct(t) => t.span,
            TokenTree::Literal(t) => t.span,
        }
    }

    pub fn set_span(&mut self, span: Span) {
        match self {
            TokenTree::Group(t) => t.set_span(span),
            TokenTree::Ident(t) => t.span = span,
            TokenTree::Punct(t) => t.span = span,
            TokenTree::Literal(t) => t.span = span,
        }
    }
}

impl fmt::Debug for TokenTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenTree::Group(t) => t.fmt(f),
            TokenTree::Ident(t) => t.fmt(f),
            TokenTree::Punct(t) => t.fmt(f),
            TokenTree::Literal(t) => t.fmt(f),
        }
    }
}

impl fmt::Display for TokenTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenTree::Group(t) => fmt::Display::fmt(t, f),
            TokenTree::Ident(t) => fmt::Display::fmt(t, f),
            TokenTree::Punct(t) => fmt::Display::fmt(t, f),
            TokenTree::Literal(t) => fmt::Display::fmt(t, f),
        }
    }
}

impl From<Group> for TokenTree {
    fn from(g: Group) -> TokenTree {
        TokenTree::Group(g)
    }
}

impl From<Ident> for TokenTree {
    fn from(i: Ident) -> TokenTree {
        TokenTree::Ident(i)
    }
}

impl From<Punct> for TokenTree {
    fn from(p: Punct) -> TokenTree {
        TokenTree::Punct(p)
    }
}

impl From<Literal> for TokenTree {
    fn from(l: Literal) -> TokenTree {
        TokenTree::Literal(l)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Delimiter {
    Parenthesis,
    Brace,
    Bracket,
    None,
}

impl Delimiter {
    fn of(open: &str) -> Delimiter {
        match open {
            "(" => Delimiter::Parenthesis,
            "{" => Delimiter::Brace,
            "[" => Delimiter::Bracket,
            _ => Delimiter::None,
        }
    }

    fn brackets(self) -> (&'static str, &'static str) {
        match self {
            Delimiter::Parenthesis => ("(", ")"),
            Delimiter::Brace => ("{", "}"),
            Delimiter::Bracket => ("[", "]"),
            Delimiter::None => ("<", ">"),
        }
    }
}

#[derive(Clone)]
pub struct Group {
    delimiter: Delimiter,
    stream: TokenStream,
    open: Span,
    close: Span,
    taken: bool, // out of a stream, or made by the macro: without brackets, rustc's parser takes no notice of it then
}

impl Group {
    pub fn new(delimiter: Delimiter, stream: TokenStream) -> Group {
        let span = Span::call_site();
        Group { delimiter, stream, open: span, close: span, taken: true }
    }

    pub fn delimiter(&self) -> Delimiter {
        self.delimiter
    }

    pub fn stream(&self) -> TokenStream {
        self.stream.clone()
    }

    pub fn span(&self) -> Span {
        if self.open.0 == self.close.0 { self.open } else { Span(self.open.0 + WHOLE) }
    }

    pub fn span_open(&self) -> Span {
        self.open
    }

    pub fn span_close(&self) -> Span {
        self.close
    }

    pub fn set_span(&mut self, span: Span) {
        self.open = span;
        self.close = span;
    }
}

impl fmt::Display for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&TokenStream::from(TokenTree::Group(self.clone())), f)
    }
}

impl fmt::Debug for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Group").field("delimiter", &self.delimiter).field("stream", &self.stream).field("span", &self.span()).finish()
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Spacing {
    Joint,
    Alone,
}

#[derive(Clone)]
pub struct Punct {
    ch: char,
    spacing: Spacing,
    span: Span,
    open: bool, // `Alone`, but only because nothing came behind it: see `join`
}

impl Punct {
    pub fn new(ch: char, spacing: Spacing) -> Punct {
        if !"=<>!~+-*/%^&|@.,;:#$?'".contains(ch) {
            panic!("unsupported character `{:?}`", ch);
        }
        Punct { ch, spacing, span: Span::call_site(), open: false }
    }

    pub fn as_char(&self) -> char {
        self.ch
    }

    pub fn spacing(&self) -> Spacing {
        self.spacing
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

impl fmt::Display for Punct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.ch)
    }
}

impl fmt::Debug for Punct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Punct").field("ch", &self.ch).field("spacing", &self.spacing).field("span", &self.span).finish()
    }
}

impl PartialEq<char> for Punct {
    fn eq(&self, rhs: &char) -> bool {
        self.ch == *rhs
    }
}

impl PartialEq<Punct> for char {
    fn eq(&self, rhs: &Punct) -> bool {
        *self == rhs.ch
    }
}

fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => (c == '_' || c.is_alphabetic()) && chars.all(|c| c == '_' || c.is_alphanumeric()),
        None => false,
    }
}

#[derive(Clone)]
pub struct Ident {
    text: String,
    span: Span,
}

impl Ident {
    pub fn new(string: &str, span: Span) -> Ident {
        if !is_name(string) && string != "$crate" {
            panic!("`{:?}` is not a valid identifier", string);
        }
        Ident { text: string.to_string(), span }
    }

    pub fn new_raw(string: &str, span: Span) -> Ident {
        if !is_name(string) {
            panic!("`{:?}` is not a valid identifier", string);
        }
        if ["_", "super", "self", "Self", "crate", "$crate"].contains(&string) {
            panic!("`{}` cannot be a raw identifier", string);
        }
        Ident { text: format!("r#{}", string), span }
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }
}

impl fmt::Display for Ident {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl fmt::Debug for Ident {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ident").field("ident", &self.text).field("span", &self.span).finish()
    }
}

#[derive(Clone)]
pub struct Literal {
    text: String,
    span: Span,
}

macro_rules! int_literals {
    ($($suffixed:ident $unsuffixed:ident $kind:ident,)*) => {
        $(
            pub fn $suffixed(n: $kind) -> Literal {
                Literal::of(format!("{}{}", n, stringify!($kind)))
            }

            pub fn $unsuffixed(n: $kind) -> Literal {
                Literal::of(n.to_string())
            }
        )*
    };
}

macro_rules! float_literals {
    ($($suffixed:ident $unsuffixed:ident $kind:ident,)*) => {
        $(
            pub fn $suffixed(n: $kind) -> Literal {
                if !n.is_finite() {
                    panic!("Invalid float literal {}", n);
                }
                Literal::of(format!("{}{}", n, stringify!($kind)))
            }

            pub fn $unsuffixed(n: $kind) -> Literal {
                if !n.is_finite() {
                    panic!("Invalid float literal {}", n);
                }
                let mut text = n.to_string();
                if !text.contains('.') {
                    text.push_str(".0");
                }
                Literal::of(text)
            }
        )*
    };
}

fn escape_char(c: char, quote: char, out: &mut String) {
    if (c == '\'' || c == '"') && c != quote {
        out.push(c);
    } else {
        out.extend(c.escape_debug());
    }
}

fn escape_byte(b: u8, quote: char, out: &mut String) {
    if b == 0 {
        out.push_str("\\0");
    } else if (b == b'\'' || b == b'"') && b as char != quote {
        out.push(b as char);
    } else {
        out.push_str(&b.escape_ascii().to_string());
    }
}

impl Literal {
    fn of(text: String) -> Literal {
        Literal { text, span: Span::call_site() }
    }

    int_literals! {
        u8_suffixed u8_unsuffixed u8,
        u16_suffixed u16_unsuffixed u16,
        u32_suffixed u32_unsuffixed u32,
        u64_suffixed u64_unsuffixed u64,
        u128_suffixed u128_unsuffixed u128,
        usize_suffixed usize_unsuffixed usize,
        i8_suffixed i8_unsuffixed i8,
        i16_suffixed i16_unsuffixed i16,
        i32_suffixed i32_unsuffixed i32,
        i64_suffixed i64_unsuffixed i64,
        i128_suffixed i128_unsuffixed i128,
        isize_suffixed isize_unsuffixed isize,
    }

    float_literals! {
        f32_suffixed f32_unsuffixed f32,
        f64_suffixed f64_unsuffixed f64,
    }

    pub fn string(string: &str) -> Literal {
        let mut text = String::from("\"");
        for c in string.chars() {
            escape_char(c, '"', &mut text);
        }
        text.push('"');
        Literal::of(text)
    }

    pub fn character(ch: char) -> Literal {
        let mut text = String::from("'");
        escape_char(ch, '\'', &mut text);
        text.push('\'');
        Literal::of(text)
    }

    pub fn byte_character(byte: u8) -> Literal {
        let mut text = String::from("b'");
        escape_byte(byte, '\'', &mut text);
        text.push('\'');
        Literal::of(text)
    }

    pub fn byte_string(bytes: &[u8]) -> Literal {
        let mut text = String::from("b\"");
        for b in bytes {
            escape_byte(*b, '"', &mut text);
        }
        text.push('"');
        Literal::of(text)
    }

    pub fn c_string(string: &CStr) -> Literal {
        let mut text = String::from("c\"");
        match string.to_str() {
            Ok(s) => {
                for c in s.chars() {
                    escape_char(c, '"', &mut text);
                }
            }
            Err(_) => {
                for b in string.to_bytes() {
                    escape_byte(*b, '"', &mut text);
                }
            }
        }
        text.push('"');
        Literal::of(text)
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn set_span(&mut self, span: Span) {
        self.span = span;
    }

    // Its kind, what is between the quotes, and its suffix.
    fn parts(&self) -> (String, &str, &str) {
        let t = self.text.as_str();
        let Some(open) = t.find(|c| c == '"' || c == '\'') else {
            let radix = t.starts_with("0x") || t.starts_with("0b") || t.starts_with("0o");
            let float = !radix && (t.contains('.') || t.ends_with("f32") || t.ends_with("f64") || t.contains('e') && !t.ends_with("size") || t.contains('E'));
            let at = if t.starts_with("0x") { t.find(|c| c == 'i' || c == 'u') } else { t.find(|c| c == 'i' || c == 'u' || c == 'f') };
            let (n, suffix) = t.split_at(at.unwrap_or(t.len()));
            return (if float { "Float" } else { "Integer" }.to_string(), n, suffix);
        };
        let quote = &t[open..open + 1];
        let hashes = t[..open].len() - t[..open].trim_end_matches('#').len();
        let close = t.rfind(quote).unwrap();
        let kind = match &t[..open - hashes] {
            "b" if quote == "'" => "Byte".to_string(),
            "" if quote == "'" => "Char".to_string(),
            "" => "Str".to_string(),
            "b" => "ByteStr".to_string(),
            "c" => "CStr".to_string(),
            "r" => format!("StrRaw({})", hashes),
            "br" => format!("ByteStrRaw({})", hashes),
            _ => format!("CStrRaw({})", hashes),
        };
        (kind, &t[open + 1..close], &t[close + 1 + hashes..])
    }
}

impl FromStr for Literal {
    type Err = LexError;
    fn from_str(src: &str) -> Result<Literal, LexError> {
        let answer = ask(&format!("literal {}", one_line(src)));
        if answer.is_empty() { Ok(Literal::of(src.to_string())) } else { Err(LexError(answer)) }
    }
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

struct Bare<'a>(&'a str);

impl fmt::Debug for Bare<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl fmt::Debug for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, symbol, suffix) = self.parts();
        let suffix = if suffix.is_empty() { None } else { Some(suffix) };
        f.debug_struct("Literal").field("kind", &Bare(&kind)).field("symbol", &symbol).field("suffix", &suffix).field("span", &self.span).finish()
    }
}
