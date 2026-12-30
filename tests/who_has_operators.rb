# frozen_string_literal: true

# The Verneuil runtime: enough of Rust's standard library, wearing Ruby's clothes.
require "set"
require "monitor"
require "rbconfig"

# What a closure captures of a value if it only mentions some of its fields.
module Parted
end

# A Rust tuple. An Array in every way, except that it knows it is not a Vec.
class Tuple < Array
  include Parted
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
  INT_BITS = INT_RANGES.transform_values { |r| (r.end - r.begin).bit_length }
  BYTE_CODES = { u16: "S<", u32: "L<", u64: "Q<", usize: "Q<", i16: "s<", i32: "l<", i64: "q<", isize: "q<" }.freeze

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

    class << self
      attr_reader :discr

      def tuple(name, count, discr = nil) = variant(name, (0...count).map { |i| :"_#{i}" }, true, discr)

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

  class Reverse < Struct
    tuple_fields :_0
    def <=>(other) = other._0 <=> _0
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
    def expect(msg) = raise(Panic, +msg)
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
    def expect(_) = @_0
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
    def expect(_) = @_0
    def unwrap_or(_) = @_0
    def map = Ok[yield(@_0)]
    def iter = Iter.of([@_0])
  end

  class Result::Err
    def ok? = false
    def ok = None
    def unwrap = raise(Panic, "called `Result::unwrap()` on an `Err` value: #{Rust.debug(@_0)}")
    def unwrap_err = @_0
    def expect(msg) = raise(Panic, "#{msg}: #{Rust.debug(@_0)}")
    def unwrap_or(d) = d
    def map = self
    def iter = Iter.of([])
  end

  # ---- references: `&mut` to anything Ruby cannot mutate in place ----

  module Cellular
    def stands_in? = true # for what is in it, and is not itself a cell of the program's
    def call(...) = v.call(...) # a `&mut` to a closure
    def swap(x) = v.tap { self.v = x }
    def deconstruct = [v]
    def ==(other) = v == (other.is_a?(Cellular) ? other.v : other)
    def <=>(other) = v <=> (other.is_a?(Cellular) ? other.v : other)
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")

    # Raw pointer arithmetic, for pointers into arrays.
    def add(n) = raise(Panic, "pointer arithmetic outside an array")
  end

  class FieldRef
    include Cellular
    def initialize(obj, ivar) = (@obj, @ivar = obj, ivar; nil)
    def v = @obj.instance_variable_get(@ivar)
    def v=(x)
      @obj.instance_variable_set(@ivar, x)
    end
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

  # What borrow(), lock() and friends hand out. Dropping it gives the value back.
  class Guard
  end

  class Rc
    include Comparable
    attr_accessor :v, :strong, :weak

    def initialize(v) = (@v, @strong, @weak = v, 1, 0; nil)
    def deep_dup = (@strong += 1; self)
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")
    def ==(other) = other.is_a?(Rc) && v == other.v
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
    def take_while(&f) = TakeWhile.new(self, f)
    def scan(state, &f) = MapWhile.new(self, f, Cell.new(state))

    def inspect(&f)
      return super() unless f
      Inspect.new(self, f)
    end

    # ---- consumers ----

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

    # ---- collecting ----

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
  end

  class BTreeSet
  end

  # A HashMap whose hasher the program chose. Its order is no secret in Rust, so this is hashbrown's
  # table, bucket for bucket: control bytes (here nil for empty, :gone, or 7 bits of hash), probed a
  # group at a time.
  class HashTable
  end

  # What two HashSets have in common and so on, found out one by one like std does.
  module SetIters
    def intersection_iter(o) = size <= o.size ? iter.filter { |x| o.include?(x) } : o.intersection_iter(self)
  end

  class HashTableSet
  end

  # std's own heap, move for move: into_vec() and iter() show what is where.
  class BinaryHeap
  end

  # std::cell::OnceCell: a Cell that prints differently.
  class OnceCell < Cell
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
    def pad(s) = answer { put_padded(s) }

    def pad_whole(s) = with(@opts.merge(prec: nil)).pad(s)
    def plus? = !!@opts[:plus]
    def zero? = !!@opts[:zero]
    def precision_opt = (p = @opts[:prec]) ? Some[p] : None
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

  # stdout for programs that print unfinished lines. Rust writes whole lines as they come, and keeps up to 1024
  # bytes of one that has not ended yet.
  module ByLine
    def self.extended(io)
      io.sync = true
      io.instance_variable_set(:@rest, "".b)
    end

    def write(*parts)
      return super if @rest.empty? && parts.last.end_with?("\n")
      s = parts.map(&:b).join
      held, @rest = @rest, "".b
      if (cut = (s.rindex("\n") || -1) + 1) > 0
        super(held + s.byteslice(0, cut))
        held = "".b
      end
      tail = s.byteslice(cut..)
      if held.bytesize + tail.bytesize > 1024
        super(held) unless held.empty?
        held = "".b
      end
      tail.bytesize >= 1024 ? super(tail) : held << tail
      @rest = held + @rest # another thread may have been here
      s.bytesize
    end

    def flush
      rest, @rest = @rest, "".b
      IO.instance_method(:write).bind_call(self, rest) unless rest.empty?
      super
    end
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
    def into_inner = @inner
    def ==(other) = equal?(other)
  end

  class OnceLock < Cell
  end

  class LazyLock < Lazy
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
    def write_int(n, type) = (@bytes << ((code = BYTE_CODES[type]) ? [n].pack(code) : n.to_bytes(type).pack("C*")); nil)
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

    def or_toss(it, x)
      yield
    rescue StandardError
      it.toss(x)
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
    def order(a, b) = a <=> b
    def lt?(a, b) = (c = a <=> b) ? c < 0 : false
    # What was in a Cow, or in one that a coercion has opened already. The block turns what it owned into what it lends.
    def owned(x)
      return yield(x.v) if block_given? && x.is_a?(Cow::Owned)
      (x.is_a?(Cow) ? x : Cow::Borrowed[x]).into_owned
    end
    def times(x, n, &copy)
      return x.dup if x.empty?
      held = x.is_a?(::String) ? x.bytesize : x.size
      raise Panic, +"capacity overflow" if held * n >= 1 << 64
      fits(held * n, 1)
      copy ? Array.new(held * n) { |i| copy.(x[i % held]) } : (x * n).deep_dup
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
  def shl(n, type) = n < bits_of(type) && n >= 0 ? (self << n).public_send(:"as_#{type}") : raise(Rust::Panic, "attempt to shift left with overflow")
  def wrapping_shl(n, type) = (self << (n % bits_of(type))).public_send(:"as_#{type}")
  def f32 = Rust::F32.new(to_f_once)
  # Rounding straight to 24 bits; going through a double first could round twice.
  def to_f_once = bit_length <= 53 ? to_f : (s = bit_length - 40; (((self >> s) | ((self & ((1 << s) - 1)).zero? ? 0 : 1)) << s).to_f)
  def to_bytes(type) = (code = Rust::BYTE_CODES[type]) ? [self].pack(code).bytes : Array.new(bits_of(type) / 8) { |i| (self >> (8 * i)) & 0xff }
  def bits_of(type) = Rust::INT_BITS[type]
