# frozen_string_literal: true

# ---- capacity ----

module Rust
  # What std's containers would have allocated. Only programs that ask for a capacity load this:
  # it follows every push. How far an empty Vec first grows depends on the size of its items (see
  # LEAST), which only the program's text knows, so all three possibilities are kept up to date.
  # `@heads` is where a VecDeque's first item would sit in its ring, for as_slices().
  # `@caps` is the three of them, or one number that says as much, because most lists are only filled one by one: 16 is a list
  # that has doubled its room up to there, with [16, 16, 16], and 2 one with [8, 4, 2]; -5 is one with room for 5, whatever is in it.
  # `@least` is the smallest of the three: below that nothing happens.
  module Growth
    LEAST = [8, 4, 1].freeze
    ZERO = [0, 0, 0].freeze

    def self.kind(bytes) = bytes <= 1 ? 0 : (bytes <= 1024 ? 1 : 2)

    def held = size

    def caps
      c = @caps || (frozen? ? -held : pin)
      return c if c.is_a?(::Array)
      c > 0 ? [c < 8 ? 8 : c, c < 4 ? 4 : c, c] : [-c, -c, -c]
    end

    def full? = @caps.nil? || @caps.is_a?(::Integer) && @caps.abs == held && !@caps.between?(1, 7)

    # Before something leaves: there is room for it afterwards, too.
    def pin = @caps || (@caps = -(@least = held))

    def hold(caps)
      a, b, c = caps
      a = b if b < a
      @least = c < a ? c : a
      @caps = caps
    end
    def heads = @heads ||= ZERO

    # Only a VecDeque goes round. Nobody says which of the two an Array is, but some things only happen to one.
    def ring? = @ring
    def as_ring = (@ring = true; self)

    def allot(caps, heads = ZERO) = (hold(caps); @heads = heads; self)

    # Has room for what is in it, and no more.
    def exact = (@least = @caps = @heads = nil; self)

    # An exact copy, down to its spare room. A `dup` has none.
    def keep = dup.allot(caps, heads)
    def initialize_copy(other) = (super; @least = @caps = @heads = nil)

    # Makes room for `n` items in all.
    def room(n, exact = false)
      return if n <= (@least || held)
      one = @caps || -held
      # What doubles comes out as one number again, except for a few small ones that were made otherwise.
      if !exact && one.is_a?(::Integer) && (@heads.nil? || ZERO.equal?(@heads)) && (one <= 0 || one >= 8 || n == one + 1 && one & (one - 1) == 0)
        one = one.abs * 2
        @least = @caps = n > one ? n : one
        return
      end
      a, b, c = caps
      return regrow { |c, k| n <= c ? c : (exact ? n : [c * 2, n, LEAST[k]].max) } unless heads.equal?(ZERO)
      # Any Vec that is filled one by one comes through here a few times.
      a = n <= a ? a : (exact ? n : Growth.doubled(a, n, 8))
      b = n <= b ? b : (exact ? n : Growth.doubled(b, n, 4))
      c = n <= c ? c : (exact ? n : Growth.doubled(c, n, 1))
      hold([a, b, c])
    end

    def self.doubled(cap, n, least)
      cap *= 2
      cap = n if n > cap
      cap < least ? least : cap
    end

    # What extend() does when it cannot trust the iterator: whenever it is full, it asks how many
    # more there will be at least. A VecDeque also asks before the first.
    def room_for_more(n, least, ask)
      regrow { |c, k| (ask || n == c) && n + least > c ? [c * 2, n + least, LEAST[k]].max : c }
    end

    def regrow
      old = caps
      hold(Array.new(3) { |k| yield(old[k], k) })
      return if heads == ZERO || @caps == old
      @heads = heads.each_with_index.map do |h, k|
        front = old[k] - h
        next h if h <= old[k] - held
        back = held - front
        front > back && @caps[k] - old[k] >= back ? h : @caps[k] - front
      end
    end

    def shrink_room(least)
      n = [held, least].max
      old = caps
      @heads = heads.each_with_index.map do |h, k|
        next h if old[k] <= n
        next 0 if held == 0
        cut = (n + 1..old[k]).cover?(h + held)
        next 0 if h >= n && cut
        next h if cut || h + held <= old[k]
        n - (old[k] - h)
      end
      hold(old.map { |c| [c, n].min })
    end

    def turn(by) = (c = caps; @heads = heads.each_with_index.map { |h, k| c[k] == 0 ? 0 : (h + by) % c[k] })
  end

  module VecGrowth
    include Growth
    def <<(x) = (room(size + 1) unless (n = @least) && size < n; super)
    def push(*xs) = (room(size + xs.size); super)
    def concat(*lists) = (room(lists.size == 1 ? size + lists[0].size : size + lists.sum(&:size)); super)
    def unshift(*xs) = (@ring = true; room(size + xs.size); turn(-xs.size); super)
    def shift(...) = (@ring = true; turn(1); super)
    def insert(i, *xs) = (room(size + xs.size); turn(-xs.size) if size - i >= i; super)
    def delete_at(i) = (pin; turn(1) if size - i - 1 >= i; super)
    def clear = (pin; @heads = ZERO; super)
    def pop(...) = (pin; super)
    def slice!(...) = (pin; super)
    def select!(...) = (pin; super)
    def resize(n, x) = (room(n); super)
    def resize_by(n, &) = (room(n); super)

    # `*v = other` takes over the other's allocation; refill is for methods that only rearrange.
    def replace(other) = (c = other.is_a?(Growth) ? [other.caps, other.heads] : [[n = other.size, n, n], ZERO]; super; allot(*c))
    def refill(items) = (c = [caps, heads]; replace(items); allot(*c))

    def splice_at(range, items, bytes = 8)
      lo, hi = bounds(range)
      items = items.is_a?(Iter) ? items.to_vec(bytes, 0) : items.to_a
      c = caps
      gone = self[lo...hi]
      self[lo...hi] = items
      final = size
      hold(c)
      room(final) if items.size > hi - lo
      Iter.of(gone)
    end

    def drain(range)
      lo, hi = bounds(range)
      pin
      back = size - hi
      lo == 0 && back == 0 ? @heads = ZERO : (turn(hi - lo) if lo < back)
      super
    end

    def rotate_deque!(n)
      @ring = true
      return super if n.abs > size
      c = caps
      n < 0 ? (-n <= size + n ? turn(n) : turn(size + n)) : (n <= size - n ? turn(n) : turn(n - size))
      super.allot(c, @heads)
    end

    def seam(k) = (@ring = true; heads[k] + size <= caps[k] ? size : caps[k] - heads[k])
    def halves(bytes, mut = false) = seam(Growth.kind(bytes)).then { |at| Tuple[view(0, at, mut), view(at, size, mut)] }

    def make_contiguous(bytes)
      k = Growth.kind(bytes)
      return self if seam(k) == size
      front = caps[k] - heads[k]
      back = size - front
      free = caps[k] - size
      head = free >= front ? 0 : (free >= back ? back : (front > back ? free : 0))
      allot(caps, [head] * 3)
    end
  end

  module TextGrowth
    include Growth
    def held = bytesize
    def <<(s) = (room(bytesize + s.bytesize) unless @least && bytesize + s.bytesize <= @least; super)
    def clear = (pin; super)
    def slice!(...) = (pin; super)
    def deep_dup = dup
    def insert_byte(i, s) = (room(bytesize + s.bytesize); super)
    def replace(other) = (c = other.caps; super; allot(c))
    def refill(s) = (c = caps; replace(s); allot(c))

    def write_fmt(args) = Rust::Formatter.new { |s| (self << s; Rust::FINE) }.write_fmt(args)

    # replace() has a good guess if the text gets longer, and none if not. replacen() always starts at 32.
    def replace_pat(pat, to, n = nil)
      from = pat.is_a?(::Symbol) ? pat.name : pat
      known = from.is_a?(::String)
      return super.allot([bytesize] * 3) if known && !n && from.bytesize == 1 && to.bytesize == 1 && from.ascii_only? && to.ascii_only?
      out = (+"").allot([n ? 32 : (known && from.bytesize <= to.bytesize ? bytesize : 0)] * 3)
      at = 0
      it = match_indices(pat)
      (n ? it.take(n) : it).each do |i, part|
        out << byteslice(at, i - at) << to
        at = i + part.bytesize
      end
      out << byteslice(at..)
    end

    def replace_bytes(range, to)
      before = bytesize
      c = caps
      super
      final = bytesize
      hold(c)
      room(final) if final > before
      self
    end
  end

  # HashMap and HashSet: a power of two of buckets, seven eighths of which may be used.
  module TableGrowth
    def buckets = @buckets || sized(HashTable.buckets_for(size))
    def sized(n) = (@room = HashTable.room(n); @buckets = n)
    def allot(n) = (sized(n); self)
    def keep = dup.allot(buckets)
    def deep_dup = super.allot(buckets)
    def dup_parts(...) = super.allot(buckets)
    def initialize_copy(other) = (super; sized(other.buckets))

    def reserve(more)
      buckets
      full = @room
      sized(HashTable.buckets_for(Rust.fits_table([size + more, full + 1].max, 8))) if size + more > full
    end

    def shrink_room(least) = sized([buckets, HashTable.buckets_for([size, least].max)].min)
    def insert(*x) = (reserve(1) unless @room && size < @room; super)
    def entry(k) = (reserve(1) unless key?(k); super)

    def renew(k, v)
      reserve(1) unless (x = self[k])
      self[k] = yield(x || v)
      nil
    end

    %i[clear delete delete? select! subtract].each { |m| define_method(m) { |*args, &f| (buckets; super(*args, &f)) } }
    def replace(other) = (n = other.buckets; super; allot(n))
  end

  # A Vec being consumed: it remembers whose allocation it is, and how big its items are.
  class VecIter < ArrayIter
    attr_reader :at, :item_size, :align
    def initialize(array, size, align) = (super(array, true); @caps = array.caps; @item_size = size; @align = align)
    def source = self
    def caps = @caps

    def pass_on
      return [].concat(rest_array) if @i > 0 && @j - @i < @caps.min / 2
      reuse(rest_array).allot(@caps)
    end

    # The new Vec is where the old one was, so it is the old one.
    def reuse(items) = @a.equal?(items) ? items : @a.replace(items)

    # A VecDeque takes over the buffer with what is left in it, wherever that begins.
    def to_deque(_size, _align) = (from = @i; reuse(rest_array).allot(@caps, @caps.map { from }).as_ring)
  end

  # That of a BinaryHeap always passes its memory on.
  class HeapIter < VecIter
    def pass_on = reuse(rest_array).allot(@caps)
    def trusted? = false # std does not vouch for its length
    def indexed? = false
    def at_once? = false
    def to_deque(size, align) = to_vec(size, align)
  end

  # `into_iter()` of a VecDeque, which can become one again.
  class DequeIter < ArrayIter
    def initialize(array, size, _align) = (super(array, true); @caps, @heads, @item_size = array.caps, array.heads, size)
    def indexed? = false
    def to_deque(_size, _align)
      from, rest = @i, rest_array
      list = @a.equal?(rest) ? rest : @a.replace(rest)
      list.allot(@caps, @caps.zip(@heads).map { |c, h| c == 0 ? 0 : (h + from) % c }).as_ring
    end
  end

  class Iter
    # The Vec whose memory a collect() could reuse.
    def source = nil

    # collect::<Vec<_>>(), for items of this size.
    def to_deque(size, align) = to_vec(size, align)

    def to_vec(size, align)
      src = source
      return src.pass_on if equal?(src)
      if src && src.align == align && size > 0 && src.item_size >= size
        caps = src.caps
        return src.reuse(to_a).allot(caps.map { |c| c * src.item_size / size })
      end
      anew
      if trusted?
        n = hint[1]
        Rust.fits(n || ENDLESS[0], size)
        list = to_a
        return list.size == n ? list.exact : list.allot([n, n, n])
      end
      first = pull
      return (release; []) if DONE.equal?(first)
      least = [hint[0] + 1, ENDLESS[0]].min
      Rust.fits(least, size)
      out = [first].allot(Growth::LEAST.map { |n| [n, least].max })
      Rust.extend(out, self, :vec, size)
    rescue StandardError
      release
      Rust.in_spite(out) { |x| toss(x) } if out
      raise
    end

    # `kind`: what String is collected from. Of several Strings, the first is reused.
    def to_text(kind)
      return Rust.extend(+"", self, kind) unless kind == :owned
      first = pull
      DONE.equal?(first) ? (release; +"") : Rust.extend(first.is_a?(Cow) ? first.into_owned : first, self, kind)
    rescue StandardError
      release
      raise
    end

    def to_heap_of(size, align) = BinaryHeap.new(to_vec(size, align))
    def to_rc_of(size, align) = Rc.new(to_vec(size, align))
    def to_btree_map_of(size, align) = BTreeMap.from(to_vec(size, align)) { |pair| toss(pair) }
    def to_btree_set_of(size, align) = BTreeSet.new(to_vec(size, align)) { |x| toss(x) }
    def to_hash_set = into_table(Set.new) { |t, x| t.insert(x) || toss(x) }
    def to_hash_map
      into_table({}) do |t, (k, v)|
        old = t.insert(k, v)
        toss(Tuple[k, old.unwrap]) if old.some?
      end
    end

    def into_table(table)
      table.reserve(hint[0])
      safely(table) { |x| yield(table, x) }
    end
  end

  # Both halves make room for what is promised, and then take item by item.
  Iter.prepend(Module.new do
    def unzip(*into)
      least = hint[0]
      lists = into.map do |how, *|
        next how.tap { |f| f.list.reserve(least) if least > 0 && (f.list.is_a?(::Hash) || f.list.is_a?(Set)) } if how.is_a?(Filled)
        list = { to_hash_map: {}, to_hash_set: Set.new }.fetch(how) { [] }
        list.is_a?(::Array) ? list.room(least) : list.reserve(least) if least > 0
        list
      end
      use_up { |x| lists.each_with_index { |l, i| l.is_a?(::Array) || l.is_a?(Filled) ? l << x[i] : l.insert(*x[i]) } }
      Tuple.new(into.zip(lists).map { |(how, *more), l| how.is_a?(Filled) ? how.list : how == :to_heap_of ? BinaryHeap.new(l) : (%i[to_vec to_deque to_hash_map to_hash_set].include?(how) ? l : Iter.of(l).public_send(how, *more)) })
    rescue StandardError
      drop_halves(lists) if lists && @owned
      raise
    end
  end)

  [Map, Filter, FilterMap, TakeWhile, SkipWhile, MapWhile, Skip, Take, Enumerate, Inspect, Shunt].each { |c| c.define_method(:source) { @it&.source } }
  ByRef::Replaced.define_method(:source) { @it.source }
  ByRef::Replaced.define_method(:to_vec) { |*how| @it.to_vec(*how) }
  [Cloned, Copied].each { |c| c.define_method(:source) { nil } }

  class << self
    prepend(Module.new do
      def with_capacity(x, n, size)
        super
        inner = x.is_a?(BinaryHeap) ? x.a : (x.class.name == "Rust::Path" ? x.s : nil)
        return x.tap { inner.allot([n, n, n]) } if inner
        x.is_a?(TableGrowth) ? x.allot(HashTable.buckets_for(n)) : x.allot([n, n, n])
      end

      def reserve(x, n, size, exact = false)
        super(x, n, size)
        table?(x) ? x.is_a?(TableGrowth) && x.reserve(n) : x.room(x.held + n, exact)
        nil
      end

      def reserve_exact(x, n, size) = reserve(x, n, size, true)
      def shrink(x, least = 0) = (x.is_a?(HashTable) || x.is_a?(HashTableSet) ? x.shrink(least) : x.shrink_room(least); nil)
      def keep(x) = x.respond_to?(:keep) ? x.keep : super
      def deque(x) = x.to_a.then { |a| a.allot(a.caps) }
      def plus(a, b) = a << b
      def clone_from(x, y)
        return clone_cow(x, y) if x.is_a?(Cellular)
        return clone_from(x.s, y.s) if x.class.name == "Rust::Path"
        y = y.deep_dup
        return x.replace(y) unless x.is_a?(Growth)
        x.clear
        x.is_a?(::String) ? x << y : x.concat(y)
      end

      # What is owned on both sides moves into the room there is.
      def clone_cow(cell, y)
        [cell.v, y].all?(Cow::Owned) ? clone_from(cell.v.v, y.v) : cell.v = y.deep_dup
        nil
      end

      def digits(n, most) = (+"").allot([n < 0 ? most + 1 : most] * 3) << n.to_s

      # format!(): the buffer starts at a guess and grows piece by piece.
      def formatted(guess, args)
        out = (+"").allot([guess] * 3)
        args.write_to(Formatter.new { |s| (out << s; FINE) })
        out
      rescue FormatStop
        format_failed
      end

      # `kind`: :chars or :deque, where that makes a difference. `size`: that of an item.
      def extend(x, items, kind = nil, size = 8)
        case x
        when ::String
          items = Rust.iter(items)
          x.room(x.bytesize + items.hint[0]) if kind == :chars
          x.room(x.bytesize + items.rest_array.sum(&:bytesize)) if kind == :whole
          items.for_each { |s| x << (s.is_a?(Symbol) ? s.name : (s.is_a?(::String) ? s : s.v)) } # or a Cow
          x
        when ::Array
          items = Rust.iter(items)
          if items.trusted?
            return x.concat(items.to_a) if items.hint[0] >= 1 << 60 # for its panic
            x.room(x.size + items.hint[0])
            items.for_each { |v| x << v }
            return x
          end
          first = kind == :deque
          k = Growth.kind(size)
          cap = x.caps[k]
          items.each do |v|
            if first || cap == x.size
              x.room_for_more(x.size, items.hint[0] + 1, first)
              cap = x.caps[k]
            end
            first = false
            x << v
          end
          items.release
          x
        when TableGrowth, HashTable, HashTableSet
          items = Rust.iter(items)
          least = items.hint[0]
          x.reserve(x.empty? ? least : (least + 1) / 2)
          items.for_each do |v|
            next x.insert(v) || items.toss(v) if x.is_a?(::Set) || x.is_a?(HashTableSet)
            old = x.insert(*v)
            items.toss(Tuple[v[0], old.unwrap]) if old.some?
          end
          x
        else super
        end
      rescue StandardError
        items.release if items.is_a?(Iter)
        raise
      end
    end)

    def capacity(x, size)
      return x.capacity if x.is_a?(HashTable) || x.is_a?(HashTableSet)
      if x.is_a?(TableGrowth)
        least = size <= 1 ? HashTable::WIDTH : (size <= 3 && HashTable::WIDTH == 16 ? 8 : 4)
        return HashTable.room(x.buckets == 0 ? 0 : [x.buckets, least].max)
      end
      return INT_RANGES[:usize].end if size == 0
      x.caps[Growth.kind(size)]
    end
  end

  ::Array.prepend(VecGrowth)
  ::String.prepend(TextGrowth)
  ::Hash.prepend(TableGrowth)
  ::Set.prepend(TableGrowth)
end
