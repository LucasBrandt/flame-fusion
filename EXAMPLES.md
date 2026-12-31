# Examples

Each example is a complete Rust program, followed by the Ruby that `bin/fuse --bare example.rs -o example.rb` makes of it.
`--bare` leaves out the runtime, which is otherwise about 3,800 lines at the top of the file.
Only the first two lines are not shown: `# frozen_string_literal: true` and `require "rust"`.

`Rust.places` is a table of line numbers in the Rust source, for panic messages and backtraces.

## Structs, `Result` and `Drop`

`.u32` raises a panic if the number does not fit. A value with a `Drop` is dropped in an `ensure`.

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

impl Drop for Furnace {
    fn drop(&mut self) {
        println!("{} g left over", self.powder);
    }
}

fn main() {
    let mut furnace = Furnace { powder: 100 };
    for grams in [30, 90] {
        match furnace.melt(grams) {
            Ok(carats) => println!("{carats} carats"),
            Err(problem) => println!("{problem}"),
        }
    }
}
```

```ruby
$stdout.extend(Rust::ByLine)

class Furnace < Rust::Struct
  fields :powder

  def melt(grams)
    if grams > @powder
      return Err["#{(grams - @powder).u32} g short"]
    end
    @powder = (@powder - grams).u32
    Ok[(grams * 5).u32]
  end

  def drop!
    puts "#{@powder} g left over"
  end

  def drop_fields
    nil
  end
end

def main
  begin
    furnace = Furnace[powder: 100]
    [30, 90].each do |grams|
      case tmp_1 = furnace.melt(grams)
      when Ok
        carats = tmp_1._0
        puts "#{carats} carats"
      when Err
        problem = tmp_1._0
        print "#{problem}\n"
      end
    end
  ensure
    furnace = Rust.drop(furnace)
  end
end

Rust.places 36, ["furnace.rs"], ";;;iBAMKA:;;qCAE8C-;;_BAES-;kBACY*;;;WAKKC:;;;;;;;;;QAKCE:", names: "<furnace::Furnace>::melt|<furnace::Furnace as core::ops::drop::Drop>::drop|furnace::main"
Rust.run { main }
```

Both print:

```
150 carats
20 g short
70 g left over
```

## Enums, `match` and iterators

`Gem` and `Ruby` get an underscore because Ruby already has constants with those names.

```rust
enum Gem {
    Ruby { carats: u32 },
    Glass,
}

fn price(gem: &Gem) -> Option<u32> {
    match gem {
        Gem::Ruby { carats } if *carats > 10 => Some(carats * 2000),
        Gem::Ruby { carats } => Some(carats * 1000),
        Gem::Glass => None,
    }
}

fn main() {
    let gems = vec![Gem::Ruby { carats: 3 }, Gem::Glass, Gem::Ruby { carats: 12 }];
    let total: u32 = gems.iter().filter_map(price).sum();
    println!("{} gems, worth {total}", gems.len());
}
```

```ruby
class Gem_ < Rust::Enum
  Ruby_ = named(:Ruby, :carats)
  Glass = unit(:Glass)
end

def price(gem)
  case gem
  in Gem_::Ruby_[carats:] if carats > 10 then Some[(carats * 2000).u32]
  in Gem_::Ruby_[carats:] then Some[(carats * 1000).u32]
  in Gem_::Glass then None
  end
end

def main
  gems = [Gem_::Ruby_[carats: 3], Gem_::Glass, Gem_::Ruby_[carats: 12]]
  total = gems.iter.filter_map(&method(:price)).sum(:u32)
  puts "#{gems.size} gems, worth #{total}"
end

Rust.places 17, ["gems.rs", "<core/src/iter/traits/accum.rs"], ";;;;;cAMCA:;;kEAEsD*;mDACsC*;;;;;QAKCC:;;UCgMC,", names: "gems::price|gems::main"
Rust.run { main }
```

Both print:

```
3 gems, worth 27000
```

## Traits and generics

A trait becomes a module. Implementing it for `Vec` and `u8` adds methods to `Array` and `Integer`.

```rust
use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for Vec<T> {
    fn describe(&self) -> String {
        self.iter().map(|x| format!("<{x}>")).collect()
    }
}

impl Describe for u8 {
    fn describe(&self) -> String {
        format!("byte {self:#04x}")
    }
}

fn show<T: Describe>(thing: T) {
    println!("{}", thing.describe());
}

fn main() {
    show(vec![1.0, 2.5]);
    show(255u8);
}
```

```ruby
$stdout.extend(Rust::ByLine)

module Describe
  # fn describe is required
end

class Array
  include Describe

  def describe
    self.iter.map { |x| "<#{Rust.display(x)}>" }.to_string
  end
end

class Integer
  include Describe

  def describe
    "byte #{Rust.fmt(self, "#04x")}"
  end
end

def main
  show([1.0, 2.5])
  show(255)
end

def show(thing)
  print "#{thing.describe}\n"
end

Rust.places 27, ["traits.rs", ""], ";;;;;;;cAQKA:;IAC_C,eCTAC|aDS_C,;;;;;;;cAKKE:;;;;;QASCG:;;;;;eAJCI:", names: "<alloc::vec::Vec<_> as traits::Describe>::describe|{closure#0}|<u8 as traits::Describe>::describe|traits::main|traits::show::<_>"
Rust.run { main }
```

Both print:

```
<1><2.5>
byte 0xff
```

## Panics

A panic reports the line in the Rust source.

```rust
fn average(numbers: &[i32]) -> i32 {
    let sum: i32 = numbers.iter().sum();
    sum / numbers.len() as i32
}

fn main() {
    println!("{}", average(&[1, 2, 6]));
    println!("{}", average(&[]));
}
```

```ruby
def average(numbers)
  sum = numbers.iter.sum(:i32)
  sum.tdiv(numbers.size.as_i32).i32
end

def main
  puts "#{average([1, 2, 6])}"
  puts "#{average([])}"
end

Rust.places 8, ["panic.rs", "<core/src/iter/traits/accum.rs"], "oBACCA:;QC6MC,;KD3MK/;;;QAGCC:", names: "panic::average|panic::main"
Rust.run { main }
```

Both print this and exit with code 101. The number after `'main'` is different in every run.

```
3

thread 'main' (175815507) panicked at panic.rs:3:5:
attempt to divide by zero
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
