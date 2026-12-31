# Flame Fusion

**A Rust-to-Ruby compiler.**

[Several](https://github.com/roundhouse-rb/roundhouse) [fine](https://github.com/c0ze/Rutile) [projects](https://intertwingly.net/blog/2026/04/16/Railcar-Rust.html) will take your Ruby code and turn it into Rust, for some reason.
Flame Fusion gives you the opposite: finally, you can experience all the ergonomic benefits of developing in Rust,
then execute with the blistering performance of your preferred Ruby runtime.

Flame Fusion takes a Rust program and turns it into functionally identical Ruby:
the same output, the same panics, the same exit code, values dropped in the same order.

Flame Fusion is written in Rust. It can compile itself and produce `bin/fuse`:
4 MB of the most beautiful Ruby you'll never read, byte-for-byte reproducible (of course).

You can use `bin/fuse` to run (almost) any Rust program without installing Rust. All you need is Ruby 3.4+.

Flame Fusion is an independent implementation of Rust.
It implements its own lexing, parsing, hygienic macro expansion (including procedural macros),
cross-crate name resolution, type inference, trait resolution, and monomorphisation.
Ruby is emitted directly from the typed syntax tree, with moves and drops handled by Flame Fusion itself.
There is no MIR or equivalent intermediate representation. I don't know what any of this means, but hell yeah.

## Example

This Rust:

```rust
struct Furnace {
    powder: u32,
}

impl Furnace {
    fn melt(&mut self, grams: u32) -> Result<u32, String> {
        if grams > self.powder {
            return Err(format!("{} g short", grams - self.powder));
        }
        self.powder -= grams;
        Ok(grams * 5)
    }
}
```

becomes this Ruby:

```ruby
class Furnace < Rust::Struct
  fields :powder

  def melt(grams)
    if grams > @powder
      return Err["#{(grams - @powder).u32} g short"]
    end
    @powder = (@powder - grams).u32
    Ok[(grams * 5).u32]
  end
end
```

More, with complete programs, in [EXAMPLES.md](EXAMPLES.md).

## Conformance

Each program is built with rustc 1.101.0 and with Flame Fusion. A program passes if output and exit code are the same.

| Programs | Total | Pass | Fail | Too slow to tell |
|---|--:|--:|--:|--:|
| Examples in the standard library documentation | 3272 | 3272 | 0 | 0 |
| Examples in the official Rust books | 1873 | 1873 | 0 | 0 |
| Standard library tests | 3853 | 3850 | 2 | 1 |
| rustc test suite (`tests/ui`, programs that run) | 3044 | 3036 | 8 | 0 |
| Miri test suite | 307 | 302 | 5 | 0 |
| Test suites of 52 popular crates | 4237 | 4212 | 0 | 25 |
| Small programs using 150 other popular crates | 150 | 149 | 1 | 0 |
| Projects from GitHub | 40 | 39 | 1 | 0 |

Tests that require nightly Rust are not counted.
The GitHub projects were chosen without trying them first. Flame Fusion was then fixed until 39 of them passed.
Measured on 31 December 2026, on macOS on ARM.

## Performance

| | rustc, optimized | Flame Fusion |
|---|--:|--:|
| Finding the primes below 2,000,000 | 1.5 ms | 160 ms |
| Flame Fusion compiling Flame Fusion | 1.3 s | 19 s |

## Usage

A file:

```
bin/fuse hello.rs -o hello.rb
ruby hello.rb
```

A Cargo package (Cargo is not required):

```
bin/fuse-cargo run path/to/package
bin/fuse-cargo test path/to/package
```

Dependencies are downloaded from crates.io. Build scripts and procedural macros execute code on your computer during
compilation. Flame Fusion does not run build scripts or downloaded macros unless given `--build-code`.

## Limitations

Flame Fusion does not concern itself with a borrow checker or type checks. Such menial work is left for lesser Rust compilers.

Flame Fusion does not support inline assembly, most of `std::arch`, most custom allocators, the size of a future, or Windows.
Linux is untested.

Threads are supported, they just don't make computation faster because they don't execute in parallel.

Unsupported code is rejected with an error. In rare cases, the output is wrong and there is no error.
Most known cases are listed in [HACKING.md](HACKING.md), along with how to work on Flame Fusion.

## Why

Flame fusion is a method for making artificial rubies by melting powdered oxide.

## But Really, Why
This seemed like an appropriate way to end 2026.