end

class Float
  include Rust::Real
  def f32 = Rust::F32.new(self)
  def to_bits = [self].pack("D").unpack1("Q")
  def negative_sign? = self < 0 || (self == 0 && 1 / self < 0) || (nan? && to_bits >> 63 == 1)
  def log10 = self < 0 ? NAN : Math.log10(self)
end

class Symbol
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
    def deconstruct_keys(_) = { start: self.begin, end: self.end }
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
end

class Method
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
  def get(i) = i < size ? Some[self[i]] : None
  def item(i) = self[i]
  def oob!(i) = raise(Rust::Panic, "index out of bounds: the len is #{size} but the index is #{i}")
  def set(i, x) = i < size ? self[i] = x : oob!(i)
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
  def get(k) = key?(k) ? Some[self[k]] : None
  def entry(k) = Rust::Entry.new(self, k)
end

class Set
  include Rust::SetIters
  # Of two equal items, the one in the smaller set; Ruby takes the other if they have the same size.
  def &(o) = intersection_iter(o).to_a.to_set
  def deep_dup = map(&:deep_dup).to_set
  def iter = Rust::Iter.of(to_a)
  def get(x) = include?(x) ? Some[find { |y| y == x }] : None
end

class String
  def deep_dup = dup
  def refill(s) = replace(s)
  def write_str(s) = (self << s; Rust::FINE)
  def write_char(c) = (self << c.name; Rust::FINE)
  def floor_char_boundary(i) = i >= bytesize ? bytesize : i.downto(0).find { |k| is_char_boundary(k) }
  def ceil_char_boundary(i) = i >= bytesize ? bytesize : i.upto(bytesize).find { |k| is_char_boundary(k) }

  # `s.as_bytes()[i]` and the like, without making a list of them all.
  def byte_fetch(i) = i < bytesize && getbyte(i) || bytes.fetch(i)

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

