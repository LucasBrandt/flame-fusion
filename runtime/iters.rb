# ---- iterators, printed ----

module Rust
  # What `{:?}` shows of std's iterators. Only programs that do that load this, and there each source
  # knows what it is `called`. Gen::is_printable decides which iterators may get here.
  class Iter
    def called(name)
      @called = name
      name, what = name.split
      return self unless name == "ExtractIf"
      # Whatever class it is here: a set has a map's, for one.
      define_singleton_method(:fmt_debug) { |f| peek_at(f.debug_struct(name), what).finish_non_exhaustive }
      self
    end

    def peek_at(f, what)
      return f unless what
      x = is_a?(Map) ? @it.peek_pair.map { |pair| pair[0] } : peek_pair
      what == "peek" ? f.field("peek", x) : ahead.reduce(f) { |s, (k, v)| s.field(k, v) }
    end

    # Some of the iterators printed here were not seen being made, so these refuse what others may do.
    class << self
      attr_accessor :untraced
    end
    def self.unknown! = raise(Unsupported, "an iterator std would print in a way Verneuil does not know")

    def fmt_debug(f)
      list = rest_array
      case @called
      when "[]" then f.fmt(list, "?")
      when "option Iter", "option IntoIter"
        f.debug_struct(@called.split[1]).field("inner", Parts.new("Item", opt: list.empty? ? None : Some[list[0]])).finish
      when "Once"
        f.debug_struct("Once").field("inner", ListIter.new(list).called("option IntoIter")).finish
      when "Bytes" then f.debug_tuple("Bytes").field(Parts.new("Copied", it: ArrayIter.new(list).called("Iter"))).finish
      when "CharIndices" then f.debug_struct("CharIndices").field("front_offset", offset).field("iter", ArrayIter.new(list).called("Chars")).finish
      when "Chars" # which std writes by hand, so that `{:#?}` does not indent the list
        f.write_str("Chars(")
        f.debug_list.entries(list).finish
        f.write_str(")")
      when "Empty" then f.write_str("Empty")
      when "Iter counted", "IterMut counted" then f.debug_tuple(@called.split[0]).field(list).field(list.size).finish
      when "IntoIter units", "Range units" # a set is a map of these to nothing
        f.debug_struct(@called.split[0]).field("iter", list.map { |x| Tuple[x, Unit.new] }).finish
      else f.debug_tuple(@called || Iter.unknown!).field(list).finish
      end
    end

    class Unit
      def fmt_debug(f) = f.write_str("SetValZST")
    end

    # A struct that only exists to be shown.
    class Parts
      def initialize(name, **fields) = (@name, @fields = name, fields)
      def fmt_debug(f) = @fields.each_with_object(f.debug_struct(@name)) { |(k, v), s| s.field(k.to_s, v) }.finish
    end
  end

  def self.show_iter(type, name, **fields)
    type.define_method(:fmt_debug) { |f| Iter::Parts.new(name, **fields.transform_values { |get| instance_exec(&get) }).fmt_debug(f) }
  end

  it = -> { @it }
  { Map => "Map", Inspect => "Inspect", Filter => "Filter", FilterMap => "FilterMap", Rev => "Rev" }.each { |type, name| show_iter(type, name, iter: it) }
  show_iter(Cloned, "Cloned", it:)
  show_iter(Copied, "Copied", it:)
  show_iter(Enumerate, "Enumerate", iter: it, count: -> { @n })
  show_iter(Take, "Take", iter: it, n: -> { @n })
  show_iter(Skip, "Skip", iter: it, n: -> { @n })
  show_iter(StepBy, "StepBy", iter: it, step_minus_one: -> { @step - 1 }, first_take: -> { @first })
  show_iter(Chain, "Chain", a: -> { @a ? Some[@a] : None }, b: -> { @b ? Some[@b] : None })
  show_iter(Cycle, "Cycle", orig: -> { @orig }, iter: it)
  show_iter(Peekable, "Peekable", iter: it, peeked: -> { @peeked ? Some[Iter::DONE.equal?(@peeked[0]) ? None : Some[@peeked[0]]] : None })
  show_iter(TakeWhile, "TakeWhile", iter: it, flag: -> { @over ? true : false })
  show_iter(SkipWhile, "SkipWhile", iter: it, flag: -> { @started ? true : false })
  show_iter(Repeat, "Repeat", element: -> { @x })
  show_iter(Successors, "Successors", next: -> { @cur })

  # Over an unsigned range, std's own keeps other numbers than these.
  class StepBy
    alias show_steps fmt_debug
    def fmt_debug(f) = Iter.untraced && @it.is_a?(RangeIter) ? Iter.unknown! : show_steps(f)
  end

  class CharRangeIter
    def fmt_debug(f) = Iter.untraced && @closed ? Iter.unknown! : super
  end

  class MapWhile
    def fmt_debug(f)
      s = f.debug_struct(@state ? "Scan" : "MapWhile").field("iter", @it)
      (@state ? s.field("state", @state.v) : s).finish
    end
  end

  class RepeatN
    def fmt_debug(f) = f.debug_struct("RepeatN").field("count", @n).field("element", @n > 0 ? Some[@x] : None).finish
  end

  class Zip
    def fmt_debug(f) = @indexed ? f.write_str("Zip") : f.debug_struct("Zip").field("a", @a).field("b", @b).finish
  end

  class RangeIter
    # The folds of `a..=b` stop at b and say so.
    def spend
      while @i < @j
        @spent = @i == @j - 1
        yield item((@i += 1) - 1)
      end
    end

    def try_each(&) = @closed ? spend(&) : each(&)
    def fold_each(&) = try_each(&)
    def fmt_debug(f) = f.fmt(@spent ? SpentRange.new(@j - 1, @j - 1) : now, "?")
  end

  class ExtractIter
    def peek_pair = @i < @j ? Some[@list[@i]] : None
    def ahead = { "retained" => @list[0...@i], "remainder" => @list[@i...@j], "skipped_tail" => @list[@j..] }
  end

  class ExtractPairs
    def peek_pair = @i && @i < @map.size ? Some[Tuple[@map.ks[@i], @map.vs[@i]]] : None
  end

  class ByRef
    def fmt_debug(f) = f.fmt(@it, "?")
  end
end
