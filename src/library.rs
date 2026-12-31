// The parts of std that are written in Rust themselves, in src/std/. They are compiled along with
// the user's program, as if it had a `mod std { .. }` at the top, and only what the program
// reaches ends up in the output. Methods marked #[rb("..")] are the bridge to Ruby: templates
// like the ones in std.rsi, usually calling runtime/os.rb.
use crate::ast::LINES;
use crate::lexer::{lex, Tok, T};
use crate::macros::punct;

const FILES: &[(&str, &str)] = &[
    ("alloc", include_str!("std/alloc.rs")),
    ("arch", include_str!("std/arch.rs")),
    ("backtrace", include_str!("std/backtrace.rs")),
    ("env", include_str!("std/env.rs")),
    ("ffi", include_str!("std/ffi.rs")),
    ("fmt", include_str!("std/fmt.rs")),
    ("fs", include_str!("std/fs.rs")),
    ("hash", include_str!("std/hash.rs")),
    ("future", include_str!("std/future.rs")),
    ("heap", include_str!("std/heap.rs")), // see src/heap.rs
    ("hint", include_str!("std/hint.rs")),
    ("intrinsics", include_str!("std/intrinsics.rs")),
    ("io", include_str!("std/io.rs")),
    ("location", include_str!("std/location.rs")), // what only a few ask of one
    ("mem", include_str!("std/mem.rs")),
    ("net", include_str!("std/net.rs")),
    ("os", include_str!("std/os.rs")),
    ("panic", include_str!("std/panic.rs")),
    ("path", include_str!("std/path.rs")),
    ("proc_macro", include_str!("std/proc_macro.rs")),
    ("process", include_str!("std/process.rs")),
    ("num", include_str!("std/num.rs")),
    ("range", include_str!("std/range.rs")),
    ("sync", include_str!("std/sync.rs")),
    ("task", include_str!("std/task.rs")),
    ("thread", include_str!("std/thread.rs")),
    ("time", include_str!("std/time.rs")),
];

pub fn is_lib(name: &str) -> bool {
    name.starts_with("std::")
}

// Types of std's that are written in Ruby: `struct Path;` in src/std/ only declares them.
pub fn native(name: &str) -> &str {
    match name {
        "std::OsStr" | "std::OsString" => "String",
        "std::Handle" => "IO",
        "std::Path" | "std::PathBuf" => "Rust::Path",
        "std::VaList" => "Rust::VaList",
        _ => "",
    }
}

// Small Copy types that never change in place, so that copying one costs nothing.
pub fn is_plain(name: &str) -> bool {
    ["std::Span", "std::Duration", "std::Instant", "std::SystemTime", "std::Ipv4Addr", "std::Ipv6Addr"].contains(&name)
}

// Types of std's with a destructor, and what a program has to mention to get one. A program that
// mentions none of these does not need any code for drops on their account.
pub fn makers(name: &str) -> &[&str] {
    match name {
        "std::File" => &["std::File", "std::OpenOptions"],
        "std::TcpStream" => &["std::TcpStream", "std::TcpListener"],
        "std::UnixStream" => &["std::UnixStream", "std::UnixListener"],
        "std::UnixListener" => &["std::UnixListener"],
        "std::UnixDatagram" => &["std::UnixDatagram"],
        "std::TcpListener" => &["std::TcpListener"],
        "std::UdpSocket" => &["std::UdpSocket"],
        "std::OwnedFd" => &["std::OwnedFd"],
        "std::DropGuard" => &["std::DropGuard"],
        "std::BoxIn" | "std::VecIn" | "std::VecInIter" | "std::Held" => &["new_in", "with_capacity_in", "try_new_in", "std::Given"],
        "std::BufWriter" => &["std::BufWriter", "std::LineWriter"],
        "std::ChildStdin" | "std::ChildStdout" | "std::ChildStderr" | "std::Stdio" => &["std::Command"],
        "std::PipeReader" | "std::PipeWriter" => &["pipe", "std::io::pipe"],
        "std::StdoutLock" | "std::StderrLock" => &["held stream"],
        "std::StdinLock" => &["held stdin"],
        _ => &["drop"],
    }
}

// The library's files come right after std.rsi, which is file 0.
pub fn is_lib_line(line: usize) -> bool {
    line >= LINES && line < (FILES.len() + 1) * LINES
}

