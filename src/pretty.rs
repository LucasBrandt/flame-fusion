// How rustc writes an expression that it has read: what `assert!` says has failed. It does not repeat the
// tokens, it prints its syntax tree, with its own spaces, and breaks lines that get longer than 78.
// This reads the tokens as an expression again and does the same; `None` for what it does not know.
use crate::lexer::{says_dyn, Tok, T};
use crate::macros::is_hidden;
use crate::tokens::{expr_text, name_or_text, text_of, Node};

const MARGIN: isize = 78;
const MIN_SPACE: isize = 60;
const INDENT: isize = 4;

#[derive(Clone, Debug)]
enum Bit {
    Word(String),
    Break(isize, isize), // so many blanks, or a new line that starts so much further in
    Begin(isize, bool), // the indentation, and whether all of its breaks go together
    End,
}

use Bit::*;

type Doc = Vec<Bit>;

fn word(s: &str) -> Bit {
    Word(s.to_string())
}

const SPACE: Bit = Break(1, 0);

pub fn expression(toks: &[Tok]) -> Option<String> {
    let mut p = Reader { toks: toks.to_vec(), pos: 0, binds: 0 };
    let doc = p.expr(0, false)?;
    if p.pos < p.toks.len() {
        return None;
    }
    Some(lay_out(&doc))
}

// What `stringify!` makes of tokens.
pub fn tokens(nodes: &Vec<Node>) -> String {
    lay_out(&tokens_doc(nodes))
}

fn tokens_doc(nodes: &Vec<Node>) -> Doc {
    let mut out = Vec::new();
    for n in nodes {
        match n {
            Node::Text(s) => out.push(word(s)),
            Node::Space => out.push(SPACE),
            Node::Line => out.push(Break(0xffff, 0)),
            Node::Fragment(inside) => {
                out.push(Begin(0, false));
                out.extend(tokens_doc(inside));
                out.push(End);
            }
            Node::Group(open, inside, close, roomy) => {
                let brace = open == "{";
                if brace {
                    out.push(Begin(INDENT, true));
                }
                out.push(word(open));
                if *roomy {
                    out.push(SPACE);
                }
                out.push(Begin(0, false));
                out.extend(tokens_doc(inside));
                out.push(End);
                if *roomy {
                    out.push(Break(1, -INDENT));
                }
                out.push(word(close));
                if brace {
                    out.push(End);
                }
            }
        }
    }
    out
}

struct Reader {
    toks: Vec<Tok>,
    pos: usize,
    binds: usize, // how tightly what was just read holds together: see `strength`
}

const CAST: usize = 12;
const UNARY: usize = 13;
const WHOLE: usize = 14;

// An operand that a macro was given needs brackets here if it would fall apart without.
fn at_least(doc: Doc, binds: usize, needed: usize) -> Doc {
    if binds >= needed {
        return doc;
    }
    let mut out = vec![word("(")];
    out.extend(doc);
    out.push(word(")"));
    out
}

fn boxed(inner: Doc) -> Doc {
    let mut out = vec![Begin(INDENT, false)];
    out.extend(inner);
    out.push(End);
    out
}

// How tightly an operator binds.
fn strength(op: &str) -> Option<usize> {
    Some(match op {
        "*" | "/" | "%" => 11,
        "+" | "-" => 10,
        "<<" | ">>" => 9,
        "&" => 8,
        "^" => 7,
        "|" => 6,
        "==" | "!=" | "<" | ">" | "<=" | ">=" => 5,
        "&&" => 4,
        "||" => 3,
        ".." | "..=" => 2,
        "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "^=" | "|=" | "&=" | "<<=" | ">>=" => 1,
        _ => return None,
    })
}

impl Reader {
    fn text(&self, k: usize) -> &str {
        self.toks.get(self.pos + k).filter(|t| (t.kind == T::Punct || t.kind == T::Ident) && !is_hidden(t)).map(|t| t.text.as_str()).unwrap_or("")
    }

    fn is(&self, s: &str) -> bool {
        self.text(0) == s
    }

    fn eat(&mut self, s: &str) -> bool {
        let hit = self.is(s);
        self.pos += hit as usize;
        hit
    }

    fn expect(&mut self, s: &str) -> Option<()> {
        self.eat(s).then_some(())
    }

