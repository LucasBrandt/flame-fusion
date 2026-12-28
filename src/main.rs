// Verneuil: feed it rust, get a ruby.
mod ast;
mod codegen;
mod infer;
mod lexer;
mod library;
mod macros;
mod modules;
mod names;
mod parser;
mod program;

use codegen::Gen;

const RUNTIME: &str = include_str!("../runtime/rust.rb");
const STD: &str = include_str!("std.rsi");

const USAGE: &str = "usage: verneuil [options] file.rs

  -o FILE       write the Ruby there instead of stdout
  --bare        leave out the runtime; the output does `require \"rust\"` instead
  --unchecked   drop integer overflow checks (like `cargo build --release`, but slow)";

// std.rsi describes the atomics once; every width gets its own copy.
fn with_atomics(text: &str) -> String {
    let start = text.find("impl Atomic_ {").unwrap();
    let end = start + text[start..].find("\n}\n").unwrap() + 3;
    let block = &text[start..end];
    let mut out = text[..start].to_string();
    for (name, ty) in [("I32", "i32"), ("U32", "u32"), ("I64", "i64"), ("U64", "u64"), ("Usize", "usize"), ("Isize", "isize"), ("Bool", "bool"), ("U8", "u8")] {
        out.push_str(&block.replace("Atomic_", &format!("Atomic{}", name)).replace("_T_", ty));
    }
    out.push_str(&text[end..]);
    out
}

fn main() {
    let mut input = String::new();
    let mut output = String::new();
    let mut bare = false;
    let mut unchecked = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--bare" => bare = true,
            "--unchecked" => unchecked = true,
            "-o" => output = args.next().unwrap_or_default(),
            _ => input = a,
        }
    }
    if input.is_empty() || input.starts_with('-') {
        eprintln!("{}", USAGE);
        std::process::exit(2);
    }

    let std = parser::parse_std(&with_atomics(STD));
    let user = parser::parse_file(&input, &std);
    let mut gen = Gen::default();
    gen.unchecked = unchecked;
    gen.cx.types = vec![ast::unit(); user.next_id];
    let body = gen.compile(&std.prog, &user.prog);

    let head = if bare { "require \"rust\"" } else { RUNTIME.trim_end() };
    let text = format!("# frozen_string_literal: true\n\n{}\n\n{}\n", head, body);
    if output.is_empty() {
        print!("{}", text);
    } else if std::fs::write(&output, &text).is_err() {
        eprintln!("error: cannot write {}", output);
        std::process::exit(1);
    }
}
