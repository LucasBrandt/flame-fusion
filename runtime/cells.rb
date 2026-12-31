# ---- RefCells that are in use when std clones them in passing ----

module Rust
  class << self
    # If the runtime itself clones something in the block, in the place of std, then std does that at `place` (nil: at the program's call).
    # `always`: also if it has a closure of the program do that.
    def blame(place, always = false)
      had, Thread.current[:rust_cloning] = Thread.current[:rust_cloning], [place, always]
      yield
    ensure
      Thread.current[:rust_cloning] = had
    end
  end

  singleton_class.prepend(Module.new do
    def cannot_clone
      place, always = Thread.current[:rust_cloning]
      by = place && !always && caller_locations.find { |f| f.label == "Rust.blame" || in_program?(f) }
      always || by && by.label == "Rust.blame" ? panic_in(place, +"RefCell already mutably borrowed") : super
    end
  end)

  class Iter
    # A clone of this iterator clones what it still has, and std does that at `place`.
    def cells(place, always = false) = (@cells = [place, always]; self)
    prepend(Module.new do
      def deep_dup = @cells ? Rust.blame(*@cells) { super() } : super
    end)
  end

  class ::Array
    def join_cells(between, again)
      each_with_index.flat_map { |list, i| (i == 0 ? [] : between.map(&again)) + list.map { |x| yield x } }
    end
  end
end