    // A type or a pattern that came through a macro as a whole.
    fn wrapped(&mut self, read: &mut dyn FnMut(&mut Reader) -> Option<Doc>) -> Option<Option<Doc>> {
        if !self.toks.get(self.pos).is_some_and(is_hidden) {
            return None;
        }
        let end = crate::modules::group_end(&self.toks, self.pos);
        self.pos += 1;
        let inside = read(self);
        let whole = self.pos + 1 == end;
        self.pos = end;
        Some(inside.filter(|_| whole))
    }

    fn kind(&self) -> T {
        self.toks.get(self.pos).map(|t| t.kind).unwrap_or(T::Eof)
    }

    // Takes one character off tokens like `>>` and `&&`.
    fn split(&mut self, first: &str) -> bool {
        let Some(t) = self.toks.get_mut(self.pos).filter(|t| !is_hidden(t)) else { return false };
        if t.kind != T::Punct || !t.text.starts_with(first) {
            return false;
        }
        if t.text.len() == first.len() {
            self.pos += 1;
        } else {
            t.text = t.text[first.len()..].to_string();
        }
        true
    }

    // `a, b, c)`: what is between, and the bracket eaten.
    fn list(&mut self, close: &str, item: &mut dyn FnMut(&mut Reader) -> Option<Doc>) -> Option<(Vec<Doc>, bool)> {
        let mut out = Vec::new();
        let mut comma = false;
        while !self.eat(close) {
            out.push(item(self)?);
            comma = self.eat(",");
            if !comma && !self.is(close) {
                return None;
            }
        }
        Some((out, comma))
    }

    fn commas(items: Vec<Doc>) -> Doc {
        let mut out = vec![Begin(0, false)];
        for (i, item) in items.into_iter().enumerate() {
            if i > 0 {
                out.extend([word(","), SPACE]);
            }
            out.extend(item);
        }
        out.push(End);
        out
    }

    fn call_args(&mut self, out: &mut Doc) -> Option<()> {
        self.expect("(")?;
        let (args, _) = self.list(")", &mut |r| r.expr(0, false))?;
        out.push(word("("));
        out.extend(Reader::commas(args));
        out.push(word(")"));
        Some(())
    }

    fn expr(&mut self, min: usize, no_struct: bool) -> Option<Doc> {
        if let ".." | "..=" = self.text(0) {
            let op = self.text(0).to_string();
            self.pos += 1;
            let mut out = vec![word(&op)];
            if self.starts_expr(no_struct) {
                out.extend(self.expr(3, no_struct)?);
            }
            self.binds = 2;
            return Some(boxed(out));
        }
        let mut left = self.unary(no_struct)?;
        let mut binds = self.binds;
        loop {
            self.binds = binds;
            if self.is("as") && min <= CAST {
                self.pos += 1;
                left = at_least(left, binds, CAST);
                binds = CAST;
                left.extend([SPACE, word("as"), SPACE]);
                left.extend(self.ty()?);
                left = boxed(left);
                continue;
            }
            let op = self.text(0).to_string();
            if self.kind() != T::Punct {
                return Some(left);
            }
            let Some(s) = strength(&op) else { return Some(left) };
            if s < min {
                return Some(left);
            }
            self.pos += 1;
            left = at_least(left, binds, if s == 5 { 6 } else { s + (s < 3) as usize });
            binds = s;
            if s == 1 {
                left.extend([SPACE, word(&op), SPACE]);
                left.extend(self.expr(1, no_struct)?);
            } else if s == 2 {
                left.push(word(&op));
                if self.starts_expr(no_struct) {
                    let right = self.expr(3, no_struct)?;
                    left.extend(at_least(right, self.binds, 3));
                }
            } else {
                left.extend([SPACE, word(&op), SPACE]);
                let right = self.expr(s + 1, no_struct)?;
                left.extend(at_least(right, self.binds, s + 1));
            }
            left = boxed(left);
        }
    }

    fn starts_expr(&self, no_struct: bool) -> bool {
        self.pos < self.toks.len() && ![")", "]", "}", ",", ";", "=>"].contains(&self.text(0)) && !(no_struct && self.is("{"))
    }

