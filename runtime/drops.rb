# frozen_string_literal: true

# ---- dropping what a call throws away ----

module Rust
  # For programs that would notice: `list.tidy.clear` is `list.clear`, but what the list held gets
  # dropped, just when std does it. If something in there is only borrowed, `parts` tells for each type
  # argument, and then for the call's own argument, what to drop: see drop_parts.
  class Tidy
    def initialize(x, parts) = (@x, @parts = x, parts)
    def toss(v, i = 0) = Rust.drop_parts(v, @parts.fetch(i, true))
    def toss_all(list, i = 0) = Rust.in_spite(list) { |v| toss(v, i) }

    # Hash tables make room for what an iterator says is coming.
    def expect(items)
      return unless @x.respond_to?(:reserve)
      least = items.hint[0]
      @x.reserve(@x.empty? ? least : (least + 1) / 2)
    end
  end

  class TidyList < Tidy
    def clear = truncate(0)
    def truncate(n) = n < @x.size ? toss_all(@x.slice!(n..)) : nil
    def truncate_front(n) = n < @x.size ? toss_all(@x.drain(0...@x.size - n).to_a) : nil
    def retain = keep { |i| yield(@x[i]) }
    def retain_ref = keep { |i| yield(@x.ref_at(i)) }
    alias retain_mut retain
    alias retain_mut_ref retain_ref

    def keep
      kept = []
      i = 0
      while i < @x.size
        stays = yield(i)
        i += 1
        stays ? kept << @x[i - 1] : toss(@x[i - 1])
      end
    ensure
      @x.refill(kept + @x[i..])
    end

    # A VecDeque first moves what it keeps to the front.
    def retain_deque = settle { |i| yield(@x[i]) }
    def retain_deque_ref = settle { |i| yield(@x.ref_at(i)) }
    alias retain_mut_deque retain_deque
    alias retain_mut_deque_ref retain_deque_ref

    def settle
      n = 0
      @x.each_index do |i|
        next unless yield(i)
        @x[n], @x[i] = @x[i], @x[n]
        n += 1
      end
      truncate(n)
    end

    # One by one, so that the list has those that were cloned before one panicked.
    def extend_from_within(range, &) = extend_from_slice(@x.slice_at(range), &)
    def extend_from_slice(items) = items.to_a.dup.each { |v| @x << (block_given? ? yield(v) : v.deep_dup) } && nil

    def dedup = dedup_by { |a, b| Rust.eq(a, b) }
    def dedup_by_key(&f) = dedup_by { |a, b| same_key?(a, b, &f) }
    def dedup_by_key_ref(&f) = dedup_by_ref { |a, b| same_key?(a, b, &f) }
    def sorted_by_key?(&) = @x.iter.keyed(@parts.fetch(1, true)).is_sorted_by_key(&)

    def same_key?(a, b)
      x, y = yield(a), yield(b)
      Rust.eq(x, y).tap { [y, x].each { |k| toss(k, 1) } }
    end

    def binary_search_by_key(k)
      @x.binary_search_by do |v|
        key = yield(v)
        Rust.cmp(key, k).tap { toss(key, 1) }
      end
    end

    # sort_by_cached_key: the keys go when all is done.
    def stable_sort_by_key!
      return if @x.size < 2
      keys = []
      Rust.or_drop(-> { toss_all(keys, 1) }) { @x.each { |v| keys << yield(v) } }
      order = keys.each_index.to_a.stable_sort_by_key! { |i| keys[i] }
      @x.refill(@x.values_at(*order))
      order.each { |i| toss(keys[i], 1) }
      nil
    end
    def dedup_by(&) = dedup_at(@x.to_a, &)
    def dedup_by_ref = dedup_at(@x.each_index.map { |i| @x.ref_at(i) }) { |a, b| yield(a, b) }

    def dedup_at(items)
      kept = []
      at = 0
      while at < items.size
        stays = at == 0 || !yield(items[at], items[kept[-1]])
        at += 1
        stays ? kept << at - 1 : toss(@x[at - 1])
      end
      nil
    ensure
      @x.refill(@x.values_at(*kept) + (@x[at..] || []))
    end

    def resize(n, v, &)
      return Rust.or_drop(-> { toss(v) }) { @x.resize(n, v, &) } if n > @x.size
      begin
        truncate(n)
      ensure
        toss(v)
      end
    end

    def resize_by(n, &) = n < @x.size ? truncate(n) : @x.resize_by(n, &)

    def fill_with(v)
      return toss(v) if @x.empty?
      last = @x.size - 1
      Rust.or_drop(-> { toss(v) }) { last.times { |i| put(i, block_given? ? yield(v) : v.deep_dup) } }
      put(last, v)
      nil
    end

    def fill_by = @x.each_index { |i| put(i, yield) } && nil

    # `copy` is what clones an item, where that is not its own `deep_dup`.
    def clone_from(other, &copy)
      copy ||= :deep_dup.to_proc
      truncate(other.size)
      clone_from_slice(other[0, @x.size], &copy)
      other[@x.size..].each { |v| @x << copy.(v) }
      nil
    end

    def clone_from_slice(other)
      return @x.clone_from_slice(other) if @x.size != other.size
      @x.each_index { |i| put(i, block_given? ? yield(other[i]) : other[i].deep_dup) }
      nil
    end

    def clone_from_deque(other)
      clear
      other.each { |v| @x << (block_given? ? yield(v) : v.deep_dup) }
      nil
    end

    def put(i, v)
      old = @x[i]
      @x[i] = v
      toss(old)
    end
  end

  class TidyHeap < Tidy
    def list = TidyList.new(@x.a, @parts)
    def pop = @x.pop(->(v) { toss(v) })

    def into_sorted_vec
      @x.into_sorted_vec
    rescue StandardError # the heap is used up by this
      @x.a.each { |v| toss(v) }
      raise
    end

    def clear = list.clear
    def clone_from(other, &) = list.clone_from(other.a, &)
    def retain(&) = @x.retain(->(v) { toss(v) }, &)
  end

  # What says which part is meant is used up by asking.
  module TidyRange
    %i[range range_ref range_mut range_mut_ref].each do |m|
      define_method(m) do |r|
        @x.public_send(m, r)
      ensure
        toss(r)
      end
    end
  end

  class TidyMap < Tidy
    include TidyRange
    def toss_pair(k, v) = Rust.in_spite([0, 1]) { |i| toss(i == 0 ? k : v, i) }

    def insert(k, v)
      return enter(k, v) if @x.is_a?(BTreeMap) && @parts[0] != false
      old = Rust.or_drop(-> { toss(v, 1); toss(k) }) { @x.insert(k, v) }
      toss(k) if old.some?
      old
    end

    # BTreeMap's insert starts with an entry(), which drops a key it does not need before the value changes.
    def enter(k, v)
      e = Rust.or_drop(-> { toss_pair(k, v) }) { @x.entry(k) }
      return (e.or_insert(v); None) unless e.occupied?
      e.rekey
      Rust.or_drop(-> { toss(v, 1) }) { toss(k) }
      Some[e.put(v)]
    end

    def remove(k)
      @x.remove_entry(k).map do |k, v|
        toss(k)
        v
      end
    end

    def renew(k, v, &) = entry(k).or_insert_ref(v).update(&)

    def entry(k)
      e = Rust.or_drop(-> { toss(k) }) do
        @x.key?(k) if @x.is_a?(::Hash) # which hashes it now, and not when something goes in
        @x.entry(k)
      end
      return e.own(@parts.fetch(0, true)) unless e.occupied?
      # A released Rc has no value left to look it up by.
      e.rekey
      toss(k)
      e
    end

    def retain(&) = @x.is_a?(::Hash) ? weed(&) : @x.retain(->(k, v) { toss_pair(k, v) }, &)
    def retain_ref(&) = @x.is_a?(::Hash) ? weed { |k, v| yield(k, IndexRef.new(@x, k)) } : @x.retain_ref(->(k, v) { toss_pair(k, v) }, &)
    def weed = @x.to_a.each { |k, v| yield(k, v) || (@x.delete(k); toss_pair(k, v)) } && nil

    def clear
      pairs = @x.to_a
      sorted = @x.is_a?(BTreeMap)
      @x.clear
      sorted ? Rust.in_spite(pairs) { |k, v| toss_pair(k, v) } : pairs.each { |k, v| toss_pair(k, v) }
      nil
    end

    def clone_from(other)
      clear unless @x.is_a?(BTreeMap)
      old = @x.to_a
      @x.replace(block_given? ? yield(other) : other.deep_dup)
      Rust.in_spite(old) { |k, v| toss_pair(k, v) }
      nil
    end

    def merge!(items)
      items = Rust.iter(items)
      expect(items)
      items.for_each { |k, v| insert(k, v).map { |old| toss(old, 1) } }
      @x
    end

    def append_all(other)
      return @x.append_all(other) if @x.empty?
      return @x.append_all(other) { |x, half| toss(x, half) } if defined?(BTreeShape) && @x.is_a?(BTreeMap)
      twice = []
      pairs = other.to_a
      other.clear
      at = 0
      while at < pairs.size
        k, v = pairs[at]
        at += 1
        old = @x.insert(k, v)
        next if old.none?
        begin
          toss(old.unwrap, 1)
        rescue StandardError
          # The new one was on its way, and gets lost.
          @x.remove(k)
          Rust.in_spite(pairs[at..]) { |a, b| toss_pair(a, b) }
          raise
        end
        # The first pair is not dealt with in the loop, so its key stays until the end.
        at == 1 ? twice << k : toss(k)
      end
      toss_all(twice)
    end

    def keys = TidyPairs.new(@x.iter, 0, @parts)
    alias into_keys keys
    def values = TidyPairs.new(@x.iter, 1, @parts)
  end

  # into_keys and into_values: the other half of each pair goes as it comes along.
  class TidyPairs < Iter
    def initialize(pairs, half, parts) = (@pairs, @half, @parts, @owned = pairs, half, parts, true)
    def owning(_ = true) = self
    def iter = self
    def hint = @pairs.hint
    def trusted? = @pairs.trusted?
    def toss(x, i = @half) = DONE.equal?(x) ? nil : Rust.drop_parts(x, @parts.fetch(i, true))
    def pull = part(@pairs.pull)
    def pull_back = part(@pairs.pull_back)
    def release = Rust.in_spite(@pairs.to_a) { |pair| Rust.in_spite([0, 1]) { |i| toss(pair[i], i) } }

    def part(pair)
      return DONE if DONE.equal?(pair)
      toss(pair[1 - @half], 1 - @half)
      @half == 0 ? pair[0].thaw : pair[1]
    end
  end

  class TidySet < Tidy
    include TidyRange
    def insert(v) = Rust.or_drop(-> { toss(v) }) { @x.insert(v) } || (toss(v); false)
    def remove(v) = @x.take_item(v).map { |old| toss(old) }.some?
    def select!(&) = @x.is_a?(::Set) ? @x.to_a.each { |v| yield(v) || (@x.delete(v); toss(v)) } && nil : @x.select!(->(v, _ = nil) { toss(v) }, &)
    def retain(&) = select!(&)

    def clear
      items = @x.to_a
      sorted = @x.is_a?(BTreeSet)
      @x.clear
      sorted ? toss_all(items) : items.each { |v| toss(v) }
      nil
    end

    def clone_from(other)
      clear unless @x.is_a?(BTreeSet)
      old = @x.to_a
      @x.replace(block_given? ? yield(other) : other.deep_dup)
      toss_all(old)
      nil
    end

    def merge(items)
      items = Rust.iter(items)
      expect(items)
      items.for_each { |v| insert(v) }
      @x
    end

    def append_all(other)
      return @x.append_all(other) if @x.empty?
      return @x.append_all(other) { |x| toss(x) } if defined?(BTreeShape) && @x.is_a?(BTreeSet)
      first, *rest = other.to_a.reject { |v| @x.insert(v) }.partition { |v| v.equal?(other.first.unwrap) }.reverse
      toss_all(first + rest.flatten(1))
      other.clear
    end
  end

  class TidyFlow < Tidy
    def break_value = (toss(@x.continue_value.unwrap, 1) if @x.is_continue; @x.break_value)
    def continue_value = (toss(@x.break_value.unwrap) if @x.is_break; @x.continue_value)
  end

  class TidyEntry < Tidy
    # If the block fails, there is still the key.
    %i[or_insert_with or_insert_with_ref or_insert_with_key or_insert_with_key_ref].each do |m|
      define_method(m) do |&f|
        @x.public_send(m, &f)
      rescue StandardError
        toss(@x.key) unless @x.occupied?
        raise
      end
    end
    def or_insert(v) = (toss(v, 1) if @x.occupied?; @x.or_insert(v))
    def or_insert_ref(v) = (toss(v, 1) if @x.occupied?; @x.or_insert_ref(v))

    def take_out
      k, v = *@x.take_pair
      toss(k)
      v
    end

    def set_to(v)
      return @x.set_to(v) unless @x.occupied?
      old = @x.put(v)
      toss(old, 1)
      @x
    end
  end

  class Flatten
    def flat? = true
  end

  # What was gathered so far goes if the iterator panics. While the closure runs it is the closure's.
  class TidyIter < Tidy
    def fold(acc, &f)
      @x.given = f if f.instance_variable_get(:@given)
      @x.use_up(-> { toss(acc) }) { |x| held, acc = acc, nil; acc = yield(held, x) }
      acc
    end

    def rfold(acc, &f) = TidyIter.new(@x.rev, @parts).fold(acc, &f)

    def try_fold(good, acc, &f)
      @x.tried([f]) if (given = f.instance_variable_get(:@given))
      @x.try_each do |x|
        held, acc = acc, nil
        r = yield(held, x)
        return r unless r.is_a?(good)
        acc = r.unwrap
      end
      good[acc]
    rescue StandardError
      Rust.drop(f) if given && @x.late?
      toss(acc) unless @x.forgets?
      raise
    end

    def try_rfold(good, acc, &f) = TidyIter.new(@x.rev, @parts).try_fold(good, acc, &f)
  end

  class TidyOption < Tidy
    def some? = @x.some?
    def arg(v) = toss(v, 1)
    def rest = some? ? toss(@x.unwrap) : nil
    def unwrap_or(d) = (arg(d) if some?; @x.unwrap_or(d))
    def map_or(d, &) = @x.map_or(d, &).tap { arg(d) if some? }
    def ok_or(e) = (arg(e) if some?; @x.ok_or(e))
    def or(o) = (arg(o) if some?; @x.or(o))
    def and(o) = (some? ? rest : arg(o); @x.and(o))
    def filter
      return @x if @x.none?
      judged = false
      stays = yield(@x.unwrap)
      judged = true
      stays ? @x : (toss(@x.unwrap); None)
    ensure
      toss(@x.unwrap) if judged == false
    end

    def xor(o)
      both(o) if some? && o.some?
      @x.xor(o)
    end

    def both(o)
      rest
    ensure
      arg(o)
    end

    def zip(o)
      return @x.zip(o) if some? == o.some?
      arg(o)
      rest
      None
    end
  end

  # An Option in a variable: `@x` is the cell.
  class TidyCell < Tidy
    # The new one is there even if dropping the old one panics.
    def drop_old
      old = @x.v
      yield.tap { toss(old.unwrap) if old.some? }
    end

    def insert(v) = drop_old { @x.insert(v) }
    def insert_ref(v) = drop_old { @x.insert_ref(v) }
    def get_or_insert(v) = (toss(v) if @x.v.some?; @x.get_or_insert(v))
    def get_or_insert_ref(v) = (toss(v) if @x.v.some?; @x.get_or_insert_ref(v))
  end

  class TidyResult < Tidy
    def ok? = @x.ok?
    def arg(v) = toss(v, 2)
    def drop_ok = ok? ? toss(@x.unwrap) : nil
    def drop_err = ok? ? nil : toss(@x.unwrap_err, 1)
    def unwrap_or(d) = (ok? ? arg(d) : drop_err; @x.unwrap_or(d))
    def map_or(d, &) = @x.map_or(d, &).tap { ok? ? arg(d) : drop_err }
    def or(o) = (ok? ? arg(o) : drop_err; @x.or(o))
    def and(o) = (ok? ? drop_ok : arg(o); @x.and(o))
    def or_default(&) = (drop_err; @x.or_default(&))
    def ok = (drop_err; @x.ok)
    def err = (drop_ok; @x.err)
    def is_ok_and(&) = (drop_err; @x.is_ok_and(&))
    def is_err_and(&) = (drop_ok; @x.is_err_and(&))
    def iter = (drop_err; @x.iter)
  end

  module Cellular
    def tidy(*parts) = TidyCell.new(self, parts)
  end

  class Entry
    def tidy(*parts) = TidyEntry.new(self, parts)
  end

  class Slice
    def tidy(*parts) = TidyList.new(self, parts)
  end

  class Iter
    def tidy(*parts) = TidyIter.new(self, parts)
  end

  class << self
    # One of two, as the block says. The other one gets dropped.
    def pick(a, b, parts)
      or_drop(-> { [b, a].each { |x| drop_parts(x, parts) } }) { yield(a, b) }.tap { |it| drop_parts(it.equal?(a) ? b : a, parts) }
    end

    # Unlike max() and so on, this one sees to it that what it picked is dropped if the other one's drop panics.
    def pick_guarded(cond, a, b, parts)
      it, other = cond ? [a, b] : [b, a]
      drop_parts(other, parts)
      it
    rescue StandardError
      drop_parts(it, parts)
      raise
    end

    def fill_up(n, parts)
      made = []
      n.times { made << yield }
      made
    rescue StandardError
      in_spite(made.reverse) { |x| drop_parts(x, parts) }
      raise
    end

    def clamp_tidily(x, lo, hi, parts)
      it = or_drop(-> { [hi, lo, x].each { |v| drop_parts(v, parts) } }) do
        Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max") unless Rust.le?(lo, hi)
        Rust.lt?(x, lo) ? lo : (Rust.lt?(hi, x) ? hi : x)
      end
      in_spite([hi, lo, x]) { |v| drop_parts(v, parts) unless v.equal?(it) }
      it
    end

    # max_by and so on: `how`. `keys` says how to drop what the block makes of the two.
    def pick_by(how, a, b, parts, keys = nil, &f)
      return pick(a, b, parts) { |x, y| public_send(how, x, y, &f) } unless keys
      l, k = f.(b), f.(a)
      first = Rust.lt?(l, k) == (how == :max_by_key)
      [k, l].each { |v| drop_parts(v, keys) }
      pick(a, b, parts) { |x, y| first ? x : y }
    end

    def then_some(cond, x, parts = false) = cond ? Some[x] : (drop_parts(x, parts); None)
    def repeat(x, n, parts = false)
      return TooMany.new(n) if n > (1 << 40)
      return [].tap { drop_parts(x, parts) } if n == 0
      made = []
      begin
        Array.new(n) { |i| i + 1 < n ? (block_given? ? yield(x) : x.deep_dup).tap { |y| made << y } : x }
      rescue StandardError
        [x, *made].each { |y| drop_parts(y, parts) }
        raise
      end
    end
    def ok_or(cond, e, parts = false) = cond ? (drop_parts(e, parts); Ok[nil]) : Err[e]
  end

  { BTreeMap => TidyMap, HashTable => TidyMap, BTreeSet => TidySet, HashTableSet => TidySet, BinaryHeap => TidyHeap,
    Option => TidyOption, ControlFlow => TidyFlow, Result => TidyResult, ::Array => TidyList, ::Hash => TidyMap, ::Set => TidySet }.each do |type, tidy|
    type.define_method(:tidy) { |*parts| tidy.new(self, parts) }
  end
