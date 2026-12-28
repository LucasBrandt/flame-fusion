// stringify!: tokens back to text, spaced and wrapped the way rustc's pretty printer does it.
use crate::lexer::{Tok, T};
use crate::modules::group_end;

const MARGIN: usize = 78;

const KEYWORDS: [&str; 33] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "for", "if", "impl",
    "in", "let", "loop", "match", "mod", "move", "mut", "ref", "return", "self", "static", "struct", "super", "trait",
    "true", "type", "unsafe", "use", "while",
];

enum Node {
    Text(String),
    Space,
    Group(String, Vec<Node>, String, bool), // the last says: braces with room inside
}

pub fn tokens_text(toks: &Vec<Tok>) -> String {
    // Brackets the expander put around an operand were never written.
    let shown: Vec<Tok> = toks.iter().filter(|t| !t.suffix.starts_with('~')).cloned().collect();
    let mut out = String::new();
    let mut col = 0;
    print(&nodes(&shown), 0, &mut col, &mut out);
    out
}

fn text_of(t: &Tok) -> String {
    match t.kind {
        T::Ident if t.text.starts_with("$crate#") => "$crate".to_string(),
        T::Life => format!("'{}", t.text),
        T::Str | T::Char => t.raw.clone(),
        T::Int | T::Float if !t.raw.is_empty() => t.raw.clone(),
        _ => format!("{}{}", t.text, t.suffix),
    }
}

fn is(t: &Tok, s: &str) -> bool {
    t.kind == T::Punct && t.text == s
}

fn nodes(toks: &Vec<Tok>) -> Vec<Node> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let t = &toks[i];
        let end = if is(t, "(") || is(t, "[") || is(t, "{") { group_end(toks, i) } else { i + 1 };
        if end > i + 1 && end <= toks.len() {
            let inside = toks[i + 1..end - 1].to_vec();
            let roomy = t.text == "{" && t.gap && !inside.is_empty();
            out.push(Node::Group(t.text.clone(), nodes(&inside), toks[end - 1].text.clone(), roomy));
        } else {
            out.push(Node::Text(text_of(t)));
        }
        if end < toks.len() && spaced(&toks[end - 1], &toks[end]) {
            out.push(Node::Space);
        }
        i = end;
    }
    out
}

fn spaced(a: &Tok, b: &Tok) -> bool {
    if !a.gap || is(a, ".") {
        return false;
    }
    if is(b, ",") || is(b, ";") || is(b, ".") {
        return a.kind == T::Punct && ![")", "]", "}"].contains(&a.text.as_str());
    }
    if a.kind == T::Ident && is(b, "(") {
        return KEYWORDS.contains(&a.text.as_str());
    }
    !(a.kind == T::Ident && is(b, "!") || is(a, "$") && b.kind == T::Ident || is(a, "#") && is(b, "["))
}

fn width(n: &Node) -> usize {
    match n {
        Node::Text(s) => s.chars().count(),
        Node::Space => 1,
        Node::Group(open, inside, close, roomy) => {
            let mut w = open.len() + close.len() + if *roomy { 2 } else { 0 };
            for x in inside {
                w += width(x);
            }
            w
        }
    }
}

fn newline(indent: usize, col: &mut usize, out: &mut String) {
    out.push('\n');
    out.push_str(&" ".repeat(indent));
    *col = indent;
}

fn print(list: &Vec<Node>, indent: usize, col: &mut usize, out: &mut String) {
    for (i, n) in list.iter().enumerate() {
        match n {
            Node::Text(s) => {
                out.push_str(s);
                *col += s.chars().count();
            }
            Node::Space => {
                let mut next = 1;
                for x in &list[i + 1..] {
                    if let Node::Space = x {
                        break;
                    }
                    next += width(x);
                }
                if *col + next > MARGIN {
                    newline(indent, col, out);
                } else {
                    out.push(' ');
                    *col += 1;
                }
            }
            Node::Group(open, inside, close, roomy) => {
                let fits = *col + width(n) <= MARGIN;
                out.push_str(open);
                *col += open.len();
                if *roomy && !fits {
                    newline(indent + 4, col, out);
                    print(inside, indent + 4, col, out);
                    newline(indent, col, out);
                } else {
                    let pad = if *roomy { " " } else { "" };
                    out.push_str(pad);
                    *col += pad.len();
                    print(inside, indent, col, out);
                    out.push_str(pad);
                    *col += pad.len();
                }
                out.push_str(close);
                *col += close.len();
            }
        }
    }
}