    fn unary(&mut self, no_struct: bool) -> Option<Doc> {
        if self.kind() == T::Punct {
            let op = self.text(0).to_string();
            match op.as_str() {
                "-" | "*" | "!" => {
                    self.pos += 1;
                    let mut out = vec![word(&op)];
                    let operand = self.unary(no_struct)?;
                    out.extend(at_least(operand, self.binds, UNARY));
                    self.binds = UNARY;
                    return Some(boxed(out));
                }
                "&" | "&&" => {
                    self.split("&");
                    if self.is("raw") {
                        return None;
                    }
                    let mut out = vec![word("&")];
                    if self.eat("mut") {
                        out.push(word("mut "));
                    }
                    let operand = self.unary(no_struct)?;
                    out.extend(at_least(operand, self.binds, UNARY));
                    self.binds = UNARY;
                    return Some(boxed(out));
                }
                _ => {}
            }
        }
        self.binds = WHOLE;
        let mut out = self.primary(no_struct)?;
        loop {
            if self.binds < WHOLE && ["?", "[", "(", "."].contains(&self.text(0)) {
                out = at_least(out, self.binds, WHOLE);
            }
            if !["?", "[", "(", "."].contains(&self.text(0)) {
                return Some(out);
            }
            if self.eat("?") {
                out.push(word("?"));
            } else if self.eat("[") {
                out.push(word("["));
                out.extend(self.expr(0, false)?);
                self.expect("]")?;
                out.push(word("]"));
            } else if self.is("(") {
                self.call_args(&mut out)?;
            } else if self.eat(".") {
                let mut name = self.toks.get(self.pos)?.clone();
                if name.kind == T::Float && name.raw.ends_with('.') {
                    out.extend([word("."), Word(name.raw.trim_end_matches('.').to_string())]); // the `0.` of `x.0. y`
                    self.pos += 1;
                    name = self.toks.get(self.pos)?.clone();
                }
                if name.kind != T::Ident && name.kind != T::Int && name.kind != T::Float {
                    return None;
                }
                self.pos += 1;
                out.extend([word("."), Word(name_or_text(&name))]);
                if name.kind == T::Ident && self.is("::") {
                    self.pos += 1;
                    out.push(word("::"));
                    out.extend(self.generics()?);
                }
                if name.kind == T::Ident && self.is("(") {
                    self.call_args(&mut out)?;
                }
            }
            self.binds = WHOLE;
            out = boxed(out);
        }
    }

    fn primary(&mut self, no_struct: bool) -> Option<Doc> {
        let t = self.toks.get(self.pos)?.clone();
        if let Some(inside) = self.wrapped(&mut |r| r.expr(0, false)) {
            return inside;
        }
        let open = t.kind == T::Punct && t.text.starts_with('|') || t.text == "move";
        let out = self.written(t, no_struct);
        self.binds = if open { 0 } else { WHOLE };
        out
    }