end

module Rust
  # The same as in runtime/rust.rb, except that a clone that panics takes those made before it along.
  class << self
    def dup_items(items, how, back = false)
      made = []
      items.each { |x| made << (x.nil? ? x : dup_parts(x, yield(made.size), how)) }
      made
    rescue StandardError
      left = made.each_with_index.to_a
      in_spite(back ? left.reverse : left) { |x, i| drop_parts(x, yield(i)) }
      raise
    end

    def dup_pairs(ks, vs, parts = [true, true])
      made = [[], []]
      ks.each_with_index { |k, i| made[0] << yield(k, 0); made[1] << yield(vs[i], 1) }
      made
    rescue StandardError
      ks, vs = made
      drop_parts(ks.pop, parts[0]) if ks.size > vs.size
      in_spite(ks.zip(vs)) { |k, v| in_spite([[k, parts[0]], [v, parts[1]]]) { |x, part| drop_parts(x, part) } }
      raise
    end
  end

  # The start of a range is made first.
  module Ends
    def deep_dup = dup_parts([true], :deep_dup)
  end
  ::Range.prepend(Ends)
  Span.prepend(Ends)
end

class Hash
  def deep_dup = empty? ? {} : Rust.dup_pairs(keys, values) { |x, _| x.deep_dup }.transpose.to_h
end

class Array
  # A clone that panics takes those made before it along.
  def deep_dup
    return [] if empty?
    made = self[0, size] # with room for just these
    return made if plain?
    i = 0
    while i < size
      made[i] = made[i].deep_dup
      i += 1
    end
    made
  rescue StandardError
    Rust.drop_each(made[0, i])
    raise
  end
end

class Tuple
  def deep_dup
    return dup_each unless size == 2 || size == 3
    a = self[0].deep_dup
    i = 1
    b = self[1].deep_dup
    i = 2
    size == 2 ? Tuple[a, b] : Tuple[a, b, self[2].deep_dup]
  rescue StandardError
    Rust.drop_each([a, b][0, i.to_i].reverse)
    raise
  end

  def dup_each
    made = Tuple[*self]
    i = 0
    while i < made.size
      made[i] = made[i].deep_dup
      i += 1
    end
    made
  rescue StandardError
    Rust.drop_each(made[0, i].reverse)
    raise
  end
end