pub fn file_names() -> Vec<String> {
    FILES.iter().map(|f| format!("Flame Fusion's own std/{}.rs", f.0)).collect()
}

// Does this file make something of that name, or have an impl about it? That others there mention it is no reason to read it.
fn offers(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let before = &text[text[..at].rfind('\n').map_or(0, |k| k + 1)..at];
        ["struct ", "enum ", "trait ", "type ", "fn ", "const ", "static ", "mod ", "macro_rules! "].iter().any(|w| before.ends_with(w))
            || ["impl", "use ", "!("].iter().any(|w| before.contains(w))
    })
}

// Which of the files a piece of code names: `io::` or `use std::{io, fs}`.
pub fn mentions(toks: &Vec<Tok>, wanted: &mut Vec<usize>) {
    let mut in_use = false;
    for i in 0..toks.len() {
        let t = &toks[i];
        if t.kind == T::Punct {
            match t.text.as_str() {
                ";" => in_use = false,
                "..." => if i > 0 && toks[i - 1].text == ":" {
                    wanted.extend(FILES.iter().position(|f| f.0 == "ffi").filter(|k| !wanted.contains(k))); // a VaList
                },
                _ => {}
            }
            continue;
        }
        let near = in_use || (i + 1 < toks.len() && toks[i + 1].text == "::");
        let name = match t.kind {
            T::Ident => match t.text.as_str() {
                // Of a NonNull: a NonZero.
                "addr" | "map_addr" | "with_addr" | "expose_provenance" => if i > 0 && toks[i - 1].text == "." {
                    "num"
                } else if near {
                    t.text.as_str()
                } else {
                    continue
                },
                "use" => {
                    in_use = true;
                    continue;
                }
                "subslice_range" | "substr_range" => "range",
                "file_as_c_str" => "location",
                "Allocator" | "AllocError" | "Global" | "System" => "alloc",
                "heap" => continue, // comes by itself, if at all: see `library_of`
                "alloc" => continue, // mostly the crate, and of that std.rsi has the rest
                // `hash_map::RandomState` lives in `hash` too.
                "RandomState" | "DefaultHasher" => if near { "hash" } else { continue },
                _ => {
                    // No file has a name with a capital letter.
                    if !near || t.text.as_bytes()[0].is_ascii_uppercase() {
                        continue;
                    }
                    t.text.as_str()
                }
            },
            // c"text" is a std::ffi::CStr.
            T::Str => if t.suffix == "c" { "ffi" } else { continue },
            _ => continue,
        };
        if let Some(k) = FILES.iter().position(|f| f.0 == name) {
            // `std::num::ParseIntError` is not from there: std.rsi has it.
            let last = i + 3 < toks.len() && toks[i + 1].text == "::" && toks[i + 2].kind == T::Ident && toks[i + 3].text != "::";
            if !wanted.contains(&k) && (!last || t.text != name || offers(FILES[k].1, &toks[i + 2].text)) {
                wanted.push(k);
            }
        }
    }
}

// The source of a crate called std, with the files that were mentioned and what they need.
pub fn library_of(wanted: Vec<usize>, krate: usize) -> Vec<Tok> {
    let mut wanted = wanted;
    if !crate::heap::given().is_empty() {
        wanted.extend(FILES.iter().enumerate().filter(|(k, f)| ["alloc", "heap"].contains(&f.0) && !wanted.contains(k)).map(|(k, _)| k).collect::<Vec<_>>());
    }
    let mut out = Vec::new();
    let mut next = 0;
    while next < wanted.len() {
        let k = wanted[next];
        next += 1;
        let mut body = lex(FILES[k].1, krate, (k + 1) * LINES + 1);
        body.pop();
        mentions(&body, &mut wanted);
        out.push(word("pub"));
        out.push(word("mod"));
        out.push(word(FILES[k].0));
        out.push(punct("{", LINES));
        out.extend(body);
        out.push(punct("}", LINES));
    }
    out
}

fn word(text: &str) -> Tok {
    Tok { kind: T::Ident, text: text.to_string(), line: LINES, krate: 0, gap: true, ..Tok::default() }
}

// Is this one of the functions that stand for instructions of `asm!`?
pub fn has_instruction(name: &str) -> bool {
    include_str!("std/arch.rs").split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == name)
}
