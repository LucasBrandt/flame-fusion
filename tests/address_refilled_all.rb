# frozen_string_literal: true

# The Verneuil runtime: enough of Rust's standard library, wearing Ruby's clothes.
require "set"
require "monitor"
require "rbconfig"

# What a closure captures of a value if it only mentions some of its fields.
module Parted
  # Paths to the fields to move out of this, and to those to copy.
  def part(*moved, copy: [], dup: [])
    hollow.tap do |it|
      moved.each { |path| it.adopt_part(self, *path, &:move_out) }
      Rust.all_made(*dup.map { |path| -> { copy_part(path) } }).zip(dup) { |x, path| it.adopt_part(self, *path) { x } } unless dup.empty?
      copy.each { |path| it.adopt_part(self, *path) { |from, name| from.look_in(name).bit_dup } }
    end
  end

  def take_part((*way, name)) = way.inject(self) { |x, n| x.look_in(n) }.move_out(name)
  def copy_part(path) = Array(path).inject(self) { |x, name| x.look_in(name) }.deep_dup

  def adopt_part(other, name, *rest, &how)
    return put_in(name, how.(other, name)) if rest.empty?
    put_in(name, other.look_in(name).husk) unless look_in(name)
    look_in(name).adopt_part(other.look_in(name), *rest, &how)
  end

  def hollow = self.class.allocate
  # Nothing is moved out of what has a destructor: these are copies, and nobody has to drop them.
  def husk = hollow.tap { |it| %i[drop! drop_in!].each { |m| it.define_singleton_method(m) { |*| } if respond_to?(m) } }
  def put_in(name, x) = instance_variable_set(name.is_a?(::Integer) ? :"@_#{name}" : :"@#{name}", x)
  def look_in(name) = instance_variable_get(name.is_a?(::Integer) ? :"@_#{name}" : :"@#{name}")
end

# A Rust tuple. An Array in every way, except that it knows it is not a Vec.
class Tuple < Array
  include Parted

  def hollow = Tuple.new(size)
  def put_in(i, x) = self[i] = x
  def look_in(i) = self[i]
  def deep_dup
    case size
    when 2 then Tuple[self[0].deep_dup, self[1].deep_dup]
    when 3 then Tuple[self[0].deep_dup, self[1].deep_dup, self[2].deep_dup]
    else Tuple.new(map(&:deep_dup))
    end
  end

  def bit_dup = Tuple.new(map(&:bit_dup))
end

# Where the parts of std that are themselves written in Rust end up.
module Std; end

