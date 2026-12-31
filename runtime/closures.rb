# ---- closures that own something, in iterators ----

module Rust
  # A `fold` has the closures of the adapters in the one that it is given: `it.map(f).filter(g).count()` is one `it.fold(..)`.
  # That one goes before the iterator does.
  class Iter
    def use_up(held = nil, &)
      closing(nil)
      fold_each(&)
      let_go
    rescue StandardError
      held&.call unless forgets?
      let_go
      raise
    end

    # `held`: the adapters whose closures are in there by now, in the order in which they go.
    def let_go(held = nil)
      held ? Rust.in_spite(held + [self]) { |it| it.equal?(self) ? release : it.close } : release
    end

    # The same beforehand, for a `fold` of the program's, which sees to it itself.
    def closing(_) = nil
  end

  class Adapter
    def close = drop_once(@f)
    def closes? = !@gone && @f.instance_variable_defined?(:@cleanup)
  end

  # (Whichever a closure of std's mentions first.)
  class Map
    def let_go(held = nil) = @it.let_go(closes? ? [*held, self] : held)
    def closing(held) = @it.closing(closes? ? [*held, self] : held)
  end

  [Filter, FilterMap, Inspect].each do |c|
    c.define_method(:let_go) { |held = nil| @it.let_go(closes? ? [self, *held] : held) }
    c.define_method(:closing) { |held| @it.closing(closes? ? [self, *held] : held) }
  end

  [Enumerate, Rev, Skip].each do |c|
    c.define_method(:let_go) { |held = nil| @it.let_go(held) }
    c.define_method(:closing) { |held| @it.closing(held) }
  end
end