    fn written(&mut self, t: Tok, no_struct: bool) -> Option<Doc> {
        match t.kind {
            T::Int | T::Float | T::Str | T::Char => {
                self.pos += 1;
                return Some(boxed(vec![Word(name_or_text(&t))]));
            }
            T::Punct => {}
            T::Ident => {}
            _ => return None,
        }
        match t.text.as_str() {
            "(" => {
                self.pos += 1;
                let (mut items, comma) = self.list(")", &mut |r| r.expr(0, false))?;
                let mut out = vec![word("(")];
                if items.len() == 1 && !comma {
                    out.extend(items.remove(0));
                } else {
                    let one = items.len() == 1;
                    out.extend(Reader::commas(items));
                    if one {
                        out.push(word(","));
                    }
                }
                out.push(word(")"));
                Some(boxed(out))
            }
            "[" => {
                self.pos += 1;
                let mut out = vec![Begin(INDENT, false), word("[")];
                if !self.is("]") {
                    let first = self.expr(0, false)?;
                    if self.eat(";") {
                        out.extend(first);
                        out.extend([word(";"), SPACE]);
                        out.extend(self.expr(0, false)?);
                        self.expect("]")?;
                    } else {
                        let mut items = vec![first];
                        if self.eat(",") {
                            items.extend(self.list("]", &mut |r| r.expr(0, false))?.0);
                        } else {
                            self.expect("]")?;
                        }
                        out.extend(Reader::commas(items));
                    }
                } else {
                    self.pos += 1;
                    out.extend(Reader::commas(Vec::new()));
                }
                out.extend([word("]"), End]);
                Some(boxed(out))
            }
            "|" | "||" | "move" => self.closure(no_struct),
"{" => Some(boxed(self.block()?)),
            "unsafe" | "const" if self.text(1) == "{" => {
                self.pos += 1;
                let mut out = vec![Word(format!("{} ", t.text))];
                out.extend(self.block()?);
                Some(boxed(out))
            }
            "if" => {
                self.pos += 1;
                let mut out = vec![word("if ")];
                out.extend(self.cond()?);
                out.push(SPACE);
                out.extend(self.block()?);
                while self.eat("else") {
                    out.push(word(" else "));
                    if !self.eat("if") {
                        out.extend(self.block()?);
                        break;
                    }
                    out.push(word("if "));
                    out.extend(self.cond()?);
                    out.push(SPACE);
                    out.extend(self.block()?);
                }
                Some(boxed(out))
            }
            "match" => {
                self.pos += 1;
                let mut out = vec![Begin(0, true), Begin(0, false), word("match ")];
                out.extend(self.expr(0, true)?);
                out.extend([SPACE, word("{"), End]);
                self.expect("{")?;
                while !self.eat("}") {
                    out.push(SPACE);
                    out.push(Begin(INDENT, true));
                    out.extend(self.patterns()?);
                    out.push(word(" "));
                    if self.eat("if") {
                        out.push(word("if "));
                        out.extend(self.expr(0, false)?);
                        out.push(word(" "));
                    }
                    self.expect("=>")?;
                    out.push(word("=>"));
                    let block = self.is("{");
                    out.push(if block { word(" ") } else { SPACE });
                    out.extend(if block { self.block()? } else { self.expr(0, false)? });
                    if !self.eat(",") && !self.is("}") && !block {
                        return None;
                    }
                    out.push(word(if block { "" } else { "," }));
                    out.push(End);
                }
                out.extend([Break(1, -INDENT), word("}"), End]);
                Some(boxed(out))
            }
            "loop" | "while" | "for" | "async" | "const" | "return" | "break" | "continue" | "let" | "static" | "yield" | "become" | "do" | "#" | "$" => None,
            _ => {
                let path = self.path(true)?;
                if self.is("!") && self.toks.get(self.pos + 1).is_some_and(|t| t.text != "=") {
                    self.pos += 1;
                    return self.mac(path);
                }
                if self.is("{") && !no_struct {
                    return self.fields(path);
                }
                Some(boxed(path))
            }
        }
    }

    // After `if`.
    fn cond(&mut self) -> Option<Doc> {
        if self.eat("let") {
            let mut out = vec![word("let ")];
            out.extend(self.patterns()?);
            self.expect("=")?;
            out.extend([SPACE, word("= ")]);
            out.extend(self.expr(4, true)?);
            return if self.is("&&") { None } else { Some(boxed(out)) };
        }
        self.expr(0, true)
    }

    fn block(&mut self) -> Option<Doc> {
        self.expect("{")?;
        if self.eat("}") {
            return Some(vec![word("{}")]);
        }
        let mut out = vec![Begin(0, true), word("{")];
        while !self.eat("}") {
            out.push(SPACE);
            if self.eat("let") {
                out.extend([Begin(INDENT, false), word("let ")]);
                out.extend(self.pattern()?);
                if self.eat(":") {
                    out.push(word(": "));
                    out.extend(self.ty()?);
                }
                if self.eat("=") {
                    out.push(word(" = "));
                    out.extend(self.expr(0, false)?);
                }
                self.expect(";")?;
                out.extend([word(";"), End]);
                continue;
            }
            let open = ["if", "match", "unsafe", "{"].contains(&self.text(0));
            out.extend(self.expr(0, false)?);
            if self.eat(";") {
                out.push(word(";"));
            } else if !self.is("}") && !open {
                return None;
            }
        }
        out.extend([Break(1, -INDENT), word("}"), End]);
        Some(out)
    }

    fn patterns(&mut self) -> Option<Doc> {
        self.eat("|");
        let mut out = self.pattern()?;
        while self.eat("|") {
            out.extend([SPACE, word("| ")]);
            out.extend(self.pattern()?);
        }
        Some(out)
    }

