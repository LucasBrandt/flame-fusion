# frozen_string_literal: true

# Memory, for programs that look at it: raw pointers, layouts, unions, allocation. Values stay
# ordinary Ruby objects. What Flame Fusion adds is, for each type a pointer can point at, a
# description of its layout (Rust::T), and for each thing pointed at, a Mem: something with an
# address, holding typed values at byte offsets. Reading through the type that was written gives
# the very same object; reading through another one goes by way of the bytes.
module Rust
  module Cellular
    # A reference to a number is as good as the number: `1 + r`, or r in a set.
    def coerce(other) = [other, v]
    def hash = v.hash
    def eql?(other) = v.eql?(other.is_a?(Cellular) ? other.v : other)
  end

  # ---- layouts ----

  # A type as memory sees it. `parts` are the pieces that lie inside a value: [offset, type, key].
  class Type
    attr_reader :name, :align

    def initialize(name, size, align) = (@name, @size, @align = name, size, align)
    def told_size = @size || unknown("the size of `#{@name}` is not known")
    # For stepping from one to the next any size will do, as long as nobody gets to see it.
    def size = @size || APART
    APART = 1 << 16
    def sized? = !@size.nil?
    def least = @size || 0
    def most = @size || Float::INFINITY
    def deep_dup = self
    def in_place? = false
    # Has it a part that somebody may point to by itself, so that the pointer has to be told when something else comes there?
    # Something in a Cell, or in an enum, not counting what it only points at.
    def enums? = false
    def whole = false # is it a plain number of so many bits?
    # All of its bytes as one String, if it is nothing but such numbers and that is quickly done.
    def image(_value) = nil
    def fix(v) = in_place? ? v.freeze : v # (not what it only points at)
    def nested? = false # Is it numbers only, and some of them in arrays or structs of their own?
    def handle? = false
    def unknown(why) = raise(Unsupported, "#{why}: it depends on internals Flame Fusion does not model")
    def parts(_value) = []
    def tag_of(_value) = [] # the bytes that say which variant this is, and are no part: where, and what
    # What was in a place without a size: a closure that holds nothing may be asked for there again.
    def met(value) = parts(value).each { |_, type, key| type.met(sub(value, key).v) } && nil
    def sole = nil # see StructType
    def tail = nil
    # Room for whatever is written there, and no object that somebody knows.
    def loose? = false
    # Is it nothing but bytes, so that a copy is as good as the original?
    def plain? = true
    def same?(other) = equal?(other) || (@name == other.name && self.class == other.class)
    # A bitwise copy, for ptr::read: the pieces inside get a new home, whatever they point at does not.
    def copy(v) = v
    # A finer place inside this one that covers `size` bytes at `off`, as [cell, type, rest].
    def inside(cell, off, size, want = nil)
      v = cell.v
      # Things without a size lie where their neighbours end or begin, or in the same place.
      nothing = size == 0 && parts(v).select { |at, type, _| at == off && type.size == 0 }.then { |all| all.find { |_, type, _| want && type.same?(want) } || all[0] }
      return [sub(v, nothing[2]), nothing[1], 0] if nothing
      parts(v).each do |at, type, key|
        return [sub(v, key), type, off - at] if off >= at && off + size <= at + type.size && (type.size > 0 || size == 0)
      end
      nil
    end

    def sub(value, key) = FieldRef.new(value, key)
    def bytes(v)
      out = Array.new(size, 0)
      parts(v).each { |at, type, key| out[at, type.size] = type.bytes(sub(v, key).v) }
      out
    end

    def bytes_at(v, off, size) = bytes(v)[off, size]
    def inspect = "#<layout #{@name}>"
  end

  class ScalarType < Type
    attr_reader :size, :codes, :whole

    def initialize(name, size, code) = (super(name, size, size); @code, @codes, @whole = code, "#{code}*", code&.match?(/\A[CcSsLlQq]/))
    # (nil is what nobody has written yet: `write_bytes` into the middle of an array of u8.)
    def bytes(v) = v.nil? ? Array.new(size, 0) : [v].pack(@code).bytes
    def build(mem, at) = mem.bytes(at, size).pack("C*").unpack1(@code)
    # A list of these as bytes, and back. (Only what is `whole` survives that: a NaN may not.)
    def image(v) = @whole && v.is_a?(::Integer) ? packed([v]) : nil
    def unsigned? = @whole && @code.match?(/\A[CSLQ]/)
    def packed(list) = list.pack(@codes)
    def unpacked(bytes) = bytes.unpack(@codes)
    # From a list of bytes or a text, unless it ends too early or something there has not been written yet.
    def read_from(list, at)
      return at + @size <= list.bytesize ? list.unpack1(@code, offset: at) : nil if list.is_a?(::String)
      return if at + @size > list.size
      list.excerpt(at, @size).pack("C*").unpack1(@code)
    rescue ::TypeError
      nil
    end
  end

  class BigType < Type
    HALF = (1 << 64) - 1
    def whole = true
    def unsigned? = @name == "u128"
    def image(v) = v.is_a?(::Integer) ? packed([v]) : nil
    def bytes(v) = [v & HALF, (v >> 64) & HALF].pack("Q2").bytes
    def packed(list) = list.flat_map { |v| [v & HALF, (v >> 64) & HALF] }.pack("Q*")
    def unpacked(bytes) = bytes.unpack(@name == "i128" ? "Qq" * (bytes.bytesize / 16) : "Q*").each_slice(2).map { |lo, hi| hi << 64 | lo }
    def build(mem, at)
      n = mem.bytes(at, size).each_with_index.sum { |b, i| b << (8 * i) }
      @name == "i128" ? n.as_i128 : n
    end
  end

  class SingleType < Type
    def bytes(v) = v.is_a?(F32) ? [v.to_bits].pack("L<").bytes : [v.to_f].pack("e").bytes
    def build(mem, at) = F32.from_bits(mem.bytes(at, 4).pack("C*").unpack1("L<"))
  end

  class BoolType < Type
    def bytes(v) = [v ? 1 : 0]
    def build(mem, at) = mem.bytes(at, 1)[0] != 0
  end

  class CharType < Type
    def bytes(v) = [v.ord].pack("L<").bytes
    def build(mem, at) = [mem.bytes(at, 4).pack("C*").unpack1("L<")].pack("U").to_sym
  end

  class UnitType < Type
    def bytes(_) = []
    def build(_, _) = nil
  end

  # Things Ruby has no way to take apart: they can be moved around whole, and that is all.
  class OpaqueType < Type
    # The block makes the only value there is of this type, if there is just one.
    def initialize(name, size, align, cell: false, &only) = (super(name, size, align); @cell, @only = cell, only)
    def plain? = false
    def in_place? = !@cell

    # The copy stands for the same allocation, so it has the same address.
    def copy(v)
      return v unless v.is_a?(Array) || v.is_a?(::String) || v.is_a?(Hash) || v.is_a?(Set) || v.is_a?(BTreeMap) || v.is_a?(BTreeSet)
      copy = v.respond_to?(:keep) ? v.keep : v.dup
      mem = v.instance_variable_get(:@buffer)
      copy.instance_variable_set(:@buffer, mem.twin(copy)) if mem && mem.owner.equal?(v)
      copy
    end

    def bytes(_) = unknown("cannot look at the bytes of `#{@name}`")

    OPEN = %w[RefCell Mutex RwLock Guard].freeze # what is in these is right below them
    HOLDERS = [*OPEN, *%w[Cell UnsafeCell OnceCell OnceLock]].freeze
    GUARDS = %w[Ref RefMut PeekMut MutexGuard RwLockReadGuard RwLockWriteGuard].freeze

    # Which cells, locks and guards this is, one in the other, as far as they are seen from outside. See `Ptr.itself?`.
    def layers
      @layers ||= [].tap do |names|
        rest = @name
        loop do
          rest = rest.sub(/\A(?:&(?:mut )?|(?:Box|Pin|AssertUnwindSafe|SyncView)<)+/, "") # there is nothing to see of these
          kind = rest[/\A\w+(?=<)/]
          kind = "Guard" if GUARDS.include?(kind)
          names << kind if HOLDERS.include?(kind)
          break unless OPEN.include?(kind)
          rest = rest[rest.index("<") + 1..]
        end
      end
    end

    # A closure that holds nothing leaves nothing in memory, but one of them is like the other.
    def met(x)
      raise Unsupported, "several closures of one type that own something without a size" if @only && x.instance_variable_get(:@cleanup)
      @only ||= -> { x }
      nil
    end

    def build(mem, at)
      return @only.call if @only
      raise Unsupported, "these bytes were not written as a `#{@name}`, and cannot be read as one" unless mem.is_a?(Mem) && !mem.bytes_written?(at, least)
      blank
    end

    # Nothing has been written here yet. Who asks wants a `&mut` to write through, and for that there has to be an object.
    def blank
      case @name
      when "String" then +""
      when /\AVec</ then []
      when /\ABTreeMap</ then BTreeMap.new
      when /\ABTreeSet</ then BTreeSet.new
      end
    end
  end

  # Pointers of every kind. What stands for them differs: a raw pointer is a Ptr, a reference is
  # the thing itself or a cell, a Box is its contents, an Rc is an Rc. All go by way of Ptr.
  class HandleType < Type
    attr_reader :kind
    attr_writer :c # for a function pointer: what a C function it may point to takes and returns

    def initialize(name, size, kind, by_cell, &to) = (super(name, size, 8); @kind, @by_cell, @to = kind, by_cell, to)
    def handle? = true
    def to = @to.()
    def boxes?(type) = @kind == :box && @by_cell && to.same?(type) # a `&mut Box<u8>` where a `&mut u8` is wanted

    def pointer(v)
      case @kind
      when :ptr then v
      when :rc then Ptr.new(Mem.of_rc(v), 0, to)
      when :weak then v.rc ? Ptr.new(Mem.of_rc(v.rc), 0, to) : Ptr.new(nil, 2**64 - 1, to)
      when :fn then Ptr.new(Mem.of_code(v), 0, to)
      # names: from_raw, open, close, filled
      when :box then @by_cell ? Ptr.new(Mem.alloc(to.size, to.align, to => v), 0, to) : Ptr.of(v, to)
      else Ptr.of(v, to)
      end
    end

    def from(p)
      case @kind
      when :ptr then p.cast(to)
      when :rc then p.owner
      when :weak then p.mem ? Weak.new(p.owner) : Weak.new(nil)
      when :fn then p.mem&.code || (@c && p.addr >= 4096 ? Rust.ffi_at(p.addr, *@c) : Mem.no_code(p.addr))
      when :box then p.cast(to).then { |q| q.unsized? ? q.taken : q.v }
      else @by_cell ? p.cast(to).cell : @name.start_with?("&mut") ? p.cast(to).live : p.cast(to).v
      end
    end

    # What Box's functions do, which HeldType does otherwise.
    def from_raw(p) = p.taken
    def close(x) = x
    def open(x) = x
    def filled(uninit, type, x) = uninit.fill_in(type, x)

    def bytes(v)
      p = pointer(v)
      out = [p.addr].pack("Q<").bytes
      out += [p.second].pack("Q<").bytes if size == 16
      out
    end

    def build(mem, at)
      # Room for an Rc, a Box or a function, that somebody makes a reference to before there is one.
      return if @kind != :ptr && mem.is_a?(Mem) && !mem.bytes_written?(at, size)
      word = mem.bytes(at, size).pack("C*").unpack("Q<*")
      p = Ptr.at(word[0], to)
      p = Ptr.new(p.mem, p.at, p.type, to.is_a?(DynType) ? Mem.at(word[1])&.first&.vtable : word[1]) if size == 16
      from(p)
    end
  end

  # A Box of a number or the like, in programs that ask where such things are.
  class HeldType < HandleType
    def initialize(name, &to) = super(name, 8, :held, true, &to)
    def pointer(v) = Ptr.of(v, to)

    def from(p)
      held = p.mem&.owner
      held.is_a?(Held) && p.at == 0 && p.same_place?(Ptr.of(held, to)) ? held : HeldAt.new(p.cast(to))
    end

    def build(mem, at) = !mem.is_a?(Mem) || mem.bytes_written?(at, size) ? super : nil
    def from_raw(p) = from(p)
    def close(x) = Held.new(x)
    def open(held) = held.v
    def filled(uninit, type, x) = from(uninit.write(type, x))
  end

  # What such a Box is: like Rust's, it stays the same one wherever it goes.
  module HeldWays
    def deep_dup = Held.new(v.deep_dup)
    def ==(other) = v == Rust.deref(other)
    def <=>(other) = v <=> Rust.deref(other)
    def fmt_debug(f) = f.fmt(v, "?")
  end

  class Held < Cell
    include HeldWays
    def v = @v
    def stands_in? = true
    def dup_parts(parts, how) = Held.new(Rust.dup_parts(v, parts[0], how))
    def bit_dup = Held.new(v.bit_dup)
    def move_out(_) = v.tap { self.v = nil }

    # `impl Clone for Box<Mine>` is what `name` does, but only for those: the Boxes of others have the usual `deep_dup`.
    def self.only(type, usual, name)
      own = instance_method(name)
      ways = (@only ||= {})[usual] ||= [].tap do |all|
        was = [HeldWays, superclass].find { |m| m.method_defined?(usual) }&.instance_method(usual)
        define_method(usual) { |*args, &f| (all.find { |t, _| v.is_a?(t) }&.last || was).bind_call(self, *args, &f) }
      end
      ways << [type, own]
    end
  end

  class << self
    # What a reference to such a Box leads to, which may be the Box itself instead of a place it is in.
    def deref_box(x) = x.is_a?(Held) ? x : x.v
    # And of one to a `&Cell<T>`, which may be the Cell.
    def deref_place(x) = x.is_a?(Cellular) && x.stands_in? ? x.v : x
  end

  class Dyn
    # The very Box it was, if it was one.
    def held = @cell.is_a?(Held) ? @cell : Held.new(v)
    def downcast_held(tag) = @tag == tag ? Ok[held] : Err[self]
  end

  # One that was made from a pointer: what is in it stays there.
  class HeldAt < Held
    def initialize(p) = @p = p
    def v = @p.v
    def v=(x)
      @p.v = x
    end

    def raw = @p
    def move_out(_) = @p.taken
  end

  class ArrayType < Type
    attr_reader :item, :count

    def initialize(name, item, count) = (super(name, item.sized? ? item.size * count : nil, item.align); @item, @count = item, count)
    def size = @size || @item.size * @count
    def told_size = @item.told_size * @count
    def loose? = @item.loose?
    def in_place? = true
    def enums? = @item.enums?
    def plain? = @item.plain?
    def parts(v) = Array.new(v.size) { |i| [i * @item.size, @item, i] }
    def met(v) = v.empty? ? nil : @item.met(v[0])
    def sub(v, i) = v.is_a?(Slice) && @item.in_place? ? Cell.new(v[i]) : v.ref_at(i)
    def copy(v) = v.instance_of?(::Array) && @item.instance_of?(ScalarType) ? v.slice(0, v.size) : Array.new(v.size) { |i| @item.copy(v[i]) }
    def inside(cell, off, size, _want = nil)
      return if @item.size == 0
      i, rest = off.divmod(@item.size)
      [sub(cell.v, i), @item, rest] if rest + size <= @item.size && i < cell.v.size
    end

    # `count` items from here on, as an array.
    def window(list, off, count)
      return if @item.size == 0 || off % @item.size != 0
      at = off / @item.size
      return if at + count > list.size
      Window.new(at == 0 && list.size == count ? list : Slice.new(list, at, count))
    end

    def bytes_at(list, off, size)
      return [] if size == 0
      each = @item.size
      from, to = off / each, (off + size - 1) / each
      item_bytes(list, from, to)[off - from * each, size]
    end

    def item_bytes(list, from, to)
      (from..to).flat_map { |i| (v = sub(list, i).v).nil? || Mem::STALE.__id__ == v.__id__ ? Array.new(@item.size, 0) : @item.bytes(v) }
    end

    # Patches some bytes, wherever the items' borders are.
    def patch(list, off, bytes)
      each = @item.size
      from, to = off / each, (off + bytes.size - 1) / each
      if @item.whole && off % each == 0 && bytes.size % each == 0 && list.instance_of?(::Array) && to < list.size && !(list.respond_to?(:ring?) && list.ring?)
        return list[from..to] = @item.unpacked(bytes.pack("C*"))
      end
      all = item_bytes(list, from, to)
      all[off - from * each, bytes.size] = bytes
      (from..to).each { |i| sub(list, i).v = @item.build(Bytes.new(all), (i - from) * each) }
    end

    # How the numbers in here become those of another array, which has the same bytes. nil if that takes more than arithmetic;
    # and it gives nil if one of them has not been written yet.
    def way_to(type) = (@ways ||= {}.compare_by_identity).fetch(type) { @ways[type] = find_way(type) }

    def find_way(type)
      return unless type.instance_of?(ArrayType) && size == type.size
      have, want = @item, type.item
      return unless have.whole && want.whole
      return ->(x) { want.unpacked(have.packed(x)) unless x.include?(nil) } unless size <= 32 && have.unsigned? && want.unsigned?
      # Shifting is quicker than two texts for a few: `[x0 | x1 << 32]`, `[x0 & 0xffffffff, x0 >> 32]`.
      from, to = have.size * 8, want.size * 8
      items = Array.new(type.count) do |i|
        next Array.new(to / from) { |k| "x#{i * to / from + k}#{" << #{k * from}" if k > 0}" }.join(" | ") if to >= from
        i, k = i.divmod(from / to)
        k * to + to == from ? "x#{i} >> #{k * to}" : "x#{i}#{" >> #{k * to}" if k > 0} & #{(1 << to) - 1}"
      end
      all = Array.new(@count) { |i| "x#{i}" }
      eval("->((#{all.join(", ")})) { [#{items.join(", ")}] if #{all.join(" && ")} }")
    end

    def image(v) = @item.whole && v.instance_of?(::Array) && v.all?(::Integer) ? @item.packed(v) : nil
    def bytes(v) = image(v)&.bytes || v.to_a.flat_map { |x| @item.bytes(x) }
    def fix(v) = (v.each { |x| @item.fix(x) } if @item.in_place?; v.freeze)
    def nested? = @item.in_place? && @item.plain?
    def build(mem, at) = Array.new(@count) { |i| mem.load(at + i * @item.size, @item) }
  end

  # In Rust that is `{ secs: u64, nanos: u32 }`, here a single number.
  class DurationType < Type
    def initialize(name, size, align, klass) = (super(name, size, align); @klass = klass)
    def bytes(v) = v.instance_variable_get(:@ns).divmod(10**9).pack("Q<L<x4").bytes
    def build(mem, at)
      secs, nanos = mem.bytes(at, 12).pack("C*").unpack("Q<L<")
      raise Unsupported, "these bytes are not a valid `#{@name}`" if nanos >= 10**9
      @klass.allocate.tap { |v| v.instance_variable_set(:@ns, secs * 10**9 + nanos) }
    end
  end

  class Option
    # For an Option that came without its place, as the `self` of an impl of std's traits does.
    def as_mut_ref = none? ? self : Some[ref_at(0)]
  end

  class Struct
    # What was in the other one is here now, but this one stays where it is.
    def replace(other)
      if other.instance_of?(self.class) # (then it is no Through)
        Mem.each_enum(self, other) { |old, new| Mem.follow(new, old) } if Mem.into_enums
        return other.__fill(self)
      end
      raise Unsupported, "a `#{other.class}` in the place of a `#{self.class}`" unless other.is_a?(Through)
      other = other.deep_dup if other.frozen?
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.equal?(:@Mem) || iv.equal?(:@Part) }
      self
    end
  end

  # See StructType#through.
  module Through
    def deep_dup = @Through.then { |mem, at, type| type.copy(mem.take(at, type)) }
    def dup = deep_dup
    def replace(x) = @Through.then { |mem, at, type| type.parts(x).each { |off, t, key| mem.store(at + off, t, x.instance_variable_get(key)) } && self }
    def raw = @Through.then { |mem, at, type| Ptr.new(mem, at, type) }
    def ref_at(name) = @Through.then { |mem, at, type| type.parts(self).find { |_, _, key| key == IVARS[name] }.then { |off, t, _| Place.new(mem, at + off, t) } }
    def ==(other) = deep_dup == other
    def hash = deep_dup.hash
    def eql?(other) = deep_dup.eql?(other)
    def fmt_debug(f) = deep_dup.fmt_debug(f)
    def deconstruct = @Through[2].parts(self).map { |_, _, key| instance_variable_get(key) }
    def deconstruct_keys(_) = @Through[2].parts(self).to_h { |_, _, key| [key[1..].to_sym, instance_variable_get(key)] }
    def instance_variable_get(key) = (f = field(key)) ? @Through.then { |mem, at, _| mem.load(at + f[0], f[1], true) } : super
    def instance_variable_set(key, x) = (f = field(key)) ? @Through.then { |mem, at, _| mem.store(at + f[0], f[1], x); x } : super
    def field(key) = @Through && @Through[2].parts(self).find { |_, _, k| k == key }

    # A method of the struct looks for the fields in the object. So it gets one with a copy of them, and what it has changed there goes
    # where it belongs. What it lends of that copy is what is there instead.
    def on_copy
      mem, at, type = @Through
      c = deep_dup
      c.instance_variable_set(:@Part, [mem, at, c])
      had = type.bytes(c)
      begin
        x = yield(c)
      ensure
        replace(c) if type.bytes(c) != had
        type.fix(c)
      end
      lent(x, c)
    end

    # (What else it may have lent can be read. Whoever writes to it is stopped.)
    def lent(x, c)
      mem, at, type = @Through
      case x
      when Ptr
        return x unless x.mem&.within?(mem)
        there, k = x.mem.outermost(x.at)
        Ptr.new(there, k, x.type, x.extra)
      when Slice then Slice.new(lent(x.instance_variable_get(:@base), c), x.instance_variable_get(:@at), x.size)
      when IndexRef, FieldRef then x.dup.tap { |y| y.instance_variable_set(:@obj, lent(x.instance_variable_get(:@obj), c)) }
      when Struct, ::Array
        return self if x.equal?(c)
        place = part_of(type, c, x)
        place ? mem.load(at + place[0], place[1], true) : x
      else x
      end
    end

    def part_of(type, v, x)
      type.parts(v).each do |off, t, key|
        next unless t.in_place?
        part = key.is_a?(::Integer) ? v[key] : v.instance_variable_get(key)
        return [off, t] if part.equal?(x)
        inner = part_of(t, part, x) and return [off + inner[0], inner[1]]
      end
      nil
    end
  end

  class TupleType < Type
    def initialize(name, size, align, *items) = (super(name, size, align); @items = items)
    def in_place? = true
    def enums? = @items.any? { |_, type| type.enums? }
    def plain? = @items.all? { |_, type| type.plain? }
    def parts(_) = @items.each_with_index.map { |(at, type), i| [at, type, i] }
    def sub(v, i) = v.ref_at(i)
    def copy(v) = Tuple.new(@items.each_with_index.map { |(_, type), i| type.copy(v[i]) })
    def build(mem, at) = Tuple.new(@items.map { |off, type| mem.load(at + off, type) })
  end

  class StructType < Type
    attr_accessor :fields
    attr_accessor :count # of the items at its end, see `with_count`

    def initialize(name, size, align, klass, *fields)
      super(name, size, align)
      @klass, @fields = klass, fields.map { |at, type, key| [at, type, :"@#{key}"] }
    end

    # The unsized type it ends in: a pointer to this knows the length of that.
    def tail = (last = @fields.last) && (last[1].is_a?(SliceType) ? last[1] : last[1].tail)
    def told_with(count)
      at, type, = @fields.last
      size = at + (type.is_a?(SliceType) ? count * type.item.told_size : type.told_with(count))
      (size + align - 1) / align * align
    end

    # The same struct with so many items at its end. (Not for a str, which is no array.)
    def with_count(n)
      (@counted ||= {})[n] ||= begin
        *others, (at, type, key) = @fields
        last = type.is_a?(SliceType) ? !type.str? && ArrayType.new("[#{type.item.name}; #{n}]", type.item, n) : type.with_count(n)
        last && StructType.new("#{@name} of #{n}", told_with(n), align, @klass).tap { |t| t.fields, t.count = [*others, [at, last, key]], n }
      end
    end

    # What a pointer leads to is one object, whoever goes there: if bytes are all there is, it takes their place.
    def behind(ptr)
      # (Not if a slice is all it has: that has an object already.)
      whole = @fields.last[0] > 0 && with_count(ptr.extra) or return fill { |off, type, _| (p = Ptr.new(ptr.mem, ptr.at + off, type, ptr.extra)).unsized? ? p.v : ptr.mem.load(ptr.at + off, type) }
      cell, _, off = ptr.mem.find(ptr.at, whole)
      return cell.v if cell && off == 0 && @klass.is_a?(::Class) && cell.v.is_a?(@klass)
      ptr.mem.load(ptr.at, whole, true)
    end

    def pointer_to(v)
      at, type, key = @fields.last
      p = Ptr.of(v.instance_variable_get(key), type)
      return Ptr.new(p.mem, p.at - at, self, p.extra) unless at > 0 && p.mem && (whole = with_count(p.extra))
      # (The array lies in there, as whoever has asked for the struct itself knows.)
      if (part = v.instance_variable_get(:@Part)) && part[2].equal?(v)
        mem, start = part
      else
        mem, start = Mem.root(v, whole, Cell.new(v)), 0
      end
      p.mem.home ||= [mem, start + at - p.at] unless mem.within?(p.mem)
      Ptr.new(mem, start, self, p.extra)
    end

    def in_place? = true
    def enums? = @enums.nil? ? @enums = @fields.any? { |_, type, _| type.enums? } : @enums
    # The number that is all there is in a `struct Tag(u8)`.
    def sole = @sole.nil? ? @sole = @fields.size == 1 && @fields[0][1].instance_of?(ScalarType) && @fields[0][1].size == size && @fields[0][1] : @sole
    def number_in(v) = v.instance_variable_get(@fields[0][2]).then { |x| x if x.is_a?(::Integer) || x.is_a?(::Float) }
    def plain? = @fields.all? { |_, type, _| type.plain? }
    def image(v)
      at, type, key = @fields[0]
      type.image(v.instance_variable_get(key)) if @fields.size == 1 && at == 0 && type.size == @size
    end
    def parts(_) = @fields
    def copy(v) = fill { |_, type, key| type.copy(v.instance_variable_get(key)) }
    def build(mem, at) = fill { |off, type, _| mem.load(at + off, type) }

    # One whose fields are where the bytes are, which belong to something of another type.
    def through(mem, at)
      v = laid.allocate
      @fields.each { |_, _, key| v.instance_variable_set(key, Mem::STALE) } unless plain?
      v.instance_variable_set(:@Through, [mem, at, self])
      v.freeze
    end

    def laid
      @laid ||= begin
        klass = @klass.is_a?(Proc) ? @klass.call.class : @klass
        own = plain? ? klass.instance_methods - ::Object.instance_methods - Through.instance_methods : []
        names = @fields.map { |_, _, key| [key, key[1..]] }
        Class.new(klass) do
          include Through
          own.each { |m| define_method(m) { |*args, &block| on_copy { |c| c.public_send(m, *args, &block) } } }
          names.each do |key, name|
            define_method(:"#{name}=") { |x| instance_variable_set(key, x) }
            # (Unless this is a method of the program's, with the field's name.)
            define_method(name) { instance_variable_get(key) } unless klass.method_defined?(name) && ::RubyVM::InstructionSequence.of(klass.instance_method(name))
          end
        end
      end
    end

    def nested? = @nested.nil? ? @nested = plain? && @fields.any? { |_, type, _| type.in_place? } : @nested
    # Nobody changes this any more, nor what is in it.
    def fix(v) = (parts(v).each { |_, type, key| type.fix(v.instance_variable_get(key)) }; v.freeze)

    def fill
      v = @klass.is_a?(Proc) ? @klass.call : @klass.allocate
      @fields.each { |f| v.instance_variable_set(f[2], yield(f)) }
      v
    end
  end

  # Ruby's ranges never change: writing to an end makes a new one.
  class RangeType < Type
    ENDS = [[:begin, :with_start], [:end, :with_end]].freeze
    def initialize(name, size, align, *ends) = (super(name, size, align); @ends = ends)
    def bytes(v) = @ends.zip(ENDS).each_with_object(Array.new(size, 0)) { |((at, type), (get, _)), out| out[at, type.size] = type.bytes(v.public_send(get)) }
    def build(mem, at) = Range.new(*@ends.map { |off, type| mem.load(at + off, type) }, true)
    def inside(cell, off, size, _want = nil)
      @ends.zip(ENDS).each do |(at, type), (get, set)|
        return [Ref.new(-> { cell.v.public_send(get) }, ->(x) { cell.v = cell.v.public_send(set, x) }), type, off - at] if off >= at && off + size <= at + type.size
      end
      nil
    end
  end

  # `tag` is [offset, size]. Each variant has its number there, or nil for the one that keeps
  # the others in its niche.
  # What is in the place of an enum while its bytes are none of its values: somebody writes them one by one.
  class Garbled
    attr_reader :all
    def initialize(name, all) = (@name, @all = name, all)
    def refuse! = raise(Unsupported, "these bytes are not a valid `#{@name}`")
    def deep_dup = self
    def ==(_) = refuse!
    def method_missing(*) = refuse!
    def respond_to_missing?(*) = false
  end

  class EnumType < Type
    def initialize(name, size, align, tag, *variants) = (super(name, size, align); @tag, @variants = tag, variants)
    def variant(v) = @variants.find { |_, unit, _| unit.is_a?(::Class) ? v.is_a?(unit) : unit === v || unit.equal?(v) } || kin(v)
    # (`Map<Pin<Box<F>>>` and `Map<Box<F>>` lie in memory alike and share this, but can have classes of their own.)
    def kin(v)
      origin = ->(c) { c.instance_variable_get(:@origin) || c }
      own = origin.(v.class)
      @variants.find { |_, unit, _| origin.(unit.is_a?(::Class) ? unit : unit.class).equal?(own) }
    end
    def parts(v) = v.is_a?(Garbled) ? [] : variant(v)[2..].map { |at, type, key| [at, type, :"@#{key}"] }
    def tag_of(v) = v.is_a?(Garbled) || !(number = variant(v)[0]) ? [] : Array.new(@tag[1]) { |i| [@tag[0] + i, (number >> (8 * i)) & 0xff] }
    def handle? = false
    def enums? = @enums.nil? ? @enums = !numbered? : @enums

    # A number written where others of its values say which variant it is may make it another one: `None` is a 0 in an
    # `Option<NonZeroU16>`.
    def inside(cell, off, size, want = nil)
      return if want && !want.in_place? && !want.handle? && @tag && off < @tag[0] + @tag[1] && off + size > @tag[0] && !cell.v.is_a?(Garbled) && !variant(cell.v)[0]
      super
    end

    def numbered? = @variants.all? { |_, _, *fields| fields.empty? }
    def plain? = @variants.all? { |_, _, *fields| fields.all? { |_, type, _| type.plain? } }

    def copy(v)
      return v if parts(v).empty?
      v.dup.tap { |c| parts(v).each { |_, type, key| c.instance_variable_set(key, type.copy(v.instance_variable_get(key))) } }
    end

    def bytes(v)
      return v.all.dup if v.is_a?(Garbled)
      out = super
      tag_of(v).each { |i, b| out[i] = b }
      out
    end

    # These bytes with what `v` says now where it says anything.
    def over(all, v)
      return v.all.dup if v.is_a?(Garbled)
      now, all = bytes(v), all.dup
      parts(v).each { |at, type, _| all[at, type.size] = now[at, type.size] }
      all[@tag[0], @tag[1]] = now[@tag[0], @tag[1]] if @tag
      all
    end

    def number(mem, at) = @tag && mem.bytes(at + @tag[0], @tag[1]).each_with_index.sum { |b, i| b << (8 * i) }
    def found(number) = @variants.find { |n, *| n == number && !n.nil? } || @variants.find { |n, *| n.nil? }
    def built(all)
      build(Bytes.new(all), 0)
    rescue Unsupported
      Garbled.new(@name, all)
    end

    def build(mem, at)
      found = found(number(mem, at))
      raise Unsupported, "these bytes are not a valid `#{@name}`" unless found
      _, make, *fields = found
      return make unless make.is_a?(::Class)
      v = make.allocate
      fields.each { |off, type, key| v.instance_variable_set(:"@#{key}", mem.load(at + off, type)) }
      v
    end
  end

  # Unions and MaybeUninit: values that are memory themselves.
  class RawType < Type
    attr_reader :fields
    def initialize(name, size, align, klass, **fields) = (super(name, size, align); @klass, @fields = klass, fields)
    def in_place? = true
    def loose? = true
    def plain? = false
    def bytes(v) = v.memory.bytes(0, size)
    def copy(v) = v.deep_dup
    def build(mem, at) = wrap(mem.slice(at, size, align))
    def wrap(mem) = @klass.allocate.adopt(mem, self)
  end

  # Cell, UnsafeCell and ManuallyDrop: one thing in a box Ruby needs and Rust does not.
  class WrapType < Type
    def initialize(name, inner, klass) = (super(name, inner.sized? ? inner.size : nil, inner.align); @inner, @klass = inner, klass)
    def in_place? = true
    def enums? = @klass != ManuallyDrop || @inner.enums?
    def nested_enums? = @inner.enums?
    # Is this the thing itself, and not an UnsafeCell with it inside?
    def wraps?(x) = x.is_a?(@klass) || !x.v.is_a?(@klass)
    def loose? = @inner.loose?
    def plain? = false
    def parts(_) = [[0, @inner, @klass == ManuallyDrop ? :@_0 : :@v]]
    def copy(v) = wrap(@inner.copy(v.instance_variable_get(parts(v)[0][2])))
    def build(mem, at) = wrap(mem.load(at, @inner))
    def fits?(x) = x.is_a?(@klass) && (!@inner.is_a?(WrapType) || @inner.fits?(x.v))
    # Is this what is in the cell, and not the cell itself? `UnsafeCell<ManuallyDrop<T>>::get` points at that.
    def within?(cell) = !fits?(cell) && fits?(cell.v)
    # Something that changes behind a shared reference, over a number that lies there as part of something else.
    def shared? = @inner.plain? && !@inner.in_place? && [Atomic, Cell, UnsafeCell].include?(@klass)
    def view(mem, at)
      cell = Ptr.new(mem, at, @inner)
      @klass == Atomic ? AtomicView.new(cell, @inner.name.start_with?("*") ? :ptr : @inner.name.to_sym) : CellView.new(cell)
    end

    def wrap(x)
      return ManuallyDrop[x] if @klass == ManuallyDrop
      return Atomic.new(x, @inner.name.start_with?("*") ? :ptr : @inner.name.to_sym) if @klass == Atomic
      @klass.new(x)
    end
  end

  # What a pointer to a slice or a str points at.
  class SliceType < Type
    attr_reader :item

    def initialize(name, item) = (super(name, nil, item.align); @item = item)
    def in_place? = true
    def size = @item.size
    def str? = false
  end

  class StrType < SliceType
    def str? = true
  end

  # Trait objects: the pointer remembers the real type.
  class DynType < Type
    def in_place? = true
    def size = unknown("the size behind a `#{@name}`")
  end

  # A struct that ends in a trait object. Where that is, and how large it all is, depends on what it is.
  class OpenType < StructType
    def initialize(name, align, pack, klass, *fields)
      super(name, nil, align, klass, *fields)
      @pack, @made = pack, {}
    end

    def tail = self
    def size = unknown("the size of a `#{@name}`")

    # The same struct with the thing itself at its end, by rustc's `size_and_align_of_dst`.
    def real(v)
      at, type, key = @fields.last
      x, type = v.instance_variable_get(key), type
      last = case type
        when OpenType then type.real(x)
        when DynType then T::BEHIND.fetch(x.tag)
        else T::BEHIND.fetch(x.v.tag) # in a ManuallyDrop
      end
      @made[last] ||= begin
        least = [last.align, @pack].compact.min
        at = (at + least - 1) / least * least
        whole = [@align, least].max
        StructType.new(@name, (at + last.told_size + whole - 1) / whole * whole, whole, @klass).tap { |t| t.fields = [*@fields[...-1], [at, last, key]] }
      end
    end

    def pointer_to(v)
      x, type = v.instance_variable_get(:@real) # if `Rust.unsize` left word whose it is
      p = Ptr.of(x || v, type ||= real(v))
      Ptr.new(p.mem, p.at, self, Ptr::Unsize.new(type, ->(_) { v }))
    end
  end

  # The layouts of a program's own types are added to these.
  module T
    { U8: "C", I8: "c", U16: "S<", I16: "s<", U32: "L<", I32: "l<", U64: "Q<", I64: "q<", Usize: "Q<", Isize: "q<", F64: "E" }.each do |name, code|
      const_set(name, ScalarType.new(name.to_s.downcase, [0].pack(code).bytesize, code))
    end
    U128 = BigType.new("u128", 16, 16)
    I128 = BigType.new("i128", 16, 16)
    F32 = SingleType.new("f32", 4, 4)
    Bool = BoolType.new("bool", 1, 1)
    Char = CharType.new("char", 4, 4)
    Unit = UnitType.new("()", 0, 1)
    Str = StrType.new("str", U8)
    BYTES = SliceType.new("[u8]", U8)
    BEHIND = {} # what the trait objects of this program are made of, by name

    class << self
      def struct(...) = StructType.new(...)
      def duration(...) = DurationType.new(...)
      def range(...) = RangeType.new(...)
      def tuple(...) = TupleType.new(...)
      def enum(...) = EnumType.new(...)
      def array(...) = ArrayType.new(...)
      def slice(...) = SliceType.new(...)
      def dyn(name) = DynType.new(name, nil, 8)
      def open(...) = OpenType.new(...)
      def opaque(...) = OpaqueType.new(...)
      def raw(...) = RawType.new(...)
      def wrap(...) = WrapType.new(...)
      def ptr(name, size = 8, &) = HandleType.new(name, size, :ptr, true, &)
      def ref(name, size = 8, cell: false, &) = HandleType.new(name, size, :ref, cell, &)
      def box(name, size = 8, cell: false, &) = HandleType.new(name, size, :box, cell, &)
      def held(name, &) = HeldType.new(name, &)
      def rc(name, size = 8, &) = HandleType.new(name, size, :rc, false, &)
      def weak(name, size = 8, &) = HandleType.new(name, size, :weak, false, &)
      def code(name, *c) = HandleType.new(name, 8, :fn, false) { Unit }.tap { |t| t.c = c unless c.empty? }
    end
  end

  # ---- memory ----

  # A cell for something that can only be changed in place.
  class Window < Cell; end

  # A stretch of memory: `slots` maps offsets to [type, cell]. Heap memory starts out empty and
  # takes whatever is written. Memory that belongs to a variable or an object has one slot, whose
  # cell is the variable itself.
  # What lies in a piece of memory, by where it starts: [type, cell]. It knows how large the largest is, so that
  # with thousands of bytes in here nobody has to look through all of them.
  class Slots < Hash
    # With this one, at 0, and nothing else.
    def self.one(slot) = new.alone(slot)

    def alone(slot)
      n = slot[0].most
      if n > WIDE
        self[0] = slot
      else
        @reach = n
        store(0, slot)
      end
      self
    end

    def []=(at, slot)
      n = slot[0].most
      if n > WIDE
        @widest = n if n > (@widest || 0)
        (@wide ||= {})[at] = slot
      else
        @reach = n if n > (@reach || 0)
        @wide&.delete(at)
      end
      @item = nil
      @run = nil if @run && at < @run[1] && at + n > @run[0]
      super
    end

    def delete(at) = (@item = @run = nil; @wide&.delete(at); super)
    def clear = (@item = @run = nil; @wide&.clear; super)

    # What is larger than this is also in a list of its own: a hash table has thousands of small items and one long
    # array, and because of that one nobody should have to look at all of them.
    WIDE = 64

    # The last stretch of numbers in a piece of memory that somebody asked for: where it starts and ends, of what
    # it is, and the cell with the list.
    attr_accessor :run

    # What `Mem#numbers` found, until something changes here.
    attr_reader :item, :list, :grows
    def plain(item, list, grows) = (@item, @list, @grows = item, list, grows)
    def mixed = @item = nil

    # Everything that could reach into this range, from the left if there is much. Meanwhile nothing may be
    # added; `changing` if something is.
    def near(at, size, changing = false, &)
      wide = @wide && !@wide.empty? ? @wide : nil
      reach = @reach || 0
      if wide && @widest < reach + wide.size
        wide, reach = nil, @widest # there are many of those
      end
      return (changing ? to_a : self).each(&) if reach + size + (wide ? wide.size : 0) >= self.size
      k = at - reach + 1
      stop = at + size
      while k < stop
        slot = self[k]
        yield(k, slot) if slot && !wide&.key?(k)
        k += 1
      end
      (changing ? wide.to_a : wide).each(&) if wide
    end
  end

  class Mem
    attr_reader :size, :align, :slots, :owner
    attr_accessor :home, :code, :rc, :kept, :vtable
    attr_accessor :by_key # see `at_key`
    attr_accessor :laid_over # what is in here is somebody else's, see `alias_of`

    def initialize(size, align, owner = nil, slots = Slots.new)
      @size, @align, @owner, @slots = size, align, owner, slots
    end

    def deep_dup = self
    def inspect = "#<memory>"

    def self.alloc(size, align, init = {})
      mem = new(size, align)
      init.each { |type, v| mem.slots[0] = [type, Cell.new(v)] }
      mem
    end

    # The memory a Ruby object stands for. `slot` tells apart the several things one object can be:
    # a Vec is both three words on the stack and the buffer they point to. (What the runtime notes in an object of
    # the program's own has a capital, `@Mem`, `@Part`, `@Through`, `@Shared`: no field is called that.)
    def self.of(obj, slot = :@Mem)
      mem = obj.frozen? ? (FROZEN[obj] ||= {})[slot] : obj.instance_variable_get(slot)
      return mem if mem && mem.owner.equal?(obj)
      mem = yield
      if :@Mem.equal?(slot) && (part = obj.instance_variable_get(:@Part)) && part[2].equal?(obj)
        mem.home ||= part.first(2) unless part[0].within?(mem)
      end
      obj.frozen? ? FROZEN[obj][slot] = mem : obj.instance_variable_set(slot, mem)
      mem
    end

    # What a cell holds. A RefCell and so on have more than that, so somebody may point to the whole of one as well.
    def self.inside(cell, &)
      return of(cell, &) unless [RefCell, Mutex, RwLock, OnceCell, OnceLock].any? { |c| cell.instance_of?(c) }
      of(cell, :@Mem_in, &).tap do |m|
        next if m.home
        whole, part = cell.instance_variable_get(:@Mem), cell.instance_variable_get(:@Part)
        part = [whole, 0, cell] if whole && whole.owner.equal?(cell)
        m.home = part.first(2) if part && part[2].equal?(cell) && !part[0].within?(m)
      end
    end

    FROZEN = {}.compare_by_identity

    # The same for what is in a map or a tuple, by its key. (Not a variable for each: a map has any number of keys, and
    # Ruby crashes when an object has a hundred thousand variables.)
    def self.at_key(obj, key)
      all = of(obj, :@Mems) { new(nil, 1, obj) }
      (all.by_key ||= {})[key] ||= yield
    end

    def self.root(obj, type, cell, slot = :@Mem)
      mem = of(obj, slot) { new(nil, type.align, obj) }
      mem.slots[0] = [type, cell] if mem.slots.empty? || (mem.slots[0][0].is_a?(DynType) && !type.is_a?(DynType))
      mem
    end

    def self.of_rc(rc)
      box = rc.box
      of(box, :@Mem) do
        mem = new(nil, 8, box)
        mem.rc = box
        mem
      end
    end

    CODE = {}
    def self.of_code(f) = CODE[f] ||= new(1, 1, f).tap { |m| m.code = f }

    # A function as one of another type is where it was. (Whoever comes back from the address has the later one, which takes both.)
    def self.same_code(f, as)
      at = of_code(f).addr
      CODE[as] = new(1, 1, as).settle_at(at).tap { |m| m.code = as }
      BASES.bsearch { |a, _| at <=> a }&.[]=(1, CODE[as])
      as
    end

    # A pointer to a function that points to none, like `transmute(1usize)`. That is fine for as long as nobody calls it.
    def self.no_code(addr)
      f = ->(*) { raise Unsupported, "this is not a pointer to a function" }
      f.tap { CODE[f] = new(1, 1, f).settle_at(addr).tap { |m| m.code = f } }
    end

    # The table of methods that the second half of a `*const dyn Shape` points to: one for each type of objects.
    VTABLES = {}
    def self.of_vtable(shape, unsize)
      VTABLES[[shape.object_id, unsize.type.object_id]] ||= new(32, 8, unsize).tap { |m| m.vtable = unsize.reusable }
    end

    # Buffers of Vec, String and arrays: as many items as there happen to be.
    def self.buffer(list, item)
      mem = list.instance_variable_get(:@buffer)
      return mem if mem && mem.owner.equal?(list) && mem.slots[0]
      of(list, :@buffer) { new(nil, item.align, list) }.tap do |m|
        m.slots[0] ||= [Buffer.new(item), Cell.new(list)]
        part = list.instance_variable_get(:@Part)
        m.home ||= part.first(2) if part && part[2].equal?(list) && !part[0].within?(m)
      end
    end

    class Buffer < ArrayType
      def initialize(item) = (super("buffer", item, 0); @size = nil)
      def size = Float::INFINITY
      def sized? = true
      def in_place? = false
      def same?(_) = false
      # Where in the buffer an item is. A VecDeque may start anywhere, and goes on at the front.
      def self.place(list, i, bytes, back = false)
        return i unless list.respond_to?(:heads) && list.ring?
        k = bytes <= 1 ? 0 : (bytes <= 1024 ? 1 : 2)
        head, cap = list.heads[k], list.caps[k]
        head == 0 ? i : (back ? i - head : i + head) % cap
      end

      def sub(v, i)
        i = Buffer.place(v, i, @item.size, true)
        element(v, i)
      end

      def element(v, i) = i < 0 ? raise(Unsupported, "pointer before the start of its buffer") : Element.new(v, i)
      def inside(cell, off, size, _want = nil)
        return if @item.size == 0
        i, rest = off.divmod(@item.size)
        [sub(cell.v, i), @item, rest] if rest + size <= @item.size
      end
    end

    # What pointers have written into a Vec beyond its length.
    def self.spare(list) = list.instance_variable_get(:@spare)
    def self.spare!(list) = list.instance_variable_get(:@spare) || list.instance_variable_set(:@spare, {})

    # The place in a list that a MaybeUninit lies over. The list may get that very MaybeUninit in its place, and
    # then this still is what was there.
    class Beneath
      include Cellular
      def initialize(cell) = (@cell = cell; @x = cell.v)

      def v
        x = @cell.v
        x.is_a?(Raw) ? @x : @x = x
      end

      def v=(x)
        @x = x
        @cell.v = x unless @cell.v.is_a?(Raw)
      end
    end

    # One element, which may lie beyond what the Vec admits to having.
    class Element < IndexRef
      def v = inside? ? @obj[@key] : (@obj.instance_variable_get(:@spare) || {})[@key]
      def inside? = !@obj.is_a?(Array) || @key < @obj.size
      def v=(x)
        return @obj[@key] = x if inside?
        @obj.instance_variable_set(:@spare, {}) unless @obj.instance_variable_get(:@spare)
        @obj.instance_variable_get(:@spare)[@key] = x
      end
    end

    class StringBuffer < Buffer
      class Byte < IndexRef
        def v = @key < @obj.bytesize ? @obj.getbyte(@key) : (@obj.instance_variable_get(:@spare) || {})[@key]
        def v=(x)
          return @obj.setbyte(@key, x) if @key < @obj.bytesize
          @obj.instance_variable_set(:@spare, {}) unless @obj.instance_variable_get(:@spare)
          @obj.instance_variable_get(:@spare)[@key] = x
        end
      end

      def sub(s, i) = Byte.new(s, i)
      def window(s, off, count) = off + count > s.bytesize ? nil : Window.new(Slice.new(StrBytes.new(s), off, count))
    end

    def self.string(s) = of(s, :@buffer) { new(nil, 1, s).tap { |m| m.slots[0] = [StringBuffer.new(T::U8), Cell.new(s)] } }

    # What this list had lies in that one now, at the same address.
    def self.hand_over(mem, list)
      list.instance_variable_set(:@buffer, mem)
      return unless mem
      mem.owner = list
      mem.slots[0] = [mem.slots[0][0], Cell.new(list)]
    end

    # An enum is another object for everything that it ever is. Who points to a part of it has a part of the new one now.
    def self.follow(new, old, type = nil)
      return new.tap { into(new, old, type) } if type&.in_place?
      return new if !(type || into_enums) || old.equal?(new) || old.frozen? || !old.is_a?(Enum)
      same = old.instance_of?(new.class) && !new.frozen?
      lead(old, same ? new : nil, false)
      type&.parts(old)&.each { |_, t, key| into(same ? new.instance_variable_get(key) : nil, old.instance_variable_get(key), t) }
      new
    end

    # The same for an item of a list, which `how` finds.
    def self.follow_at(list, i, new, type, how = :[]) = i.between?(0, list.size - 1) ? follow(new, list.public_send(how, i), type) : new

    # The same for the enums in something that stays where it is and gets new contents.
    def self.follow_in(new, old, type)
      return follow(new, old, type) if type.is_a?(EnumType)
      return if new.nil? || old.nil? || old.equal?(new)
      return old.each_with_index { |x, i| into(new[i], x, type.item) } if type.is_a?(ArrayType)
      type.parts(old).each { |_, t, key| into(part_of(new, key), part_of(old, key), t) if t.enums? }
    end

    # Has somebody pointed to a part of any?
    class << self
      attr_accessor :into_enums
    end

    def self.each_enum(a, b)
      a.instance_variables.each { |iv| (x = a.instance_variable_get(iv)).is_a?(Enum) && yield(x, b.instance_variable_get(iv)) }
    end

    # The same for whatever lies in there itself.
    def self.into(new, old, type)
      return follow(new, old, type) if type.is_a?(EnumType)
      return if !type.in_place? || old.nil? || old.frozen? || old.equal?(new)
      new = nil unless old.instance_of?(new.class)
      lead(old, new)
      return old.each_with_index { |x, i| into(new && new[i], x, type.item) } if type.is_a?(ArrayType) && (type.item.in_place? || type.item.enums?)
      type.parts(old).each { |_, t, key| into(new && part_of(new, key), part_of(old, key), t) } if type.instance_of?(StructType) || type.is_a?(TupleType) || type.is_a?(WrapType) && type.nested_enums?
    end

    # What is pointed at in something that is about to be dropped, which takes it apart, or to go elsewhere, and the way there.
    def self.pointed(x, type, way = [], found = [])
      return found if x.nil? || x.frozen? || !(type.in_place? || type.is_a?(EnumType) && x.is_a?(Enum))
      x.instance_variables.each do |iv|
        next unless iv.start_with?(type.in_place? ? "@Mem" : "@Mem_") || iv.equal?(:@buffer)
        mem = x.instance_variable_get(iv)
        found << [way, x.class, iv, mem, mem.slots[0]&.last.equal?(x)] if mem.is_a?(Mem) && mem.owner.equal?(x)
      end
      type.parts(x).each { |_, t, key| pointed(part_of(x, key), t, [*way, [x.class, key]], found) } if type.enums?
      found
    end

    # And then it is this that has all of it.
    def self.lead_on(found, new)
      found.each do |way, kind, iv, mem, itself|
        x = way.reduce(new) { |at, (whole, key)| at.instance_of?(whole) ? part_of(at, key) : nil }
        lead_one(iv, mem, x.instance_of?(kind) && !x.frozen? ? x : nil, itself)
      end
    end

    # While something of std's moves things about in the first `count` of these, whoever points into one of them goes on pointing there.
    # What it moves are things of this type: the `:items` of a list, what is `:inside` of a cell, or at the `:place` that a reference is.
    def self.staying(type, kind, count, *all)
      places = all.first(count).map { |x| -> { kind == :inside || kind == :place && !type.in_place? ? x.v : x } }
      found = places.map do |x|
        next x.().each_with_index.with_object([]) { |(item, i), led| pointed(item, type, [[x.().class, i]], led) } if kind == :items
        pointed(x.(), type).reject { |way, *| way.empty? && kind == :place && type.in_place? } # (that one stays where it is)
      end
      out = yield(*all)
      found.zip(places) { |led, x| lead_on(led, x.()) unless led.empty? }
      out
    end

    def self.part_of(x, key) = key.is_a?(::Symbol) ? x.instance_variable_get(key) : x[key]

    # Whoever points at this, or at one of its parts, points at that from now on.
    def self.lead(old, new, whole = true)
      old.instance_variables.each do |iv|
        next unless iv.start_with?(whole ? "@Mem" : "@Mem_") || iv == :@buffer
        mem = old.instance_variable_get(iv)
        lead_one(iv, mem, new, mem.slots[0]&.last.equal?(old)) if mem.is_a?(Mem) && mem.owner.equal?(old)
      end
    end

    # (A Cell of the program's is `itself` what it is in.)
    def self.lead_one(iv, mem, new, itself)
      case iv
      when :@Mems then mem.by_key&.each { |key, m| m.lies_in(new, new && IndexRef.new(new, key)) }
      when :@Mem, :@Mem_in, :@buffer then mem.lies_in(new, new && (itself ? new : Cell.new(new)))
      else mem.lies_in(new, new && FieldRef.new(new, :"@#{iv[5..]}"))
      end
      mem.owner = new if new
      new&.instance_variable_set(iv, mem)
    end

    def lies_in(new, cell)
      @slots[0] = [@slots[0][0], cell || GONE] if @slots[0]
      @owner = new if new
    end

    def self.buffer_of(list) = (mem = list.instance_variable_get(:@buffer)) && mem.owner.equal?(list) ? mem : nil
    attr_writer :owner

    # The list or the text that is all there is to this memory, if its items are just such numbers. This is what
    # loops over bytes by pointer do all day, so it saves looking for what covers what.
    def numbers(type)
      return @slots.grows && @slots.list.ring? ? nil : @slots.list if type.equal?(@slots.item)
      return if @slots.size != 1 || !type.instance_of?(ScalarType) || @over&.any?
      t, cell = @slots[0]
      return unless t.is_a?(Buffer) && t.item.equal?(type)
      list = cell.v
      return unless t.is_a?(StringBuffer) || list.instance_of?(::Array)
      grows = list.respond_to?(:ring?)
      @slots.plain(type, list, grows)
      list unless grows && list.ring?
    end

    # And of what kind those are, if they are integers.
    def whole_item
      item = @slots.item || (t = @slots[0]&.first).is_a?(Buffer) && t.item
      item if item.instance_of?(ScalarType) && item.whole
    end

    # The same for what was put into a piece of memory as an array, or by `write_bytes`.
    def stretch_at(at, size)
      run = @slots.run
      return run if run && at >= run[0] && at + size <= run[1]
      return if @owner || @laid_over || @over
      base, type, cell = covering(at, size)
      return unless type.instance_of?(ArrayType) && type.item.instance_of?(ScalarType) && cell.v.instance_of?(::Array)
      @slots.run = [base, base + type.size, type.item, cell]
    end

    # The slot that covers this range entirely.
    def covering(at, size)
      s = @slots[at]
      return [at, *s] if s && s[0].most >= size
      @slots.near(at, 1) { |k, (type, cell)| return [k, type, cell] if k <= at && at + size <= k + type.most && type.most > 0 }
      nil
    end

    # The same, among what was written over the numbers of an array.
    def over(at, size)
      return if @over.nil? || size == 0
      @over.each { |k, (type, cell)| return [k, type, cell] if k <= at && at + size <= k + type.size }
      drop_over(at, size)
      nil
    end

    # Walks from the slot down to exactly this type, or to the smallest place that covers it.
    def find(at, type)
      base, t, cell = over(at, type.least) || covering(at, type.least)
      return unless t
      off = at - base
      # A trait object is whatever it is a trait object of.
      @slots[base][0] = t = type if t.is_a?(DynType) && !type.is_a?(DynType) && off == 0 && @slots[base]
      return [cell, type, 0, true] if type.is_a?(DynType) && off == 0
      loop do
        return [cell, t, 0, true] if off == 0 && t.same?(type)
        # A MaybeUninit<Block> is laid over the whole Block, not over the number that is all there is to it.
        return [cell, t, 0, false] if off == 0 && type.is_a?(RawType) && t.in_place? && !t.is_a?(RawType) && t.size == type.size
        if t.is_a?(RawType) || cell.v.is_a?(Raw)
          return cell.v&.memory&.find(off, type) || [cell, t, off, false] # (nil just after the last one)
        end
        if type.is_a?(ArrayType) && t.is_a?(ArrayType) && !type.is_a?(Buffer) && t.item.same?(type.item) && (window = t.window(cell.v, off, type.count))
          return [window, type, 0, true]
        end
        inner = t.inside(cell, off, type.size, type)
        return [cell, t, off, off == 0 && t.handle? && type.handle?] unless inner
        cell, t, off = inner
        link(cell.v, base_of(at, off), t) if t.in_place?
      end
    end

    def base_of(at, off) = [self, at - off]

    # An object that was pointed at before anyone knew what it was part of.
    def link(obj, place, type)
      return if obj.nil? || obj.frozen?
      mem = obj.instance_variable_get(type.is_a?(ArrayType) ? :@buffer : :@Mem)
      # Nobody has pointed at it yet, but whoever does may want to go back from there to the whole.
      return obj.instance_variable_set(:@Part, [*place, obj]) if mem.nil?
      mem.home = place if mem && !mem.equal?(self) && mem.owner.equal?(obj) && mem.home != place && !place[0].within?(mem)
    end

    # Is this part of that? Homes must not go round in circles.
    def within?(mem) = equal?(mem) || (@home.is_a?(Array) && @home[0].within?(mem))

    # `live`: the caller may change what it gets, and that has to show here.
    def load(at, type, live = false)
      slot = @slots[at]
      return slot[1].v if slot && type.equal?(slot[0]) && @over.nil?
      return type.build(NOTHING, 0) if type.sized? && type.size == 0 && !covering(at, 0)
      if at == 0 && @slots.size == 1 && type.instance_of?(ArrayType) && !@owner && !@laid_over && !@over && (x = recast(type))
        return x
      end
      cell, t, off, exact = find(at, type)
      return cell.v.memory.load(off, type, live) if t.is_a?(RawType) && !exact
      # `&mut *(words as *mut [u32; 4] as *mut [u8; 16])` stays a window on those words.
      return Slice.new(Ptr.new(self, at, type.item), 0, type.count) if live && !exact && cell && type.is_a?(ArrayType) && type.item.plain?
      return t.same?(type) ? cell.v : type.from(t.pointer(cell.v)) if exact
      return alias_of(cell, t, off, type) if cell && type.is_a?(RawType)
      return cell.v.waker if cell && type.name == "Waker" && cell.v.is_a?(RawWaker) # which is all there is in a Waker
      return View.new(cell.v, t).then { |view| type.build(view, off) } if cell && !type.in_place?
      # (What is more than bytes cannot be taken apart, even if it is nobody's.)
      whole = cell && (@owner || @laid_over || !covering(at, type.size)&.at(1)&.plain?)
      return type.view(self, at) if whole && !@taking && type.is_a?(WrapType) && type.shared?
      if live && whole && type.instance_of?(StructType) && !@taking && (!bare? || type.plain?)
        return type.through(self, at) # its fields need not be valid yet
      end
      x = type.build(self, at)
      return x unless type.in_place?
      return settle(at, type, x) unless whole
      return x if @taking
      # (Arrays in there are windows on these bytes. What is only read is a copy, or a swap would see its own changes.)
      live ? overlay(at, type, x) : type.nested? ? type.fix(type.copy(x)) : x.freeze
    end

    # What was here belongs to the caller now, whatever type it goes by: `Box::from_raw`.
    def take(at, type)
      @taking = true
      load(at, type)
    ensure
      @taking = false
    end

    # All of it is one array of numbers, and from now on another: `union { a: [u32; 4], b: [u64; 2] }`. Else nil.
    def recast(type)
      t, cell = @slots[0]
      return unless t.instance_of?(ArrayType) && t.size == type.size && (list = cell.v).instance_of?(::Array)
      from, to = t.item, type.item
      return list if from.equal?(to)
      return unless from.instance_of?(ScalarType) && to.instance_of?(ScalarType)
      x = list.pack(from.codes).unpack(to.codes)
      @slots[0] = [type, Cell.new(x)]
      x
    rescue ::TypeError # not all of it has been written
      nil
    end

    # A union or MaybeUninit laid over something else shares its memory.
    def alias_of(cell, t, off, type)
      mem = Mem.new(type.size, type.align)
      mem.slots[-off] = [t, t.in_place? && cell.is_a?(IndexRef) ? Beneath.new(cell) : cell]
      mem.laid_over = true
      type.wrap(mem)
    end

    # From now on these bytes are one object.
    def settle(at, type, x)
      return x if type.size == 0 # what else lies here stays
      clear(at, type.size)
      @slots[at] = [type, Cell.new(x)]
      x
    end

    # An object made from the bytes of something else, to be changed. In an array of plain numbers, as arenas are
    # made of, the object takes their place, and the numbers are off limits. Elsewhere changes to
    # it could not find their way back.
    def overlay(at, type, x)
      root, cell = @slots[0]
      return x.freeze unless bare? && cell.v.is_a?(Array)
      drop_over(at, type.size)
      each = root.item.size
      (at / each..(at + type.size - 1) / each).each { |i| root.sub(cell.v, i).v = STALE }
      @slots.mixed
      (@over ||= {})[at] = [type, Cell.new(x)]
      x
    end

    # Forgets what lies over this range; what sticks out goes back to being bytes.
    def drop_over(at, size)
      @over&.to_a&.each do |k, (type, cell)|
        next if k + type.size <= at || k >= at + size
        @over.delete(k)
        next if k >= at && k + type.size <= at + size
        root, list = @slots[0]
        root.patch(list.v, k, type.bytes(cell.v))
      end
    end

    # Stands where a number was, before something else was written over it.
    class Stale < BasicObject
      def initialize(why) = @why = why
      def method_missing(*) = ::Kernel.raise(::Rust::Unsupported, @why)
      def respond_to_missing?(*) = false
      def nil? = false
      def is_a?(_) = false
      def ==(_) = method_missing
    end
    STALE = Stale.new("these bytes are in use as something else, through a pointer")
    BEYOND = Stale.new("a pointer is used outside of the memory that it came from")

    # Can this range be given to something else? Not if it is a part of what has no bytes, or belongs to somebody.
    def free?(at, size)
      return false if @owner || @laid_over
      @slots.near(at, size) { |k, (type, _)| return false if k < at + size && k + type.most > at && (k < at || k + type.most > at + size) && !type.plain? }
      true
    end

    # Is what lies here an array of plain numbers, as arenas are made of?
    def bare? = (root = @slots[0]&.first).is_a?(Buffer) && !root.item.in_place? && !root.item.handle?

    def clear(at, size)
      @slots.near(at, size, true) do |k, (type, cell)|
        next if k + type.size <= at || k >= at + size
        @slots.delete(k)
        next if k >= at && k + type.size <= at + size
        type.bytes(cell.v).each_with_index { |b, i| @slots[k + i] = [T::U8, Cell.new(b)] unless (at...at + size).cover?(k + i) }
      end
    end

    def store(at, type, x)
      return type.met(x) if type.sized? && type.size == 0
      return (@slots[at] = [type, Cell.new(x)]; nil) if @slots.empty? && !@over
      slot = @slots[at]
      return put(slot[1], type, x) if slot && !@over && type.equal?(slot[0])
      cell, t, off, exact = find(at, type)
      if cell && type.handle? && @owner.nil? && !(exact && t.same?(type)) && covering(at, type.size)&.at(1)&.loose?
        split(at, type.size)
        return (@slots[at] = [type, Cell.new(x)]; nil)
      end
      return cell.v.memory.store(off, type, x) if t.is_a?(RawType) && !exact
      return x.lay_into(self, at, x) && nil if cell && !exact && type.is_a?(RawType) && x.is_a?(Raw)
      if cell && !exact && t.loose? && (t.is_a?(ArrayType) || t.is_a?(WrapType)) && !(parts = type.parts(x)).empty?
        type.tag_of(x).each { |k, b| store(at + k, T::U8, b) }
        return parts.each { |k, part, key| store(at + k, part, type.sub(x, key).v) } && nil
      end
      if exact
        x = t.from(type.pointer(x)) unless t.same?(type)
        return put(cell, t, x)
      end
      if @owner && cell && type.in_place? && t.is_a?(Buffer) && !type.plain?
        overlay(at, type, x)
        return
      end
      begin
        # (What is all there is of a piece of memory takes the type of what is written.)
        return write_bytes(cell, t, off, type, x) if cell && (@laid_over || @owner || t.size != type.size || !t.equal?(covering(at, type.size)&.at(1)))
      rescue Unsupported
        # Whatever was here has no bytes, but nobody will ask for the rest of it either.
        raise if @owner
        @slots.delete(covering(at, type.size)[0])
      end
      raise Unsupported, "write outside the memory this pointer came from" if @owner && !@slots.empty?
      clear(at, type.size)
      @slots[at] = [type, Cell.new(x)]
      nil
    end

    # Something larger lies here, and part of it makes room, as when the other field of a union is set:
    # what is left of it stays what it is.
    def split(at, size)
      base, (type,) = @slots.find { |k, (t, _)| k <= at && k + t.size >= at + size }
      return unless type
      rest = pieces(base, at - base, true).map { |k, *x| [base + k, *x] } + pieces(at + size, base + type.size - at - size, true).map { |k, *x| [at + size + k, *x] }
      @slots.delete(base)
      rest.each { |k, t, x| @slots[k] = [t, Cell.new(x)] }
    end

    def put(cell, type, x)
      if type.in_place? && (cell.is_a?(Window) || (@owner && !cell.is_a?(IndexRef) && !cell.is_a?(FieldRef)))
        return if cell.v.equal?(x)
        Mem.follow_in(x, cell.v, type) if type.enums?
        cell.v.replace(x)
      else
        Mem.follow(x, cell.v, type) if type.enums?
        cell.v = x
      end
      nil
    end

    def write_bytes(cell, t, off, type, x)
      return t.patch(cell.v, off, type.bytes(x)) if t.is_a?(ArrayType)
      return write_part(cell, t, off, type, x) if t.is_a?(EnumType)
      all = t.bytes(cell.v)
      all[off, type.size] = type.bytes(x)
      put(cell, t, t.build(Bytes.new(all), 0))
    end

    # Part of an enum. The bytes that the value does not account for stay with its place: when the number of
    # another variant is written, they may be what that has in it.
    def write_part(cell, t, off, type, x)
      had, all = cell.instance_variable_get(:@residue)
      all = had.equal?(cell.v) ? t.over(all, had) : t.bytes(cell.v)
      all[off, type.size] = type.bytes(x)
      new = t.built(all)
      cell.instance_variable_set(:@residue, [new, all]) unless cell.frozen?
      put(cell, t, new)
    end

    def bytes(at, size)
      out = Array.new(size, 0)
      @slots.near(at, size) do |k, (type, cell)|
        next if k >= at + size || k + type.size <= at
        if type.is_a?(Buffer)
          from = [at - k, 0].max
          copy_in(out, type.bytes_at(cell.v, from, at + size - k - from), k + from - at)
        else
          copy_in(out, type.bytes(cell.v), k - at)
        end
      end
      @over&.each { |k, (type, cell)| copy_in(out, type.bytes(cell.v), k - at) if k < at + size && k + type.size > at }
      out
    end

    def copy_in(out, bytes, at)
      bytes.each_with_index { |b, i| out[at + i] = b if at + i >= 0 && at + i < out.size }
    end

    def bytes_only? = @slots.all? { |_, (type, _)| type.is_a?(Buffer) ? type.item.size == 1 : type.size == 1 }

    # The number that is all there is in this range, as `pieces` would have it.
    def lone(at, size)
      type, cell = @slots[at]
      [0, type, cell.v] if type.instance_of?(ScalarType) && type.size == size && !@over && !@laid_over
    end

    # What lies in this range, in pieces as large as possible, each with where it starts there. `lossy`: half
    # a String is nothing.
    def pieces(at, size, lossy = false, out = [])
      @slots.near(at, size) { |k, (type, cell)| gather(out, type, cell, k - at, size, lossy) } if size > 0
      out
    end

    def gather(out, type, cell, at, size, lossy = false)
      return if at >= size || at + type.size <= 0
      return out << [at, type, type.copy(cell.v)] if at >= 0 && at + type.size <= size
      if type.is_a?(Buffer)
        each = type.item.size
        from, to = [-at, 0].max / each, [(size - at + each - 1) / each, cell.v.size].min
        return (from...to).each { |i| gather(out, type.item, type.sub(cell.v, i), at + i * each, size, lossy) }
      end
      return cell.v.memory.slots.each { |k, (t, x)| gather(out, t, x, at + k, size, lossy) } if cell.v.is_a?(Raw)
      parts = type.parts(cell.v)
      return parts.each { |off, t, key| gather(out, t, type.sub(cell.v, key), at + off, size, lossy) } unless parts.empty?
      type.bytes(cell.v).each_with_index { |b, i| out << [at + i, T::U8, b] if (0...size).cover?(at + i) }
    rescue Unsupported
      raise unless lossy
    end

    # A copy of part of this memory, whatever is in it.
    def slice(at, size, align)
      mem = Mem.new(size, align)
      if at == 0 && @slots.size == 1 && (only = @slots[0]) && only[0].size <= size
        mem.slots[0] = [only[0], Cell.new(only[0].copy(only[1].v))]
      elsif at == 0 && @slots.all? { |k, (t, _)| k + t.size <= size }
        @slots.each { |k, (t, cell)| mem.slots[k] = [t, Cell.new(t.copy(cell.v))] }
      elsif (found = covering(at, size)) && found[0] == at && found[1].size == size
        mem.slots[0] = [found[1], Cell.new(found[1].copy(found[2].v))]
      elsif size > 0
        bytes(at, size).each_with_index { |b, i| mem.slots[i] = [T::U8, Cell.new(b)] }
      end
      mem
    end

    # ---- addresses ----

    # A variable has a place of its own, even if there is nothing in it.
    def self.named(x) = (x.instance_variable_set(:@named, true) unless x.frozen?; x)

    BASES = []
    @next = 0x6000_0001_0000

    class << self
      attr_accessor :next
      attr_accessor :roomy # for all this knows, an empty list may have room: see `vacant?`
    end

    # Where this memory begins, decided the first time somebody asks.
    def addr
      return @home[0].addr + @home[1] if @home
      return @align if vacant?
      @addr ||= hollow? ? @align : begin
        at = (Mem.next + [@align, 16].max - 1) / [@align, 16].max * [@align, 16].max
        Mem.next = at + extent + 16
        BASES << [at, self]
        at
      end
    end

    # A Vec that has never had room for anything points nowhere, and std says where that is.
    def vacant?
      type, cell = @slots[0]
      return false unless type.is_a?(Buffer) && (list = cell.v).respond_to?(:empty?) && list.empty?
      list.respond_to?(:caps) ? list.caps[Growth.kind(type.item.size)] == 0 : @addr.nil? && !Mem.roomy
    end

    # What takes no room is wherever it is aligned, as std's own empty boxes are.
    def hollow?
      return false if @owner.instance_variable_defined?(:@named)
      return true if @size == 0
      type, = @slots[0]
      type = type.item if type.is_a?(Buffer)
      !type.nil? && type.sized? && type.size == 0
    end

    # Another object that is, bit for bit, this one.
    def twin(owner)
      mem = Mem.new(@size, @align, owner)
      mem.slots[0] = [@slots[0][0], Cell.new(owner)]
      mem.settle_at(addr)
    end

    def settle_at(addr) = (@addr = addr; self)

    # How many bytes to set aside. A Vec's buffer may still grow.
    def extent
      return @size if @size
      type, cell = @slots[0]
      return 16 unless type
      return type.size if !type.is_a?(Buffer) && type.sized?
      list = cell&.v
      list.respond_to?(:size) && type.is_a?(Buffer) ? [list.size, 64].max * [type.item.size, 1].max * 4 : 64
    end

    # How many bytes there are, if that is more than a guess. Of a Vec only those programs know that ask for capacities.
    def room
      return @size if @size
      type, cell = @slots[0]
      return cell.v.respond_to?(:caps) ? cell.v.caps.max * type.item.size : Float::INFINITY if type.is_a?(Buffer)
      type&.sized? ? type.size : Float::INFINITY
    end

    def self.at(addr)
      i = BASES.bsearch_index { |a, _| a > addr } || BASES.size
      return if i == 0
      base, mem = BASES[i - 1]
      addr <= base + mem.extent ? [mem, addr - base] : nil
    end

    # This memory and offset, expressed in whatever it turned out to be part of.
    def outermost(at)
      mem = self
      mem, at = mem.home[0], mem.home[1] + at while mem.home
      [mem, at]
    end
  end

  # Bytes that are not in any memory.
  class Bytes
    def initialize(list) = @list = list
    def bytes(at, size) = @list[at, size]
    def load(at, type) = type.build(self, at)
    def slice(at, size, align) = Mem.new(size, align).tap { |m| @list[at, size].each_with_index { |b, i| m.slots[i] = [T::U8, Cell.new(b)] } }
  end

  # The bytes of one value, worked out only where needed.
  class View < Bytes
    def initialize(v, type) = (@v, @type = v, type)
    def bytes(at, size) = @type.bytes_at(@v, at, size)
    def slice(at, size, align) = Bytes.new(bytes(at, size)).slice(0, size, align)
  end

  # Memory that ends before what a pointer says is there, as in `(*p).0` for a p that says more than there is.
  class Torn
    def initialize(mem) = @mem = mem
    def load(at, type)
      return @mem.load(at, type) if at >= 0 && at + type.size <= @mem.extent
      type.is_a?(ArrayType) || type.is_a?(TupleType) || type.instance_of?(StructType) ? type.build(self, at).freeze : Mem::BEYOND
    end
  end

  NOTHING = Mem.new(0, 1)

  # Where a part of an enum was that is another variant by now.
  GONE = Object.new.tap do |x|
    def x.v = raise(Unsupported, "a pointer into an enum that has become another variant")
    def x.v=(_)
      v
    end
  end

  class Mem
    # How much of this memory there is to show to C.
    def used
      return @size if @size
      type, cell = @slots[0]
      return 0 if type.nil?
      type.is_a?(Buffer) ? cell.v.then { |list| list.is_a?(::String) ? list.bytesize : list.size } * type.item.size : type.size
    end
  end

  # What unions and MaybeUninit are made of.
  module Raw
    attr_reader :layout

    def adopt(memory, layout) = (@memory, @layout = memory, layout; self)

    # Mostly somebody puts something in and takes the same out again. So there is no memory until it takes one, only
    # what was put in, and as what.
    def fresh(layout, type = nil, x = nil) = (@layout, @type, @x = layout, type, x; self)

    def memory
      @memory ||= Mem.new(@layout.size, @layout.align).tap { |m| m.slots[0] = [@type, Cell.new(@x)] if @type }
    end

    def freeze = (memory; super)
    def folded = @memory ? nil : [@type, @x]

    def load(type)
      return @x if @memory.nil? && type.equal?(@type)
      memory.load(0, type, memory.laid_over)
    end

    # For somebody who wants a copy.
    def read(type)
      return load(type).deep_dup if @memory
      type.equal?(@type) ? @x.deep_dup : turned(type) || load(type).deep_dup
    end

    # What was put in as one array of numbers and comes out as another.
    def turned(type)
      @type.way_to(type)&.call(@x) if @type.instance_of?(ArrayType) && @x.instance_of?(::Array)
    end

    def store(type, x)
      return memory.store(0, type, x) && nil unless @memory.nil? && (@type.nil? || type.equal?(@type)) && type.size != 0
      @type, @x = type, x
      nil
    end

    def at(type) = Ptr.new(memory, 0, type)

    def deep_dup
      return self.class.allocate.fresh(@layout, @type, @type&.copy(@x)) unless @memory
      self.class.allocate.adopt(@memory.slice(0, @memory.size, @memory.align), @layout)
    end

    def replace(o)
      return fresh(@layout, *o.folded) if @memory.nil? && o.folded
      return lay_into(memory, 0, o) if memory.laid_over
      @memory.clear(0, @memory.size)
      o.memory.slots.each { |k, s| @memory.slots[k] = s }
      self
    end

    # mem::swap keeps the old one while the new one moves in.
    def dup
      return self.class.allocate.fresh(@layout, @type, @type&.in_place? ? @x.dup : @x) unless @memory
      mem = Mem.new(@memory.size, @memory.align)
      @memory.slots.each { |k, (type, cell)| mem.slots[k] = [type, Cell.new(type.in_place? ? cell.v.dup : cell.v)] }
      self.class.allocate.adopt(mem, @layout)
    end

    # `memory` belongs to something that has its own type: what was written into `o` goes there.
    def lay_into(memory, at, o) = (o.memory.slots.to_a.each { |k, (type, cell)| memory.store(at + k, type, cell.v) }; self)
    def respond_to_missing?(*) = false
  end

  class Union < Struct
    include Raw
    def self.define_fields(names, positional) = (@field_names, @positional = names, positional)
    def self.make(layout, type, x)
      return allocate.fresh(layout, type, x) if type.size != 0
      allocate.fresh(layout).tap { |u| u.store(type, x) }
    end
    def deconstruct_keys(names) = names.to_h { |n| [n, load(@layout.fields[n])] }
  end

  class MaybeUninit
    include Raw
    def self.uninit(layout) = allocate.fresh(layout)
    def self.of(layout, type, x) = uninit(layout).tap { |u| u.store(type, x) }
    def self.zeroed(layout) = uninit(layout).tap { |u| layout.size.times { |i| u.memory.slots[i] = [T::U8, Cell.new(0)] } }
    def write(type, x) = at(type).tap { |p| p.v = x }
    def fill_in(type, x) = write(type, x).v
    def fmt_debug(f) = f.write_str(@layout.name == "MaybeUninit<?>" ? raise(Unsupported, "Flame Fusion does not know what rustc calls the type in this MaybeUninit") : @layout.name)
  end

  # In a variable that something was moved out of: where that was, if anybody can tell.
  class Vacated
    attr_reader :place
    def initialize(place) = (@place = place)
  end

  # A `&mut Vec<MaybeUninit<T>>` as a `&mut Vec<T>`: what changes in it changes in the list it stands for, too.
  class ListAs < Array
    def self.over(base, from, to) = new.see(base, from, to)

    def see(base, from, to)
      @base, @from, @to = base, from, to
      @old = {}.compare_by_identity
      base.each do |x|
        y = Rust.item_as(x, from, to)
        @old[y] = x if to.in_place? || y.equal?(x)
        Array.instance_method(:push).bind_call(self, y)
      end
      self
    end

    def allot(...) = (@base.allot(...); self)
    def caps = @base.caps
    def original(y) = @old[y] || Rust.item_as(y, @to, @from).tap { |x| @old[y] = x if @to.in_place? }
    def <<(y) = (@base << original(y); super)
    def push(*all) = (@base.push(*all.map { |y| original(y) }); super)
    def pop(...) = (@base.pop(...); super)

    def []=(*where, y)
      super
      where.size == 1 && where[0].is_a?(Integer) ? @base[where[0]] = original(y) : @base.replace(map { |x| original(x) })
    end

    %i[append prepend shift unshift insert concat replace clear delete delete_at delete_if reject! select! filter! keep_if slice!
       map! collect! sort! sort_by! uniq! reverse! rotate! shuffle! fill compact!].each do |name|
      define_method(name) do |*args, &f|
        super(*args, &f)
      ensure
        @base.replace(map { |y| original(y) })
      end
    end
  end

  class Iter
    # What is left, as part of what it came from.
    def rest_slice = into_slice
  end

  class ArrayIter
    def rest_slice = @list || @a.is_a?(Slice) || @a.instance_of?(Array) ? (@list || @a).slice_mut(@i...@j) : super
  end

  class CharsIter
    attr_accessor :text # what these are the characters of, where somebody might ask for the rest
    def start = @a[0...@i].sum { |c| c.name.bytesize }
  end

  # ---- pointers ----

  # A raw pointer, and any reference whose identity somebody might ask about. `mem` is nil for null
  # and for addresses that lead nowhere; `at` is then the address itself. `extra` is the length of
  # a slice, or how to turn what is there into a trait object.
  class Ptr
    include Cellular
    include Comparable
    attr_reader :mem, :at, :type, :extra

    def initialize(mem, at, type, extra = nil) = (@mem, @at, @type, @extra = mem, at, type, extra)

    # The pointer to what a reference stands for.
    def self.of(x, type)
      case x
      when Place then x.raw.then { |p| p.type.is_a?(HandleType) && p.type.boxes?(type) ? Rust.box_ptr(p, type) : p.cast(type) }
      when Ptr then x.cast(type)
      when HeldAt, Through
        p = x.raw
        n = p.type.count if type.tail && !type.is_a?(SliceType) && p.type.is_a?(StructType)
        n ? new(p.mem, p.at, type, n) : p.cast(type)
      when Mem::Element, IndexRef
        obj, key = x.instance_variable_get(:@obj), x.instance_variable_get(:@key)
        return new(Mem.buffer(obj, type), Mem::Buffer.place(obj, key, type.size) * type.size, type) if obj.is_a?(Array) && !obj.is_a?(Tuple)
        new(Mem.at_key(obj, key) { Mem.new(nil, type.align, obj).tap { |m| m.slots[0] = [type, x] } }, 0, type)
      when FieldRef
        obj, ivar = x.instance_variable_get(:@obj), x.instance_variable_get(:@ivar)
        return new(Mem.of_rc(obj).tap { |m| m.slots[0] ||= [type, x] }, 0, type) if obj.is_a?(Rc)
        Mem.into_enums ||= obj.is_a?(Enum)
        mem = Mem.of(obj, :"@Mem_#{ivar[1..]}") { Mem.new(nil, type.align, obj).tap { |m| m.slots[0] = [type, x] } }
        # What a variant or a struct holds is part of it, and that may know where it is.
        if mem.home.nil? && obj.is_a?(Value) && (whole = obj.instance_variable_get(:@Mem)) && whole.owner.equal?(obj) && [EnumType, StructType].include?(whole.slots[0]&.first.class)
          at, = whole.slots[0][0].parts(obj).find { |_, _, k| k == ivar }
          mem.home = [whole, at] if at
        end
        new(mem, 0, type)
      when Guard then itself?(x, type) ? new(Mem.root(x, type, Cell.new(x)), 0, type) : of(x.cell, type)
      when AtomicView then of(x.instance_variable_get(:@cell), type)
      when CellView then of(x.instance_variable_get(:@place), type)
      when Mutex, RwLock then itself?(x, type) ? new(Mem.root(x, type, Cell.new(x)), 0, type) : of(x.inside, type)
      # `&UnsafeCell<[i32]>`: a pointer to what is inside needs the length, and the list keeps its place.
      when ->(c) { type.is_a?(SliceType) && c.is_a?(Cellular) && c.v.is_a?(Array) } then of(x.v, type)
      when Slice
        base, at, size = x.window
        return new(base.mem, base.at + at * base.type.size, type, size).narrow if base.is_a?(Ptr)
        list(base.is_a?(StrBytes) ? base.text : base, type, at, size)
      when Dyn
        inner = T::BEHIND[x.tag]
        p = inner ? of(inner.in_place? ? x.v : x.cell, inner) : of(x.cell, type)
        new(p.mem, p.at, type, Unsize.new(inner || type, ->(_) { x }, ->(y) { x.again(y) }))
      else
        # Better than writing to where nobody will look, see `blank`.
        raise Unsupported, "a reference to a `#{type.name}` that has not been written yet" if x.nil? && type.is_a?(OpaqueType) && type.in_place? && type.size != 0
        return type.pointer_to(x) if type.tail
        return list(x, type, 0, x.is_a?(::String) ? x.bytesize : x.size) if type.is_a?(SliceType) && (x.is_a?(Array) || x.is_a?(::String))
        return new(Mem.inside(x) { Mem.new(nil, type.align, x).tap { |m| m.slots[0] = [type, x] } }, 0, type) if (x.is_a?(Cell) || x.is_a?(Ref)) && !(type.is_a?(WrapType) && type.wraps?(x)) && !itself?(x, type)
        return new(Mem.buffer(x, type.item), 0, type) if type.is_a?(ArrayType) && x.is_a?(Array)
        return new(Mem.root(x, type, Cell.new(x)), 0, type) if type.in_place? && IMMEDIATE.none? { |c| c === x }
        # Only the value is left of this reference.
        new(Mem.alloc(type.sized? ? type.size : nil, type.align, type => x).tap { |m| m.home = :lost }, 0, type)
      end
    end

    # Is this RefCell, lock or guard what the type says, and not just where something of that type is, like the RefCell in another one?
    # Both are asked what is in what: a `Mutex<RefMut<i32>>` is `["Mutex", "Guard"]`.
    def self.itself?(x, type)
      type.is_a?(OpaqueType) && (names = type.layers).any? && layers(x) == names
    end

    def self.layers(x)
      names = []
      while x.is_a?(Cellular)
        kind = x.class.name.delete_prefix("Rust::")
        names << kind if OpaqueType::HOLDERS.include?(kind)
        break unless OpaqueType::OPEN.include?(kind)
        x = x.v
      end
      names
    end

    # What C passes to a main.
    def self.args(type, list) = items(list.map { |s| items([*s.bytes, 0], T::U8).cast(type.to) } << null(type.to), type)

    # A field of something that is sized only for those who made it. Maybe they left word.
    def self.part(x, key, type)
      name = IVARS[key]
      known = x.instance_variable_get(:@Mem)&.slots&.[](0)&.first
      at, = known.parts(x).find { |_, _, k| k == name } if known.is_a?(StructType)
      return of(x, known).field(at, type) if at
      v = x.instance_variable_get(name)
      of(IMMEDIATE.any? { |c| c === v } || !type.in_place? ? x.ref_at(key) : v, type)
    end

    IMMEDIATE = [::Integer, ::Float, ::Symbol, true, false, nil].freeze

    def self.list(x, type, at, size)
      item = type.item
      return in_text(x, type).then { |p| new(p.mem, p.at + at, type, size) } if x.is_a?(StrMut)
      return Mem.string(x).then { |m| m.home.is_a?(Array) ? m.outermost(at) : [m, at] }.then { |m, i| new(m, i, type, size) } if x.is_a?(::String)
      new(Mem.buffer(x, item), Mem::Buffer.place(x, at, item.size) * item.size, type, size)
    end

    # A `&mut str` is a copy that knows where it is from.
    def self.in_text(x, type)
      base, at = x.window
      items(base, T::U8).then { |p| new(p.mem, p.at + at, type) }
    end

    def self.items(x, type)
      return in_text(x, type) if x.is_a?(StrMut)
      if x.is_a?(Slice)
        base, at, = x.window
        return new(Mem.buffer(base, type), at * type.size, type) if base.instance_of?(::Array) && !(base.respond_to?(:ring?) && base.ring?)
      end
      return of(x, T.slice("", type)).cast(type) if x.is_a?(Slice)
      mem = x.is_a?(::String) ? Mem.string(x) : Mem.buffer(x, type)
      # (Once it has room for something, that will be elsewhere.)
      x.empty? && type.sized? && type.size > 0 && mem.home.nil? && mem.vacant? ? dangling(type) : new(mem, 0, type)
    end

    def self.local(type, get, set) = new(Mem.new(type.sized? ? type.size : nil, type.align, get, Slots.one([type, Ref.new(get, set)])), 0, type)
    # What `&5` points at, which is one place for all of them that ask.
    def self.constant(type, x)
      return temp(type, x) unless x.is_a?(::Integer) || x.is_a?(::Float) || x.is_a?(::Symbol) || x == true || x == false
      (CONSTANTS[type] ||= {})[x] ||= temp(type, x)
    end

    CONSTANTS = {}.compare_by_identity

    def self.temp(type, x) = type.in_place? ? of(x, type) : new(Mem.alloc(type.sized? ? type.size : nil, type.align, type => x), 0, type)
    def self.code(f, type) = new(Mem.of_code(f), 0, type)
    def self.null(type) = new(nil, 0, type)
    def self.dangling(type) = new(nil, type.align, type)
    def self.at(addr, type)
      addr %= 1 << 64 # `-1 as *const u8`
      mem, at = Mem.at(addr)
      return new(mem, at, type) if mem
      new(defined?(Foreigner) && Foreigner.met?(addr) ? FOREIGN : nil, addr, type)
    end

    GLOBALS = {}
    def self.global(name, type, get, set) = GLOBALS[name] ||= local(type, get, set)

    def address? = true
    def narrow = @type.is_a?(SliceType) ? self : Ptr.new(@mem, @at, @type)
    def deep_dup = self
    def cell = Place.new(@mem, @at, @type, @extra)
    def wide? = @type.is_a?(SliceType)
    def nowhere! = raise(Unsupported, @at == 0 ? "null pointer dereference" : "dangling pointer dereference")

    def unsized? = wide? || @type.tail && @extra.is_a?(Integer)

    def v
      if @mem
        at = @at
        if (list = @mem.numbers(@type))
          n = @type.size
          at = at % n == 0 ? at / n : -1 if n > 1
          x = list.is_a?(::Array) ? (at < list.size ? list[at] : Mem.spare(list)&.[](at)) : list.getbyte(at) if at >= 0
          return x if x
        elsif !@extra && (slot = @mem.slots[at]) && @type.equal?(slot[0])
          return @mem.load(at, @type)
        elsif @type.instance_of?(ScalarType) && @type.size > 1 && at >= 0 && (list = @mem.numbers(T::U8)) # eight bytes at a time, as a usize
          x = @type.read_from(list, at)
          return x if x
        elsif @type.instance_of?(ScalarType) && (run = @mem.stretch_at(at, n = @type.size))
          at -= run[0]
          x = run[2].equal?(@type) ? (run[3].v[at / n] if at % n == 0) : (@type.read_from(run[3].v, at) if run[2].size == 1)
          return x if x
        end
      end
      return @mem.load(@at, @type) if @mem && !@extra && @type.equal?(@mem.slots[@at]&.first)
      return slice if wide?
      return @type.behind(self) if unsized?
      return @type.build(NOTHING, 0) if @mem.nil? && @type.sized? && @type.size == 0
      return elsewhere.v if @mem.nil?
      return @extra.call(@mem.load(@at, @extra.type)) if @extra.is_a?(Unsize)
      return elsewhere(true)&.v || Torn.new(@mem).load(@at, @type) if outside?
      @mem.load(@at, @type)
    end

    def outside?
      size = @type.sized? ? @type.size : 1
      return false if size == 0 || @at >= 0 && @at + size <= @mem.extent
      @at < 0 || @at + size > @mem.room
    end

    # A pointer that was a number once may go from one piece of memory to another.
    def elsewhere(torn = false)
      mem, at = @mem ? place : Mem.at(@at) || nowhere!
      mem, at = Mem.at(mem.addr + at) if at < 0 || at >= mem.extent
      if mem.nil? || at == mem.extent || mem.equal?(@mem) && at == @at
        return if torn && mem && at.between?(0, mem.extent - 1) && !@type.is_a?(ScalarType)
        raise Unsupported, "a pointer is used outside of the memory that it came from"
      end
      Ptr.new(mem, at, @type, @extra)
    end

    def v=(x)
      if @mem && (list = @mem.numbers(@type)) && list.is_a?(::Array)
        at, n = @at, @type.size
        at = at % n == 0 ? at / n : -1 if n > 1
        return at < list.size ? list[at] = x : Mem.spare!(list)[at] = x if at >= 0
      elsif @mem && !@extra && (slot = @mem.slots[@at]) && @type.equal?(slot[0])
        return @mem.store(@at, @type, x)
      elsif @mem && @type.instance_of?(ScalarType) && (run = @mem.stretch_at(@at, @type.size)) && run[2].equal?(@type)
        at = @at - run[0]
        return run[3].v[at / @type.size] = x if at % @type.size == 0
      elsif (one = @type.sole) && (n = @type.number_in(x)) && (list, i = row(1, one)) && list.is_a?(::Array)
        return list[i] = n
      end
      return slice.replace(x) if wide?
      return if @mem.nil? && @type.size == 0
      return elsewhere.v = x if @mem.nil? || outside?
      @mem.store(@at, @type, x)
    end

    # Where in a list or a text of nothing but such numbers this and the next few are, if they are.
    def row(n, type = @type)
      return unless @mem && @at >= 0
      size = type.size
      if (list = @mem.numbers(type))
        from = @at
      elsif (run = @mem.stretch_at(@at, size * n)) && run[2].equal?(type)
        list, from = run[3].v, @at - run[0]
      end
      [list, from / size] if list && from % size == 0 && from / size + n <= (list.is_a?(::String) ? list.bytesize : list.size)
    end

    # `n` numbers from here on, as one of 64 or 128 bits. (A nil is one that has not been written.)
    def lanes(n, code)
      list, from = row(n)
      text = if list.is_a?(::String) then list.byteslice(from, n)
             elsif list && (xs = list.excerpt(from, n).compact).size == n then xs.pack(code)
             elsif !list && (xs, from, k, codes = other_row(n * @type.size)) && (xs = xs.excerpt(from, k).compact).size == k then xs.pack(codes)
             else Array.new(n) { |i| add(i).v }.pack(code)
             end
      low, high = text.unpack("Q<2")
      high ? low | high << 64 : low
    end

    def put_lanes(bits, n, code)
      list, from = row(n)
      size = n * @type.size
      text = (size == 8 ? [bits] : [bits & 0xffff_ffff_ffff_ffff, bits >> 64]).pack("Q<*")
      if list.instance_of?(::Array)
        list[from, n] = text.unpack(code)
      elsif !list && (xs, from, k, codes = other_row(size))
        xs[from, k] = text.unpack(codes)
      else
        text.unpack(code).each_with_index { |x, i| add(i).v = x }
      end
      nil
    end

    # So many bytes from here on, if this is a list of integers of another size: the list, where in it, how many, and
    # what `pack` calls them.
    def other_row(size)
      return unless @mem.instance_of?(Mem) && @at >= 0 && (item = @mem.whole_item) && @at % item.size == 0 && size % item.size == 0
      from, n, list = @at / item.size, size / item.size, @mem.numbers(item)
      [list, from, n, item.codes] if list.instance_of?(::Array) && from + n <= list.size
    end

    # The same, to be changed through what this returns.
    def live
      return text_mut if wide? && @type.str?
      return v if unsized? || @mem.nil? || @extra
      return elsewhere(true)&.live || Torn.new(@mem).load(@at, @type) if @type.sized? && outside?
      x = @mem.load(@at, @type, true)
      return x unless x.nil? && @type.is_a?(RawType)
      # `(*p).write(x)` where a Vec has room, but nothing yet: a MaybeUninit is there all the same.
      @mem.store(@at, @type, @type.wrap(Mem.new(@type.size, @type.align)))
      @mem.load(@at, @type, true)
    end

    # A `&mut str`: what is written into it has to get to where this points.
    def text_mut
      list = @mem&.slots&.[](0)&.then { |type, cell| cell.v if type.is_a?(Mem::Buffer) }
      return list if @at == 0 && list.is_a?(::String) && @extra == list.bytesize && Rust.full?(list)
      StrMut.over(list.is_a?(::String) ? list : cast(T.slice("", T::U8)).v, list.is_a?(::String) ? @at : 0, @extra)
    end

    def taken
      return slice(true) if wide?
      return Ptr.own_tail(v, @type) if @type.tail
      unsized? || @mem.nil? || @extra ? v : @mem.take(@at, @type)
    end

    # What a box has at the end of a struct is the list itself as well.
    def self.own_tail(x, type)
      _, last, key = type.fields.last
      tail = x.instance_variable_get(key)
      own_tail(tail, last) if last.is_a?(StructType)
      list, at, size = tail.window if tail.is_a?(Slice)
      x.instance_variable_set(key, list) if list.is_a?(Array) && at == 0 && size == list.size
      x
    end

    # The slice this points at: the very object if it is all of one and will stay as long as it is.
    # For a new owner it always is: a box has no room for more.
    def slice(owned = false)
      item = @type.item
      if @mem && (type, cell = @mem.slots[0]) && type.is_a?(Mem::Buffer) && type.item.same?(item)
        list = cell.v
        return list if @at == 0 && @extra == (list.is_a?(::String) ? list.bytesize : list.size) && @type.str? == list.is_a?(::String) && (owned || Rust.full?(list))
        return Rust.place_text(list, list.byteslice(@at, @extra).force_encoding("UTF-8"), @at) if @type.str? && list.is_a?(::String)
        if list.is_a?(Array) && !@type.str? && item.size > 0 && @at % item.size == 0
          at = Mem::Buffer.place(list, @at / item.size, item.size, true)
          # What is written beyond the end of a Vec only the pointer knows how to find.
          return Slice.new(list, at, @extra) if at + @extra <= list.size
        end
      end
      if @type.str?
        text = (0...@extra).map { |i| (self.cast(T::U8) + i).v }.pack("C*").force_encoding("UTF-8")
        Mem.string(text).home = [@mem, @at] if @mem
        return text
      end
      if @extra >= 16 && @mem.instance_of?(Mem) && item.instance_of?(ScalarType) && !@mem.laid_over
        # What `copy_numbers` left somewhere in a piece of memory.
        base, type, cell = @mem.covering(@at, @extra * item.size)
        return Slice.new(cell.v, (@at - base) / item.size, @extra) if type.instance_of?(ArrayType) && type.item.equal?(item) && (@at - base) % item.size == 0 && cell.v.instance_of?(::Array)
      end
      Slice.new(cast(item), 0, @extra)
    end

    # What Slice needs from whatever it is a window on.
    def [](i) = add(i).v

    def []=(i, x)
      add(i).v = x
    end
    def ref_at(i) = add(i).cell
    def slice_at(range) = range.exclude_end? && numbers_at(range.begin, range.end - range.begin) || range.map { |i| self[i] }

    # `n` numbers, that many items from here on, if they are in one list, be it as numbers of another size, and all have been written.
    def numbers_at(from, n)
      return unless n > 1 && @type.instance_of?(ScalarType)
      start = from == 0 ? self : Ptr.new(@mem, @at + from * @type.size, @type)
      list, k = start.row(n)
      return list.is_a?(::String) ? list.byteslice(k, n).bytes : (xs = list.excerpt(k, n)).include?(nil) ? nil : xs if list
      list, k, size, codes = start.other_row(n * @type.size) if @type.whole
      list && !(xs = list.excerpt(k, size)).include?(nil) ? @type.unpacked(xs.pack(codes)) : nil
    end

    def cast(type)
      return self if type.equal?(@type)
      @type.met(v) if type.is_a?(OpaqueType) && type.sized? && type.size == 0 && @type.sized? && @type.size == 0 && @mem&.find(@at, @type)&.last
      # From the first field of a struct back to all of it: that is in the memory which this one is a part of.
      return Ptr.list(v, type, 0, v.bytesize) if type.is_a?(SliceType) && @type.name == "String" # `s.as_mut_str()` is the String here
      home = @mem&.home
      return Ptr.new(home[0], home[1] + @at, @type, @extra).cast(type) if home.is_a?(Array) && type.sized? && (@at < 0 || @at + type.size > @mem.extent)
      Ptr.new(@mem, @at, type, type.is_a?(SliceType) || type.is_a?(DynType) || type.tail ? @extra : nil)
    end

    def aligned(type) = addr % type.align == 0 ? Some[cast(type)] : None

    def unsize(type, from, &wrap) = Ptr.new(@mem, @at, type, Unsize.new(from, wrap))
    # `again`: how to make another object like that one, if `wrap` always gives the same.
    Unsize = ::Struct.new(:type, :wrap, :again) do
      def call(x) = wrap.call(x)
      def reusable = again ? Unsize.new(type, again) : self
    end

    # The other half of a pointer to a slice or an object, as a number.
    def second = @extra.is_a?(Unsize) ? Ptr.new(Mem.of_vtable(@type, @extra), 0, T::Unit).addr : @extra || 0

    def unit = wide? ? @type.item.size : @type.size
    def move(n) = Ptr.new(@mem, @at + n, @type, @extra)
    def add(n) = Ptr.new(@mem, @at + n * (@extra ? unit : @type.size), @type, @extra)
    def sub(n) = move(-n * unit)
    alias offset add
    alias byte_add move
    def byte_sub(n) = move(-n)
    # Once around the address space is no distance at all: tagged pointers come back that way.
    def wrapping(n) = Ptr.new(@mem, @mem ? (@at + n + 2**63) % 2**64 - 2**63 : (@at + n) % 2**64, @type, @extra)
    def wrapping_add(n) = wrapping(n * unit)
    def wrapping_sub(n) = wrapping(-n * unit)
    def +(n) = add(n)

    # The object here, which from now on knows that this is where it is.
    def linked
      x = v
      Ptr.of(x, @type)
      settle
      Ptr.link_parts(@mem, @at, @type, x) if @mem
      x
    end

    # The same where that may be memory of another type: then what one gets has its place anyway, or is a copy.
    def linked_here = settled_as(v)
    def linked_live = settled_as(live)
    def settled_as(x)
      @mem&.link(x, [@mem, @at], @type) if @type.in_place? && @type.sized? && !x.is_a?(Through) && !x.is_a?(Slice) && @mem.find(@at, @type)&.last
      x
    end

    # What is in it is somewhere, too: a pattern hands that out without a word.
    def self.link_parts(mem, at, type, x)
      return unless type.is_a?(StructType) || type.is_a?(EnumType)
      type.parts(x).each do |off, inner, key|
        next unless inner.in_place? && (y = x.instance_variable_get(key))
        mem.link(y, [mem, at + off], inner)
        link_parts(mem, at + off, inner, y)
      end
    end

    # An item of the array this points at.
    def item(i, type)
      raise Panic, "index out of bounds: the len is #{@type.count} but the index is #{i}" if i >= @type.count
      field(i * type.size, type)
    end

    # A field of what this points at.
    def field(off, type) = Ptr.new(@mem, @at + off, type)
    def last_field(off, key, type) = @extra.is_a?(Integer) ? Ptr.new(@mem, @at + off, type, @extra) : Ptr.of(v.instance_variable_get(IVARS[key]), type)
    # A field of a struct that ends in a trait object, which is what is there.
    def open_field(key, type)
      name = IVARS[key]
      whole = v
      at, real, = @extra.type.parts(whole).find { |_, _, k| k == name }
      type.sized? ? field(at, type) : Ptr.new(@mem, @at + at, type, Unsize.new(real, ->(_) { whole.instance_variable_get(name) }))
    end
    # Where something is that takes no room does not say which of several it is.
    def empty_field(off, key, type) = Ptr.of(v.ref_at(key), type).tap { |p| p.mem.home ||= [@mem, @at + off] if @mem }

    def is_null = @mem.nil? && @at == 0
    def lost? = @mem && @mem.home == :lost
    def place = lost? ? raise(Unsupported, "Flame Fusion lost track of where this reference points") : @mem.outermost(@at)

    # Lets the objects on the way learn what they are part of.
    def settle
      lost? && place
      return if @mem.nil? || @mem.numbers(@type) # there is nothing on the way to one of many numbers
      return if !@mem.slots.any? || !@type.sized? || wide?
      _, _, _, exact = @mem.find(@at, @type)
      @mem.link(@mem.load(@at, @type), [@mem, @at], @type) if exact && @type.in_place?
    end

    def addr
      return @at if @mem.nil?
      settle
      mem, at = place
      return @type.align if at == 0 && mem.equal?(@mem) && @type.instance_of?(ArrayType) && @type.sized? && @type.size == 0
      size_behind if at > 0 && !wide?
      mem.addr + at
    end

    def same_place?(o)
      return addr == o.addr if @mem.nil? || o.mem.nil?
      return @at == o.at if @mem.equal?(o.mem)
      if @type.same?(o.type) && !@type.in_place? && (same = one_object?(o)) != nil
        return same
      end
      settle
      o.settle
      a, b = place, o.place
      a[0].equal?(b[0]) ? a[1] == b[1] : addr == o.addr
    end

    # References to values of enums that somebody has been given without their places: `list.iter().map(|(x, _)| x)`.
    # What has a text or a struct inside is never shared between copies, so one object is in one place. nil: cannot tell.
    def one_object?(o)
      return if [self, o].any? { |p| p.mem.nil? || p.outside? }
      x, y = v, o.v
      return unless x.is_a?(Enum) && y.is_a?(Enum)
      return lost? || o.lost? ? false : nil unless x.equal?(y)
      true if copied_whole?(x)
    end

    def copied_whole?(x)
      x.deconstruct.any? { |part| part.is_a?(::String) || part.is_a?(::Array) || part.is_a?(Struct) || part.is_a?(Enum) && copied_whole?(part) }
    end

    def ==(o) = o.is_a?(Ptr) && same_place?(o) && (wide? || @extra.is_a?(Integer) ? @extra == o.extra : !@extra || !o.extra || @extra.type.equal?(o.extra.type))
    alias eql? ==
    def equal?(o) = self == o
    def hash = addr.hash
    def <=>(o)
      return @at <=> o.at if @mem && @mem.equal?(o.mem) && !@extra && !o.extra
      [addr, second] <=> [o.addr, o.second]
    end
    %w[< <= > >=].each do |op|
      class_eval("def #{op}(o) = @mem && !@extra && @mem.equal?(o.mem) ? @at #{op} o.at : (self <=> o) #{op} 0", __FILE__, __LINE__)
    end
    def between(o) = @mem && @mem.equal?(o.mem) ? @at - o.at : addr - o.addr
    def offset_from(o) = between(o) / unit
    def fmt_debug(f) = f.opts[:refs] ? f.fmt(v, "?") : fmt_wide(f) || f.fmt(addr, "p")

    # A pointer that is more than an address says so.
    def fmt_wide(f)
      if @type.is_a?(DynType)
        more = Vtable.new(@extra.is_a?(Unsize) ? @extra.type : @type)
      elsif wide? || @type.tail && @extra.is_a?(Integer)
        more = @extra
      else
        return
      end
      f.debug_struct("Pointer").field("addr", Ptr.at(addr, T::U8)).field("metadata", more).finish
    end

    # Nobody can look inside. The number is the same for the same type.
    Vtable = ::Struct.new(:type) do
      def fmt_debug(f) = f.debug_tuple("DynMetadata").field(Ptr.new(nil, (1 << 32) + 8 * type.name.sum(24), T::U8)).finish
    end
    def to_s = "0x#{addr.to_s(16)}"

    # A bitwise copy of what is there.
    def read
      return v if @type.instance_of?(ScalarType) || wide?
      # (Not by way of `v`, which would have to be one and the same object from now on.)
      if (one = @type.sole) && (list, i = row(1, one)) && list.is_a?(::Array) && (x = list[i])
        return @type.fill { x }
      end
      @type.copy(v)
    end
    def write(x) = (self.v = x; nil)
    def swap(x, j = (one = true)) = one ? read.tap { self.v = x } : swap_elements(x, j)
    def swap_elements(i, j) = (a, b = self[i], self[j]; self[i], self[j] = b, a; nil)
    # As for copies, it does not matter if what is there is of another type.
    def swap_with(o)
      return @type.enums? ? Mem.staying(@type, :inside, 2, self, o) { exchange(o) } : exchange(o) if @type.size == 0 || wide? || typed? && o.typed?
      a, b = [self, o].map { |p| p.mem.pieces(p.at, @type.size) }
      put_pieces(b, @type.size)
      o.put_pieces(a, @type.size)
    end

    def exchange(o) = (a, b = read, o.read; self.v = b; o.v = a; nil)
    def typed? = @mem && (@mem.numbers(@type) && @at % @type.size == 0 || @mem.find(@at, @type)&.last)
    def ptr_mut = is_null ? None : Some[v]
    def ptr_mut_ref = is_null ? None : Some[cell]
    def slice_of(n, type)
      raise Unsupported, "#{n} items of memory that is not Ruby's would have to be copied" if n > 1 << 28 && @mem.is_a?(Foreign) && type.size > 0
      Ptr.new(@mem, @at, type, n)
    end

    # A struct around the slice here: Ruby needs an object for it, which has the slice's address.
    def wrapped(klass, field, type)
      Ptr.of(klass.allocate.tap { |x| x.instance_variable_set(field, v) }, type).tap { |p| p.mem.home = [@mem, @at] if @mem && !p.mem.equal?(@mem) }
    end

    def unwrapped(field, type) = Ptr.of(v.instance_variable_get(field), type)
    def len = @extra
    def replace(x) = (self.v = x; self)

    def copy_from(src, n)
      @type.met(src.v) if n > 0 && @type.is_a?(OpaqueType) && @type.sized? && @type.size == 0 # there are no bytes to copy
      return if n >= 16 && copy_numbers(src, n)
      if @type.size == 1 && n > 1 && src.mem.instance_of?(Mem) && @mem.instance_of?(Mem) && (x = src.mem.lone(src.at, n))
        return put_pieces([x], n) # one number, a byte at a time as far as the program knows
      end
      return copy_pieces(src, n) if @type.size == 1 && n > 1 && src.mem && @mem && !src.mem.bytes_only?
      items = (0...n).map { |i| src.add(i).then { |p| @type.size == 0 || p.mem.nil? || p.typed? ? p.peek : p.mem.pieces(p.at, @type.size) } }
      items.each_with_index { |x, i| x[0].is_a?(Array) ? add(i).put_pieces(x, @type.size) : add(i).poke(*(x.empty? ? [nil, nil] : x)) }
      nil
    end

    # A stretch of plain numbers goes over in one piece. False if this is not one.
    def copy_numbers(src, n)
      return false unless @type.instance_of?(ScalarType) && src.type.equal?(@type) && @mem.instance_of?(Mem) && (some = src.stretch(n))
      if (list = @mem.numbers(@type))
        i, off = @at.divmod(@type.size)
        return false unless list.is_a?(::Array) && off == 0 && i >= 0
        inside = (list.size - i).clamp(0, n)
        list[i, inside] = inside < n ? some.first(inside) : some if inside > 0
        (inside...n).each { |k| Mem.spare!(list)[i + k] = some[k] } if inside < n
      elsif @mem.free?(@at, n * @type.size)
        @mem.clear(@at, n * @type.size)
        @mem.slots[@at] = [ArrayType.new("[#{@type.name}; #{n}]", @type, n), Cell.new(some)]
      else
        return false
      end
      true
    end

    def stretch(n)
      return unless @mem.instance_of?(Mem) && (list = @mem.numbers(@type))
      i, off = @at.divmod(@type.size)
      return if off != 0 || i < 0
      some = if list.is_a?(::String) then list.byteslice(i, n)&.bytes
             elsif i + n > list.size && (spare = Mem.spare(list)) then Array.new(n) { |k| i + k < list.size ? list[i + k] : spare[i + k] }
             else list.excerpt(i, n)
             end
      some if some && some.size == n && !some.include?(nil)
    end

    # So many bytes, whatever they are: `realloc` as a program writes it.
    def copy_pieces(src, n)
      put_pieces(src.mem.pieces(src.at, n), n)
    end

    def put_pieces(all, n)
      @mem.clear(@at, n) if @mem.free?(@at, n)
      all.each { |at, type, x| @mem.store(@at + at, type, x) }
      nil
    end

    # Copies whatever is there, even if it is nothing yet.
    def peek
      return [@type, @type.build(NOTHING, 0)] if @type.size == 0
      nowhere! if @mem.nil?
      _, t, _, exact = @mem.find(@at, @type)
      exact || t || @mem.bytes_written?(@at, @type.size) ? [@type, read] : [nil, nil]
    end

    def poke(type, x) = type ? cast(type).v = x : @mem.free?(@at, @type.size) && @mem.clear(@at, @type.size)

    def write_bytes(byte, n)
      size = n * unit
      return if size == 0
      return cast(T::U8).write_bytes(byte, n) if @type.is_a?(OpaqueType) && unit == 1 # a c_void
      # (Zeros are often what structs are made on top of, piece by piece.)
      if size >= 16 && byte != 0 && (@type.equal?(T::U8) || T::U8.equal?(@type.sole)) && @mem.instance_of?(Mem) && @mem.free?(@at, size)
        @mem.clear(@at, size)
        @mem.slots[@at] = [ArrayType.new("[u8; #{size}]", T::U8, size), Cell.new(Array.new(size, byte))]
        return
      end
      bytes = Bytes.new(Array.new(unit, byte))
      n.times { |i| add(i).v = @type.build(bytes, 0) }
      nil
    end

    def drop_in_place
      return drop_items(0) if @type.is_a?(SliceType) && !@type.str?
      Rust.drop(v)
      nil
    ensure
      @mem.slots.delete(@at) if @mem && @mem.owner.nil? && !wide? && @mem.slots[@at]&.first&.same?(@type)
    end

    # A panic in one of them does not keep the others from being dropped.
    def drop_items(i)
      while i < @extra
        i += 1
        cast(@type.item).add(i - 1).drop_in_place
      end
      nil
    ensure
      drop_items(i) if i < @extra
    end

    def size_behind = wide? ? @extra * @type.item.told_size : unsized? ? @type.told_with(@extra) : behind.told_size
    def align_behind = wide? ? @type.item.align : behind.align
    def behind = @extra.is_a?(Unsize) ? @extra.type : @extra.is_a?(::String) ? T::BEHIND.fetch(@extra) : @type.is_a?(DynType) ? @mem.slots[0][0] : @type

    # How many items further it is a multiple of n, which is a power of two.
    def align_offset(n)
      raise Panic, "align_offset: align is not a power-of-two" unless n.to_s(2).count("1") == 1
      left = -addr % n
      return 0 if left == 0
      step = unit.gcd(n)
      return 2**64 - 1 if left % step != 0
      m = n / step
      (left / step) * (unit / step).pow([m / 2 - 1, 0].max, m) % m
    end

    def map_addr = with_addr(yield(addr))
    def with_addr(a) = @mem ? move(a - addr) : Ptr.at(a, @type)

    # ---- handles ----

    # The Rc whose contents this points at.
    def owner
      nowhere! if @mem.nil?
      rc = @mem.rc || raise(Unsupported, "this pointer did not come from Rc::into_raw")
      return rc if !@extra.is_a?(Integer) || !wide? || !rc.v.is_a?(Array) || rc.v.size == @extra
      # Of what takes no room there can be any number.
      RcView.new(rc, @type.item.size == 0 ? Array.new(@extra) { rc.v[0] } : v)
    end

    def code = @mem&.code || raise(Unsupported, "this is not a pointer to a function")
  end

  # A reference that knows its place: a cell like any other, unlike the pointer it is made from.
  class Place < Ptr
    def address? = false
    def cell = self
    def raw = Ptr.new(@mem, @at, @type, @extra)
    def ==(other) = v == (other.is_a?(Cellular) ? other.v : other)
    alias eql? ==
    def hash = v.hash
    def <=>(other) = v <=> (other.is_a?(Cellular) ? other.v : other)
    %w[< <= > >=].each { |op| class_eval("def #{op}(o) = (self <=> o) #{op} 0", __FILE__, __LINE__) }
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.show(v, "?")
  end

  class Mem
    # The memory now belongs to this Vec.
    def adopt(list, type)
      @owner = list
      @size = nil
      (@slots = Slots.new)[0] = [Buffer.new(type), Cell.new(list)]
    end

    def bytes_written?(at, size) = @slots.any? { |k, (t, _)| k < at + size && k + t.size > at }
  end

  class Weak
    def self.at(p) = new(p.mem && p.owner)
    def pointer(type) = @rc ? Rust.rc_ptr(@rc, type) : Ptr.new(nil, 2**64 - 1, type)
  end

  # What is in an Rc of a trait object is in there for everybody who has it.
  class RcView
    attr_reader :place
    def initialize(box, v)
      @box, @v = box, v
      @place = FieldRef.new(box, :@v)
      @place = @place.v.cell while !@place.v.equal?(v) && @place.v.is_a?(Dyn)
      @place = Cell.new(v) unless @place.v.equal?(v)
    end

    def v = @place.v
    def v=(x)
      @place.v = x
    end
  end

  class Slice
    def iter = ArrayIter.new(self)
    # An object in here that is about to change.
    def live_at(i)
      return fetch(i) unless i < @size && (@base.is_a?(Ptr) || @base.is_a?(Slice))
      @base.is_a?(Ptr) ? @base.add(@at + i).live : @base.live_at(@at + i)
    end

    # The same where nobody says whether it is, if it is no more trouble than a copy.
    def lent_at(i) = @base.is_a?(Ptr) && (type = @base.type).in_place? && type.plain? ? live_at(i) : self[i]
    def at_unchecked(i) = lent_at(i)
    def deconstruct = @base.is_a?(Ptr) ? Array.new(@size) { |i| lent_at(i) } : to_a
    def get_mut(i) = i.is_a?(::Integer) ? (i < @size ? Some[live_at(i)] : None) : method_missing(:get_mut, i)
    def first_mut = get_mut(0)
    def last_mut = @size == 0 ? None : get_mut(@size - 1)
    def split_first_mut = @size == 0 ? None : Some[Tuple[live_at(0), slice_mut(1..)]]
    def split_last_mut = @size == 0 ? None : Some[Tuple[live_at(@size - 1), slice_mut(0...@size - 1)]]
    # Objects that a pointer leads to have to be the very ones that are there.
    def iter_mut
      return ArrayIter.new(to_a).over(self) unless @base.is_a?(Ptr) && @base.type.in_place?
      ArrayIter.new(Array.new(@size) { |i| @base.add(@at + i).live }).over(self)
    end

    def window = @base.is_a?(Slice) ? @base.window.then { |b, at, _| [b, at + @at, @size] } : [@base, @at, @size]
  end

  # ---- C ----

  # Memory that C gave us. Offsets are its real addresses.
  class Foreign < Mem
    def initialize = super(nil, 1, self)
    def addr = 0
    def extent = Float::INFINITY
    def covering(_, _) = nil
    def over(_, _) = nil
    def bytes(at, size) = Fiddle::Pointer.new(at)[0, size].bytes
    def load(at, type, _ = false)
      x = type.build(self, at)
      x.instance_of?(Ptr) && x.mem.nil? && x.at >= 4096 ? Ptr.new(self, x.at, x.type, x.extra) : x # what is C's points to what is C's
    end

    def store(at, type, x)
      Fiddle::Pointer.new(at)[0, type.size] = type.bytes(x).pack("C*")
      nil
    end
    def clear(_, _) = nil
  end

  FOREIGN = Foreign.new

  # A variable that no library here has. A program that rustc could link never looks at where it is.
  class Missing < BasicObject
    def initialize(name) = @name = name
    def method_missing(*, **) = ::Kernel.raise(Unsupported, "there is no `#{@name}` in this process")
    def respond_to_missing?(*) = false
    [:==, :!=, :!, :equal?].each { |m| alias_method m, :method_missing }
  end

  # A C function that takes pointers. C cannot see into Ruby's objects, so for the length of the
  # call it gets a copy of the memory each pointer leads to, and what it changes is copied back.
  class Foreigner
    def initialize(f, args, ret) = (@f, @args, @ret = f, args, ret)

    def takes?(args, ret) = @args == args && @ret == ret

    # C writes what is left of its own output, and calls what it was given by `atexit`.
    def self.finish(code) = @used && Rust.ffi_function("exit", [:i32], :void, nil).call(code)
    def self.used = @used = true
    # Once C has been at work, an address that nothing here has may well be from there.
    def self.met?(addr) = @used && addr >= 4096 && addr < 1 << 47

    def call(*args)
      Foreigner.used
      lent, more = {}.compare_by_identity, nil
      # What says how large a buffer is, mostly a size_t. An int may be anything, so only small ones count, and only alone.
      sizes = args.zip(@args).select { |x, type| x.is_a?(::Integer) && x > 0 && %i[usize u64 i32 u32].include?(type) }.partition { |_, type| %i[usize u64].include?(type) }
      @sizes = (sizes[0].any? ? sizes[0] : sizes[1].select { |x, _| x < 1 << 20 }).map(&:first)
      args = args.zip(@args).map { |x, type| type == :ptr ? lend(x, lent) : type == :va_list ? (more = va_list(x, lent)) : type.start_with?("fn ") ? callback(x, type) : x }
      out = @f.call(*args)
      lent.each { |mem, (copy, before, room, at)| give_back(mem, copy, before, lent); fill_room(mem, copy, before.size, room, at + (out.is_a?(::Integer) ? out : 0)) if room }
      @ret == :ptr ? ours(out, lent) : out
    ensure
      lent&.each_value { |copy, _| Fiddle.free(copy.to_i) }
      more&.call_free
    end

    # What is left of a VaList, in the form that a C function has it in where all of it lies on the stack, 8 bytes each.
    def va_list(list, lent)
      bytes = list.rest.map { |x| x.is_a?(::Float) ? [x].pack("D") : [x.is_a?(::Integer) ? x : lend(x, lent)].pack("Q") }.join
      apple = RUBY_PLATFORM.match?(/^arm64.*darwin/)
      space = Fiddle::Pointer.malloc(32 + bytes.bytesize, Fiddle::RUBY_FREE)
      stack = space.to_i + (apple ? 0 : 32)
      # (On Linux and x86 it says how many registers have been used up as well.)
      head = apple ? "" : RUBY_PLATFORM.match?(/^(aarch64|arm64)/) ? [stack, 0, 0, 0, 0].pack("QQQll") : [48, 176, stack, 0].pack("LLQQ")
      space[0, 32] = head.ljust(32, "\0") unless apple
      space[stack - space.to_i, bytes.bytesize] = bytes unless bytes.empty?
      space
    end

    def lend(p, lent)
      p = Ptr.of(p, T::U8) unless p.is_a?(Ptr)
      return p.at if p.mem.nil? || p.mem.is_a?(Foreign)
      mem, at = p.place
      copy, = lent[mem] || begin
        bytes = mem.bytes(0, mem.used)
        room = room_in(mem, bytes.size)
        space = Fiddle::Pointer.new(Fiddle.malloc([bytes.size + room.to_s.bytesize, 1].max))
        space[0, bytes.size] = bytes.pack("C*") unless bytes.empty?
        space[bytes.size, room.bytesize] = room if room
        lent[mem] = [space, bytes, room, at]
      end
      point(mem, copy, bytes, lent) if bytes
      copy.to_i + at
    end

    # The pointers in there have to lead to something that C can see as well: an iovec, a list of strings.
    def point(mem, copy, bytes, lent)
      each_pointer(mem) do |at, type, x|
        p = x.nil? || type.size > 8 ? next : type.pointer(x)
        next if p.mem.nil? || p.mem.is_a?(Foreign) || at + 8 > bytes.size
        word = [lend(p, lent)].pack("Q")
        copy[at, 8] = word
        bytes[at, 8] = word.bytes
      rescue Unsupported
        next # what is there is nothing C could know
      end
    end

    def each_pointer(mem, &use) = mem.slots.to_a.each { |at, (type, cell)| pointers_in(type, cell, at, &use) if points?(type) }

    def points?(type)
      (@points ||= {}.compare_by_identity).fetch(type) do
        @points[type] = false # for a type that is part of itself
        @points[type] = case type
                        when HandleType then %i[ptr ref].include?(type.kind)
                        when Mem::Buffer, ArrayType then points?(type.item)
                        when StructType then type.parts(nil).any? { |_, t, _| points?(t) }
                        when RawType then true
                        else false
                        end
      end
    end

    def pointers_in(type, cell, at, &use)
      case type
      when HandleType then yield at, type, cell.v
      when Mem::Buffer then cell.v.size.times { |i| pointers_in(type.item, type.sub(cell.v, i), at + i * type.item.size, &use) }
      when RawType then cell.v.is_a?(Raw) && cell.v.memory.slots.to_a.each { |k, (t, c)| pointers_in(t, c, at + k, &use) if points?(t) }
      else type.parts(cell.v).each { |off, t, key| pointers_in(t, type.sub(cell.v, key), at + off, &use) if points?(t) }
      end
    end

    # What a Vec has beyond its length, which C may fill: what pointers have left there, and NOTHING_YET else. If nobody
    # has asked for capacities, there is as much as the numbers say that come with it.
    NOTHING_YET = "\xA5".b

    def room_in(mem, used)
      type, cell = mem.slots[0]
      return unless type.is_a?(Mem::Buffer) && (n = type.item.size) && n > 0 && !(list = cell.v).frozen?
      size = list.respond_to?(:caps) ? list.caps[Growth.kind(n)] * n - used : @sizes.reduce(1) { |a, b| a * b <= 1 << 24 ? a * b : [a, b].max }
      return if size <= 0 || !list.respond_to?(:caps) && @sizes.empty?
      raise Unsupported, "#{size} bytes for C to write to" if size > 1 << 28
      room = NOTHING_YET * (size.ceildiv(n) * n)
      Mem.spare(list)&.each { |i, x| room[i * n - used, n] = type.item.bytes(x).pack("C*") if i * n >= used && (i + 1) * n - used <= room.bytesize }
      room
    end

    # C has written up to the last byte that is another one now, or as far as its result says.
    def fill_room(mem, copy, used, room, till)
      now = copy[used, room.bytesize]
      return if now == room && till <= used
      last = room.bytesize - 1
      last -= 1 while last >= 0 && now.getbyte(last) == room.getbyte(last)
      type, cell = mem.slots[0]
      n = type.item.size
      spare = Mem.spare!(cell.v)
      [last + 1, till - used].max.clamp(0, room.bytesize).ceildiv(n).times { |i| spare[used / n + i] = type.item.build(Bytes.new(now[i * n, n].bytes), 0) }
    end

    def give_back(mem, copy, before, lent)
      return if before.empty?
      after = copy[0, before.size].bytes
      return if after == before
      # A pointer that C has left there leads into what it was given, as strtol's does, or to something of its own.
      each_pointer(mem) do |at, type, _|
        next if type.size > 8 || after[at, 8] == before[at, 8] || at + 8 > before.size
        p = ours(after[at, 8].pack("C*").unpack1("Q"), lent)
        mem.store(at, type, type.from(p))
        after[at, 8] = before[at, 8]
      end
      after.each_with_index { |b, i| mem.store(i, T::U8, b) if b != before[i] }
    end

    # C often returns one of the pointers it was given, moved along a bit.
    def ours(addr, lent)
      addr = addr.to_i
      lent.each { |mem, (copy, before)| return Ptr.new(mem, addr - copy.to_i, T::U8) if addr.between?(copy.to_i, copy.to_i + before.size) }
      addr == 0 ? Ptr.null(T::U8) : Ptr.new(FOREIGN, addr, T::U8)
    end

    def callback(f, type)
      return 0 if f.nil? || f.equal?(None)
      f = f.unwrap if f.is_a?(Option)
      *args, ret = type.to_s.split.drop(1).map(&:to_sym)
      (@kept ||= []) << Fiddle::Closure::BlockCaller.new(Rust.ffi_type(ret), args.map { |a| Rust.ffi_type(a) }) do |*given|
        f.call(*given.zip(args).map { |x, a| a == :ptr ? Ptr.new(FOREIGN, x.to_i, T::U8) : x })
      end
      @kept.last
    end
  end

  # A C function that takes or gives back structs themselves. Fiddle has no word for that, but libffi, which it is
  # made of, does: how to pass one, in which registers, is not the same on any two machines.
  class ByValue < Foreigner
    LEAVES = { "C" => 5, "c" => 6, "S<" => 7, "s<" => 8, "L<" => 9, "l<" => 10, "Q<" => 11, "q<" => 12, "e" => 2, "E" => 3 }.freeze

    def initialize(name, args, ret, own)
      raise Unsupported, "a struct for a C function with any number of arguments" if own
      Rust.load_fiddle
      lib = Fiddle.dlopen(nil)
      word = Fiddle::TYPE_VOIDP
      call = Fiddle::Function.new(lib["ffi_call"], [word] * 4, Fiddle::TYPE_VOID)
      super(defined?(LastError) ? LastError.watch(call) : call, args, ret)
      @kept = []
      @types = args.map { |t| told(t) }
      @cif, @to, given = room(256), lib[name], told(ret)
      way = RUBY_PLATFORM.match?(/x86_64/) ? 2 : 1 # FFI_DEFAULT_ABI
      prepare = Fiddle::Function.new(lib["ffi_prep_cif"], [word, Fiddle::TYPE_INT, -Fiddle::TYPE_INT, word, word], Fiddle::TYPE_INT)
      ok = prepare.call(@cif, way, args.size, given, words(@types)) == 0
      # (libffi has worked out the sizes by now, by C's rules.)
      [*args.zip(@types), [ret, given]].each { |t, at| ok &&= !t.is_a?(StructType) || Fiddle::Pointer.new(at)[0, 8].unpack1("Q") == t.size }
      raise Unsupported, "a struct for `#{name}` that C would lay out in another way" unless ok
    end

    def room(size) = Fiddle::Pointer.malloc([size, 8].max, Fiddle::RUBY_FREE).tap { |p| @kept << p }
    def words(list) = room(list.size * 8).tap { |p| p[0, list.size * 8] = list.pack("Q*") unless list.empty? }

    # An `ffi_type`: size, alignment, what it is, and the fields if it is a struct.
    def made(size, align, kind, fields = 0) = room(24).tap { |p| p[0, 24] = [size, align, kind, fields].pack("QSSx4Q") }.to_i

    def told(t)
      return made(1, 1, 0) if t == :void
      return made(t.size, t.align, 13, words([*leaves(t), 0]).to_i) if t.is_a?(StructType)
      code = code_of(t)
      code ? made(size = [0].pack(code).bytesize, size, LEAVES[code]) : made(8, 8, 14)
    end

    # What pack calls it; nil for a pointer.
    def code_of(t)
      return "e" if t == :f32 || t.is_a?(SingleType)
      return "E" if t == :f64
      return "C" if t == :bool || t.is_a?(BoolType)
      return { 1 => "C", 2 => "S<", 4 => "L<", 8 => "Q<" }[t.size] if t.is_a?(EnumType) && t.numbered?
      return t.codes.chomp("*") if t.is_a?(ScalarType)
      return if t.is_a?(HandleType) && t.size == 8 || t == :ptr
      number = t.to_s.match(/\A([iu])(8|16|32|64|size)\z/) or raise Unsupported, "a `#{t.is_a?(Type) ? t.name : t}` for a C function"
      code = { "8" => "C", "16" => "S<", "32" => "L<" }.fetch(number[2], "Q<")
      number[1] == "i" ? code.downcase : code
    end

    def leaves(t)
      case t
      when StructType then t.parts(nil).sort_by(&:first).flat_map { |_, type, _| type.size == 0 ? [] : [type.is_a?(StructType) ? told(type) : leaves(type)].flatten }
      when ArrayType then leaves(t.item) * t.count
      else [told(t)]
      end
    end

    def call(*args)
      Foreigner.used
      lent, @sizes = {}.compare_by_identity, []
      given = args.zip(@args).map { |x, t| bytes(x, t, lent) }
      size = @ret.is_a?(StructType) ? @ret.size : 8
      out = Fiddle::Pointer.malloc([size, 8].max, Fiddle::RUBY_FREE)
      @f.call(@cif, @to, out, given.map { |s| Fiddle::Pointer[s] }.map(&:to_i).pack("Q*"))
      lent.each { |mem, (copy, before)| give_back(mem, copy, before, lent) }
      return if @ret == :void
      return FOREIGN.load(out.to_i, @ret) if @ret.is_a?(Type)
      return ours(out[0, 8].unpack1("Q"), lent) if @ret == :ptr
      x = out[0, 8].unpack1(code_of(@ret))
      @ret == :bool ? x != 0 : @ret == :f32 ? F32.new(x) : x
    ensure
      lent&.each_value { |copy, _| Fiddle.free(copy.to_i) }
    end

    def bytes(x, t, lent)
      case t
      when StructType, ArrayType
        t.parts(x).each_with_object("\0".b * t.size) { |(at, type, key), all| all[at, type.size] = bytes(t.sub(x, key).v, type, lent) if type.size > 0 }
      when Type
        return [x.is_a?(Ptr) ? lend(x, lent) : 0].pack("Q") if t.is_a?(HandleType) && (x.nil? || t.kind == :ptr)
        raise Unsupported, "a `#{t.name}` in a struct for a C function" if t.is_a?(HandleType)
        t.bytes(x).pack("C*")
      else
        code = code_of(t)
        [code.nil? ? lend(x, lent) : t == :bool ? (x ? 1 : 0) : x.is_a?(F32) ? x.to_f : x].pack(code || "Q").ljust(8, "\0")
      end
    end
  end

  # C's own functions for memory. What `malloc` gives a program is memory like any other here, so that references can lead
  # into it; what C itself has allocated is freed by C.
  module CHeap
    module_function

    def real(name, args, ret, *given) = Rust.ffi(name, args, ret).call(*given)
    def foreign?(p) = p.mem.is_a?(Foreign)

    def malloc(n)
      return full if n >= 1 << 46
      Ptr.new(Mem.new(n == 0 ? 1 : n, 16), 0, T::U8)
    end

    def full
      LastError.cell.v = Errno::ENOMEM::Errno if defined?(LastError)
      Ptr.null(T::U8)
    end

    def calloc(n, each)
      malloc(n * each).tap { |p| p.mem&.then { |m| (n * each).times { |i| m.slots[i] = [T::U8, Cell.new(0)] } } }
    end

    def aligned_alloc(align, n)
      return Ptr.null(T::U8) if align & (align - 1) != 0 || align == 0
      malloc(n).then { |p| p.mem && align > 16 ? Ptr.new(Mem.new(n == 0 ? 1 : n, align), 0, T::U8) : p }
    end

    def posix_memalign(out, align, n)
      return Errno::EINVAL::Errno if align & (align - 1) != 0 || align < 8
      p = aligned_alloc(align, n)
      return Errno::ENOMEM::Errno if p.mem.nil?
      out.v = p.cast(out.type.to)
      0
    end

    def realloc(p, n)
      return malloc(n) if p.mem.nil? && p.at == 0
      return real("realloc", %i[ptr usize], :ptr, p, n) if foreign?(p)
      return free(p).then { malloc(0) } if n == 0
      return full if n >= 1 << 46
      Rust.realloc(p, n)
    end

    def free(p)
      return real("free", %i[ptr], :void, p) if foreign?(p)
      Rust.dealloc(p)
    end

    def memmove(to, from, n)
      return real("memmove", %i[ptr ptr usize], :ptr, to, from, n) if foreign?(to) || foreign?(from)
      to.cast(T::U8).copy_from(from.cast(T::U8), n)
      to
    end
    alias memcpy memmove
    module_function :memcpy

    def memset(to, byte, n)
      return real("memset", %i[ptr i32 usize], :ptr, to, byte, n) if foreign?(to)
      to.cast(T::U8).write_bytes(byte & 255, n)
      to
    end

    def memcmp(a, b, n)
      return 0 if n == 0
      real("memcmp", %i[ptr ptr usize], :i32, a, b, n)
    end
  end

  # What C runs when a thread ends. Its own would run in there when Ruby no longer can.
  module ThreadEnd
    module_function

    ROUNDS = 4 # PTHREAD_DESTRUCTOR_ITERATIONS
    KEYS = {} # numbers of keys, and what gets rid of a thread's value

    def values = own(:rust_specific) { {} }
    def first = own(:rust_at_end) { [] }
    def own(name) = Thread.current.thread_variable_get(name) || yield.tap { |x| Thread.current.thread_variable_set(name, x) }

    def pthread_key_create(key, drop)
      drop = drop.unwrap if drop.is_a?(Option) && drop.some?
      Pthread::LOCK.synchronize do
        n = @next = (@next || 260) + 1
        KEYS[n] = drop.respond_to?(:call) ? drop : nil
        key.cast(RUBY_PLATFORM.include?("darwin") ? T::U64 : T::U32).v = n
      end
      0
    end

    def pthread_key_delete(key) = KEYS.key?(key) ? (KEYS.delete(key); 0) : Errno::EINVAL::Errno
    def pthread_setspecific(key, p) = KEYS.key?(key) ? (values[key] = p; 0) : Errno::EINVAL::Errno
    def pthread_getspecific(key) = KEYS.key?(key) && values[key] || Ptr.null(T::U8)
    def tlv_atexit(f, p) = (first << [f, p]; nil)
    def cxa_thread_atexit_impl(f, p, _) = (first << [f, p]; 0)

    # The last one first, and with it what it has registered itself.
    def run_first
      while (f, p = first.pop)
        f.call(p)
      end
    end

    # The main thread has no such end.
    def finish
      ROUNDS.times do
        set = values.select { |k, p| KEYS[k] && !p.is_null }.sort_by(&:first)
        break if set.empty?
        ThreadHandle.current.nameless.adopt
        set.each do |k, _|
          p = values.delete(k) or next
          KEYS[k]&.call(p)
        end
        run_first
      end
    end
  end

  # Locks of C's. C itself only ever sees a copy of the memory they are in, and never the same one twice, so
  # Ruby's own stand in for them: one for each place that somebody has locked.
  class VaList
    def initialize(all, at = 0) = (@all, @at = all, at)
    def deep_dup = VaList.new(@all, @at)
    def rest = @all[@at..]

    def next_arg(type)
      raise Unsupported, "there are no more arguments" if @at >= @all.size
      x = @all[(@at += 1) - 1]
      x.is_a?(::Integer) && type.is_a?(ScalarType) ? type.build(Bytes.new([x].pack("Q<").bytes), 0) : x
    end
  end

  # A thread's own number has an address, and goes on having the same one.
  class LocalKey
    def place = slot&.then { |s| s[1] ||= Cell.new(s[0]) }
    def with_placed = v && yield(place)
    def try_with_placed = (p = place) ? Ok[yield(p)] : Err[AccessError[]]
  end

  class Pthread
    def initialize(name) = @name = name
    def takes?(_, _) = true
    def call(*args) = public_send(@name, *args)

    def at(p, &make)
      mem, at = p.place
      LOCK.synchronize { ((mem.kept ||= {})[at] ||= make&.call) }
    end

    def forget(p)
      mem, at = p.place
      LOCK.synchronize { mem.kept&.delete(at) }
      0
    end

    LOCK = ::Mutex.new
    BUSY = Errno::EBUSY::Errno
    LATE = Errno::ETIMEDOUT::Errno

    DARWIN = RUBY_PLATFORM.include?("darwin")

    # A mutex, with what its attributes make of a second `lock` by the same thread, and how often that has happened.
    Lock = ::Struct.new(:m, :kind, :more)
    def mutex(p) = at(p) { Lock.new(::Mutex.new, :normal, 0) }
    def condvar(p) = at(p) { [::ConditionVariable.new, Process::CLOCK_REALTIME] }

    def pthread_mutex_init(m, a)
      forget(m)
      return 0 if a.is_a?(Ptr) && a.is_null
      kind = Ptr.temp(T::I32, 0)
      Rust.ffi("pthread_mutexattr_gettype", %i[ptr ptr], :i32).call(a, kind)
      mutex(m).kind = (DARWIN ? { 1 => :checked, 2 => :again } : { 2 => :checked, 1 => :again }).fetch(kind.v, :normal)
      0
    end

    def pthread_mutex_destroy(m) = forget(m)

    def pthread_mutex_lock(m)
      l = mutex(m)
      return (l.m.lock; 0) unless l.m.owned?
      return Errno::EDEADLK::Errno if l.kind == :checked
      raise Unsupported, "a pthread_mutex_t that is locked twice by one thread is not supported" if l.kind == :normal
      l.more += 1
      0
    end

    def pthread_mutex_trylock(m)
      l = mutex(m)
      return l.m.try_lock ? 0 : BUSY unless l.m.owned?
      l.kind == :again ? (l.more += 1; 0) : BUSY
    end

    def pthread_mutex_unlock(m)
      l = mutex(m)
      return Errno::EPERM::Errno unless l.m.owned? || l.kind == :normal
      l.more > 0 ? l.more -= 1 : l.m.unlock
      0
    end

    def os_unfair_lock_lock(m) = pthread_mutex_lock(m) && nil
    def os_unfair_lock_trylock(m) = pthread_mutex_trylock(m) == 0
    def os_unfair_lock_unlock(m) = pthread_mutex_unlock(m) && nil
    def os_unfair_lock_assert_owner(m) = mutex(m).m.owned? ? nil : raise(Unsupported, "os_unfair_lock_assert_owner stops the process here")
    def os_unfair_lock_assert_not_owner(m) = mutex(m).m.owned? ? raise(Unsupported, "os_unfair_lock_assert_not_owner stops the process here") : nil

    # Who writes, and how many read. (A thread that reads twice counts twice.)
    Shared = ::Struct.new(:m, :free, :writer, :readers)
    def rwlock(p) = at(p) { Shared.new(::Mutex.new, ::ConditionVariable.new, nil, 0) }
    def pthread_rwlock_init(l, _) = forget(l)
    def pthread_rwlock_destroy(l) = forget(l)
    def pthread_rwlock_rdlock(l) = shared(l, false, true)
    def pthread_rwlock_tryrdlock(l) = shared(l, false, false)
    def pthread_rwlock_wrlock(l) = shared(l, true, true)
    def pthread_rwlock_trywrlock(l) = shared(l, true, false)

    def shared(l, write, wait)
      l = rwlock(l)
      l.m.synchronize do
        return wait || DARWIN ? Errno::EDEADLK::Errno : BUSY if l.writer == Thread.current
        while l.writer || write && l.readers > 0
          return BUSY unless wait
          l.free.wait(l.m)
        end
        write ? l.writer = Thread.current : l.readers += 1
      end
      0
    end

    def pthread_rwlock_unlock(l)
      l = rwlock(l)
      l.m.synchronize do
        return Errno::EPERM::Errno if l.writer ? l.writer != Thread.current : l.readers == 0
        l.writer ? l.writer = nil : l.readers -= 1
        l.free.broadcast
      end
      0
    end

    # C's threads would not get along with Ruby, so these are Ruby's. They have the number that C has for them.
    THREADS = {}
    def me = Rust.ffi_function("pthread_self", [], :ptr, nil).call.to_i

    def pthread_create(to, _, f, x)
      f = f.unwrap if f.is_a?(Option)
      named = ::Queue.new
      thread = JoinHandle.new do
        named << me
        catch(:pthread_exit) { f.call(x) }
      end
      LOCK.synchronize { THREADS[number = named.pop] = thread; to.cast(T::U64).v = number }
      0
    end

    def pthread_exit(x) = throw(:pthread_exit, x)

    def pthread_join(t, out)
      thread = LOCK.synchronize { THREADS.delete(t.is_a?(Ptr) ? t.addr : t) } or return Errno::ESRCH::Errno
      x = thread.join.unwrap
      out.v = x.cast(out.type.to) unless out.is_null
      0
    end

    def pthread_detach(t) = LOCK.synchronize { THREADS.delete(t.is_a?(Ptr) ? t.addr : t) } ? 0 : Errno::ESRCH::Errno

    LONGEST = DARWIN ? 63 : 15

    # Ruby gives its threads names of its own. Rust's get theirs, as far as there is room for it, or the one set here.
    def pthread_getname_np(thread, to, room)
      raise Unsupported, "the name of another pthread" unless mine?(thread)
      name = Thread.current.thread_variable_get(:pthread_name) || ThreadHandle.current.label.to_s.byteslice(0, LONGEST)
      return Errno::ERANGE::Errno if name.bytesize >= room && !DARWIN
      [*name.bytes.first([room - 1, 0].max), 0].first(room).each_with_index { |b, i| to.cast(T::U8).add(i).v = b }
      0
    end

    def pthread_setname_np(*thread, name)
      raise Unsupported, "the name of another pthread" unless thread.all? { |t| mine?(t) }
      name = name.cast(T::U8).then { |p| (0..).lazy.map { |i| p.add(i).v }.take_while { |b| b != 0 }.to_a.pack("C*") }
      return DARWIN ? failed(Errno::ENAMETOOLONG::Errno) : Errno::ERANGE::Errno if name.bytesize > LONGEST
      Thread.current.thread_variable_set(:pthread_name, name)
      0
    end

    def mine?(thread) = (thread.is_a?(Ptr) ? thread.at : thread) == me
    def failed(why) = (LastError.cell.v = why if defined?(LastError); -1)

    # Who waits for an address: macOS's futex. The first who came is the first who goes.
    Waiter = ::Struct.new(:cond, :size, :woken)
    WAITERS = ::Hash.new { |h, k| h[k] = [] }
    def os_sync_wait_on_address(p, x, size, flags) = await(p, x, size, flags, nil)
    def os_sync_wait_on_address_with_timeout(p, x, size, flags, clock, ns) = ns == 0 || clock != 32 ? failed(Errno::EINVAL::Errno) : await(p, x, size, flags, ns)

    def os_sync_wait_on_address_with_deadline(p, x, size, flags, clock, till)
      return failed(Errno::EINVAL::Errno) if till == 0 || clock != 32
      ticks = Rust.ffi_function("mach_absolute_time", [], :u64, nil).call
      @ns ||= Ptr.temp(T::U64, 0).tap { |t| Rust.ffi("mach_timebase_info", %i[ptr], :i32).call(t) }.v.then { |v| Rational(v & 0xffff_ffff, v >> 32) }
      await(p, x, size, flags, [((till - ticks) * @ns).to_i, 0].max)
    end

    def await(p, x, size, flags, ns)
      type = { 4 => T::U32, 8 => T::U64 }[size]
      return failed(Errno::EINVAL::Errno) unless type && flags.between?(0, 1)
      LOCK.synchronize do
        all = WAITERS[key = [p.addr, flags]]
        return failed(Errno::EDOM::Errno) if all.any? { |w| w.size != size }
        return all.size if p.cast(type).v != x & (1 << size * 8) - 1
        all << w = Waiter.new(::ConditionVariable.new, size, false)
        till = ns && Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond) + ns
        until w.woken
          left = till && till - Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)
          return failed(LATE) if left && left <= 0
          w.cond.wait(LOCK, left && left / 1e9)
        end
        all.size
      ensure
        all&.delete_if { |o| o.equal?(w) }
        WAITERS.delete(key) if all&.empty?
      end
    end

    def os_sync_wake_by_address_any(p, size, flags) = wake(p, size, flags, 1)
    def os_sync_wake_by_address_all(p, size, flags) = wake(p, size, flags, nil)

    def wake(p, size, flags, n)
      return failed(Errno::EINVAL::Errno) unless [4, 8].include?(size) && flags.between?(0, 1)
      LOCK.synchronize do
        all = WAITERS.fetch([p.addr, flags], [])
        return failed(Errno::ENOENT::Errno) if all.empty?
        return failed(Errno::EDOM::Errno) if all.any? { |w| w.size != size }
        all.shift(n || all.size).each { |w| (w.woken = true) && w.cond.signal }
        0
      end
    end

    def pthread_condattr_setclock(a, clock) = (at(a) { [nil, clock] }; 0)
    def pthread_cond_init(c, a) = (forget(c); condvar(c)[1] = at(a)[1] unless a.mem.nil? || at(a).nil?; 0)
    def pthread_cond_destroy(c) = forget(c)
    def pthread_cond_signal(c) = (condvar(c)[0].signal; 0)
    def pthread_cond_broadcast(c) = (condvar(c)[0].broadcast; 0)
    def pthread_cond_wait(c, m) = (condvar(c)[0].wait(mutex(m).m); 0)

    def pthread_cond_timedwait(c, m, time)
      cond, clock = condvar(c)
      sec, nsec = span(time)
      return Errno::EINVAL::Errno unless nsec.between?(0, 999_999_999)
      left = -> { sec + nsec / 1e9 - Process.clock_gettime(clock) }
      cond.wait(mutex(m).m, left.()) if left.() > 0
      left.() > 0 ? 0 : LATE
    end

    def pthread_cond_timedwait_relative_np(c, m, time)
      sec, nsec = span(time)
      return Errno::EINVAL::Errno unless nsec.between?(0, 999_999_999)
      till = Process.clock_gettime(Process::CLOCK_MONOTONIC) + sec + nsec / 1e9
      condvar(c)[0].wait(mutex(m).m, sec + nsec / 1e9) if sec + nsec > 0
      Process.clock_gettime(Process::CLOCK_MONOTONIC) < till ? 0 : LATE
    end

    def span(time)
      mem, at = time.place
      mem.bytes(at, 16).pack("C*").unpack("qq")
    end

    # C would see another lock each time.
    LEFT_OUT = /\A(pthread_(mutex|cond|rwlock|spin|barrier|once)(_|\z)|os_unfair_lock_|sem_(init|wait|trywait|timedwait|post|getvalue|destroy)\z|os_sync_|__ulock_)/
  end

  class << self
    # A C function that somebody has the address of.
    def ffi_at(addr, args, ret)
      raise Unsupported, "this is not a pointer to a function" if addr < 4096
      load_fiddle
      (@ffi ||= {})[addr] ||= Foreigner.new(Fiddle::Function.new(addr, args.map { |a| ffi_type(a) }, ffi_type(ret)).then { |f| defined?(LastError) ? LastError.watch(f) : f }, args, ret)
    end

    # A variable of a library in C that this process has loaded.
    def ffi_static(name, type)
      @statics ||= {}
      @statics[name] ||= begin
        load_fiddle
        Ptr.new(Foreign.new, Fiddle::Handle::DEFAULT[name], type)
      rescue Fiddle::DLError
        Missing.new(name)
      end
    end

    def ffi(name, args, ret, own = nil)
      # (Two declarations of one function may differ in the types.)
      known = (@ffi ||= {})[name]
      return known if known && !own && known.takes?(args, ret)
      return @ffi[name] = Pthread.new(name) if name.start_with?("pthread_", "os_unfair_lock_", "os_sync_") && Pthread.method_defined?(name)
      raise Unsupported, "`#{name}`, which C would have to see the lock itself for" if Pthread::LEFT_OUT.match?(name)
      made = @ffi[[name, args, ret, own]] ||= [*args, ret].any?(Type) ? ByValue.new(name, args, ret, own) : Foreigner.new(ffi_function(name, args, ret, own), args, ret)
      own ? made : @ffi[name] ||= made
      made
    end
  end

  # ---- alloc ----

  # std::alloc::Layout
  class Layout
    include Value
    extend Fields
    @rust_name, @root = "Layout", self
    attr_reader :size, :align

    def initialize(size, align) = (@size, @align = size, align)
    def self.of(type) = new(type.told_size, type.align)
    class Error < StdError
      def fmt(f) = f.write_str(to_s)
    end
    def self.error = Err[Error.new("LayoutError", "invalid parameters to Layout::from_size_align", "LayoutError")]
    def self.array(type, n) = (size = type.told_size * n) > 2**63 - type.align ? error : Ok[new(size, type.align)]
    def self.from_size_align(size, align)
      align > 0 && (align & (align - 1)) == 0 && size <= 2**63 - align ? Ok[new(size, align)] : error
    end

    def deconstruct = [@size, @align]
    def deep_dup = self
    def padding_needed_for(n) = -@size % n
    def pad_to_align = Layout.new(@size + padding_needed_for(@align), @align)
    def align_to(n) = Layout.from_size_align(@size, [@align, n].max)
    def repeat(n)
      each = pad_to_align.size
      Layout.from_size_align(n == 0 ? 0 : each * (n - 1) + @size, @align).map { |l| Tuple[l, each] }
    end

    def extend(o)
      at = @size + padding_needed_for(o.align)
      Layout.from_size_align(at + o.size, [@align, o.align].max).map { |l| Tuple[l, at] }
    end

    def extend_packed(o) = Layout.from_size_align(@size + o.size, @align)

    def fmt_debug(f) = f.debug_struct("Layout").field("size", @size).field("align", Rust::Arguments["#{@align} (1 << #{@align.bit_length - 1})"]).finish
  end

  # String::as_mut_vec: the bytes, which find their way back after every change.
  class TextBytes < ::Array
    def initialize(s)
      super(s.bytes)
      hold(s.caps) if s.respond_to?(:caps) # the same buffer, so the same room
      @text = s
    end
    (::Array.public_instance_methods(false) + ::Array.ancestors.take_while { |m| m != ::Object }.flat_map { |m| m.instance_methods(false) }).uniq.grep(/[a-z]|<<|\[\]=/).each do |m|
      next if %i[pack hash object_id size length each to_a to_ary frozen? respond_to_missing? method_missing].include?(m)
      define_method(m) { |*args, &f| super(*args, &f).tap { sync } }
    end

    def sync
      return unless @text
      now = pack("C*").force_encoding("UTF-8")
      @text.replace(now) if now != @text
      @text.hold(@caps) if @caps && @text.respond_to?(:caps)
    end
  end

  class System < Struct; end
  class Global < Struct; end

  class << self
    # `*r = list`: whoever has a pointer to what is in that list still has one.
    def move_in(place, x)
      return place if place.equal?(x)
      mem = Mem.buffer_of(x)
      place.replace(x)
      Mem.hand_over(mem, place)
      place
    end

    # One of std's own that is where the old one was. Few of them know how to become another.
    def renew(place, x)
      return place.replace(x) if place.respond_to?(:replace)
      raise Unsupported, "a pointer to a `#{place.class.name.delete_prefix("Rust::")}` that something else has taken the place of" unless x.instance_of?(place.class)
      x.instance_variables.each { |iv| place.instance_variable_set(iv, x.instance_variable_get(iv)) unless iv.start_with?("@Mem") || iv.equal?(:@Part) }
      place
    end

    # What is in a variable goes somewhere else. If somebody has the address, the place stays, for `put` and for them.
    def vacate(x, heap = false)
      unless pointed?(x, heap)
        yield(nil)
        return x
      end
      if x.is_a?(::Hash) && shown?(x)
        yield(Vacated.new(nil))
        return x
      end
      out = map?(x) ? Kernel.instance_method(:dup).bind_call(x) : x.dup
      Mem.hand_over(Mem.buffer_of(x), out) if heap
      yield(Vacated.new(x))
      out
    end

    # Something new for a variable that may be empty. (`x = Rust.put(.., x)`; the block is for when dropping the old one panics.)
    def put(x, place, heap = false)
      return x if place.nil?
      unless place.is_a?(Vacated)
        if pointed?(place, heap)
          known = place
        else
          begin
            drop(place)
          rescue *PANICS
            yield(x)
            raise
          end
          return x
        end
      end
      at = known || place.place
      raise Unsupported, "a pointer to a map that something else is in by now, next to one into the map" if at.nil? || map?(x) && shown?(x)
      if known
        overwrite(at, x, heap)
      else
        at.whole! if at.is_a?(Array) && at.broken?
        heap ? move_in(at, x) : renew(at, x)
      end
      at
    end

    def map?(x) = [::Hash, HashTable, Set, HashTableSet, BTreeMap, BTreeSet, BinaryHeap].any? { |c| c === x }
    # (What is only shown of a map, or of a list on the heap, goes with that.)
    def pointed?(x, heap = false) = x.instance_variables.any? { |iv| iv.equal?(:@buffer) || iv.equal?(:@Mems) ? !heap && x.is_a?(::Array) : iv.start_with?("@Mem") }
    # Does somebody point to something in this map?
    def shown?(x) = x.instance_variable_defined?(:@Mems) || x.instance_variables.any? { |iv| (l = x.instance_variable_get(iv)).is_a?(::Array) && l.instance_variable_defined?(:@buffer) }

    # `&raw mut list[i]`
    def element(list, i, type, whole = nil)
      size = list.size
      list.oob!(i) if i >= size
      whole && list.is_a?(Array) ? Ptr.of(list, whole).field(i * type.size, type) : Ptr.items(list, type).add(i)
    end

    def linked(list, type)
      return list.tap { linked(list.v, type) } if list.is_a?(Cellular)
      p = Ptr.items(list, type)
      list.size.times { |i| p.add(i).linked }
      list
    end

    # The same for one item.
    def linked_get(list, i, type)
      return None if i >= list.size
      p, x = Ptr.items(list, type).add(i), list[i]
      return Some[p.linked] unless x.is_a?(Enum)
      Mem.of(x, :@Mem) { Mem.new(nil, type.align, x).tap { |m| m.slots[0] = [type, Cell.new(x)] } }.home = [p.mem, p.at] unless x.unit?
      Some[x]
    end

    # Is there room for a slice of so many with the two counts in front? `how`: 0 for `new_uninit_slice`, 1 for `new_zeroed_slice`.
    SHARED = { rc: ["rc.rs:2482:41", "rc.rs:1196:41", "rc.rs:300:29"], arc: ["arc.rs:2381:41", "arc.rs:1352:41", "arc.rs:417:29"] }.freeze

    def fits_shared(n, type, kind, how)
      size, most = n * type.told_size, (1 << 63) - type.align
      panic_in("alloc/src/rcs/#{SHARED[kind][how]}", "called `Result::unwrap()` on an `Err` value: LayoutError") if size > most
      panic_in("alloc/src/rcs/#{SHARED[kind][2]}", "capacity overflow") if size + [16, type.align].max > (1 << 63) - [8, type.align].max
      fits(n, type.told_size)
    end

    # What an Rc points to. The Rc's count lives with it, so that Rc::from_raw can find it again.
    def rc_ptr(rc, type)
      rc = Rust.deref(rc)
      mem = Mem.of_rc(rc)
      return Ptr.of(rc.v, type).tap { |p| p.mem.rc ||= rc.box } if type.is_a?(SliceType)
      mem.slots[0] ||= [type, rc.place]
      p = Ptr.new(mem, 0, type)
      type.is_a?(DynType) ? Ptr.new(mem, 0, type, Ptr::Unsize.new(mem.slots[0][0], ->(_) { rc.v })) : p
    end

    # The number in a Box, which Ruby keeps where the Box itself would be.
    def box_ptr(at, type)
      mem = at.mem
      inner = Mem.at_key(mem, at.at) { Mem.new(type.is_a?(DynType) ? nil : type.size, type.align, mem).tap { |m| m.slots[0] = [type, Ref.new(-> { at.v }, ->(x) { at.v = x })] } }
      Ptr.new(inner, 0, type)
    end

    def nonnull(p) = p.is_null ? None : Some[p]
    def swap_ranges(a, b, n) = n.times { |i| a.add(i).swap_with(b.add(i)) }
    def alloc_failed(l) = no_memory(l.size)

    def abort(why)
      warn why
      Signal.trap("ABRT", "SYSTEM_DEFAULT")
      Process.kill("ABRT", $$)
      sleep
    end
    def list_range(list, type) = Ptr.items(list, type).then { |p| p...p.add(list.size) }

    # Vec::from_raw_parts: the very Vec, if that is where the pointer came from.
    def list_from(p, n, cap) = list_at(p, n).tap { |list| list.allot([cap, cap, cap]) if list.respond_to?(:allot) }

    def list_at(p, n)
      if p.mem && (type, cell = p.mem.slots[0]) && type.is_a?(Mem::Buffer) && p.at == 0 && cell.v.is_a?(Array)
        if type.item.same?(p.type)
          set_len(cell.v, n)
        else
          items = Array.new(n) { |i| p.add(i).v }
          p.mem.slots[0] = [Mem::Buffer.new(p.type), cell]
          cell.v.replace(items)
        end
        return cell.v
      end
      Array.new(n) { |i| p.add(i).v }.tap { |a| a.instance_variable_set(:@buffer, p.mem.tap { |m| m.adopt(a, p.type) }) if p.mem && p.at == 0 }
    end

    def string_from(p, n)
      if p.mem && (type, cell = p.mem.slots[0]) && type.is_a?(Mem::StringBuffer) && p.at == 0
        set_len(cell.v, n)
        return cell.v
      end
      (0...n).map { |i| p.add(i).v }.pack("C*").force_encoding("UTF-8")
    end

    # The room a Vec has left, as cells to write to. set_len makes them part of it.
    def spare(list, type, uninit)
      cap = [list.caps[Growth.kind(type.size)], list.size].max
      Slice.new(Ptr.items(list, type).cast(uninit), list.size, cap - list.size)
    end

    # A slice of MaybeUninits as what they hold, after filling them in.
    def init_slice(list, type, uninit, from = nil, how = nil)
      if from && list.size != from.size
        raise Panic, "assertion `left == right` failed: destination and source slices have different lengths\n  left: #{list.size}\n right: #{from.size}" if how == :clone
        raise Panic, "copy_from_slice: source slice length (#{from.size}) does not match destination slice length (#{list.size})"
      end
      out = Slice.new(Ptr.items(list, uninit).cast(type), 0, list.size)
      made = 0
      from&.each { |x| (out[made] = x.deep_dup; made += 1) }
      done = true
      out
    ensure
      made.times { |i| drop(out[i]) } if !done && made # what there is of them, if a clone panicked
    end

    # mem::replace for a Vec or a String somebody may hold pointers into.
    def trade(r, x)
      return replace(r, x) if r.is_a?(Cellular)
      mine, theirs = Mem.buffer_of(r), Mem.buffer_of(x)
      replace(r, x).tap do |old|
        Mem.hand_over(mine, old)
        Mem.hand_over(theirs, r)
      end
    end

    def trade_places(a, b)
      return swap(a, b) if a.is_a?(Cellular) || b.is_a?(Cellular)
      mine, theirs = Mem.buffer_of(a), Mem.buffer_of(b)
      swap(a, b)
      Mem.hand_over(theirs, a)
      Mem.hand_over(mine, b)
    end

    # `&s[a..b]`, which knows where in s it starts.
    def piece(s, range) = place_text(s, s.byte_slice(range), range.begin || 0)

    # `str::from_utf8(&bytes[a..b])`, which lies where these bytes do.
    def text_in(bytes)
      from_utf8(bytes).map do |s|
        from = Ptr.items(bytes, T::U8)
        Mem.string(s).home = [from.mem, from.at] if from.mem
        s
      end
    end

    def lossy_in(bytes)
      lossy(bytes).tap do |s|
        from = Ptr.items(bytes, T::U8) if s.is_a?(Cow::Borrowed)
        Mem.string(s.v).home = [from.mem, from.at] if from&.mem
      end
    end

    LITERALS = {}
    def literal(bytes) = LITERALS[bytes] ||= bytes.freeze

    # `s.as_bytes()`, which lie where s does.
    def bytes_of(s) = s.bytes.tap { |list| Mem.buffer(list, T::U8).home = [Mem.string(s), 0] }

    # `s.as_ref()`: see String#lent_bytes.
    def lent_bytes_of(s)
      text, was, list, mem = lent
      return list if s.equal?(text) && was == s && mem.equal?(Mem.string(s))
      bytes_of(s).tap { |b| self.lent = [s, s.byteslice(0..), b, Mem.string(s)] if s.bytesize > 256 }
    end

    # Is there no room in this list for more than what is in it? Then it is as long as it will ever be, where it is.
    def full?(list) = defined?(Growth) ? list.frozen? || list.full? : false

    def place_text(whole, text, at)
      return text if text.equal?(whole)
      text = text.dup if text.frozen?
      Mem.string(text).home = at && [Mem.string(whole), at] || :lost
      text
    end

    # What is left of the `chars()` of a string.
    def rest_of(chars) = chars.text ? place_text(chars.text, chars.rest_string, chars.start) : place_text(nil, chars.rest_string, nil)

    # The same for methods that return part of a string. Where the answer alone does not say which
    # part, asking for its address is an error.
    # `apart` is how many bytes a separator takes, if that is not one character; or the range asked for.
    def part(s, how, apart)
      out = yield(s, apart)
      find = ->(x, at) { place_text(s, x, at) }
      after = ->(at) { apart || s.byteslice(at..)[0].bytesize }
      return part(s, :unknown, nil) { out } if apart == :unknown && !%i[strip_prefix strip_suffix split_once rsplit_once].include?(how)
      case how
      when :get then out.map { |x| find.(x, apart.begin || 0) }
      when :get_unchecked then find.(out, apart.begin || 0)
      when :chars, :char_indices then out.tap { |i| i.text = s }
      when :trim, :trim_matches, :trim_left_matches then find.(out, out.empty? ? nil : s.byteindex(out))
      when :trim_start, :trim_left, :trim_start_matches then find.(out, s.bytesize - out.bytesize)
      when :trim_end, :trim_right, :trim_end_matches then find.(out, 0)
      when :strip_prefix then out.map { |x| find.(x, s.bytesize - x.bytesize) }
      when :strip_suffix then out.map { |x| find.(x, 0) }
      when :split_at then Tuple[find.(out[0], 0), find.(out[1], out[0].bytesize)]
      when :split_at_checked then out.map { |t| Tuple[find.(t[0], 0), find.(t[1], t[0].bytesize)] }
      when :split_once, :rsplit_once then out.map { |t| Tuple[find.(t[0], 0), find.(t[1], s.bytesize - t[1].bytesize)] }
      when :match_indices then out.map { |t| Tuple[t[0], find.(t[1], t[0])] }
      when :split_whitespace, :split_ascii_whitespace
        at = 0
        out.map { |x| find.(x, i = s.byteindex(x, at)).tap { at = i + x.bytesize } }
      when :lines
        at = 0
        out.map { |x| find.(x, at).tap { at = (s.byteindex("\n", at) || s.bytesize) + 1 } }
      when :split_inclusive
        at = 0
        out.map { |x| find.(x, at).tap { at += x.bytesize } }
      when :split, :split_terminator, :splitn
        at = nil
        out.map do |x|
          at = at ? at + after.(at) : 0
          find.(x, at).tap { at += x.bytesize }
        end
      when :rsplit, :rsplitn
        at = nil
        out.map do |x|
          at -= apart || s.byteslice(0, at)[-1].bytesize if at
          find.(x, at = (at || s.bytesize) - x.bytesize)
        end
      else
        case out
        when ::String then find.(out, nil)
        when Iter, Option, Result then out.map { |x| x.is_a?(::String) ? find.(x, nil) : x }
        else out
        end
      end
    end

    def element_offset(list, p, type)
      n = p.between(Ptr.items(list, type))
      n >= 0 && n < list.size * type.size && n % type.size == 0 ? Some[n / type.size] : None
    end


    # [[T; N]] as [T]
    def flat(list, type)
      raise Panic, +"slice len overflow" if list.size * type.count >= 1 << 64
      Slice.new(Ptr.items(list, type).cast(type.item), 0, list.size * type.count)
    end

    # Vec::from(VecDeque) keeps the buffer.
    def undeque(list) = list.respond_to?(:heads) ? list.allot(list.caps) : list

    def raw_parts(list, type, *rest)
      kind = type.size <= 1 ? 0 : (type.size <= 1024 ? 1 : 2)
      size = list.is_a?(::String) ? list.bytesize : list.size
      cap = type.size == 0 ? 2**64 - 1 : list.respond_to?(:caps) ? list.caps[kind] : size
      Tuple[Ptr.items(list, type), size, cap, *rest]
    end

    def allocate(layout) = Ok[alloc(layout, T::U8).slice_of(layout.size, T::BYTES)]
    def allocate_zeroed(layout) = Ok[alloc_zeroed(layout, T::U8).slice_of(layout.size, T::BYTES)]
    def regrow(p, layout) = p.mem.nil? || layout.size == 0 ? allocate(layout) : Ok[realloc(p, layout.size).slice_of(layout.size, T::BYTES)]
    # Box::map: what comes out goes where the old value was if it is as large.
    def map_box(b, from, to)
      p = from.pointer(b)
      out = to.close(yield(from.open(b)))
      return out if p.mem.nil? || !from.to.sized? || !to.to.sized? || [from.to.size, from.to.align] != [to.to.size, to.to.align]
      q = to.pointer(out)
      q.mem.home ||= [p.mem, p.at] unless q.mem.equal?(p.mem)
      out
    end

    def align_to(list, from, to)
      p = Ptr.items(list, from)
      skip = from.size == 0 || to.size == 0 ? list.size : p.align_offset(to.align)
      return Tuple[list.slice_mut(0..), Slice.new(p.cast(to), 0, 0), list.slice_mut(list.size..)] if skip >= list.size
      common = from.size.gcd(to.size) # it only takes whole multiples of both
      times = (list.size - skip) / (to.size / common)
      n = times * (from.size / common)
      rest = skip + times * (to.size / common)
      Tuple[list.slice_mut(0...skip), Slice.new(p.add(skip).cast(to), 0, n), list.slice_mut(rest..)]
    end

    # (A process has 2^46 bytes of room at most: then it is a null pointer.)
    def alloc(layout, type)
      return Ptr.new(nil, layout.size == 0 ? layout.align : 0, type) if layout.size == 0 || layout.size >= 1 << 46
      Ptr.new(Mem.new(layout.size, layout.align), 0, type)
    end
    def alloc_zeroed(layout, type) = alloc(layout, type).tap { |p| p.mem && layout.size.times { |i| p.mem.slots[i] = [T::U8, Cell.new(0)] } }
    def dealloc(p) = (p.mem&.slots&.clear; nil)

    def realloc(p, size)
      return Ptr.new(nil, 0, p.type) if size >= 1 << 46
      mem = Mem.new(size, p.mem.align)
      t, cell = p.mem.slots[0]
      if t.is_a?(Mem::Buffer)
        # What was a Vec's or a String's: the list itself moves, and knows it.
        mem.adopt(cell.v, t.item)
        mem.slots[0] = [t, cell]
        cell.v.instance_variable_set(:@buffer, mem)
      else
        p.mem.slots.each { |k, (type, at)| mem.slots[k] = [type, at] if k + type.size <= size }
      end
      Ptr.new(mem, 0, p.type)
    end

    # Reads one type's bytes as another's.
    def reinterpret(x, from, to)
      return x if from.same?(to)
      if to.instance_of?(ArrayType) && to.item.whole && from.size == to.size && (image = from.image(x))
        return to.item.unpacked(image)
      end
      from.met(x) if from.size == 0
      Mem.alloc(from.size, from.align, from => x).load(0, to).then { |y| y.frozen? && to.in_place? ? y.deep_dup : y }
    end

    # One item of a list as another type. What nothing was written to stays as it is: nobody may look at it.
    def item_as(x, from, to)
      return x if x.is_a?(Raw) && x.memory.slots.empty? || x.nil? && from.size > 0
      reinterpret(x, from, to)
    end

    # A whole Vec as one of another type, with the same memory.
    def list_into(list, from, to)
      mem = Mem.buffer_of(list)
      items = list.map { |x| item_as(x, from, to) }
      mem.slots[0] = [Mem::Buffer.new(to), mem.slots[0][1]] if mem&.slots&.dig(0, 0).is_a?(Mem::Buffer)
      list.replace(items)
    end

    def reinterpret_at(p, to) = p.cast(to).read.then { |y| y.frozen? && to.in_place? ? y.deep_dup : y }
    def zeroed(type, byte = 0) = type.build(Bytes.new(Array.new(type.size, byte)), 0)

    def set_len(list, n)
      if list.is_a?(::String)
        spare = list.instance_variable_get(:@spare) || {}
        list.replace(((0...n).map { |i| i < list.bytesize ? list.getbyte(i) : spare[i] }).pack("C*").force_encoding("UTF-8"))
        return
      end
      return list.resize(n) if list.is_a?(Units)
      raise NotImplementedError, "a list of #{n} elements does not fit in Ruby" if n >= 1 << 32
      spare = list.instance_variable_get(:@spare) || {}
      if n < list.size
        gone = list.slice!(n..)
        gone.each_with_index { |x, i| spare[n + i] = x }
        list.instance_variable_set(:@spare, spare)
      else
        (list.size...n).each { |i| list << spare.delete(i) }
      end
      nil
    end
  end
end

class Array
  def live_at(i) = fetch(i) # see Rust::Slice
end
