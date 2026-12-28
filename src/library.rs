// The parts of std that are written in Rust themselves, in src/std/. They are compiled along with
// the user's program, as if it had a `mod std { .. }` at the top, and only what the program
// reaches ends up in the output. Methods marked #[rb("..")] are the bridge to Ruby: templates
// like the ones in std.rsi, usually calling runtime/os.rb.
use crate::lexer::{lex, Tok, T};
use crate::macros::punct;

// Token lines in the n-th file start at n * FAR, so that errors can tell where they are.
pub const FAR: usize = 10_000_000;

const FILES: [(&str, &str); 3] = [
    ("sync", include_str!("std/sync.rs")),
    ("thread", include_str!("std/thread.rs")),
    ("time", include_str!("std/time.rs")),
];

pub fn is_lib(name: &str) -> bool {
    name.starts_with("std::")
}

// Small Copy types that never change in place, so that copying one costs nothing.
pub fn is_plain(name: &str) -> bool {
    ["std::Duration", "std::Instant", "std::SystemTime"].contains(&name)
}

pub fn is_lib_line(line: usize) -> bool {
    line >= FAR
}

pub fn place(line: usize) -> String {
    if !is_lib_line(line) {
        return format!("line {}", line);
    }
    format!("line {} of Verneuil's own std/{}.rs", line % FAR, FILES[line / FAR - 1].0)
}

// Which of the files a piece of code names: `io::` or `use std::{io, fs}`.
fn mentions(toks: &Vec<Tok>, wanted: &mut Vec<usize>) {
    let mut in_use = false;
    for i in 0..toks.len() {
        if toks[i].kind == T::Punct && toks[i].text == ";" {
            in_use = false;
        }
        if toks[i].kind != T::Ident {
            continue;
        }
        if toks[i].text == "use" {
            in_use = true;
        }
        if !in_use && !(i + 1 < toks.len() && toks[i + 1].text == "::") {
            continue;
        }
        if let Some(k) = FILES.iter().position(|f| f.0 == toks[i].text) {
            if !wanted.contains(&k) {
                wanted.push(k);
            }
        }
    }
}

// `mod std { mod time { .. } .. }` with everything `user` needs, directly or not.
pub fn library_for(user: &Vec<Tok>) -> Vec<Tok> {
    let mut wanted: Vec<usize> = Vec::new();
    mentions(user, &mut wanted);
    let mut out = Vec::new();
    let mut next = 0;
    while next < wanted.len() {
        let k = wanted[next];
        next += 1;
        let mut body = lex(FILES[k].1);
        body.pop();
        for t in body.iter_mut() {
            t.line += (k + 1) * FAR;
        }
        mentions(&body, &mut wanted);
        out.push(word("mod"));
        out.push(word(FILES[k].0));
        out.push(punct("{", FAR));
        out.extend(body);
        out.push(punct("}", FAR));
    }
    if out.is_empty() {
        return out;
    }
    let mut all = vec![word("mod"), word("std"), punct("{", FAR)];
    all.extend(out);
    all.push(punct("}", FAR));
    all
}

fn word(text: &str) -> Tok {
    Tok { kind: T::Ident, text: text.to_string(), suffix: String::new(), line: FAR, mark: 0 }
}