    // `Point { x: 1, ..old }`
    fn fields(&mut self, mut out: Doc) -> Option<Doc> {
        self.expect("{")?;
        out.push(word(" {"));
        if self.eat("}") {
            out.push(word("}"));
            return Some(boxed(out));
        }
        out.push(Begin(0, true));
        out.push(SPACE);
        loop {
            if self.eat("..") {
                out.push(word(".."));
                if !self.is("}") {
                    out.extend(self.expr(0, false)?);
                }
                break;
            }
            let name = self.toks.get(self.pos)?.clone();
            self.pos += 1;
            if self.eat(":") {
                out.push(Word(format!("{}: ", name_or_text(&name))));
                out.extend(self.expr(0, false)?);
            } else {
                out.extend(boxed(vec![Word(name_or_text(&name))]));
            }
            let comma = self.eat(",");
            if self.is("}") {
                out.push(word("\u{0},"));
                break;
            }
            if !comma {
                return None;
            }
            out.extend([word(","), SPACE]);
        }
        self.expect("}")?;
        out.extend([Break(1, -INDENT), End, word("}")]);
        Some(boxed(out))
    }

    fn closure(&mut self, no_struct: bool) -> Option<Doc> {
        let mut out = Vec::new();
        if self.eat("move") {
            out.extend([word("move"), SPACE]);
        }
        out.push(word("|"));
        let mut params = Vec::new();
        if !self.eat("||") {
            self.expect("|")?;
            params = self.list("|", &mut |r| {
                let mut p = r.pattern()?;
                if r.eat(":") {
                    p.extend([word(":"), SPACE]);
                    p.extend(r.ty()?);
                }
                Some(p)
            })?.0;
        }
        out.extend(Reader::commas(params));
        out.push(word("|"));
        if self.eat("->") {
            out.extend([SPACE, word("->"), SPACE]);
            out.extend(self.ty()?);
        }
        out.push(SPACE);
        out.extend(self.expr(0, no_struct)?);
        out.extend([End, Begin(0, false)]);
        Some(boxed(out))
    }

    fn pattern(&mut self) -> Option<Doc> {
        if let Some(inside) = self.wrapped(&mut |r| r.patterns()) {
            return inside;
        }
        if self.kind() == T::Punct && self.split("&") {
            let mut out = vec![word("&")];
            out.extend(self.pattern()?);
            return Some(out);
        }
        if self.eat("(") {
            let (items, comma) = self.list(")", &mut |r| r.pattern())?;
            let one = items.len() == 1;
            let mut out = vec![word("(")];
            out.extend(if one { items.concat() } else { Reader::commas(items) });
            out.push(word(if one && comma { ",)" } else { ")" }));
            return Some(out);
        }
        let mut out = Vec::new();
        for how in ["ref", "mut"] {
            if self.eat(how) {
                out.push(Word(format!("{} ", how)));
            }
        }
        if self.eat("..") {
            return Some(vec![word("..")]);
        }
        if self.kind() == T::Ident || self.text(0) == "<" {
            out.extend(self.path(true)?);
            if self.eat("(") {
                let (items, _) = self.list(")", &mut |r| r.patterns())?;
                out.push(word("("));
                out.extend(Reader::commas(items));
                out.push(word(")"));
                return Some(out);
            }
            if self.is("{") || self.is("@") || self.is("!") {
                return None;
            }
        } else {
            out.extend(self.number()?);
        }
        if let ".." | "..=" | "..." = self.text(0) {
            out.push(word(if self.is("..") { ".." } else { self.text(0) }));
            self.pos += 1;
            out.extend(if self.kind() == T::Ident || self.text(0) == "<" { self.path(true)? } else { self.number()? });
        }
        Some(out)
    }

    fn number(&mut self) -> Option<Doc> {
        let mut out = Vec::new();
        if self.eat("-") {
            out.push(word("-"));
        }
        let t = self.toks.get(self.pos)?;
        if ![T::Int, T::Float, T::Str, T::Char].contains(&t.kind) {
            return None;
        }
        out.extend(boxed(vec![Word(name_or_text(t))]));
        self.pos += 1;
        Some(out)
    }

