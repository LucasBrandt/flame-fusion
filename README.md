# Verneuil

Compiles Rust to Ruby.

It started as a dare, and nobody has said stop. You write memory-safe, zero-cost, fearlessly concurrent Rust; Verneuil
turns it into Ruby, which was never asked. It is named after Auguste Verneuil, who worked out how to make rubies from a
pile of oxide powder.

You need Ruby 3.4 or later, and this repository. You do not need Rust: the compiler is written in Rust, but
`bin/verneuil` is the compiler after it compiled itself, to Ruby.

## One file

```
$ cat words.rs
use std::io::{self, BufRead};

fn main() {
    let mut words = 0;
    for line in io::stdin().lock().lines() {
        words += line.unwrap().split_whitespace().count();
    }
    println!("{words} words");
}
$ bin/verneuil words.rs -o words.rb
$ echo "one two three" | ruby words.rb
3 words
```

`words.rb` is an ordinary Ruby script that needs nothing else. It begins with the part of the runtime that your program
can reach, a few thousand lines here; your program is at the end. Without `-o` the Ruby goes to stdout. (Piping that
straight into `ruby` works for small things. A program that reads stdin or recurses deeply wants to be a file.)

- A file is read as edition 2021, unless you say `--edition 2024` (or 2018, or 2015).
- `--test` makes a program that runs the `#[test]` functions: `bin/verneuil --test x.rs -o x.rb && ruby x.rb`. It takes
  the arguments that `cargo test` takes after `--`.
- Integer overflow panics, as in a debug build. `--unchecked` makes it wrap, as in a release build.
- `--bare` leaves the runtime out, which is nicer to read; run the result with `ruby -I runtime`.
- `--help` has the rest.

## A package

```
bin/verneuil-cargo run path/to/package -- its arguments
bin/verneuil-cargo test path/to/package
bin/verneuil-cargo build path/to/package -o out.rb
```

This reads `Cargo.toml`, workspaces and features included, and downloads the crates it needs from crates.io, checked
against the index. They go to `~/.cache/verneuil` (or `$VERNEUIL_HOME`), what is made of your package to
`target/verneuil`. If there is a `Cargo.lock`, its versions are used. If not, you get the newest that fit, and no
`Cargo.lock` is written.

Sooner or later you will meet this:

```
error: serde 1.0.230 has a build script, a program that wants to run on this computer before the crate is compiled:
  ...
Look at it, then allow it with --build-scripts, or --build-code if it is about procedural macros too.
```

Most of what is downloaded is only read. Two things have to *run* on your machine while your program is compiled, with
all that you may do there: build scripts (`build.rs`) and procedural macros (`#[derive(Serialize)]` is one). Cargo runs
them without a word. Verneuil asks first, because you may have come to compile a program, not to run
a stranger's:

- `--build-scripts` lets build scripts run, your own included.
- `--build-code` lets those run, and procedural macros from crates.io.
- Procedural macros in your own package, or next to it, need no permission if they use nothing from crates.io.

So for anything with `serde` in it: `bin/verneuil-cargo run --build-code path/to/package`. The first time takes
about half a minute, because the macros are themselves compiled to Ruby. Then they are kept, for all your packages. After that a
program is compiled again only if something it is made of has changed.

## What it looks like

```rust
impl Area for Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { r } => PI * r * r,
            Shape::Rect { w, h } => w * h,
        }
    }
}
let n: i32 = part.trim().parse()?;
```

```ruby
def area
  case self
  in Shape::Circle[r:] then (Math::PI * r) * r
  in Shape::Rect[w:, h:] then w * h
  end
end
n = part.trim.parse(:i32).try { |e| return Err[e] }
```

## What works

The aim is that a program which compiles does exactly what it does under rustc: what it prints, in which order things are
dropped, the text and place of a panic, the exit code. That covers generics, traits and trait objects, closures,
iterators, `Drop`, `Rc` and `RefCell`, pattern matching, `macro_rules!`, procedural macros, threads and channels, `async`,
files, processes, sockets, a good deal of `unsafe`, and most of stable `std`. The compiler is itself such a program:
compiled by itself, it produces itself, byte for byte.

