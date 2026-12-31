# ---- which keys a BTreeMap looks at ----

module Rust
  # Included if comparing two keys does something one can see. The keys are in one sorted array as
  # always, but next to it stands the shape of std's tree, and searches go down that, node by node.
  class BTreeShape
    CAPACITY = 11
    MIN = 5
    Node = ::Struct.new(:n, :kids) do
      def total = kids ? n + kids.sum(&:total) : n
      def copy = Node.new(n, kids&.map(&:copy))
    end

    attr_accessor :root

    # As std builds one from sorted items: every node full, except on the right border.
    def initialize(count = 0)
      @root = Node.new(0)
      path = [@root]
      count.times do
        next path[-1].n += 1 if path[-1].n < CAPACITY
        path.pop until path.empty? || path[-1].n < CAPACITY
        path = [@root = Node.new(0, [@root])] if path.empty?
        path[-1].n += 1
        height = height_of(path[-1]) - 1
        path[-1].kids << height.times.inject(Node.new(0)) { |kid, _| Node.new(0, [kid]) }
        path << path[-1].kids[-1] while path[-1].kids
      end
      node = @root
      while node.kids
        steal_left(node, node.n, MIN - node.kids[-1].n) if node.kids[-1].n < MIN
        node = node.kids[-1]
      end
    end

    def copy = BTreeShape.new.tap { |s| s.root = @root.copy }
    def height_of(node) = node.kids ? 1 + height_of(node.kids[0]) : 0

    # The block compares with the key at some index. Where the key is, or ~ where it would go.
    def seek
      node, at = @root, 0
      loop do
        i = 0
        while i < node.n
          kv = node.kids ? at + node.kids[i].total : at
          c = yield(kv)
          return kv if c == 0
          break if c < 0
          at = kv + 1
          i += 1
        end
        return ~at unless node.kids
        node = node.kids[i]
      end
    end

    # Where edges and keys of a node are, in a range search: goes on from the `from`th key.
    def scan(node, at, from)
      from.times { |i| at += (node.kids ? node.kids[i].total : 0) + 1 }
      i = from
      while i < node.n
        kv = node.kids ? at + node.kids[i].total : at
        c = yield(kv)
        return [i, at, c == 0] if c <= 0
        at = kv + 1
        i += 1
      end
      [i, at, false]
    end

    # One end of a range in one node: which edge to follow, where that starts, and how to go on.
    # `key` is what to look for, or :first or :last if that is settled.
    def bound(node, at, key, after, from, &)
      return [0, at, key] if :first.equal?(key)
      return [node.n, at + node.total - (node.kids ? node.kids[-1].total : 0), key] if :last.equal?(key)
      i, start, found = scan(node, at, from) { |kv| yield(key, kv) }
      return [i, start, key] unless found
      after ? [i + 1, start + (node.kids ? node.kids[i].total : 0) + 1, :first] : [i, start, :last]
    end

    # The indexes a range covers. Both ends go down together until they part.
    def span(lo, lo_after, hi, hi_after, &)
      low = high = @root
      a = b = 0
      together = true
      loop do
        i, a, lo = bound(low, a, lo, lo_after, 0, &)
        j, b, hi = bound(high, b, hi, hi_after, together ? i : 0, &)
        unless low.kids
          return [a, b]
        end
        low, high = low.kids[i], high.kids[j]
        together &&= i == j
      end
    end

    # A new key at this index.
    def add(at)
      node, path = @root, []
      while node.kids
        i = 0
        while at > (t = node.kids[i].total)
          at -= t + 1
          i += 1
        end
        path << [node, i]
        node = node.kids[i]
      end
      right = put(node, at, nil)
      while right
        return @root = Node.new(1, [@root, right]) if path.empty?
        parent, i = path.pop
        right = put(parent, i, right)
      end
    end

    # Puts a key, and what is to the right of it, into a node. If that has to be split: the right half.
    def put(node, i, kid)
      right = nil
      if node.n == CAPACITY
        middle, i, to_right = i < 5 ? [4, i] : (i == 5 ? [5, 5] : (i == 6 ? [5, 0, true] : [6, i - 7, true]))
        right = Node.new(CAPACITY - middle - 1, node.kids&.slice!(middle + 1..))
        node.n = middle
        node = right if to_right
      end
      node.n += 1
      node.kids&.insert(i + 1, kid)
      right
    end

    def take(at)
      node, path = @root, []
      while node.kids
        i = 0
        while i < node.n && at > (t = node.kids[i].total)
          at -= t + 1
          i += 1
        end
        path << [node, i]
        inner = i < node.n && at == node.kids[i].total
        node = node.kids[i]
        next unless inner
        # The last key before it takes its place.
        (path << [node, node.n]; node = node.kids[-1]) while node.kids
        break
      end
      node.n -= 1
      node = mend(node, path) while node
    end

    # Takes from a neighbour, or joins it. In that case the parent may need the same.
    def mend(node, path)
      parent, i = path.pop
      unless parent
        @root = node.kids[0] if node.n == 0 && node.kids
        return
      end
      return node.kids ? nil : parent if node.n >= MIN
      left = i > 0 ? i - 1 : 0
      a, b = parent.kids[left], parent.kids[left + 1]
      if a.n + b.n + 1 <= CAPACITY
        a.n += b.n + 1
        a.kids&.concat(b.kids)
        parent.kids.delete_at(left + 1)
        parent.n -= 1
        return parent
      end
      i > 0 ? steal_left(parent, i, MIN - node.n) : steal_right(parent, MIN - node.n)
      node.kids ? nil : parent
    end

    def steal_left(parent, i, count)
      a, b = parent.kids[i - 1], parent.kids[i]
      a.n -= count
      b.n += count
      b.kids&.unshift(*a.kids.pop(count))
    end

    def steal_right(parent, count)
      a, b = parent.kids[0], parent.kids[1]
      a.n += count
      b.n -= count
      a.kids&.concat(b.kids.shift(count))
    end
  end

  class BTreeMap
    def initialize = set([], [])
    def clear = (set([], []); @rooted = nil)
    def shape = @shape ||= BTreeShape.new(@ks.size)
    def initialize_copy(other) = (super; @shape = other.shape.copy)

    # `how` is what sort_exactly has to know about the items.
    def load(pairs, set = false, how = [8, false, true])
      given, pairs = pairs, pairs.map { |k, v| [k, v] }
      at = asking = done = nil
      set ? pairs.sort_exactly(:stable, :key, true, *how, &:first) : pairs.sort_exactly(:stable, :cmp, true, *how) { |a, b| Rust.cmp(a[0], b[0]) }
      kept = []
      pairs.each_with_index do |(k, v), i|
        at, asking = i, true
        twice = i + 1 < pairs.size && !Rust.ne(k, pairs[i + 1][0])
        asking = false
        twice ? (yield Tuple[k, v] if block_given?) : kept << pairs[i]
      end
      done = true
      set(kept.map(&:first), kept.map(&:last))
    ensure
      # If somebody panics, this is what there is to drop, first one first. What is in the tree by then, std forgets.
      pairs = [*pairs[at, asking ? 1 : 0], *pairs[at + 2..], *pairs[at + 1, 1]] if at
      given.replace(pairs) if !done && given.is_a?(Array) && !given.frozen?
    end

    def set(ks, vs) = (@ks, @vs, @shape, @known = ks, vs, nil, nil; self)
    def replace(other) = set(other.ks.dup, other.vs.dup).tap { @shape, @rooted = other.shape.copy, other.rooted }
    def twin(ks, vs) = BTreeMap.new.set(ks, vs).tap { |m| m.instance_variable_set(:@shape, shape.copy) }

    # What an entry() has found out it need not ask again.
    def seek(k) = @known && @known[0].equal?(k) ? @known[1] : shape.seek { |i| k <=> @ks[i] }
    def spot(k) = (i = seek(k)) < 0 ? ~i : i
    def find(k) = (i = seek(k)) < 0 ? nil : i
    def entry(k) = (@known = nil; @known = [k, seek(k)]; Entry.new(self, k))

    def first_entry = empty? ? None : (@known = [@ks[0], 0]; Some[Entry.new(self, @ks[0]).bare])
    def last_entry = empty? ? None : (@known = [@ks[-1], size - 1]; Some[Entry.new(self, @ks[-1]).bare])

    # Only for keys that keep quiet: how often std would ask here is not known.
    alias cut_off split_off
    def split_off(k) = cut_off(k).tap { @shape = @known = nil }

    # Goes through both at once, as std does. The block gets what that drops: (value, 1) or (key, 0).
    def append_all(other, &toss)
      return if other.empty?
      return (replace(other); other.clear; nil) if empty?
      toss ||= ->(*) {}
      pairs = other.to_a
      other.clear
      @known = kept = at = nil
      first = true
      until pairs.empty?
        k, v = pairs.shift
        ours = [[v, 1], [k, 0]] # what there is to drop if something goes wrong here
        at ||= shape.seek { |i| k <=> @ks[i] }.then { |i| i < 0 ? ~i : i }
        at += 1 while at < size && (c = @ks[at] <=> k) < 0
        if at < size && c == 0
          key, old = @ks.delete_at(at), @vs.delete_at(at)
          shape.take(at)
          # The first key is not dealt with in std's loop, and stays until the end.
          # If `old` panics, `v` is what a function was about to return, and rustc forgets those.
          kept = [[k, 0]] if first
          ours = [[key, 0], *([[k, 0]] unless first)]
          toss.(old, 1)
          put_new(at, key, v)
          ours = []
          toss.(k, 0) unless first
        else
          ours = []
          put_new(at, k, v)
          at += 1
        end
        first = false
      end
      nil
    ensure
      Rust.in_spite([*ours, *pairs.flat_map { |a, b| [[a, 0], [b, 1]] }, *kept]) { |x, half| toss.(x, half) } if pairs
    end

    def put_new(i, k, v)
      @ks.insert(i, k)
      @vs.insert(i, v)
      shape.add(i)
      @known &&= [@known[0], i]
    end

    def []=(k, v)
      i = seek(k)
      i < 0 ? put_new(~i, k, v) : @vs[i] = v
    end

    def insert(k, v)
      @known = nil
      i = seek(k)
      return (put_new(~i, k, v); None) if i < 0
      old, @vs[i] = @vs[i], v
      Some[old]
    end

    def remove_at(i)
      shape.take(i)
      @known = nil
      @rooted = true
      Tuple[@ks.delete_at(i), @vs.delete_at(i)]
    end

    %i[get get_mut get_mut_ref fetch key? remove remove_entry get_key_value].each do |m|
      plain = instance_method(m)
      define_method(m) { |k| (@known = nil unless @known && @known[0].equal?(k); plain.bind_call(self, k)) }
    end

    def retain_at(toss = nil)
      i = 0
      n = 0
      size.times { yield(n) ? n += 1 : remove_at(n).then { |k, v| toss&.call(k, v) } }
      nil
    end

    def reach(lo) = lo.equal?(Bound::Unbounded) ? 0 : shape.span(lo.v, lo.is_a?(Bound::Excluded), :last, false) { |k, i| k <=> @ks[i] }[0]

    def span(range, what = "Map")
      lo, hi = bounds(range)
      return [0, 0] if empty? && !@rooted
      if !lo.equal?(Bound::Unbounded) && !hi.equal?(Bound::Unbounded)
        BTreeMap.refuse_span(1, what) if lo.is_a?(Bound::Excluded) && hi.is_a?(Bound::Excluded) && Rust.eq(lo.v, hi.v)
        BTreeMap.refuse_span(0, what) if Rust.gt?(lo.v, hi.v)
      end
      return [0, 0] if empty?
      a, b = [lo, hi].map { |x| x.equal?(Bound::Unbounded) ? nil : x.v }
      shape.span(a.nil? ? :first : a, lo.is_a?(Bound::Excluded), b.nil? ? :last : b, hi.is_a?(Bound::Included)) { |k, i| k <=> @ks[i] }
    end
  end

  class Iter
    def to_btree_map_by(*how) = whole { |all| BTreeMap.new.tap { |m| m.load(all, false, how) { |pair| toss(Tuple[*pair]) } } }
    def to_btree_set_by(*how) = whole do |all|
      pairs = all.map { |x| [x, nil] }
      BTreeSet.new.tap { |s| s.m.load(pairs, true, how) { |x, _| toss(x) } }
    ensure
      all.replace(pairs.map(&:first)) if pairs
    end
  end

  class BTreeSet
    def append_all(other, &toss) = @m.append_all(other.m) { |x, half| toss.(x) if toss && half == 0 }

    def insert(x) = (i = @m.tap(&:forget).seek(x)) < 0 ? (@m.put_new(~i, x, nil); true) : false

    def replace_item(x)
      i = @m.tap(&:forget).seek(x)
      return (@m.put_new(~i, x, nil); None) if i < 0
      old, @m.ks[i] = @m.ks[i], x
      Some[old]
    end

    FEW = 16 # so many times smaller, and it is quicker to look each key up

    def union(o) = InStep.new(:union, @m.ks, o.m.ks)
    def symmetric_difference(o) = InStep.new(:symmetric, @m.ks, o.m.ks)
    def is_disjoint(o) = Iter::DONE.equal?(intersection(o).pull)

    def intersection(o)
      a, b = @m.ks, o.m.ks
      return InStep.new(:all, [], []) if a.empty? || b.empty?
      low, high = a[0] <=> b[-1], a[-1] <=> b[0]
      return InStep.new(:all, [], []) if low > 0 || high < 0
      return InStep.new(:all, [low == 0 ? a[0] : a[-1]], []) if low == 0 || high == 0
      return InStep.new(:in, a, o) if a.size <= b.size / FEW
      b.size <= a.size / FEW ? InStep.new(:in, b, self) : InStep.new(:both, a, b)
    end

    def |(o) = in_order(union(o))
    def &(o) = in_order(intersection(o))
    def -(o) = in_order(difference(o))
    def ^(o) = in_order(symmetric_difference(o))

    # Nobody compares them again, but std looks whether two in a row are the same.
    def in_order(items)
      ks = items.to_a
      ks = ks.each_with_index.reject { |k, i| i + 1 < ks.size && !Rust.ne(k, ks[i + 1]) }.map(&:first)
      BTreeSet.new.tap { |s| s.m.set(ks, [nil] * ks.size).rooted = true }
    end

    def difference(o)
      a, b = @m.ks, o.m.ks
      return InStep.new(:all, a, []) if a.empty? || b.empty?
      low, high = a[0] <=> b[-1], a[-1] <=> b[0]
      return InStep.new(:all, a, []) if low > 0 || high < 0
      return InStep.new(:all, low == 0 ? a.drop(1) : a[...-1], []) if low == 0 || high == 0
      a.size <= b.size / FEW ? InStep.new(:out, a, o) : InStep.new(:difference, a, b)
    end

    def is_subset(o)
      a, b = @m.ks, o.m.ks
      return a.empty? if a.empty? || b.empty? || a.size > b.size
      return false if (low = a[0] <=> b[0]) < 0
      return false if (high = a[-1] <=> b[-1]) > 0
      rest = a[(low == 0 ? 1 : 0)...(high == 0 ? a.size - 1 : a.size)] || []
      return rest.all? { |x| o.include?(x) } if rest.size <= b.size / FEW
      j = 1
      rest.all? do |x|
        c = -1
        (c = b[j] <=> x; j += 1) while c < 0 && j < b.size - 1
        c == 0
      end
    end
  end

  # What two sets have, or do not have, in common, found as std does it: when somebody asks for the next one.
  # `@b` is a list to walk along with the other, or a set to look things up in.
  class InStep < Iter
    def initialize(how, a, b)
      super()
      @how, @a, @b, @i, @j = how, a, b, 0, 0
    end

    def pull
      loop do
        more, other = @i < @a.size, @b.is_a?(::Array) && @j < @b.size
        case @how
        when :all then return more ? @a[(@i += 1) - 1] : DONE
        when :in, :out
          return DONE unless more
          x = @a[(@i += 1) - 1]
          return x if @b.include?(x) == (@how == :in)
          next
        when :both then return DONE unless more && other
        when :difference then return DONE unless more
        else return DONE unless more || other
        end
        c = more && other ? @a[@i] <=> @b[@j] : (more ? -1 : 1)
        x = c > 0 ? @b[@j] : @a[@i]
        @i += 1 if c <= 0
        @j += 1 if c >= 0
        return x if @how == :union || c != 0 && @how == :symmetric || c == 0 && @how == :both || c < 0 && @how == :difference
      end
    end

    def hint
      a = @a.size - @i
      b = @b.size - @j
      case @how
      when :all then [a, a]
      when :in then [0, a]
      when :both then [0, [a, b].min]
      when :union then [[a, b].max, a + b]
      when :symmetric then [0, a + b]
      else [[a - b, 0].max, a]
      end
    end
  end

  class BTreeMap
    def forget = @known = nil
    def recall(k) = @known = [k, @known[1]]

    # Looks for a key by what it can be borrowed as.
    def stored(q)
      i = shape.seek { |at| q <=> yield(@ks[at]) }
      k = i < 0 ? NOT_STORED : @ks[i]
      @known = [k, i]
      k
    end
  end

  class BTreeSet
    def stored(q, &) = @m.stored(q, &)
  end

  class << self
    alias stored_anywhere stored
    def stored(coll, q, &) = coll.respond_to?(:stored) ? coll.stored(q, &) : stored_anywhere(coll, q, &)
  end
end
