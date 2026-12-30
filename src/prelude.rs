// Reads std.rsi, but only as far as the program at hand needs it. The types, the traits and the
// heads of the impls are always read. A method is one line, and is read once somebody looks for a
// method of its name: `Cx::under`, the one place that finds methods, says so if it was not, and
// then the program is compiled again. To make that rare, `wanted` starts with every word in the
// program's source, and with the names that the compiler looks for on its own account.
use std::collections::{HashMap, HashSet};

use crate::ast::first_file;
use crate::crates::Crate;
use crate::lexer::{lex, Tok, T};
use crate::macros::punct;
use crate::parser::Parser;

// A method of std.rsi that nobody has read yet.
pub struct Late {
    name: String,
    of: usize,   // the line its impl starts on
    line: usize, // its own
    text: String,
}

// What the compiler unwinds with when it looks for a method that has not been read.
pub struct Missing(pub String);

// What `for`, `?`, operators, `println!` and so on come down to. Only here to save time.
const ASKED: &[&str] = &[
    "add", "sub", "mul", "div", "rem", "neg", "not", "eq", "ne", "cmp", "partial_cmp", "lt", "le", "gt", "ge", "fmt", "clone", "drop", "deref",
    "deref_mut", "index", "index_mut", "into_iter", "into_iter_itself", "iter", "iter_mut", "next", "borrow", "borrow_mut", "as_ref", "as_mut", "from", "into", "to_string",
    "default", "hash", "source", "write_str", "write_fmt", "call", "call_mut", "call_once", "poll",
    "add_assign", "sub_assign", "mul_assign", "div_assign", "rem_assign", "bitand", "bitor", "bitxor", "shl", "shr", "bitand_assign", "bitor_assign",
    "bitxor_assign", "shl_assign", "shr_assign", "fmt_Debug", "fmt_Display", "fmt_LowerHex", "fmt_UpperHex", "fmt_Octal", "fmt_Binary",
    "fmt_LowerExp", "fmt_UpperExp", "fmt_Pointer", "as_str", "as_bytes", "get_mut_or_init",
];

// The method on this line of an impl, if that is all there is on it.
fn only_method(line: &str) -> Option<&str> {
    if !line.starts_with("    ") || !line.ends_with(';') {
        return None;
    }
    let mut parts = line.split(" fn ");
    let before = parts.next()?;
    let name = parts.next()?;
    if parts.next().is_some() || !(before.trim().is_empty() || before.ends_with(']') && before.starts_with("    #[")) {
        return None;
    }
    let end = name.find(['<', '('])?;
    Some(&name[..end])
}

pub fn parse_std(src: String, low: bool) -> Parser {
    let first = first_file("std.rsi") + 1;
    let mut rest = String::new();
    let mut late = Vec::new();
    let mut of = 0;
    let mut module = "";
    let mut std_fns = HashSet::new();
    for (i, line) in src.lines().enumerate() {
        if line.starts_with("impl") {
            of = first + i;
            module = line[4..].trim_end_matches('{').trim();
        } else if line.starts_with('}') {
            of = 0;
        } else if of > 0 {
            if let Some(name) = only_method(line) {
                if module.starts_with(|c: char| c.is_lowercase()) {
                    std_fns.insert(format!("{}::{}", module, name));
                }
                late.push(Late { name: name.to_string(), of, line: first + i, text: line.to_string() });
                rest.push('\n');
                continue;
            }
        }
        rest.push_str(line);
        rest.push('\n');
    }
    let mut p = Parser::over(lex(&rest, 0, first), 0);
    p.low = low;
    p.late = late;
    p.std_fns = std_fns;
    p.source = src;
    // `#[cfg(low)]` marks what only exists for programs that look at memory.
    let cfgs = if low { vec!["low".to_string()] } else { Vec::new() };
    p.mods.crates.push(Crate { name: "std".to_string(), edition: 2021, cfgs: cfgs.into_iter().collect(), ..Crate::default() });
    p.mods.add(0, false, "");
    p.run();
    p
}

// Every name a method may be called by in this code.
pub fn words(toks: &[Tok], out: &mut HashSet<String>) {
    for t in toks {
        if t.kind == T::Ident && !out.contains(&t.text) {
            out.insert(t.text.trim_start_matches("r#").to_string());
        }
    }
}

impl Parser {
    // Reads the methods of these names, or all of them if there are none. `split_at` may turn out to mean `split_at_mut`.
    pub fn read_late(&mut self, wanted: &HashSet<String>) {
        let mut lines: HashMap<usize, Vec<Tok>> = HashMap::new();
        let mut later = Vec::new();
        for l in std::mem::take(&mut self.late) {
            if wanted.is_empty() || wanted.contains(l.name.trim_end_matches("_mut")) || wanted.contains(&l.name) || ASKED.contains(&l.name.as_str()) {
                let mut toks = lex(&l.text, 0, l.line);
                toks.pop();
                lines.entry(l.of).or_insert_with(Vec::new).extend(toks);
            } else {
                later.push(l);
            }
        }
        self.late = later;
        for i in 0..self.prog.impls.len() {
            let line = self.prog.impls[i].line;
            if let Some(toks) = lines.remove(&line) {
                self.toks = vec![punct("{", line)];
                self.toks.extend(toks);
                self.toks.push(punct("}", line));
                self.toks.push(Tok { line, ..Tok::default() });
                self.pos = 0;
                let read = self.impl_body("", false);
                let im = &mut self.prog.impls[i];
                im.fns.extend(read.fns);
                im.fns.sort_by_key(|f| f.line);
            }
        }
    }

    pub fn unread(&self) -> HashSet<String> {
        self.late.iter().map(|l| l.name.clone()).collect()
    }
}