$stdout.extend(Rust::ByLine)

module Has
  def neg
    9
  end

  def not_
    8
  end

  def shl_(x)
    6
  end

  def rem(x)
    5
  end

  def mul(x)
    4
  end
end

module Yes
  def yes_say
    "yes"
  end
end

module No
  def no_say
    "no"
  end
end

class Std::Wrapping < Rust::Struct
  tuple_fields :_0

  include Has

  def fmt(f)
    f.fmt(@_0, nil)
  end

  def fmt_debug(f)
    f.fmt(@_0, "?")
  end

  def -@
    Std::Wrapping[(-@_0) & 0xff]
  end

  def !
    Std::Wrapping[(~@_0) & 0xff]
  end

  def <<(n)
    Std::Wrapping[@_0.wrapping_shl(n & 0xffff_ffff, :u8)]
  end
end

class Std::Saturating < Rust::Struct
  tuple_fields :_0

  def fmt(f)
    f.fmt(@_0, nil)
  end

  def fmt_debug(f)
    f.fmt(@_0, "?")
  end
end

class Std::NonZero < Rust::Struct
  tuple_fields :_0

  include Has

  def fmt(f)
    f.fmt(@_0, nil)
  end

  def fmt_debug(f)
    f.fmt(@_0, "?")
  end

  def self.new(n)
    if (n == 0 || :"\0".equal?(n))
      None
    else
      Some[Std::NonZero[n]]
    end
  end
end

class Std::Duration < Rust::Struct
  fields :ns

  include Has

  def fmt_debug(f)
    secs = @ns / STD_TIME_NANOS
    nanos = @ns % STD_TIME_NANOS
    if secs > 0
      std_time_fmt_decimal(f, secs, nanos, STD_TIME_NANOS / 10, "s")
    elsif nanos >= 1_000_000
      std_time_fmt_decimal(f, nanos / 1_000_000, nanos % 1_000_000, 100_000, "ms")
    elsif nanos >= 1000
      std_time_fmt_decimal(f, nanos / 1000, nanos % 1000, 100, "µs")
    else
      std_time_fmt_decimal(f, nanos, 0, 1, "ns")
    end
  end

  def hash__mut_h(h)
    h.write_int((self.ns / 1_000_000_000), :u64)
    h.write_int((self.ns % 1_000_000_000), :u32)
  end

  def hash__mut_h_2(h)
    h.write_int((self.ns / 1_000_000_000), :u64)
    h.write_int((self.ns % 1_000_000_000), :u32)
  end

  def *(rhs)
    self.checked_mul(rhs).expect("multiplying duration by scalar should not exceed u64::MAX")
  end

  def checked_mul(rhs)
    ns = (@ns * rhs).u128
    if ns < STD_TIME_LIMIT
      Some[Std::Duration[ns: ns]]
    else
      None
    end
  end
