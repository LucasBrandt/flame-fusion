# ---- lists compared with themselves ----

module Rust
  # Ruby takes a list to be as great as itself without a look at its items. This is for programs with an order that can
  # be heard, that may panic, or that does not always say `Equal` of one and the same thing.
  module Selves
    def <=>(other)
      return super unless equal?(other)
      each { |x| (c = x <=> x) == 0 || (return c) }
      0
    end
  end

  ::Array.prepend(Selves)
end
