# frozen_string_literal: true

# ---- sorting, comparison for comparison ----

module Rust
  # std's sorts: insertion sort for a few items, driftsort (stable) and ipnsort (unstable) for more.
  # Ruby's own sort gives the same answer nearly always, and fast. This is for when somebody would
  # notice: a comparison that does more than compare, or ties that an unstable sort may reorder.
  # What std does depends on how big an item is, whether it is Copy, and whether it is free of cells.
  class Sorter
    def initialize(v, size, copy, frozen, &less)
      @v = v
      @size = size
      @copy = copy
      @frozen = frozen
      @less = less
    end

    def less(a, b) = @less.call(a, b)

    def stable
      n = @v.size
      return if n < 2 || @size == 0
      return insertion(@v, 0, n, 1) if n <= 20
      want = [n - n / 2, [n, 8_000_000 / @size].min, 48].max
      @scratch = [4096 / @size, want].max
      drift(0, n, n <= few * 2)
    end

    def unstable
      n = @v.size
      return if n < 2 || @size == 0
      return insertion(@v, 0, n, 1) if n <= 20
      run, reversed = existing_run(0, n)
      return (@v[0, n] = @v[0, n].reverse if reversed) if run == n
      quick(0, n, nil, 2 * (n.bit_length - 1))
    end

    # ---- a few items ----

    # The item at `tail` sinks to its place among those from `from` on, which are sorted.
    def sink(a, from, tail)
      x = a[tail]
      return unless less(x, a[at = tail - 1])
      gap = tail
      begin
        loop do
          a[gap] = a[at]
          gap = at
          break if at == from || !less(x, a[at -= 1])
        end
      ensure
        a[gap] = x
      end
    end

    def insertion(a, from, n, sorted)
      (sorted...n).each { |i| sink(a, from, from + i) }
    end

    # Up to how many items are "a few", for the stable sort and for the unstable one.
    def few = @frozen ? 32 : 16
    def style = !@frozen ? :plain : (@copy && @size <= 8 ? :network : (@size * 48 <= 4096 ? :general : :plain))
    def few_unstable = style == :plain ? 16 : 32
    def small_stable(at, n) = @frozen ? general(at, n) : insertion(@v, at, n, 1)

    def small_unstable(at, n)
      case style
      when :network then network(at, n)
      when :general then general(at, n)
      else insertion(@v, at, n, 1)
      end
    end

    def general(at, n)
      return if n < 2
      half = n / 2
      s = []
      starts = [0, half]
      if @size <= 16 && n >= 16
        starts.each { |o| sort8(@v, at + o, s, o) }
        done = 8
      elsif n >= 8
        starts.each { |o| sort4(@v, at + o, s, o) }
        done = 4
      else
        starts.each { |o| s[o] = @v[at + o] }
        done = 1
      end
      starts.each do |o|
        (done...(o == 0 ? half : n - half)).each do |i|
          s[o + i] = @v[at + o + i]
          sink(s, o, o + i)
        end
      end
      begin
        s = weave(s, n)
      ensure
        @v[at, n] = s
      end
    end

    def sort4(a, at, to, into)
      c1 = less(a[at + 1], a[at])
      c2 = less(a[at + 3], a[at + 2])
      p, q = c1 ? [a[at + 1], a[at]] : [a[at], a[at + 1]]
      r, s = c2 ? [a[at + 3], a[at + 2]] : [a[at + 2], a[at + 3]]
      c3 = less(r, p)
      c4 = less(s, q)
      left = c3 ? p : (c4 ? r : q)
      right = c4 ? s : (c3 ? q : r)
      left, right = right, left if less(right, left)
      to[into, 4] = [c3 ? r : p, left, right, c4 ? q : s]
    end

    def sort8(a, at, to, into)
      s = []
      sort4(a, at, s, 0)
      sort4(a, at + 4, s, 4)
      to[into, 8] = weave(s, 8)
    end

    # Merges the two sorted halves of `a` from both ends at once.
    def weave(a, n)
      half = n / 2
      l, r, le, re = 0, half, half - 1, n - 1
      out = Array.new(n)
      half.times do |d|
        out[d] = less(a[r], a[l]) ? a[(r += 1) - 1] : a[(l += 1) - 1]
        out[n - 1 - d] = less(a[re], a[le]) ? a[(le -= 1) + 1] : a[(re -= 1) + 1]
      end
      out[half] = l <= le ? a[(l += 1) - 1] : a[(r += 1) - 1] if n.odd?
      Rust.panic_in "core/src/slice/sort/shared/smallsort.rs:854:5", "user-provided comparison function does not correctly implement a total order" if l != le + 1 || r != re + 1
      out
    end

    NINE = [0, 3, 1, 7, 2, 5, 4, 8, 0, 7, 2, 4, 3, 8, 5, 6, 0, 2, 1, 3, 4, 5, 7, 8, 1, 4, 3, 6, 5, 7, 0, 1, 2, 4, 3, 5, 6, 8, 2, 3, 4, 5, 6, 7, 1, 2, 3, 4, 5, 6].each_slice(2).to_a.freeze
    THIRTEEN = [
      0, 12, 1, 10, 2, 9, 3, 7, 5, 11, 6, 8, 1, 6, 2, 3, 4, 11, 7, 9, 8, 10, 0, 4, 1, 2, 3, 6, 7, 8, 9, 10, 11, 12, 4, 6, 5, 9, 8, 11, 10, 12,
      0, 5, 3, 8, 4, 7, 6, 11, 9, 10, 0, 1, 2, 5, 6, 9, 7, 8, 10, 11, 1, 3, 2, 4, 5, 6, 9, 10, 1, 2, 3, 4, 5, 7, 6, 8, 2, 3, 4, 5, 6, 7, 8, 9, 3, 4, 5, 6
    ].each_slice(2).to_a.freeze

    def network(at, n)
      return if n < 2
      half = n / 2
      regions = n < 18 ? [[at, n]] : [[at, half], [at + half, n - half]]
      regions.each do |from, len|
        done = len >= 13 ? 13 : (len >= 9 ? 9 : 1)
        (done == 13 ? THIRTEEN : (done == 9 ? NINE : [])).each { |a, b| swap(from + a, from + b) if less(@v[from + b], @v[from + a]) }
        insertion(@v, from, len, done)
      end
      @v[at, n] = weave(@v[at, n], n) if regions.size == 2
    end

    # ---- shared ----

    def swap(i, j) = (@v[i], @v[j] = @v[j], @v[i])

    def existing_run(at, n)
      return [n, false] if n < 2
      down = less(@v[at + 1], @v[at])
      run = 2
      run += 1 while run < n && less(@v[at + run], @v[at + run - 1]) == down
      [run, down]
    end

    def pivot(at, n)
      eighth = n / 8
      a, b, c = at, at + eighth * 4, at + eighth * 7
      n < 64 ? median(a, b, c) : median_of(a, b, c, eighth)
    end

    def median_of(a, b, c, n)
      if n * 8 >= 64
        e = n / 8
        a, b, c = [a, b, c].map { |x| median_of(x, x + e * 4, x + e * 7, e) }
      end
      median(a, b, c)
    end

    def median(a, b, c)
      x = less(@v[a], @v[b])
      return a if x != less(@v[a], @v[c])
      less(@v[b], @v[c]) != x ? c : b
    end

    # ---- unstable ----

    def quick(at, n, before, limit)
      loop do
        return small_unstable(at, n) if n <= few_unstable
        return heap(at, n) if limit == 0
        limit -= 1
        p = pivot(at, n)
        if before && !less(before[0], @v[p])
          k = partition(at, n, p) { |a, b| !less(b, a) }
          at += k + 1
          n -= k + 1
          before = nil
          next
        end
        k = partition(at, n, p) { |a, b| less(a, b) }
        quick(at, k, before, limit)
        before = [@v[at + k]]
        at += k + 1
        n -= k + 1
      end
    end

    # How many are less than the pivot, which ends up right behind them.
    def partition(at, n, p, &less)
      return 0 if n == 0
      swap(at, p)
      k = @size <= 96 ? cyclic(at + 1, n - 1, @v[at], less) : hoare(at + 1, n - 1, @v[at], less)
      swap(at, at + k)
      k
    end

    def cyclic(at, n, pivot, less)
      return 0 if n == 0
      x = @v[gap = at]
      k = 0
      begin
        (at + 1...at + n).each do |r|
          lt = less.(@v[r], pivot)
          @v[gap] = @v[at + k]
          @v[at + k] = @v[r]
          gap = r
          k += 1 if lt
        end
        lt = less.(x, pivot)
        @v[gap] = @v[at + k]
        gap = at + k
      ensure
        @v[gap] = x
      end
      lt ? k + 1 : k
    end

    def hoare(at, n, pivot, less)
      l, r = at, at + n
      gap = x = nil
      begin
        loop do
          l += 1 while l < r && less.(@v[l], pivot)
          loop do
            r -= 1
            break if l >= r || less.(@v[r], pivot)
          end
          break if l >= r
          gap ? @v[gap] = @v[l] : x = @v[l]
          gap = r
          @v[l] = @v[r]
          l += 1
        end
      ensure
        @v[gap] = x if gap
      end
      l - at
    end

    def heap(at, n)
      (n + n / 2 - 1).downto(0) do |i|
        i >= n ? node = i - n : (swap(at, at + i); node = 0)
        m = [i, n].min
        while (c = 2 * node + 1) < m
          c += 1 if c + 1 < m && less(@v[at + c], @v[at + c + 1])
          break unless less(@v[at + node], @v[at + c])
          swap(at + node, at + c)
          node = c
        end
      end
    end

    # select_nth_unstable
    def select(i)
      n = @v.size
      raise Panic, "partition_at_index index #{i} greater than length of slice #{n}" if i >= n
      return if @size == 0
      return swap(extreme(0, n, true), i) if i == n - 1
      return swap(extreme(0, n, false), i) if i == 0
      at = 0
      before = nil
      16.times do
        return insertion(@v, at, n, 1) if n <= 16
        p = pivot(at, n)
        if before && !less(before[0], @v[p])
          mid = partition(at, n, p) { |a, b| !less(b, a) } + 1
          return if mid > i - at
          at += mid
          n -= mid
          before = nil
          next
        end
        mid = partition(at, n, p) { |a, b| less(a, b) }
        return if mid == i - at
        next n = mid if mid > i - at
        before = [@v[at + mid]]
        at += mid + 1
        n -= mid + 1
      end
      n <= 16 ? insertion(@v, at, n, 1) : middle(at, n, i - at)
    end

    def extreme(at, n, most)
      best = at
      (at + 1...at + n).each { |i| best = i if most ? less(@v[best], @v[i]) : less(@v[i], @v[best]) }
      best
    end

    # Median of medians, for when partitioning does not get anywhere.
    def middle(at, n, k)
      loop do
        return insertion(@v, at, n, 1) if n <= 16
        return swap(extreme(at, n, true), at + k) if k == n - 1
        return swap(extreme(at, n, false), at + k) if k == 0
        p = ninthers(at, n)
        return if p == k
        next n = p if p > k
        at += p + 1
        n -= p + 1
        k -= p + 1
      end
    end

    def ninthers(at, n)
      part = n <= 1024 ? n / 12 : (n <= 128 * 1024 ? n / 64 : n / 1024)
      half = part / 2
      lo = n / 2 - half
      gap = (n - 9 * part) / 4
      a, b = at + lo - 4 * part - gap, at + lo + part + gap
      (at + lo...at + lo + part).each do |i|
        ninther(a, i - part, b, a + 1, i, b + 1, a + 2, i + part, b + 2)
        a += 3
        b += 3
      end
      middle(at + lo, part, half)
      partition(at, n, at + lo + half) { |x, y| less(x, y) }
    end

    def ninther(a, b, c, d, e, f, g, h, i)
      b = middle_of(a, b, c)
      h = middle_of(g, h, i)
      b, h = h, b if less(@v[h], @v[b])
      d, f = f, d if less(@v[f], @v[d])
      unless less(@v[e], @v[d])
        if less(@v[f], @v[e])
          d = f
        else
          if less(@v[e], @v[b]) then swap(e, b)
          elsif less(@v[h], @v[e]) then swap(e, h)
          end
          return
        end
      end
      if less(@v[d], @v[b]) then d = b
      elsif less(@v[h], @v[d]) then d = h
      end
      swap(d, e)
    end

    def middle_of(a, b, c)
      a, c = c, a if less(@v[c], @v[a])
      return c if less(@v[c], @v[b])
      less(@v[b], @v[a]) ? a : b
    end

    # ---- stable ----

    # Runs are [length, sorted?]; unsorted ones wait, in the hope of being sorted all at once.
    def drift(at, n, eager)
      return if n < 2
      scale = ((1 << 62) + n - 1) / n
      good = n <= 4096 ? [n - n / 2, 64].min : ((s = (n.bit_length) / 2) && ((1 << s) + (n >> s)) / 2)
      stack = []
      scan = 0
      last = [0, true]
      loop do
        run, depth = [0, true], 0
        if scan < n
          run = new_run(at + scan, n - scan, good, eager)
          x = scale * (scan - last[0] + scan)
          y = scale * (scan + scan + run[0])
          depth = 64 - (x ^ y).bit_length
        end
        while stack.size > 1 && stack[-1][1] >= depth
          left = stack.pop[0]
          both = left[0] + last[0]
          last = join(at + scan - both, both, left, last)
        end
        stack << [last, depth]
        break if scan >= n
        scan += run[0]
        last = run
      end
      quick_stable(at, n) unless last[1]
    end

    def new_run(at, n, good, eager)
      if n >= good
        run, reversed = existing_run(at, n)
        if run >= good
          @v[at, run] = @v[at, run].reverse if reversed
          return [run, true]
        end
      end
      return [[good, n].min, false] unless eager
      n = [few, n].min
      quicker(at, n, 0, nil)
      [n, true]
    end

    def join(at, n, left, right)
      return [n, false] if n <= @scratch && !left[1] && !right[1]
      quick_stable(at, left[0]) unless left[1]
      quick_stable(at + left[0], n - left[0]) unless right[1]
      merge(at, n, left[0])
      [n, true]
    end

    def quick_stable(at, n) = quicker(at, n, 2 * ((n | 1).bit_length - 1), nil)

    def quicker(at, n, limit, before)
      loop do
        return small_stable(at, n) if n <= few
        return drift(at, n, true) if limit == 0
        limit -= 1
        p = pivot(at, n)
        x = @v[p]
        same = before && !less(before[0], x)
        k = 0
        same = (k = divide(at, n, p, false) { |a, b| less(a, b) }) == 0 unless same
        if same
          k = divide(at, n, p, true) { |a, b| !less(b, a) }
          at += k
          n -= k
          before = nil
          next
        end
        quicker(at + k, n - k, limit, @frozen ? [x] : nil)
        n = k
      end
    end

    def divide(at, n, p, pivot_left)
      x = @v[p]
      left, right = (at...at + n).partition { |i| i == p ? pivot_left : yield(@v[i], x) }
      @v[at, n] = @v.values_at(*left, *right)
      left.size
    end

    def merge(at, n, mid)
      return if mid == 0 || mid >= n || @scratch < [mid, n - mid].min
      if mid <= n - mid
        buf = @v[at, mid]
        i, r, out = 0, at + mid, at
        begin
          while i < mid && r < at + n
            if less(@v[r], buf[i])
              @v[out] = @v[r]
              r += 1
            else
              @v[out] = buf[i]
              i += 1
            end
            out += 1
          end
        ensure
          @v[out, mid - i] = buf[i..] if i < mid
        end
      else
        buf = @v[at + mid, n - mid]
        l, i, out = at + mid, buf.size, at + n
        begin
          while l > at && i > 0
            out -= 1
            if less(buf[i - 1], @v[l - 1])
              @v[out] = @v[l -= 1]
            else
              @v[out] = buf[i -= 1]
            end
          end
        ensure
          @v[l, i] = buf[0, i] if i > 0
        end
      end
    end
  end

  module Views
    # Of a list in order: does all that is equal to its neighbour, as NaN may seem to be, have the same
    # place among the others?
    def consistent?
      from, before = 0, nil
      each_with_index do |x, i|
        next if i == 0
        if yield(self[i - 1], x)
          return false if yield(x, self[i - 1]) || !(from...i - 1).all? { |k| yield(self[k], x) }
          before, from = i - 1, i
        elsif yield(x, self[from]) || yield(self[from], x) || before && !yield(self[before], x)
          return false
        end
      end
      true
    end

    # What it sorts is pairs of a key and a number, `size` bytes each.
    def sort_by_cached(size, copy, frozen)
      return if self.size < 2
      pairs = to_a.each_with_index.map { |x, i| Tuple[yield(x), i] }
      pairs.sort_exactly(:unstable, nil, true, size, copy, frozen)
      refill(to_a.values_at(*pairs.map(&:last)))
      nil
    end

    # `how` is :stable, :unstable or the index for select_nth. The block orders two items (`by` is
    # :cmp), gives an item's key (:key), or is not needed (nil). With `loud` it does more than that,
    # and every call counts; without, the shortcut is good if there are no ties, but between one number and the
    # same, or for a stable sort if the comparison does not contradict itself.
    # `place` makes a reference with an address of an item, for whoever asks for one.
    def sort_exactly(how, by, loud, size, copy, frozen, keys = nil, place: nil, &f)
      plainly, f = f, ->(*items) { plainly.(*items.map(&place)) } if place
      less = case by
             when :cmp then ->(a, b) { f.(a, b).discr < 0 }
             when :key
               plain = ->(a, b) { Rust.lt?(f.(a), f.(b)) }
               keys.nil? ? plain : lambda do |a, b|
                 x, y = f.(a), f.(b)
                 Rust.lt?(x, y).tap { [y, x].each { |k| Rust.drop_parts(k, keys) } }
               end
             else ->(a, b) { Rust.lt?(a, b) }
             end
      items = to_a.dup
      if how == :unstable && !loud
        by == :cmp ? items.sort! { |a, b| f.(a, b).discr } : (by == :key ? items.stable_sort_by_key!(&f) : items.stable_sort!)
        return refill(items) && nil if items.each_cons(2).all? { |a, b| a.equal?(b) ? a.is_a?(::Integer) && !less.(a, a) : less.(a, b) && !less.(b, a) }
        items = to_a.dup
      elsif how == :stable && !loud
        by == :cmp ? items.stable_sort_by!(&f) : (by == :key ? items.stable_sort_by_key!(&f) : items.stable_sort!)
        return refill(items) && nil if items.consistent?(&less)
        items = to_a.dup
      end
      begin
        sorter = Sorter.new(items, size, copy, frozen, &less)
        how.is_a?(::Integer) ? sorter.select(how) : sorter.public_send(how)
      ensure
        refill(items)
      end
      nil
    end
  end

  class Slice
    def refill(items) = replace(items)
  end
end
