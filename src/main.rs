// Verneuil: feed it rust, get a ruby.
mod ast;
mod codegen;
mod crates;
mod expand;
mod infer;
mod lexer;
mod library;
mod macros;
mod modules;
mod names;
mod parser;
mod program;
mod select;
mod tokens;

use codegen::Gen;

const TESTER: &str = include_str!("../runtime/test.rb");
const OS: &str = include_str!("../runtime/os.rb");
const STD: &str = include_str!("std.rsi");

const USAGE: &str = "usage: verneuil [options] file.rs

  -o FILE       write the Ruby there instead of stdout
  --test        write a program that runs the #[test] functions
  --edition N   2015, 2018, 2021 (the default) or 2024
  --cfg SPEC    turn on a cfg: name or name=\"value\"
  --keep-going  leave code that cannot be compiled to fail when it runs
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

// What rustc would answer on this machine, short of the vector units, which Ruby cannot reach.
fn host_cfgs() -> Vec<String> {
    let (os, arch, family) = (std::env::consts::OS, std::env::consts::ARCH, std::env::consts::FAMILY);
    let env = if os == "linux" { "gnu" } else if family == "windows" { "msvc" } else { "" };
    let vendor = if os == "macos" { "apple" } else if family == "windows" { "pc" } else { "unknown" };
    let mut out = vec![family.to_string(), "panic=\"unwind\"".to_string()];
    for (k, v) in [("os", os), ("arch", arch), ("family", family), ("env", env), ("vendor", vendor), ("abi", ""), ("pointer_width", "64"), ("endian", "little")] {
        out.push(format!("target_{}=\"{}\"", k, v));
    }
    for w in ["8", "16", "32", "64", "128", "ptr"] {
        if w != "128" || arch == "aarch64" {
            out.push(format!("target_has_atomic=\"{}\"", w));
        }
    }
    out
}

fn read(path: &str) -> String {
    match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("error: cannot read {}", path);
            std::process::exit(1)
        }
    }
}

fn main() {
    let mut input = String::new();
    let mut output = String::new();
    let mut bare = false;
    let mut unchecked = false;
    let mut test = false;
    let mut plan = false;
    let mut keep_going = false;
    let mut edition = 2021;
    let mut cfgs = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--bare" => bare = true,
            "--unchecked" => unchecked = true,
            "--test" => test = true,
            "--plan" => plan = true,
            "--keep-going" => keep_going = true,
            "--edition" => edition = args.next().unwrap_or_default().parse().unwrap_or(0),
            "--cfg" => cfgs.push(args.next().unwrap_or_default()),
            "-o" => output = args.next().unwrap_or_default(),
            _ => input = a,
        }
    }
    if input.is_empty() || input.starts_with('-') || ![2015, 2018, 2021, 2024].contains(&edition) {
        eprintln!("{}", USAGE);
        std::process::exit(2);
    }

    let crates = if plan { crates::read_plan(&read(&input)) } else {
        cfgs.extend(host_cfgs());
        if !unchecked {
            cfgs.push("debug_assertions".to_string());
        }
        if test {
            cfgs.push("test".to_string());
        }
        let file = input.split('/').last().unwrap_or_default();
        let name = file.trim_end_matches(".rs").replace("-", "_");
        vec![crates::Crate { name, edition, path: input.clone(), cfgs: cfgs.into_iter().collect(), test, ..crates::Crate::default() }]
    };
    let std = parser::parse_std(&with_atomics(STD));
    let user = parser::parse_crates(crates, &std);
    if keep_going {
        ast::KEEP_GOING.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let mut gen = Gen::default();
    gen.unchecked = unchecked;
    gen.test = user.testing();
    gen.cx.types = vec![ast::unit(); user.next_id];
    gen.cx.in_scope = user.mods.imported();
    let body = gen.compile(&std.prog, &user.prog);

    let mut head = if bare { "require \"rust\"" } else { names::RUNTIME.trim_end() }.to_string();
    if user.testing() {
        head = format!("{}\n\n{}", head, TESTER.trim_end());
    }
    if body.contains("Rust::Sys.") || body.contains("Rust::Path") {
        head = if bare { format!("{}\nrequire \"os\"", head) } else { format!("{}\n\n{}", head, OS.trim_end()) };
    }
    let text = format!("# frozen_string_literal: true\n\n{}\n\n{}\n", head, body);
    if output.is_empty() {
        print!("{}", text);
    } else if std::fs::write(&output, &text).is_err() {
        eprintln!("error: cannot write {}", output);
        std::process::exit(1);
    }
}
