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

pub fn text_of(t: &Tok) -> String {
    match t.kind {
        T::Ident if t.text.starts_with("$crate#") => "$crate".to_string(),
        T::Ident if !t.raw.is_empty() => t.raw.clone(),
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

pub fn spaced(a: &Tok, b: &Tok) -> bool {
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

// ---- expressions, as rustc's pretty printer writes them: what `assert!` says did not hold ----

const JOINERS: [&str; 30] = [
    "+", "-", "*", "/", "%", "^", "|", "&", "<<", ">>", "==", "!=", "<", ">", "<=", ">=", "&&", "||", "=", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "<<=", ">>=", "=>",
];

fn holds(op: &str) -> usize {
    match op {
        "." | "?" | "(" | "[" => 13,
        "*" | "/" | "%" => 10,
        "+" | "-" => 9,
        "<<" | ">>" => 8,
        "&" => 7,
        "^" => 6,
        "|" => 5,
        "==" | "!=" | "<" | ">" | "<=" | ">=" => 4,
        "&&" => 3,
        "||" => 2,
        ".." | "..=" | "=" => 1,
        _ => 0,
    }
}

// Does the token end something that an operator could go on from?
fn ends_operand(t: &Tok) -> bool {
    match t.kind {
        T::Ident => !KEYWORDS.contains(&t.text.as_str()) || ["self", "true", "await", "crate", "super"].contains(&t.text.as_str()),
        T::Punct => [")", "]", "}", "?"].contains(&t.text.as_str()),
        T::Life => false,
        _ => true,
    }
}

// An operand that a macro was given gets parentheses if it needs some there, and is as good as bare otherwise.
fn with_brackets(toks: &[Tok]) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        if !toks[i].suffix.starts_with('~') || !["(", "<"].contains(&toks[i].text.as_str()) {
            if !toks[i].suffix.starts_with('~') {
                out.push(toks[i].clone());
            }
            i += 1;
            continue;
        }
        let mut end = i + 1;
        let mut depth = 1;
        while end < toks.len() && depth > 0 {
            if toks[end].suffix.starts_with('~') {
                depth = if ["(", "<"].contains(&toks[end].text.as_str()) { depth + 1 } else { depth - 1 };
            }
            end += 1;
        }
        let inside = with_brackets(&toks[i + 1..end - 1]);
        // How tightly it holds together, and how hard the neighbours pull.
        let prefixed = inside.first().is_some_and(|t| t.kind == T::Punct && ["-", "*", "!", "&", "&&"].contains(&t.text.as_str()));
        let mut weakest = if prefixed { 12 } else { 14 };
        let mut k = 0;
        while k < inside.len() {
            let t = &inside[k];
            let after = k > 0 && ends_operand(&inside[k - 1]);
            if t.kind == T::Punct && after && JOINERS.contains(&t.text.as_str()) || is(t, "..") || is(t, "..=") {
                weakest = weakest.min(holds(&t.text));
            } else if t.kind == T::Ident && t.text == "as" {
                weakest = weakest.min(11);
            } else if t.kind == T::Punct && !after && ["|", "||"].contains(&t.text.as_str()) {
                weakest = 0;
            }
            k = if t.kind == T::Punct && ["(", "[", "{"].contains(&t.text.as_str()) { group_end(&inside.to_vec(), k) } else { k + 1 };
        }
        let mut pull = 0;
        if let Some(b) = out.last() {
            let binary = out.len() > 1 && ends_operand(&out[out.len() - 2]);
            if b.kind == T::Punct && ["-", "*", "!", "&"].contains(&b.text.as_str()) && !binary {
                pull = 12;
            } else if b.kind == T::Punct && binary && JOINERS.contains(&b.text.as_str()) {
                pull = holds(&b.text) + 1;
            }
        }
        if let Some(a) = toks.get(end) {
            if a.kind == T::Punct && !a.suffix.starts_with('~') {
                pull = pull.max(holds(&a.text));
            } else if a.kind == T::Ident && a.text == "as" {
                pull = pull.max(11);
            }
        }
        let bracket = |text: &str| Tok { kind: T::Punct, text: text.to_string(), ..toks[i].clone() };
        if weakest < pull {
            out.push(Tok { suffix: String::new(), ..bracket("(") });
            out.extend(inside);
            out.push(Tok { suffix: String::new(), ..bracket(")") });
        } else {
            out.extend(inside);
        }
        i = end;
    }
    out
}

pub fn expr_text(toks: &[Tok]) -> String {
    pretty(&with_brackets(toks), false, false)
}

// `types`: this is part of a type. `arms`: these are the arms of a match.
fn pretty(toks: &[Tok], types: bool, arms: bool) -> String {
    let all = toks.to_vec();
    let mut out = String::new();
    let mut glue = true; // nothing goes between what came before and the next token
    let mut angles = 0;
    let mut typed = types;
    let mut pipes = false; // among the parameters of a closure
    let mut matching = false; // the next braces are those of a match
    let mut operand = false; // an operator would be a binary one here
    let mut i = 0;
    while i < all.len() {
        let t = &all[i];
        let word = t.text.as_str();
        let punct = t.kind == T::Punct;
        let next = all.get(i + 1);
        let mut put = |text: &str, before: bool, out: &mut String| {
            if before && !glue && !out.is_empty() {
                out.push(' ');
            }
            out.push_str(text);
            glue = false;
        };
        if punct && ["(", "[", "{"].contains(&word) {
            let (from, end) = (i, group_end(&all, i));
            let mut inside = all[i + 1..end - 1].to_vec();
            let call = operand && word != "{";
            let of_macro = i > 1 && is(&all[i - 1], "!") && all[i - 2].kind == T::Ident && !operand;
            if of_macro {
                // What a macro is given stays as it was written.
                put(&tokens_text(&all[i..end].to_vec()), word == "{", &mut out);
                operand = true;
                i = end;
                continue;
            }
            let commas = inside.last().is_some_and(|x| is(x, ","));
            let was_arms = std::mem::take(&mut matching) && word == "{";
            if commas && !was_arms {
                inside.pop();
                let mut single = word == "(" && !call;
                let mut k = 0;
                while k < inside.len() {
                    single = single && !is(&inside[k], ",");
                    k = if inside[k].kind == T::Punct && ["(", "[", "{"].contains(&inside[k].text.as_str()) { group_end(&inside, k) } else { k + 1 };
                }
                if single {
                    inside.push(all[end - 2].clone());
                }
            }
            let text = pretty(&inside, typed && word != "{" || angles > 0, was_arms);
            let close = all[end - 1].text.as_str();
            let text = if word == "{" && !text.is_empty() { format!("{{ {} }}", text) } else { format!("{}{}{}", word, text, close) };
            put(&text, !call, &mut out);
            operand = true;
            typed = typed && word != "{";
            i = end;
            if arms && word == "{" && from > 0 && is(&all[from - 1], "=>") && all.get(i).is_some_and(|x| is(x, ",")) {
                i += 1; // `=> { .. },`
            }
            continue;
        }
        if !punct {
            let text = text_of(t);
            put(&text, true, &mut out);
            operand = ends_operand(t) || typed && t.kind == T::Ident && !["dyn", "impl", "mut", "const", "as", "for"].contains(&word);
            if t.kind == T::Ident {
                matching = matching || word == "match";
                typed = typed && (operand || ["dyn", "impl", "mut", "const", "as"].contains(&word)) || word == "as";
            }
            i += 1;
            continue;
        }
        let opens = word == "<" && (i > 0 && is(&all[i - 1], "::") || !operand || typed);
        if opens {
            let bare = operand || i > 0 && is(&all[i - 1], "::");
            put(word, !bare, &mut out);
            glue = true;
            angles += 1;
            typed = true;
            operand = false;
        } else if angles > 0 && word.starts_with('>') && word.len() <= angles && word.chars().all(|c| c == '>') {
            put(word, false, &mut out);
            angles -= word.len();
            typed = types || angles > 0;
            operand = true;
            if angles == 0 && !types && !out.is_empty() && i > 0 {
                typed = false;
            }
        } else if ["::", ".", "?"].contains(&word) {
            put(word, word == "::" && !operand, &mut out);
            glue = word != "?";
            operand = word == "?";
        } else if [",", ";"].contains(&word) {
            if next.is_some() || word == ";" || types || arms || !out.ends_with(',') {
                put(word, false, &mut out);
            }
            typed = types || angles > 0;
            operand = false;
        } else if word == ":" {
            put(word, false, &mut out);
            typed = pipes || typed || !arms;
            typed = typed && !matches!(next, Some(n) if n.kind != T::Ident && n.kind != T::Punct);
            operand = false;
        } else if ["..", "..=", "..."].contains(&word) {
            put(word, !operand, &mut out);
            glue = true;
            typed = types;
            operand = false;
        } else if !operand && ["|", "||"].contains(&word) && !pipes {
            put(word, true, &mut out);
            pipes = word == "|";
            glue = pipes;
        } else if pipes && word == "|" {
            put(word, false, &mut out);
            pipes = false;
            typed = types;
            operand = false;
        } else if word == "!" && operand && next.is_some_and(|n| n.kind == T::Punct && ["(", "[", "{"].contains(&n.text.as_str())) {
            put(word, false, &mut out);
            glue = next.is_some_and(|n| !is(n, "{"));
            operand = false;
        } else if !operand && ["-", "*", "!", "&", "&&", "#"].contains(&word) {
            put(word, true, &mut out);
            glue = true;
        } else {
            put(word, true, &mut out);
            typed = types || angles > 0 || word == "->";
            operand = false;
        }
        i += 1;
    }
    if arms && !out.ends_with(',') && !out.ends_with('}') {
        out.push(',');
    }
    out
}
