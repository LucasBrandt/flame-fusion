# ---- zip ----

module Rust
  # Where std can ask both for an item by its number (`@i` is set), it counts by itself and leaves the two where they are:
  # `@i` items are gone, and it ends at `@n`. That shows after a panic in a closure, and when closures see which items
  # are asked for. So an iterator that is only borrowed has to be lent wherever this is loaded (Gen::lends_iters).
  class Zip < Iter
    def initialize(a, b)
      @a, @b = a, b
      x, y = a.indexed?, b.indexed?
      @indexed = x && y && (x == true ? y : x)
      @i, @n = 0, [a.left, b.left].min if @indexed == true
      [a, b].each(&:line_up) if @indexed == true
    end

    def in_place? = @a.in_place?
    def trusted? = @a.trusted? && @b.trusted?
    def indexed? = @indexed
    def fused? = @a.fused? && @b.fused?
    def at(i) = Tuple[@a.at(@i + i), @b.at(@i + i)]
    def stirs? = @a.stirs? || @b.stirs?
    def source = @a.source # (only asked for by growth.rb)
    def fmt_debug(f) = @indexed ? f.write_str("Zip") : f.debug_struct("Zip").field("a", @a).field("b", @b).finish

    def release
      @a.release
    ensure
      @b.release
    end

    def pull
      if @i
        return DONE if (i = @i) >= @n
        @i = i + 1
        return Tuple[@a.at(i), @b.at(i)]
      end
      x = @a.pull
      return x if DONE.equal?(x)
      y = @a.owned ? Rust.or_toss(@a, x) { @b.pull } : @b.pull
      return Tuple[x, y] unless DONE.equal?(y)
      @a.toss(x)
      y
    end

    # What is passed over is only asked for if that can show.
    def nth_item(n)
      return super unless @i
      to = (lacks = n >= @n - @i) ? @n : @i + n
      while (i = @i) < to
        @i = i + 1
        @a.at(i) if @a.stirs?
        @b.at(i) if @b.stirs?
      end
      lacks ? DONE : pull
    end

    def pull_back
      return pull_last if @i
      extra = @a.left - @b.left
      extra.times { @a.toss(@a.pull_back) }
      (-extra).times { @b.toss(@b.pull_back) }
      x = @a.pull_back
      y = Rust.or_toss(@a, x) { @b.pull_back }
      DONE.equal?(x) ? x : Tuple[x, y]
    end

    def pull_last
      return DONE if @i >= @n
      was = @n
      @n -= 1
      if stirs? && (a = @a.left) != (b = @b.left) && (was == a || was == b)
        (a - was).times { @a.pull_back } if @a.stirs?
        (b - was).times { @b.pull_back } if @b.stirs?
      end
      Tuple[@a.at(@n), @b.at(@n)]
    end

    def hint
      return [@n - @i] * 2 if @i
      (a, m), (b, n) = @a.hint, @b.hint
      [a < b ? a : b, m && n ? [m, n].min : m || n]
    end

    # Where std trusts the lengths it counts first, so the longer one is not asked for an item too many.
    def fold_each(&f)
      return each(&f) unless (@indexed || trusted?) && (n = hint[1])
      return n.times { yield pull } if @i
      return n.times { yield Tuple[@a.pull, @b.pull] } unless @a.owned
      n.times { yield Tuple[x = @a.pull, Rust.or_toss(@a, x) { @b.pull }] }
    end
  end

  # What `indexed?` promises: `at(i)` is the item i after the next one, without going there. And does asking for one show?
  class Iter
    def zip(other) = Zip.new(self, other)
    def stirs? = false
  end

  class ArrayIter
    def at(i) = @a[@i + i]
  end

  class ViewIter
    def at(i) = @f.call(@i + i)
  end

  class RefIter
    def at(i) = @a.ref_at(@i + i)
  end

  class RangeIter
    def at(i) = item(@i + i)
  end

  class Map
    def at(i) = @f.call(@it.at(i))
    def stirs? = true
  end

  class Copied
    def stirs? = @it.stirs?
  end

  class Enumerate
    def at(i) = Tuple[@n + i, @it.at(i)]
    def stirs? = @it.stirs?
  end

  class Skip
    def stirs? = @it.stirs?

    # The first one asks for those that are skipped, too.
    def at(i)
      @n.times { |k| @it.at(k) } if i == 0 && stirs?
      @it.at(@n + i)
    end
  end

  class Fuse
    def at(i) = @it.at(i)
    def stirs? = @it.stirs?
  end
end