    fn ty(&mut self) -> Option<Doc> {
        if let Some(inside) = self.wrapped(&mut |r| r.ty()) {
            return inside;
        }
        let mut out = vec![Begin(0, false)];
        if self.kind() == T::Punct && self.split("&") {
            out.push(word("&"));
            if self.kind() == T::Life {
                out.push(Word(format!("{} ", name_or_text(&self.toks[self.pos]))));
                self.pos += 1;
            }
            if self.eat("mut") {
                out.push(word("mut "));
            }
            out.extend(self.ty()?);
        } else if self.eat("*") {
            let how = self.text(0).to_string();
            self.pos += 1;
            out.push(Word(format!("*{} ", how)));
            out.extend(self.ty()?);
        } else if self.eat("(") {
            let (items, comma) = self.list(")", &mut |r| r.ty())?;
            if items.len() == 1 && !comma {
                return None;
            }
            let one = items.len() == 1;
            out.push(word("("));
            out.extend(Reader::commas(items));
            out.push(word(if one { ",)" } else { ")" }));
        } else if self.eat("[") {
            out.push(word("["));
            out.extend(self.ty()?);
            if self.eat(";") {
                out.push(word("; "));
                out.extend(self.expr(0, false)?);
            }
            self.expect("]")?;
            out.push(word("]"));
        } else if self.kind() == T::Ident && !says_dyn(&self.toks[self.pos..]) && !["impl", "fn", "for", "unsafe", "extern"].contains(&self.text(0)) || self.is("<") || self.is("::") || self.is("<<") {
            out.extend(self.path(false)?);
        } else {
            return None;
        }
        out.push(End);
        Some(out)
    }

    // `<A, 'a, 3>`, the first of them not eaten yet.
    fn generics(&mut self) -> Option<Doc> {
        if !self.split("<") {
            return None;
        }
        let mut items = Vec::new();
        while !self.split(">") {
            if self.kind() == T::Life {
                items.push(vec![Word(name_or_text(&self.toks[self.pos]))]);
                self.pos += 1;
            } else if self.kind() == T::Int {
                items.push(boxed(vec![Word(name_or_text(&self.toks[self.pos]))]));
                self.pos += 1;
            } else {
                items.push(self.ty()?);
            }
            if !self.eat(",") && !self.text(0).starts_with('>') {
                return None;
            }
        }
        let mut out = vec![word("<")];
        out.extend(Reader::commas(items));
        out.push(word(">"));
        Some(out)
    }

    fn path(&mut self, in_expr: bool) -> Option<Doc> {
        let mut out = Vec::new();
        if self.text(0).starts_with('<') {
            self.split("<");
            out.push(word("<"));
            out.extend(self.ty()?);
            if self.eat("as") {
                out.extend([SPACE, word("as"), SPACE]);
                out.extend(self.path(false)?);
            }
            if !self.split(">") {
                return None;
            }
            out.push(word(">"));
            self.expect("::")?;
            out.push(word("::"));
        } else if self.eat("::") {
            out.push(word("::"));
        }
        loop {
            if self.kind() != T::Ident {
                return None;
            }
            let t = self.toks[self.pos].clone();
            self.pos += 1;
            if t.text.starts_with("$crate#") {
                return None;
            }
            out.push(Word(name_or_text(&t)));
            if !in_expr && ["<", "<<"].contains(&self.text(0)) {
                out.extend(self.generics()?);
            } else if !in_expr && self.is("(") {
                return None; // Fn(A) -> B
            }
            if !self.eat("::") {
                return Some(out);
            }
            out.push(word("::"));
            if self.text(0).starts_with('<') {
                out.extend(self.generics()?);
                if !self.eat("::") {
                    return Some(out);
                }
                out.push(word("::"));
            }
        }
    }

    // The tokens of a macro stay as they are, with a possible new line at every space.
    fn mac(&mut self, mut out: Doc) -> Option<Doc> {
        let (open, close) = match self.text(0) {
            "(" => ("(", ")"),
            "[" => ("[", "]"),
            _ => return None,
        };
        let end = crate::modules::group_end(&self.toks, self.pos);
        let inside = self.toks[self.pos + 1..end - 1].to_vec();
        self.pos = end;
        out.push(Word(format!("!{}", open)));
        out.push(Begin(0, false));
        out.extend(tokens_of(&inside)?);
        out.extend([End, word(close)]);
        Some(boxed(out))
    }
}

