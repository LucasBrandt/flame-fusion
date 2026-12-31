// Flame Fusion: feed it rust, get a ruby.
mod ast;
mod bounds;
mod bridge;
mod captures;
mod cuts;
mod codegen;
mod consteval;
mod derived;
mod discards;
mod copies;
mod crates;
mod expand;
mod between;
mod facts;
mod findings;
mod having;
mod heap;
mod infer;
mod layout;
mod leaks;
mod lexer;
mod library;
mod lifetimes;
mod loud;
mod macros;
mod melt;
mod memory;
mod modules;
mod names;
mod options;
mod parser;
mod prelude;
mod places;
mod pretty;
mod program;
mod questions;
mod select;
mod tokens;
mod trim;
mod typename;
mod types;
mod unicode;
mod widths;

use std::io::IsTerminal;
use std::rc::Rc;
use std::collections::HashSet;

use codegen::Gen;
use names::RUNTIME;
use prelude::Missing;

const STD: &str = include_str!("std.rsi");

const FROZEN: &str = "# frozen_string_literal: true\n";

// Before a large program that needs a large stack. Ruby reads all of a file before it does anything, and `Rust.run` can only then
// start it again; this way that comes first, and the program is read once.
const RESTART: &str = r#"# Ruby gets a larger stack only when it starts, so this starts twice. What is below __END__ is not read before the second time.
abort $0 + " needs Ruby 3.4 or newer, and this is Ruby " + RUBY_VERSION if RUBY_VERSION.to_f < 3.4
if __FILE__ == $0 && !ENV["RUBY_THREAD_VM_STACK_SIZE"] && File.file?(__FILE__)
  require "rbconfig"
  exec({ "RUBY_THREAD_VM_STACK_SIZE" => "268435456", "RUBY_THREAD_MACHINE_STACK_SIZE" => "268435456" }, RbConfig.ruby, "--disable-gems", __FILE__, *ARGV)
end
below = __FILE__ == $0 ? Object.send(:remove_const, :DATA) : File.open(__FILE__).tap { |file| nil until file.gets == "__END__\n" }
$below = below.set_encoding("UTF-8").read, __LINE__ + 3
RubyVM::InstructionSequence.compile($below[0], __FILE__, File.expand_path(__FILE__), $below[1]).eval
__END__
"#;
const LARGE: usize = 300_000;

// Before a program that goes straight on to Ruby. That keeps no text of what it has read, and a panic has to look up where it was.
const PIPED: &str = r#"# Ruby is not going to know the text of what it reads from a pipe. What is below __END__ is left for the program itself.
below = __FILE__ == $0 ? Object.send(:remove_const, :DATA) : File.open(__FILE__).tap { |file| nil until file.gets == "__END__\n" }
$below = below.set_encoding("UTF-8").read, __LINE__ + 3
RubyVM::InstructionSequence.compile($below[0], __FILE__, File.expand_path(__FILE__), $below[1]).eval
__END__
"#;

const USAGE: &str = "usage: fuse [options] file.rs      prints it as Ruby, to run with `ruby`
       fuse [options] Cargo.toml   a package, or its directory: see fuse-cargo --help

  -o FILE       write the Ruby there instead of stdout
  --test        write a program that runs the #[test] functions
  --edition N   2015, 2018, 2021 (the default) or 2024
  --cfg SPEC    turn on a cfg: name or name=\"value\"
  --keep-going  leave code that cannot be compiled to fail when it runs
  --full-runtime  include all of the runtime, not just what the program can reach
  --bare        leave out the runtime; the output does `require \"rust\"` instead
  --panic abort  end the program at the first panic, as with `panic = \"abort\"` in a profile
  -g            a backtrace says for every function which line it was in, and not only its name
  --unchecked   integers that overflow wrap around, as after `cargo build --release`";

fn refuse(why: &str) -> ! {
    eprintln!("error: {}; fuse --help says what there is", why);
    std::process::exit(2)
}

// A file of the runtime, as a part of something that says once and for all that its strings are frozen.
fn unframed(text: &str) -> &str {
    text.trim_start_matches(FROZEN).trim()
}

