// stringify!: tokens back to text, spaced and wrapped the way rustc's pretty printer does it.
use crate::lexer::{says_dyn, Tok, BLANK, ENDS, GIVEN, T};
use crate::modules::group_end;

pub const KEYWORDS: [&str; 34] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "for", "if", "impl",
    "in", "let", "loop", "match", "mod", "move", "mut", "ref", "return", "self", "static", "struct", "super", "trait",
    "true", "type", "unsafe", "use", "where", "while",
];

// Those that are mostly of no use. (`fn (`, `pub (` and `Self (` get no space, and are in neither list.)
const MORE_KEYWORDS: [&str; 15] = [
    "false", "_", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield",
];

pub enum Node {
    Text(String),
    Space,
    Line, // a new one, whatever fits
    Group(String, Vec<Node>, String, bool), // the last says: braces with room inside
    Fragment(Vec<Node>), // an expression, a type or so that a macro was given
}

// `blanks`: how many empty `$v:vis` are at the end.
pub fn tokens_text(toks: &Vec<Tok>, blanks: usize) -> String {
    // Brackets the expander put around an operand were never written.
    let is_shown = |t: &&Tok| !t.suffix.starts_with('~');
    let mut shown: Vec<Tok> = Vec::new();
    let mut before = 0;
    let mut starts: Vec<usize> = Vec::new(); // how long the fragments are that begin here
    let mut ends: Vec<usize> = Vec::new(); // where those end that are not the first of these
    for (i, t) in toks.iter().enumerate() {
        before += t.blanks();
        if t.whole > 0 {
            starts.push(if t.whole > 1 { toks[i..toks.len().min(i + t.whole)].iter().filter(is_shown).count() } else { 1 });
        }
        if !is_shown(&t) {
            if let (true, Some(last)) = (t.ends() > 0, shown.last_mut()) {
                last.past += t.ends() * ENDS;
            }
            continue;
        }
        let whole = starts.first().copied().unwrap_or(0);
        ends.extend(starts.drain(..).skip(1).filter(|n| *n < whole).map(|n| shown.len() + n - 1));
        shown.push(Tok { whole, past: t.past % BLANK + before * BLANK, ..t.clone() });
        before = 0;
    }
    for at in ends {
        shown[at].past += ENDS;
    }
    crate::pretty::tokens(&nodes(&shown, before + blanks))
}

// In what a condition is printed as, outside of macro calls: `suffix` has the name if it is not printed as it was written.
pub fn name_or_text(t: &Tok) -> String {
    if t.kind == T::Ident && !t.suffix.is_empty() { t.suffix.clone() } else { text_of(t) }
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

// A doc comment, see `with_comments` in src/bridge.rs.
fn is_comment(t: &Tok) -> bool {
    t.kind == T::Punct && t.text.len() > 2 && t.text.starts_with('/')
}

fn is(t: &Tok, s: &str) -> bool {
    t.kind == T::Punct && t.text == s
}

fn nodes(toks: &Vec<Tok>, blanks: usize) -> Vec<Node> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut fragment = false; // was the last one a fragment?
    loop {
        let (last, next) = (if i > 0 { toks.get(i - 1) } else { None }, toks.get(i));
        let between = next.map_or(blanks, |t| t.blanks());
        let mut space = match (last, next) {
            (Some(a), _) if between > 0 => a.gap && !is(a, ".") && !(is_comment(a) && a.text.starts_with("//")),
            (Some(a), Some(b)) => if fragment { spaced_after(a, b) } else { spaced(a, b) },
            _ => false,
        };
        // Each of these is something, if nothing to see.
        for k in 1..=between {
            if space {
                out.push(Node::Space);
            }
            out.push(Node::Text(String::new()));
            space = k < between || next.is_some_and(|t| t.whole > 0 || !(is(t, ",") || is(t, ";") || is(t, ".")));
        }
        if space {
            out.push(Node::Space);
        }
        let Some(t) = next else { return out };
        fragment = t.whole > 0;
        i = if t.whole > 0 && i + t.whole <= toks.len() {
            let mut inside = toks[i..i + t.whole].to_vec();
            inside[0].whole = 0;
            inside[0].past %= BLANK;
            inside[t.whole - 1].past %= ENDS;
            out.push(Node::Fragment(nodes(&inside, 0)));
            i + t.whole
        } else if is(t, "(") || is(t, "[") || is(t, "{") {
            let end = group_end(toks, i);
            if end > i + 1 && end <= toks.len() {
                let inside = toks[i + 1..end - 1].to_vec();
                let blanks = toks[end - 1].blanks();
                let roomy = t.text == "{" && t.gap && (blanks > 0 || !inside.is_empty());
                out.push(Node::Group(t.text.clone(), nodes(&inside, blanks), toks[end - 1].text.clone(), roomy));
                end
            } else {
                out.push(Node::Text(text_of(t)));
                i + 1
            }
        } else {
            out.push(Node::Text(text_of(t)));
            if is_comment(t) {
                out.push(Node::Line);
            }
            i + 1
        };
        // This is where another one ends that began with the first token there is here.
        for _ in 0..toks[i - 1].ends() {
            out = vec![Node::Fragment(out)];
            fragment = true;
        }
    }
}

// The end of an expression or a type that a macro was given is no operator, whatever it looks like.
fn spaced_after(last: &Tok, next: &Tok) -> bool {
    last.gap && !(next.whole == 0 && (is(next, ",") || is(next, ";") || is(next, ".")))
}

pub fn spaced(a: &Tok, b: &Tok) -> bool {
    // Words that a macro put next to each other never run together.
    if a.kind == T::Ident && b.kind == T::Ident && (b.whole == 0 || a.gap) {
        return true;
    }
    if !a.gap || is_comment(a) && a.text.starts_with("//") {
        return false;
    }
    if is(a, ".") {
        return b.kind == T::Punct && !["(", "[", "{", ")", "]", "}", "$"].contains(&b.text.as_str());
    }
    if b.whole > 0 {
        return true;
    }
    if is(b, ",") || is(b, ";") || is(b, ".") {
        return a.kind == T::Punct && ![")", "]", "}"].contains(&a.text.as_str());
    }
    if a.kind == T::Ident && (is(b, "(") || is(b, "!")) {
        return a.past & GIVEN > 0 || a.raw.is_empty() && (KEYWORDS.contains(&a.text.as_str()) || MORE_KEYWORDS.contains(&a.text.as_str()));
    }
    !( is(a, "$") && b.kind == T::Ident || is(a, "#") && is(b, "["))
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
                put(&tokens_text(&all[i..end].to_vec(), 0), word == "{", &mut out);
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
            let text = name_or_text(t);
            put(&text, true, &mut out);
            let word = if says_dyn(&all[i..]) { "dyn" } else { word };
            operand = ends_operand(t) || typed && t.kind == T::Ident && !["dyn", "impl", "mut", "const", "as", "for"].contains(&word);
            if t.kind == T::Ident {
                matching = matching || word == "match";
                typed = typed && (operand || ["dyn", "impl", "mut", "const", "as"].contains(&word)) || word == "as";
            }
            i += 1;
            continue;
        }
        let opens = (word == "<" || word == "<-") && (i > 0 && is(&all[i - 1], "::") || !operand || typed);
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
