# Verneuil

Compiles Rust to Ruby.

Named after Auguste Verneuil, who worked out how to turn a pile of oxide powder into rubies.

```
bin/verneuil life.rs -o life.rb && ruby life.rb
```

The compiler is written in Rust. You do not need Rust to run it, because `bin/verneuil` is
the compiler after being compiled by itself, to Ruby. `bin/bootstrap` rebuilds it from `src/`
the same way. Needs Ruby 3.4 or later.

Packages work too, crates.io included:

```
bin/verneuil-cargo run path/to/package
bin/verneuil-cargo test path/to/package
```

(`bin/verneuil path/to/Cargo.toml` prints the Ruby instead of running it.) This reads `Cargo.toml` and
`Cargo.lock`, and downloads what is missing into `~/.cache/verneuil`,
checked against the index. Nothing downloaded is executed while compiling, except build scripts if
you pass `--build-scripts`, and those and procedural macros if you pass `--build-code`. Procedural
macros that come with your program, and use nothing from crates.io, need no permission. Macro crates
are compiled to Ruby like everything else, once, and kept in `~/.cache/verneuil`.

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

## How the awkward parts work

- **Generics** are compiled once per set of concrete types, like rustc does. If every version
  comes out as the same Ruby, only one is kept. If not, you get `largest_i32` and `largest_f64`.
- **Drop** runs where Rust would run it: moves clear the variable, and `ensure` does the rest,
  including during a panic. Programs that never notice a drop get no extra code.
- **`&mut`** to a struct or a Vec is just the object. `&mut` to an integer or an enum is a small
  cell. Raw pointers are the same cells, and null is `nil`.
- **RefCell** counts its borrows and panics on a conflict.
- **Panics** say where they happened in the Rust. The last line but one of the output maps the Ruby to
  it, and is only read when there is a panic. (Run the output as a file for this, not through a pipe.)
- **Files, processes, sockets** and most of `std::io` are the standard library's own logic, in Rust
  under `src/std/`, on top of a page or two of Ruby system calls (`runtime/os.rb`).
- **Threads** are Ruby threads. **Futures** are fibers. **`extern "C"`** goes through Fiddle.
- **`macro_rules!`** is expanded on tokens, with hygiene.
- **Recursion**: Rust's main thread has 8 MB of stack and Ruby's has one, so a recursive program
  restarts itself once with a bigger stack.

`std.rsi` lists the supported standard library: a signature and the Ruby each method turns into.
A missing method is usually one line there. Using one that is not listed is a compile error.

## What it does not do

There is no borrow checker. Verneuil assumes your program already compiles; if it does not,
you get Ruby. A single file is read as edition 2021 unless you say `--edition 2024` (or 2018, or 2015);
in a package every crate has the edition its `Cargo.toml` names, including what that changes at run time.

These are compile errors:

- inline assembly
- `transmute` on anything but numbers, and `size_of` for types whose layout rustc optimises
- standard library items that neither `std.rsi` nor `src/std/` has

These run, but can give a different answer, because Ruby has nothing to answer with:

- Numbers have no address, so `ptr::eq` on two equal integers says yes.
- `HashMap` iterates in insertion order. Rust's order is random, so do not rely on either. With a
  hasher of your own Rust's order is always the same, and then so is Verneuil's.
- A `size_hint` of your own is not asked as often as std asks it, should it print something.
- Threads take turns on Ruby's global lock. Results are the same; speedups are not.
- `f32` maths functions such as `sin` are computed in double precision and rounded, so the
  last digit can occasionally differ.

## Options

- `--bare` leaves the runtime out of the output; run it with `ruby -I runtime`.
- `--unchecked`: integers that overflow wrap around instead of panicking, as after `cargo build --release`.

## Tests

`tests/run` compiles each `tests/*.rs`, runs the Ruby, and compares output and exit code with
what the real rustc build did (saved in `tests/*.out`). It then checks that the compiler still
reproduces itself byte for byte. It needs no Rust and takes a few seconds.
