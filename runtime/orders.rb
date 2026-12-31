# ---- comparisons somebody wrote ----

module Rust
  # Included if some type's PartialOrd and Ord may disagree, or if it brings a `lt` or `ne` of its own.
  # Then it matters which of its operators std uses where. In such a type `<` goes by PartialOrd, and
  # `<=>` by Ord, as it does in everything that contains one.
  module SplitOrder
    def <=>(other) = (Fields.order(self.class, respond_to?(:cmp) ? "cmp(other).discr" : nil); self <=> other)
    def partial_order(other) = respond_to?(:partial_cmp) ? Rust.option_to_i(partial_cmp(other)) : Rust.order(order_key, other.order_key)
    %i[< <= > >=].each do |op|
      define_method(op) { |other| (c = partial_order(other)) ? c.public_send(op, 0) : false }
    end
  end

  # A type whose derived partial_cmp asks its cmp.
  module OneOrder
  end

  # What partial_cmp says: -1, 0, 1 or nil.
  module Orders
    def orders_differ? = true

    # A raw pointer.
    ADDRESS = ->(x) { x.is_a?(Cellular) && x.address? }

    # A reference to a number is a place on one side and the number on the other, now and then.
    def inner(x) = x.respond_to?(:v) ? x.v : x

    def order(a, b)
      case a
      when SplitOrder then a.partial_order(b)
      when OneOrder then a <=> b
      when ::Integer, ::String, ::Symbol, ::Float then a <=> b
      when Reverse then order(b._0, a._0)
      when ADDRESS then a <=> b
      when Cellular, Rc, Cow then order(a.v, inner(b))
      when BTreeMap then order(a.to_a, b.to_a)
      when BTreeSet then order(a.to_a, b.to_a)
      when ::Array, Slice
        [a.size, b.size].min.times { |i| (c = order(a[i], b[i])) == 0 || (return c) }
        a.size <=> b.size
      when Value then a.respond_to?(:cmp) || a.respond_to?(:partial_cmp) ? a <=> b : order(a.order_key, b.order_key)
      else a <=> b
      end
    end

    # `<` and its like. These go on to the same operator of what is inside for as long as that alone
    # decides, and ask partial_cmp otherwise.
    def ordered?(a, op, b)
      case a
      when SplitOrder then a.public_send(op, b)
      when Reverse then ordered?(b._0, op, a._0)
      when ADDRESS then a.public_send(op, b)
      when Cellular, Rc then ordered?(a.v, op, inner(b))
      when Tuple
        (a.size - 1).times { |i| (c = order(a[i], b[i])) == 0 || (return c ? c.public_send(op, 0) : false) }
        a.empty? ? op.size == 2 : ordered?(a[-1], op, b[-1])
      else (c = order(a, b)) ? c.public_send(op, 0) : false
      end
    end

    def lt?(a, b) = ordered?(a, :<, b)
    def gt?(a, b) = ordered?(a, :>, b)
    def le?(a, b) = ordered?(a, :<=, b)
    def ge?(a, b) = ordered?(a, :>=, b)
    def max(a, b) = lt?(b, a) ? a : b
    def min(a, b) = lt?(b, a) ? b : a

    def clamp(x, lo, hi)
      raise Panic, "assertion failed: min <= max" unless le?(lo, hi)
      lt?(x, lo) ? lo : (ordered?(x, :>, hi) ? hi : x)
    end

    def within?(range, x)
      lo, hi = range.is_a?(Tuple) ? range : [range.start_bound, range.end_bound]
      return false unless lo.equal?(Bound::Unbounded) || ordered?(lo.v, lo.is_a?(Bound::Excluded) ? :< : :<=, x)
      hi.equal?(Bound::Unbounded) || ordered?(x, hi.is_a?(Bound::Excluded) ? :< : :<=, hi.v)
    end

    # Slices are equal if no two of their items are `!=`.
    def eq(a, b)
      a = a.v if a.is_a?(Cow)
      b = b.v if b.is_a?(Cow)
      return super if a.is_a?(Tuple) || !a.is_a?(::Array) && !a.is_a?(Slice)
      a.size == b.size && a.size.times.none? { |i| ne(a[i], b[i]) }
    end

    def ne(a, b)
      case a
      when RefCell, Cow then !eq(a, b)
      when ADDRESS then a != b
      when Rc then !a.surely?(b) && ne(a.v, inner(b))
      when Cellular then a.stands_in? ? ne(a.v, inner(b)) : !eq(a, b)
      when Tuple then a.each_with_index.any? { |x, i| ne(x, b[i]) }
      when ::Array, Slice then a.size != b.size || a.size.times.any? { |i| ne(a[i], b[i]) }
      when Reverse, Option then !eq(a, b)
      when Value then a.method(:!=).owner == ::BasicObject ? !eq(a, b) : a != b
      when BTreeMap then !eq(a, b)
      else a != b
      end
    end

    def equal_items?(a, b) = a.size == b.size && a.zip(b).all? { |x, y| eq(x, y) }

    # clone_from, where somebody wrote one: collections use it for what they have on both sides.
    def refresh(x, y, afresh = false)
      case x
      when Option::Some, Result, Reverse
        x.instance_of?(y.class) ? x.class[refresh(x._0, y._0)] : renew(x, y)
      when RefCell then (x.v = refresh(x.v, y.v); x)
      when BinaryHeap then (refresh(x.a, y.a); x)
      when Tuple then renew(x, y)
      when ::Array, Slice
        if afresh
          renew(x, [])
          y.each { |v| x << v.deep_dup }
          return x
        end
        drop(x.slice!(y.size..)) if x.size > y.size
        x.each_index { |i| x[i] = refresh(x[i], y[i]) }
        y[x.size..].each { |v| x << v.deep_dup }
        x
      when Value
        return renew(x, y) unless x.respond_to?(:clone_from)
        return (x.clone_from(y); x) if x.is_a?(Struct)
        Cell.new(x).then { |c| (x.clone_from(c, y); c.v) }
      else renew(x, y)
      end
    end

    def renew(x, y)
      return y.deep_dup.tap { drop(x) } if x.is_a?(Enum) || !x.respond_to?(:replace)
      overwrite(x, y.deep_dup)
      x
    end

    def refresh_slice(x, y)
      raise Panic, "destination and source slices have different lengths" if x.size != y.size
      x.size.times { |i| x[i] = refresh(x[i], y[i]) }
      nil
    end

    def max_by_key(a, b) = yield(a).then { |x| lt?(yield(b), x) } ? a : b
    def min_by_key(a, b) = yield(a).then { |x| lt?(yield(b), x) } ? b : a
  end

  singleton_class.prepend(Orders)

  class Rc
    # `!=` for two that hold something with an Eq: what is the same is not asked about.
    def differs_from?(other) = !box.equal?(other.box) && Rust.ne(@v, other.v)
  end

  ::Array.prepend(Module.new do
    def stable_sort! = (sort_exactly(:stable, nil, true, 8, false, false); self)
    def is_sorted = each_cons(2).all? { |a, b| Rust.le?(a, b) }
  end)
end
