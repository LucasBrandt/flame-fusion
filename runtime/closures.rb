# ---- closures that own something, in iterators ----

module Rust
  # A `fold` has the closures of the adapters in the one that it is given: `it.map(f).filter(g).count()` is one `it.fold(..)`.
  # So those go before the iterator does, and so does what `for_each` and its like are given.
  class Iter
    attr_writer :given

    # `undo`: what becomes of the result so far if something panics, which it does first of all.
    def use_up(undo = nil, &)
      held = @given && [@given]
      once = undo && -> { f, undo = undo, nil; f&.call unless forgets? }
      folded(held, false, once, &)
    end

    # The whole of a `fold`, or of an `rfold`: `held` are the closures in there that own something, in the order in which they go.
    def folded(held, back, undo, &)
      tried(held) if held
      folding_back if back
      back ? back_each(&) : fold_each(&)
      let_go(held)
    rescue StandardError
      undone(held, undo)
      raise
    end

    alias alone folded

    # (Neither a closure nor an iterator minds being dropped twice.)
    def let_go(held) = held ? Rust.in_spite([*held, self]) { |x| x.equal?(self) ? release : Rust.drop(x) } : release

    def undone(held, undo)
      Rust.drop_each(held) if held && late?
      undo&.call
      let_go(held)
    end

    # Did something panic before there was any `fold`? What that was to start with goes after the closures then.
    def late? = false

    # These closures are in a `try_fold` that comes: whoever is through with its iterator before that ends drops them first.
    def tried(held) = nil

    def head
      x = pull
      let_go(@given && [@given]) if DONE.equal?(x)
      x
    rescue StandardError
      let_go(@given && [@given])
      raise
    end
  end

  # Those that are given a closure for good. (`max_by_key` has it in a Map around the iterator, and there it goes last, unless it
  # has come to the fold.)
  given = %i[for_each fold reduce max_by min_by partition sorted?]
  keyed = %i[max_by_key min_by_key]
  tried = %i[all? any? find rfind find_map position rposition try_fold try_rfold try_for_each]
  Iter.prepend(Module.new do
    given.each do |m|
      define_method(m) do |*args, &f|
        @given = f if f.instance_variable_get(:@given)
        super(*args, &f)
      end
    end

    keyed.each do |m|
      define_method(m) do |&f|
        @keyed_by = f if f.instance_variable_get(:@given)
        super(&f)
      end
    end

    tried.each do |m|
      define_method(m) do |*args, &f|
        tried([f]) if f.instance_variable_get(:@given)
        super(*args, &f)
      end
    end

    def head = super.tap { @given ||= @keyed_by }
  end)

  # What an adapter has for its iterator while that is folded: whatever it calls, that takes `held` along.
  class Folding
    def initialize(it, held, undo) = (@it, @held, @undo = it, held, undo)
    attr_reader :begun
    def fold_each(&) = (@begun = true; @it.folded(@held, false, @undo, &))
    def back_each(&) = (@begun = true; @it.folded(@held, true, @undo, &))
    def release = @begun ? nil : @it.release
    def folding_back = nil
    %i[pull pull_back left len hint trusted? indexed? fused? forgets? choosy? owned late?].each { |m| define_method(m) { @it.public_send(m) } }
    %i[nth_item nth_back_item advance advance_back tried].each { |m| define_method(m) { |n| @it.public_send(m, n) } }
    def owned=(parts)
      @it.owned = parts
    end
    %i[each try_each find].each { |m| define_method(m) { |&f| @it.public_send(m, &f) } }
  end

  # An adapter that hands a fold on.
  module Handing
    def folded(held, back, undo, &)
      @it = it = Folding.new(@it, within(held), undo)
      folding_back if back
      back ? back_each(&) : fold_each(&)
      let_go(it.begun ? nil : held)
    rescue StandardError
      undone(held, undo)
      raise
    end

    def within(held) = held
    def own? = @f.instance_variable_defined?(:@cleanup)
  end

  [Enumerate, Rev, SkipWhile, Fuse, Guessing].each { |c| c.include(Handing) }

  class Adapter
    def late? = @it.late?
    def tried(held) = @it.tried(held)
  end

  [StepBy, Flatten, Puller, Intersperse, Boxed].each do |c|
    c.define_method(:late?) { !!@late }
    c.define_method(:tried) { |_| nil }
  end

  class Flatten
    def once? = @each == :maybe || !@lent && (@each == 1 || @each == 0)
    def tried(held) = once? ? @it.tried(held) : nil
    def late? = once? && @it.late?
  end

  class StepBy
    alias go_on try_each
    alias go_back back_each
    def try_each = (@late = @first; go_on { |x| @late = false; yield x })
    def back_each = (@late = true; go_back { |x| @late = false; yield x })
  end

  class MapWhile
    # (A `map_while` only lends them. A `scan` does not.)
    def late? = @state ? super : false
    def tried(held) = @state ? super : nil
  end

  class Chain
    def tried(held) = @b&.tried(held)
  end

  class Fuse
    def late? = !!@it&.late?
    def tried(held) = (@tried = held; @it&.tried(held))
    def finish = @it&.fused? || (Rust.drop_each(@tried || []); it, @it = @it, nil; it&.release)
  end

  class Skip
    include Handing
    def folded(held, back, undo, &) = back ? alone(held, back, undo, &) : super
    def late? = @late || super
    def tried(held) = @n > 0 ? @wait = held : super
    alias go_past skipped
    def skipped
      @late = @n > 0
      go_past.tap do
        @late = false
        @it.tried(@wait) if @wait
      end
    end
  end

  class SkipWhile
    def late? = @late || super
    def tried(held) = @started ? super : @wait = held
    alias go_on after
    def after(how, &)
      @late = !@started
      go_on(how) do |x|
        @it.tried(@wait) if @wait
        @late = @wait = nil
        yield x
      end
    end
  end

  class RepeatWith
    def late? = @late
    def pull = @f.call.tap { @late = false }
    def try_each
      loop do
        @late = true
        yield pull
      end
    end
  end

  # (Whichever a closure of std's mentions first.)
  class Map
    include Handing
    def within(held) = own? ? [*held, @f] : held
  end

  [Filter, FilterMap, Inspect].each do |c|
    c.include(Handing)
    c.define_method(:within) { |held| own? ? [@f, *held] : held }
  end

  class Take
    include Handing
    # From the front it may have to stop.
    def folded(held, back, undo, &) = back ? super : alone(held, back, undo, &)
    def late? = @late || super
    alias go_past past_extra
    def past_extra
      @late = true
      go_past.tap { @late = false }
    end
  end

  class Peekable
    include Handing

    # From the back, the one that was peeked at comes last, and the iterator is gone by then.
    def folded(among, back, undo, &)
      return super unless back && held > 0
      @it = Folding.new(@it, nil, undo)
      folding_back
      back_each(&)
      let_go(among)
    rescue StandardError
      undo&.call
      release
      let_go(among)
      raise
    end
  end

  # The first of the two only borrows what the other one gets.
  class Chain
    def folded(held, back, undo, &)
      if back
        b, @b = @b, nil
        b&.folded(nil, back, undo, &)
        a, @a = @a, nil
      else
        b, @a = @a, nil
        b&.folded(nil, back, undo, &)
        a, @b = @b, nil
      end
      a ? a.folded(held, back, undo, &) : let_go(held)
    rescue StandardError
      undo&.call
      let_go(held)
      raise
    end
  end

  class Flatten
    # What makes one item at most is asked for that in the closure itself, and that has `held` in it.
    def folded(held, back, undo, &)
      return each_once(held, back, undo, &) if once?
      first, last = back ? [@rear, @front] : [@front, @rear]
      back ? @rear = nil : @front = nil
      first&.folded(nil, back, undo, &)
      @it = Folding.new(@it, nil, undo)
      @it.public_send(back ? :back_each : :fold_each) { |x| outer(x).folded(nil, back, undo, &) }
      @front = @rear = nil
      last&.folded(nil, back, undo, &)
      let_go(held)
    rescue StandardError
      undo&.call
      let_go(held)
      raise
    end

    def each_once(held, back, undo, &)
      @it = Folding.new(@it, held, undo)
      @it.public_send(back ? :back_each : :fold_each) { |x| outer(x).folded(nil, back, undo, &) }
      let_go(nil)
    end
  end

  class << self
    # Whoever this closure goes to may drop it. (It does when it is done, if nobody has.)
    def using(f)
      f.instance_variable_set(:@given, true) if f.instance_variable_defined?(:@cleanup)
      yield(f)
    ensure
      drop(f)
    end
  end
end