end

class Std::Instant < Rust::Struct
  fields :ns

  include Has

  def fmt_debug(f)
    f.debug_struct("Instant").field("tv_sec", @ns / 1_000_000_000).field("tv_nsec", @ns % 1_000_000_000).finish
  end

  def self.now
    Std::Instant[ns: Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)]
  end
end

class Q < Rust::Struct
  tuple_fields :_0

  include Has

  def neg
    3
  end

  def -@
    Q[(-@_0).i32]
  end
end

class Probe < Rust::Struct
  tuple_fields :_0

  include Yes
  include No
end

class Integer
  include Has
end

class Rust::Cow
  include Has
end

class Rust::Ordering
  include Has
end

class Rust::Rc
  include Has
end

class Rust::Cell
  include Has
end

class Set
  include Has
end

class Rust::Reverse
  include Has
end

class Proc
  include Has
end

class Method
  include Has
end

def f(x)
  x
end

def main
  c = Rust::Cow::Borrowed["x"]
  puts "#{c.neg} #{c.not_} #{c.shl_(1)} #{c.rem(1)}"
  z = Std::NonZero.new(5).unwrap
  puts "#{z.neg} #{z.not_} #{z.mul(1)}"
  w = Std::Wrapping[3]
  print "#{w.-@} #{w.!} #{w.<<(1)}\n"
  d = Std::Duration[ns: 1 * 1_000_000_000]
  puts "#{d.neg} #{d.rem(1)} #{Rust.debug(d.*(3))} #{d.shl_(1)}"
  i = Std::Instant.now
  puts "#{i.neg} #{i.mul(1)}"
  o = Rust::Ordering::Less
  puts "#{o.neg} #{o.not_}"
  r = Rust::Rc.new(5)
  puts "#{r.neg} #{r.not_} #{r.mul(1)}"
  e = Rust::Cell.new(1)
  puts "#{e.neg} #{e.shl_(1)}"
  h = [1].to_set
  puts "#{h.neg} #{h.mul(1)} #{h.shl_(1)}"
  puts "#{Rust::Reverse[1].neg} #{Rust::Reverse[1].not_}"
  g = method(:f)
  puts "#{g.neg} #{g.not_}"
  puts "#{7.neg} #{((7 * 3).u16)}"
  puts "#{Q["a"].neg} #{Q[4].-@._0}"
  print "#{Probe[1].yes_say} "
  print "#{Probe[1].no_say} "
  print "#{Probe[1.5].yes_say} "
  print "#{Probe[true].no_say} "
  print "#{Probe["s"].no_say} "
  print "#{Probe[:c].no_say} "
  print "#{Probe[+""].no_say} "
  print "#{Probe[Some[1]].no_say} "
  print "#{Probe[Rust::Rc.new(1)].no_say} "
  print "#{Probe[1].yes_say} "
  print "#{Probe[1].no_say} "
  print "#{Probe[Q[1]].yes_say} "
  print "#{Probe[Q[:c]].yes_say} "
  print "#{Probe[Std::Wrapping[1]].yes_say} "
  print "#{Probe[Std::Saturating[1]].no_say} "
  print "#{Probe[Std::Saturating[1]].yes_say} "
  print "#{Probe[Std::NonZero.new(1).unwrap].yes_say} "
  print "#{Probe[Std::NonZero.new(1).unwrap].no_say} "
  print "#{Probe[Std::Duration::ZERO].no_say} "
  print "#{Probe[Tuple[1, 2]].no_say} "
  print "#{Probe[[1]].no_say} "
  print "#{Probe[[1]].no_say} "
  print "#{Probe[nil].no_say} "
  print "#{Probe[1].no_say} "
  print "#{Probe[method(:f)].no_say} "
  puts
end

