# ---- iterators of the program's that do some of it their own way ----

module Rust
  # One with a `fold`, `count` or `find` of its own, or any other of WAYS in src/program.rs. `own` says what those are called in
  # Ruby. std's other methods, its adapters and its collections go through them where the real ones do, and by `next` where
  # those do: everything that may stop early, a Vec, and whoever has only borrowed the iterator (ByRef) or has it in a Box.
  class OwnIter < UserIter
    def initialize(at, **own)
      super(at)
      @own = own
    end

    # What takes a `self` has it from here on, and drops it.
    def give(how, *args)
      @gone = true
      ask(@own[how], *args)
    end

    # (What is folded into is a `()`: the block has the real thing.)
    def fold_each(&f) = @own[:fold] ? give(:fold, nil, folder(f)) : super
    def back_each(&f) = @by_value && @own[:rfold] ? give(:rfold, nil, folder(f)) : super
    # What the program's method drops with it is what the adapters have put into it: see runtime/closures.rb. Should that be because
    # of a panic in there, what it has so far goes first.
    def folder(f)
      was = $!
      Rust.owning(->(_, x) { f.(x); nil }) do
        @undo&.call unless was.equal?($!)
        Rust.drop_each(@held || [])
      end
    end

    def use_up(undo = nil, &)
      @undo = undo && -> { f, undo = undo, nil; f&.call }
      super(@undo, &)
    end

    def folded(held, back, undo, &)
      @held, @undo = held, undo
      super
    end

    def folding_back = @by_value = true
    def for_each(&f) = @own[:for_each] ? give(:for_each, f) : super
    def count = @own[:count] ? give(:count) : super
    def last = @own[:last] ? give(:last) : super

    def max = @own[:reduce] ? give(:reduce, ->(a, b) { Rust.lt?(b, a) ? a : b }) : super
    def min = @own[:reduce] ? give(:reduce, ->(a, b) { Rust.lt?(b, a) ? b : a }) : super
    def max_by(&f) = @own[:reduce] ? give(:reduce, ->(a, b) { f.(a, b).discr > 0 ? a : b }) : super
    def min_by(&f) = @own[:reduce] ? give(:reduce, ->(a, b) { f.(a, b).discr > 0 ? b : a }) : super

    def all?(&f) = @own[:all] ? ask(@own[:all], f) : super
    def reduce(&f) = @own[:reduce] ? give(:reduce, f) : super
    def to_a = @linked && @own[:for_each] ? [].tap { |out| for_each { |x| out << x } } : super
    def is_sorted = @own[:is_sorted_by] ? give(:is_sorted_by, ->(a, b) { Rust.le?(a, b) }) : super
    def sorted?(&f)
      return give(:is_sorted_by, f) if @own[:is_sorted_by]
      return super unless @own[:all]
      return true if DONE.equal?(a = pull)
      ask(@own[:all], ->(b) { f.(a, b).tap { a = b } })
    end

    def choosy? = @own.key?(:find) || @own.key?(:rfind) || @own.key?(:find_map)
    def find(&f) = @own[:find] ? ask(@own[:find], f) : super
    def rfind(&f) = @own[:rfind] ? ask(@own[:rfind], f) : super
    def find_map(&f)
      return super unless @own[:find_map]
      out = None
      ask(@own[:find_map], ->(x) { (out = f.(x)).some? ? Some[nil] : None })
      out
    end
  end

  # A `Box<Counter>`. (What `boxed` makes is a `Box<dyn Iterator>`, whose `last` goes by `next`.)
  class Housed < Boxed
    def fused? = @it.fused?
    def flat? = !!@it&.flat?
    def unhoused = @it
    def last = @it.last
  end

  # What `it.by_ref()` gives: calls to it are calls to the iterator itself, if those only borrow it, but an adapter around it
  # has a `&mut Counter`, which goes by `next`.
  class OnLoan < ByRef
    def all?(&) = @it.all?(&)
    def find(&) = @it.find(&)
    def rfind(&) = @it.rfind(&)
    def find_map(&) = @it.find_map(&)
  end

  class Iter
    def on_loan = OnLoan.new(self).tap { |it| it.owned = @owned }
    def housed = Housed.new(self).tap { |it| it.owned = @owned }
    def unhoused = self

    def one_by_one
      until DONE.equal?(x = pull)
        yield x
      end
    end

    # Is there an iterator in there whose own `find` is asked, or its likes?
    def choosy? = false

    def rfind
      back_each { |x| return Some[x] if @owned ? Rust.or_toss(self, x) { yield x } : yield(x); toss(x) }
      None
    end

    # The iterator that this one goes through, for a `find` that it passes on.
    def through(it) = (it.owned ||= @owned; it)
  end

  class Rev
    def choosy? = @it.choosy?
    def find(&) = choosy? ? through(@it).rfind(&) : super
    def rfind(&) = choosy? ? through(@it).find(&) : super
  end

  class Fuse
    def choosy? = !!@it&.choosy?
    def find(&) = choosy? ? through(@it).find(&).tap { |x| finish if x.none? } : super
    def rfind(&) = choosy? ? through(@it).rfind(&).tap { |x| finish if x.none? } : super
  end

  class Chain
    def choosy? = !!(@a&.choosy? || @b&.choosy?)

    def find(&)
      return super unless choosy?
      x = @a ? through(@a).find(&) : None
      return x if x.some?
      end_of_a
      @b ? through(@b).find(&) : None
    end

    def rfind(&)
      return super unless choosy?
      x = @b ? through(@b).rfind(&) : None
      return x if x.some?
      end_of_b
      @a ? through(@a).rfind(&) : None
    end

    def count
      n = Rust.or_drop(-> { release }) { @a ? @a.count : 0 }
      n + (@b ? @b.count : 0)
    end
  end

  class Filter
    def pull = @it.choosy? ? through(@it).find(&tester).unwrap_or(DONE) : try_each { |x| return x }.then { DONE }
    def pull_back = @it.choosy? ? through(@it).rfind(&tester).unwrap_or(DONE) : back_each { |x| return x }.then { DONE }
  end

  class FilterMap
    def pull = @it.choosy? ? @it.find_map(&@f).unwrap_or(DONE) : try_each { |x| return x }.then { DONE }
  end

  class SkipWhile
    def pull = @it.choosy? ? through(@it).find { |x| @started ||= !test(x) }.unwrap_or(DONE) : from_start { |x| return x }.then { DONE }
  end

  class Flatten
    # Each part counts itself.
    def count
      n = 0
      front, @front = @front, nil
      n += front.count if front
      @it.use_up { |x| n += outer(x).count }
      rear, @rear = @rear, nil
      n += rear.count if rear
      n
    rescue StandardError
      release
      raise
    end
  end
end
