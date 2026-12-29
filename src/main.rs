// Verneuil: feed it rust, get a ruby.
mod ast;
mod bounds;
mod bridge;
mod captures;
mod codegen;
mod consteval;
mod discards;
mod copies;
mod crates;
mod expand;
mod facts;
mod infer;
mod layout;
mod lexer;
mod library;
mod loud;
mod macros;
mod memory;
mod modules;
mod names;
mod options;
mod parser;
mod prelude;
mod places;
mod pretty;
mod program;
mod select;
mod tokens;
mod trim;
mod typename;
mod widths;

use std::rc::Rc;
use std::collections::HashSet;

use codegen::Gen;
use prelude::Missing;

const TESTER: &str = include_str!("../runtime/test.rb");
const OS: &str = include_str!("../runtime/os.rb");
const MEMORY: &str = include_str!("../runtime/memory.rb");
const GROWTH: &str = include_str!("../runtime/growth.rb");
const DROPS: &str = include_str!("../runtime/drops.rb");
const ITERS: &str = include_str!("../runtime/iters.rb");
const TREES: &str = include_str!("../runtime/btree.rb");
const SORT: &str = include_str!("../runtime/sort.rb");
const ORDERS: &str = include_str!("../runtime/orders.rb");
const STD: &str = include_str!("std.rsi");

const FROZEN: &str = "# frozen_string_literal: true\n";

const USAGE: &str = "usage: verneuil [options] file.rs      prints it as Ruby, to run with `ruby`
       verneuil [options] Cargo.toml   a package, or its directory: see verneuil-cargo --help

  -o FILE       write the Ruby there instead of stdout
  --test        write a program that runs the #[test] functions
  --edition N   2015, 2018, 2021 (the default) or 2024
  --cfg SPEC    turn on a cfg: name or name=\"value\"
  --keep-going  leave code that cannot be compiled to fail when it runs
  --full-runtime  include all of the runtime, not just what the program can reach
  --bare        leave out the runtime; the output does `require \"rust\"` instead
  --panic abort  end the program at the first panic, as with `panic = \"abort\"` in a profile
  --unchecked   integers that overflow wrap around, as after `cargo build --release`";

fn refuse(why: &str) -> ! {
    eprintln!("error: {}; verneuil --help says what there is", why);
    std::process::exit(2)
}

// A file of the runtime, as a part of something that says once and for all that its strings are frozen.
fn unframed(text: &str) -> &str {
    text.trim_start_matches(FROZEN).trim()
}

// std.rsi describes the atomics once, and pointers; every width and kind gets its own copy.
fn expand(text: &str) -> String {
    let mut text = text.to_string();
    let mut list: Vec<(&str, &str)> = vec![("I8", "i8"), ("I16", "i16"), ("U16", "u16"), ("I32", "i32"), ("U32", "u32"), ("I64", "i64"), ("U64", "u64"), ("Usize", "usize"), ("Isize", "isize"), ("Bool", "bool"), ("U8", "u8")];
    for (head, name) in [("impl Atomic_ {", "Atomic"), ("#[cfg(low)]\nimpl<T> Pointer_<T> {", "")] {
        let start = text.find(head).unwrap();
        let end = start + text[start..].find("\n}\n").unwrap() + 3;
        let block = text[start..end].to_string();
        let mut out = text[..start].to_string();
        for (suffix, ty) in &list {
            out.push_str(&block.replace("Atomic_", &format!("{}{}", name, suffix)).replace("_T_", ty).replace("Pointer_<T>", ty));
        }
        out.push_str(&text[end..]);
        text = out;
        list = vec![("", "*mut T"), ("", "NonNull<T>")];
    }
    text
}