How far that aim is met, on 29 December 2026, with rustc 1.101.0, on macOS on ARM:

| | same as rustc | refused | wrong |
|---|---|---|---|
| Examples in the documentation of `std` | 3263 of 3272 | 9 | 0 |
| rustc's own `tests/ui`, those that run | 2945 of 3044 | 64 | 35 |
| Tests of `core`, `alloc` and `std` | 3220 of 3259 | 24 | 15 |

"Refused" means that Verneuil said it cannot do this, mostly at compile time, a few times when the program got
there. "Wrong" is everything else that differed, from another line in a backtrace to a crash to a wrong answer. Each failure is
listed in `dev/docs.failing`, `dev/ui.failing` or `dev/libtests.failing`, with the current score on the first line.

Before you are impressed:

- Only tests that a stable rustc accepts are counted. Of the library's tests that leaves out about a third.
- These are the tests we have been staring at. Your program is not among them. When we last wrote 40 new programs of a few
  hundred lines each, with nothing but `std`, and tried them once, 35 were right, 1 was refused, and 4 crashed. The next 40
  will find something, too.
- Nobody has measured this on Linux. Files, processes and sockets are written for Unix only, so Windows is out.

## What it refuses

- **Anything it has not learned.** `error: cannot find ..., or Verneuil has not learned it yet` is meant literally.
  `src/std.rsi` lists the library's signatures, each with the Ruby it turns into, and `src/std/` has the parts that are written in Rust.
  A missing method is often one line in the former.
- **Inline assembly** and `std::arch`, but for a few instructions of aarch64. There is no assembler in Ruby.
- **Allocators of your own.** Ruby makes its objects its own way.
- The size of some types, and a few questions about type names and lifetimes that only rustc can answer.

`--keep-going` compiles everything else, and leaves what was refused to fail when, or if, it runs.

It does *not* refuse incorrect Rust. There is no borrow checker, and types are not checked much. Verneuil assumes that your
program compiles with rustc; if it does not, you get Ruby.

## What is known to differ

- **Speed.** It is as fast as Ruby, which is not what people usually mention first about Rust. A sieve of
  two million numbers took 5 ms from rustc, optimized, and 350 ms from us.
- Threads are Ruby's, and take turns. Results are the same, speedups are not.
- `HashMap` and `HashSet` iterate in the order things went in. Rust's order is random each time, so do not rely on either.
- With `RUST_BACKTRACE=1` a backtrace names the functions and closures of the program, as rustc's does, and with `-g` also says which
  line each was in. What it shows of the standard library is less.
- A couple of dozen smaller things, most with a program that shows it, under "Known differences from rustc" in
  [HACKING.md](HACKING.md). If a program goes wrong silently and is not in that list, that is a bug, and we would like to have it.

## How the awkward parts work

- **Generics** are compiled once per set of concrete types, like rustc does. If every version
  comes out as the same Ruby, only one is kept. If not, you get `largest_i32` and `largest_f64`.
- **Drop** runs where Rust would run it: moves clear the variable, and `ensure` does the rest,
  including during a panic. Programs that never notice a drop get no extra code.
- **`&mut`** to a struct or a Vec is just the object. `&mut` to an integer or an enum is a small cell. Programs that
  look at memory through raw pointers get memory to look at (`runtime/memory.rb`).
- **Panics** say where they happened in the Rust. A line near the end of the output maps the Ruby to it.
- **Files, processes, sockets** and most of `std::io` are the standard library's own logic, in Rust
  under `src/std/`, on top of some Ruby system calls (`runtime/os.rb`).
- **Futures** are fibers. **`extern "C"`** goes through Fiddle.
- **Recursion**: Rust's main thread has 8 MB of stack and Ruby's has one, so a recursive program
  restarts itself once with a bigger stack.

## Working on it

`tests/run` compiles each program in `tests/` and compares what it does with what the rustc build did, and has the compiler
reproduce itself. It needs no Rust, and some minutes. `tests/run drops json` runs just those two. `bin/bootstrap` rebuilds
`bin/verneuil` from `src/`, also without Rust. Everything else is in [HACKING.md](HACKING.md), and wants a Rust toolchain.