def std_time_fmt_decimal(f, whole, fraction, tenth, unit)
  whole_2 = whole
  rest = fraction
  tenth_2 = tenth
  digits = +""
  wanted = f.precision_opt.unwrap_or(9)
  while rest > 0 && digits.bytesize < wanted && tenth_2 > 0
    digits << Rust.display((rest / tenth_2))
    rest = rest % tenth_2
    tenth_2 = tenth_2 / 10
  end
  if rest > 0 && rest >= (tenth_2 * 5).u128
    last_odd = if digits.empty?
      (whole_2 % 2) == 1
    else
      (digits.byte_fetch((digits.bytesize - 1).usize) % 2) == 1
    end
    if rest != (tenth_2 * 5).u128 || last_odd
      if digits.empty?
        whole_2 = (whole_2 + 1).u128
      else
        bumped = Rust.display((digits.parse(:u128).unwrap + 1).u128)
        if bumped.bytesize > digits.bytesize
          whole_2 = (whole_2 + 1).u128
          digits = bumped.byte_slice(1..).dup
        else
          digits = "#{Rust.times("0", (digits.bytesize - bumped.bytesize).usize)}#{bumped}"
        end
      end
    end
  end
  sign = if f.plus?
    "+"
  else
    ""
  end
  shown = case tmp_1 = f.precision_opt
  when Some
    p = tmp_1._0
    p
  when None then digits.bytesize
  end
  out = "#{sign}#{whole_2}"
  if shown > 0
    out << :".".name
    out << digits
    out << Rust.times("0", (shown - digits.bytesize).usize)
  end
  out << unit
  f.pad_whole(out)
end

Std::Duration::ZERO = Std::Duration[ns: 0]
STD_TIME_LIMIT = 18_446_744_073_709_551_616_000_000_000
STD_TIME_NANOS = 1_000_000_000

Rust.places 318, ["tests/who_has_operators.rs", "", "<core/src/time.rs"], ";SAGaA:;;;;UAAuCC:;;;;aAAqGE:;;;;YAAuIG:;;;;YAAyKI:;;;;;;aAGiCK:;;;;;;YAA8EM:;;;;;;;;;;YCNA^;;;;kBAAA^;;;;QAAA^;;;;OAAA^;;;;WAAA^;;;;;;;;YAAA^;;;;kBAAA^;;;;;;;;;;YAAA^;;;;kBAAA^;;;;iBAAA^;;;;;;;;;;;;;;kBAAA^;cAAA/;eAAA%;;yDAAA/;;mCAAA/mBAAA%;;mCAAA/cAAA%;;;;;;oBAAA^;;;;;sBAAA^;;;;;YC65C_B,;;;;sBD75CA^;oBAAA*;;;;;;;;;;;;;;kBAAA^;iDAAA/sCAAA%;;;cAAA^;;;;;;;;;;SDK0KO:;;;;QAAuGQ:;YAAgI!;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;QAACS:;;;;QAICU:;MAA4C,;;kBAA2H,OAA6I,;;;WACgD,QAAyD,OAAkE,;mBAAmF,;0CAA0J,;MAAqL,;;;;cACiF,;;gBAAuJ,;;SAAmN,;;;;;2BACgL*;4BAAyN!;;;;;;;;;yBACiE,;;;;;;;;6BAA0J,OAA4K,;6BAAsL,OAAwM,;;;;;;;;;;;yDCbA^;;;;;;;gCAAA/;eAAA%;qBAAA/;;sCAAA*;;cAAA%;;OAAA%uCAAA-OAAA%;;4BAAA*;;_BAAA+;;8DAAA+;;iCAAA+;;;yEAAA-;;;;;;;;;;;;;;;;;;;;oDAAA-", names: "<_ as who_has_operators::Has>::neg|<_ as who_has_operators::Has>::not|<_ as who_has_operators::Has>::shl|<_ as who_has_operators::Has>::rem|<_ as who_has_operators::Has>::mul|<_ as who_has_operators::Yes>::say|<_ as who_has_operators::No>::say|<who_has_operators::Q<_> as who_has_operators::Has>::neg|<who_has_operators::Q<_> as core::ops::arith::Neg>::neg|who_has_operators::f|who_has_operators::main"
Rust.run { main }