fn compile(std: &mut parser::Parser, user: &parser::Parser, unchecked: bool, keep_going: bool, placed: &HashSet<String>) -> Gen {
    let mut gen = Gen::default();
    gen.cx.low = user.low;
    gen.cx.tells = std::env::var("VERNEUIL_UNSETTLED").is_ok();
    gen.test = user.testing();
    gen.cx.in_scope = user.names.imported();
    gen.cx.names = Rc::clone(&user.names);
    gen.unchecked = unchecked;
    gen.release = unchecked;
    gen.aborts = user.names.crates[user.names.main].cfgs.contains("panic=\"abort\"");
    gen.crate_name = user.names.crates[user.names.main].name.replace("-", "_");
    gen.placed = placed.clone();
    gen.cx.unread = std.unread();
    gen.cx.types = vec![ast::unit(); std.next_id];
    // With --keep-going a failure unwinds; one that nothing caught on the way ends here.
    ast::KEEP_GOING.store(keep_going, std::sync::atomic::Ordering::Relaxed);
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| gen.compile(&std.prog, &user.prog)));
    ast::KEEP_GOING.store(false, std::sync::atomic::Ordering::Relaxed);
    match done {
        Ok(text) => {
            gen.output = text;
            gen.starts_over();
        }
        Err(why) => {
            if let Some(Missing(name)) = why.downcast_ref::<Missing>() {
                if std::env::var("VERNEUIL_MISSED").is_ok() {
                    eprintln!("looked up late: {}", name);
                }
                std.read_late(&[name.clone()].into_iter().collect());
                return compile(std, user, unchecked, keep_going, placed);
            }
            eprintln!("error: {}", why.downcast_ref::<String>().cloned().unwrap_or("the compiler panicked".to_string()));
            std::process::exit(1)
        }
    }
    gen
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
    // What `rustc --print cfg` says of a machine like this one.
    let features = match (os, arch) {
        ("macos", "aarch64") => "aes crc dit dotprod dpb dpb2 fcma fhm flagm fp16 frintts jsconv lor lse neon paca pacg pan pmuv3 ras rcpc rcpc2 rdm sb sha2 sha3 ssbs vh",
        (_, "aarch64") => "neon",
        ("macos", "x86_64") => "cmpxchg16b fxsr sse sse2 sse3 sse4.1 ssse3 x87",
        (_, "x86_64") => "fxsr sse sse2 x87",
        _ => "",
    };
    out.extend(features.split_whitespace().map(|f| format!("target_feature=\"{}\"", f)));
    out
}

// `verneuil path/to/Cargo.toml` is the business of verneuil-cargo, which calls this program back.
fn build_package(args: &Vec<String>) -> ! {
    let me = std::env::current_exe().unwrap_or_default();
    let dir = me.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let tools = [dir.join("verneuil-cargo"), dir.join("../../bin/verneuil-cargo")];
    let Some(tool) = tools.iter().find(|t| t.is_file()) else {
        eprintln!("error: verneuil-cargo is not next to {}", me.display());
        std::process::exit(1)
    };
    let mut command = std::process::Command::new("ruby");
    command.arg(tool).arg("build").args(args);
    if !args.iter().any(|a| a == "-o") {
        command.args(["-o", "-"]);
    }
    match command.env("VERNEUIL", &me).status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("error: cannot run ruby: {}", e);
            std::process::exit(1)
        }
    }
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

// Types within types within types: what crates nest is deeper than the stack a program starts with.
fn main() {
    let hand = std::thread::Builder::new().stack_size(1 << 30).spawn(work);
    if hand.map_or(true, |h| h.join().is_err()) {
        std::process::exit(101);
    }
}