module Rust
  class Unsupported < NotImplementedError; end

  # What `unzip` and `partition` make if it is of the program's own.
  class Filled
  end

  class Panic < StandardError
    attr_accessor :payload, :silent, :place
  end

  # A check failed that does not know what it checked: `Rust.places` does.
  class Unsaid < Panic; end

  INT_RANGES = {}
  [8, 16, 32, 64, 128].each do |bits|
    INT_RANGES[:"i#{bits}"] = (-(1 << (bits - 1))..(1 << (bits - 1)) - 1)
    INT_RANGES[:"u#{bits}"] = (0..(1 << bits) - 1)
  end
  INT_RANGES[:isize] = INT_RANGES[:i64]
  INT_RANGES[:usize] = INT_RANGES[:u64]

  # x.i32 is a checked result, x.as_i32 is an `as` cast.
  # What fits in 64 bits nearly always fits in 62, and Ruby compares those much faster.
  INT_RANGES.each do |name, range|
    lo, hi = range.begin, range.end
    small = lo.zero? ? "self >= 0 && self <= #{(1 << 62) - 1}" : "self <= #{(1 << 62) - 1} && self >= #{-(1 << 62)}"
    small = hi >= 1 << 62 ? "(#{small}) || " : ""
    wrap = lo.zero? ? "self & #{hi}" : "((self + #{-lo}) & #{hi - lo}) - #{-lo}"
    bits = (hi - lo).bit_length
    around = "((self << n) | (self >> (#{bits} - n))) & #{hi - lo}"
    around = "(self & #{hi - lo}).rotl_u#{bits}(n).as_#{name}" unless lo.zero?
    # (Asking first is worth it only where most are small and the rest are objects, which 64 bits are.)
    as = !lo.zero? ? "(#{small}(self <= #{hi} && self >= #{lo})) ? self : #{wrap}" : small.empty? ? wrap : "#{small[/\((.*)\)/, 1]} ? self : #{wrap}"
    ::Integer.class_eval <<~RUBY, __FILE__, __LINE__ + 1
      def #{name} = (#{small}(self <= #{hi} && self >= #{lo})) ? self : raise(Rust::Unsaid, "arithmetic overflow".freeze)
      def #{name}? = (#{small}(self <= #{hi} && self >= #{lo})) ? self : nil
      def as_#{name} = #{as}
      def rotl_#{name}(n) = (n &= #{bits - 1}; #{around})
      def shl_#{name}(n) = n < #{bits} && n >= 0 ? #{lo.zero? ? "(self << n) & #{hi}" : "(self << n).as_#{name}"} : raise(Rust::Panic, "attempt to shift left with overflow".freeze)
      def shr_#{name}(n) = n < #{bits} && n >= 0 ? self >> n : raise(Rust::Panic, "attempt to shift right with overflow".freeze)
    RUBY
  end

  OS = { "darwin" => "macos", "linux" => "linux", "mswin" => "windows", "mingw" => "windows", "freebsd" => "freebsd" }.find { |k, _| RUBY_PLATFORM.include?(k) }&.last || "linux"

  NOT_STORED = Object.new

  # What Ruby raises when a println! has nobody to print to any more. Other system errors are none of the program's.
  module Unprinted
    def self.===(e) = e.is_a?(SystemCallError) && Rust.unprinted?(e)
  end

  PANICS = [Panic, ZeroDivisionError, IndexError, RangeError, SystemStackError, Unprinted].freeze

  # ---- user-defined types ----

  IVARS = Hash.new { |all, name| all[name] = name.is_a?(::Integer) ? :"@_#{name}" : :"@#{name}" }

  module Value
    include Parted
    include Comparable

    def clamp(lo, hi) = lo <= hi ? (self < lo ? lo : (self > hi ? hi : self)) : Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max")
    def ==(other) = equal?(other) || __eq(other)
    def __eq(other) = other.is_a?(self.class.root) && other.discr_key == discr_key && other.deconstruct == deconstruct
    def eql?(other) = self == other
    def discr_key = nil
    def __kind = nil

    def hash
      return [discr_key, *deconstruct].hash unless respond_to?(:hash_into)
      h = DefaultHasher.new
      hash_into(h)
      h.finish
    end

    # Whoever is asked first writes down for all of its kind how this is done.
    def <=>(other)
      Fields.order(self.class, respond_to?(:cmp) ? "cmp(other).discr" : (respond_to?(:partial_cmp) ? "Rust.option_to_i(partial_cmp(other))" : nil))
      self <=> other
    end

    # Comparisons with NaN inside are false, not errors.
    %i[< <= > >=].each do |op|
      define_method(op) { |other| (c = self <=> other) ? c.public_send(op, 0) : false }
    end

    def deep_dup = __clone
    def __clone = dup.__dup_fields

    # What moving a Copy value does, even if its `clone` does something else.
    def bit_dup = dup.__bit_dup_fields

    # Types that say what their fields are have quicker versions of these: see define_fields.
    def __dup_fields = (instance_variables.each { |iv| instance_variable_set(iv, instance_variable_get(iv).deep_dup) }; self)
    def __bit_dup_fields = (instance_variables.each { |iv| instance_variable_set(iv, instance_variable_get(iv).bit_dup) }; self)

    def to_s
      return super unless respond_to?(:fmt)
      f = Formatter.new
      Rust.format_failed if fmt(f).is_a?(Err)
      f.out
    end

    # Takes a field out, leaving nothing behind to drop.
    def move_out(name)
      iv = name.is_a?(::Integer) ? :"@_#{name}" : :"@#{name}"
      x = instance_variable_get(iv)
      instance_variable_set(iv, nil)
      x
    end

    def ref_at(name) = FieldRef.new(self, IVARS[name])

    # #[derive(Debug)], unless the type has its own.
    def fmt_debug(f)
      type = self.class
      f.answer { f.fields(type.rust_name, type.positional ? nil : type.shown_names, deconstruct) }
    end
  end

  module Fields
    singleton_class.attr_accessor :kinds

    # Field by field, if the type does not say how. A variant comes before those with a greater number.
    def self.order(type, how)
      how ||= "order_key <=> other.order_key" unless [Struct, Enum].include?(type.instance_method(:order_key).owner)
      return type.class_eval("def <=>(other) = #{how}", __FILE__, __LINE__) if how
      args = (0...type.field_names.size).map { |i| "a#{i}" }
      how = args.empty? ? "0" : "other.__against(#{type.field_names.map { |n| "@#{n}" }.join(", ")})"
      how = "(c = discr <=> other.discr) == 0 ? #{how} : c" if type < Enum
      against = args.zip(type.field_names).map { |a, n| "#{a} <=> @#{n}" }
      last = against.pop || "0"
      type.class_eval("def <=>(other) = #{how}\ndef __against(#{args.join(", ")}) = #{against.map { |c| "(c = #{c}) != 0 ? c : " }.join}#{last}", __FILE__, __LINE__)
    end

    attr_reader :field_names, :positional, :rust_name, :root

    # For a type whose Ruby name had to differ from its Rust one.
    def named_in_rust(name) = @rust_name = name
    def shown_names = @debug_names || @field_names

    # A type is known by a number here, which its specialised versions inherit.
    # A variant has no readers for fields with names: `self.len` is the enum's method of that name, if anything.
    def define_fields(names, positional, readable = true)
      @field_names, @positional = names, positional
      @kind = Fields.kinds = (Fields.kinds || 0) + 1
      return if names.empty?
      own = readable ? names.reject { |n| ::Object.method_defined?(n) || Value.method_defined?(n) || %i[deconstruct deconstruct_keys replace order_key].include?(n) } : []
      args = positional ? names.map { |n| "arg#{n}" } : names # `_1` is reserved as a parameter name
      attr_reader(*own) unless own.empty?
      attr_writer(*names)
      class_eval <<~RUBY, __FILE__, __LINE__ + 1
        def self.[](#{positional ? args.join(", ") : names.map { |n| "#{n}:" }.join(", ")}) = self.allocate.__init(#{args.join(", ")})
        def __init(#{args.join(", ")})
          #{names.zip(args).map { |n, a| "@#{n} = #{a}" }.join("; ")}
          self
        end
      RUBY
    end

    # What copies and compares the fields is written out for each type, because these run all the time; but only once somebody asks.
    def write_fields
      return superclass.write_fields unless instance_variable_defined?(:@kind)
      names, kind = @field_names, @kind
      ivars = names.map { |n| "@#{n}" }
      args = names.map { |n| @positional ? "arg#{n}" : n.name } # (as text: `join` asks a Symbol for its `to_str`, and the program may have one)
      class_eval <<~RUBY, __FILE__, __LINE__ + 1
        def deconstruct = [#{ivars.join(", ")}]
        def __kind = #{kind}
        def __eq(other) = Value === other && other.__kind == #{kind}#{" && other.__same(#{ivars.join(", ")})" unless names.empty?}
        def __same(#{args.join(", ")}) = #{names.empty? ? true : ivars.zip(args).map { |iv, a| "#{a} == #{iv}" }.join(" && ")}
        def __fill(other) = other.__init(#{ivars.join(", ")})
        def __clone = self.class.allocate.__init(#{ivars.map { |iv| "#{iv}.deep_dup" }.join(", ")})
        def __dup_fields = (#{ivars.map { |iv| "#{iv} = #{iv}.deep_dup; " }.join}self)
        def __bit_dup_fields = (#{ivars.map { |iv| "#{iv} = #{iv}.bit_dup; " }.join}self)
        def deconstruct_keys(_) = { #{names.map { |n| "#{n}: @#{n}" }.join(", ")} }
      RUBY
    end
  end

  # Until then.
  module Unwritten
    def __init = self
    def deconstruct = (self.class.write_fields; deconstruct)
    def __kind = (self.class.write_fields; __kind)
    def __eq(other) = (self.class.write_fields; __eq(other))
    def __fill(other) = (self.class.write_fields; __fill(other))
    def __clone = (self.class.write_fields; __clone)
    def __dup_fields = (self.class.write_fields; __dup_fields)
    def __bit_dup_fields = (self.class.write_fields; __bit_dup_fields)
    def deconstruct_keys(names) = (self.class.write_fields; deconstruct_keys(names))
  end

  class Struct
    include Value
    include Unwritten
    extend Fields

    def self.[] = allocate

    def self.inherited(sub)
      super
      return if sub.name.nil?
      sub.instance_variable_set(:@rust_name, sub.name.sub(/\A(Std|Rust)::/, ""))
      sub.instance_variable_set(:@root, sub)
      sub.define_fields([], true)
    end

    def self.fields(*names) = define_fields(names, false)
    def self.tuple_fields(*names) = define_fields(names, true)
    def order_key = deconstruct

    def replace(other)
      return other.__fill(self) if other.instance_of?(self.class)
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) }
      self
    end
  end

  # What it is when something else is put in its place through a `&mut`. (Nobody waits for it then, or has it at all.)
  module Replaced
    def replace(other)
      (instance_variables - other.instance_variables).each { |iv| remove_instance_variable(iv) }
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) }
      self
    end
  end

  class Enum
    include Value
    include Unwritten
    extend Fields

    def self.[] = allocate

    def shared? = false

    class << self
      attr_reader :discr

      def tuple(name, count, discr = nil) = variant(name, (0...count).map { |i| :"_#{i}" }, true, discr)
      def named(name, *fields, discr: nil) = variant(name, fields, false, discr)

      def unit(name, discr = nil)
        c = variant(name, [], true, discr)
        c.define_method(:unit?) { true }
        # There is only one of it: see `specialize`, and `method_added` for types that compare their own way.
        c.alias_method(:==, :equal?)
        c.alias_method(:===, :equal?)
        c.alias_method(:deep_dup, :itself)
        c.alias_method(:bit_dup, :itself)
        c[]
      end

      def method_added(name)
        super
        return unless name == :== || name == :deep_dup || name == :bit_dup
        constants(false).map { |c| const_get(c) }.each { |v| v.class.remove_method(name) if v.is_a?(self) && v.class.method_defined?(name, false) }
      end

      def variant(name, fields, positional, discr = nil)
        root = self
        c = Class.new(self)
        c.define_fields(fields, positional, positional)
        discr ||= root.instance_variable_get(:@next_discr) || 0
        root.instance_variable_set(:@next_discr, discr + 1)
        c.instance_variable_set(:@rust_name, name.to_s)
        c.instance_variable_set(:@root, root)
        c.instance_variable_set(:@discr, discr)
        c
      end
    end

    def discr = self.class.discr
    def discr_key = discr
    def unit? = false
    def order_key = [discr, *deconstruct]
  end

  class Ordering < Enum
    Less = unit(:Less, -1)
    Equal = unit(:Equal, 0)
    Greater = unit(:Greater, 1)
    # Every comparison in a sort asks for this.
    { Less => "-1", Equal => "0", Greater => "1" }.each { |o, n| o.class.class_eval("def discr = #{n}", __FILE__, __LINE__) }
    %i[Relaxed Release Acquire AcqRel SeqCst].each.with_index(10) { |n, i| const_set(n, unit(n, i)) }
    def self.of(n) = n < 0 ? Less : (n > 0 ? Greater : Equal)

    def reverse = Ordering.of(-discr)
    def then(other) = equal?(Equal) ? other : self
  end

  class ControlFlow < Enum
    Continue = tuple(:Continue, 1)
    Break = tuple(:Break, 1)
    def unwrap = @_0
  end

  class ManuallyDrop < Struct
    tuple_fields :_0
    def v = @_0
    def v=(x)
      @_0 = x
    end
    def update = self.v = yield(v)
    def fmt_debug(f) = f.debug_struct("ManuallyDrop").field("value", @_0).finish
  end

  class Reverse < Struct
  end

  class Poll < Enum
    Ready = tuple(:Ready, 1)
    Pending = unit(:Pending)
    def is_ready = is_a?(Ready)
    def is_pending = !is_ready
    def map = is_ready ? Ready[yield(@_0)] : self
  end

  class Cow < Enum
    Borrowed = tuple(:Borrowed, 1)
    Owned = tuple(:Owned, 1)
    def v = @_0
    def to_s = Rust.display(@_0)
    def fmt_debug(f) = f.fmt(@_0, "?")
    def into_owned = is_a?(Owned) ? @_0 : @_0.deep_dup
    def order_key = @_0
    def ==(other) = @_0 == (other.is_a?(Cow) ? other.v : other)
    def hash = @_0.hash

    # Adding to nothing, or nothing, leaves what was borrowed borrowed.
    def +(other)
      other = Borrowed[other] unless other.is_a?(Cow)
      return other if @_0.empty?
      return self if other.v.empty?
      Owned[@_0 + other.v]
    end
  end

  class Bound < Enum
    Included = tuple(:Included, 1)
    Excluded = tuple(:Excluded, 1)
    Unbounded = unit(:Unbounded)
    def v = @_0
    def map = equal?(Unbounded) ? self : self.class[yield(@_0)]
  end

  # ---- Option and Result ----

  class Option < Enum
    NoneClass = variant(:None, [], true)
    NoneClass.define_method(:deep_dup) { self }
    Some = variant(:Some, [:_0], true)
    None = NoneClass[].freeze
  end

  class Option::NoneClass
    def deep_dup = self
    def some? = false
    def none? = true
    def unwrap = raise(Panic, "called `Option::unwrap()` on a `None` value")
    def unwrap_or(d) = d
    def map = self
    def filter = self
    def iter = Iter.of([])
    def zip(_) = self
    def inspect = block_given? ? self : super
  end

  class Option::Some
    def some? = true
    def none? = false
    def unwrap = @_0
    def unwrap_or(_) = @_0
    def map = Some[yield(@_0)]
    def filter = yield(@_0) ? self : None
    def iter = Iter.of([@_0])
    def zip(o) = o.some? ? Some[Tuple[@_0, o.unwrap]] : None

    def inspect
      return super unless block_given?
      yield @_0
      self
    end
  end

  class Result < Enum
    Ok = variant(:Ok, [:_0], true)
    Err = variant(:Err, [:_0], true)

    def inspect
      return super unless block_given?
      yield unwrap if ok?
      self
    end
  end

  class Result
  end

  class Result::Ok
    def ok? = true
    def ok = Some[@_0]
    def unwrap = @_0
    def unwrap_err = raise(Panic, "called `Result::unwrap_err()` on an `Ok` value: #{Rust.debug(@_0)}")
    def unwrap_or(_) = @_0
    def map = Ok[yield(@_0)]
    def iter = Iter.of([@_0])
  end

  class Result::Err
    def ok? = false
    def ok = None
    def unwrap = raise(Panic, "called `Result::unwrap()` on an `Err` value: #{Rust.debug(@_0)}")
    def unwrap_err = @_0
    def unwrap_or(d) = d
    def map = self
    def iter = Iter.of([])
  end

  # ---- references: `&mut` to anything Ruby cannot mutate in place ----

  module Cellular
    # Whether it is compared by where it points, as raw pointers are, not by what is there.
    def address? = false
    def stands_in? = true # for what is in it, and is not itself a cell of the program's
    def call(...) = v.call(...) # a `&mut` to a closure
    def update = self.v = yield(v)
    def swap(x) = v.tap { self.v = x }
    def take = swap(None)
    def deconstruct = [v]
    def ==(other) = v == (other.is_a?(Cellular) ? other.v : other)
    def <=>(other) = v <=> (other.is_a?(Cellular) ? other.v : other)
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")
    # What is in here as something of its own, that does not show as a Mutex or whatever this is.
    def inside = FieldRef.new(self, :@v)

    # Raw pointer arithmetic, for pointers into arrays.
    def add(n) = raise(Panic, "pointer arithmetic outside an array")

    def insert(x)
      self.v = Some[x]
      x
    end
  end

  class Ref
    include Cellular
    def initialize(get, set) = (@get, @set = get, set; nil)
    def v = @get.()
    def v=(x)
      @set.(x)
    end
  end

  class FieldRef
    include Cellular
    def initialize(obj, ivar) = (@obj, @ivar = obj, ivar; nil)
    def v = @obj.instance_variable_get(@ivar)
    def v=(x)
      @obj.instance_variable_set(@ivar, x)
    end
  end

  class IndexRef
    include Cellular
    def initialize(obj, key) = (@obj, @key = obj, key; nil)
    def v = @obj.fetch(@key)
    def v=(x)
      @obj[@key] = x
    end

    def add(n) = IndexRef.new(@obj, @key + n)
    def sub(n) = IndexRef.new(@obj, @key - n)
    def offset(n) = add(n)
  end

  # std::cell::Cell, and the parts every other cell shares.
  class Cell
    include Comparable
    include Cellular
    attr_accessor :v
    def initialize(v) = @v = v
    def get = @v.deep_dup
    def deep_dup = self.class.new(@v.deep_dup)
    def ==(other) = other.is_a?(Cell) && @v == other.v
    def <=>(other) = @v <=> other.v
    # A plain Cell also stands in for the target of `&mut 3`; those say so.
    def fmt_debug(f) = is_a?(Temp) ? f.fmt(@v, "?") : f.debug_struct(self.class.name.delete_prefix("Rust::")).field("value", @v).finish
    def self.temp(x) = Temp.new(x)
    def stands_in? = false

    # Another one takes this one's place, with whatever it knows of borrows and locks. (Where it is stays the same.)
    def replace(other)
      return tap { self.v = other.v } unless other.instance_of?(self.class)
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.equal?(:@mem) || iv.equal?(:@part) }
      self
    end
  end

  # What `&mut 5` points at. The program has no such Cell.
  class Temp < Cell
    def stands_in? = true
    def call(...) = v.call(...) # a `&mut` to an object of a `trait Handler: FnMut()`
  end

  # Counts its borrows: `@state` is how many readers there are, or -1 for a writer.
  class RefCell < Cell
    attr_reader :state

    def initialize(v) = (@v, @state = v, 0; nil)

    # A borrow that is over before anyone else can look: check, do not record.
    def borrow = @state < 0 ? raise(Panic, +"RefCell already mutably borrowed") : self
    def borrow_mut = @state == 0 ? self : raise(Panic, +busy)
    def busy = "RefCell already borrowed"
    def deep_dup = (borrow; super)
    # Comparing borrows both, on a line of its own in std for each operator.
    { :== => [1484, 15, 34], :<=> => [1498, 14, 43], :< => [1506, 15, 33], :<= => [1514, 15, 34], :> => [1522, 15, 33], :>= => [1530, 15, 34] }.each do |op, (line, *cols)|
      define_method(op) do |other|
        [self, other].zip(cols) { |c, col| Rust.panic_in("core/src/cell.rs:#{line}:#{col}", +"RefCell already mutably borrowed") if c.state < 0 }
        super(other)
      end
    end

    def swap(x) = (borrow_mut; super)

    def borrow!
      borrow
      @state += 1
      Guard.new(self) { @state -= 1 }
    end

    def borrow_mut!
      borrow_mut
      @state = -1
      Guard.new(self) { @state = 0 }
    end
    def fmt_debug(f) = @state < 0 ? f.debug_struct("RefCell").field("value", Rust::Arguments["<borrowed>"]).finish : super
  end

  # What borrow(), lock() and friends hand out. Dropping it gives the value back.
  class Guard
    include Cellular
    attr_reader :cell

    def initialize(cell, &release) = (@cell, @release = cell, release)
    def v = @cell.v
    def v=(x)
      @cell.v = x
    end

    def release
      r, @release = @release, nil
      r&.call
      nil
    end

    # `from` and `to`: is what the block gets a place, and what it gives?
    def self.map(guard, from = false, to = false)
      x = yield(from ? guard : guard.v)
      new(to ? x : Within.new(x)) { guard.release }
    end

    def self.filter_map(guard, from = false, to = false)
      x = yield(from ? guard : guard.v)
      return Err[guard] if x.none?
      Ok[new(to ? x.unwrap : Within.new(x.unwrap)) { guard.release }]
    end

    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")
    def ==(other) = v == (other.is_a?(Guard) ? other.v : other)
  end

  # A place with an object that is part of something else: that has it too, so another in its place changes the object.
  class Within
    include Cellular
    attr_reader :v
    def initialize(v) = @v = v
    def v=(x)
      Rust.assign(@v, x)
    end
  end

  # `Cell::from_mut(&mut x)`: a Cell whose contents live elsewhere.
  class UnsafeCell < Cell
    def fmt_debug(f) = f.debug_struct("UnsafeCell").finish_non_exhaustive
  end

  class CellView < Cell
    def initialize(place) = @place = place
    def v = Rust.deref(@place)
    def v=(x)
      Rust.assign(@place, x)
    end
    def get = v.deep_dup
    def fmt_debug(f) = f.debug_struct("Cell").field("value", v).finish
  end

  class Rc
    include Comparable
    attr_accessor :v, :strong, :weak

    def initialize(v) = (@v, @strong, @weak = v, 1, 0; nil)
    def deep_dup = (@strong += 1; self)
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")
    def ==(other) = other.is_a?(Rc) && v == other.v
    def surely?(_) = false
    def hash = v.hash
    alias eql? ==
    def <=>(other) = v <=> other.v
    def equal?(other) = other.is_a?(Rc) && box.__id__ == other.box.__id__
    def box = self
    def place = FieldRef.new(self, :@v)

    # `parts` says what in it is only borrowed, see `drop_parts`.
    def release(parts = nil)
      return if (@strong -= 1) != 0
      x, @v = @v, nil
      parts ? Rust.drop_parts(x, parts[0]) : Rust.drop(x)
    end

    def try_unwrap
      return Err[self] if @strong != 1
      @strong = 0
      Ok[v]
    end

    def into_inner = @strong == 1 ? try_unwrap.ok : (release; None)
    def refill = (self.v = yield(v); self)
  end

  class RcView < Rc
    attr_reader :box
    def initialize(box, v) = (@box, @v = box, v; nil)
    def strong = @box.strong
    def weak = @box.weak
    def deep_dup = (@box.deep_dup; self)
    def release(parts = nil) = @box.release(parts)
  end

  class Weak
    attr_reader :rc
    def initialize(rc) = @rc = rc
    def weak = strong > 0 ? @rc.weak : 0
    def strong = @rc ? @rc.strong : 0
    def deep_dup = (@rc.box.weak += 1 if @rc; Weak.new(@rc))
    def release = (@rc.box.weak -= 1 if @rc; nil)
    def fmt_debug(f) = f.write_str("(Weak)")
  end

  class Lazy
  end

  class Dyn
    attr_reader :cell, :tag

    KINDS = []

    # Each table has a number and a class of its own, made when the first such object is. The block says what is in
    # it: the methods, the tag, and modules with methods for the object itself.
    def self.of(number, x) = (KINDS[number] || kind(number, *yield)).new(x)

    def self.kind(number, table, tag, *traits)
      made = Class.new(self) { include(*traits) unless traits.empty? }
      made.instance_exec { @table, @tag = table, tag }
      # `by_cell` is :self for what the trait object itself implements: `impl Display for dyn Shape`;
      # :value for an object that is a `&mut i32`, and so a cell already; :place for a `&i32` whose methods ask where it is;
      # :rc for one that takes a `self: Rc<Self>`; :held for a `self: Box<Self>` where such a Box is an object, and
      # :held_cell if it has a `&mut i32` in it.
      table.each do |slot, (name, by_cell)|
        next made.class_eval("def #{slot}(...) = @cell.v.#{name}(...)") if !by_cell && "#{slot} #{name}".match?(/\A[a-z_]\w*[?!]? [a-z_]\w*[?!]?\z/)
        made.define_method(slot) do |*args, &f|
          next public_send(name, *args, &f) if by_cell == :self
          next @cell.v.public_send(name, *args, &f) unless by_cell
          next @cell.public_send(name, *args, &f) if by_cell == :place
          next Rust.on(by_cell == :held ? @cell : v) { |x, _| x.public_send(name, held, *args, &f) } if by_cell == :held || by_cell == :held_cell
          next Rust.on(@cell) { |x, _| x.public_send(name, RcView.new(args.shift.box, v), *args, &f) } if by_cell == :rc
          Rust.on(by_cell == :value ? @cell.v : @cell) { |x, me| x.public_send(name, me, *args, &f) }
        end
      end
      KINDS[number] = made
    end

    class << self
      attr_reader :table, :tag
    end

    def initialize(x, tag = self.class.tag)
      @cell = x.is_a?(Cellular) && x.stands_in? ? x : Cell.new(x)
      @tag = tag
    end

    def v = @cell.v
    def again(x) = self.class.new(x, @tag)
    def call(...) = v.call(...) # `trait Handler: Fn(i32)`
    def to_s = Rust.display(respond_to?(:fmt) ? self : v)
    def any? = false
    def slot?(name) = !!self.class.table&.key?(name)
    def fmt_debug(f) = f.fmt(v, "?")
    def deep_dup = again(v.deep_dup)
    def copy = deep_dup # of a function behind a trait object
    def ==(other) = v == (other.is_a?(Dyn) ? other.v : other)
  end

  class DynAny < Dyn
    def any? = true
    def fmt_debug(f) = f.write_str("Any { .. }")
  end

  # ---- iterators ----

  # Lazy and pull-based, like the real thing. `pull` yields the next item or DONE; `back` does
  # the same from the other end, and `size` says how many are left, where that is known.
  # Iterators. `Iter` is every iterator's face, and by itself one made of lambdas. Each source and
  # adapter below it says how to `pull` the next item (or DONE), and mirrors its Rust original
  # wherever a program could tell: how often closures run, what size_hint says, what nth skips.
  class Iter
    DONE = Object.new.freeze
    ENDLESS = [(1 << 64) - 1, nil].freeze

    def self.of(array) = ArrayIter.new(array)
    def self.empty = ListIter.new([])
    def self.repeat(x, &) = Repeat.new(x, &)

    def replace(other) = (other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) }; self)

    attr_accessor :owned

    def initialize(back: nil, size: nil, &pull)
      @pull = pull
      @back = back
      @size = size
    end

    def pull = @pull.call
    def pull_back = @back.call

    # size_hint: at least this many, at most that many (or nil).
    def hint
      case @size
      when nil then [0, nil]
      when Array then @size
      else (n = @size.call).is_a?(Array) ? n : [n, n]
      end
    end

    # Marks an iterator whose items are dropped if nobody takes them.
    def owning(parts = true) = (@owned = parts; self)
    # They do, and this is how large and aligned they are.
    def sized(size, align) = (@sized = [size, align]; self)
    # Whoever collects these makes a new list, and not one where the old one was: because the items are larger, say.
    def anew = (@anew = true; self)
    # A LinkedList is made by `for_each`, and not by `next`.
    def linked = (@linked = true; anew)
    def linked? = @linked
    def toss(x) = @owned && !DONE.equal?(x) ? Rust.drop_parts(x, @owned) : nil

    # TrustedLen, and TrustedRandomAccess: std takes shortcuts with these that closures can notice.
    # An owning iterator is only `:mostly` the latter.
    def trusted = (@trusted = true; self)
    def trusted? = @trusted
    def indexed? = false
    # FusedIterator: after the first None there are only more, and Fuse need not see to it.
    def fused? = true

    def left = hint[0]
    alias len left

    # advance_by: goes past n items, and gives how many it lacked. What drops them all at once does it from the front.
    def advance(n)
      try_each { |x| toss(x); return 0 if (n -= 1) == 0 } if n > 0
      n
    end

    def advance_back(n)
      back_each { |x| toss(x); return 0 if (n -= 1) == 0 } if n > 0
      n
    end

    # A fold from the back is coming, by value: it holds each part of the iterator while it is at it, and should it fail
    # that part goes first.
    def folding_back = nil

    def nth_item(n) = n > 0 && advance(n) > 0 ? DONE : pull
    def nth_back_item(n) = n > 0 && advance_back(n) > 0 ? DONE : pull_back

    # What a `for` loop does.
    def each
      until DONE.equal?(x = pull)
        yield x
      end
    end

    # What fold and for_each do, and what try_fold does: any(), find() and everything else that may
    # stop early. The same, but for a few adapters, and for `a..=b` behind a `&mut`.
    def fold_each(&) = each(&)
    def try_each(&) = each(&)

    # rfold and try_rfold.
    def back_each
      until DONE.equal?(x = pull_back)
        yield x
      end
    end

    # The first item, for somebody who wants all of them.
    def head
      x = pull
      release if DONE.equal?(x)
      x
    rescue StandardError
      release
      raise
    end

    # Whoever is consumed by value drops what was not wanted.
    def use_up(held = nil, &)
      fold_each(&)
      release
    rescue StandardError
      held&.call unless forgets?
      release
      raise
    end

    def to_a
      out = []
      Rust.panic_in(hint[1] ? "alloc/src/raw_vec/mod.rs:29:5" : "alloc/src/vec/spec_from_iter_nested.rs:57:18", "capacity overflow") if trusted? && hint[0] >= 1 << 60
      trusted? || @linked ? fold_each { |x| out << x } : each { |x| out << x }
      release
      out
    rescue StandardError
      place = in_place? && !@anew
      release unless place
      Rust.in_spite(out) { |x| toss(x) } unless place && forgets?
      release if place
      raise
    end

    # Does std collect this into the Vec that it comes from, if there is room? Then that goes last if there is a panic. (true, or the room)
    def in_place? = false

    # When the destructor of an item that was filtered out panics, a function was about to return what is
    # collected so far. rustc drops no such results.
    def forgets? = false

    def next = DONE.equal?(x = pull) ? None : Some[x]
    def next_back = DONE.equal?(x = pull_back) ? None : Some[x]
    def nth(n) = DONE.equal?(x = nth_item(n)) ? None : Some[x]
    def nth_back(n) = DONE.equal?(x = nth_back_item(n)) ? None : Some[x]
    def size_hint = hint.then { |lo, hi| Tuple[lo, hi ? Some[hi] : None] }
    def iter = self

    # ---- adapters ----

    def map(&f) = Map.new(self, f)
    def filter(&f) = Filter.new(self, f)
    def filter_map(&f) = FilterMap.new(self, f)
    def flatten(each = nil) = Flatten.new(self, each)
    def flat_map(each = nil, &f) = Flatten.new(Map.new(self, f), each)
    def zip(other) = Zip.new(self, other)
    def take(n) = Take.new(self, n)
    def chain(other) = Chain.new(self, other)
    def take_while(&f) = TakeWhile.new(self, f)
    def scan(state, &f) = MapWhile.new(self, f, Cell.new(state))

    # by_ref(), for programs that would notice if dropping the borrower dropped the iterator.
    def lend = ByRef.new(self)

    def inspect(&f)
      return super() unless f
      Inspect.new(self, f)
    end

    # ---- consumers ----

    def fold(acc)
      use_up { |x| acc = yield(acc, x) }
      acc
    end
    def for_each(&) = use_up(&)

    def reduce
      return None if DONE.equal?(acc = head)
      # (While the block runs, it is the block's.)
      use_up(-> { toss(acc) }) { |x| held, acc = acc, DONE; acc = yield(held, x) }
      Some[acc]
    end

    def sum(type = nil)
      return fold(-0.0) { |a, b| a + b } if type == :f64
      return fold(-0.0.f32) { |a, b| a + b } if type == :f32
      return fold(0) { |a, b| a + b } unless type
      range = INT_RANGES[type]
      fold(0) { |a, b| range.cover?(a += b) ? a : raise(Panic, "attempt to add with overflow") }
    end

    def count
      n = 0
      use_up { |x| toss(x); n += 1 }
      n
    end

    def last
      out = DONE
      use_up(-> { toss(out) }) { |x| old, out = out, DONE; toss(old); out = x }
      DONE.equal?(out) ? None : Some[out]
    end

    def all?
      try_each { |x| return false unless yield(x) }
      true
    end

    def any?
      try_each { |x| return true if yield(x) }
      false
    end

    def find
      try_each { |x| return Some[x] if @owned ? Rust.or_toss(self, x) { yield x } : yield(x); toss(x) }
      None
    end

    # Item by item, no further than it takes. nil if two items cannot be compared.
    def compare(other)
      c = nil
      over = true
      try_each do |x|
        c = DONE.equal?(y = @owned ? Rust.or_toss(self, x) { other.pull } : other.pull) ? 1 : yield(x, y)
        other.toss(y)
        toss(x)
        break over = false unless c == 0
      end
      c = DONE.equal?(y = other.pull) ? 0 : (other.toss(y); -1) if over
      done = true
      Rust.in_spite([other, self], &:release)
      c
    ensure
      Rust.in_spite([self, other], &:release) unless done
    end

    # Where lengths can be trusted, different ones are all it takes.
    def eq(other)
      return compare(other) { |x, y| Rust.eq(x, y) ? 0 : 1 } == 0 unless trusted? && other.trusted? && hint[1] != other.hint[1]
      Rust.in_spite([other, self], &:release)
      false
    end
    def cmp(other) = Ordering.of(compare(other) { |x, y| x <=> y })
    def partial_cmp(other) = (c = compare(other) { |x, y| Rust.order(x, y) }) ? Some[Ordering.of(c)] : None

    # On ties Rust's max keeps the last element and min keeps the first.
    def best(worse)
      out = head
      return None if DONE.equal?(out)
      use_up(-> { toss(out) }) do |x|
        c = Rust.or_toss(self, x) { yield(out, x) }
        x, out = out, x if c == worse || (c == 0 && worse < 0)
        # If this panics, the better one is what a function was about to return, and those rustc forgets.
        kept, out = out, DONE
        toss(x)
        out = kept
      end
      Some[out]
    end

    def max = best(-1) { |a, b| Rust.lt?(b, a) ? 1 : -1 }
    def min = best(1) { |a, b| Rust.lt?(b, a) ? 1 : -1 }

    def partition(into = nil, other = into)
      yes, no = parts(into), parts(other)
      use_up { |x| ((@owned ? Rust.or_toss(self, x) { yield x } : yield(x)) ? yes : no) << x }
      into ? Tuple[gathered(yes, into), gathered(no, other)] : Tuple[yes, no]
    rescue StandardError
      [no, yes].grep(::Array) { |list| list.each { |x| toss(x) } }
      raise
    end

    def parts(how) = how.is_a?(Filled) ? how : []
    def gathered(list, how) = list.equal?(how) ? how.list : Iter.of(list).gather(how)

    # ---- collecting ----

    # Into what a method of ours makes, or the program's own from_iter.
    def gather(how) = how.is_a?(::Proc) ? how.(self) : public_send(*how)

    def to_h
      Rust.fits_table(hint[0], 8)
      out = {}
      safely(out) do |k, v|
        toss(Tuple[k, out[k]]) if @owned && out.key?(k)
        out[k] = v
      end
    end

    # Whatever stops a collection halfway, a panicking `==` say, drops what it had so far.
    def safely(sofar)
      use_up do |x|
        yield x
      rescue StandardError
        parts = @owned.is_a?(::Array) ? @owned : [@owned, @owned]
        sofar.is_a?(::Hash) ? [1, 0].each { |i| Rust.drop_parts(x[i], parts[i]) if parts[i] } : toss(x)
        raise
      end
      sofar
    rescue StandardError
      sofar.each { |*x| toss(sofar.is_a?(Hash) ? Tuple[*x[0]] : x[0]) } if @owned
      raise
    end

    def fill(table) = Rust.fits_table(hint[0], 8) && table.is_a?(HashTable) ? table.merge!(self) : table.merge(self)
    def to_set = Rust.fits_table(hint[0], 8) && Set.new.then { |s| safely(s) { |x| s.add?(x) || toss(x) } }

    def whole
      yield(all = to_a)
    rescue StandardError
      all&.each { |x| toss(x) }
      raise
    end

    # ---- the rest ----

    def rest_array = deep_dup.to_a
    def rest_string = rest_array.map { |x| x.is_a?(::Integer) ? x.chr : x }.join
    alias into_slice rest_array

    def to_s = rest_string # char::to_uppercase() can be printed
    def fmt(f) = f.write_str(rest_string) # and is never padded
    def fmt_debug(f) = f.debug_tuple("Iter").field(rest_array).finish

    # Cloning an iterator clones its position, not what it borrows.
    def deep_dup
      raise Panic, "Verneuil cannot clone this iterator" if @pull
      dup.tap { |it| it.fork }
    end

    def fork
      made = []
      instance_variables.each do |v|
        x = instance_variable_get(v)
        instance_variable_set(v, made.unshift(x.deep_dup)[0]) if x.is_a?(Iter) || x.is_a?(Proc)
      end
    rescue StandardError
      Rust.in_spite(made.grep(Iter), &:release)
      raise
    end

    # `*iter = other`. One of the same kind becomes the other; any other kind only passes things on to a copy of it from now on. (That is
    # dear: each time an object gets methods of its own, a JIT starts over with whatever it knew about those.)
    def replace(other)
      other = other.instance_variable_get(:@it) while other.is_a?(ByRef::Replaced)
      if other.instance_of?(self.class) && singleton_methods(false).empty? && other.singleton_methods(false).empty?
        (instance_variables - other.instance_variables).each { |iv| remove_instance_variable(iv) unless iv.start_with?("@mem") || iv.equal?(:@part) }
        other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.start_with?("@mem") || iv.equal?(:@part) }
      else
        @it = other.clone
        extend(ByRef::Replaced)
      end
      self
    end

    # (`iter.by_ref().take(2)` in a program where nobody could tell lets go of what `iter` is, and that is not gone yet.)
    def drop_once(x)
      gone, @gone = @gone, true
      Rust.drop(x) unless gone
    end

    # Drops what is left of it.
    # Here and below: if dropping one panics, the others are dropped all the same.
    def release
      done = !@owned || @pull
      each { |x| toss(x) } unless done
      done = true
    ensure
      release unless done
    end
  end

  # ---- where items come from ----

  class ArrayIter < Iter
    # `mine`: the items belong to the iterator, so cloning it clones them.
    def initialize(array, mine = false)
      @a = array
      @i = 0
      @j = array.size
      @mine = mine
    end

    def pull = @i < @j ? @a[(@i += 1) - 1] : DONE
    def pull_back = @j > @i ? @a[@j -= 1] : DONE
    def left = @j - @i
    def hint = [@j - @i, @j - @i]
    def trusted? = true
    def indexed? = !@owned && (@mine ? :mostly : true) # (never if the items have a destructor)

    # A tight loop for the common case. It advances the same `@i`, so breaking out is safe.
    def each
      a = @a
      while (i = @i) < @j
        @i = i + 1
        yield a[i]
      end
    end

    def nth_item(n)
      return super if @owned
      @i = n < @j - @i ? @i + n : @j
      pull
    end

    def nth_back_item(n)
      return super if @owned
      @j = n < @j - @i ? @j - n : @i
      pull_back
    end

    def advance_back(n)
      return super unless at_once?
      n = (all = n) > left ? left : n
      @j -= n
      Rust.in_spite((0...n).to_a) { |k| toss(@a[@j + k]) } if @owned
      all - n
    end

    # Do the items lie side by side, so that many of them can be dropped by one call?
    def at_once? = true
    def simple? = instance_of?(ArrayIter) || instance_of?(CharsIter)
    def rest_array = @a.is_a?(::Array) ? @a[@i, @j - @i] : @a.to_a[@i, @j - @i]
    def into_slice = (@list || @a).slice_mut(@i...@j)
    # `array` is a copy of this list, which into_slice has to go back to.
    def over(list) = (@list = list; self)

    def to_a
      return super if @owned || !simple?
      rest_array.tap { @i = @j }
    end

    def fork
      @a, @i, @j = rest_array.deep_dup, 0, @j - @i if @mine || @owned
    end

    def release = toss_rest

    def toss_rest
      return unless @owned
      while @i < @j
        @i += 1
        toss(@a[@i - 1])
      end
    ensure
      toss_rest if @owned && @i < @j
    end

    def in_place? = @owned && !@fixed && (@sized || true)
  end

  # An array's worth of items whose Rust original does not know its length so well.
  class VagueIter < ArrayIter
    def initialize(array, least = nil, most = nil)
      super(array)
      @least = least
      @most = most
    end

    # HashMap's: the length is known, but not to be trusted.
    def self.exact(array) = new(array, ->(n) { n }, ->(n) { n })
    def hint = [@least ? @least.(left) : 0, @most&.(left)]
    def trusted? = false
    def indexed? = false
    def at_once? = false
  end

  # Items worked out on demand from their position.
  class ViewIter < ArrayIter
    attr_writer :rest # the list, and from where to where something is left over

    def initialize(count, &item)
      @f = item
      @i = 0
      @j = count
      nil
    end

    def pull = @i < @j ? @f.call((@i += 1) - 1) : DONE
    def pull_back = @j > @i ? @f.call(@j -= 1) : DONE
    def indexed? = true
    def rest_array = (@i...@j).map(&@f)
    def fork = nil
    def count = @owned ? super : (@j - @i).tap { @i = @j }
    def remainder = @rest[0].view(*@rest[1..])

    def each
      yield @f.call((@i += 1) - 1) while @i < @j
    end

    def toss_rest
      toss(pull) while @owned && @i < @j
    ensure
      toss_rest if @owned && @i < @j
    end
  end

  # Exact length, but not a slice: maps, sets, lists, options.
  class ListIter < ArrayIter
    def at_once? = false
    def count = @owned ? super : left.tap { @i = @j }
    def indexed? = false
  end

  class RangeIter < Iter
    def initialize(lo, hi, closed = false)
      @i = lo
      @j = hi
      @closed = closed
    end

    def pull = @j && @i >= @j ? DONE : (@i += 1) - 1
    def pull_back = @j > @i ? @j -= 1 : DONE
    def hint = @j && (n = @j > @i ? @j - @i : 0) <= ENDLESS[0] ? [n, n] : ENDLESS
    def trusted? = true
    def indexed? = @j && !@closed

    def count
      return super unless @j
      hint[1] || raise(Panic, +"count overflowed usize")
    end

    def each
      yield((@i += 1) - 1) while @j.nil? || @i < @j
    end

    def nth_item(n)
      @i = @j ? [@i + n, [@i, @j].max].min : @i + n
      pull
    end

    def item(i) = i

    # What is left, as a range again.
    def now = Rust.range(item(@i), @j && item(@closed ? @j - 1 : @j), !@closed && !@j.nil?)

    def nth_back_item(n)
      @j = [@j - n, [@i, @j].min].max
      pull_back
    end
  end

  # From some number of a type on, for as long as that has more.
  class CountIter < RangeIter
    # `wraps`: where nobody checks for overflow, it starts again at the least number of the type.
    def initialize(lo, all, wraps) = (super(lo, nil); @all, @max, @wraps = all, all.end, wraps)

    def pull
      return super if @i < @max
      return Rust.panic_in("core/src/iter/range.rs:548:1", "attempt to add with overflow") unless @wraps
      x = (@i - @all.begin) % (@max - @all.begin + 1) + @all.begin
      @i = x == @max ? @all.begin : x + 1
      x
    end

    def each = (yield pull while true)
  end

  # Ranges of chars skip the surrogates.
  class CharRangeIter < RangeIter
    def initialize(lo, hi, closed)
      @open = !hi
      lo, hi = [lo, hi || :"\u{10FFFF}"].map { |c| c.ord < 0xD800 ? c.ord : c.ord - 0x800 }
      super(lo, closed ? hi + 1 : hi, closed)
    end

    def hint = @open ? ENDLESS : super
    def now = @open ? Rust.range(item(@i), nil) : super
    def nth_item(n) = @open ? (@i += n; pull) : super

    def item(i) = i.is_a?(::Integer) ? [i < 0xD800 ? i : i + 0x800].pack("U").to_sym : i

    # Without an end, what comes after the last one is asked for along with it.
    def pull
      Rust.panic_in("core/src/iter/range.rs:118:45", "overflow in `Step::forward`") if @open && @i >= @j - 1
      item(super)
    end

    def pull_back = item(super)
    def each = @open ? (yield pull while true) : super { |i| yield item(i) }
  end

  # The only structs that can be counted.
  class NonZeroRangeIter < RangeIter
    def initialize(lo, hi, type, closed)
      @kind = lo.class
      @open = !hi
      to = hi ? hi.deconstruct[0] : INT_RANGES[type].end
      super(lo.deconstruct[0], closed ? to + 1 : to, closed && !@open)
    end

    def hint = @open ? ENDLESS : super
    def now = @open ? Rust.range(item(@i), nil) : super

    def item(i) = @kind[i]

    # Without an end, what comes after the last one is asked for along with it.
    def pull
      Rust.panic_in("core/src/iter/range.rs:696:1", "attempt to add with overflow") if @open && @i >= @j - 1
      DONE.equal?(x = super) ? x : item(x)
    end

    def pull_back = DONE.equal?(x = super) ? x : item(x)
    def each = (yield pull while @open || @i < @j)
  end

  # chars() and friends: UTF-8 only knows roughly how many are left.
  class CharsIter < ArrayIter
    def hint
      bytes = 0
      @i.upto(@j - 1) { |i| bytes += (@a[i].is_a?(Tuple) ? @a[i][1] : @a[i]).name.bytesize }
      [(bytes + 3) / 4, bytes]
    end

    def count = left.tap { @i = @j }
    def trusted? = false
    def indexed? = false
  end

  class Repeat < Iter
    def initialize(x, &copy) = (@x, @copy = x, copy || :deep_dup.to_proc)
    def pull = @copy.(@x)
    alias pull_back pull
    def nth_item(_) = pull
    def nth_back_item(_) = pull
    def hint = ENDLESS
    def trusted? = true
    def fork = @x = pull
    def release = toss(@x)
    def count = raise(Panic, "iterator is infinite")
    alias last count
  end

  class Successors < Iter
    def initialize(first, f) = (@cur, @f = first, f)
    def hint = @cur.some? ? [1, nil] : [0, 0]
    def fork = (@cur = @cur.deep_dup; super)
    def release
      toss(@cur.unwrap) if @cur.some?
    ensure
      drop_once(@f)
    end

    def pull
      return DONE if @cur.none?
      x = @cur.unwrap
      @cur = @f.call(x)
      x
    end
  end

  # A type of the program's own that implements Iterator. `x` may be a cell holding one.
  class UserIter < Iter
    def initialize(x)
      @x = x
      @cell = x.is_a?(Cellular)
      @known = {}
    end

    def me = @cell ? @x.v : @x
    def ask(m, *args) = @cell && me.method(m).arity > args.size ? me.public_send(m, @x, *args) : me.public_send(m, *args)
    def can?(m) = @known.fetch(m) { @known[m] = me.respond_to?(m) }
    def pull = @cell ? ask(:next).unwrap_or(DONE) : @x.next.unwrap_or(DONE)
    def pull_back = ask(:next_back).unwrap_or(DONE)
    def hint = can?(:size_hint) ? ask(:size_hint).then { |lo, hi| [lo, hi.unwrap_or(nil)] } : super
    def nth_item(n) = can?(:nth) ? ask(:nth, n).unwrap_or(DONE) : super
    def nth_back_item(n) = can?(:nth_back) ? ask(:nth_back, n).unwrap_or(DONE) : super
    def left = can?(:len) ? ask(:len) : super
    def len = can?(:len) ? ask(:len) : super
    def fork = @x = @x.deep_dup
    def fused? = false
    def release = drop_once(@x)
  end

  # ---- adapters ----

  class Adapter < Iter
    def initialize(it, f = nil) = (@it, @f = it, f)
    def hint = @it.hint
    def release
      @it.release
    ensure
      drop_once(@f)
    end

    def forgets? = @it.forgets?
    def fused? = @it.fused?
    def folding_back = @it.folding_back

    # The closure that looks at each item. If it panics, the item it looked at is dropped.
    def tester = @owned ? method(:test) : @f
    def test(x) = @owned ? Rust.or_toss(self, x) { @f.call(x) } : @f.call(x)
  end

  class ByRef < Adapter
    module Proxy
      %i[pull pull_back hint left trusted? indexed? rest_array into_slice release remainder].each { |m| define_method(m) { @it.public_send(m) } }
      %i[nth_item nth_back_item advance advance_back next_if_eq].each { |m| define_method(m) { |x| @it.public_send(m, x) } }
      %i[each fold_each try_each back_each next_if next_if_map next_if_map_mut next_if_map_mut_ref].each { |m| define_method(m) { |&f| @it.public_send(m, &f) } }
      %i[peek peek_or_nil peek_mut peek_mut_ref look offset].each { |m| define_method(m) { @it.public_send(m) } }
      def replace(other) = (@it = other.dup; self)
      def dup = clone
    end

    # Whatever class this once was, all it has now is the other iterator.
    module Replaced
      include Proxy
      %i[to_a count last text start offset rest_slice in_place? simple? len].each { |m| define_method(m) { @it.public_send(m) } }
      def fork = @it = @it.deep_dup
    end

    include Proxy
    def folding_back = nil
    def indexed? = false
    def fold_each(&) = @it.try_each(&)
    def release = nil
  end

  class Map < Adapter
    def in_place? = @it.in_place?
    def pull = DONE.equal?(x = @it.pull) ? x : @f.call(x)
    def pull_back = DONE.equal?(x = @it.pull_back) ? x : @f.call(x)
    def trusted? = @it.trusted?
    def indexed? = @it.indexed?

    def each
      f = @f
      @it.each { |x| yield f.call(x) }
    end

    def fold_each
      f = @f
      @it.fold_each { |x| yield f.call(x) }
    end

    def try_each
      f = @f
      @it.try_each { |x| yield f.call(x) }
    end

    def back_each
      f = @f
      @it.back_each { |x| yield f.call(x) }
    end
  end

  class Cloned < Map
  end

  class Copied < Map
    def nth_item(n) = DONE.equal?(x = @it.nth_item(n)) ? x : x.deep_dup
    def nth_back_item(n) = DONE.equal?(x = @it.nth_back_item(n)) ? x : x.deep_dup
    def count = @it.count
    def rest_array = @it.rest_array
  end

  class Inspect < Adapter
    def in_place? = @it.in_place?
    def pull = @it.pull.tap { |x| tester.call(x) unless DONE.equal?(x) }
    def pull_back = @it.pull_back.tap { |x| tester.call(x) unless DONE.equal?(x) }
    def fold_each = (f = tester; @it.fold_each { |x| f.call(x); yield x })
    def try_each = (f = tester; @it.try_each { |x| f.call(x); yield x })
    def back_each = (f = tester; @it.back_each { |x| f.call(x); yield x })
  end

  class Filter < Adapter
    def in_place? = @it.in_place?
    def hint = [0, @it.hint[1]]
    def forgets? = @forgets || super

    def toss(x)
      @forgets = true
      super
      @forgets = false
    end

    def pull = try_each { |x| return x }.then { DONE }
    def pull_back = back_each { |x| return x }.then { DONE }

    # std asks how many there can be at most, and takes the program at its word.
    def count
      most = @it.hint[1]
      n = super
      Rust.panic_in("core/src/iter/adapters/filter.rs:243:17", "attempt to subtract with overflow") if most && n > most
      n
    end

    def fold_each
      f = tester
      @it.fold_each { |x| f.call(x) ? yield(x) : @owned && toss(x) }
    end

    def try_each
      f = tester
      @it.try_each { |x| f.call(x) ? yield(x) : @owned && toss(x) }
    end

    def back_each
      f = tester
      @it.back_each { |x| f.call(x) ? yield(x) : @owned && toss(x) }
    end
  end

  class FilterMap < Adapter
    def in_place? = @it.in_place?
    def hint = [0, @it.hint[1]]

    def pull = try_each { |x| return x }.then { DONE }
    def pull_back = back_each { |x| return x }.then { DONE }
    def fold_each = @it.fold_each { |x| yield x.unwrap if (x = @f.call(x)).some? }
    def try_each = @it.try_each { |x| yield x.unwrap if (x = @f.call(x)).some? }
    def back_each = @it.back_each { |x| yield x.unwrap if (x = @f.call(x)).some? }
  end

  class Flatten < Adapter
    # `each`: how long every inner iterator is, if they are arrays, or :maybe if they are options.
    def initialize(it, each)
      @it = (@steady = it.fused?) ? it : Fuse.new(it)
      @each = each
      @front, @rear = nil, nil # (in this order: a clone is made part by part)
    end

    def fused? = @steady

    def outer(x)
      return Rust.iter(x).tap { |it| it.owned ||= @owned } unless DONE.equal?(x)
      nil
    end

    def pull
      loop do
        if @front
          x = @front.pull
          return x unless DONE.equal?(x)
          end_of_front
        end
        next if (@front = outer(@it.pull))
        return DONE unless @rear
        x = @rear.pull
        end_of_rear if DONE.equal?(x)
        return x
      end
    end

    def pull_back
      loop do
        if @rear
          x = @rear.pull_back
          return x unless DONE.equal?(x)
          end_of_rear
        end
        next if (@rear = outer(@it.pull_back))
        return DONE unless @front
        x = @front.pull_back
        end_of_front if DONE.equal?(x)
        return x
      end
    end

    def hint
      a, b = @front&.hint || [0, 0], @rear&.hint || [0, 0]
      lo, hi = @it.hint
      return [0, hi] if @each == :maybe
      ends = a[1] && b[1] && a[1] + b[1]
      return [a[0] + b[0] + lo * @each, hi && ends && ends + hi * @each] if @each
      [a[0] + b[0], hi == 0 ? ends : nil]
    end

    def advance(n)
      old = nil
      loop do
        return 0 if @front && (n = @front.advance(n)) == 0
        end_of_front unless old
        old, @front = @front, outer(@it.pull)
        old&.release
        break unless @front
        old = true
      end
      return n unless @rear
      return 0 if (n = @rear.advance(n)) == 0
      end_of_rear
      n
    end

    def advance_back(n)
      old = nil
      loop do
        return 0 if @rear && (n = @rear.advance_back(n)) == 0
        end_of_rear unless old
        old, @rear = @rear, outer(@it.pull_back)
        old&.release
        break unless @rear
        old = true
      end
      return n unless @front
      return 0 if (n = @front.advance_back(n)) == 0
      end_of_front
      n
    end

    # Of each part the last; and only then does the one before it go.
    def last
      out = DONE
      parts = lambda do |it|
        x = it.last
        next if x.none?
        old, out = out, x.unwrap
        toss(old)
      end
      front, @front = @front, nil
      parts.(front) if front
      @it.fold_each { |x| parts.(outer(x)) }
      @it.release
      rear, @rear = @rear, nil
      parts.(rear) if rear
      DONE.equal?(out) ? None : Some[out]
    rescue StandardError
      Rust.in_spite([-> { toss(out) }, method(:release)], &:call)
      raise
    end

    def trusted? = @each.is_a?(::Integer) && @it.trusted?
    def folding_back = @inner_first = :rear
    def release
      order = @inner_first == :rear ? [@rear, @it, @front] : @inner_first ? [@front, @it, @rear] : [@it, @front, @rear]
      Rust.in_spite(order.compact, &:release)
    end

    def end_of_front = (it, @front = @front, nil; it&.release)
    def end_of_rear = (it, @rear = @rear, nil; it&.release)
    # Whoever takes all of it holds the iterator that is being worked on, and lets go of that first.
    def fold_each(&)
      @front&.fold_each(&)
      end_of_front
      @it.fold_each { |x| (@front = outer(x)).fold_each(&); end_of_front }
      @rear&.fold_each(&)
      end_of_rear
    rescue StandardError
      @inner_first = true
      raise
    end

    # Whoever may stop puts it where the last one was, which goes only then.
    def try_each(&)
      @front&.try_each(&)
      end_of_front
      @it.try_each { |x| (old, @front = @front, outer(x)); old&.release; @front.try_each(&) }
      end_of_front
      @rear&.try_each(&)
      end_of_rear
    end

    def back_each(&)
      @rear&.back_each(&)
      end_of_rear
      @it.folding_back if @inner_first == :rear
      @it.back_each { |x| (old, @rear = @rear, outer(x)); old&.release; @rear.back_each(&) }
      end_of_rear
      @front&.back_each(&)
      end_of_front
    end
  end

  class Enumerate < Adapter
    def in_place? = @it.in_place?
    def initialize(it) = (@it, @n = it, 0; nil)
    def pull = DONE.equal?(x = @it.pull) ? x : Tuple[(@n += 1) - 1, x]
    def pull_back = DONE.equal?(x = @it.pull_back) ? x : Tuple[@n + @it.left, x]
    def advance(n) = @it.advance(n).tap { |lacks| @n += n - lacks }
    def advance_back(n) = @it.advance_back(n)
    def nth_back_item(n) = DONE.equal?(x = @it.nth_back_item(n)) ? x : Tuple[@n + @it.left, x]
    def count = @it.count
    def trusted? = @it.trusted?
    def indexed? = @it.indexed?

    def nth_item(n)
      x = @it.nth_item(n)
      return x if DONE.equal?(x)
      @n += n + 1
      Tuple[@n - 1, x]
    end

    def each = @it.each { |x| yield Tuple[(@n += 1) - 1, x] }
    def fold_each = @it.fold_each { |x| yield Tuple[(@n += 1) - 1, x] }
    def try_each = @it.try_each { |x| yield Tuple[(@n += 1) - 1, x] }

    def back_each
      n = @n + @it.left
      @it.back_each { |x| yield Tuple[n -= 1, x] }
    end
  end

  class Zip < Iter
    def initialize(a, b)
      @a, @b = a, b
      x, y = a.indexed?, b.indexed?
      @indexed = x && y && (x == true ? y : x)
    end

    def in_place? = @a.in_place?
    def trusted? = @a.trusted? && @b.trusted?
    def indexed? = @indexed
    def fused? = @a.fused? && @b.fused?
    def release
      @a.release
    ensure
      @b.release
    end

    def pull
      return DONE if @indexed == true && @b.left == 0
      x = @a.pull
      return x if DONE.equal?(x)
      y = @a.owned ? Rust.or_toss(@a, x) { @b.pull } : @b.pull
      return Tuple[x, y] unless DONE.equal?(y)
      @a.toss(x)
      y
    end

    def pull_back
      return DONE if @indexed == true && hint[0] == 0
      extra = @a.left - @b.left
      extra.times { @a.toss(@a.pull_back) }
      (-extra).times { @b.toss(@b.pull_back) }
      return pull if @indexed == true && @b.left == 1 # std takes them by number, and Skip knows the first one
      x = @a.pull_back
      y = Rust.or_toss(@a, x) { @b.pull_back }
      DONE.equal?(x) ? x : Tuple[x, y]
    end

    def hint
      (a, m), (b, n) = @a.hint, @b.hint
      [a < b ? a : b, m && n ? [m, n].min : m || n]
    end

    # Where std trusts the lengths it counts first, so the longer one is not asked for an item too many.
    def fold_each(&f)
      return each(&f) unless (@indexed || trusted?) && (n = hint[1])
      return n.times { yield Tuple[@a.pull, @b.pull] } unless @a.owned
      n.times { yield Tuple[x = @a.pull, Rust.or_toss(@a, x) { @b.pull }] }
    end
  end

  class Rev < Adapter
    def pull = @it.pull_back
    def pull_back = @it.pull
    def nth_item(n) = @it.nth_back_item(n)
    def nth_back_item(n) = @it.nth_item(n)
    def advance(n) = @it.advance_back(n)
    def advance_back(n) = @it.advance(n)
    def trusted? = @it.trusted?
    def left = @it.left
    def fold_each(&)
      @it.folding_back
      @it.back_each(&)
    end

    def folding_back = @by_value = true

    def try_each(&) = @it.back_each(&)
    def back_each(&) = @by_value ? @it.fold_each(&) : @it.try_each(&)
  end

  class Take < Adapter
    def in_place? = @it.in_place?
    def initialize(it, n) = (@it, @n = it, n)
    def pull = @n > 0 ? (@n -= 1; @it.pull) : DONE
    def trusted? = @it.trusted?
    def fold_each(&) = try_each(&)

    def try_each
      return if @n == 0
      @it.try_each do |x|
        @n -= 1
        yield x
        break if @n == 0
      end
    end

    def nth_item(n)
      return (@n -= n + 1; @it.nth_item(n)) if @n > n
      toss(@it.nth_item(@n - 1)) if @n > 0
      @n = 0
      DONE
    end

    def advance(n)
      past = (most = n < @n ? n : @n) - @it.advance(most)
      @n -= past
      n - past
    end

    def count
      return (release; 0) if @n == 0
      n = @n - Rust.or_drop(-> { release }) { @it.advance(@n) }
      release
      n
    end

    # (std counts what it takes no more here.)
    def back_each(&)
      return if @n == 0
      if (more = extra) > 0
        return if DONE.equal?(x = @it.nth_back_item(more - 1))
        toss(x)
      end
      @it.back_each(&)
    end

    # So many more than it takes are there.
    def extra = (n = @it.left - @n) > 0 ? n : 0

    def pull_back
      return DONE if @n == 0
      more = extra
      @n -= 1
      @it.nth_back_item(more)
    end

    def nth_back_item(n)
      if @n > n
        more = extra + n
        @n -= n + 1
        return @it.nth_back_item(more)
      end
      toss(@it.nth_back_item(@it.left - 1)) if @it.left > 0
      DONE
    end

    def advance_back(n)
      past = n - @it.advance_back(extra + n)
      @n -= past
      n - past
    end

    def hint
      return [0, 0] if @n == 0
      lo, hi = @it.hint
      [lo < @n ? lo : @n, hi && hi < @n ? hi : @n]
    end
  end

  class Skip < Adapter
    def in_place? = @it.in_place?
    def initialize(it, n) = (@it, @n = it, n)
    def pull = @n > 0 ? nth_item(0) : @it.pull
    def nth_item(n) = (k, @n = @n, 0; @it.nth_item(k + n))
    def pull_back = left > 0 ? @it.pull_back : DONE
    def hint = @it.hint.then { |lo, hi| [lo > @n ? lo - @n : 0, hi && (hi > @n ? hi - @n : 0)] }
    def trusted? = @it.indexed? == true
    def indexed? = @it.indexed?

    def nth_back_item(n)
      have = left
      return @it.nth_back_item(n) if n < have
      toss(@it.nth_back_item(have - 1)) if have > 0
      DONE
    end

    def advance(n)
      past = @n + n - @it.advance(@n + n)
      n -= past - @n if past > @n
      @n = past < @n ? @n - past : 0
      n
    end

    def advance_back(n)
      most = n < left ? n : left
      @it.advance_back(most)
      n - most
    end

    def fold_each(&) = skipped && @it.fold_each(&)
    def try_each(&) = skipped && @it.try_each(&)
    # As many as there are before those that are skipped.
    def back_each
      n = left
      @it.back_each { |x| n -= 1; yield x; break if n == 0 } if n > 0
    end

    def last = skipped_or_dropped ? @it.last : (release; None)
    def count = skipped_or_dropped ? @it.count : (release; 0)

    def skipped_or_dropped = Rust.or_drop(-> { release }) { skipped }
    def skipped
      return true if @n == 0
      k, @n = @n, 0
      return false if DONE.equal?(x = @it.nth_item(k - 1))
      toss(x)
      true
    end
  end

  class StepBy < Adapter
    def initialize(it, n)
      @it = it
      @step = n
      @first = true
    end

    def pull = @it.nth_item(@first ? (@first = false; 0) : @step - 1)
    def trusted? = @it.indexed? == true

    def nth_item(n)
      if @first
        @first = false
        x = @it.pull
        return x if DONE.equal?(x) || n == 0
        toss(x)
        n -= 1
      end
      return @it.nth_item((n + 1) * @step - 1) if (n + 1) * @step < 1 << 64
      far(n)
    end

    # In steps that a usize can say. Somebody's own iterator sees them.
    def far(n)
      most = (1 << 64) - 1
      step = @step
      if n == most
        x = @it.nth_item(step - 1)
        return x if DONE.equal?(x)
        toss(x)
      else
        n += 1
      end
      until n * step <= most
        by_n, by_step = most / n * n, most / step * step
        by_n > by_step ? step -= most / n : n -= most / step
        x = @it.nth_item([by_n, by_step].max - 1)
        return x if DONE.equal?(x)
        toss(x)
      end
      @it.nth_item(n * step - 1)
    end

    def last_gap
      extra = @it.left % @step
      @first ? (extra == 0 ? @step - 1 : extra - 1) : extra
    end

    def pull_back = @it.nth_back_item(last_gap)
    def nth_back_item(n) = @it.nth_back_item(n * @step + last_gap)
    def hint = @it.hint.map { |n| n && (@first ? (n + @step - 1) / @step : n / @step) }
  end

  class Chain < Iter
    def initialize(a, b)
      @a, @b = a, b
      # (Also when one of them is gone.)
      @sure = a.trusted? && b.trusted?
      @steady = a.fused? && b.fused?
    end

    def pull
      if @a
        x = @a.pull
        return x unless DONE.equal?(x)
        end_of_a
      end
      @b ? @b.pull : DONE
    end

    def pull_back
      if @b
        x = @b.pull_back
        return x unless DONE.equal?(x)
        end_of_b
      end
      @a ? @a.pull_back : DONE
    end

    def hint
      return (@a || @b)&.hint || [0, 0] unless @a && @b
      (a, m), (b, n) = @a.hint, @b.hint
      [[a + b, ENDLESS[0]].min, m && n && m + n]
    end

    def advance(n)
      if @a
        return 0 if (n = @a.advance(n)) == 0
        end_of_a
      end
      @b ? @b.advance(n) : n
    end

    def advance_back(n)
      if @b
        return 0 if (n = @b.advance_back(n)) == 0
        end_of_b
      end
      @a ? @a.advance_back(n) : n
    end

    def nth_item(n)
      if @a
        n = @a.advance(n)
        x = n == 0 ? @a.pull : DONE
        return x unless DONE.equal?(x)
        end_of_a
      end
      @b ? @b.nth_item(n) : DONE
    end

    def nth_back_item(n)
      if @b
        n = @b.advance_back(n)
        x = n == 0 ? @b.pull_back : DONE
        return x unless DONE.equal?(x)
        end_of_b
      end
      @a ? @a.nth_back_item(n) : DONE
    end

    # One that is through is dropped, with whatever it did not give out: `rev().take(2)` leaves the rest.
    def end_of_a = (a, @a = @a, nil; a&.release)
    def end_of_b = (b, @b = @b, nil; b&.release)
    def trusted? = @sure
    def fused? = @steady
    def folding_back = (@back_first = true; @b&.folding_back)

    def last
      x = Rust.or_drop(-> { release }) { @a ? @a.last : None }
      y = Rust.or_drop(-> { toss(x.unwrap) if x.some? }) { @b ? @b.last : None }
      return x if y.none?
      toss(x.unwrap) if x.some?
      y
    end

    def release = Rust.in_spite((@back_first ? [@b, @a] : [@a, @b]).compact, &:release)

    def fold_each(&)
      @a&.fold_each(&)
      end_of_a
      @b&.fold_each(&)
    end

    def try_each(&)
      @a&.try_each(&)
      end_of_a
      @b&.try_each(&)
    end

    def back_each(&)
      @b&.back_each(&)
      end_of_b
      @a&.folding_back if @back_first
      @a&.back_each(&)
    end
  end

  class Cycle < Iter
    def initialize(it) = (@orig, @it = Rust.or_drop(-> { it.release }) { it.deep_dup }, it)
    def release = Rust.in_spite([@orig, @it], &:release)

    def pull
      x = @it.pull
      return x unless DONE.equal?(x)
      again
      @it.pull
    end

    # What the last round did not give out goes when the next one is there.
    def again
      old, @it = @it, @orig.deep_dup
      old.release
    end

    def advance(n)
      n = @it.advance(n)
      while n > 0
        again
        return n if (lacks = @it.advance(n)) == n
        n = lacks
      end
      n
    end

    def try_each(&f)
      @it.try_each(&f)
      again
      some = false
      @it.try_each { |x| some = true; yield x }
      loop { again; @it.try_each(&f) } if some
    end

    def hint
      lo, hi = @orig.hint
      lo == 0 ? [0, hi == 0 ? 0 : nil] : ENDLESS
    end
  end

  class Peekable < Adapter
    # `mine`: the item peeked at belongs to this iterator, so a clone needs its own.
    def initialize(it, mine) = (@it, @mine, @peeked = it, mine, nil)
    def look = (@peeked ||= [@it.pull])[0]
    def peek = DONE.equal?(x = look) ? None : Some[x]
    def peek_or_nil = DONE.equal?(x = look) ? nil : x
    alias peek_mut peek
    def peek_mut_ref = peek.map { IndexRef.new(@peeked, 0) }
    def held = @peeked && !DONE.equal?(@peeked[0]) ? 1 : 0
    def trusted? = @it.trusted?

    def pull
      return @it.pull unless @peeked
      x, @peeked = @peeked[0], nil
      x
    end

    def pull_back
      return @it.pull_back unless @peeked
      return DONE if DONE.equal?(@peeked[0])
      x = @it.pull_back
      return x unless DONE.equal?(x)
      x, @peeked = @peeked[0], [DONE] # that there is nothing more is known now
      x
    end

    %i[each fold_each try_each].each do |how|
      define_method(how) do |&f|
        if @peeked
          next if DONE.equal?(x = pull)
          f.call(x)
        end
        @it.public_send(how, &f)
      end
    end

    def folding_back = (@by_value = true; super)

    # The one peeked at is out of its place while the others are asked.
    def back_each(&)
      return @it.back_each(&) unless @peeked
      return @peeked = nil if held == 0
      out, @peeked = @peeked, nil
      begin
        @it.back_each(&)
        @it.release if @by_value # `rfold` has used it up before it comes to the one that was peeked at
        done = true
      rescue StandardError
        out = toss(out[0]) unless @by_value
        raise
      ensure
        @peeked = out unless done
      end
      yield out[0]
    end

    def nth_item(n)
      return @it.nth_item(n) unless @peeked
      x = pull
      return x if n == 0 || DONE.equal?(x)
      Rust.or_toss(self, x) { @it.nth_item(n - 1) }.tap { toss(x) }
    end

    def last
      return @it.last unless @peeked
      x = pull
      return (release; None) if DONE.equal?(x)
      y = Rust.or_toss(self, x) { @it.last }
      y.some? ? (toss(x); y) : Some[x]
    end

    def count
      return @it.count unless @peeked
      x = pull
      return (release; 0) if DONE.equal?(x)
      1 + Rust.or_toss(self, x) { @it.count }.tap { toss(x) }
    end

    def hint
      return @it.hint unless @peeked
      return [0, 0] if held == 0
      lo, hi = @it.hint
      [lo + 1, hi && hi + 1]
    end

    def next_if
      x = pull
      return Some[x] if !DONE.equal?(x) && Rust.or_toss(self, x) { yield(x) }
      @peeked = [x]
      None
    end

    def next_if_eq(x) = next_if { |y| y == x }

    def next_if_map
      return None if DONE.equal?(x = look)
      @peeked = nil
      r = yield(x)
      return r.ok if r.ok?
      @peeked = [r.unwrap_err]
      None
    end

    def next_if_map_mut
      return None if DONE.equal?(look)
      r = yield(@peeked[0])
      @peeked = nil if r.some?
      r
    end

    def next_if_map_mut_ref = next_if_map_mut { yield(IndexRef.new(@peeked, 0)) }

    def fork
      super
      @peeked &&= [@mine ? @peeked[0].deep_dup : @peeked[0]]
    end

    def release
      super
    ensure
      x, @peeked = held > 0 ? @peeked[0] : DONE, nil
      toss(x)
    end
  end

  class Fuse < Adapter
    def initialize(it) = (@it, @sure = it, it.trusted?)
    def forgets? = !!@it&.forgets?
    def pull
      return DONE unless @it
      finish if DONE.equal?(x = @it.pull)
      x
    end

    def pull_back
      return DONE unless @it
      finish if DONE.equal?(x = @it.pull_back)
      x
    end

    def advance(n)
      return n unless @it
      @it.advance(n).tap { |lacks| finish if lacks > 0 }
    end

    def advance_back(n)
      return n unless @it
      @it.advance_back(n).tap { |lacks| finish if lacks > 0 }
    end

    def nth_item(n) = @it ? @it.nth_item(n).tap { |x| finish if DONE.equal?(x) } : DONE
    def nth_back_item(n) = @it ? @it.nth_back_item(n).tap { |x| finish if DONE.equal?(x) } : DONE
    def last = @it ? @it.last : None
    def count = @it ? @it.count : 0
    def finish = @it&.fused? || (it, @it = @it, nil; it&.release)
    def fused? = true
    def hint = @it ? @it.hint : [0, 0]
    def trusted? = @sure
    def folding_back = @it&.folding_back
    def release = @it&.release
    def fold_each(&) = (@it&.fold_each(&); finish)
    def try_each(&) = (@it&.try_each(&); finish)
    def back_each(&) = (@it&.back_each(&); finish)
  end

  class TakeWhile < Adapter
    def in_place? = @it.in_place?
    def hint = @over ? [0, 0] : [0, @it.hint[1]]

    def pull
      return DONE if @over || DONE.equal?(x = @it.pull)
      return x if test(x)
      @over = true
      toss(x)
      DONE
    end

    def fold_each(&) = try_each(&)

    def try_each
      @over || @it.try_each do |x|
        next yield(x) if test(x)
        @over = true
        toss(x)
        break
      end
    end
  end

  class SkipWhile < Adapter
    def in_place? = @it.in_place?
    def hint = [0, @it.hint[1]]

    def pull
      from_start { |x| return x }
      DONE
    end

    def from_start
      @it.try_each do |x|
        next toss(x) if !@started && test(x)
        @started = true
        yield x
      end
    end

    def fold_each(&) = after(:fold_each, &)
    def try_each(&) = after(:try_each, &)

    def after(how, &)
      unless @started
        return if DONE.equal?(x = pull)
        yield x
      end
      @it.public_send(how, &)
    end
  end

  # map_while and scan. A scan has some state, which its closure may get as a cell.
  class MapWhile < Adapter
    def in_place? = @it.in_place?
    def initialize(it, f, state = nil, by_cell = false) = (@it, @f, @state, @by_cell = it, f, state, by_cell)
    def hint = [0, @it.hint[1]]
    def pull = DONE.equal?(x = @it.pull) ? x : ask(x).unwrap_or(DONE)
    def fused? = false
    def ask(x) = @state ? @f.call(@by_cell ? @state : @state.v, x) : @f.call(x)
    def fold_each(&) = try_each(&)
    def try_each = @it.try_each { |x| (x = ask(x)).some? ? yield(x.unwrap) : break }
    def fork = (super; @state &&= @state.deep_dup)
    def release
      super
    ensure
      how, @holding = @holding, nil
      Rust.drop_parts(@state.v, how) if how
    end
  end

  # ---- collections Ruby does not have ----

  # Two sorted arrays. Everything goes by the keys' order, as in Rust: `==` and `hash` are never asked.
  class BTreeMap
    include Comparable
    attr_reader :ks, :vs

    # Sorted by order, then thinned out by equality, of which the last wins.
    def self.from(pairs, &) = new.tap { |m| m.load(pairs.to_a, &) }

    def initialize = (@ks, @vs, @rooted = [], [], nil)
    attr_accessor :rooted # std's tree keeps its root when the last key goes, and then refuses `range(5..1)`

    # A set sorts its items with `<`, a map its keys with cmp.
    def load(pairs, set = false)
      ks = pairs.map { |k, _| k }
      by_lt = set && Rust.orders_differ?
      sorted = !by_lt && ks.each_cons(2).all? { |a, b| (a <=> b) < 0 }
      unless sorted
        pairs = by_lt ? ks.stable_sort!.map { |k| [k, nil] } : pairs.dup.stable_sort_by_key!(&:first)
        pairs, twice = pairs.each_with_index.partition { |(k, _), i| i + 1 == pairs.size || Rust.ne(k, pairs[i + 1][0]) }.map { |some| some.map(&:first) }
        twice.each { |pair| yield pair } if block_given?
        ks = pairs.map(&:first)
      end
      @ks, @vs = ks, pairs.map { |_, v| v }
    end

    # Where the key is, or where it would go.
    def spot(k)
      n = @ks.size
      return n if n == 0 || NOT_STORED.equal?(k) || (@ks[-1] <=> k) < 0
      @ks.bsearch_index { |x| (x <=> k) >= 0 }
    end

    def find(k) = (i = spot(k)) < @ks.size && (@ks[i] <=> k) == 0 ? i : nil

    def []=(k, v)
      i = spot(k)
      if i < @ks.size && (@ks[i] <=> k) == 0
        @vs[i] = v
      else
        @ks.insert(i, k)
        @vs.insert(i, v)
      end
    end

    def insert(k, v)
      i = spot(k)
      if i < @ks.size && (@ks[i] <=> k) == 0
        old, @vs[i] = @vs[i], v
        return Some[old]
      end
      @ks.insert(i, k)
      @vs.insert(i, v)
      None
    end

    def keys = @ks
    def size = @ks.size
    def empty? = @ks.empty?
    def pair(i) = Tuple[@ks[i], @vs[i]]
    def pair_ref(i) = Tuple[@ks[i], @vs.ref_at(i)]
    def to_a = Array.new(size) { |i| pair(i) }
    def each = @ks.each_index { |i| yield [@ks[i], @vs[i]] }
    def iter = PairIter.new(self, 0, size)
    def [](k) = (i = find(k)) && @vs[i]
    def fetch(k) = (i = find(k)) ? @vs[i] : raise(Panic, "no entry found for key")
    def key?(k) = !find(k).nil?
    def get(k) = (i = find(k)) ? Some[@vs[i]] : None
    def ref_at(k) = @vs.ref_at(find(k))
    def get_key_value(k) = (i = find(k)) ? Some[pair(i)] : None
    def entry(k) = Entry.new(self, k)
    def first_pair = empty? ? None : Some[pair(0)]
    def last_pair = empty? ? None : Some[pair(size - 1)]
    def ==(other) = other.is_a?(BTreeMap) && @ks == other.ks && @vs == other.vs
    def <=>(other) = to_a <=> other.to_a
    def hash = to_a.hash
    alias eql? ==
    def clear = (initialize; nil)
    def dup = BTreeMap.new.replace(self)
    def deep_dup = BTreeMap.new.set(@ks.deep_dup, @vs.deep_dup)
    def replace(other) = set(other.ks.dup, other.vs.dup).tap { @rooted = other.rooted }
    def set(ks, vs) = (@ks, @vs = ks, vs; self)

    def merge!(other)
      other.each { |k, v| self[k] = v }
      self
    end

    # `toss` gets what goes, once it is out. If something panics, what nobody has looked at stays.
    def retain(toss = nil, &f) = retain_at(toss) { |i| f.(@ks[i], @vs[i]) }

    def retain_at(toss)
      kept = []
      i = 0
      while i < @ks.size
        stays = yield(i)
        i += 1
        stays ? kept << i - 1 : toss&.call(@ks[i - 1], @vs[i - 1])
      end
      nil
    ensure
      kept.concat((i...@ks.size).to_a)
      @rooted ||= i > 0
      set(@ks.values_at(*kept), @vs.values_at(*kept))
    end

    def self.refuse_span(k, what)
      line = [119, 110][k] + (what == "Map" ? 2 : 0)
      said = ["range start is greater than range end", "range start and end are equal and excluded"][k]
      Rust.panic_in("alloc/src/collections/btree/search.rs:#{line}:21", "#{said} in BTree#{what}")
    end

    def bounds(range) = range.is_a?(Tuple) ? range : [range.start_bound, range.end_bound]

    # Where to start for this left bound.
    def reach(lo)
      return 0 if lo.equal?(Bound::Unbounded)
      i = spot(lo.v)
      lo.is_a?(Bound::Excluded) && i < size && (@ks[i] <=> lo.v) == 0 ? i + 1 : i
    end

    def span(range, what = "Map")
      return [0, 0] if empty? && !@rooted
      lo, hi = bounds(range)
      if !lo.equal?(Bound::Unbounded) && !hi.equal?(Bound::Unbounded)
        c = lo.v <=> hi.v
        BTreeMap.refuse_span(0, what) if c > 0
        BTreeMap.refuse_span(1, what) if c == 0 && lo.is_a?(Bound::Excluded) && hi.is_a?(Bound::Excluded)
      end
      from = reach(lo)
      to = hi.equal?(Bound::Unbounded) ? size : spot(hi.v)
      to += 1 if hi.is_a?(Bound::Included) && to < size && (@ks[to] <=> hi.v) == 0
      [from, to < from ? from : to]
    end

    def range(r) = PairIter.new(self, *span(r), vague: true)
  end

  # Some of a BTreeMap's entries, in order.
  class PairIter < ViewIter
    def initialize(map, lo, hi, ref: false, vague: false)
      @i = lo
      @j = hi
      @vague = vague
      @f = map.method(ref ? :pair_ref : :pair)
    end

    def hint = @vague ? [0, nil] : super
    def trusted? = !@vague
    def indexed? = false

    def fork
      return unless @mine || @owned
      pairs = rest_array.deep_dup
      @f, @i, @j = pairs.method(:[]), 0, pairs.size
    end
  end

  class BTreeSet
    include Comparable
    attr_reader :m

    def initialize(items = [], &toss)
      @m = BTreeMap.new
      @m.load(items.to_a.map { |x| [x, nil] }, true) { |x, _| toss&.call(x) }
    end

    def insert(x) = @m.key?(x) ? false : (@m[x] = nil; true)
    def include?(x) = @m.key?(x)
    def get(x) = (i = @m.find(x)) ? Some[@m.ks[i]] : None

    def to_a = @m.ks.dup
    def each(&) = @m.ks.each(&)
    def iter = ListIter.new(@m.ks)
    def size = @m.size
    def empty? = @m.empty?
    def clear = @m.clear
    def merge(items) = items.each { |x| insert(x) }
    def first = @m.first_pair.map { |k, _| k }
    def last = @m.last_pair.map { |k, _| k }
    def retain(toss = nil) = @m.retain(toss) { |k, _| yield(k) }
    alias select! retain
    def adopt(m) = (@m = m; self)

    def range(r)
      lo, hi = @m.span(r, "Set")
      VagueIter.new(@m.ks[lo...hi])
    end
    def |(o) = BTreeSet.new(o.to_a + to_a)
    def &(o) = BTreeSet.new.adopt(@m.dup.tap { |m| m.retain { |k, _| o.include?(k) } })
    def -(o) = BTreeSet.new.adopt(@m.dup.tap { |m| m.retain { |k, _| !o.include?(k) } })
    def ^(o) = (self - o) | (o - self)
    def union(o) = VagueIter.new((self | o).to_a, ->(_) { [size, o.size].max }, ->(_) { size + o.size })
    def difference(o) = VagueIter.new((self - o).to_a, ->(_) { [size - o.size, 0].max }, ->(_) { size })
    def symmetric_difference(o) = VagueIter.new((self ^ o).to_a, nil, ->(_) { size + o.size })
    def deep_dup = BTreeSet.new.adopt(@m.deep_dup)
    def dup = BTreeSet.new.adopt(@m.dup)
    def replace(other) = adopt(other.m.dup)
    def ==(other) = other.is_a?(BTreeSet) && @m.ks == other.m.ks
    def <=>(other) = @m.ks <=> other.m.ks
    def hash = @m.ks.hash
    alias eql? ==
  end

  # A HashMap whose hasher the program chose. Its order is no secret in Rust, so this is hashbrown's
  # table, bucket for bucket: control bytes (here nil for empty, :gone, or 7 bits of hash), probed a
  # group at a time.
  class HashTable
    include Comparable
    WIDTH = RbConfig::CONFIG["host_cpu"].match?(/arm64|aarch64/) ? 8 : 16
    attr_reader :hasher, :size, :vs
    def hash_fn = @hash

    def self.buckets_for(n) = Rust.buckets_for(n)

    def self.room(buckets) = buckets <= 8 ? [buckets - 1, 0].max : buckets / 8 * 7

    def initialize(hasher, hash, capacity = 0)
      @hasher = hasher
      @hash = hash
      allot(HashTable.buckets_for(capacity))
    end

    def allot(buckets)
      @n = buckets
      @ctrl = Array.new(buckets + WIDTH)
      @ks = Array.new(buckets)
      @vs = Array.new(buckets)
      @size = 0
      @left = HashTable.room(buckets)
    end

    def hash_of(k) = @hash.(@hasher, k)

    def set_ctrl(i, tag)
      @ctrl[i] = tag
      @ctrl[((i - WIDTH) & (@n - 1)) + WIDTH] = tag
    end

    def probe(hash)
      at = hash & (@n - 1)
      step = 0
      loop do
        yield at
        step += WIDTH
        at = (at + step) & (@n - 1)
      end
    end

    def find(k, hash = hash_of(k))
      return nil if @size == 0
      tag = hash >> 57
      probe(hash) do |at|
        empty = false
        WIDTH.times do |d|
          c = @ctrl[at + d]
          empty ||= c.nil?
          next unless c == tag
          i = (at + d) & (@n - 1)
          return i if Rust.eq(k, @ks[i])
        end
        return nil if empty
      end
    end

    def vacancy(hash)
      probe(hash) do |at|
        d = (0...WIDTH).find { |j| !@ctrl[at + j].is_a?(::Integer) }
        next unless d
        i = (at + d) & (@n - 1)
        # In a table smaller than a group, what looked free may be padding.
        return @ctrl[i].is_a?(::Integer) ? (0...WIDTH).find { |j| !@ctrl[j].is_a?(::Integer) } : i
      end
    end

    def reserve(more)
      return if more <= @left
      full = HashTable.room(@n)
      return tidy if @size + more <= full / 2
      resize([@size + more, full + 1].max)
    end

    def resize(capacity)
      pairs = to_a
      allot(HashTable.buckets_for(capacity))
      pairs.each { |k, v| place(k, v, hash_of(k)) }
    end

    # Rehashes in place, to be rid of tombstones.
    def tidy
      @ctrl[0, @n] = @ctrl[0, @n].map { |c| c.is_a?(::Integer) ? :gone : nil }
      @n.times { |i| set_ctrl(i, @ctrl[i]) }
      @n.times do |i|
        next unless @ctrl[i] == :gone
        loop do
          hash = hash_of(@ks[i])
          to = vacancy(hash)
          start = hash & (@n - 1)
          if ((i - start) & (@n - 1)) / WIDTH == ((to - start) & (@n - 1)) / WIDTH
            set_ctrl(i, hash >> 57)
            break
          end
          was = @ctrl[to]
          set_ctrl(to, hash >> 57)
          @ks[i], @ks[to], @vs[i], @vs[to] = @ks[to], @ks[i], @vs[to], @vs[i]
          break set_ctrl(i, nil) if was.nil?
        end
      end
      @left = HashTable.room(@n) - @size
    end

    def place(k, v, hash)
      i = vacancy(hash)
      @left -= 1 if @ctrl[i].nil?
      set_ctrl(i, hash >> 57)
      @ks[i] = k
      @vs[i] = v
      @size += 1
      i
    end

    # What an Entry has instead of the table: the place it has found, so that nobody hashes or compares again.
    class Slot
      def initialize(table, hash, at) = (@table, @hash, @at = table, hash, at)
      def key?(_) = !@at.nil?
      def fetch(_) = @table.vs[@at]
      def []=(k, v)
        @at ? @table.vs[@at] = v : @at = @table.place(k, v, @hash)
      end
      def get_key_value(_) = Some[@table.pair(@at)]
    end

    def entry(k)
      hash = hash_of(k)
      at = find(k, hash)
      reserve(1) unless at
      Entry.new(Slot.new(self, hash, at), k)
    end

    def erase(i)
      before = (i - WIDTH) & (@n - 1)
      run = (1..WIDTH).find { |d| @ctrl[before + WIDTH - d].nil? }&.pred || WIDTH
      run += (0...WIDTH).find { |d| @ctrl[i + d].nil? } || WIDTH
      @left += 1 if run < WIDTH
      set_ctrl(i, run < WIDTH ? nil : :gone)
      @size -= 1
      pair = Tuple[@ks[i], @vs[i]]
      @ks[i] = @vs[i] = nil
      pair
    end

    def insert(k, v)
      hash = hash_of(k)
      reserve(1)
      if (i = find(k, hash))
        old, @vs[i] = @vs[i], v
        return Some[old]
      end
      place(k, v, hash)
      None
    end

    def []=(k, v)
      insert(k, v)
    end

    def full = (0...@n).select { |i| @ctrl[i].is_a?(::Integer) }
    def pair(i) = Tuple[@ks[i], @vs[i]]
    def pair_ref(i) = Tuple[@ks[i], @vs.ref_at(i)]
    def empty? = @size == 0
    def keys = full.map { |i| @ks[i] }
    def to_a = full.map { |i| pair(i) }
    def each = full.each { |i| yield [@ks[i], @vs[i]] }
    def iter = VagueIter.exact(to_a)
    def [](k) = (i = find(k)) && @vs[i]
    def fetch(k) = (i = find(k)) ? @vs[i] : raise(Panic, "no entry found for key")
    def key?(k) = !find(k).nil?
    def get(k) = (i = find(k)) ? Some[@vs[i]] : None
    def ref_at(k) = @vs.ref_at(find(k))
    def get_key_value(k) = (i = find(k)) ? Some[pair(i)] : None
    def retain(toss = nil) = full.each { |i| yield(@ks[i], @vs[i]) || erase(i).then { |k, v| toss&.call(k, v) } }
    def ==(other) = @size == other.size && to_a.all? { |k, v| (o = other.get(k)).some? && Rust.eq(v, o.unwrap) }

    def clear
      n = @n
      allot(n)
      nil
    end

    # extend(), and collect() into a new one.
    def merge!(items)
      items = Rust.iter(items)
      least = items.hint[0]
      reserve(@size == 0 ? least : (least + 1) / 2)
      items.for_each { |k, v| insert(k, v) }
      self
    end

    def initialize_copy(other)
      super
      @ctrl, @ks, @vs = @ctrl.dup, @ks.dup, @vs.dup
    end

    def deep_dup = dup.replace_parts { |list| list.deep_dup }

    def replace_parts
      @hasher, @ks, @vs = @hasher.deep_dup, yield(@ks, 0), yield(@vs, 1)
      self
    end

    def replace(other)
      other.dup.then { |o| o.instance_variables.each { |v| instance_variable_set(v, o.instance_variable_get(v)) } }
      self
    end
  end

  # What two HashSets have in common and so on, found out one by one like std does.
  module SetIters
    def union_iter(o) = size >= o.size ? iter.chain(o.difference_iter(self)) : o.iter.chain(difference_iter(o))
    def intersection_iter(o) = size <= o.size ? iter.filter { |x| o.include?(x) } : o.intersection_iter(self)
    def difference_iter(o) = iter.filter { |x| !o.include?(x) }
    def symmetric_difference_iter(o) = difference_iter(o).chain(o.difference_iter(self))
  end

  class HashTableSet
    include SetIters
    attr_reader :m

    def initialize(*args) = @m = HashTable.new(*args)
    def hasher = @m.hasher
    def reserve(n) = @m.reserve(n)
    def size = @m.size
    def empty? = @m.empty?
    def clear = @m.clear
    def include?(x) = @m.key?(x)
    def insert(x) = @m.insert(x, nil).none?
    def get(x) = @m.get_key_value(x).map { |k, _| k }

    def to_a = @m.keys
    def each(&) = to_a.each(&)
    def iter = VagueIter.exact(to_a)
    def retain(toss = nil) = @m.retain(toss) { |k, _| yield(k) }
    alias select! retain
    def merge(items) = (@m.merge!(Rust.iter(items).map { |x| [x, nil] }); self)
    alias union union_iter
    alias difference difference_iter
    alias symmetric_difference symmetric_difference_iter
    def subset?(o) = size <= o.size && to_a.all? { |x| o.include?(x) }
    def like(items) = HashTableSet.new(hasher, @m.hash_fn).merge(items)
    def |(o) = like(union(o))
    def &(o) = like(intersection_iter(o).to_a)
    def -(o) = like(difference(o))
    def ^(o) = like(symmetric_difference(o))
    def ==(o) = size == o.size && subset?(o)
    def initialize_copy(other) = (super; @m = @m.dup)
    def deep_dup = dup.tap { |s| s.instance_variable_set(:@m, @m.deep_dup) }
    def replace(o) = (@m = o.m.dup; self)
  end

  # std's own heap, move for move: into_vec() and iter() show what is where.
  class BinaryHeap
    attr_accessor :a

    def initialize(items = [])
      @a = items.to_a
      rebuild
    end

    def size = @a.size
    def empty? = @a.empty?
    def peek = @a.first_opt
    def to_a = @a.dup
    def iter = ListIter.new(@a)
    def clear = @a.clear
    def deep_dup = BinaryHeap.new.replace(@a.deep_dup)
    def dup = BinaryHeap.new.replace(@a)
    def replace(o) = (@a = o.to_a.dup; self)

    def sift_up(start, at)
      x = @a[at]
      while at > start && !Rust.le?(x, @a[up = (at - 1) / 2])
        @a[at] = @a[up]
        at = up
      end
    ensure # also if a comparison panics
      @a[at] = x
    end

    def sift_down(at, ending = @a.size)
      x = @a[at]
      while (c = 2 * at + 1) + 1 < ending
        c += 1 if Rust.le?(@a[c], @a[c + 1])
        return if Rust.ge?(x, @a[c])
        @a[at] = @a[c]
        at = c
      end
      if c == ending - 1 && Rust.lt?(x, @a[c])
        @a[at] = @a[c]
        at = c
      end
    ensure
      @a[at] = x
    end

    # All the way down, then back up: cheaper for what was a leaf just now.
    def sift_to_bottom
      at = 0
      x = @a[0]
      while (c = 2 * at + 1) + 1 < @a.size
        c += 1 if Rust.le?(@a[c], @a[c + 1])
        @a[at] = @a[c]
        at = c
      end
      if c == @a.size - 1
        @a[at] = @a[c]
        at = c
      end
      done = true
    ensure
      @a[at] = x
      sift_up(0, at) if done
    end

    def rebuild = (@a.size / 2 - 1).downto(0) { |n| sift_down(n) }

    def rebuild_tail(start)
      tail = @a.size - start
      return if tail == 0
      cheap = start < tail || 2 * @a.size < tail * (@a.size <= 2048 ? start.bit_length - 1 : 11)
      cheap ? rebuild : (start...@a.size).each { |i| sift_up(0, i) }
    end

    def push(x)
      @a << x
      sift_up(0, @a.size - 1)
      nil
    end

    def pop(toss = nil)
      return None if @a.empty?
      x = @a.pop
      return Some[x] if @a.empty?
      x, @a[0] = @a[0], x
      sift_to_bottom
      Some[x]
    rescue StandardError
      toss&.call(x)
      raise
    end

    def extend(items)
      start = @a.size
      Rust.extend(@a, items)
    ensure # also if there is a panic half way through
      rebuild_tail(start)
    end

    def retain(toss = nil)
      first = nil
      kept = []
      i = 0
      while i < @a.size
        x = @a[i]
        stays = yield(x)
        first ||= i unless stays
        i += 1
        stays ? kept << x : toss&.call(x)
      end
      nil
    ensure
      @a = kept.concat(@a[i..])
      rebuild_tail(first) if first && first < @a.size
    end

    # Dropping what peek_mut() gave puts the top back in order.
    def peek_mut_ref = empty? ? None : Some[IndexRef.new(@a, 0)] # `peek`, where a reference has to know its place
    def peek_mut = empty? ? None : Some[Guard.new(Top.new(self)) { sift_down(0) unless @a.empty? }]

    class Top
      include Cellular
      def initialize(heap) = @heap = heap
      def v = @heap.a[0]
      def v=(x)
        @changed = true
        @heap.a[0] = x
      end
      def pop = @heap.pop.unwrap
    end
  end

  # std::cell::OnceCell: a Cell that prints differently.
  class OnceCell < Cell
    def fmt_debug(f) = f.debug_tuple("OnceCell").field(@v.some? ? @v.unwrap : Arguments["<uninit>"]).finish
  end

  class Entry
    def fmt_debug(f) = @bare ? fmt_inside(f) : f.debug_tuple("Entry").field_with { |g| fmt_inside(g) }.finish

    # BTreeMap's shows all it has, HashMap's says there is more.
    def fmt_inside(f)
      return f.debug_tuple("VacantEntry").field(@key).finish unless occupied?
      shown = f.debug_struct("OccupiedEntry").field("key", key).field("value", fetch)
      @map.is_a?(BTreeMap) ? shown.finish : shown.finish_non_exhaustive
    end

    # An OccupiedEntry or a VacantEntry, no longer an Entry.
    def bare = (@bare = true; self)
    def occupied? = @map.key?(@key)
    def deconstruct = [dup.bare]
    def fetch = @map.fetch(@key)
    def release = @owned && !occupied? ? Rust.drop_parts(@key, @owned) : nil

    def move_out(_) = @owned = nil
    def put(v) = fetch.tap { @map[@key] = v }

    def initialize(map, key) = (@map, @key = map, key)

    def key = occupied? ? @map.get_key_value(@key).unwrap[0] : @key
  end

  # ---- text ----

  # rustc's tables are for Unicode 18; Ruby's are older, and which it has depends on its version. These
  # are the characters that would come out differently: a(lphabetic), n(umeric), u(pper), l(ower),
  # e(scaped by {:?}). From dev/unicode.
  RECENT = {
    "a" => "295 88f c5c cdc 208f 105c0-105f3 10940-10959 10d4a-10d4f 10d6f 10ec2-10ec7 10ed9-10eee 11380-11389 1138b 1138e 11390-113b5 113b7 113b9-113ba 113ca 113cc-113cd 113d1 113d3 1171e 11b0a 11b61 11b65 11b67 11bc0-11be0 11db0-11ddb 11df1 13460-143fa 16100-1611d 1612a-1612c 16d40-16d6c 16ff2-16ff3 187f8-187ff 18cd6-18cda 18cff 18d09-18d20 18d80-18df2 18e00-19191 191a0-191d2 1b123-1b128 1b168 1df80-1df81 1e5d0-1e5ed 1e5f0 1e6c0-1e6de 1e6e0-1e6e2 1e6e4-1e6e5 1e6e7-1e6ed 1e6f0-1e6f4 1e6fe-1e6ff 2b73a-2b73f 2b81e 2cea2-2cead 2ebf0-2ee5d 323b0-33479 3d000-3fc3f",
    "ae" => "363-36f 5c8-5c9 897 cc0 cc7-cc8 cca-ccb 1b3b 1b3d 1b43 1dd3-1de6 10d69 10ecb-10ecd 10ef3 10ef5 10ef7-10ef8 10efa-10efc 113b8 113bb-113c0 113c2 113c5 113c7-113c9 11b60 11b62-11b64 11b66 11df0 1611e-16129 1612d-1612e 16ff0-16ff1 1e6e3 1e6e6 1e6ee-1e6ef 1e6f5",
    "al" => "558 58b-58c 1c8a 209d-209f a7cd a7cf a7db a7f1 107bb-107bf 10d70-10d85 16ebb-16ed3 1d6a6 1df1f-1df24 1df2b-1df3f 1df41-1df47 1df49 1df4b-1df4c 1df4e-1df50 1df52-1df67 1df69 1df6b 1df6d 1df6f-1df71 1df73 1df75 1df77 1df79 1df7b 1df7d 1df7f 1df90-1df96 1dfcd-1dfff",
    "e" => "1715 1734 1b44 1baa 1bf2-1bf3 a953 a9c0 111c0 11235 1134d 116b6 1193d 11f41 1d166 1d16d",
    "" => "1b4e-1b4f 1b7f 20c1-20c4 2427-2429 2b96 2e60-2e63 2ffc-2fff 31e4-31e5 31ef fbc3-fbd2 fd90-fd91 fdc8-fdce 10d6e 10d8e-10d8f 10ec9-10eca 10ed0-10ed8 113d4-113d5 113d7-113d8 11be1 16d6d-16d6f 1cc00-1ccef 1ccfa-1ccfc 1cd00-1ceb3 1ceba-1ced0 1ced2-1ced4 1cedd-1cefd 1d1eb-1d1ff 1d253-1d25a 1d25d-1d25e 1d260-1d27f 1db00-1db1c 1e5ff 1f1ae 1f6d8-1f6d9 1f777-1f77a 1f7da-1f7db 1f7f1-1f7ff 1f8b2-1f8bb 1f8c0-1f8c1 1f8d0-1f8d8 1fa54-1fa57 1fa89-1fa8f 1fabe 1fac6 1fac8 1facc-1facd 1fadc-1fadd 1fadf 1fae9-1faeb 1faef 1faf9-1fafa 1fbcb-1fbef 1fbfa",
    "au" => "1c89 a7cb-a7cc a7ce a7d2 a7d4 a7da a7dc-a7dd a7e2 ab6c-ab6d 10d50-10d65 16ea0-16eb8 1df40 1df48 1df4a 1df4d 1df51 1df68 1df6a 1df6c 1df6e 1df72 1df74 1df76 1df78 1df7a 1df7c 1df7e",
    "n" => "10d40-10d49 116d0-116e3 11bf0-11bf9 11de0-11de9 16130-16139 16d70-16d79 1ccf0-1ccf9 1e5f1-1e5fa",
    "an" => "1246f 12475-1247f 12550-12686 16ff4-16ff6",
  }

  class << self
    def spans(text) = text.split.map { |r| r.split("-").map(&:hex).then { |a, b| [a, b || a] } }

    # What the tables above say about a character: its letters, or nil if Ruby knows best.
    def recent(c)
      n = c.ord
      return if n < 0x19b
      @recent ||= RECENT.flat_map { |flags, text| spans(text).map { |a, b| [a, b, flags] } }.sort
      r = @recent.bsearch { |_, b, _| b >= n }
      r && r[0] <= n ? r[2] : nil
    end
  end

  PLAIN = {}.freeze

  # What `{}`, `{:?}` and friends print to. The text goes to a String, or in pieces to a block that
  # answers like fmt::Write::write_str. In here a refusal travels as FormatStop; the methods that
  # Rust code calls turn it back into an Err.
  class Formatter
    attr_reader :out, :opts

    def initialize(opts = nil, out = nil, &sink)
      @opts = opts || PLAIN
      @out = out || +""
      @sink = sink
    end

    # The same destination, asked for differently.
    def with(opts) = Formatter.new(opts, @out, &@sink)
    def put(s) = @sink ? must(@sink.call(s, false)) : @out << s
    def put_char(c) = @sink ? must(@sink.call(c, true)) : @out << c
    def must(result) = result.is_a?(Err) ? raise(FormatStop.new(result.unwrap_err)) : result

    def answer
      yield
      FINE
    rescue FormatStop => e
      Err[e.error]
    end

    def write_str(s) = @sink ? @sink.call(s, false) : (@out << s; FINE)
    def write_char(c) = @sink ? @sink.call(c.name, true) : (@out << c.name; FINE)
    def fmt(x, type) = answer { show(x, type) }
    def plus? = !!@opts[:plus]
    def zero? = !!@opts[:zero]
    def debug_struct(name) = DebugStruct.new(self, name)
    def debug_tuple(name) = DebugTuple.new(self, name)
    def debug_list = DebugList.new(self, "[", "]")
    def debug_set = DebugList.new(self, "{", "}")
    def debug_map = DebugMap.new(self)

    # One value, the way the trait behind `type` prints it.
    def show(x, type)
      x = x.v while x.is_a?(Rc) || x.is_a?(Guard) || x.is_a?(Cow) || x.is_a?(Dyn) && !x.any? && !x.slot?(type == "?" ? :fmt_debug : :fmt)
      return display(x) if type.nil?
      return debug(x) if type == "?"
      return must(x.public_send(TRAIT_METHODS[type], self)) if type != "P" && x.respond_to?(TRAIT_METHODS[type])
      if type == "p" || type == "P"
        if x.respond_to?(:fmt_wide)
          return if x.fmt_wide(self)
          x = x.addr
        end
        x = Rust.bare_pointer(x)
      end
      x = x.v while x.is_a?(Cellular) # a `&mut u8`
      case type
      when "p", "P" then number("", "0x", x.to_s(16).rjust(@opts[:alt] ? 16 : 1, "0"))
      when "x" then radix(x, 16, "0x")
      when "X" then number("", @opts[:alt] ? "0x" : "", x.to_s(16).upcase)
      when "b" then radix(x, 2, "0b")
      when "o" then radix(x, 8, "0o")
      else x.is_a?(::Integer) ? whole_exp(x, type) : float(Rust.float_exp(x, @opts[:prec], type))
      end
    end

    TRAIT_METHODS = { "x" => :fmt_x, "X" => :fmt_X, "b" => :fmt_b, "o" => :fmt_o, "e" => :fmt_e, "E" => :fmt_E, "p" => :fmt_p }.freeze

    def display(x)
      case x
      when ::String then put_padded(x)
      when ::Integer then signed(x.to_s)
      when Symbol then @opts[:width] || @opts[:prec] ? put_padded(x.name) : put_char(x.name)
      when true, false then put_padded(x.to_s)
      when Float, F32 then real(x, false)
      when Arguments then x.write_to(self)
      else
        return must(x.fmt(self)) if x.respond_to?(:fmt)
        x.is_a?(Cellular) ? display(x.v) : put_padded(x.to_s)
      end
    end

    def debug(x)
      case x
      when ::Integer then @opts[:hex] ? hex(x) : signed(x.to_s)
      when ::String then quoted(x)
      when Float, F32 then real(x, true)
      when Symbol
        put_char("'")
        e = x == :"\"" ? "\"" : Rust.escape(x.name)
        e.size == 1 ? put_char(e) : put(e)
        put_char("'")
      when nil then put_padded("()")
      when true, false then put_padded(x.to_s)
      when Tuple then x.each_with_object(debug_tuple("")) { |v, t| t.field(v) }.close
      when Array, Slice, BinaryHeap then x.to_a.each_with_object(debug_list) { |v, l| l.entry(v) }.close
      when Hash, BTreeMap, HashTable then x.to_a.each_with_object(debug_map) { |(k, v), m| m.entry(k, v) }.close
      when Set, BTreeSet, HashTableSet then x.to_a.each_with_object(debug_set) { |v, l| l.entry(v) }.close
      when ::Range, Span
        debug(x.start) unless x.start.nil?
        put(x.exclude_end? || x.end.nil? ? ".." : "..=")
        debug(x.end) unless x.end.nil?
        put(" (exhausted)") if x.is_a?(SpentRange)
      when Arguments then x.write_to(self)
      when Proc, Method then radix(x.object_id, 16, "0x")
      else
        return must(x.fmt_debug(self)) if x.respond_to?(:fmt_debug)
        put(x.respond_to?(:debug) ? x.debug(@opts) : x.to_s)
      end
    end

    # What #[derive(Debug)] prints.
    def fields(name, names, values)
      return put(name) if values.empty?
      return values.each_with_object(debug_tuple(name)) { |v, t| t.field(v) }.close unless names
      values.each_with_index.with_object(debug_struct(name)) { |(v, i), t| t.field(names[i], v) }.close
    end

    def quoted(s)
      unless s.valid_encoding? # an OsStr
        return put("\"#{s.each_char.map { |c| !c.valid_encoding? ? c.bytes.map { |b| format("\\x%02X", b) }.join : c == "'" ? c : Rust.escape(c) }.join}\"")
      end
      return put(s.inspect) if !@sink && s.match?(/\A[ !$-\[\]-~]*\z/)
      put_char("\"")
      run = +""
      s.scan(/[^\\"\u{363}-\u{36f}\u{5c8}-\u{5c9}\u{897}\u{cc0}\u{cc7}-\u{cc8}\u{cca}-\u{ccb}\u{1b3b}\u{1b3d}\u{1b43}\u{1dd3}-\u{1de6}\u{10d69}\u{10ecb}-\u{10ecd}\u{10ef3}\u{10ef5}\u{10ef7}-\u{10ef8}\u{10efa}-\u{10efc}\u{113b8}\u{113bb}-\u{113c0}\u{113c2}\u{113c5}\u{113c7}-\u{113c9}\u{11b60}\u{11b62}-\u{11b64}\u{11b66}\u{11df0}\u{1611e}-\u{16129}\u{1612d}-\u{1612e}\u{16ff0}-\u{16ff1}\u{1e6e3}\u{1e6e6}\u{1e6ee}-\u{1e6ef}\u{1e6f5}\u{1715}\u{1734}\u{1b44}\u{1baa}\u{1bf2}-\u{1bf3}\u{a953}\u{a9c0}\u{111c0}\u{11235}\u{1134d}\u{116b6}\u{1193d}\u{11f41}\u{1d166}\u{1d16d}\p{Cc}\p{Co}\p{Cf}\p{Cn}\p{White_Space}\p{Grapheme_Extend}\p{Default_Ignorable_Code_Point}]+|./m) do |part|
        next run << part if part.size > 1 || part == "'" || (e = Rust.escape(part)) == part
        put(run)
        put(e)
        run = +""
      end
      put(run)
      put_char("\"")
    end

    def radix(x, base, prefix) = number("", @opts[:alt] ? prefix : "", x.to_s(base))

    def hex(x)
      x &= (1 << (@opts[:bits] || raise("Verneuil cannot tell how wide the negative number in this {:x?} is"))) - 1 if x < 0
      number("", @opts[:alt] ? "0x" : "", @opts[:hex] == "X" ? x.to_s(16).upcase : x.to_s(16))
    end

    def signed(s) = s.start_with?("-") ? number("-", "", s[1..]) : number("", "", s)

    def real(x, debug)
      return float(Rust.float_fixed(x, @opts[:prec])) if @opts[:prec]
      float(Rust.float(x, debug), true)
    end

    # std writes a float in pieces, and an empty sign when it fills up with zeros. Only a program that watches can tell.
    def float(s, short = false)
      sign, s = "-", s[1..] if s.start_with?("-")
      number(sign || "", "", s, @sink && pieces(s, short))
    end

    def pieces(s, short)
      return [s] if s.match?(/\A0e0\z/i)
      if (m = s.match(/\A0\.(0*)(\d*|e0)\z/i))
        return ["0.", m[1], m[2]].reject(&:empty?)
      end
      m = s.match(/\A(\d+?)(0*)(?:(\.)(\d+))?(?:([eE]-?)(\d+))?\z/) or return [s]
      whole = short && !m[4]&.match?(/[1-9]/) && !m[5] ? [m[1], m[2]] : [m[1] + m[2]]
      [*whole, *m[3..]].reject { |p| p.nil? || p.empty? }
    end

    # An integer with more places than it has digits for.
    def whole_exp(x, type)
      s = Rust.int_exp(x, @opts[:prec], type)
      more = (@opts[:prec] || 0) - x.abs.to_s.size + 1
      return signed(s) unless @sink && more > 0
      digits, exp = s.delete_prefix("-").split(type)
      number(x < 0 ? "-" : "", "", s.delete_prefix("-"), [digits[0...-more], "0" * more, type + exp])
    end

    # Sign, then prefix, then digits; the zero flag pads between them, anything else outside.
    def number(sign, prefix, digits, pieces = nil)
      sign = "+" if sign.empty? && @opts[:plus] && digits != "NaN"
      room = (@opts[:width] || 0) - sign.size - prefix.size - digits.size
      before, after = room <= 0 || @opts[:zero] ? [0, 0] : split_room(room, ">")
      return put("#{fill_text(before)}#{sign}#{prefix}#{"0" * room if room > 0 && @opts[:zero]}#{digits}#{fill_text(after)}") unless @sink
      before.times { put_char(fill_text(1)) }
      sign.empty? ? (put("") if pieces && @opts[:zero] && @opts[:width].to_i > 0) : pieces ? put(sign) : put_char(sign)
      put(prefix) unless prefix.empty?
      room.times { put_char("0") } if room > 0 && @opts[:zero]
      (pieces || [digits]).each { |s| put(s) }
      after.times { put_char(fill_text(1)) }
    end

    def put_padded(s)
      s = s[0, @opts[:prec]] if @opts[:prec] && @opts[:prec] < s.size
      room = (@opts[:width] || 0) - s.size
      return put(s) if room <= 0
      before, after = split_room(room, "<")
      return put("#{fill_text(before)}#{s}#{fill_text(after)}") unless @sink
      before.times { put_char(fill_text(1)) }
      put(s)
      after.times { put_char(fill_text(1)) }
    end

    def fill_text(n) = (@opts[:fill] || " ") * n

    def split_room(room, default)
      case @opts[:align] || default
      when "<" then [0, room]
      when ">" then [room, 0]
      else [room / 2, room - room / 2]
      end
    end

    # Hands over a formatter that indents every line it is given.
    def indented(state = { fresh: true })
      Formatter.new(@opts) do |s, char|
        r = FINE
        s.each_line do |line|
          r = write_str("    ") if state[:fresh]
          break if r.is_a?(Err)
          state[:fresh] = line.end_with?("\n")
          r = char ? write_char(line.to_sym) : write_str(line)
          break if r.is_a?(Err)
        end
        r
      end
    end
  end

  class FormatStop < StandardError
    attr_reader :error
    def initialize(error) = @error = error
  end

  class FmtError < Struct
    def to_s = "an error occurred when formatting an argument"
  end
  FmtError.named_in_rust("Error")

  # format_args!(..): literal text, and [value, spec, width or precision...] for what goes in between.
  class Arguments
    def initialize(*pieces) = @pieces = pieces
    def self.[](*pieces) = new(*pieces)

    def write_to(f)
      return f.put(@pieces.join) if @pieces.all?(::String)
      @pieces.each do |p|
        next f.put(p) if p.is_a?(::String)
        x, spec, *args = p
        extra = args.last.is_a?(::Hash) ? args.pop : nil
        opts = spec ? Rust.spec(spec, args) : PLAIN
        opts = opts.merge(extra) if extra
        f.with(opts).show(x, opts[:type])
      end
    end

    def to_s
      f = Formatter.new
      write_to(f)
      f.out
    rescue FormatStop
      Rust.format_failed
    end

    def bytes = to_s.bytes
    def deep_dup = self
    # Nothing in here runs anybody's own code.
    def plain? = @pieces.all? { |p| p.is_a?(::String) || p[0].is_a?(::String) || p[0].is_a?(::Numeric) }
  end

  # The builders behind f.debug_struct() and the others. Each writes as it goes and remembers the
  # first thing that went wrong.
  class DebugBuilder
    def initialize(f, open)
      @f = f
      @any = false
      @result = f.write_str(open)
    end

    def pretty? = @f.opts[:alt]

    def step
      @result = @f.answer { yield } unless @result.is_a?(Err)
      @any = true
      self
    end

    # An item on its own line, or after the separator.
    def item(first, later)
      before = @any ? later : first
      @f.put(before) unless before.empty? || pretty?
      return yield(@f) unless pretty?
      @f.put(first.rstrip + "\n") unless @any
      inner = @f.indented
      yield inner
      inner.put(",\n")
    end

    def finish_with(text) = @result.is_a?(Err) ? @result : @result = @f.write_str(text)

    def close
      @f.must(finish)
    end

    def end_open(close, first)
      return finish_with("#{first}..#{close}") unless @any
      return finish_with(", ..#{close}") unless pretty?
      step { @f.indented.put("..\n") }
      finish_with(close.strip)
    end
  end

  class DebugStruct < DebugBuilder
    def field(name, x) = field_with(name) { |f| f.debug(x) }

    def field_with(name)
      step do
        item(" { ", ", ") do |f|
          f.put(name.to_s)
          f.put(": ")
          f.must(yield(f))
        end
      end
    end

    def finish = @any ? finish_with(pretty? ? "}" : " }") : @result
    def finish_non_exhaustive = end_open(" }", " { ")
  end

  class DebugTuple < DebugBuilder
    def initialize(f, name)
      super
      @bare = name.empty?
      @count = 0
    end

    def field(x) = field_with { |f| f.debug(x) }

    def field_with
      @count += 1
      step { item("(", ", ") { |f| f.must(yield(f)) } }
    end

    def finish
      return @result unless @any
      finish_with(",") if @count == 1 && @bare && !pretty?
      finish_with(")")
    end

    def finish_non_exhaustive = end_open(")", "(")
  end

  class DebugList < DebugBuilder
    def initialize(f, open, close)
      super(f, open)
      @close = close
    end

    def entry(x) = entry_with { |f| f.debug(x) }
    def entry_with = step { item("", ", ") { |f| f.must(yield(f)) } }
    def entries(it) = (it.each { |x| entry(x) }; self)
    def finish = finish_with(@close)
    def finish_non_exhaustive = end_open(@close, "")
  end

  class DebugMap < DebugBuilder
    def initialize(f)
      super(f, "{")
      @open = false
      @line = {}
    end

    def entry(k, v) = key(k).value(v)
    def key(x) = key_with { |f| f.debug(x) }
    def value(x) = value_with { |f| f.debug(x) }
    def entries(it) = (it.each { |k, v| entry(k, v) }; self)

    def key_with
      return self if @result.is_a?(Err)
      Rust.panic_in("core/src/fmt/builders.rs:1095:13", "attempted to begin a new map entry without completing the previous one") if @open
      @result = @f.answer do
        @f.put(pretty? ? "\n" : "") unless @any
        @f.put(", ") if @any && !pretty?
        f = pretty? ? @f.indented(@line = { fresh: true }) : @f
        f.must(yield(f))
        f.put(": ")
        @open = true
      end
      self
    end

    def value_with
      return self if @result.is_a?(Err)
      Rust.panic_in("core/src/fmt/builders.rs:1204:13", "attempted to format a map value before its key") unless @open
      step do
        f = pretty? ? @f.indented(@line) : @f
        f.must(yield(f))
        f.put(",\n") if pretty?
        @open = false
      end
    end

    def finish
      Rust.panic_in("core/src/fmt/builders.rs:1389:13", "attempted to finish a map with a partial entry") if @open && !@result.is_a?(Err)
      finish_with("}")
    end

    def finish_non_exhaustive
      Rust.panic_in("core/src/fmt/builders.rs:1339:13", "attempted to finish a map with a partial entry") if @open && !@result.is_a?(Err)
      end_open("}", "")
    end
  end

  # Errors from std are plain messages with a name.
  class StdError
    attr_reader :name, :msg, :dbg
    def initialize(name, msg, dbg) = (@name, @msg, @dbg = name, msg, dbg)
    def to_s = @msg
    def fmt_debug(f) = f.write_str(@dbg)
    def deep_dup = self
    def ==(other) = other.is_a?(StdError) && @dbg == other.dbg
    def eql?(other) = self == other
    def hash = @dbg.hash
  end

  # Errors with something to ask about, or fields to show.
  class IntErrorKind < Enum
    %i[Empty InvalidDigit PosOverflow NegOverflow Zero].each { |n| const_set(n, unit(n)) }

    MESSAGES = {
      Empty => "cannot parse integer from empty string", InvalidDigit => "invalid digit found in string",
      PosOverflow => "number too large to fit in target type", NegOverflow => "number too small to fit in target type",
      Zero => "number would be zero for non-zero type"
    }.freeze
  end

  class ParseIntError < Struct
    fields :kind
    def to_s = IntErrorKind::MESSAGES[@kind]
  end

  class FloatErrorKind < Enum
    Empty = unit(:Empty)
    Invalid = unit(:Invalid)
  end

  class ParseFloatError < Struct
    fields :kind
    def to_s = @kind.equal?(FloatErrorKind::Empty) ? "cannot parse float from empty string" : "invalid float literal"
  end

  class CharErrorKind < Enum
    EmptyString = unit(:EmptyString)
    TooManyChars = unit(:TooManyChars)
  end

  class ParseCharError < Struct
    fields :kind
    def to_s = @kind.equal?(CharErrorKind::EmptyString) ? "cannot parse char from empty string" : "too many characters in string"
  end

  class ParseBoolError < Struct
    def to_s = "provided string was not `true` or `false`"
  end

  # A `&mut str` that is only part of a string, or of some bytes. What can be done to one never
  # changes its length.
  class StrMut < ::String
    def self.over(base, at, size)
      text = base.is_a?(::String) ? base.byteslice(at, size) : base.to_a[at, size].pack("C*").force_encoding("UTF-8")
      new(text).aim(base, at)
    end

    def aim(base, at) = (@base, @at = base, at; self)
    def dup = ::String.new(self) # which is part of nothing

    def replace(text)
      super
      return text.each_byte.with_index { |b, i| @base[@at + i] = b } unless @base.is_a?(::String)
      @base.replace(@base.byteslice(0, @at) + text + @base.byteslice((@at + text.bytesize)..))
      self
    end
  end

  # The bytes of a string, for writing to.
  class StrBytes
    def initialize(s) = @s = s
    def text = @s
    def [](i) = @s.getbyte(i)
    def []=(i, b)
      @s.setbyte(i, b)
    end
    alias fetch []
    def size = @s.bytesize
    def slice_at(range) = @s.byteslice(range)&.bytes
    def ref_at(i) = IndexRef.new(self, i)
  end

  # ---- single precision ----

  # What f32 and f64 work out the same way, each in its own precision.
  module Real
  end

  # An f32 is a Float that gets rounded to 24 bits after every step.
  class F32
    include Comparable
    include Real
    attr_reader :to_f

    MAX = 3.4028234663852886e38

    # Ruby's pack turns anything above MAX into infinity; IEEE rounds the first half-step down.
    def self.round(x) = x.nan? ? x * 1.0 : x.abs > MAX && x.abs < 3.4028235677973366e38 ? (x < 0 ? -MAX : MAX) : [x].pack("f").unpack1("f")

    def self.from_bits(n)
      return new([n].pack("L").unpack1("F")) unless n & 0x7FFFFFFF > 0x7F800000
      # Not every NaN survives arithmetic, so no rounding here.
      allocate.tap { |x| x.instance_variable_set(:@to_f, [n >> 31 << 63 | 0x7FF << 52 | (n & 0x7FFFFF) << 29].pack("Q").unpack1("D")) }
    end

    def initialize(x) = @to_f = F32.round(x)
    def f32 = self
    def make(x) = F32.new(x)
    # pack forgets the sign and payload of a NaN.
    def to_bits = nan? ? (b = @to_f.to_bits) >> 63 << 31 | 0xFF << 23 | (b >> 29 & 0x7FFFFF) : [@to_f].pack("F").unpack1("L")
    def +(o) = F32.new(@to_f + o.to_f)
    def -(o) = F32.new(@to_f - o.to_f)
    def *(o) = F32.new(@to_f * o.to_f)
    def /(o) = F32.new(@to_f / o.to_f)
    def -@ = nan? ? F32.from_bits(to_bits ^ 1 << 31) : F32.new(-@to_f)
    def ==(o) = @to_f == o.to_f
    def <=>(o) = @to_f <=> o.to_f
    %i[< <= > >=].each { |op| define_method(op) { |o| @to_f.public_send(op, o.to_f) } }
    def eql?(o) = o.is_a?(F32) && self == o
    def hash = @to_f.hash
    def to_s = Rust.float(self, false)
    def nan? = @to_f.nan?
    def infinite? = @to_f.infinite?
    def negative_sign? = @to_f.negative_sign?
    def abs = nan? ? F32.from_bits(to_bits & 0x7FFFFFFF) : F32.new(@to_f.abs)

    RADIAN = new(1.7453292519943295e-2)
    DEGREES = new(57.29577951308232)
  end

  # What `impl Trait for bool` lands on.
  module Bool; end

  # ---- threads ----

  # What thread::current() gives, and where a parked thread waits.
  class ThreadHandle
    @next_id = 1
    @ids = ::Thread::Mutex.new

    class << self
      def fresh_id = @ids.synchronize { @next_id += 1 }
      def current = ::Thread.current.thread_variable_get(:rust) || new("main", 1).tap { |h| h.adopt }
    end

    attr_reader :label

    def initialize(label = nil, id = ThreadHandle.fresh_id)
      @label, @id = label, id
      @m, @cv, @token = ::Thread::Mutex.new, ::Thread::ConditionVariable.new, false
    end

    def adopt = ::Thread.current.thread_variable_set(:rust, self)
    def id = ThreadId.new(@id)
    def name = @label ? Some[@label] : None
    def deep_dup = self
    def fmt_debug(f) = f.debug_struct("Thread").field("id", id).field("name", name).finish_non_exhaustive
  end

  class JoinHandle
  end

  class ThreadId
    attr_reader :n
    def initialize(n) = @n = n
    def fmt_debug(f) = f.write_str("ThreadId(#{@n})")
    def ==(o) = o.is_a?(ThreadId) && @n == o.n
    alias eql? ==
    def hash = @n.hash
  end

  class Mutex < Cell
    attr_reader :m

    def initialize(v) = (@v, @m, @poisoned, @locked = v, ::Thread::Mutex.new, false, 0)
    def checked(x) = @poisoned ? Err[PoisonError.new(x)] : Ok[x]
    def into_inner = checked(@v)

    def fmt_debug(f)
      b = f.debug_struct("Mutex")
      if @m.try_lock
        b.field("data", @v)
        @m.unlock
      else
        b.field("data", "<locked>") # with quotes, unlike RwLock's
      end
      b.field("poisoned", @poisoned).finish_non_exhaustive
    end
  end

  class PoisonError < StdError
    def initialize(inner) = (super("PoisonError", "poisoned lock: another task failed inside", "PoisonError { .. }"); @inner = inner)
    def self.wrap(x) = new(x)
    def into_inner = @inner
    def ==(other) = equal?(other)
  end

  class RwLock < Cell
    attr_writer :readers

    def initialize(v) = (@v, @m, @cv, @readers, @poisoned, @claimed = v, ::Thread::Mutex.new, ::Thread::ConditionVariable.new, 0, false, 0)
    def fmt_debug(f) = f.debug_struct("RwLock").field("data", @v).field("poisoned", @poisoned).finish_non_exhaustive
    def checked(x) = @poisoned ? Err[PoisonError.new(x)] : Ok[x]
    def reading = Guard.new(self) { update { @readers -= 1 } }

    def writing
      calm = !Rust.panicking?
      Guard.new(self) do
        @poisoned = true if calm && Rust.panicking?
        update { @readers = 0 }
      end
    end

    def update
      @m.synchronize do
        yield
        @cv.broadcast
      end
    end

    # Waits until the block takes the lock, or gives up at once. (See `Mutex#lock` for the pass.)
    def claim(wait)
      ::Thread.pass if (@claimed += 1) & 63 == 0 || !wait
      @m.synchronize do
        until yield
          return false unless wait
          @cv.wait(@m)
        end
      end
      true
    end

    def claim_read(wait) = claim(wait) { @readers >= 0 && @readers += 1 }
    def claim_write(wait) = claim(wait) { @readers == 0 && @readers = -1 }
    def read = (claim_read(true); checked(reading))
    def write = (claim_write(true); checked(writing))

    def into_inner = checked(@v)

    def fmt_debug(f)
      b = f.debug_struct("RwLock")
      if claim_read(false)
        b.field("data", @v)
        update { @readers -= 1 }
      else
        b.field("data", Arguments["<locked>"])
      end
      b.field("poisoned", @poisoned).finish_non_exhaustive
    end
  end

  # std::sync::Once, and what OnceLock and LazyLock are built on.
  class Once
    include Replaced
    def deep_dup = self.class.new # only a constant's, which nobody has used
    def initialize = (@state, @m, @cv = :new, ::Thread::Mutex.new, ::Thread::ConditionVariable.new)
    def poisoned? = @state == :poisoned
    def fmt_debug(f) = f.write_str("Once { .. }")

    def call_once(force = false)
      return if @state == :done
      @m.synchronize do
        @cv.wait(@m) while @state == :running
        return if @state == :done
        raise Panic, "Once instance has previously been poisoned" if @state == :poisoned && !force
        @before, @state = @state, :running
      end
      after = :poisoned
      begin
        force ? yield(@before == :poisoned) : yield
        after = :done
      ensure
        settle(after)
      end
      nil
    end

    def settle(state)
      @m.synchronize do
        @state = state
        @cv.broadcast
      end
    end

    def wait(force = false)
      @m.synchronize do
        until @state == :done
          raise Panic, "Once instance has previously been poisoned" if @state == :poisoned && !force
          @cv.wait(@m)
        end
      end
      nil
    end
  end

  class OnceLock < Cell
    def initialize(v = None) = (@v, @once = v, Once.new)
    def get = @v
    def take = (x, @v, @once = @v, None, Once.new; x)
    def deep_dup = OnceLock.new(@v.deep_dup)
    def ==(other) = @v == other.v
    def fmt_debug(f) = f.debug_tuple("OnceLock").field(@v.some? ? @v.unwrap : Arguments["<uninit>"]).finish

    def fill
      @once.call_once(true) { @v = Some[yield] }
    end

    def set(x)
      mine = false
      fill { mine = true; x } unless @v.some?
      mine ? Ok[nil] : Err[x]
    end

    def wait
      @once.wait(true) unless @v.some?
      @v.unwrap
    end
  end

  class LazyLock < Lazy
  end

  class Atomic < Cell
    def initialize(v, type) = (@v, @type, @m = v, type, ::Thread::Mutex.new)
    def deep_dup = self.class.new(v, @type)
    def load(o) = o.equal?(Ordering::Release) || o.equal?(Ordering::AcqRel) ? illegal(o, :load) : look(v)

    # Whoever sees the same thing over and over may be waiting for another thread, which gets nowhere while this one runs.
    def look(x)
      return @seen = x unless x.equal?(@seen)
      @looks = (@looks || 0) + 1
      ::Thread.pass if @looks & 63 == 0
      x
    end

    def store(x, o) = o.equal?(Ordering::Acquire) || o.equal?(Ordering::AcqRel) ? illegal(o, :store) : (@m.synchronize { self.v = x }; nil)
    def swap(x, _) = step { x }
    def fmt_debug(f) = f.fmt(v, "?")

    def step
      @m.synchronize do
        old = v
        new = yield(old)
        self.v = @type == :bool || @type == :ptr ? new : new.public_send(:"as_#{@type}")
        old
      end
    end

    # Somebody made up the ordering while running, or rustc would have said so.
    def illegal(o, what, at = what == :load ? [4323, 4322] : [4307, 4306])
      both = o.equal?(Ordering::AcqRel)
      name = both ? "an acquire-release" : o.equal?(Ordering::Release) ? "a release" : "an acquire"
      Rust.panic_in("core/src/sync/atomic.rs:#{both ? "#{at[0]}:#{what == "failure ordering" ? 28 : 23}" : "#{at[1]}:#{what == "failure ordering" ? 29 : 24}"}", "there is no such thing as #{name} #{what}".freeze)
    end
  end

  # An atomic made from a pointer to an ordinary number.
  class AtomicView < Atomic
    def initialize(cell, type) = (super(nil, type); @cell = cell)
    def v = @cell.v
    def v=(x)
      @cell.v = x
    end
  end

  class Sender
  end

  class Receiver
  end

  # ---- async ----

  # A Rust future does nothing until polled. So does a Fiber until resumed.
  class Future
  end

  # A Waker made from an Arc<impl Wake>. The lambdas know how to call the Wake.
  class Waker
  end

  # What a Waker is made from: no more than the two.
  class RawWaker
  end

  # The Waker made from one.
  class TableWaker < Waker
  end

  # ---- hashing ----

  # SipHash-1-3 with zero keys: what std's DefaultHasher computes, bit for bit.
  class DefaultHasher
    M = 0xFFFFFFFFFFFFFFFF

    def initialize(k0 = 0, k1 = 0) = (@bytes, @k0, @k1 = "".b, k0, k1)

    def write(bytes) = (@bytes << bytes.pack("C*"); nil)
    def write_str(s) = (@bytes << s.b << "\xff".b; nil)
    def deep_dup = DefaultHasher.new(@k0, @k1).tap { |h| h.write(@bytes.bytes) }
    def fmt_debug(f) = f.write_str("DefaultHasher(SipHasher13 { .. })")

    def finish
      v0, v1, v2, v3 = 0x736f6d6570736575 ^ @k0, 0x646f72616e646f6d ^ @k1, 0x6c7967656e657261 ^ @k0, 0x7465646279746573 ^ @k1
      round = lambda do
        v0 = (v0 + v1) & M; v1 = ((v1 << 13) | (v1 >> 51)) & M; v1 ^= v0; v0 = ((v0 << 32) | (v0 >> 32)) & M
        v2 = (v2 + v3) & M; v3 = ((v3 << 16) | (v3 >> 48)) & M; v3 ^= v2
        v0 = (v0 + v3) & M; v3 = ((v3 << 21) | (v3 >> 43)) & M; v3 ^= v0
        v2 = (v2 + v1) & M; v1 = ((v1 << 17) | (v1 >> 47)) & M; v1 ^= v2; v2 = ((v2 << 32) | (v2 >> 32)) & M
      end
      tail = @bytes.bytesize % 8
      words = @bytes.byteslice(0, @bytes.bytesize - tail).unpack("Q<*")
      last = @bytes.byteslice(@bytes.bytesize - tail, tail).ljust(8, "\0").unpack1("Q<") | ((@bytes.bytesize & 0xff) << 56)
      (words << last).each do |m|
        v3 ^= m
        round.call
        v0 ^= m
      end
      v2 ^= 0xff
      3.times { round.call }
      v0 ^ v1 ^ v2 ^ v3
    end
  end

  singleton_class.attr_accessor :lent

  class << self
    # Rust gives main 8 MB of stack, Ruby about one. A recursive program starts over with more, and without RubyGems, which
    # takes longer to load than most programs (see `load_fiddle`).
    STACK = { "RUBY_THREAD_VM_STACK_SIZE" => "268435456", "RUBY_THREAD_MACHINE_STACK_SIZE" => "268435456" }.freeze

    def run(deep: false, aborts: false, &main)
      @aborts = aborts # -C panic=abort
      exec(STACK, RbConfig.ruby, "--disable-gems", $PROGRAM_NAME, *ARGV) if deep && !ENV["RUBY_THREAD_VM_STACK_SIZE"] && File.file?($PROGRAM_NAME)
      Encoding.default_external = Encoding::UTF_8 # whatever the locale says
      [$stdout, $stderr].each { |io| io.reopen(File::NULL, "w") if deaf?(io) }
      $stdout.sync = true # a line is out as soon as it is printed, whoever is waiting for it
      %w[HUP INT QUIT ALRM TERM USR1 USR2].each { |s| end_by(s) }
      quicken
      TracePoint.new(:raise) { |t| panic_starts(t.raised_exception, t) }.enable(target_thread: nil)
      return ::Thread.new { run_main(&main) }.join if deep
      run_main(&main)
    end

    # Was this stream closed when the program started? Rust then puts /dev/null in its place, Ruby a pipe that nobody
    # reads. One that somebody has just stopped reading looks the same, but is older than the program.
    def deaf?(io)
      return true if io.fcntl(3) & 3 == 0 # F_GETFL: it is only for reading, and Rust does not mind
      return false unless OS == "macos" && (made = io.stat).pipe? && io.wait(IO::READABLE, 0)
      load_fiddle
      about, size, int, at = "\0" * 648, [648].pack("Q"), Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP
      sysctl = Fiddle::Function.new(Fiddle.dlopen(nil)["sysctl"], [at, int, at, at, at, Fiddle::TYPE_LONG], int)
      sysctl.call([1, 14, 1, $$].pack("i4"), 4, about, size, nil, 0) # KERN_PROC_PID; a kinfo_proc starts with when
      made.ctime > Time.at(*about.unpack("ql"))
    end

    # A signal ends a program there and then. Ruby would unwind, and run destructors.
    def end_by(signal)
      before = Signal.trap(signal, "SYSTEM_DEFAULT")
      return if before == "DEFAULT" || before.nil?
      before.is_a?(::Proc) ? Signal.trap(signal, &before) : Signal.trap(signal, before)
    end

    # Many a Ruby can turn itself into machine code, which halves the time of whatever takes long. But that takes time as well, for
    # each method it is done to, and pays only for those that go on being called. A small program has few, so all that is called a
    # thousand times may as well be done; in a large one thousands are, once and never again. Hence one call for so many bytes
    # of the program: found by trying, with everything from an empty `main` to the compiler (HACKING.md has the numbers).
    def quicken
      jit = defined?(::RubyVM::YJIT) ? ::RubyVM::YJIT : return
      return if jit.enabled? || (defined?(::RubyVM::ZJIT) && ::RubyVM::ZJIT.enabled?)
      calls = (File.size?($PROGRAM_NAME) || 200_000) / 100
      return jit.enable(call_threshold: calls) if jit.method(:enable).parameters.include?([:key, :call_threshold])
      jit.enable if calls < 10_000 # Ruby 3.4 always takes 30 calls
    end

    def run_main
      begin
        yield
        exit(0)
      rescue *PANICS => e
        overflowed if e.is_a?(SystemStackError)
        panic_starts(e)
      end
      e.let_go if e.respond_to?(:let_go) # the panic is over by now: this is no destructor during cleanup
      exit(101)
    rescue FrozenError => e
      # What was made from the bytes of something else, and has no way to change them.
      raise NotImplementedError, "this would have to change something through a pointer of another type, which Verneuil cannot do here: #{e.message[/\A[^:]*/]}"
    end

    # Ruby's own errors are bugs of Verneuil's; a destructor's complaint must not hide them.
    def panicking? = PANICS.any? { |c| c === $! } || $!.is_a?(NameError) || $!.is_a?(TypeError) || $!.is_a?(ArgumentError)

    def panic_message(e)
      case e
      when ZeroDivisionError then e.backtrace&.first&.match?(/Integer#%|modulo|remainder/) ? "attempt to calculate the remainder with a divisor of zero" : "attempt to divide by zero"
      when SystemStackError then +"stack overflow"
      when KeyError then +"no entry found for key"
      when SystemCallError then +"failed printing to stdout: #{SystemCallError.new(nil, e.errno).message} (os error #{e.errno})"
      when RangeError then e.instance_variable_get(:@text) || (e.message.start_with?("bignum too big") ? +"index out of bounds: the index is 2^63 or more" : e.message)
      when Unsaid then place_of(e).said || (word = WORDS[place_of(e).kind]) && "attempt to #{word} with overflow".freeze || e.message
      else e.message.sub(/\Aindex (\d+) outside of array bounds: -?\d+\.\.\.(\d+)\z/) { "index out of bounds: the len is #{$2} but the index is #{$1}" }
      end
    end

    # Rust does not unwind when the stack is full.
    def overflowed
      abort_with("", "thread '#{thread_name}' (#{::Thread.current.native_thread_id}) has overflowed its stack", "fatal runtime error: stack overflow, aborting")
    end

    def thread_name = ThreadHandle.current.label || "<unnamed>"

    def catch_unwind
      thread = ::Thread.current
      outer = thread.thread_variable_get(:rust_catching)
      thread.thread_variable_set(:rust_catching, $!)
      Ok[yield]
    rescue *PANICS => e
      overflowed if e.is_a?(SystemStackError)
      panic_starts(e)
      Err[payload(e)]
    ensure
      thread.thread_variable_set(:rust_catching, outer)
    end

    # Drops what nobody asked for. By then there is nothing left that could catch a panic.
    def let_go(x, trouble)
      abort_with("fatal runtime error: #{trouble}, aborting") if catch_unwind { drop(x) }.is_a?(Err)
    end

    # panic!("literal") carries a &str, panic!("{x}") a String; only the first is frozen.
    def payload(e) = e.is_a?(Panic) && e.payload || DynAny.new(panic_message(e), e.message.frozen? && e.is_a?(Panic) || e.is_a?(ZeroDivisionError) ? "&str" : "String")

    # ---- panics ----

    # Rust says what happened where a panic starts, before anything is dropped: TracePoint calls this
    # when the exception is raised. An event handler must not raise anything itself, a fiber may.
    def panic_starts(e, event = nil)
      return if PANICS.none? { |c| c === e } || e.is_a?(SystemStackError) || e.instance_variable_defined?(:@told)
      return (abort_with if @aborts) if e.is_a?(Panic) && e.silent
      e.instance_variable_set(:@told, true)
      huge = event if e.is_a?(RangeError) && e.message.start_with?("bignum too big")
      ::Fiber.new(storage: polled_by_this) do
        note_index(e, huge.self, huge.binding) if huge
        tell(e)
      end.resume
    end

    # println! panics if it cannot print, as when nobody reads the other end of the pipe any more.
    def unprinted?(e)
      frames = e.backtrace_locations&.first(4)&.map(&:label) || []
      frames.any? { |l| l.match?(/\A(Kernel#|IO#)?(puts|print|write)\z/) } && frames.none? { |l| l.include?("Sys") }
    end

    def tell(e)
      at, thread = place_of(e), ::Thread.current
      abort_with("panicked at #{at}:", panic_message(e), "thread panicked while processing panic. aborting.") if thread.thread_variable_get(:rust_hook)
      # Dropping things because of one panic, and here is another that nothing will catch in time.
      again = PANICS.any? { |c| c === e.cause }
      twice = again && !thread.thread_variable_get(:rust_catching).equal?(e.cause)
      if @hook
        thread.thread_variable_set(:rust_hook, true)
        @call_hook.(payload(e), Tuple[at.path, at.line, at.col])
        thread.thread_variable_set(:rust_hook, nil)
      else
        default_panic_hook(panic_message(e), at, e, again)
      end
      abort_with if @aborts
      return unless twice
      abort_with("", "thread '#{thread_name}' (#{thread.native_thread_id}) panicked at #{STD_SOURCE}core/src/panicking.rs:233:5:", "panic in a destructor during cleanup", "thread caused non-unwinding panic. aborting.")
    end

    def abort_with(*lines)
      $stderr.puts(*lines) unless lines.empty?
      $stderr.flush
      Signal.trap("ABRT", "SYSTEM_DEFAULT")
      Process.kill("ABRT", $$)
      sleep
    end

    def place_of(e)
      e.instance_variable_get(:@at) || begin
        at = e.place if e.is_a?(Panic)
        at = "std/src/io/stdio.rs:1162:9" if e.is_a?(SystemCallError)
        at = Place.new(*File.expand_path(at, STD_SOURCE).split(":").then { |f, l, c| [f, l.to_i, c.to_i] }) if at.is_a?(::String)
        at ||= panic_place(e.backtrace_locations || [])
        e.instance_variable_set(:@at, at)
      end
    end

    def default_panic_hook(text, at, e = nil, full = false)
      $stderr.print "\nthread '#{thread_name}' (#{::Thread.current.native_thread_id}) panicked at #{at}:\n#{text}\n"
      # This runs in a fiber of its own: see `panic_starts`.
      from = Fiber[:rust_polled_by]
      told = print_trace(e&.backtrace_locations || [], full, by: e && from ? from[1] : from) { on_the_way(at, e) }
      $stderr.puts "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace" unless told || @noted
      @noted = true
      nil
    end
    def panic_in(place, message) = raise(Panic.new(message).tap { |e| e.place = place })

    # ---- where panics come from ----

    Place = ::Struct.new(:path, :line, :col, :kind, :said) do
      # Not here but where this function was called from.
      def up? = col == 0 && kind != "?" || kind == "^"
      def to_s = "#{path}:#{line}:#{col}"
    end

    NOWHERE = Place.new("<unknown>", 0, 0, ",").freeze
    UNTOLD = Place.new("<unknown>", 0, 0, "?").freeze
    STD_SOURCE = "/rustc/4fe83d837/library/"
    WORDS = { "+" => "add", "-" => "subtract", "*" => "multiply", "/" => "divide", "%" => "calculate the remainder", "!" => "negate", "&" => "exponentiate" }.freeze
    DIGITS = [*"A".."Z", *"a".."z", *"0".."9", "_", "."].each_with_index.to_h.freeze

    # Called on the program's second to last line, `rows` after its first: which place in the Rust each
    # call that may panic comes from. `;` ends a line of Ruby; an entry is four numbers (the column, the
    # file, the line, the column there; all but the last relative to the entry before; for an assert, also
    # which of the texts it asserts) and what kind of place that is. src/places.rs writes this.
    # The program is that many lines above, or below if negative.
    def places(rows, files, table, texts = [], names: "", lines: false)
      here = caller_locations(1, 1)[0]
      @program, @first_row = here.path, rows < 0 ? here.lineno + 2 : here.lineno - rows - 2
      @last_row = @first_row + rows.abs + 2
      @files, @table, @texts, @names, @lines = files.map { |f| f.sub(/\A</, STD_SOURCE) }, table, texts, names, lines
    end

    # By line of the program: its entries, as [column, place].
    def rows
      @rows ||= begin
        file = line = 0
        names, @starts = @names.split("|"), {}
        @table.split(";").map.with_index do |row, at|
          col = 0
          row.scan(/([\w.]+)([^\w.])/).filter_map do |digits, kind|
            n, shift, numbers = 0, 0, []
            digits.each_char do |c|
              d = DIGITS[c]
              n |= (d & 31) << shift
              next shift += 5 if d > 31
              numbers << (n.odd? ? -(n >> 1) : n >> 1)
              n = shift = 0
            end
            col += numbers[0]
            file += numbers[1]
            line += numbers[2]
            @starts[[at, col]] = Part.new(*(kind == "|" ? [nil, names[numbers.pop]] : [names[numbers.pop], nil]), @files[file], line, numbers[3]) if ":(|".include?(kind)
            [col, Place.new(@files[file], line, numbers[3], { ":" => ",", "(" => "^" }.fetch(kind, kind), numbers[4] && @texts[numbers[4]])] unless kind == "|"
          end
        end
      end
    end

    def in_program?(frame) = frame.lineno.between?(@first_row, @last_row) && frame.path == @program

    # The last entry before the call that this frame is in. Only a line with several needs the column,
    # which takes the program's text: if that came through a pipe, there is no telling.
    def entry_at(frame)
      row = frame.lineno - @first_row
      list = rows[row] || []
      if list.size > 1
        at = column_of(frame) or return UNTOLD
        list = list.take_while { |col, _| col <= at }
      end
      list = rows[row -= 1] || [] while list.empty? && row > 0
      list.empty? ? NOWHERE : list.last[1]
    end

    def column_of(frame)
      node = node_of(frame) or return
      at = node.respond_to?(:message_loc) && node.message_loc || node.location
      at.start_line == frame.lineno ? at.start_column : node.location.end_column
    end

    # What a frame is doing, in the Ruby's syntax tree; nil if the program came through a pipe.
    def node_of(frame)
      nodes = (@nodes ||= {})[frame.path] ||= begin
        all, todo = {}, [tree(frame.path)]
        while (node = todo.pop)
          all[node.node_id] = node
          todo.concat(node.compact_child_nodes)
        end
        all
      end
      nodes[RubyVM::AbstractSyntaxTree.node_id_for_backtrace_location(frame)]
    rescue SystemCallError
      nil
    end

    def tree(path)
      require "prism"
      (@trees ||= {})[path] ||= begin
        # A large program is below an __END__ (src/main.rs). It has its text at hand also if that came through a pipe.
        all = path == "-" && $below ? Prism.parse($below[0], line: $below[1]) : Prism.parse_file(path)
        all = Prism.parse(all.data_loc.slice.delete_prefix("__END__\n"), line: all.data_loc.start_line + 1) if all.data_loc
        all.value
      end
    end

    # `v[i.wrapping_sub(1)]`. Ruby does not say which index was too big. If working it out again changes
    # nothing, do that.
    def note_index(e, list, scope)
      index = node_of(e.backtrace_locations[1])&.then { |n| n.arguments&.arguments&.first if n.is_a?(Prism::CallNode) }
      return unless index && scope && harmless?(index) && list.respond_to?(:size)
      e.instance_variable_set(:@text, +"index out of bounds: the len is #{list.size} but the index is #{scope.eval(index.slice)}")
    end

    def harmless?(node)
      fine = case node
      when Prism::CallNode then node.block.nil? && node.name.match?(/\A([-+*\/%&|^~!]|-@|>>|\[\]|(as_)?[iu](\d+|size)|ord|size)\z/)
      when Prism::LocalVariableReadNode, Prism::InstanceVariableReadNode, Prism::IntegerNode, Prism::SelfNode, Prism::ParenthesesNode, Prism::StatementsNode, Prism::ArgumentsNode then true
      end
      fine && node.compact_child_nodes.all? { |n| harmless?(n) }
    end

    def start_of(frame)
      (frame.lineno - @first_row).downto(0) { |row| rows[row]&.reverse_each { |_, place| return place if place.kind == "^" && !place.path.empty? } }
      nil
    end

    # The innermost call that says where it is.
    def panic_place(frames)
      return NOWHERE unless @program
      i = frames.index { |f| in_program?(f) }
      first = own = nil
      while i
        place = entry_at(frames[i])
        # Called through a pointer, a #[track_caller] function names itself.
        return own if place.kind == "@" && own
        first ||= place
        return place.equal?(first) ? place : Place.new(*place.first(3), first.kind, first.said) unless place.up?
        if place.kind == ">"
          # A function in a variable: whoever calls that.
          i = (i + 1...frames.size).find { |k| in_program?(frames[k]) }
          next
        end
        own = start_of(frames[i])
        # Out of its blocks, then out of the function.
        name = frames[i].label.sub(/\A.* in /, "")
        i += 1 until i >= frames.size || (frames[i].label == name && in_program?(frames[i]))
        i = (i + 1...frames.size).find { |k| in_program?(frames[k]) }
      end
      place || NOWHERE
    end

    # ---- backtraces ----

    # A fiber has a stack of its own. This is for one to know what goes on in those below.
    def polled_by_this = { rust_polled_by: [Fiber.current, Fiber[:rust_polled_by]] }

    def with_those_below(frames, by = Fiber[:rust_polled_by])
      while by
        frames += by[0].backtrace_locations || []
        by = by[1]
      end
      frames
    end

    # What the program was doing, as [Rust's name for the function, the place in there if that is known], innermost first.
    # Functions of std's are left out, and so is whatever is only Ruby's.
    def trace(frames)
      return [] unless @program
      return [["<unknown: the program was not read from a file>", nil]] unless File.file?(@program) || $below
      frames = frames.select { |f| in_program?(f) }
      last = {}
      frames.each_with_index.filter_map do |frame, i|
        part = part_of(frame) or next
        # Ruby's own methods stand where they were called from.
        node = node_of(frame)
        next if node && (below = frames[i + 1]) && below.label != frame.label && node.equal?(node_of(below))
        # A block that is no closure, the body of a loop say, belongs to what comes further down.
        depth = frame.label[/block \((\d+) levels\) in /, 1]&.to_i || (frame.label.include?("block in ") ? 1 : 0)
        depth += 0.5 if frame.label.match?(/\A(ensure|rescue) in /)
        above, last[part] = last[part], depth
        [part.name, exact_place(node, part)] unless above && depth < above
      end
    end

    Part = ::Struct.new(:of, :closure, :path, :line, :col) do
      def name = [of, *closure].join("::")
    end

    # The function or closure that a frame is in, or nil.
    def part_of(frame)
      rows
      unless @parts
        @parts, todo = {}, [[tree(frame.path), nil, nil]]
        while (node, part, around = todo.pop)
          case node
          when Prism::DefNode
            from = node.rparen_loc || node.name_loc
            around = part = @starts[[from.end_line - @first_row, from.end_column]]
          when Prism::BlockNode, Prism::LambdaNode
            inner = @starts[[node.opening_loc.end_line - @first_row, node.opening_loc.end_column]]
            # Nobody wrote a lambda without an entry: it makes a value of a function, or a reference.
            part = inner && around ? Part.new(around.of, *inner.to_a.drop(1)) : (part unless node.is_a?(Prism::LambdaNode))
          end
          @parts[node.node_id] = part
          node.compact_child_nodes.each { |n| todo << [n, part, around] }
        end
      end
      @parts[RubyVM::AbstractSyntaxTree.node_id_for_backtrace_location(frame)]
    end

    # Where that call is in the Rust, if the program was compiled with `-g`: then every call has an entry. One without is
    # something that Rust does not write down, like dropping: then what comes before it may be the entry for a call around it.
    def exact_place(node, part)
      return unless @lines && node.is_a?(Prism::CallNode) && (at = node.message_loc || node.call_operator_loc)
      first = node.location.start_line == at.start_line ? node.location.start_column : 0
      _, place = rows[at.start_line - @first_row]&.reverse_each&.find { |col, x| col.between?(first, at.start_column) && x.col > 0 && !x.path.start_with?(STD_SOURCE) }
      place unless place && place.path == part.path && ([place.line, place.col] <=> [part.line, part.col]) < 0
    end

    # The same as [name, file, line, column], with what std has around `main`.
    def backtrace(frames)
      list = trace(frames)
      list << ["<fn() as core::ops::function::FnOnce<()>>::call_once", Place.new("#{STD_SOURCE}core/src/ops/function.rs", 250, 5)] if thread_name == "main"
      list.map do |name, at|
        file = at && (at.path.start_with?("/") ? at.path.sub(/\A#{Regexp.escape(Dir.pwd)}(?=\/)/, ".") : "./#{at.path}")
        [name, file, at&.line, at&.col]
      end
    end

    # If one is wanted. The block says what it starts with, which is std's: how that got to where this is printed.
    def print_trace(frames, full = false, by: Fiber[:rust_polled_by])
      @style ||= ENV.fetch("RUST_BACKTRACE", "0") # std asks only once, too
      return if @style == "0" && !full
      full ||= @style == "full"
      way = yield.map { |name, file, line, col| [name, STD_SOURCE + file, line, col] }
      $stderr.print "stack backtrace:\n", trace_text(way + backtrace(with_those_below(frames, by)), full)
      $stderr.puts "note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace." unless full
      true
    end

    def on_the_way(at, e)
      given = e.is_a?(Panic) && e.payload
      return [["std::panicking::begin_panic::<#{given ? "_" : "&str"}>", "std/src/panicking.rs", 747, 5]] if given || at.kind == "<"
      [["__rustc::rust_begin_unwind", "std/src/panicking.rs", 676, 5], ["core::panicking::panic_fmt", "core/src/panicking.rs", 80, 14]]
    end

    NO_MEMORY = [["std::alloc::rust_oom", "std/src/alloc.rs", 444, 5], ["__rustc::__rust_alloc_error_handler", "std/src/alloc.rs", 443, 1],
                 ["alloc::alloc::handle_alloc_error::rt_error", "alloc/src/alloc.rs", 678, 13], ["alloc::alloc::handle_alloc_error", "alloc/src/alloc.rs", 684, 9]].freeze

    # Functions called like these two of std's hide what is between them, unless all is asked for.
    def trace_text(list, full)
      shown, left_out, n = true, 0, -1
      list.filter_map do |name, file, line, col|
        unless full
          next (shown = true; nil) if name.include?("__rust_end_short_backtrace")
          next (shown = false; nil) if shown && name.include?("__rust_begin_short_backtrace")
          next (left_out += 1; nil) unless shown
        end
        gap = "      [... omitted #{left_out} frame#{"s" if left_out > 1} ...]\n" if left_out > 0
        left_out = 0
        "#{gap}#{format("%4d", n += 1)}: #{name}\n#{"             at #{file}:#{line}:#{col}\n" if file}"
      end.join
    end

    # ---- ownership ----

    # (`heap`: it is only a pointer to something, and that comes along. See runtime/memory.rb.)
    def overwrite(place, x, heap = false)
      old = keep(place)
      heap ? move_in(place, x) : place.replace(x)
      drop(old)
      nil
    end

    def or_drop(cleanup)
      yield
    rescue StandardError
      cleanup.call
      raise
    end

    def or_toss(it, x)
      yield
    rescue StandardError
      it.toss(x)
      raise
    end

    # A function without a result, where its result goes somewhere.
    def hollow(f)
      g = ->(*args) { (f.(*args); nil) }
      f.instance_variable_get(:@cleanup) ? owning(g) { drop(f) } : g
    end

    # One by one, so that what was there before a panic stays.
    def extend(x, items, *)
      items = Rust.iter(items)
      fits_table(items.hint[0], 8) if table?(x)
      put = case x
            when ::String then ->(s) { x << (s.is_a?(Symbol) ? s.name : (s.is_a?(::String) ? s : s.v)) } # or a Cow
            when ::Hash then ->(pair) { x[pair[0]] = pair[1] }
            when ::Set then x.method(:add)
            when ::Array then x.method(:push)
            else ->(pair) { x.insert(*pair) }
            end
      if items.trusted? || items.linked? || !x.is_a?(::Array)
        items.for_each(&put)
      else
        items.each(&put)
        items.release
      end
      x
    rescue StandardError
      items.release
      raise
    end

    def fits(n, size)
      panic_in("alloc/src/raw_vec/mod.rs:29:5", "capacity overflow") if n * size >= 1 << 63
      no_memory(n * size) if n * size >= 1 << 46
      n
    end

    def buckets_for(n)
      return 0 if n == 0
      n < 4 ? 4 : (n < 8 ? 8 : (n < 15 ? 16 : 1 << (n * 8 / 7 - 1).bit_length))
    end

    def fits_table(n, size)
      return n if n < 1 << 28
      buckets = buckets_for(n)
      panic_in("/cargo/registry/25cdd57fae9f0462/hashbrown-0.17.1/src/raw.rs:36:40", "Hash table capacity overflow") if n >= 1 << 61 || buckets * (size + 1) + 32 >= 1 << 63
      no_memory(buckets * (size + 1)) if buckets * size >= 1 << 46
      n
    end

    def no_memory(bytes)
      warn "memory allocation of #{bytes} bytes failed"
      print_trace(caller_locations) { NO_MEMORY } or warn "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace"
      Signal.trap("ABRT", "SYSTEM_DEFAULT")
      Process.kill("ABRT", $$)
      sleep
    end

    def table?(x) = x.is_a?(::Hash) || x.is_a?(::Set) || x.is_a?(HashTable) || x.is_a?(HashTableSet)
    def keep(x) = x.dup

    def range(lo, hi, open)
      ::Range.new(lo, hi, open)
    rescue ArgumentError
      Span.new(lo, hi, open)
    end

    # A closure with variables of its own, in a program that clones closures. The block makes it, and
    # something that tells what a clone made right now would start with.
    def closure(*own, &make)
      f, now = make.(*own)
      again = -> { Rust.closure(*now.call, &make) }
      # (Or it is a future.)
      f.is_a?(Proc) ? f.again = again : f.define_singleton_method(:deep_dup, &again)
      f
    end

    # What all of these make, or nothing: if one of them panics, what the others have made is dropped, last one first. Of
    # `[maker, paths]` that is only what these lead to.
    def all_made(*makers)
      made = []
      makers.each { |f, _| made << f.() }
      made
    rescue StandardError
      left = made.zip(makers).flat_map { |x, (_, paths)| paths ? paths.map { |path| x.take_part(path) } : [x] }
      drop_each(left.reverse)
      raise
    end

    # Ties cleanup to a closure: it runs when the closure itself is dropped.
    def owning(f, &cleanup)
      f.instance_variable_set(:@cleanup, cleanup)
      f
    end

    def on(cell)
      x = cell.v
      x = x.v while x.is_a?(Cellular) && (!x.is_a?(Cell) || x.is_a?(Temp))
      yield(x, cell)
    end

    # Runs a value's Drop impl, then its fields', the way rustc's drop glue does.
    # Several, one after the other, even if dropping one of them panics.
    def drop_all(*list) = drop_each(list)

    def drop_each(list, i = 0)
      while i < list.size
        i += 1
        drop(list[i - 1])
      end
      nil
    ensure
      drop_each(list, i) if i < list.size
    end

    # `list.each`, and if one of them panics, the rest before that goes any further.
    def in_spite(list, i = 0, &f)
      while i < list.size
        i += 1
        f.(list[i - 1])
      end
      nil
    ensure
      in_spite(list, i, &f) if i < list.size
    end

    def drop(x)
      return if x.nil?
      case x
      when Proc
        f = x.instance_variable_get(:@cleanup)
        x.instance_variable_set(:@cleanup, nil) if f
        f&.call
      when ::Integer, Float, Symbol, ::String, true, false then nil
      when Option::Some, Result, Poll then x.is_a?(Poll) && x.is_pending ? nil : drop(x.move_out(0))
      when Reverse then drop(x.move_out(0))
      when ::Range, Span then drop_all(x.begin, x.end)
      when Bound::Included, Bound::Excluded, ControlFlow, Cow::Owned then drop(x.move_out(0))
      when Value
        begin
          x.drop! if x.respond_to?(:drop!)
          x.drop_in!(me = Cell.temp(x)) if x.respond_to?(:drop_in!)
        ensure
          x = me.v if me
          x.drop_fields if x.respond_to?(:drop_fields)
        end
      # What is left of an array that something was moved out of goes back to front.
      when Array then drop_each(x.broken? ? x.pieces : x)
      when BTreeMap then drop_each(x.to_a.flatten(1))
      # Of these std leaks the rest if dropping one panics.
      when Hash, HashTable then x.to_a.each { |k, v| drop_all(k, v) }
      when Set, BTreeSet, HashTableSet, BinaryHeap then drop_each(x.to_a)
      when Rc, Weak, Guard, Iter, Entry, Sender, Receiver, Future, Waker, TableWaker, JoinHandle then x.release
      when Cell then drop(x.v)
      when LazyLock then drop(x.get)
      when Lazy then drop(x.peek)
      when Dyn then drop(x.v)
      when PoisonError then drop(x.into_inner)
      end
      nil
    end

    def drop_parts(x, parts)
      return parts ? drop(x) : nil unless parts.is_a?(Array)
      case x
      when ::Range, Span then in_spite([x.begin, x.end]) { |v| drop_parts(v, parts[0]) }
      when Bound::Included, Bound::Excluded, ControlFlow::Break, Cow::Owned then drop_parts(x.move_out(0), parts[0])
      when ControlFlow::Continue then drop_parts(x.move_out(0), parts[1])
      when Tuple then in_spite(x.each_index.to_a) { |i| drop_parts(x[i], parts[i]) }
      when Hash, BTreeMap, HashTable then in_spite(x.to_a) { |pair| in_spite([0, 1]) { |i| drop_parts(pair[i], parts[i]) } }
      when Array, Set, BTreeSet, HashTableSet, BinaryHeap then in_spite(x.to_a) { |v| drop_parts(v, parts[0]) }
      when Option::Some, Result::Ok, Poll::Ready then drop_parts(x.move_out(0), parts[0])
      when Result::Err then drop_parts(x.move_out(0), parts[1])
      when Rc then x.release(parts)
      when Iter, Weak, Guard, Entry then x.release
      when OnceCell, OnceLock then x.v.is_a?(Option) ? drop_parts(x.v, parts) : drop_parts(x.v, parts[0])
      when Cell then drop_parts(x.v, parts[0])
      when Reverse then drop_parts(x.move_out(0), parts[0])
      when PoisonError then drop_parts(x.into_inner, parts[0])
      else drop(x) # one end of a channel, say, has nothing to look into but has to be let go
      end
      nil
    end

    # ---- unsafe ----

    # `require "fiddle"`, which needs RubyGems from Ruby 4 on.
    def load_fiddle
      require "fiddle"
    rescue LoadError
      raise if defined?(::Gem)
      require "rubygems"
      require "fiddle"
    end

    # The nearest float with that many bits, ties to even: Rational#to_f does not promise that.
    def round_ratio(r, bits)
      num, den = r.numerator.abs, r.denominator
      least = bits == 24 ? -149 : -1074
      exp = [num.bit_length - den.bit_length - bits, least].max
      loop do
        q, rem = exp >= 0 ? num.divmod(den << exp) : (num << -exp).divmod(den)
        next exp += 1 if q.bit_length > bits
        half = 2 * rem <=> (exp >= 0 ? den << exp : den)
        q += 1 if half > 0 || (half == 0 && q.odd?)
        x = Math.ldexp(q, exp)
        return r < 0 ? -x : x
      end
    end

    def ffi_type(t)
      return Fiddle::TYPE_VOID if t == :void
      return Fiddle::TYPE_FLOAT if t == :f32
      return Fiddle::TYPE_DOUBLE if t == :f64
      base = { i8: Fiddle::TYPE_CHAR, i16: Fiddle::TYPE_SHORT, i32: Fiddle::TYPE_INT, i64: Fiddle::TYPE_LONG_LONG, isize: Fiddle::TYPE_LONG_LONG }
      base[t] || (base[t.to_s.sub("usize", "isize").sub("u", "i").to_sym]&.-@) || Fiddle::TYPE_VOIDP
    end

    # ---- async ----

    def exit(code)
      LocalKey.finish if defined?(LocalKey)
      begin
        $stdout.flush
      rescue SystemCallError
        nil # nobody is left to be told
      end
      exit!(code)
    end
    # Equality for types with floats in them, where identity is not enough.
    def eq(a, b)
      a = a.v if a.is_a?(Cow)
      b = b.v if b.is_a?(Cow)
      a = a.to_a if a.is_a?(Slice)
      b = b.to_a if b.is_a?(Slice)
      return a.size == b.size && a.each_with_index.all? { |x, i| eq(x, b[i]) } if a.is_a?(Array)
      return a.size == b.size && a.all? { |k, v| b.key?(k) && eq(v, b[k]) } if a.is_a?(Hash)
      return b.is_a?(Rc) && (a.surely?(b) || eq(a.v, b.v)) if a.is_a?(Rc)
      return b.is_a?(Cellular) && eq(a.v, b.v) if a.is_a?(Cellular) && !a.address?
      return a == b && !nan_in?(a.start) && !nan_in?(a.end) if a.is_a?(Span)
      return b.is_a?(BTreeMap) && a.size == b.size && a.ks.each_index.all? { |i| eq(a.ks[i], b.ks[i]) && eq(a.vs[i], b.vs[i]) } if a.is_a?(BTreeMap)
      return a == b unless a.is_a?(Value) && a.method(:==).owner == Value
      a.discr_key == b.discr_key && a.deconstruct.zip(b.deconstruct).all? { |x, y| eq(x, y) }
    end

    def cmp(a, b) = Ordering.of(a <=> b)
    def partial_cmp(a, b) = (c = order(a, b)) && !(c == 0 && nan_in?(a)) ? Some[Ordering.of(c)] : None

    # Ruby takes any object, even NaN, to be equal to itself if it finds it inside another. So if two
    # things came out as equal: did they?
    def nan_in?(x)
      case x
      when ::Integer, ::String, ::Symbol then false
      when ::Float, F32 then x.nan?
      when ::Array, Slice then x.to_a.any? { |y| nan_in?(y) }
      when Rc, Cell, Cow then nan_in?(x.v)
      when BTreeMap then nan_in?(x.vs)
      when Value then !x.respond_to?(:cmp) && !x.respond_to?(:partial_cmp) && x.deconstruct.any? { |y| nan_in?(y) }
      end
    end

    # What std finds with partial_cmp, `<`, `<=` and `>=`. Nearly always that is what cmp says; if a
    # program may tell them apart, runtime/orders.rb does.
    def orders_differ? = false
    def order(a, b) = a <=> b
    def lt?(a, b) = (c = a <=> b) ? c < 0 : false
    def le?(a, b) = (c = a <=> b) ? c < 0 || c == 0 && !nan_in?(a) : false
    def ge?(a, b) = (c = a <=> b) ? c > 0 || c == 0 && !nan_in?(a) : false
    def deref(x) = x.is_a?(Cellular) ? x.v : x
    def ne(a, b) = !eq(a, b)
    def assign(r, x) = r.is_a?(Cellular) && !whole?(r, x) ? r.v = x : r.replace(x)
    # What was in a Cow, or in one that a coercion has opened already. The block turns what it owned into what it lends.
    def owned(x)
      return yield(x.v) if block_given? && x.is_a?(Cow::Owned)
      (x.is_a?(Cow) ? x : Cow::Borrowed[x]).into_owned
    end

    # `(Bound, Bound)` as a range of positions in something that long; what the block does if it is not inside.
    def limits(pair, size)
      lo, hi = pair
      last = hi.equal?(Bound::Unbounded) ? size : hi.v
      return yield(0, last) if last > size || last == size && hi.is_a?(Bound::Included)
      last += 1 if hi.is_a?(Bound::Included)
      first = lo.equal?(Bound::Unbounded) ? 0 : lo.v
      return yield(first, last) if first > last || first == last && lo.is_a?(Bound::Excluded)
      (lo.is_a?(Bound::Excluded) ? first + 1 : first)...last
    end

    # Are these Cells of the program's, and no cells that stand for what is in them?
    def whole?(r, x) = x.is_a?(Cell) && !x.stands_in? && r.is_a?(Cell) && !r.stands_in?

    def replace(r, x)
      return r.swap(x) if r.is_a?(Cellular) && !whole?(r, x)
      old = keep(r)
      r.replace(x)
      old
    end

    def swap(a, b)
      return a.replace(b.dup.tap { b.replace(a) }) && nil if whole?(a, b)
      old = a.is_a?(Cellular) ? a.v : keep(a)
      assign(a, b.is_a?(Cellular) ? b.v : b)
      assign(b, old)
      nil
    end
    def with(base, changes) = base.dup.tap { |b| changes.each { |k, v| b.instance_variable_set(IVARS[k], v) } }

    def iter(x)
      return x if x.is_a?(Iter)
      return iter(x.v) if x.is_a?(Dyn)
      return x.v.is_a?(Struct) ? iter(x.v) : iter_cell(x) if x.is_a?(Cellular)
      return UserIter.new(x.is_a?(Enum) ? Cell.new(x) : x) if x.is_a?(Value) && x.respond_to?(:next)
      x.iter
    end

    def iter_cell(cell) = UserIter.new(cell)

    # ---- integers ----

    def int_error(kind) = Err[ParseIntError[kind: kind]]

    def parse_int(s, type, radix = 10)
      raise Panic, "from_ascii_bytes_radix: radix must lie in the range `[2, 36]` - found #{radix}" unless radix.between?(2, 36)
      return int_error(IntErrorKind::Empty) if s.empty?
      if radix == 10 && s.match?(/\A[0-9]+\z/)
        n = s.to_i
        return n > INT_RANGES[type].end ? int_error(IntErrorKind::PosOverflow) : Ok[n]
      end
      digits = [*"0".."9", *"a".."z"].first(radix).join
      sign = type.start_with?("i") ? "[+-]?" : "\\+?"
      return misread(s, type, radix, /\A#{sign}(?=.)/m, digits) unless s.match?(/\A#{sign}[#{digits}]+\z/i)
      n = s.to_i(radix)
      return int_error(IntErrorKind::PosOverflow) if n > INT_RANGES[type].end
      return int_error(IntErrorKind::NegOverflow) if n < INT_RANGES[type].begin
      Ok[n]
    end

    # std goes digit by digit, so a number may be too large before anything is wrong with it.
    def misread(s, type, radix, sign, digits)
      range, minus = INT_RANGES[type], type.start_with?("i") && s.start_with?("-")
      n = 0
      s.sub(sign, "").each_char do |c|
        d = digits.index(c.downcase)
        return int_error(IntErrorKind::InvalidDigit) unless d
        n = minus ? n * radix - d : n * radix + d
        return int_error(minus ? IntErrorKind::NegOverflow : IntErrorKind::PosOverflow) unless range.cover?(n)
      end
    end

    def parse_float(s, single = false)
      if s.match?(/\A[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?\z/i)
        x = s.count("0-9") < 16 ? s.to_f : exact_float(s, single ? 24 : 53)
        return Ok[single ? x.f32 : x]
      end
      x = case s
          when /\A\+?inf(inity)?\z/i then Float::INFINITY
          when /\A-inf(inity)?\z/i then -Float::INFINITY
          when /\A[+-]?nan\z/i then Float::NAN
          else return Err[ParseFloatError[kind: s.empty? ? FloatErrorKind::Empty : FloatErrorKind::Invalid]]
          end
      Ok[single ? x.f32 : x]
    end

    # Any number of digits, rounded once.
    def exact_float(s, bits)
      mant, exp = s.downcase.split("e")
      return s.to_f if exp && exp.to_i.abs > 5000 + s.size
      whole, frac = mant.split(".")
      places = frac.to_s.size
      r = "#{whole}#{frac}".to_i.abs * 10.to_r**(exp.to_i - places)
      x = r.zero? ? 0.0 : round_ratio(r, bits)
      s.start_with?("-") ? -x : x
    end

    # ---- chars and strings ----

    def char(n) = n.is_a?(Symbol) ? n : [n].pack("U").to_sym
    def string(x) = x.is_a?(::String) ? x.dup : (x.is_a?(Rc) ? string(x.v) : display(x))

    # ---- formatting ----

    def display(x)
      case x
      when ::String, ::Integer, true, false then +x.to_s
      when Float then +float(x, false)
      else
        f = Formatter.new
        f.display(x)
        f.out
      end
    rescue FormatStop
      panic_in("alloc/src/string.rs:3037:14", "a Display implementation returned an error unexpectedly: Error")
    end

    def format_failed = panic_in("alloc/src/fmt.rs:657:14", +"a formatting trait implementation returned an error when the underlying stream did not: Error")

    # The shortest decimal that reads back as this float: its digits, and where the point goes.
    # ["123", 1] is 1.23.
    def digits_of(x)
      mant, exp = (x.is_a?(F32) ? short_f32(x.to_f.abs) : x.abs.to_s).split("e")
      whole, frac = mant.split(".")
      digits = "#{whole}#{frac}"
      lead = digits[/\A0*/].size
      digits = digits.gsub(/\A0+|0+\z/, "")
      return ["0", 1] if digits.empty?
      point = whole.size - lead + exp.to_i
      [tie_up(x.to_f.abs, digits, digits.size - point), point]
    end

    # Of two decimals equally near, C picks the even one and Rust the larger. A tie takes a float with
    # exactly one more decimal place than `digits` has, and so with that many binary places.
    def tie_up(x, digits, places)
      return digits unless places.between?(0, 80) && digits.getbyte(-1).even?
      scaled = Math.ldexp(x, places + 1)
      return digits unless scaled < 2.0**53 && scaled % 2 == 1
      digits.to_i << (places + 1) < scaled.to_i * 10**places ? digits.succ : digits
    end

    F32_SMALL = 9.999999747378752e-05 # what 1e-4 is for an f32

    def short_f32(x)
      1.upto(9) do |p|
        s = format("%.#{p - 1}e", x)
        return s if F32.round(s.to_f) == x
        # Floats are denser below a power of two than above, so the nearest decimal can miss when the next one up does not.
        next if s.to_f > x || Math.frexp(x)[0] != 0.5
        mant, exp = s.split("e")
        s = "#{mant.delete(".").to_i + 1}e#{exp.to_i - p + 1}"
        return s if F32.round(s.to_f) == x
      end
    end

    def float(x, debug)
      return "NaN" if x.nan?
      return x.to_f > 0 ? "inf" : "-inf" if x.infinite?
      size = x.to_f.abs
      return float_exp(x, nil, "e") if debug && size != 0 && (size < (x.is_a?(F32) ? F32_SMALL : 1e-4) || size >= 1e16)
      digits, point = digits_of(x)
      sign = x.negative_sign? ? "-" : ""
      return "#{sign}0.#{"0" * -point}#{digits}" if point <= 0
      return "#{sign}#{digits}#{"0" * (point - digits.size)}#{".0" if debug}" if point >= digits.size
      "#{sign}#{digits[0, point]}.#{digits[point..]}"
    end

    # `{:?}` as a string; `opts` carries `{:#?}` and `{:.2?}` down to the leaves.
    def debug(x, opts = nil)
      f = Formatter.new(opts)
      f.debug(x)
      f.out
    rescue FormatStop
      Rust.format_failed
    end

    UNPRINTABLE = /[\p{Cc}\p{Co}\p{Cf}\p{Cn}\p{White_Space}\p{Grapheme_Extend}\p{Default_Ignorable_Code_Point}&&[^ \u{FF9E}\u{FF9F}]]/

    def escape(c)
      case c
      when "\n" then "\\n"
      when "\t" then "\\t"
      when "\r" then "\\r"
      when "\0" then "\\0"
      when "\\" then "\\\\"
      when "\"" then "\\\""
      when "'" then "\\'"
      else ((f = recent(c)) ? f.include?("e") : c.match?(UNPRINTABLE)) ? "\\u{#{c.ord.to_s(16)}}" : c
      end
    end

    SPEC = /\A(?:(.)?([<^>]))?(?:(\+)|(-))?(#)?(0)?(\d+|\$)?(?:\.(\d+|\$))?([xXbeEopP]|[xX]?\?)?\z/m
    # A format spec, taken apart. `$` stands for a width or precision among the arguments.
    def spec(text, args = PLAIN)
      return (@specs ||= {})[text] ||= read_spec(text, []) if args.empty?
      read_spec(text, args.dup)
    end

    def read_spec(text, args)
      m = SPEC.match(text) or raise("Verneuil does not know the format spec {:#{text}}")
      fill, align, plus, minus, alt, zero, width, prec, type = m.captures
      raise Panic, "Formatting argument out of range" if args.first(2).any? { |n| n.is_a?(::Integer) && n > 65535 }
      { fill: fill, align: align, plus: plus, minus: minus, alt: alt, pretty: alt, zero: zero,
        width: width == "$" ? args.shift : width&.to_i, prec: prec == "$" ? args.shift : prec&.to_i,
        type: type && type[-1], hex: type&.size == 2 ? type[0] : nil }.freeze
    end

    def bare_pointer(x) = x.nil? ? 0 : (x.is_a?(::Integer) ? x : x.object_id)

    # format!("{x:spec}"). `bits` is the width of the signed integers in x, for `{:x?}`.
    def fmt(x, text, *args, bits: nil, refs: nil)
      opts = spec(text, args)
      opts = opts.merge(bits: bits, refs: refs) if bits || refs
      f = Formatter.new(opts)
      f.show(x, opts[:type])
      f.out
    rescue FormatStop
      Rust.format_failed
    end

    # sprintf("%.3f") would do, if it did not get the last digit wrong now and then.
    def float_fixed(x, prec)
      return float(x, false) if x.nan? || x.infinite?
      digits = scaled(x.to_f.abs, prec).to_s.rjust(prec + 1, "0")
      "#{"-" if x.negative_sign?}#{digits[0, digits.size - prec]}#{"." if prec > 0}#{digits[digits.size - prec..]}"
    end

    # x * 10**places as an integer, ties to even.
    def scaled(x, places)
      r = x.to_r
      num, den = r.numerator, r.denominator
      places < 0 ? den *= 10**-places : num *= 10**places
      q, rest = num.divmod(den)
      q += 1 if rest * 2 > den || (rest * 2 == den && q.odd?)
      q
    end

    def float_exp(x, prec, type)
      return float(x, false) if x.nan? || x.infinite?
      if prec
        size = x.to_f.abs
        exp = size == 0 ? 0 : Math.log10(size).floor
        exp += 1 while (digits = scaled(size, prec - exp)) >= 10**(prec + 1)
        exp -= 1 while size > 0 && (digits = scaled(size, prec - exp)) < 10**prec
        digits = digits.to_s.rjust(prec + 1, "0")
        return "#{"-" if x.negative_sign?}#{digits[0]}#{"." if prec > 0}#{digits[1..]}#{type}#{exp}"
      end
      digits, point = digits_of(x)
      "#{"-" if x.negative_sign?}#{digits[0]}#{"." if digits.size > 1}#{digits[1..]}#{type}#{digits == "0" ? 0 : point - 1}"
    end

    # `{:e}` for an integer keeps every digit it has.
    def int_exp(x, prec, type)
      digits = x.abs.to_s
      exp = digits.size - 1
      if prec && exp > prec
        scale = 10**(exp - prec)
        n, rest = x.abs.divmod(scale)
        n += 1 if rest * 2 > scale || (rest * 2 == scale && n.odd?)
        digits = n.to_s
        exp += digits.size - 1 - prec
        digits = digits[0, prec + 1]
      end
      frac = prec ? digits[1..].ljust(prec, "0") : digits[1..].sub(/0+\z/, "")
      "#{"-" if x < 0}#{digits[0]}#{"." unless frac.empty?}#{frac}#{type}#{exp}"
    end

    # ---- assertions ----

    def dbg(place, x)
      $stderr.puts "#{place}#{debug(x, spec("#?"))}"
      x
    end
  end
end

Some = Rust::Option::Some
None = Rust::Option::None
Ok = Rust::Result::Ok
Err = Rust::Result::Err
Rust::FINE = Ok[nil]

# ---- core extensions: Ruby lets us, so we do ----

class Object
  def deep_dup = self
  def bit_dup = deep_dup
  # Only errors that nobody should ever see show this. Ruby would write out all that can be reached from here,
  # which for a large program's data takes hours before it says what went wrong.
  def inspect = "#<#{self.class}>"
end

class Integer
  def clamp(lo, hi = nil) = hi.nil? ? super(lo) : (lo <= hi ? super : raise(Rust::Panic, "min > max. min = #{lo}, max = #{hi}"))
  def f32 = Rust::F32.new(to_f_once)
  # Rounding straight to 24 bits; going through a double first could round twice.
  def to_f_once = bit_length <= 53 ? to_f : (s = bit_length - 40; (((self >> s) | ((self & ((1 << s) - 1)).zero? ? 0 : 1)) << s).to_f)
end

class Float
  include Rust::Real
  def f32 = Rust::F32.new(self)
  def to_bits = [self].pack("D").unpack1("Q")
  def make(x) = x
  def negative_sign? = self < 0 || (self == 0 && 1 / self < 0) || (nan? && to_bits >> 63 == 1)
  def log10 = self < 0 ? NAN : Math.log10(self)
end

class Symbol
  def clamp(lo, hi) = lo <= hi ? super : Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max")
  def ord = name.ord

  # Writes the units to the front of the caller's buffer.
  def fill(buf, units, what)
    raise Rust::Panic, format("encode_%s: need %d bytes to encode U+%04X but buffer has just %d", what.downcase.delete("-"), units.size, ord, buf.size) if units.size > buf.size
    units.each_with_index { |u, i| buf[i] = u }
    Rust::Slice.new(buf, 0, units.size)
  end
end

module Rust
  # What std::ops ranges add to Ruby's.
  module Bounds
    def iter(type = nil, wraps = false)
      lo, hi = self.begin, self.end
      return CharRangeIter.new(lo, hi, !exclude_end?) if lo.is_a?(Symbol)
      return NonZeroRangeIter.new(lo, hi, type, !exclude_end?) if lo.is_a?(Struct)
      return CountIter.new(lo, INT_RANGES[type], wraps) if type
      RangeIter.new(lo, hi && (exclude_end? ? hi : hi + 1), !exclude_end?)
    end
    def start = self.begin

    def deep_dup
      lo, hi = self.begin&.deep_dup, self.end&.deep_dup
      lo.equal?(self.begin) && hi.equal?(self.end) ? self : Rust.range(lo, hi, exclude_end?)
    end

    def with_start(x) = Rust.range(x, self.end, exclude_end?)
    def with_end(x) = Rust.range(self.begin, x, exclude_end?)
    def deconstruct_keys(_) = { start: self.begin, end: self.end }
    def start_bound = self.begin.nil? ? Bound::Unbounded : Bound::Included[self.begin]
    def end_bound = self.end.nil? ? Bound::Unbounded : (exclude_end? ? Bound::Excluded[self.end] : Bound::Included[self.end])

    def void?
      return false if self.end.nil?
      !(exclude_end? ? Rust.lt?(self.begin, self.end) : Rust.le?(self.begin, self.end))
    end
  end

  # A range of things Ruby cannot compare, such as NaN, or whose ends can be moved out of it.
  Span = ::Struct.new(:begin, :end, :exclude_end?) do
    include Bounds
    def deep_dup = Span.new(self.begin&.deep_dup, self.end&.deep_dup, exclude_end?)
    def move_out(name) = trade(name, nil)

    # What was there before.
    def trade(name, x)
      name = :begin if name == :start
      old = self[name]
      self[name] = x
      old
    end
  end
end

class Range
  include Rust::Bounds
end

module Rust
  # `a..=b` when that has been stepped through to the very end, or the end of its type. As an index
  # it is the empty place behind `b`.
  class SpentRange < ::Range
    attr_reader :start
    def initialize(start, stop)
      @start = start
      super(stop.is_a?(::Integer) ? stop + 1 : stop, stop)
    end

    def void? = true
    def iter(*) = Iter.empty
    def ==(o) = o.is_a?(SpentRange) && start == o.start && self.end == o.end
    alias eql? ==
    def hash = [start, self.end].hash
    def with_start(x) = SpentRange.new(x, self.end)
    def with_end(x) = SpentRange.new(start, x)
    def start_bound = Bound::Included[start]
    def end_bound = Bound::Excluded[start]
  end
end

class TrueClass
  include Rust::Bool
  def <=>(o) = o ? 0 : 1
end

class FalseClass
  include Rust::Bool
  def <=>(o) = o ? -1 : 0
end

class NilClass
  def <=>(o) = o.nil? ? 0 : nil
end

class Proc
  # A boxed closure handed around as `&f`.
  def v = self
  # How to make another one, for one with variables of its own: see Rust.closure and Rust.copy_closure.
  attr_writer :again, :copies
  def deep_dup = @again ? @again.call : self
  def copy = @copies ? @copies.call : self
end

class Method
  def copy = self
end

class Array
  include Comparable
  def deep_dup = plain? ? [*self] : map(&:deep_dup)
  def bit_dup = plain? ? [*self] : map(&:bit_dup)
  # Nothing but numbers or characters: what is in a list is all of one kind.
  def plain? = (x = self[0]).is_a?(::Integer) || x.is_a?(::Float) || x.is_a?(::Symbol)
  # For methods that only rearrange things; runtime/growth.rb tells the two apart.
  def refill(items) = replace(items)
  def iter = Rust::Iter.of(self)
  def ref_at(i) = Rust::IndexRef.new(self, i)
  def get(i) = i < size ? Some[self[i]] : None
  def first_opt = empty? ? None : Some[self[0]]
  def item(i) = self[i]
  def oob!(i) = raise(Rust::Panic, "index out of bounds: the len is #{size} but the index is #{i}")
  def set(i, x) = i < size ? self[i] = x : oob!(i)
  def truncate(n) = n < size ? pop(size - n) : nil
  def retain(&) = select!(&)
  def move_out(i) = self[i].tap { self[i] = nil; broken_at(i) }
  def broken_at(i) = (@broken ||= []) << i % size
  def broken? = @broken && !is_a?(Tuple)
  # What is left of an array that something was moved out of, in the order in which rustc drops it: the last stretch first.
  def pieces = [-1, *@broken.sort.uniq, size].each_cons(2).to_a.reverse.flat_map { |a, b| a < 0 ? self[0...b] : self[a + 1...b] << self[a] }
  # To the left, or to the right if negative.
  def rotate_by!(n) = n.abs <= size ? refill(rotate(n)) : raise(Rust::Panic, "assertion failed: #{n < 0 ? "k" : "mid"} <= self.len()".freeze)
  def fill_by = map! { yield }
  def copy_within(range, to)
    lo, hi = bounds(range)
    part = slice_at(lo...hi)
    raise Rust::Panic, "dest is out of bounds" if to > size - part.size
    part = part.to_a.bit_dup unless part[0].is_a?(::Numeric)
    part.each_with_index { |x, i| set(to + i, x) }
  end

  def slice_mut(range)
    if Range === range
      lo = range.begin || 0
      hi = range.end
      hi = hi ? (range.exclude_end? ? hi : hi + 1) : size
      return Rust::Slice.new(self, lo, hi - lo) if lo <= hi && hi <= size
    end
    lo, hi = bounds(range, true)
    Rust::Slice.new(self, lo, hi - lo)
  end
  def resize(n, x)
    return truncate(n) if n < size
    Rust.fits(n, 8)
    return (fill(x, size, n - size); nil) if x.is_a?(Integer)
    push(size + 1 < n ? (block_given? ? yield(x) : x.deep_dup) : x) while size < n
  end

  def swap(i, j)
    oob!(i) if i >= size
    oob!(j) if j >= size
    self[i], self[j] = self[j], self[i]
  end

  # `indexing` looks at the start first.
  def bounds(range, indexing = false)
    range = Rust.limits(range, size) { |lo, hi| range_oob!(lo, hi) } if range.is_a?(Tuple)
    lo, hi = range.begin || 0, range.end.nil? ? size : (range.exclude_end? ? range.end : range.end + 1)
    range_oob!(indexing || hi <= size ? range.start || 0 : 0, range.end || size, hi) if lo > hi || hi > size
    [lo, hi]
  end

  # Where not the place in a list is asked for but `slice::range`.
  def checked(range) = Range.new(*bounds(range), true)

  def range_oob!(lo, hi, stop = hi)
    raise Rust::Panic, "range start index #{lo} out of range for slice of length #{size}" if lo > size
    raise Rust::Panic, "slice index starts at #{lo} but ends at #{stop}" if lo > stop && stop <= size
    raise Rust::Panic, "range end index #{hi} out of range for slice of length #{size}"
  end

  def slice_at(range)
    range = Range.new(*bounds(range), true) if range.is_a?(Tuple)
    lo, hi = range.begin, range.end
    return self[lo, hi - lo] if hi && range.exclude_end? && lo && lo <= hi && hi <= size
    lo, hi = bounds(range, true)
    self[lo, hi - lo]
  end

  # Rust's sorts are stable; Ruby's is not. They only ever ask whether something is less than what came
  # before it, so a comparison that never says Equal does no harm.
  def stable_sort!
    return sort! if all?(Integer) || all?(String)
    in_order { |a, b| a <=> b }
  end

  def stable_sort_by! = in_order { |a, b| yield(a, b).discr }
  def stable_sort_by_key!(&f) = size < 2 ? self : refill(map { |x| [f.(x), x] }.in_order { |a, b| a[0] <=> b[0] }.map!(&:last))

  def in_order
    i = -1
    refill(map { |x| [x, i += 1] }.sort { |a, b| a[1] > b[1] ? (yield(a[0], b[0]) < 0 ? -1 : 1) : (yield(b[0], a[0]) < 0 ? 1 : -1) }.map!(&:first))
  end
end

module Rust
  # What arrays and slices share: views of parts, made as they are asked for.
  module Views
    # `mut`: write through to this list, rather than copy.
    def view(lo, hi, mut) = mut ? slice_mut(lo...hi) : slice_at(lo...hi)
    def refs = to_a.dup
  end

  ::Array.include(Views)

  # `&mut v[a..b]`: a window onto someone else's array. Reads copy, writes go through.
  class Slice
    include Comparable
    include Views
    attr_reader :size

    # (A `nil` at the end, or Ruby makes a list of the three to give back.)
    def initialize(base, at, size) = (@base, @at, @size = base, at, size; nil)
    def to_a = @base.instance_of?(::Array) ? @base[@at, @size] : @base.slice_at(@at...@at + @size)
    def to_ary = to_a
    def deconstruct = to_a
    def oob!(i) = raise(Panic, "index out of bounds: the len is #{@size} but the index is #{i}")
    def [](i, n = nil) = i.is_a?(::Integer) && !n ? @base[@at + i] : to_a[i, *n]
    def []=(i, x)
      @base[@at + i] = x
    end
    def fetch(i) = i < @size ? @base[@at + i] : oob!(i)
    def set(i, x) = i < @size ? @base[@at + i] = x : oob!(i)
    def ref_at(i) = @base.ref_at(@at + (i < 0 ? i + @size : i))
    def slice_mut(range)
      if ::Range === range
        # Without reading every item, only to know how many there are.
        lo = range.begin || 0
        hi = range.end
        hi = hi ? (range.exclude_end? ? hi : hi + 1) : @size
        return Slice.new(@base, @at + lo, hi - lo) if lo <= hi && hi <= @size
      end
      to_a.bounds(range, true).then { |lo, hi| Slice.new(@base, @at + lo, hi - lo) }
    end
    def replace(items)
      return (@base[@at, @size] = items; self) if items.instance_of?(::Array) && items.size == @size && @base.instance_of?(::Array)
      items.to_a.each_with_index { |x, i| self[i] = x }
      self
    end
    def swap(i, j) = (oob!(i) if i >= @size; oob!(j) if j >= @size; @base.swap(@at + i, @at + j))
    def empty? = @size == 0
    def get(i) = i < @size ? Some[@base[@at + i]] : None
    def first_opt = get(0)
    def dup = to_a.dup
    def deep_dup = to_a.deep_dup
    def ==(other) = to_a == other.to_a
    # A HashSet<Vec<T>> can be asked about a slice.
    def eql?(other) = to_a.eql?(other.to_a)
    def hash = to_a.hash
    def <=>(other) = to_a <=> other.to_a
    def each(&) = to_a.each(&)

    # In-place algorithms run on a copy, which is then written back.
    %i[stable_sort! stable_sort_by! stable_sort_by_key! reverse! fill_by rotate_by! copy_within].each do |m|
      define_method(m) { |*args, &f| replace(to_a.tap { |a| a.public_send(m, *args, &f) }) && nil }
    end

    def respond_to_missing?(m, _ = false) = Array.method_defined?(m)
    def method_missing(m, ...) = Array.method_defined?(m) ? to_a.public_send(m, ...) : super
  end
end

class Hash
  def deep_dup = to_h { |k, v| [k.deep_dup, v.deep_dup] }
  def iter = Rust::Iter.of(map { |k, v| Tuple[k, v] })
  def get_key_value(k) = (e = assoc(k)) ? Some[Tuple[*e]] : None
  def ref_at(k) = Rust::IndexRef.new(self, k)
  def get(k) = key?(k) ? Some[self[k]] : None
  def entry(k) = Rust::Entry.new(self, k)
  def retain(&) = select!(&)

  def insert(k, v)
    old = get(k)
    self[k] = v
    old
  end
end

class Set
  include Rust::SetIters
  # Of two equal items, the one in the smaller set; Ruby takes the other if they have the same size.
  def &(o) = intersection_iter(o).to_a.to_set
  def deep_dup = map(&:deep_dup).to_set
  def iter = Rust::Iter.of(to_a)
  def insert(x) = !add?(x).nil?
  def get(x) = include?(x) ? Some[find { |y| y == x }] : None
end

class String
  def clamp(lo, hi) = lo <= hi ? super : Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max")

  def deep_dup = dup
  def refill(s) = replace(s)
  def chars_iter = Rust::CharsIter.new(chars.map!(&:to_sym))
  def write_str(s) = (self << s; Rust::FINE)
  def write_char(c) = (self << c.name; Rust::FINE)
  def floor_char_boundary(i) = i >= bytesize ? bytesize : i.downto(0).find { |k| is_char_boundary(k) }
  def ceil_char_boundary(i) = i >= bytesize ? bytesize : i.upto(bytesize).find { |k| is_char_boundary(k) }

  # Panics unless `i` is between two characters; std calls it `what` where it checks.
  def boundary(i, what) = is_char_boundary(i) ? i : raise(Rust::Panic, "assertion failed: self.is_char_boundary(#{what})".freeze)

  def truncate(n) = n < bytesize ? refill(byteslice(0, boundary(n, "new_len"))) : nil

  def bytes_at(range)
    lo, hi = range.begin || 0, range.end || bytesize
    hi += 1 if range.end && !range.exclude_end?
    lo <= hi && hi <= bytesize ? byteslice(lo, hi - lo).bytes : bytes.slice_at(range)
  end

  def byte_slice(range)
    range = byte_limits(range) if range.is_a?(Tuple)
    lo, hi = range.begin || 0, range.end
    hi = hi.nil? ? bytesize : range.exclude_end? ? hi : hi + 1
    return byteslice(lo, hi - lo) if lo <= hi && (ascii_only? ? hi <= bytesize : is_char_boundary(lo) && is_char_boundary(hi))
    # `..=9` is taken for `..10` only where there is a tenth byte.
    past = !range.end.nil? && !range.exclude_end? && range.end >= bytesize
    lo, hi = range.start || 0, range.end if past # which is not where a range begins that has been used up
    [["start", lo], ["end", hi]].each { |name, i| raise Rust::Panic, "#{name} byte index #{i} is out of bounds for string of length #{bytesize}" if i > bytesize }
    raise Rust::Panic, "byte range starts at #{lo} but ends at #{hi}" if lo > hi
    name, i = is_char_boundary(lo) ? ["end", hi] : ["start", lo]
    raise Rust::Panic, "end byte index #{hi} is out of bounds for string of length #{bytesize}" if is_char_boundary(i)
    a, b = floor_char_boundary(i), ceil_char_boundary(i)
    raise Rust::Panic, "#{name} byte index #{i} is not a char boundary; it is inside #{Rust.debug(byteslice(a...b).to_sym)} (bytes #{a}..#{b} of string)"
  end

  def byte_limits(pair) = Rust.limits(pair, bytesize) { |lo, hi| bytes.range_oob!(lo, hi) }

  def slice_mut(range)
    range = byte_limits(range) if range.is_a?(Tuple)
    Rust::StrMut.over(self, range.begin || 0, byte_slice(range).bytesize)
  end

  # Patterns: a string, a char, a list of chars, or a closure on chars. All but the last are something
  # Ruby can search for by itself.
  def test?(p) = p.is_a?(Proc) || p.is_a?(Method) # a function of the program's is a Method
  def is_char_boundary(i) = i == bytesize || (i < bytesize && (ascii_only? || (getbyte(i) & 0xC0) != 0x80))

  def parse(type)
    case type
    when :f64 then Rust.parse_float(self)
    when :f32 then Rust.parse_float(self, true)
    when :String, :str then Ok[dup]
    when :char then size == 1 ? Ok[to_sym] : Err[Rust::ParseCharError[kind: empty? ? Rust::CharErrorKind::EmptyString : Rust::CharErrorKind::TooManyChars]]
    when :bool
      return Ok[self == "true"] if self == "true" || self == "false"
      Err[Rust::ParseBoolError[]]
    else Rust.parse_int(self, type)
    end
  end
end

# Memory, for programs that look at it: raw pointers, layouts, unions, allocation. Values stay
# ordinary Ruby objects. What Verneuil adds is, for each type a pointer can point at, a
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
    def whole = false # is it a plain number of so many bits?
    # All of its bytes as one String, if it is nothing but such numbers and that is quickly done.
    def image(_value) = nil
    def fix(v) = in_place? ? v.freeze : v # (not what it only points at)
    def nested? = false # Is it numbers only, and some of them in arrays or structs of their own?
    def handle? = false
    def unknown(why) = raise(Unsupported, "#{why}: it depends on internals Verneuil does not model")
    def parts(_value) = []
    def tag_of(_value) = [] # the bytes that say which variant this is, and are no part: where, and what
    def met(_value) = nil # in a place without a size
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
      list[at, @size].pack("C*").unpack1(@code)
    rescue ::TypeError
      nil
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
      when :box then p.cast(to).v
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
  class Held < Cell
    def v = @v
    def stands_in? = true
    def deep_dup = Held.new(v.deep_dup)
    def bit_dup = Held.new(v.bit_dup)
    def ==(other) = v == Rust.deref(other)
    def <=>(other) = v <=> Rust.deref(other)
    def fmt_debug(f) = f.fmt(v, "?")
    def move_out(_) = v.tap { self.v = nil }
  end

  class << self
  end

  class Dyn
    # The very Box it was, if it was one.
    def held = @cell.is_a?(Held) ? @cell : Held.new(v)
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
    def plain? = @item.plain?
    def parts(v) = Array.new(v.size) { |i| [i * @item.size, @item, i] }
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

  class Option
  end

  class Struct
    # What was in the other one is here now, but this one stays where it is.
    def replace(other)
      return other.__fill(self) if other.instance_of?(self.class) # (then it is no Through)
      other = other.deep_dup if other.frozen? && other.is_a?(Through)
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.equal?(:@mem) || iv.equal?(:@part) }
      self
    end
  end

  # See StructType#through.
  module Through
    def deep_dup = @through.then { |mem, at, type| type.copy(mem.take(at, type)) }
    def dup = deep_dup
    def replace(x) = @through.then { |mem, at, type| type.parts(x).each { |off, t, key| mem.store(at + off, t, x.instance_variable_get(key)) } && self }
    def raw = @through.then { |mem, at, type| Ptr.new(mem, at, type) }
    def ref_at(name) = @through.then { |mem, at, type| type.parts(self).find { |_, _, key| key == IVARS[name] }.then { |off, t, _| Place.new(mem, at + off, t) } }
    def ==(other) = deep_dup == other
    def hash = deep_dup.hash
    def eql?(other) = deep_dup.eql?(other)
    def fmt_debug(f) = deep_dup.fmt_debug(f)
    def deconstruct = @through[2].parts(self).map { |_, _, key| instance_variable_get(key) }
    def deconstruct_keys(_) = @through[2].parts(self).to_h { |_, _, key| [key[1..].to_sym, instance_variable_get(key)] }
    def instance_variable_get(key) = (f = field(key)) ? @through.then { |mem, at, _| mem.load(at + f[0], f[1], true) } : super
    def instance_variable_set(key, x) = (f = field(key)) ? @through.then { |mem, at, _| mem.store(at + f[0], f[1], x); x } : super
    def field(key) = @through && @through[2].parts(self).find { |_, _, k| k == key }

    # A method of the struct looks for the fields in the object. So it gets one with a copy of them, and what it has changed there goes
    # where it belongs. What it lends of that copy is what is there instead.
    def on_copy
      mem, at, type = @through
      c = deep_dup
      c.instance_variable_set(:@part, [mem, at, c])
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
      mem, at, type = @through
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
    def plain? = @items.all? { |_, type| type.plain? }
    def parts(_) = @items.each_with_index.map { |(at, type), i| [at, type, i] }
    def sub(v, i) = v.ref_at(i)
    def copy(v) = Tuple.new(@items.each_with_index.map { |(_, type), i| type.copy(v[i]) })
    def build(mem, at) = Tuple.new(@items.map { |off, type| mem.load(at + off, type) })
  end

  class StructType < Type
    attr_writer :fields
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
      if (part = v.instance_variable_get(:@part)) && part[2].equal?(v)
        mem, start = part
      else
        mem, start = Mem.root(v, whole, Cell.new(v)), 0
      end
      p.mem.home ||= [mem, start + at - p.at] unless mem.within?(p.mem)
      Ptr.new(mem, start, self, p.extra)
    end

    def in_place? = true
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
      v.instance_variable_set(:@through, [mem, at, self])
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

    # A number written where others of its values say which variant it is may make it another one: `None` is a 0 in an
    # `Option<NonZeroU16>`.
    def inside(cell, off, size, want = nil)
      return if want && !want.in_place? && !want.handle? && @tag && off < @tag[0] + @tag[1] && off + size > @tag[0] && !cell.v.is_a?(Garbled) && !variant(cell.v)[0]
      super
    end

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
    F32 = SingleType.new("f32", 4, 4)
    Bool = BoolType.new("bool", 1, 1)
    Unit = UnitType.new("()", 0, 1)
    BYTES = SliceType.new("[u8]", U8)
    BEHIND = {} # what the trait objects of this program are made of, by name

    class << self
      def struct(...) = StructType.new(...)
      def range(...) = RangeType.new(...)
      def tuple(...) = TupleType.new(...)
      def enum(...) = EnumType.new(...)
      def slice(...) = SliceType.new(...)
      def dyn(name) = DynType.new(name, nil, 8)
      def open(...) = OpenType.new(...)
      def opaque(...) = OpaqueType.new(...)
      def raw(...) = RawType.new(...)
      def wrap(...) = WrapType.new(...)
      def ptr(name, size = 8, &) = HandleType.new(name, size, :ptr, true, &)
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
    # a Vec is both three words on the stack and the buffer they point to.
    def self.of(obj, slot = :@mem)
      mem = obj.frozen? ? (FROZEN[obj] ||= {})[slot] : obj.instance_variable_get(slot)
      return mem if mem && mem.owner.equal?(obj)
      mem = yield
      if :@mem.equal?(slot) && (part = obj.instance_variable_get(:@part)) && part[2].equal?(obj)
        mem.home ||= part.first(2) unless part[0].within?(mem)
      end
      obj.frozen? ? FROZEN[obj][slot] = mem : obj.instance_variable_set(slot, mem)
      mem
    end

    # What a cell holds. A RefCell and so on have more than that, so somebody may point to the whole of one as well.
    def self.inside(cell, &)
      return of(cell, &) unless [RefCell, Mutex, RwLock, OnceCell, OnceLock].any? { |c| cell.instance_of?(c) }
      of(cell, :@mem_in, &).tap { |m| m.home ||= cell.instance_variable_get(:@part)&.then { |p| p.first(2) if p[2].equal?(cell) && !p[0].within?(m) } }
    end

    FROZEN = {}.compare_by_identity

    # The same for what is in a map or a tuple, by its key. (Not a variable for each: a map has any number of keys, and
    # Ruby crashes when an object has a hundred thousand variables.)
    def self.at_key(obj, key)
      all = of(obj, :@mems) { new(nil, 1, obj) }
      (all.by_key ||= {})[key] ||= yield
    end

    def self.root(obj, type, cell, slot = :@mem)
      mem = of(obj, slot) { new(nil, type.align, obj) }
      mem.slots[0] = [type, cell] if mem.slots.empty? || (mem.slots[0][0].is_a?(DynType) && !type.is_a?(DynType))
      mem
    end

    def self.of_rc(rc)
      box = rc.box
      of(box, :@mem) do
        mem = new(nil, 8, box)
        mem.rc = box
        mem
      end
    end

    CODE = {}
    def self.of_code(f) = CODE[f] ||= new(1, 1, f).tap { |m| m.code = f }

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
      of(list, :@buffer) { new(nil, item.align, list) }.tap { |m| m.slots[0] ||= [Buffer.new(item), Cell.new(list)] }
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
      mem = obj.instance_variable_get(type.is_a?(ArrayType) ? :@buffer : :@mem)
      # Nobody has pointed at it yet, but whoever does may want to go back from there to the whole.
      return obj.instance_variable_set(:@part, [*place, obj]) if mem.nil? && !type.is_a?(ArrayType)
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
      def method_missing(*) = ::Kernel.raise(::Rust::Unsupported, "these bytes are in use as something else, through a pointer")
      def respond_to_missing?(*) = false
      def nil? = false
      def is_a?(_) = false
      def ==(_) = method_missing
    end
    STALE = Stale.new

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
        cell.v.replace(x) unless cell.v.equal?(x)
      else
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

  NOTHING = Mem.new(0, 1)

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

  # In a variable that something was moved out of: where that was, if anybody can tell.
  class Vacated
    attr_reader :place
    def initialize(place) = (@place = place)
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
        mem = Mem.of(obj, :"@mem_#{ivar[1..]}") { Mem.new(nil, type.align, obj).tap { |m| m.slots[0] = [type, x] } }
        # What a variant or a struct holds is part of it, and that may know where it is.
        if mem.home.nil? && obj.is_a?(Value) && (whole = obj.instance_variable_get(:@mem)) && whole.owner.equal?(obj) && [EnumType, StructType].include?(whole.slots[0]&.first.class)
          at, = whole.slots[0][0].parts(obj).find { |_, _, k| k == ivar }
          mem.home = [whole, at] if at
        end
        new(mem, 0, type)
      when Guard then of(x.cell, type)
      when AtomicView then of(x.instance_variable_get(:@cell), type)
      when CellView then of(x.instance_variable_get(:@place), type)
      when Mutex, RwLock then itself?(x, type.name) ? new(Mem.root(x, type, Cell.new(x)), 0, type) : of(x.inside, type)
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
        return new(Mem.inside(x) { Mem.new(nil, type.align, x).tap { |m| m.slots[0] = [type, x] } }, 0, type) if (x.is_a?(Cell) || x.is_a?(Ref)) && !(type.is_a?(WrapType) && type.wraps?(x)) && !(type.is_a?(OpaqueType) && itself?(x, type.name))
        return new(Mem.buffer(x, type.item), 0, type) if type.is_a?(ArrayType) && x.is_a?(Array)
        return new(Mem.root(x, type, Cell.new(x)), 0, type) if type.in_place? && IMMEDIATE.none? { |c| c === x }
        # Only the value is left of this reference.
        new(Mem.alloc(type.sized? ? type.size : nil, type.align, type => x).tap { |m| m.home = :lost }, 0, type)
      end
    end

    # Is this RefCell what the type says, and not just where something of that type is, like the RefCell in another one?
    def self.itself?(x, name)
      return false unless x.is_a?(Cellular) && name.start_with?(own = "#{x.class.name.delete_prefix("Rust::")}<")
      !x.v.is_a?(Cellular) || itself?(x.v, name[own.size...-1])
    end

    # What C passes to a main.
    def self.args(type, list) = items(list.map { |s| items([*s.bytes, 0], T::U8).cast(type.to) } << null(type.to), type)

    # A field of something that is sized only for those who made it. Maybe they left word.
    def self.part(x, key, type)
      name = IVARS[key]
      known = x.instance_variable_get(:@mem)&.slots&.[](0)&.first
      at, = known.parts(x).find { |_, _, k| k == name } if known.is_a?(StructType)
      return of(x, known).field(at, type) if at
      v = x.instance_variable_get(name)
      of(IMMEDIATE.any? { |c| c === v } || !type.in_place? ? x.ref_at(key) : v, type)
    end

    IMMEDIATE = [::Integer, ::Float, ::Symbol, true, false, nil].freeze

    def self.list(x, type, at, size)
      item = type.item
      return new(Mem.string(x), at, type, size) if x.is_a?(::String)
      new(Mem.buffer(x, item), Mem::Buffer.place(x, at, item.size) * item.size, type, size)
    end

    def self.items(x, type)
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

    def self.temp(type, x) = type.in_place? ? of(x, type) : new(Mem.alloc(type.sized? ? type.size : nil, type.align, type => x), 0, type)
    def self.code(f, type) = new(Mem.of_code(f), 0, type)
    def self.null(type) = new(nil, 0, type)
    def self.dangling(type) = new(nil, type.align, type)
    def self.at(addr, type)
      addr %= 1 << 64 # `-1 as *const u8`
      mem, at = Mem.at(addr)
      mem ? new(mem, at, type) : new(nil, addr, type)
    end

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
      nowhere! if @mem.nil?
      return @extra.call(@mem.load(@at, @extra.type)) if @extra.is_a?(Unsize)
      @mem.load(@at, @type)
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
      nowhere! if @mem.nil?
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

    # The same, to be changed through what this returns.
    def live
      return v if unsized? || @mem.nil? || @extra
      x = @mem.load(@at, @type, true)
      return x unless x.nil? && @type.is_a?(RawType)
      # `(*p).write(x)` where a Vec has room, but nothing yet: a MaybeUninit is there all the same.
      @mem.store(@at, @type, @type.wrap(Mem.new(@type.size, @type.align)))
      @mem.load(@at, @type, true)
    end

    def taken = unsized? || @mem.nil? || @extra ? v : @mem.take(@at, @type)

    # The slice this points at: the very object if it is all of one.
    def slice
      item = @type.item
      if @mem && (type, cell = @mem.slots[0]) && type.is_a?(Mem::Buffer) && type.item.same?(item)
        list = cell.v
        return list if @at == 0 && @extra == (list.is_a?(::String) ? list.bytesize : list.size) && @type.str? == list.is_a?(::String)
        return list.byteslice(@at, @extra).force_encoding("UTF-8") if @type.str? && list.is_a?(::String)
        if list.is_a?(Array) && !@type.str? && item.size > 0 && @at % item.size == 0
          at = Mem::Buffer.place(list, @at / item.size, item.size, true)
          # What is written beyond the end of a Vec only the pointer knows how to find.
          return Slice.new(list, at, @extra) if at + @extra <= list.size
        end
      end
      return (0...@extra).map { |i| (self.cast(T::U8) + i).v }.pack("C*").force_encoding("UTF-8") if @type.str?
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
    def slice_at(range) = range.map { |i| self[i] }

    def cast(type)
      return self if type.equal?(@type)
      # From the first field of a struct back to all of it: that is in the memory which this one is a part of.
      home = @mem&.home
      return Ptr.new(home[0], home[1] + @at, @type, @extra).cast(type) if home.is_a?(Array) && type.sized? && (@at < 0 || @at + type.size > @mem.extent)
      Ptr.new(@mem, @at, type, type.is_a?(SliceType) || type.is_a?(DynType) || type.tail ? @extra : nil)
    end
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
    def +(n) = add(n)

    # The object here, which from now on knows that this is where it is.
    def linked
      x = v
      Ptr.of(x, @type)
      settle
      Ptr.link_parts(@mem, @at, @type, x) if @mem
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
    def lost? = @mem && @mem.home == :lost
    def place = lost? ? raise(Unsupported, "Verneuil lost track of where this reference points") : @mem.outermost(@at)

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
    def slice_of(n, type)
      raise Unsupported, "#{n} items of memory that is not Ruby's would have to be copied" if n > 1 << 28 && @mem.is_a?(Foreign) && type.size > 0
      Ptr.new(@mem, @at, type, n)
    end
    def len = @extra
    def replace(x) = (self.v = x; self)

    # Copies whatever is there, even if it is nothing yet.
    def peek
      return [@type, @type.build(NOTHING, 0)] if @type.size == 0
      nowhere! if @mem.nil?
      _, t, _, exact = @mem.find(@at, @type)
      exact || t || @mem.bytes_written?(@at, @type.size) ? [@type, read] : [nil, nil]
    end

    def write_bytes(byte, n)
      size = n * unit
      return if size == 0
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

    def size_behind = wide? ? @extra * @type.item.told_size : unsized? ? @type.told_with(@extra) : behind.told_size
    def behind = @extra.is_a?(Unsize) ? @extra.type : @extra.is_a?(::String) ? T::BEHIND.fetch(@extra) : @type.is_a?(DynType) ? @mem.slots[0][0] : @type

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
    def deconstruct = @base.is_a?(Ptr) ? Array.new(@size) { |i| lent_at(i) } : to_a

    def window = @base.is_a?(Slice) ? @base.window.then { |b, at, _| [b, at + @at, @size] } : [@base, @at, @size]
  end

  # ---- C ----

  # Memory that C gave us. Offsets are its real addresses.
  class Foreign < Mem
    def initialize = super(nil, 1, self)
    def addr = 0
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

  # A C function that takes pointers. C cannot see into Ruby's objects, so for the length of the
  # call it gets a copy of the memory each pointer leads to, and what it changes is copied back.
  class Foreigner
    def initialize(f, args, ret) = (@f, @args, @ret = f, args, ret)

    def call(*args)
      lent = {}.compare_by_identity
      # What says how large a buffer is, mostly a size_t. An int may be anything, so only small ones count, and only alone.
      sizes = args.zip(@args).select { |x, type| x.is_a?(::Integer) && x > 0 && %i[usize u64 i32 u32].include?(type) }.partition { |_, type| %i[usize u64].include?(type) }
      @sizes = (sizes[0].any? ? sizes[0] : sizes[1].select { |x, _| x < 1 << 20 }).map(&:first)
      args = args.zip(@args).map { |x, type| type == :ptr ? lend(x, lent) : type.start_with?("fn ") ? callback(x, type) : x }
      out = @f.call(*args)
      lent.each { |mem, (copy, before, room, at)| give_back(mem, copy, before); fill_room(mem, copy, before.size, room, at + (out.is_a?(::Integer) ? out : 0)) if room }
      @ret == :ptr ? ours(out, lent) : out
    ensure
      lent&.each_value { |copy, _| Fiddle.free(copy.to_i) }
    end

    def lend(p, lent)
      p = Ptr.of(p, T::U8) unless p.is_a?(Ptr)
      return p.at if p.mem.nil? || p.mem.is_a?(Foreign)
      mem, at = p.place
      copy, = lent[mem] ||= begin
        bytes = mem.bytes(0, mem.used)
        room = room_in(mem, bytes.size)
        space = Fiddle::Pointer.new(Fiddle.malloc([bytes.size + room.to_s.bytesize, 1].max))
        space[0, bytes.size] = bytes.pack("C*") unless bytes.empty?
        space[bytes.size, room.bytesize] = room if room
        [space, bytes, room, at]
      end
      copy.to_i + at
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

    def give_back(mem, copy, before)
      return if before.empty?
      after = copy[0, before.size].bytes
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

  class << self
    # A C function that somebody has the address of.
    def ffi_at(addr, args, ret)
      raise Unsupported, "this is not a pointer to a function" if addr < 4096
      load_fiddle
      (@ffi ||= {})[addr] ||= Foreigner.new(Fiddle::Function.new(addr, args.map { |a| ffi_type(a) }, ffi_type(ret)), args, ret)
    end
  end

  # ---- alloc ----

  class << self
    # `*r = list`: whoever has a pointer to what is in that list still has one.
    def move_in(place, x)
      return place if place.equal?(x)
      mem = Mem.buffer_of(x)
      place.replace(x)
      Mem.hand_over(mem, place)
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
        heap ? move_in(at, x) : at.replace(x)
      end
      at
    end

    def map?(x) = [::Hash, HashTable, Set, HashTableSet, BTreeMap, BTreeSet, BinaryHeap].any? { |c| c === x }
    # (What is only shown of a map, or of a list on the heap, goes with that.)
    def pointed?(x, heap = false) = x.instance_variables.any? { |iv| iv.equal?(:@buffer) || iv.equal?(:@mems) ? !heap && x.is_a?(::Array) : iv.start_with?("@mem") }
    # Does somebody point to something in this map?
    def shown?(x) = x.instance_variable_defined?(:@mems) || x.instance_variables.any? { |iv| (l = x.instance_variable_get(iv)).is_a?(::Array) && l.instance_variable_defined?(:@buffer) }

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
      inner = Mem.at_key(mem, at.at) { Mem.new(type.size, type.align, mem).tap { |m| m.slots[0] = [type, Ref.new(-> { at.v }, ->(x) { at.v = x })] } }
      Ptr.new(inner, 0, type)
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

    def allocate(layout) = Ok[alloc(layout, T::U8).slice_of(layout.size, T::BYTES)]

    # (A process has 2^46 bytes of room at most: then it is a null pointer.)
    def alloc(layout, type)
      return Ptr.new(nil, layout.size == 0 ? layout.align : 0, type) if layout.size == 0 || layout.size >= 1 << 46
      Ptr.new(Mem.new(layout.size, layout.align), 0, type)
    end
  end
end

class Array
  def live_at(i) = fetch(i) # see Rust::Slice
end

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

  class ByRef
    def fmt_debug(f) = f.fmt(@it, "?")
  end
end

Rust::Iter.untraced = true

# The part of the Verneuil runtime that talks to the operating system. It is only included in
# programs that need it. The rest of std::fs, std::io and friends is Rust: see src/std/.
module Rust
  # Both Path and PathBuf.
  class Path
    include Comparable
    attr_reader :s

    def self.[](s) = allocate.__init(s)
    def __init(s) = (@s = s; self)
    def deep_dup = Path[+@s.dup]
    def replace(other) = (@s = Rust.keep(+other.s); self)
    def root? = @s.start_with?("/")
    def to_str = @s # Ruby asks for this before it compares a String with something else

    # Where each component starts and ends. "." only counts at the start of a relative path.
    def parts
      out = root? ? [Tuple[0, 1]] : []
      at = 0
      @s.b.split("/", -1).each do |name|
        out << Tuple[at, at + name.bytesize] unless name.empty? || (name == "." && at > 0)
        at += name.bytesize + 1
      end
      out
    end

    def part(range) = @s.byteslice(range[0]...range[1])
    def key = @key_of == @s ? @key : (@key_of = @s.dup; @key = parts.map { |r| Path.rank(part(r).b) })

    def self.rank(name)
      case name
      when "/" then [1]
      when "." then [2]
      when ".." then [3]
      else [4, name]
      end
    end

    def ==(other) = key == (other.is_a?(Path) ? other : Path[other]).key
    def eql?(other) = other.is_a?(Path) && self == other
    def hash = key.hash
    def <=>(other) = key <=> other.key
    def fmt_debug(f) = f.fmt(@s, "?")

    def size = @s.bytesize

    def join!(other)
      if other.root?
        @s = (+@s).clear << other.s
      else
        @s = +@s
        @s << "/" unless @s.empty? || @s.end_with?("/")
        @s << other.s
      end
      nil
    end
  end
end

class String
end

class G < Rust::Struct
  tuple_fields :_0
end

class U < Rust::Union
end

class E < Rust::Enum
  A = tuple(:A, 1)
  B = named(:B, :s)
end

class Rust::Path
  def self.from_t(s)
    Rust::Path[s.dup]
  end
end

def main
  x_at = x_3_at = x_4_at = x_7_at = x_10_at = x_11_at = x_12_at = nil
  x = E::A[1]
  p = (x_at ||= Rust::Ptr.local(Rust::T::E, -> { x }, ->(new) { x = new }))
  eat(x)
  x = E::B[s: Rust.string("q")]
  puts "1 #{Rust.debug(p.v)} #{p == (x_at ||= Rust::Ptr.local(Rust::T::E, -> { x }, ->(new) { x = new }))}"
  y = x
  x = E::A[3]
  puts "#{Rust.debug(p.v)} #{Rust.debug(x)} #{Rust.debug(y)}"
  x_2 = G[E::A[1]]
  p_2 = Rust::Ptr.of(x_2, Rust::T::GE)
  y_2 = Rust.vacate(x_2) { |left| x_2 = left }
  x_2 = Rust.put(G[E::A[4]], x_2) { |new| x_2 = new }
  puts "2 #{Rust.debug(p_2.v)} #{Rust.debug(x_2)} #{Rust.debug(y_2)}"
  x_3 = Rust::Rc.new(4)
  p_3 = (x_3_at ||= Rust::Ptr.local(Rust::T::RcI32, -> { x_3 }, ->(new) { x_3 = new }))
  y_3 = x_3
  x_3 = Rust::Rc.new(5)
  puts "3 #{Rust.debug(p_3.v)} #{Rust.debug(x_3)} #{Rust.debug(y_3)}"
  x_4 = Rust::Held.new(4)
  p_4 = (x_4_at ||= Rust::Ptr.local(Rust::T::KeptBoxI32, -> { x_4 }, ->(new) { x_4 = new }))
  y_4 = x_4
  x_4 = Rust::Held.new(5)
  puts "4 #{Rust.debug(p_4.v.v)} #{Rust.debug(x_4.v)} #{Rust.debug(y_4.v)}"
  x_5 = Rust::Mutex.new(4)
  p_5 = Rust::Ptr.of(x_5, Rust::T::MutexI32)
  y_5 = Rust.vacate(x_5) { |left| x_5 = left }
  x_5 = Rust.put(Rust::Mutex.new(5), x_5) { |new| x_5 = new }
  puts "5 #{Rust.debug(p_5.v)} #{Rust.debug(x_5)} #{Rust.debug(y_5)}"
  x_6 = [1, 2].iter.called("IntoIter")
  p_6 = Rust::Ptr.of(x_6, Rust::T::IterI32Borrowed)
  y_6 = Rust.vacate(x_6) { |left| x_6 = left }
  x_6 = Rust.put([3].iter.called("IntoIter"), x_6) { |new| x_6 = new }
  puts "6 #{Rust.debug(p_6.v)} #{Rust.debug(x_6)} #{Rust.debug(y_6)}"
  x_7 = (0...3)
  p_7 = (x_7_at ||= Rust::Ptr.local(Rust::T::RangeI32, -> { x_7 }, ->(new) { x_7 = new }))
  y_7 = x_7
  x_7 = (1...4)
  puts "7 #{Rust.debug(p_7.v)} #{Rust.debug(x_7)} #{Rust.debug(y_7)}"
  x_8 = "abc".chars_iter.called("Chars")
  p_8 = Rust::Ptr.of(x_8, Rust::T::IterCharBorrowed)
  y_8 = Rust.vacate(x_8) { |left| x_8 = left }
  x_8 = Rust.put("d".chars_iter.called("Chars"), x_8) { |new| x_8 = new }
  puts "8 #{Rust.debug(p_8.v)} #{Rust.debug(x_8)} #{Rust.debug(y_8)}"
  x_9 = U.make(Rust::T::U, Rust::T::I32, 1)
  p_9 = Rust::Ptr.of(x_9, Rust::T::U)
  y_9 = Rust.vacate(x_9) { |left| x_9 = left }
  x_9 = Rust.put(U.make(Rust::T::U, Rust::T::I32, 2), x_9) { |new| x_9 = new }
  puts "9 #{Rust.debug(p_9.v.load(Rust::T::I32))} #{Rust.debug(x_9.load(Rust::T::I32))} #{Rust.debug(y_9.load(Rust::T::I32))}"
  x_10 = Some[Rust.string("a")]
  p_10 = (x_10_at ||= Rust::Ptr.local(Rust::T::OptionString, -> { x_10 }, ->(new) { x_10 = new }))
  y_10 = x_10
  x_10 = Some[Rust.string("b")]
  puts "10 #{Rust.debug(p_10.v)} #{Rust.debug(x_10)} #{Rust.debug(y_10)}"
  x_11 = Ok[[1]]
  p_11 = (x_11_at ||= Rust::Ptr.local(Rust::T::ResultVecI32String, -> { x_11 }, ->(new) { x_11 = new }))
  y_11 = x_11
  x_11 = Ok[[2]]
  puts "11 #{Rust.debug(p_11.v)} #{Rust.debug(x_11)} #{Rust.debug(y_11)}"
  x_12 = -> { 1 }
  p_12 = (x_12_at ||= Rust::Ptr.local(Rust::T::BoxDynFnUnitI32, -> { x_12 }, ->(new) { x_12 = new }))
  y_12 = x_12
  x_12 = -> { 2 }
  puts "12 #{Rust.debug(p_12.v.())} #{Rust.debug(x_12.())} #{Rust.debug(y_12.())}"
  x_13 = Rust::OnceCell.new(Some[1])
  p_13 = Rust::Ptr.of(x_13, Rust::T::OnceCellI32)
  y_13 = Rust.vacate(x_13) { |left| x_13 = left }
  x_13 = Rust.put(Rust::OnceCell.new(Some[2]), x_13) { |new| x_13 = new }
  puts "13 #{Rust.debug(p_13.v)} #{Rust.debug(x_13)} #{Rust.debug(y_13)}"
  x_14 = Rust::BinaryHeap.new([1])
  p_14 = Rust::Ptr.of(x_14, Rust::T::BinaryHeapI32)
  y_14 = Rust.vacate(x_14) { |left| x_14 = left }
  x_14 = Rust.put(Rust::BinaryHeap.new([2]), x_14) { |new| x_14 = new }
  puts "14 #{Rust.debug(p_14.v)} #{Rust.debug(x_14)} #{Rust.debug(y_14)}"
  x_15 = [1]
  p_15 = Rust::Ptr.of(x_15, Rust::T::LinkedListI32)
  y_15 = Rust.vacate(x_15) { |left| x_15 = left }
  x_15 = Rust.put([2], x_15) { |new| x_15 = new }
  puts "15 #{Rust.debug(p_15.v)} #{Rust.debug(x_15)} #{Rust.debug(y_15)}"
  x_16 = Rust::Path.from_t("a")
  p_16 = Rust::Ptr.of(x_16, Rust::T::StdPathBuf)
  y_16 = Rust.vacate(x_16) { |left| x_16 = left }
  x_16 = Rust.put(Rust::Path.from_t("b"), x_16) { |new| x_16 = new }
  puts "16 #{Rust.debug(p_16.v)} #{Rust.debug(x_16)} #{Rust.debug(y_16)}"
  x_17 = Rust::Iter.repeat(1).take(3)
  p_17 = Rust::Ptr.of(x_17, Rust::T::IterI32)
  y_17 = Rust.vacate(x_17) { |left| x_17 = left }
  x_17 = Rust.put(Rust::Iter.repeat(2).take(3), x_17) { |new| x_17 = new }
  puts "17 #{Rust.debug(p_17.v.deep_dup.sum(:i32))} #{Rust.debug(Rust.vacate(x_17) { |left| x_17 = left }.sum(:i32))} #{Rust.debug(y_17.sum(:i32))}"
end

def eat(_)
end

module Rust::T
  String = opaque("String", 24, 8)
  E = enum("E", 24, 8, [0, 8], [18446744073709551615, E::A, [8, Rust::T::I32, :_0]], [nil, E::B, [0, Rust::T::String, :s]])
  GE = struct("G<E>", 24, 8, G, [0, Rust::T::E, :_0])
  RcI32 = rc("Rc<i32>") { Rust::T::I32 }
  KeptBoxI32 = held("kept box<i32>") { Rust::T::I32 }
  MutexI32 = opaque("Mutex<i32>", 16, 8)
  IterI32Borrowed = opaque("Iter<i32, borrowed>", nil, 8)
  RangeI32 = range("Range<i32>", 8, 4, [0, Rust::T::I32], [4, Rust::T::I32])
  IterCharBorrowed = opaque("Iter<char, borrowed>", nil, 8)
  U = raw("U", 4, 4, U, a: Rust::T::I32, b: Rust::T::F32)
  OptionString = enum("Option<String>", 24, 8, [0, 8], [18446744073709551615, None], [nil, Some, [0, Rust::T::String, :_0]])
  VecI32 = opaque("Vec<i32>", 24, 8)
  ResultVecI32String = enum("Result<Vec<i32>, String>", 32, 8, [0, 8], [0, Ok, [8, Rust::T::VecI32, :_0]], [1, Err, [8, Rust::T::String, :_0]])
  BoxDynFnUnitI32 = box("Box<dyn fn() -> i32>", 16, cell: true) { Rust::T::DynFnUnitI32 }
  DynFnUnitI32 = dyn("dyn fn() -> i32")
  OnceCellI32 = opaque("OnceCell<i32>", 8, 4)
  BinaryHeapI32 = opaque("BinaryHeap<i32>", 24, 8)
  LinkedListI32 = opaque("LinkedList<i32>", 24, 8)
  StdPathBuf = opaque("std::PathBuf", 24, 8)
  IterI32 = opaque("Iter<i32>", nil, 8)
end

Rust.places 134, ["", "tests/address_refilled_all.rs", "<core/src/iter/traits/accum.rs"], ";;;;;;;;;;;;;oBAAA^;;;;;QCgBCA:;;;;;cAK2B,;;;;;;;;;;gBAUqB,;;;gBAGa,;;;;;;;mBAOqB,;;;4BAGa,;;;;;;;;;;;;;;;;;;;;;;cAsB8C,;;;cAGsB,;;;;;;;aDrEAC|;;;aAAAE|;;uBCiFqB,;;;kBAGe,;;yBAEqB,;;;kBAGiB,;;;;;;;SAOqB,;;;kBAGiB,;;mBAEqB,;;;4BAGa,;wBCsGC,MDnGkB,SCmGC,;;;UD.LCG:", names: "address_refilled_all::main|{closure#0}|{closure#1}|address_refilled_all::eat::<_>"
Rust.run { main }