// std.rsi describes the atomics once, and pointers; every width and kind gets its own copy. In a `fine` program most methods of a
// raw pointer give back one of the same kind, K, and not just any.
fn expand(text: &str, fine: bool) -> String {
    let mut text = text.to_string();
    let mut list: Vec<(&str, &str)> = vec![("I8", "i8"), ("I16", "i16"), ("U16", "u16"), ("I32", "i32"), ("U32", "u32"), ("I64", "i64"), ("U64", "u64"), ("Usize", "usize"), ("Isize", "isize"), ("Bool", "bool"), ("U8", "u8")];
    for (head, name) in [("impl Atomic_ {", "Atomic"), ("#[cfg(low)]\nimpl<T> Pointer_<T> {", "")] {
        let start = text.find(head).unwrap();
        let end = start + text[start..].find("\n}\n").unwrap() + 3;
        let block = text[start..end].to_string();
        let mut out = text[..start].to_string();
        for (suffix, ty) in &list {
            out.push_str(&block.replace("Atomic_", &format!("{}{}", name, suffix)).replace("_T_", ty).replace("Pointer_<T>", ty).replace("Pointer_<U>", &ty.replace('T', "U")));
        }
        out.push_str(&text[end..]);
        text = out;
        list = vec![("", "*mut T"), ("", "NonNull<T>")];
    }
    if fine {
        for of in ["T", "[T]"] {
            while let Some(start) = text.find(&format!("impl<T> *mut {} {{", of)) {
                let end = start + text[start..].find("\n}\n").unwrap();
                let lines: Vec<String> = text[start..end].lines().map(|l| {
                    if l.contains(" cast_mut(") || l.contains(" cast_const(") { l.to_string() } else { l.replace("impl<T>", "impl<T, K>").replace("*mut ", "*K ") }
                }).collect();
                text.replace_range(start..end, &lines.join("\n"));
            }
        }
    }
    text
}