fn work() {
    let mut input = String::new();
    let mut notes = String::new();
    let mut output = String::new();
    let mut bare = false;
    let mut full = std::env::var("VERNEUIL_FULL_RUNTIME").is_ok();
    let mut also = String::new();
    let mut unchecked = false;
    let mut aborts = false;
    let mut test = false;
    let mut plan = false;
    let mut keep_going = false;
    let mut edition = 2021;
    let mut cfgs = Vec::new();
    let mut grows = false;
    let mut trees = false;
    let mut shows = false;
    let mut untraced = false;
    let mut sorts = false;
    let mut orders = false;
    let mut tidies = false;
    let mut low = false;
    let mut audit = false;
    let all: Vec<String> = std::env::args().skip(1).collect();
    if all.iter().any(|a| !a.starts_with('-') && (a.ends_with("Cargo.toml") || std::path::Path::new(a).is_dir())) {
        build_package(&all);
    }
    let mut args = all.into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--bare" => bare = true,
            "--full-runtime" => full = true,
            "--also-full" => also = args.next().unwrap_or_default(), // for tests/run: the same with the full runtime, to this file
            "--audit-runtime" => { // for dev/reach
                for (name, text) in [("rust", names::RUNTIME), ("memory", MEMORY), ("test", TESTER), ("iters", ITERS), ("drops", DROPS), ("sort", SORT), ("orders", ORDERS), ("btree", TREES), ("growth", GROWTH), ("os", OS)] {
                    println!("= {}", name);
                    trim::audit(text);
                }
                trim::audit_lists();
                return;
            }
            "--unchecked" => unchecked = true,
            "--panic" => match args.next().unwrap_or_default().as_str() {
                "abort" => aborts = true,
                "unwind" => aborts = false,
                _ => refuse("--panic is `abort` or `unwind`"),
            },
            "-h" | "--help" => {
                println!("{}", USAGE);
                return;
            }
            "--test" => test = true,
            "--plan" => plan = true,
            "--notes" => notes = args.next().unwrap_or_default(), // for verneuil-cargo: what to remember for the next time
            "--keep-going" => keep_going = true,
            "--edition" => edition = args.next().unwrap_or_default().parse().unwrap_or(0),
            "--cfg" => cfgs.push(args.next().unwrap_or_default()),
            "--audit" => audit = true, // for dev/check
            "--low" => low = true, // for testing: treat any program as one that looks at memory
            "-o" => output = args.next().unwrap_or_default(),
            _ if a.starts_with('-') => refuse(&format!("there is no option {}", a)),
            _ if !input.is_empty() => refuse(&format!("one file at a time: {} or {}? Its `mod`s are found without being named here", input, a)),
            _ => input = a,
        }
    }
    if input.is_empty() {
        eprintln!("{}", USAGE);
        std::process::exit(2);
    }
    if ![2015, 2018, 2021, 2024].contains(&edition) {
        refuse("--edition is 2015, 2018, 2021 or 2024");
    }

    let crates = if plan { crates::read_plan(&read(&input)) } else {
        cfgs.extend(host_cfgs());
        if aborts {
            cfgs.retain(|c| c != "panic=\"unwind\"");
            cfgs.push("panic=\"abort\"".to_string());
        }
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
    // Some things only show while compiling: that this program looks at memory, or that references
    // to some type need an identity. Then it starts over, knowing that.
    let mut testing = false;
    let mut bridge = bridge::Bridge::default();
    let mut exports = Vec::new();
    let before: Vec<String> = std::fs::read_to_string(&notes).unwrap_or_default().lines().map(|l| l.to_string()).collect();
    let mut found: Vec<String> = Vec::new();
    let body = loop {
        ast::forget_files();
        let mut std = prelude::parse_std(expand(STD), low);
        let mut user = parser::parse_crates(crates.clone(), &mut std, bridge);
        bridge = std::mem::take(&mut user.bridge);
        exports = std::mem::take(&mut user.exports);
        testing = user.testing();
        if user.looks_low && !low && !user.low {
            low = true;
            continue;
        }
        low = user.low;
        std.next_id = user.next_id;
        std.read_late(&if audit { HashSet::new() } else { std::mem::take(&mut user.words) });
        // The last time may have left word. It only holds if this comes to the very same.
        let mut placed: HashSet<String> = before.iter().filter_map(|l| l.strip_prefix("placed ").map(|k| k.to_string())).collect();
        if before.iter().any(|l| l == "low") != low {
            placed.clear();
        }
        let mut gen = compile(&mut std, &user, unchecked, keep_going, &placed);
        if !placed.is_empty() && gen.wants_placed != placed {
            placed.clear();
            gen = compile(&mut std, &user, unchecked, keep_going, &placed);
        }
        while !gen.wants_placed.is_subset(&placed) {
            if std::env::var("VERNEUIL_MISSED").is_ok() {
                eprintln!("compiled again for {:?}", gen.wants_placed.difference(&placed).collect::<Vec<_>>());
            }
            placed.extend(gen.wants_placed);
            gen = compile(&mut std, &user, unchecked, keep_going, &placed);
        }
        if audit {
            let unknown: Vec<String> = gen.cx.sigs.iter().filter(|s| !discards::is_known(s)).map(|s| format!("{}::{}", s.owner, s.name)).collect();
            if !unknown.is_empty() {
                eprintln!("nobody has checked what these drop, see src/discards.rs: {}", unknown.join(", "));
                std::process::exit(1);
            }
        }
        found = placed.iter().map(|k| format!("placed {}\n", k)).collect();
        found.sort();
        shows = placed.contains("iterators");
        untraced = placed.contains("untraced iterators");
        trees = gen.trees && gen.loud_order;
        grows = gen.asks_capacity;
        sorts = trees || gen.sorts || gen.orders_differ();
        orders = gen.orders_differ();
        tidies = gen.tidies;
        if low || !gen.wants_low {
            break gen.output;
        }
        low = true;
    };

    let mut head = if bare { "require \"rust\"" } else { unframed(names::RUNTIME) }.to_string();
    if low {
        head.push_str("\n\n");
        head.push_str(if bare { "require \"memory\"" } else { unframed(MEMORY) });
    }
    if testing {
        head = format!("{}\n\n{}", head, unframed(TESTER));
    }
    if shows {
        head = if bare { format!("{}\nrequire \"iters\"", head) } else { format!("{}\n\n{}", head, ITERS.trim_end()) };
        if untraced {
            head.push_str("\n\nRust::Iter.untraced = true");
        }
    }
    if tidies {
        head = if bare { format!("{}\nrequire \"drops\"", head) } else { format!("{}\n\n{}", head, unframed(DROPS)) };
    }
    if sorts {
        head = if bare { format!("{}\nrequire \"sort\"", head) } else { format!("{}\n\n{}", head, unframed(SORT)) };
    }
    if orders {
        head = if bare { format!("{}\nrequire \"orders\"", head) } else { format!("{}\n\n{}", head, ORDERS.trim_end()) };
    }
    if trees {
        head = if bare { format!("{}\nrequire \"btree\"", head) } else { format!("{}\n\n{}", head, TREES.trim_end()) };
    }
    if grows {
        head = if bare { format!("{}\nrequire \"growth\"", head) } else { format!("{}\n\n{}", head, unframed(GROWTH)) };
    }
    if body.contains("Rust::Sys.") || body.contains("Rust::Path") {
        head = if bare { format!("{}\nrequire \"os\"", head) } else { format!("{}\n\n{}", head, unframed(OS)) };
    }
    // `puts` writes whole lines, anything else may leave one unfinished.
    if body.contains("$stdout") || body.contains("STDOUT") || body.replace("$stderr.print", "").contains("print \"") {
        head.push_str("\n\n$stdout.extend(Rust::ByLine)");
    }
    let about = if exports.is_empty() { String::new() } else { format!("{}\n", bridge::header(&exports)) };
    if !also.is_empty() && std::fs::write(&also, format!("{}{}\n{}\n\n{}\n", FROZEN, about, head, body)).is_err() {
        eprintln!("error: cannot write {}", also);
        std::process::exit(1);
    }
    if !bare && !full {
        head = trim::trim(&head, &body);
    }
    let text = format!("{}{}\n{}\n\n{}\n", FROZEN, about, head, body);
    if output.is_empty() {
        print!("{}", text);
    } else if std::fs::write(&output, &text).is_err() {
        eprintln!("error: cannot write {}", output);
        std::process::exit(1);
    }
    if !notes.is_empty() {
        let used = ast::USED.lock().unwrap().iter().map(|l| format!("{}\n", l.replace("\n", "\\n"))).collect::<String>();
        let _ = std::fs::write(&notes, format!("{}{}{}", if low { "low\n" } else { "" }, found.concat(), used));
    }
}