fn tokens_of(toks: &Vec<Tok>) -> Option<Doc> {
    let mut out = Vec::new();
    let toks: &Vec<Tok> = &toks.iter().filter(|t| !is_hidden(t)).cloned().collect();
    let mut i = 0;
    while i < toks.len() {
        let t = &toks[i];
        let mut end = i + 1;
        if t.kind == T::Punct && t.text == "{" {
            end = crate::modules::group_end(toks, i);
            let inside = tokens_of(&toks[i + 1..end - 1].to_vec())?;
            if inside.is_empty() {
                out.push(word("{}"));
            } else {
                out.extend([Begin(INDENT, true), word("{"), SPACE, Begin(0, false)]);
                out.extend(inside);
                out.extend([End, Break(1, -INDENT), word("}"), End]);
            }
        } else if t.kind == T::Punct && ["(", "["].contains(&t.text.as_str()) {
            end = crate::modules::group_end(toks, i);
            out.extend([word(&t.text), Begin(0, false)]);
            out.extend(tokens_of(&toks[i + 1..end - 1].to_vec())?);
            out.extend([End, word(&toks[end - 1].text)]);
        } else {
            out.push(Word(text_of(t)));
        }
        if end < toks.len() && crate::tokens::spaced(&toks[end - 1], &toks[end]) {
            out.push(SPACE);
        }
        i = end;
    }
    Some(out)
}

// Oppen's algorithm, as rustc has it: a box that fits on the line has no new lines in it; of one that
// does not, each break is one if what follows it, up to the next, does not fit.
fn lay_out(doc: &Doc) -> String {
    let size = measure(doc);
    let mut out = String::new();
    let mut space = MARGIN;
    let mut indent = 0isize;
    let mut pending = 0isize;
    let mut stack: Vec<Option<(isize, bool)>> = Vec::new(); // None: it fits
    for (k, bit) in doc.iter().enumerate() {
        match bit {
            Begin(offset, all) => {
                if size[k] > space {
                    stack.push(Some((indent, *all)));
                    indent += offset;
                } else {
                    stack.push(None);
                }
            }
            End => {
                if let Some(Some((old, _))) = stack.pop() {
                    indent = old;
                }
            }
            Break(blank, offset) => {
                let fits = match stack.last() {
                    Some(None) => true,
                    Some(Some((_, true))) => false,
                    Some(Some((_, false))) => size[k] <= space,
                    None => size[k] <= space,
                };
                if fits {
                    pending += blank;
                    space -= blank;
                } else {
                    out.push('\n');
                    pending = indent + offset;
                    space = (MARGIN - pending).max(MIN_SPACE);
                }
            }
            Word(s) => {
                if let Some(s) = s.strip_prefix('\u{0}') {
                    // Only if the box it is in is broken.
                    if let Some(Some(_)) = stack.last() {
                        out.push_str(s);
                    }
                    continue;
                }
                (0..pending).for_each(|_| out.push(' '));
                pending = 0;
                out.push_str(s);
                space -= s.len() as isize;
            }
        }
    }
    out
}

// For a box or a break, how much there is up to the next break after it: of the same box, or of one around
// it. A `)` or an `.unwrap()` right behind a box belongs to its width.
fn measure(doc: &Doc) -> Vec<isize> {
    let mut size = vec![0isize; doc.len()];
    let mut waiting: Vec<usize> = Vec::new();
    let mut total = 0isize;
    fn settle(doc: &Doc, waiting: &mut Vec<usize>, total: isize, size: &mut [isize]) {
        let mut depth = 0;
        while let Some(&k) = waiting.last() {
            match doc[k] {
                Begin(_, _) if depth == 0 => return,
                Begin(_, _) => depth -= 1,
                End => {
                    waiting.pop();
                    depth += 1;
                    continue;
                }
                _ => {}
            }
            waiting.pop();
            size[k] += total;
            if depth == 0 && !matches!(doc[k], Begin(_, _)) {
                return;
            }
        }
    }
    for (k, bit) in doc.iter().enumerate() {
        match bit {
            Begin(_, _) => {
                size[k] = -total;
                waiting.push(k);
            }
            End => waiting.push(k),
            Break(blank, _) => {
                settle(doc, &mut waiting, total, &mut size);
                size[k] = -total;
                waiting.push(k);
                total += blank;
            }
            Word(s) if s.starts_with('\u{0}') => {}
            Word(s) => total += s.len() as isize,
        }
    }
    settle(doc, &mut waiting, total, &mut size);
    size
}

// What `assert!` says about its condition.
pub fn condition(toks: &Vec<Tok>) -> String {
    expression(toks).unwrap_or_else(|| expr_text(toks))
}