fn compile(std: &mut parser::Parser, user: &parser::Parser, says_names: bool, unchecked: bool, lines: bool, keep_going: bool, known: &HashSet<String>, wanted: &mut Vec<infer::Wanted>) -> Gen {
    let mut gen = Gen::default();
    gen.cx.low = user.low;
    gen.says_names = says_names;
    gen.cx.fine = types::is_fine();
    gen.cx.tells = std::env::var("FLAME_FUSION_UNSETTLED").is_ok();
    gen.test = user.testing();
    gen.cx.in_scope = user.names.imported();
    gen.cx.names = Rc::clone(&user.names);
    gen.unchecked = unchecked;
    gen.release = unchecked;
    gen.lines = lines;
    gen.aborts = user.names.crates[user.names.main].cfgs.contains("panic=\"abort\"");
    gen.crate_name = user.names.crates[user.names.main].name.replace("-", "_");
    gen.found = findings::Findings::new(known.clone());
    gen.cx.unsaid_in.replace(wanted.clone());
    gen.cx.shots = gen.found.is_known_for_all("iterators of one");
    gen.cx.iter_kinds = gen.cx.shots;
    gen.cx.holds_boxes = gen.found.is_known_for_all("boxes");
    gen.cx.unread = std.unread();
    gen.cx.types = vec![ast::unit(); std.next_id];
    // With --keep-going a failure unwinds; one that nothing caught on the way ends here.
    ast::KEEP_GOING.store(keep_going, std::sync::atomic::Ordering::Relaxed);
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| gen.compile(&std.prog, &user.prog)));
    ast::KEEP_GOING.store(false, std::sync::atomic::Ordering::Relaxed);
    match done {
        Ok(text) => {
            gen.output = text;
        }
        Err(why) => {
            if let Some(types::Finer(how)) = why.downcast_ref::<types::Finer>() {
                gen.wants_fine = *how;
                gen.complete = true;
                return gen;
            }
            if why.is::<infer::Unsaid>() {
                *wanted = gen.cx.unsaid_in.take();
                if std::env::var("FLAME_FUSION_MISSED").is_ok() {
                    eprintln!("compiled again for the types in {}", wanted.iter().map(|w| if w.failed { "?" } else { w.key.as_str() }).collect::<Vec<_>>().join(", "));
                }
                return compile(std, user, says_names, unchecked, lines, keep_going, known, wanted);
            }
            if let Some(Missing(name)) = why.downcast_ref::<Missing>() {
                if std::env::var("FLAME_FUSION_MISSED").is_ok() {
                    eprintln!("looked up late: {}", name);
                }
                std.read_late(&[name.clone()].into_iter().collect());
                return compile(std, user, says_names, unchecked, lines, keep_going, known, wanted);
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

// `fuse path/to/Cargo.toml` is the business of fuse-cargo, which calls this program back.
fn build_package(args: &Vec<String>) -> ! {
    let me = std::env::current_exe().unwrap_or_default();
    let dir = me.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let tools = [dir.join("fuse-cargo"), dir.join("../../bin/fuse-cargo")];
    let Some(tool) = tools.iter().find(|t| t.is_file()) else {
        eprintln!("error: fuse-cargo is not next to {}", me.display());
        std::process::exit(1)
    };
    let mut command = std::process::Command::new("ruby");
    command.arg(tool).arg("build").args(args);
    if !args.iter().any(|a| a == "-o") {
        command.args(["-o", "-"]);
    }
    match command.env("FLAME_FUSION", &me).status() {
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
    let mut full = std::env::var("FLAME_FUSION_FULL_RUNTIME").is_ok();
    let mut also = String::new();
    let mut unchecked = false;
    let mut lines = false;
    let mut aborts = false;
    let mut test = false;
    let mut plan = false;
    let mut keep_going = false;
    let mut edition = 2021;
    let mut cfgs = Vec::new();
    let mut low = false;
    let mut boxes = false;
    let mut fine = 0;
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
                for (name, text) in RUNTIME {
                    println!("= {}", name);
                    trim::audit(text);
                }
                trim::audit_lists();
                return;
            }
            "--unchecked" => unchecked = true,
            "-g" => lines = true,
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
            "--notes" => notes = args.next().unwrap_or_default(), // for fuse-cargo: where to write which files and variables this depends on
            "--keep-going" => keep_going = true,
            "--edition" => edition = args.next().unwrap_or_default().parse().unwrap_or(0),
            "--cfg" => cfgs.push(args.next().unwrap_or_default()),
            "--audit" => audit = true, // for dev/check
            "--low" => low = true, // for testing: treat any program as one that looks at memory
            "--boxes" => (low, boxes) = (true, true), // the same, and one that asks where the number in a Box is
            "--named" => fine = types::NAMED, // see `types::finer`
            "--apart" => fine = types::APART,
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
    let mut bridge = bridge::Bridge::default();
    let (mut gen, testing, about) = loop {
        ast::forget_files();
        low = low || fine > 0;
        types::set_fine(fine);
        let mut std = prelude::parse_std(expand(STD, fine > 0), low);
        let mut user = parser::parse_crates(crates.clone(), &mut std, bridge);
        bridge = std::mem::take(&mut user.bridge);
        if user.looks_low && !low && !user.low {
            low = true;
            continue;
        }
        if heap::given().is_empty() && heap::has_say(&user.prog) {
            if !user.testing() {
                heap::refuse_elsewhere(user.prog.allocator.unwrap());
            }
            heap::set_given(&user.prog.global);
            low = true;
            continue;
        }
        if user.prog.any_memory && user.prog.own_memory && !types::any_memory() {
            types::set_any_memory();
            low = true;
            continue;
        }
        low = user.low;
        std.next_id = user.next_id;
        let says_names = user.words.contains("PhantomData") || user.words.contains("MaybeUninit");
        std.read_late(&if audit { HashSet::new() } else { std::mem::take(&mut user.words) });
        let mut known: HashSet<String> = if boxes { HashSet::from(["boxes".to_string()]) } else { HashSet::new() };
        let mut wanted = Vec::new();
        let mut gen = compile(&mut std, &user, says_names, unchecked, lines, keep_going, &known, &mut wanted);
        while !gen.complete {
            let more = gen.found.into_wanted();
            if std::env::var("FLAME_FUSION_MISSED").is_ok() {
                eprintln!("compiled again for {:?}", more.difference(&known).collect::<Vec<_>>());
            }
            known.extend(more);
            gen = compile(&mut std, &user, says_names, unchecked, lines, keep_going, &known, &mut wanted);
        }
        if audit {
            let unknown: Vec<String> = gen.cx.sigs.iter().filter(|s| !discards::is_known(s)).map(|s| format!("{}::{}", s.owner, s.name)).collect();
            if !unknown.is_empty() {
                eprintln!("nobody has checked what these drop, see src/discards.rs: {}", unknown.join(", "));
                std::process::exit(1);
            }
        }
        if gen.wants_fine > 0 {
            fine = gen.wants_fine;
            continue;
        }
        if low || !gen.wants_low {
            // (A macro crate without any macros is one, too.)
            break (gen, user.testing(), if user.serves() { bridge::header(&user.exports) + "\n" } else { String::new() });
        }
        low = true;
    };
    let body = std::mem::take(&mut gen.output);
    let trees = gen.trees && gen.loud_order;
    let restarts = (gen.recursive || testing) && !bare && !full;

    let needed = |part: &str| match part {
        "memory" => low,
        "test" => testing,
        "iters" => gen.found.is_known("iterators"),
        "drops" => gen.tidies,
        "sort" => trees || gen.sorts || gen.orders_differ(),
        "closures" => gen.owning_iters && body.contains("Rust.owning("),
        "folds" => ["Rust::OwnIter", ".on_loan", ".housed", ".unhoused"].iter().any(|w| body.contains(w)),
        "zips" => gen.numbers || body.contains(".zip("), // (also in what is written in src/std)
        "selves" => gen.odd_order,
        "orders" => gen.orders_differ(),
        "refresh" => body.contains("Rust.refresh"),
        "cells" => ["Rust.refresh", ".join_cells(", ".cells(", "successors("].iter().any(|w| body.contains(w)), // (`Rust.blame`)
        "btree" => trees,
        "growth" => gen.asks_capacity,
        "heap" => gen.asked,
        "os" => body.contains("Rust::Sys.") || body.contains("Rust::Path"),
        _ => true,
    };
    let mut head = String::new();
    for (name, text) in RUNTIME.iter().filter(|(name, _)| needed(name)) {
        if !head.is_empty() {
            head.push_str("\n\n");
        }
        head.push_str(&if bare { format!("require \"{}\"", name) } else { unframed(text).to_string() });
        if *name == "iters" && gen.found.is_known("untraced iterators") {
            head.push_str("\n\nRust::Iter.untraced = true");
        }
    }
    if low && gen.empties && !gen.asks_capacity {
        head.push_str("\n\nRust::Mem.roomy = true if defined?(Rust::Mem)");
    }
    // `puts` writes whole lines, anything else may leave one unfinished.
    if body.contains("$stdout") || body.contains("STDOUT") || body.replace("$stderr.print", "").contains("print \"") {
        head.push_str("\n\n$stdout.extend(Rust::ByLine)");
    }
    if !also.is_empty() && std::fs::write(&also, format!("{}{}\n{}\n\n{}\n", FROZEN, about, head, body)).is_err() {
        eprintln!("error: cannot write {}", also);
        std::process::exit(1);
    }
    if !bare && !full {
        head = trim::trim(&head, &body);
    }
    let mut text = format!("{}{}\n{}\n\n{}\n", FROZEN, about, head, body);
    if restarts && text.len() > LARGE {
        text.insert_str(0, RESTART);
    } else if output.is_empty() && body.contains("Rust.places ") && std::fs::metadata("/dev/stdout").is_ok_and(|to| !to.is_file()) && !std::io::stdout().is_terminal() {
        text.insert_str(0, PIPED);
    }
    if output.is_empty() {
        print!("{}", text);
    } else if std::fs::write(&output, &text).is_err() {
        eprintln!("error: cannot write {}", output);
        std::process::exit(1);
    }
    if !notes.is_empty() {
        let used = ast::USED.lock().unwrap().iter().map(|l| format!("{}\n", l.replace("\n", "\\n"))).collect::<String>();
        let _ = std::fs::write(&notes, used);
    }
}
