# Ruby gets a larger stack only when it starts, so this starts twice. What is below __END__ is not read before the second time.
if __FILE__ == $0 && !ENV["RUBY_THREAD_VM_STACK_SIZE"] && File.file?(__FILE__)
  require "rbconfig"
  exec({ "RUBY_THREAD_VM_STACK_SIZE" => "268435456", "RUBY_THREAD_MACHINE_STACK_SIZE" => "268435456" }, RbConfig.ruby, "--disable-gems", __FILE__, *ARGV)
end
below = __FILE__ == $0 ? Object.send(:remove_const, :DATA) : File.open(__FILE__).tap { |file| nil until file.gets == "__END__\n" }
$below = below.set_encoding("UTF-8").read, __LINE__ + 3
RubyVM::InstructionSequence.compile($below[0], __FILE__, File.expand_path(__FILE__), $below[1]).eval
__END__
# frozen_string_literal: true

# The Flame Fusion runtime: enough of Rust's standard library, wearing Ruby's clothes.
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
  def dup_parts(parts, how) = Tuple.new(Rust.dup_items(self, how, true) { |i| parts[i] })
end

# Where the parts of std that are themselves written in Rust end up.
module Std; end

module Rust
  # `[(); usize::MAX]` takes no room in Rust. Here it would, so it only exists until it is used.
  class TooMany < BasicObject
    def initialize(n) = @n = n
    def deep_dup = self
    def method_missing(*) = ::Kernel.raise(::NotImplementedError, "an array of #{@n} elements does not fit in Ruby")
    def respond_to_missing?(*) = false
  end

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
    def dup_parts(parts, how) = (fields = deconstruct).empty? ? self : self.class[*fields.each_with_index.map { |x, i| Rust.dup_parts(x, parts[i], how) }]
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

    def source = None
    def cause! = source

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

    # The version of a generic type for one particular set of type arguments.
    def self.specialize(&body)
      sub = Class.new(self)
      %i[@rust_name @root @field_names @debug_names @positional].each { |iv| sub.instance_variable_set(iv, instance_variable_get(iv)) }
      sub.class_eval(&sub.instance_variable_set(:@body, body)) # (`widen` wants it, too)
      sub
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

      def specialize(&body)
        spec = Module.new(&body)
        spec.instance_methods(false).each { |m| spec.module_function(m) if false }
        name = self
        constants(false).each do |c|
          v = const_get(c)
          unit = v.is_a?(name)
          next unless unit || (v.is_a?(Class) && v < name)
          base = unit ? v.class : v
          sub = Class.new(base) { include spec }
          sub.include(spec)
          %i[@rust_name @root @field_names @debug_names @positional @discr].each { |iv| sub.instance_variable_set(iv, base.instance_variable_get(iv)) }
          sub.instance_variable_set(:@origin, base)
          if unit
            # Now there are two of it, and either stands for the other.
            base.define_method(:===) { |o| o.is_a?(base) }
            sub.define_method(:===) { |o| equal?(o) }
            base.remove_method(:==) if base.method_defined?(:==, false)
          end
          spec.const_set(c, unit ? sub[] : sub)
        end
        spec
      end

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
    def dup_parts(parts, how) = self.class[Rust.dup_parts(@_0, parts[is_break ? 0 : 1], how)]
    def is_break = is_a?(Break)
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
    def self.into_owned(cow) = cow.is_a?(Owned) ? cow.v : yield(cow.v)
    def self.clone(cow) = cow.is_a?(Owned) ? Owned[yield(cow.v)] : cow
    def deep_dup = is_a?(Owned) ? Owned[@_0.deep_dup] : self # a copy borrows the same
    def dup_parts(parts, how) = is_a?(Owned) ? Owned[Rust.dup_parts(@_0, parts[0], how)] : self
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

    def self.to_mut(cell)
      cell.v = Owned[block_given? ? yield(cell.v.v) : cell.v.v.deep_dup] unless cell.v.is_a?(Owned)
      cell.v.v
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
    def unwrap_or_else = yield
    def map = self
    def filter = self
    def iter = Iter.of([])
    def zip(_) = self
    def inspect = block_given? ? self : super
    def transpose = Ok[self]
  end

  class Option::Some
    def some? = true
    def none? = false
    def unwrap = @_0
    def expect(_) = @_0
    def unwrap_or(_) = @_0
    def unwrap_or_else = @_0
    def map = Some[yield(@_0)]
    def filter = yield(@_0) ? self : None
    def iter = Iter.of([@_0])
    def zip(o) = o.some? ? Some[Tuple[@_0, o.unwrap]] : None
    def transpose = @_0.ok? ? Ok[Some[@_0.unwrap]] : @_0

    def inspect
      return super unless block_given?
      yield @_0
      self
    end
  end

  class Result < Enum
    Ok = variant(:Ok, [:_0], true)
    Err = variant(:Err, [:_0], true)
    def dup_parts(parts, how) = self.class[Rust.dup_parts(@_0, parts[ok? ? 0 : 1], how)]

    def inspect
      return super unless block_given?
      yield unwrap if ok?
      self
    end

    def transpose = err? ? Some[self] : unwrap.map { |x| Ok[x] }
  end

  class Result
  end

  class Result::Ok
    def ok? = true
    def err? = false
    def ok = Some[@_0]
    def err = None
    def unwrap = @_0
    def unwrap_err = raise(Panic, "called `Result::unwrap_err()` on an `Ok` value: #{Rust.debug(@_0)}")
    def expect(_) = @_0
    def unwrap_or(_) = @_0
    def unwrap_or_else = @_0
    def map = Ok[yield(@_0)]
    def map_err = self
    def iter = Iter.of([@_0])
  end

  class Result::Err
    def ok? = false
    def err? = true
    def ok = None
    def err = Some[@_0]
    def unwrap = raise(Panic, "called `Result::unwrap()` on an `Err` value: #{Rust.debug(@_0)}")
    def unwrap_err = @_0
    def expect(msg) = raise(Panic, "#{msg}: #{Rust.debug(@_0)}")
    def unwrap_or(d) = d
    def unwrap_or_else = yield(@_0)
    def map = self
    def map_err = Err[yield(@_0)]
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
    def dup_parts(parts, how) = self.class.new(Rust.dup_parts(@v, parts[0], how))
    def ==(other) = other.is_a?(Cell) && @v == other.v
    def <=>(other) = @v <=> other.v
    # A plain Cell also stands in for the target of `&mut 3`; those say so.
    def fmt_debug(f) = is_a?(Temp) ? f.fmt(@v, "?") : f.debug_struct(self.class.name.delete_prefix("Rust::")).field("value", @v).finish
    def self.temp(x) = Temp.new(x)
    def stands_in? = false

    # Another one takes this one's place, with whatever it knows of borrows and locks. (Where it is stays the same.)
    def replace(other)
      return tap { self.v = other.v } unless other.instance_of?(self.class)
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.equal?(:@Mem) || iv.equal?(:@Part) }
      self
    end

    def set_once(x)
      return Err[x] if @v.some?
      @v = Some[x]
      Ok[nil]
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
    def dup_parts(...) = (borrow; super)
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

    # `from`: the one that this was made of, by `map`.
    def initialize(cell, from = nil, &release) = (@cell, @from, @release = cell, from, release)
    def v = @cell.v
    def v=(x)
      @cell.v = x
    end

    def release
      r, @release = @release, nil
      r&.call
      nil
    end

    # Another borrow of the same: `Ref::clone`.
    def again
      return @cell.borrow! unless @from
      from = @from.again
      Guard.new(@cell, from) { from.release }
    end

    # `from` and `to`: is what the block gets a place, and what it gives?
    def self.map(guard, from = false, to = false)
      x = yield(from ? guard : guard.v)
      new(to ? x : Within.new(x), guard) { guard.release }
    end

    def self.filter_map(guard, from = false, to = false)
      x = yield(from ? guard : guard.v)
      return Err[guard] if x.none?
      Ok[new(to ? x.unwrap : Within.new(x.unwrap), guard) { guard.release }]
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

    def unwrap_or_clone
      return try_unwrap.unwrap if @strong == 1
      begin
        block_given? ? yield(v) : v.deep_dup
      ensure
        release
      end
    end

    def into_inner = @strong == 1 ? try_unwrap.ok : (release; None)
    def refill = (self.v = yield(v); self)
    def self.make_mut(cell, &copy) = own(cell, &copy).v
    def self.make_mut_ref(cell, &copy) = own(cell, &copy).place

    def self.own(cell)
      rc = cell.v
      return rc if rc.strong == 1 && rc.weak == 0
      if rc.strong == 1
        # Only Weaks are left behind, with nothing to point at.
        fresh = new(rc.v)
        rc.strong, rc.v = 0, nil
      else
        fresh = new(block_given? ? yield(rc.v) : rc.v.deep_dup)
        rc.release
      end
      cell.v = fresh
    end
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
      # :held_cell if it has a `&mut i32` in it. The same for the methods of a guard is :guard, :guard_value and so on.
      table.each do |slot, (name, by_cell)|
        next made.class_eval("def #{slot}(...) = @cell.v.#{name}(...)") if !by_cell && "#{slot} #{name}".match?(/\A[a-z_]\w*[?!]? [a-z_]\w*[?!]?\z/)
        on = "#{by_cell}".start_with?("guard") ? :within : :on
        by_cell = by_cell == :guard || by_cell.to_s.delete_prefix("guard_").to_sym if on == :within
        made.define_method(slot) do |*args, &f|
          next public_send(name, *args, &f) if by_cell == :self
          next @cell.v.public_send(name, *args, &f) unless by_cell
          next @cell.public_send(name, *args, &f) if by_cell == :place
          next Rust.public_send(on, by_cell == :held ? @cell : v) { |x, _| x.public_send(name, held, *args, &f) } if by_cell == :held || by_cell == :held_cell
          next Rust.public_send(on, @cell) { |x, _| x.public_send(name, RcView.new(args.shift.box, v), *args, &f) } if by_cell == :rc
          Rust.public_send(on, by_cell == :value ? @cell.v : @cell) { |x, me| x.public_send(name, me, *args, &f) }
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
    def self.repeat_n(x, n, &) = RepeatN.new(x, n, &)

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
    def cloned = Cloned.new(self, :deep_dup.to_proc)
    def filter(&f) = Filter.new(self, f)
    def filter_map(&f) = FilterMap.new(self, f)
    def flatten(each = nil) = Flatten.new(self, each)
    def flat_map(each = nil, &f) = Flatten.new(Map.new(self, f), each)
    def rev = Rev.new(self)
    def take(n) = Take.new(self, n)
    def chain(other) = Chain.new(self, other)
    def take_while(&f) = TakeWhile.new(self, f)
    def scan(state, &f) = MapWhile.new(self, f, Cell.new(state))

    # by_ref(), for programs that would notice if dropping the borrower dropped the iterator.
    def lend = ByRef.new(self)
    # A `Box<dyn Iterator>`, of which nobody knows what is in it.
    def boxed = Boxed.new(self).tap { |it| it.owned = @owned }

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
    def to_btree_map = whole { |all| BTreeMap.from(all) { |pair| toss(pair) } }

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
      raise Panic, "Flame Fusion cannot clone this iterator" if @pull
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
        (instance_variables - other.instance_variables).each { |iv| remove_instance_variable(iv) unless iv.start_with?("@Mem") || iv.equal?(:@Part) }
        other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.start_with?("@Mem") || iv.equal?(:@Part) }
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
    def indexed? = @j && !@closed && !@wide
    # Of i128 or u128, which std does not count with.
    def wide = (@wide = true; self)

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
    def indexed? = false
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

  class RepeatN < Iter
    def initialize(x, n, &copy) = (@x, @n, @copy = x, n, copy || :deep_dup.to_proc; release if n == 0)
    def pull
      return DONE if @n == 0
      return @copy.(@x) if (@n -= 1) > 0
      x, @x = @x, nil
      x
    end

    alias pull_back pull
    def hint = [@n, @n]
    def trusted? = true
    def fork = @n > 0 && @x = @copy.(@x)
    def owning(parts = true) = super.tap { release if @n == 0 }

    def release
      return unless @owned
      @n = 0
      toss(@x) if @x
      @x = nil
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

  class Boxed < ByRef
    def trusted? = false
    def fold_each(&) = @it.fold_each(&)
    def release = @it.release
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
    def indexed? = @it&.indexed?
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
    def values = @vs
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
    def deep_dup = twin(*(Rust.quiet?(@ks) ? [@ks.deep_dup, @vs.deep_dup] : Rust.dup_pairs(@ks, @vs) { |x| x.deep_dup }))
    def twin(ks, vs) = BTreeMap.new.set(ks, vs)
    def dup_parts(parts, how) = twin(*Rust.dup_pairs(@ks, @vs, parts) { |x, i| Rust.dup_parts(x, parts[i], how) })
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
    alias range_mut range
    def range_mut_ref(r) = PairIter.new(self, *span(r), ref: true, vague: true)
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
    def dup_parts(parts, how) = BTreeSet.new.adopt(@m.dup_parts([*parts, true], how))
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
    def values = full.map { |i| @vs[i] }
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

    def deep_dup = Rust.quiet?(@ks) ? dup.with_parts_of(@ks.deep_dup, @vs.deep_dup) : dup_parts([true, true], :deep_dup)
    def dup_parts(parts, how) = dup.with_parts_of(*Rust.dup_pairs(@ks, @vs, parts) { |x, i| x.nil? ? x : Rust.dup_parts(x, parts[i], how) })
    def with_parts_of(ks, vs) = (@hasher, @ks, @vs = @hasher.deep_dup, ks, vs; self)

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
    def dup_parts(parts, how) = dup.tap { |s| s.instance_variable_set(:@m, @m.dup_parts([*parts, true], how)) }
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
    def dup_parts(parts, how) = BinaryHeap.new.replace(@a.dup_parts(parts, how))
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
    def dup_parts(parts, how) = OnceCell.new(Rust.dup_parts(@v, parts, how))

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

    # A vacant entry still has its key to drop, if that was given away.
    def own(parts) = (@owned = parts; self)
    def release = @owned && !occupied? ? Rust.drop_parts(@key, @owned) : nil

    def move_out(_) = @owned = nil
    def put(v) = fetch.tap { @map[@key] = v }

    def initialize(map, key) = (@map, @key = map, key)

    def or_insert(v)
      @map[@key] = v unless @map.key?(@key)
      @map.fetch(@key)
    end

    def or_insert_with
      @map[@key] = yield unless @map.key?(@key)
      @map.fetch(@key)
    end
    def or_insert_with_ref(&f) = (or_insert_with(&f); IndexRef.new(@map, @key))

    def key = occupied? ? @map.get_key_value(@key).unwrap[0] : @key

    # From now on the key it goes by is the one in the map, as the other one is about to be dropped.
    def rekey
      own = key
      @map.recall(own) if @map.respond_to?(:recall)
      @key = own
      self
    end

    def or_insert_with_key
      @map[@key] = yield(@key) unless @map.key?(@key)
      @map.fetch(@key)
    end

    def or_insert_with_key_ref(&f) = (or_insert_with_key(&f); IndexRef.new(@map, @key))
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
      x &= (1 << (@opts[:bits] || raise("Flame Fusion cannot tell how wide the negative number in this {:x?} is"))) - 1 if x < 0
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
    def source = None
    def cause! = source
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
      text = base.is_a?(::String) ? base.byteslice(at, size) : base.to_a.excerpt(at, size).pack("C*").force_encoding("UTF-8")
      new(text).aim(base, at)
    end

    def aim(base, at) = (@base, @at = base, at; self)
    def window = [@base, @at]
    def setbyte(i, b)
      super
      @base.is_a?(::String) ? @base.setbyte(@at + i, b) : @base[@at + i] = b
    end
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
    def swap(i, j) = (self[i], self[j] = self[j], self[i]; nil)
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

    # A guard that is dropped by a panic, one that began after the lock was taken, leaves its mark.
    def guard
      calm = !Rust.panicking?
      Guard.new(self) do
        @poisoned = true if calm && Rust.panicking?
        @m.unlock
      end
    end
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
    def dup_parts(parts, how) = OnceLock.new(Rust.dup_parts(@v, parts, how))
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
      raise NotImplementedError, "this would have to change something through a pointer of another type, which Flame Fusion cannot do here: #{e.message[/\A[^:]*/]}"
    end

    # Ruby's own errors are bugs of Flame Fusion's; a destructor's complaint must not hide them.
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

    # moved(x, x = nil): the old value of x, with x cleared.
    def moved(x, _) = x

    def reset(cell, x, parts = true)
      old = cell.v
      cell.v = x
      drop_parts(old, parts)
      nil
    end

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

    def reserve(x, n, size, *)
      if table?(x)
        fits_table(x.size + n, size)
        x.reserve(n) if x.is_a?(HashTable) || x.is_a?(HashTableSet)
        return
      end
      panic_in("alloc/src/raw_vec/mod.rs:29:5", "capacity overflow") if n >= 1 << 64 - x.size.bit_length && x.size + n >= 1 << 64
      fits(x.size + n, size)
      need = x.size + n
      cap = x.instance_variable_get(:@cap) || x.size
      x.instance_variable_set(:@cap, [cap * 2, need].max) if need > cap
      nil
    end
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

    # The same if it is a guard that has the method, and not what that leads to.
    def within(cell)
      x = cell.v
      x = x.v while x.is_a?(Cellular) && !x.is_a?(Guard) && (!x.is_a?(Cell) || x.is_a?(Temp))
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

    # deep_dup, for something with references inside: `parts` mirrors its type, and is false where
    # both copies are to have the same thing.
    # A Symbol is the program's own way to clone what is in a `Box<dyn Tr>`.
    def dup_parts(x, parts, how = :deep_dup)
      return x.dup_parts(parts, how) if parts.is_a?(::Array)
      parts ? x.public_send(parts.is_a?(::Symbol) ? parts : how) : x
    end

    # Several of them; the block has the parts of the one at `i`. (Were there something to drop, `back` would say in which order.)
    def dup_items(items, how, back = false) = items.each_with_index.map { |x, i| x.nil? ? x : dup_parts(x, yield(i), how) }

    # New keys and values for a map, each key ahead of its value, as somebody's own `clone` can tell.
    def dup_pairs(ks, vs, _ = nil)
      made = [[], []]
      ks.each_with_index { |k, i| made[0] << yield(k, 0); made[1] << yield(vs[i], 1) }
      made
    end

    # Would nobody notice when these are cloned?
    def quiet?(items) = (x = items.find { |y| !y.nil? }).nil? || x.is_a?(::String) || x.is_a?(::Numeric) || x.is_a?(::Symbol)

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

    # C's `float` and `bool` are other things to Fiddle than they are here.
    def ffi_function(name, args, ret, own)
      f = ffi_raw(name, args, ret, own)
      f = last_call(f) if name == "exit"
      f = LastError.watch(f) if defined?(LastError)
      return f unless ret == :f32 || ret == :bool || args.include?(:bool)
      lambda do |*given|
        out = f.call(*given.map { |x| true.equal?(x) ? 1 : false.equal?(x) ? 0 : x })
        ret == :f32 ? F32.new(out) : ret == :bool ? out & 255 != 0 : out
      end
    end

    # What goes wrong in a function that C calls at its end has left C in the middle of that, and it would wait for itself.
    def last_call(f)
      lambda do |code|
        f.call(code)
      rescue Exception => e
        $stderr.puts e.full_message(highlight: false)
        exit!(1)
      end
    end

    def ffi_raw(name, args, ret, own)
      load_fiddle
      types = args.map { |a| ffi_type(a) }
      return Fiddle::Function.new(Fiddle.dlopen(nil)[name], types, ffi_type(ret)) unless own
      f = Fiddle::Function.new(Fiddle.dlopen(nil)[name], [*types[0...own], Fiddle::TYPE_VARIADIC], ffi_type(ret))
      ->(*given) { f.call(*given[0...own], *types[own..].zip(given[own..]).flatten(1)) }
    end

    def ffi_type(t)
      return Fiddle::TYPE_VOID if t == :void
      return Fiddle::TYPE_FLOAT if t == :f32
      return Fiddle::TYPE_DOUBLE if t == :f64
      return Fiddle::TYPE_CHAR if t == :bool
      base = { i8: Fiddle::TYPE_CHAR, i16: Fiddle::TYPE_SHORT, i32: Fiddle::TYPE_INT, i64: Fiddle::TYPE_LONG_LONG, isize: Fiddle::TYPE_LONG_LONG }
      base[t] || (base[t.to_s.sub("usize", "isize").sub("u", "i").to_sym]&.-@) || Fiddle::TYPE_VOIDP
    end

    # ---- async ----

    def exit(code)
      ThreadEnd.run_first if defined?(ThreadEnd)
      LocalKey.finish if defined?(LocalKey)
      begin
        $stdout.flush
      rescue SystemCallError
        nil # nobody is left to be told
      end
      Foreigner.finish(code) if defined?(Foreigner)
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
    def repeat(x, n) = n > (1 << 40) ? TooMany.new(n) : Array.new(n) { |i| i + 1 < n ? (block_given? ? yield(x) : x.deep_dup) : x }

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

    def within?(range, x)
      if range.is_a?(Tuple)
        lo, hi = range
        return false if !lo.equal?(Bound::Unbounded) && (x <=> lo.v) < (lo.is_a?(Bound::Excluded) ? 1 : 0)
        return hi.equal?(Bound::Unbounded) || (x <=> hi.v) < (hi.is_a?(Bound::Included) ? 1 : 0)
      end
      if range.begin
        c = range.begin <=> x
        return false if c.nil? || c > 0
      end
      return true if range.end.nil?
      c = x <=> range.end or return false
      c < 0 || (c == 0 && !range.exclude_end?)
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
      m = SPEC.match(text) or raise("Flame Fusion does not know the format spec {:#{text}}")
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
  def thaw = self
  def bit_dup = deep_dup
  def dup_parts(_, how) = public_send(how)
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

    def dup_parts(parts, how) = Rust.range(*Rust.dup_items([self.begin, self.end], how, true) { parts[0] }, exclude_end?)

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
    def dup_parts(parts, how) = Span.new(*Rust.dup_items([self.begin, self.end], how, true) { parts[0] }, exclude_end?)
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
  def copy = @copies ? @copies.call : self
end

class Method
  def copy = self
end

class Array
  include Comparable
  def deep_dup = plain? ? [*self] : map(&:deep_dup)
  def dup_parts(parts, how) = Rust.dup_items(self, how) { parts[0] }
  def bit_dup = plain? ? [*self] : map(&:bit_dup)
  # Nothing but numbers or characters: what is in a list is all of one kind.
  def plain? = (x = self[0]).is_a?(::Integer) || x.is_a?(::Float) || x.is_a?(::Symbol)
  # For methods that only rearrange things; runtime/growth.rb tells the two apart.
  def refill(items) = replace(items)
  def iter = Rust::Iter.of(self)
  def ref_at(i) = Rust::IndexRef.new(self, i)
  def get(i) = i < size ? Some[self[i]] : None
  def first_opt = empty? ? None : Some[self[0]]
  def last_opt = empty? ? None : Some[self[-1]]
  def join_slices(sep) = each_with_index.flat_map { |x, i| i == 0 ? x : [*sep, *x] }
  def item(i) = self[i]
  def oob!(i) = raise(Rust::Panic, "index out of bounds: the len is #{size} but the index is #{i}")
  def set(i, x) = i < size ? self[i] = x : oob!(i)
  def pick(i) = i < size ? self[i] : raise(Rust::Panic, +"out of bounds access")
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

  def copy_from_slice(other)
    raise Rust::Panic, "copy_from_slice: source slice length (#{other.size}) does not match destination slice length (#{size})" if other.size != size
    instance_of?(Array) ? self[0, size] = other.to_a : refill(other.to_a)
    nil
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

  def fill_with(x) = x.is_a?(Integer) ? fill(x) : map!.with_index(1) { |_, i| i < size ? (block_given? ? yield(x) : x.deep_dup) : x }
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
    return excerpt(lo, hi - lo) if hi && range.exclude_end? && lo && lo <= hi && hi <= size
    lo, hi = bounds(range, true)
    excerpt(lo, hi - lo)
  end

  # `self[at, n]`, for places that exist. Of four items or more Ruby makes no copy, but has both share the memory, and whoever writes
  # into the long list next pays for a copy of all of it.
  def excerpt(at, n) = n > 3 && n << 6 < size ? values_at(at...at + n) : self[at, n]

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
    def to_a = @base.instance_of?(::Array) ? @base.excerpt(@at, @size) : @base.slice_at(@at...@at + @size)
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
    def copy_from_slice(other)
      return replace(to_a.tap { |a| a.copy_from_slice(other) }) && nil unless other.size == @size && @base.instance_of?(::Array)
      @base[@at, @size] = other.to_a
      nil
    end
    def empty? = @size == 0
    def get(i) = i < @size ? Some[@base[@at + i]] : None
    def first_opt = get(0)
    def last_opt = @size == 0 ? None : get(@size - 1)
    def dup = to_a.dup
    def deep_dup = to_a.deep_dup
    def dup_parts(parts, how) = to_a.dup_parts(parts, how)
    def dup_parts(parts, how) = to_a.dup_parts(parts, how)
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

    def fill_with(x, &)
      return replace(to_a.tap { |a| a.fill_with(x, &) }) && nil unless x.is_a?(::Integer) && @base.instance_of?(::Array)
      @base.fill(x, @at, @size)
      nil
    end

    def respond_to_missing?(m, _ = false) = Array.method_defined?(m)
    def method_missing(m, ...) = Array.method_defined?(m) ? to_a.public_send(m, ...) : super
  end
end

class Hash
  def deep_dup = to_h { |k, v| [k.deep_dup, v.deep_dup] }
  def dup_parts(parts, how) = Rust.dup_pairs(keys, values, parts) { |x, i| Rust.dup_parts(x, parts[i], how) }.transpose.to_h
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
  def deep_dup = to_a.deep_dup.to_set
  def dup_parts(parts, how) = to_a.dup_parts(parts, how).to_set
  def iter = Rust::Iter.of(to_a)
  def insert(x) = !add?(x).nil?
  def get(x) = include?(x) ? Some[find { |y| y == x }] : None
end

class String
  def clamp(lo, hi) = lo <= hi ? super : Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max")
  # As a `Box<dyn Error>`.
  def source = None
  def cause! = source

  def deep_dup = dup
  def thaw = +self
  def refill(s) = replace(s)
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

  class Option
  end

  class Struct
    # What was in the other one is here now, but this one stays where it is.
    def replace(other)
      if other.instance_of?(self.class) # (then it is no Through)
        Mem.each_enum(self, other) { |old, new| Mem.follow(new, old) } if Mem.into_enums
        return other.__fill(self)
      end
      other = other.deep_dup if other.frozen? && other.is_a?(Through)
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
      def array(...) = ArrayType.new(...)
      def slice(...) = SliceType.new(...)
      def dyn(name) = DynType.new(name, nil, 8)
      def open(...) = OpenType.new(...)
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
    # Once around the address space is no distance at all: tagged pointers come back that way.
    def wrapping(n) = Ptr.new(@mem, @mem ? (@at + n + 2**63) % 2**64 - 2**63 : (@at + n) % 2**64, @type, @extra)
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

  # A C function that takes pointers. C cannot see into Ruby's objects, so for the length of the
  # call it gets a copy of the memory each pointer leads to, and what it changes is copied back.
  class Foreigner
    def initialize(f, args, ret) = (@f, @args, @ret = f, args, ret)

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

  class << self
    # A C function that somebody has the address of.
    def ffi_at(addr, args, ret)
      raise Unsupported, "this is not a pointer to a function" if addr < 4096
      load_fiddle
      (@ffi ||= {})[addr] ||= Foreigner.new(Fiddle::Function.new(addr, args.map { |a| ffi_type(a) }, ffi_type(ret)).then { |f| defined?(LastError) ? LastError.watch(f) : f }, args, ret)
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

    def map?(x) = [::Hash, HashTable, Set, HashTableSet, BTreeMap, BTreeSet, BinaryHeap].any? { |c| c === x }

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

    # Is there no room in this list for more than what is in it? Then it is as long as it will ever be, where it is.
    def full?(list) = defined?(Growth) ? list.frozen? || list.full? : false

    def place_text(whole, text, at)
      return text if text.equal?(whole)
      text = text.dup if text.frozen?
      Mem.string(text).home = at && [Mem.string(whole), at] || :lost
      text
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
    def retain = keep { |i| yield(@x[i]) }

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
    def extend_from_within(range) = @x.slice_at(range).to_a.dup.each { |v| @x << v.deep_dup } && nil
    def extend_from_slice(items) = items.to_a.dup.each { |v| @x << v.deep_dup } && nil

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

    def resize(n, v, &)
      return Rust.or_drop(-> { toss(v) }) { @x.resize(n, v, &) } if n > @x.size
      begin
        truncate(n)
      ensure
        toss(v)
      end
    end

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
      return @x.copy_from_slice(other) if @x.size != other.size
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

    def keys = TidyPairs.new(@x.iter, 0, @parts)
    def values = TidyPairs.new(@x.iter, 1, @parts)
  end

  # into_keys and into_values: the other half of each pair goes as it comes along.
  class TidyPairs < Iter
    def initialize(pairs, half, parts) = (@pairs, @half, @parts = pairs, half, parts)
    def owning(_ = true) = self
    def iter = self
    def hint = @pairs.hint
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
  end

  class TidyFlow < Tidy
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
  end

  # What was gathered so far goes if the iterator panics. While the closure runs it is the closure's.
  class TidyIter < Tidy
    def fold(acc)
      @x.use_up(-> { toss(acc) }) { |x| held, acc = acc, nil; acc = yield(held, x) }
      acc
    end
  end

  class TidyOption < Tidy
    def some? = @x.some?
    def arg(v) = toss(v, 1)
    def rest = some? ? toss(@x.unwrap) : nil
    def unwrap_or(d) = (arg(d) if some?; @x.unwrap_or(d))
    def filter
      return @x if @x.none?
      judged = false
      stays = yield(@x.unwrap)
      judged = true
      stays ? @x : (toss(@x.unwrap); None)
    ensure
      toss(@x.unwrap) if judged == false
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
  end

  class TidyResult < Tidy
    def ok? = @x.ok?
    def arg(v) = toss(v, 2)
    def drop_ok = ok? ? toss(@x.unwrap) : nil
    def drop_err = ok? ? nil : toss(@x.unwrap_err, 1)
    def unwrap_or(d) = (ok? ? arg(d) : drop_err; @x.unwrap_or(d))
    def ok = (drop_err; @x.ok)
    def err = (drop_ok; @x.err)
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
  def deep_dup = Rust.dup_pairs(keys, values) { |x, _| x.deep_dup }.transpose.to_h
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

Rust::Mem.roomy = true if defined?(Rust::Mem)

$stdout.extend(Rust::ByLine)

module Shape
  # fn n is required

  # fn dup is required

  # fn poke is required
end

module Probe
  # fn make is required

  # fn n is required

  # fn poke is required
end

class Std::Wrapping < Rust::Struct
  tuple_fields :_0
end

Std::Wrapping_RC_CELL_U32 = Std::Wrapping.specialize do
  def fmt_debug(f)
    f.fmt(@_0, "?")
  end

  def drop_fields
    @_0 = Rust.drop(@_0)
  end
end

Std::Wrapping_GEN_REF_CELL_U32 = Std::Wrapping.specialize do

end

Std::Wrapping_REF_CELL_U32 = Std::Wrapping.specialize do
  def fmt_debug(f)
    f.fmt(@_0, "?")
  end

  def deep_dup
    self.class[@_0]
  end
end

Std::Wrapping_BOX_DYN_SHAPE_U8 = Std::Wrapping.specialize do
  def drop_fields
    @_0 = Rust.drop(@_0)
  end

  def deep_dup
    self.class[Rust.dup_parts(@_0, [:clone__on_dyn_shape_on_box, true])]
  end
end

Std::Wrapping_GEN_BOX_DYN_SHAPE = Std::Wrapping.specialize do
  def drop_fields
    @_0 = Rust.drop(@_0)
  end
end

Std::Wrapping_DERIVED = Std::Wrapping.specialize do
  def drop_fields
    @_0 = Rust.drop(@_0)
  end
end

Std::Wrapping_PICK = Std::Wrapping.specialize do

end

Std::Wrapping_OWN = Std::Wrapping.specialize do

end

Std::Wrapping_BOX_PLAIN = Std::Wrapping.specialize do

end

Std::Wrapping_BOX_DYN_SHAPE = Std::Wrapping.specialize do
  def drop_fields
    @_0 = Rust.drop(@_0)
  end

  def deep_dup
    self.class[@_0.clone__on_dyn_shape_on_box]
  end
end

class Circle < Rust::Struct
  tuple_fields :_0

  include Shape

  def shape_n
    @_0.get
  end

  def dup_
    Rust::Dyn.of(0, Circle[Rust::Cell.new((@_0.get + 100).u32)]) { [{ shape_n: [:shape_n, false], dup_: [:dup_, false], shape_poke: [:shape_poke, false] }, "Circle"] }
  end

  def shape_poke
    (@_0.v = (@_0.get + 1).u32; nil)
  end
end

class Plain < Rust::Struct
  tuple_fields :_0

  include Probe

  def deep_dup
    print "plain#{@_0.get} "
    Plain[Rust::Cell.new((@_0.get + 100).u32)]
  end

  def self.make_(n)
    Plain[Rust::Cell.new(n)]
  end

  def probe_n
    @_0.get
  end

  def probe_poke
    (@_0.v = (@_0.get + 1).u32; nil)
  end
end

class Own < Rust::Struct
  tuple_fields :_0

  include Probe

  def deep_dup
    print "own#{@_0.get} "
    Own[Rust::Cell.new((@_0.get + 100).u32)]
  end

  def self.make_(n)
    Own[Rust::Cell.new(n)]
  end

  def probe_n
    @_0.get
  end

  def probe_poke
    (@_0.v = (@_0.get + 1).u32; nil)
  end
end

class Derived < Rust::Struct
  fields :x, :y

  include Probe

  def self.make_(n)
    Derived[x: Object.make_on_dyn_shape_on_box(n), y: 1]
  end

  def probe_n
    ((@x.n_on_dyn_shape_on_box + @y).u32 - 1).u32
  end

  def probe_poke
    (@x.poke_on_dyn_shape_on_box; nil)
  end

  def drop_fields
    @x = Rust.drop(@x)
  end

  def deep_dup
    self.class[x: @x.clone__on_dyn_shape_on_box, y: @y]
  end
end

class Pick < Rust::Enum
  A = tuple(:A, 1)
  B = unit(:B)

  include Probe

  def deep_dup
    case self
    in Pick::A
      c = self._0
      print "pick#{c.get} "
      Pick::A[Rust::Cell.new((c.get + 100).u32)]
    in Pick::B then Pick::B
    end
  end

  def self.make_(n)
    Pick::A[Rust::Cell.new(n)]
  end

  def probe_n
    case self
    in Pick::A
      c = self._0
      c.get
    else 0
    end
  end

  def probe_poke
    if (self in Pick::A)
      c = self._0
      (c.v = (c.get + 1).u32; nil)
    end
  end
end

class Gen < Rust::Enum
  One = tuple(:One, 1)
  Two = unit(:Two)

  include Probe
end

Gen_REF_CELL_U32 = Gen.specialize do
  def probe_poke
    if (self in Gen::One)
      x = self._0
      (x.probe_poke; nil)
    end
  end

  def probe_n
    case self
    in Gen::One
      x = self._0
      x.probe_n
    else 0
    end
  end

  def deep_dup
    case self
    in Gen::One then self.class[@_0]
    else self
    end
  end

  def self.make_(n)
    Gen_REF_CELL_U32::One[Rust::Cell.make_(n)]
  end
end

Gen_BOX_DYN_SHAPE = Gen.specialize do
  def probe_poke
    if (self in Gen::One)
      x = self._0
      (x.poke_on_dyn_shape_on_box; nil)
    end
  end

  def probe_n
    case self
    in Gen::One
      x = self._0
      x.n_on_dyn_shape_on_box
    else 0
    end
  end

  def drop_fields
    case self
    in Gen::One then @_0 = Rust.drop(@_0)
    else nil
    end
  end

  def deep_dup
    case self
    in Gen::One then self.class[@_0.clone__on_dyn_shape_on_box]
    else self
    end
  end

  def self.make_(n)
    Gen_BOX_DYN_SHAPE::One[Object.make_on_dyn_shape_on_box(n)]
  end
end

class Object
  include Probe

  def clone__on_dyn_shape_on_box
    print "box#{self.n_on_dyn_shape_on_box} "
    self.dup_
  end

  def self.make_on_dyn_shape_on_box(n)
    Rust::Dyn.of(0, Circle[Rust::Cell.new(n)]) { [{ shape_n: [:shape_n, false], dup_: [:dup_, false], shape_poke: [:shape_poke, false] }, "Circle"] }
  end

  def n_on_dyn_shape_on_box
    self.shape_n
  end

  def poke_on_dyn_shape_on_box
    (self.shape_poke; nil)
  end
end

class Tuple
  include Probe

  def probe_poke
    (self[0].poke_on_dyn_shape_on_box; nil)
  end

  def probe_n
    self[0].n_on_dyn_shape_on_box
  end

  def self.make_(n)
    Tuple[Object.make_on_dyn_shape_on_box(n), 1]
  end
end

class Rust::Cell
  include Probe

  def self.make_(n)
    Rust::T::BoxCellU32.pointer(Rust::Cell.new(n)).live
  end

  def probe_n
    self.get
  end

  def probe_poke
    (self.v = (self.get + 1).u32; nil)
  end
end

class Rust::Rc
  include Probe

  def self.make_(n)
    Rust::Rc.new(Rust::Cell.new(n))
  end

  def probe_n
    self.v.get
  end

  def probe_poke
    (self.v.v = (self.v.get + 1).u32; nil)
  end
end

def main
  puts "== Box<dyn Shape>"
  all_box_dyn_shape()
  puts "== Box<Plain>"
  all_box_plain()
  puts "== Own"
  all_own()
  puts "== Pick"
  all_pick()
  puts "== Derived"
  all_derived()
  puts "== Gen<Box<dyn Shape>>"
  all_gen_box_dyn_shape()
  puts "== (Box<dyn Shape>, u8)"
  all_box_dyn_shape_u8()
  puts "== &'static Cell<u32>"
  all_cell_u32()
  puts "== Gen<&'static Cell<u32>>"
  all_gen_cell_u32()
  puts "== Rc<Cell<u32>>"
  all_rc_cell_u32()
end

def all_box_dyn_shape
  puts "-- 0"
  op0_box_dyn_shape()
  puts "-- 1"
  op1_box_dyn_shape()
  puts "-- 2"
  op2_box_dyn_shape()
  puts "-- 3"
  op3_box_dyn_shape()
  puts "-- 4"
  op4_box_dyn_shape()
  puts "-- 5"
  op5_box_dyn_shape()
  puts "-- 6"
  op6_box_dyn_shape()
  puts "-- 7"
  op7_box_dyn_shape()
  puts "-- 8"
  op8_box_dyn_shape()
  puts "-- 9"
  op9_box_dyn_shape()
  puts "-- 10"
  op10_box_dyn_shape()
  puts "-- 11"
  op11_box_dyn_shape()
  puts "-- 12"
  op12_box_dyn_shape()
  puts "-- 13"
  op13_box_dyn_shape()
  puts "-- 14"
  op14_box_dyn_shape()
  puts "-- 15"
  op15_box_dyn_shape()
  puts "-- 16"
  op16_box_dyn_shape()
  puts "-- 17"
  op17_box_dyn_shape()
  puts "-- 18"
  op18_box_dyn_shape()
  puts "-- 19"
  op19_box_dyn_shape()
  puts "-- 20"
  op20_box_dyn_shape()
  puts "-- 21"
  op21_box_dyn_shape()
  puts "-- 22"
  op22_box_dyn_shape()
  puts "-- 23"
  op23_box_dyn_shape()
  puts "-- 24"
  op24_box_dyn_shape()
  puts "-- 25"
  op25_box_dyn_shape()
  puts "-- 26"
  op26_box_dyn_shape()
  puts "-- 27"
  op27_box_dyn_shape()
  puts "-- 28"
  op28_box_dyn_shape()
  puts "-- 29"
  op29_box_dyn_shape()
  puts "-- 30"
  op30_box_dyn_shape()
  puts "-- 31"
  op31_box_dyn_shape()
  puts "-- 32"
  op32_box_dyn_shape()
  puts "-- 33"
  op33_box_dyn_shape()
  puts "-- 34"
  op34_box_dyn_shape()
  puts "-- 35"
  op35_box_dyn_shape()
  puts "-- 36"
  op36_box_dyn_shape()
  puts "-- 37"
  op37_box_dyn_shape()
  puts "-- 38"
  op38_box_dyn_shape()
  puts "-- 39"
  op39_box_dyn_shape()
  puts "-- 40"
  op40_box_dyn_shape()
  puts "-- 41"
  op41_box_dyn_shape()
  puts "-- 42"
  op42_box_dyn_shape()
  puts "-- 43"
  op43_box_dyn_shape()
  puts "-- 44"
  op44_box_dyn_shape()
  puts "-- 45"
  op45_box_dyn_shape()
  puts "-- 46"
  op46_box_dyn_shape()
  puts "-- 47"
  op47_box_dyn_shape()
  puts "-- 48"
  op48_box_dyn_shape()
  puts "-- 49"
  op49_box_dyn_shape()
  puts "-- 50"
  op50_box_dyn_shape()
  puts "-- 51"
  op51_box_dyn_shape()
  puts "-- 52"
  op52_box_dyn_shape()
  puts "-- 53"
  op53_box_dyn_shape()
  puts "-- 54"
  op54_box_dyn_shape()
  puts "-- 55"
  op55_box_dyn_shape()
  puts "-- 56"
  op56_box_dyn_shape()
  puts "-- 57"
  op57_box_dyn_shape()
  puts "-- 58"
  op58_box_dyn_shape()
end

def all_box_plain
  puts "-- 0"
  op0_box_plain()
  puts "-- 1"
  op1_box_plain()
  puts "-- 2"
  op2_box_plain()
  puts "-- 3"
  op3_box_plain()
  puts "-- 4"
  op4_box_plain()
  puts "-- 5"
  op5_box_plain()
  puts "-- 6"
  op6_box_plain()
  puts "-- 7"
  op7_box_plain()
  puts "-- 8"
  op8_box_plain()
  puts "-- 9"
  op9_box_plain()
  puts "-- 10"
  op10_box_plain()
  puts "-- 11"
  op11_box_plain()
  puts "-- 12"
  op12_box_plain()
  puts "-- 13"
  op13_box_plain()
  puts "-- 14"
  op14_box_plain()
  puts "-- 15"
  op15_box_plain()
  puts "-- 16"
  op16_box_plain()
  puts "-- 17"
  op17_box_plain()
  puts "-- 18"
  op18_box_plain()
  puts "-- 19"
  op19_box_plain()
  puts "-- 20"
  op20_box_plain()
  puts "-- 21"
  op21_box_plain()
  puts "-- 22"
  op22_box_plain()
  puts "-- 23"
  op23_box_plain()
  puts "-- 24"
  op24_box_plain()
  puts "-- 25"
  op25_box_plain()
  puts "-- 26"
  op26_box_plain()
  puts "-- 27"
  op27_box_plain()
  puts "-- 28"
  op28_box_plain()
  puts "-- 29"
  op29_box_plain()
  puts "-- 30"
  op30_box_plain()
  puts "-- 31"
  op31_box_plain()
  puts "-- 32"
  op32_box_plain()
  puts "-- 33"
  op33_box_plain()
  puts "-- 34"
  op34_box_plain()
  puts "-- 35"
  op35_box_plain()
  puts "-- 36"
  op36_box_plain()
  puts "-- 37"
  op37_box_plain()
  puts "-- 38"
  op38_box_plain()
  puts "-- 39"
  op39_box_plain()
  puts "-- 40"
  op40_box_plain()
  puts "-- 41"
  op41_box_plain()
  puts "-- 42"
  op42_box_plain()
  puts "-- 43"
  op43_box_plain()
  puts "-- 44"
  op44_box_plain()
  puts "-- 45"
  op45_box_plain()
  puts "-- 46"
  op46_box_plain()
  puts "-- 47"
  op47_box_plain()
  puts "-- 48"
  op48_box_plain()
  puts "-- 49"
  op49_box_plain()
  puts "-- 50"
  op50_box_plain()
  puts "-- 51"
  op51_box_plain()
  puts "-- 52"
  op52_box_plain()
  puts "-- 53"
  op53_box_plain()
  puts "-- 54"
  op54_box_plain()
  puts "-- 55"
  op55_box_plain()
  puts "-- 56"
  op56_box_plain()
  puts "-- 57"
  op57_box_plain()
  puts "-- 58"
  op58_box_plain()
end

def all_own
  puts "-- 0"
  op0_own()
  puts "-- 1"
  op1_own()
  puts "-- 2"
  op2_own()
  puts "-- 3"
  op3_own()
  puts "-- 4"
  op4_own()
  puts "-- 5"
  op5_own()
  puts "-- 6"
  op6_own()
  puts "-- 7"
  op7_own()
  puts "-- 8"
  op8_own()
  puts "-- 9"
  op9_own()
  puts "-- 10"
  op10_own()
  puts "-- 11"
  op11_own()
  puts "-- 12"
  op12_own()
  puts "-- 13"
  op13_own()
  puts "-- 14"
  op14_own()
  puts "-- 15"
  op15_own()
  puts "-- 16"
  op16_own()
  puts "-- 17"
  op17_own()
  puts "-- 18"
  op18_own()
  puts "-- 19"
  op19_own()
  puts "-- 20"
  op20_own()
  puts "-- 21"
  op21_own()
  puts "-- 22"
  op22_own()
  puts "-- 23"
  op23_own()
  puts "-- 24"
  op24_own()
  puts "-- 25"
  op25_own()
  puts "-- 26"
  op26_own()
  puts "-- 27"
  op27_own()
  puts "-- 28"
  op28_own()
  puts "-- 29"
  op29_own()
  puts "-- 30"
  op30_own()
  puts "-- 31"
  op31_own()
  puts "-- 32"
  op32_own()
  puts "-- 33"
  op33_own()
  puts "-- 34"
  op34_own()
  puts "-- 35"
  op35_own()
  puts "-- 36"
  op36_own()
  puts "-- 37"
  op37_own()
  puts "-- 38"
  op38_own()
  puts "-- 39"
  op39_own()
  puts "-- 40"
  op40_own()
  puts "-- 41"
  op41_own()
  puts "-- 42"
  op42_own()
  puts "-- 43"
  op43_own()
  puts "-- 44"
  op44_own()
  puts "-- 45"
  op45_own()
  puts "-- 46"
  op46_own()
  puts "-- 47"
  op47_own()
  puts "-- 48"
  op48_own()
  puts "-- 49"
  op49_own()
  puts "-- 50"
  op50_own()
  puts "-- 51"
  op51_own()
  puts "-- 52"
  op52_own()
  puts "-- 53"
  op53_own()
  puts "-- 54"
  op54_own()
  puts "-- 55"
  op55_own()
  puts "-- 56"
  op56_own()
  puts "-- 57"
  op57_own()
  puts "-- 58"
  op58_own()
end

def all_pick
  puts "-- 0"
  op0_pick()
  puts "-- 1"
  op1_pick()
  puts "-- 2"
  op2_pick()
  puts "-- 3"
  op3_pick()
  puts "-- 4"
  op4_pick()
  puts "-- 5"
  op5_pick()
  puts "-- 6"
  op6_pick()
  puts "-- 7"
  op7_pick()
  puts "-- 8"
  op8_pick()
  puts "-- 9"
  op9_pick()
  puts "-- 10"
  op10_pick()
  puts "-- 11"
  op11_pick()
  puts "-- 12"
  op12_pick()
  puts "-- 13"
  op13_pick()
  puts "-- 14"
  op14_pick()
  puts "-- 15"
  op15_pick()
  puts "-- 16"
  op16_pick()
  puts "-- 17"
  op17_pick()
  puts "-- 18"
  op18_pick()
  puts "-- 19"
  op19_pick()
  puts "-- 20"
  op20_pick()
  puts "-- 21"
  op21_pick()
  puts "-- 22"
  op22_pick()
  puts "-- 23"
  op23_pick()
  puts "-- 24"
  op24_pick()
  puts "-- 25"
  op25_pick()
  puts "-- 26"
  op26_pick()
  puts "-- 27"
  op27_pick()
  puts "-- 28"
  op28_pick()
  puts "-- 29"
  op29_pick()
  puts "-- 30"
  op30_pick()
  puts "-- 31"
  op31_pick()
  puts "-- 32"
  op32_pick()
  puts "-- 33"
  op33_pick()
  puts "-- 34"
  op34_pick()
  puts "-- 35"
  op35_pick()
  puts "-- 36"
  op36_pick()
  puts "-- 37"
  op37_pick()
  puts "-- 38"
  op38_pick()
  puts "-- 39"
  op39_pick()
  puts "-- 40"
  op40_pick()
  puts "-- 41"
  op41_pick()
  puts "-- 42"
  op42_pick()
  puts "-- 43"
  op43_pick()
  puts "-- 44"
  op44_pick()
  puts "-- 45"
  op45_pick()
  puts "-- 46"
  op46_pick()
  puts "-- 47"
  op47_pick()
  puts "-- 48"
  op48_pick()
  puts "-- 49"
  op49_pick()
  puts "-- 50"
  op50_pick()
  puts "-- 51"
  op51_pick()
  puts "-- 52"
  op52_pick()
  puts "-- 53"
  op53_pick()
  puts "-- 54"
  op54_pick()
  puts "-- 55"
  op55_pick()
  puts "-- 56"
  op56_pick()
  puts "-- 57"
  op57_pick()
  puts "-- 58"
  op58_pick()
end

def all_derived
  puts "-- 0"
  op0_derived()
  puts "-- 1"
  op1_derived()
  puts "-- 2"
  op2_derived()
  puts "-- 3"
  op3_derived()
  puts "-- 4"
  op4_derived()
  puts "-- 5"
  op5_derived()
  puts "-- 6"
  op6_derived()
  puts "-- 7"
  op7_derived()
  puts "-- 8"
  op8_derived()
  puts "-- 9"
  op9_derived()
  puts "-- 10"
  op10_derived()
  puts "-- 11"
  op11_derived()
  puts "-- 12"
  op12_derived()
  puts "-- 13"
  op13_derived()
  puts "-- 14"
  op14_derived()
  puts "-- 15"
  op15_derived()
  puts "-- 16"
  op16_derived()
  puts "-- 17"
  op17_derived()
  puts "-- 18"
  op18_derived()
  puts "-- 19"
  op19_derived()
  puts "-- 20"
  op20_derived()
  puts "-- 21"
  op21_derived()
  puts "-- 22"
  op22_derived()
  puts "-- 23"
  op23_derived()
  puts "-- 24"
  op24_derived()
  puts "-- 25"
  op25_derived()
  puts "-- 26"
  op26_derived()
  puts "-- 27"
  op27_derived()
  puts "-- 28"
  op28_derived()
  puts "-- 29"
  op29_derived()
  puts "-- 30"
  op30_derived()
  puts "-- 31"
  op31_derived()
  puts "-- 32"
  op32_derived()
  puts "-- 33"
  op33_derived()
  puts "-- 34"
  op34_derived()
  puts "-- 35"
  op35_derived()
  puts "-- 36"
  op36_derived()
  puts "-- 37"
  op37_derived()
  puts "-- 38"
  op38_derived()
  puts "-- 39"
  op39_derived()
  puts "-- 40"
  op40_derived()
  puts "-- 41"
  op41_derived()
  puts "-- 42"
  op42_derived()
  puts "-- 43"
  op43_derived()
  puts "-- 44"
  op44_derived()
  puts "-- 45"
  op45_derived()
  puts "-- 46"
  op46_derived()
  puts "-- 47"
  op47_derived()
  puts "-- 48"
  op48_derived()
  puts "-- 49"
  op49_derived()
  puts "-- 50"
  op50_derived()
  puts "-- 51"
  op51_derived()
  puts "-- 52"
  op52_derived()
  puts "-- 53"
  op53_derived()
  puts "-- 54"
  op54_derived()
  puts "-- 55"
  op55_derived()
  puts "-- 56"
  op56_derived()
  puts "-- 57"
  op57_derived()
  puts "-- 58"
  op58_derived()
end

def all_gen_box_dyn_shape
  puts "-- 0"
  op0_gen_box_dyn_shape()
  puts "-- 1"
  op1_gen_box_dyn_shape()
  puts "-- 2"
  op2_gen_box_dyn_shape()
  puts "-- 3"
  op3_gen_box_dyn_shape()
  puts "-- 4"
  op4_gen_box_dyn_shape()
  puts "-- 5"
  op5_gen_box_dyn_shape()
  puts "-- 6"
  op6_gen_box_dyn_shape()
  puts "-- 7"
  op7_gen_box_dyn_shape()
  puts "-- 8"
  op8_gen_box_dyn_shape()
  puts "-- 9"
  op9_gen_box_dyn_shape()
  puts "-- 10"
  op10_gen_box_dyn_shape()
  puts "-- 11"
  op11_gen_box_dyn_shape()
  puts "-- 12"
  op12_gen_box_dyn_shape()
  puts "-- 13"
  op13_gen_box_dyn_shape()
  puts "-- 14"
  op14_gen_box_dyn_shape()
  puts "-- 15"
  op15_gen_box_dyn_shape()
  puts "-- 16"
  op16_gen_box_dyn_shape()
  puts "-- 17"
  op17_gen_box_dyn_shape()
  puts "-- 18"
  op18_gen_box_dyn_shape()
  puts "-- 19"
  op19_gen_box_dyn_shape()
  puts "-- 20"
  op20_gen_box_dyn_shape()
  puts "-- 21"
  op21_gen_box_dyn_shape()
  puts "-- 22"
  op22_gen_box_dyn_shape()
  puts "-- 23"
  op23_gen_box_dyn_shape()
  puts "-- 24"
  op24_gen_box_dyn_shape()
  puts "-- 25"
  op25_gen_box_dyn_shape()
  puts "-- 26"
  op26_gen_box_dyn_shape()
  puts "-- 27"
  op27_gen_box_dyn_shape()
  puts "-- 28"
  op28_gen_box_dyn_shape()
  puts "-- 29"
  op29_gen_box_dyn_shape()
  puts "-- 30"
  op30_gen_box_dyn_shape()
  puts "-- 31"
  op31_gen_box_dyn_shape()
  puts "-- 32"
  op32_gen_box_dyn_shape()
  puts "-- 33"
  op33_gen_box_dyn_shape()
  puts "-- 34"
  op34_gen_box_dyn_shape()
  puts "-- 35"
  op35_gen_box_dyn_shape()
  puts "-- 36"
  op36_gen_box_dyn_shape()
  puts "-- 37"
  op37_gen_box_dyn_shape()
  puts "-- 38"
  op38_gen_box_dyn_shape()
  puts "-- 39"
  op39_gen_box_dyn_shape()
  puts "-- 40"
  op40_gen_box_dyn_shape()
  puts "-- 41"
  op41_gen_box_dyn_shape()
  puts "-- 42"
  op42_gen_box_dyn_shape()
  puts "-- 43"
  op43_gen_box_dyn_shape()
  puts "-- 44"
  op44_gen_box_dyn_shape()
  puts "-- 45"
  op45_gen_box_dyn_shape()
  puts "-- 46"
  op46_gen_box_dyn_shape()
  puts "-- 47"
  op47_gen_box_dyn_shape()
  puts "-- 48"
  op48_gen_box_dyn_shape()
  puts "-- 49"
  op49_gen_box_dyn_shape()
  puts "-- 50"
  op50_gen_box_dyn_shape()
  puts "-- 51"
  op51_gen_box_dyn_shape()
  puts "-- 52"
  op52_gen_box_dyn_shape()
  puts "-- 53"
  op53_gen_box_dyn_shape()
  puts "-- 54"
  op54_gen_box_dyn_shape()
  puts "-- 55"
  op55_gen_box_dyn_shape()
  puts "-- 56"
  op56_gen_box_dyn_shape()
  puts "-- 57"
  op57_gen_box_dyn_shape()
  puts "-- 58"
  op58_gen_box_dyn_shape()
end

def all_box_dyn_shape_u8
  puts "-- 0"
  op0_box_dyn_shape_u8()
  puts "-- 1"
  op1_box_dyn_shape_u8()
  puts "-- 2"
  op2_box_dyn_shape_u8()
  puts "-- 3"
  op3_box_dyn_shape_u8()
  puts "-- 4"
  op4_box_dyn_shape_u8()
  puts "-- 5"
  op5_box_dyn_shape_u8()
  puts "-- 6"
  op6_box_dyn_shape_u8()
  puts "-- 7"
  op7_box_dyn_shape_u8()
  puts "-- 8"
  op8_box_dyn_shape_u8()
  puts "-- 9"
  op9_box_dyn_shape_u8()
  puts "-- 10"
  op10_box_dyn_shape_u8()
  puts "-- 11"
  op11_box_dyn_shape_u8()
  puts "-- 12"
  op12_box_dyn_shape_u8()
  puts "-- 13"
  op13_box_dyn_shape_u8()
  puts "-- 14"
  op14_box_dyn_shape_u8()
  puts "-- 15"
  op15_box_dyn_shape_u8()
  puts "-- 16"
  op16_box_dyn_shape_u8()
  puts "-- 17"
  op17_box_dyn_shape_u8()
  puts "-- 18"
  op18_box_dyn_shape_u8()
  puts "-- 19"
  op19_box_dyn_shape_u8()
  puts "-- 20"
  op20_box_dyn_shape_u8()
  puts "-- 21"
  op21_box_dyn_shape_u8()
  puts "-- 22"
  op22_box_dyn_shape_u8()
  puts "-- 23"
  op23_box_dyn_shape_u8()
  puts "-- 24"
  op24_box_dyn_shape_u8()
  puts "-- 25"
  op25_box_dyn_shape_u8()
  puts "-- 26"
  op26_box_dyn_shape_u8()
  puts "-- 27"
  op27_box_dyn_shape_u8()
  puts "-- 28"
  op28_box_dyn_shape_u8()
  puts "-- 29"
  op29_box_dyn_shape_u8()
  puts "-- 30"
  op30_box_dyn_shape_u8()
  puts "-- 31"
  op31_box_dyn_shape_u8()
  puts "-- 32"
  op32_box_dyn_shape_u8()
  puts "-- 33"
  op33_box_dyn_shape_u8()
  puts "-- 34"
  op34_box_dyn_shape_u8()
  puts "-- 35"
  op35_box_dyn_shape_u8()
  puts "-- 36"
  op36_box_dyn_shape_u8()
  puts "-- 37"
  op37_box_dyn_shape_u8()
  puts "-- 38"
  op38_box_dyn_shape_u8()
  puts "-- 39"
  op39_box_dyn_shape_u8()
  puts "-- 40"
  op40_box_dyn_shape_u8()
  puts "-- 41"
  op41_box_dyn_shape_u8()
  puts "-- 42"
  op42_box_dyn_shape_u8()
  puts "-- 43"
  op43_box_dyn_shape_u8()
  puts "-- 44"
  op44_box_dyn_shape_u8()
  puts "-- 45"
  op45_box_dyn_shape_u8()
  puts "-- 46"
  op46_box_dyn_shape_u8()
  puts "-- 47"
  op47_box_dyn_shape_u8()
  puts "-- 48"
  op48_box_dyn_shape_u8()
  puts "-- 49"
  op49_box_dyn_shape_u8()
  puts "-- 50"
  op50_box_dyn_shape_u8()
  puts "-- 51"
  op51_box_dyn_shape_u8()
  puts "-- 52"
  op52_box_dyn_shape_u8()
  puts "-- 53"
  op53_box_dyn_shape_u8()
  puts "-- 54"
  op54_box_dyn_shape_u8()
  puts "-- 55"
  op55_box_dyn_shape_u8()
  puts "-- 56"
  op56_box_dyn_shape_u8()
  puts "-- 57"
  op57_box_dyn_shape_u8()
  puts "-- 58"
  op58_box_dyn_shape_u8()
end

def all_cell_u32
  puts "-- 0"
  op0_cell_u32()
  puts "-- 1"
  op1_cell_u32()
  puts "-- 2"
  op2_cell_u32()
  puts "-- 3"
  op3_cell_u32()
  puts "-- 4"
  op4_cell_u32()
  puts "-- 5"
  op5_cell_u32()
  puts "-- 6"
  op6_cell_u32()
  puts "-- 7"
  op7_cell_u32()
  puts "-- 8"
  op8_cell_u32()
  puts "-- 9"
  op9_cell_u32()
  puts "-- 10"
  op10_cell_u32()
  puts "-- 11"
  op11_cell_u32()
  puts "-- 12"
  op12_cell_u32()
  puts "-- 13"
  op13_cell_u32()
  puts "-- 14"
  op14_cell_u32()
  puts "-- 15"
  op15_cell_u32()
  puts "-- 16"
  op16_cell_u32()
  puts "-- 17"
  op17_cell_u32()
  puts "-- 18"
  op18_cell_u32()
  puts "-- 19"
  op19_cell_u32()
  puts "-- 20"
  op20_cell_u32()
  puts "-- 21"
  op21_cell_u32()
  puts "-- 22"
  op22_cell_u32()
  puts "-- 23"
  op23_cell_u32()
  puts "-- 24"
  op24_cell_u32()
  puts "-- 25"
  op25_cell_u32()
  puts "-- 26"
  op26_cell_u32()
  puts "-- 27"
  op27_cell_u32()
  puts "-- 28"
  op28_cell_u32()
  puts "-- 29"
  op29_cell_u32()
  puts "-- 30"
  op30_cell_u32()
  puts "-- 31"
  op31_cell_u32()
  puts "-- 32"
  op32_cell_u32()
  puts "-- 33"
  op33_cell_u32()
  puts "-- 34"
  op34_cell_u32()
  puts "-- 35"
  op35_cell_u32()
  puts "-- 36"
  op36_cell_u32()
  puts "-- 37"
  op37_cell_u32()
  puts "-- 38"
  op38_cell_u32()
  puts "-- 39"
  op39_cell_u32()
  puts "-- 40"
  op40_cell_u32()
  puts "-- 41"
  op41_cell_u32()
  puts "-- 42"
  op42_cell_u32()
  puts "-- 43"
  op43_cell_u32()
  puts "-- 44"
  op44_cell_u32()
  puts "-- 45"
  op45_cell_u32()
  puts "-- 46"
  op46_cell_u32()
  puts "-- 47"
  op47_cell_u32()
  puts "-- 48"
  op48_cell_u32()
  puts "-- 49"
  op49_cell_u32()
  puts "-- 50"
  op50_cell_u32()
  puts "-- 51"
  op51_cell_u32()
  puts "-- 52"
  op52_cell_u32()
  puts "-- 53"
  op53_cell_u32()
  puts "-- 54"
  op54_cell_u32()
  puts "-- 55"
  op55_cell_u32()
  puts "-- 56"
  op56_cell_u32()
  puts "-- 57"
  op57_cell_u32()
  puts "-- 58"
  op58_cell_u32()
end

def all_gen_cell_u32
  puts "-- 0"
  op0_gen_cell_u32()
  puts "-- 1"
  op1_gen_cell_u32()
  puts "-- 2"
  op2_gen_cell_u32()
  puts "-- 3"
  op3_gen_cell_u32()
  puts "-- 4"
  op4_gen_cell_u32()
  puts "-- 5"
  op5_gen_cell_u32()
  puts "-- 6"
  op6_gen_cell_u32()
  puts "-- 7"
  op7_gen_cell_u32()
  puts "-- 8"
  op8_gen_cell_u32()
  puts "-- 9"
  op9_gen_cell_u32()
  puts "-- 10"
  op10_gen_cell_u32()
  puts "-- 11"
  op11_gen_cell_u32()
  puts "-- 12"
  op12_gen_cell_u32()
  puts "-- 13"
  op13_gen_cell_u32()
  puts "-- 14"
  op14_gen_cell_u32()
  puts "-- 15"
  op15_gen_cell_u32()
  puts "-- 16"
  op16_gen_cell_u32()
  puts "-- 17"
  op17_gen_cell_u32()
  puts "-- 18"
  op18_gen_cell_u32()
  puts "-- 19"
  op19_gen_cell_u32()
  puts "-- 20"
  op20_gen_cell_u32()
  puts "-- 21"
  op21_gen_cell_u32()
  puts "-- 22"
  op22_gen_cell_u32()
  puts "-- 23"
  op23_gen_cell_u32()
  puts "-- 24"
  op24_gen_cell_u32()
  puts "-- 25"
  op25_gen_cell_u32()
  puts "-- 26"
  op26_gen_cell_u32()
  puts "-- 27"
  op27_gen_cell_u32()
  puts "-- 28"
  op28_gen_cell_u32()
  puts "-- 29"
  op29_gen_cell_u32()
  puts "-- 30"
  op30_gen_cell_u32()
  puts "-- 31"
  op31_gen_cell_u32()
  puts "-- 32"
  op32_gen_cell_u32()
  puts "-- 33"
  op33_gen_cell_u32()
  puts "-- 34"
  op34_gen_cell_u32()
  puts "-- 35"
  op35_gen_cell_u32()
  puts "-- 36"
  op36_gen_cell_u32()
  puts "-- 37"
  op37_gen_cell_u32()
  puts "-- 38"
  op38_gen_cell_u32()
  puts "-- 39"
  op39_gen_cell_u32()
  puts "-- 40"
  op40_gen_cell_u32()
  puts "-- 41"
  op41_gen_cell_u32()
  puts "-- 42"
  op42_gen_cell_u32()
  puts "-- 43"
  op43_gen_cell_u32()
  puts "-- 44"
  op44_gen_cell_u32()
  puts "-- 45"
  op45_gen_cell_u32()
  puts "-- 46"
  op46_gen_cell_u32()
  puts "-- 47"
  op47_gen_cell_u32()
  puts "-- 48"
  op48_gen_cell_u32()
  puts "-- 49"
  op49_gen_cell_u32()
  puts "-- 50"
  op50_gen_cell_u32()
  puts "-- 51"
  op51_gen_cell_u32()
  puts "-- 52"
  op52_gen_cell_u32()
  puts "-- 53"
  op53_gen_cell_u32()
  puts "-- 54"
  op54_gen_cell_u32()
  puts "-- 55"
  op55_gen_cell_u32()
  puts "-- 56"
  op56_gen_cell_u32()
  puts "-- 57"
  op57_gen_cell_u32()
  puts "-- 58"
  op58_gen_cell_u32()
end

def all_rc_cell_u32
  puts "-- 0"
  op0_rc_cell_u32()
  puts "-- 1"
  op1_rc_cell_u32()
  puts "-- 2"
  op2_rc_cell_u32()
  puts "-- 3"
  op3_rc_cell_u32()
  puts "-- 4"
  op4_rc_cell_u32()
  puts "-- 5"
  op5_rc_cell_u32()
  puts "-- 6"
  op6_rc_cell_u32()
  puts "-- 7"
  op7_rc_cell_u32()
  puts "-- 8"
  op8_rc_cell_u32()
  puts "-- 9"
  op9_rc_cell_u32()
  puts "-- 10"
  op10_rc_cell_u32()
  puts "-- 11"
  op11_rc_cell_u32()
  puts "-- 12"
  op12_rc_cell_u32()
  puts "-- 13"
  op13_rc_cell_u32()
  puts "-- 14"
  op14_rc_cell_u32()
  puts "-- 15"
  op15_rc_cell_u32()
  puts "-- 16"
  op16_rc_cell_u32()
  puts "-- 17"
  op17_rc_cell_u32()
  puts "-- 18"
  op18_rc_cell_u32()
  puts "-- 19"
  op19_rc_cell_u32()
  puts "-- 20"
  op20_rc_cell_u32()
  puts "-- 21"
  op21_rc_cell_u32()
  puts "-- 22"
  op22_rc_cell_u32()
  puts "-- 23"
  op23_rc_cell_u32()
  puts "-- 24"
  op24_rc_cell_u32()
  puts "-- 25"
  op25_rc_cell_u32()
  puts "-- 26"
  op26_rc_cell_u32()
  puts "-- 27"
  op27_rc_cell_u32()
  puts "-- 28"
  op28_rc_cell_u32()
  puts "-- 29"
  op29_rc_cell_u32()
  puts "-- 30"
  op30_rc_cell_u32()
  puts "-- 31"
  op31_rc_cell_u32()
  puts "-- 32"
  op32_rc_cell_u32()
  puts "-- 33"
  op33_rc_cell_u32()
  puts "-- 34"
  op34_rc_cell_u32()
  puts "-- 35"
  op35_rc_cell_u32()
  puts "-- 36"
  op36_rc_cell_u32()
  puts "-- 37"
  op37_rc_cell_u32()
  puts "-- 38"
  op38_rc_cell_u32()
  puts "-- 39"
  op39_rc_cell_u32()
  puts "-- 40"
  op40_rc_cell_u32()
  puts "-- 41"
  op41_rc_cell_u32()
  puts "-- 42"
  op42_rc_cell_u32()
  puts "-- 43"
  op43_rc_cell_u32()
  puts "-- 44"
  op44_rc_cell_u32()
  puts "-- 45"
  op45_rc_cell_u32()
  puts "-- 46"
  op46_rc_cell_u32()
  puts "-- 47"
  op47_rc_cell_u32()
  puts "-- 48"
  op48_rc_cell_u32()
  puts "-- 49"
  op49_rc_cell_u32()
  puts "-- 50"
  op50_rc_cell_u32()
  puts "-- 51"
  op51_rc_cell_u32()
  puts "-- 52"
  op52_rc_cell_u32()
  puts "-- 53"
  op53_rc_cell_u32()
  puts "-- 54"
  op54_rc_cell_u32()
  puts "-- 55"
  op55_rc_cell_u32()
  puts "-- 56"
  op56_rc_cell_u32()
  puts "-- 57"
  op57_rc_cell_u32()
  puts "-- 58"
  op58_rc_cell_u32()
end

def op0_rc_cell_u32
  begin
    a = m_rc_cell_u32(1)
    b = a.deep_dup
    c = a.deep_dup
    d = a.deep_dup
    e = a.deep_dup
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op1_rc_cell_u32
  begin
    a = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    b = a.deep_dup
    c = a.deep_dup
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op2_rc_cell_u32
  begin
    a = Some[m_rc_cell_u32(1)]
    b = a.deep_dup
    c = a.deep_dup
    d = a.deep_dup
    a.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op3_rc_cell_u32
  begin
    a = Ok[m_rc_cell_u32(1)]
    b = a.deep_dup
    c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
    e = Err[m_rc_cell_u32(3)]
    f = e.deep_dup
    a.ok.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
    show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op4_rc_cell_u32
  begin
    a = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    b = a.deep_dup
    a[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op5_rc_cell_u32
  begin
    a = Tuple[(tmp_1 = m_rc_cell_u32(1)), 5, Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    b = a.deep_dup
    a[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op6_rc_cell_u32
  begin
    a = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    b = a.deep_dup
    a.pick(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op7_rc_cell_u32
  begin
    a = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    b = a.deep_dup
    a.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op8_rc_cell_u32
  begin
    a = [(tmp_1 = Tuple[1, m_rc_cell_u32(1)]), Rust.moved(Tuple[2, m_rc_cell_u32(2)], tmp_1 = nil)].iter.owning.to_btree_map
    b = a.deep_dup
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op9_rc_cell_u32
  begin
    a = [Tuple[1, m_rc_cell_u32(1)]].iter.owning.to_h
    b = a.deep_dup
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op10_rc_cell_u32
  begin
    a = Rust::RefCell.new(m_rc_cell_u32(1))
    b = a.deep_dup
    a.borrow.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op11_rc_cell_u32
  begin
    a = Rust::OnceCell.new(None)
    Rust.drop(a.set_once(m_rc_cell_u32(1)))
    b = a.deep_dup
    a.v.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op12_rc_cell_u32
  begin
    a = Rust::OnceLock.new
    Rust.drop(a.set(m_rc_cell_u32(1)))
    b = a.deep_dup
    a.get.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op13_rc_cell_u32
  a = Rust::ManuallyDrop[m_rc_cell_u32(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_rc_cell_u32
  begin
    a = Rust::Bound::Included[m_rc_cell_u32(1)]
    b = a.deep_dup
    c = a.deep_dup
    if (a in Rust::Bound::Included[x])
      (x.probe_poke; nil)
    end
    if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
      (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
    end
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op15_rc_cell_u32
  begin
    a = Rust::ControlFlow::Break[m_rc_cell_u32(1)]
    b = a.deep_dup
    if (a in Rust::ControlFlow::Break[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::ControlFlow::Break[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op16_rc_cell_u32
  begin
    a = Rust::Poll::Ready[m_rc_cell_u32(1)]
    b = a.deep_dup
    if (a in Rust::Poll::Ready[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::Poll::Ready[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op17_rc_cell_u32
  begin
    a = Rust::Span.new((tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil), true)
    b = a.deep_dup
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op18_rc_cell_u32
  begin
    a = Rust::Span.new((tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil), false)
    b = a.deep_dup
    a.start.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op19_rc_cell_u32
  begin
    a = Rust::Span.new(m_rc_cell_u32(1), nil, true)
    b = a.deep_dup
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op20_rc_cell_u32
  begin
    a = Rust::Span.new(nil, m_rc_cell_u32(1), true)
    b = a.deep_dup
    a.end.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op21_rc_cell_u32
  begin
    a = Std::Wrapping_RC_CELL_U32[m_rc_cell_u32(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op22_rc_cell_u32
  begin
    a = Rust::Reverse[m_rc_cell_u32(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op23_rc_cell_u32
  begin
    a = m_rc_cell_u32(1)
    b = a.deep_dup
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op24_rc_cell_u32
  begin
    a = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    b = a.deep_dup
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op25_rc_cell_u32
  begin
    a = Rust::Rc.new(m_rc_cell_u32(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [(tmp_1 = Rust.moved(c, c = nil).unwrap_or_clone)])
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_rc_cell_u32
  begin
    a = Rust::Rc.new(m_rc_cell_u32(1))
    b = a.deep_dup
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_rc_cell_u32
  begin
    a = Rust::Rc.new([(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op28_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    a = Rust::Cow::Borrowed[v]
    b = a.deep_dup
    c = a.deep_dup.into_owned
    d = a.deep_dup
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
    e = d.deep_dup
    v[0].probe_poke
    d.v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op29_rc_cell_u32
  begin
    v = m_rc_cell_u32(1)
    a = Rust::Cow::Borrowed[v]
    c = a.deep_dup.into_owned
    d = a.deep_dup
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
    e = d.deep_dup
    v.probe_poke
    d.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    a = Rust.drop(a)
    v = Rust.drop(v)
  end
end

def op30_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    a = v.iter.cloned.owning.to_a
    b = v.deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = v.slice_mut(1..).deep_dup
    e = v.deep_dup
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op31_rc_cell_u32
  begin
    v = Rust.repeat(m_rc_cell_u32(1), 3, true)
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  ensure
    v = Rust.drop(v)
  end
end

def op32_rc_cell_u32
  begin
    v = [m_rc_cell_u32(1)]
    v.tidy.resize(3, m_rc_cell_u32(2))
    v.fetch(1).probe_poke
    v.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
    v.tidy.resize(1, m_rc_cell_u32(5))
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
  ensure
    v = Rust.drop(v)
  end
end

def op33_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [m_rc_cell_u32(3)]
    w.tidy.extend_from_slice(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
    w.tidy.extend_from_within(1..)
    w.fetch(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
    w.tidy.extend_from_within(0..0)
    show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op34_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [m_rc_cell_u32(3)]
    w.concat(v.iter.cloned.owning.to_a)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op35_rc_cell_u32
  begin
    w = [(tmp_1 = m_rc_cell_u32(3)), (tmp_2 = m_rc_cell_u32(4)), Rust.moved(m_rc_cell_u32(5), tmp_1 = tmp_2 = nil)]
    w.tidy.fill_with(m_rc_cell_u32(7))
    w.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op36_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [(tmp_2 = m_rc_cell_u32(3)), (tmp_3 = m_rc_cell_u32(4)), Rust.moved(m_rc_cell_u32(5), tmp_2 = tmp_3 = nil)]
    w.slice_mut(1..).tidy.clone_from_slice(v)
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
  ensure
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op37_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [(tmp_2 = m_rc_cell_u32(3)), (tmp_3 = m_rc_cell_u32(4)), Rust.moved(m_rc_cell_u32(5), tmp_2 = tmp_3 = nil)]
    w.tidy.clone_from(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
    w_2 = []
    w_2.tidy.clone_from(v)
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op38_rc_cell_u32
  begin
    v = Some[m_rc_cell_u32(1)]
    w = Some[m_rc_cell_u32(2)]
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
    u = None
    Rust.reset(Rust::Ref.new(-> { u }, ->(new) { u = new }), v.deep_dup)
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
  ensure
    u = Rust.drop(u)
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op39_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [m_rc_cell_u32(2)]
    w.tidy.clone_from(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op40_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [m_rc_cell_u32(2)]
    w.tidy.clone_from_deque(v)
    v.pick(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op41_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [m_rc_cell_u32(2)]
    Rust.overwrite(w, v.deep_dup)
    v.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op42_rc_cell_u32
  begin
    v = [(tmp_1 = Tuple[1, m_rc_cell_u32(1)]), Rust.moved(Tuple[2, m_rc_cell_u32(2)], tmp_1 = nil)].iter.owning.to_btree_map
    w = Rust::BTreeMap.new
    w.tidy(false, true).clone_from(v)
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op43_rc_cell_u32
  begin
    v = [Tuple[1, m_rc_cell_u32(1)]].iter.owning.to_h
    w = {}
    w.tidy(false, true).clone_from(v)
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op44_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [(tmp_2 = m_rc_cell_u32(3)), Rust.moved(m_rc_cell_u32(4), tmp_2 = nil)]
    w.tidy(true, false).clone_from(v)
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op45_rc_cell_u32
  begin
    v = Tuple[m_rc_cell_u32(1), 7]
    w = Tuple[m_rc_cell_u32(3), 8]
    Rust.overwrite(w, v.deep_dup)
    v[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op46_rc_cell_u32
  begin
    v = Rust::RefCell.new(m_rc_cell_u32(1))
    v.borrow.v.probe_poke
    w = begin
      w = Rust::RefCell.new(m_rc_cell_u32(3))
      Rust.overwrite(w, v.deep_dup)
      Rust.moved(w, w = nil)
    ensure
      w = Rust.drop(w)
    end
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op47_rc_cell_u32
  begin
    v = Rust::Rc.new(m_rc_cell_u32(1))
    w = Rust::Rc.new(m_rc_cell_u32(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [m_rc_cell_u32(3)]
    Rust.assign(w, v.slice_mut(nil..).deep_dup)
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op49_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
    w_2 = (tmp_3 = [(tmp_2 = [m_rc_cell_u32(1)]), Rust.moved([m_rc_cell_u32(2)], tmp_2 = nil)]).flatten(1).deep_dup
    tmp_3 = Rust.drop(tmp_3)
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op50_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    s = m_rc_cell_u32(9)
    w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
    v[1].probe_poke
    s.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
    w_2 = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    s = Rust.drop(s)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op51_rc_cell_u32
  begin
    v = Some[Rust::T::BoxRcCellU32.pointer(m_rc_cell_u32(1)).cell.v]
    w = v.deep_dup
    x = v.iter.cloned.owning.to_a
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
  ensure
    x = Rust.drop(x)
    w = Rust.drop(w)
  end
end

def op52_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    w = (0...2).iter.map { |i| v.fetch(i).deep_dup }.owning.to_a
    x_2 = v.iter.map { |x| x.deep_dup }.owning.to_a
    y = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    z = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    u = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
  ensure
    u = Rust.drop(u)
    z = Rust.drop(z)
    y = Rust.drop(y)
    x_2 = Rust.drop(x_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op53_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op54_rc_cell_u32
  begin
    v = [(tmp_1 = m_rc_cell_u32(1)), Rust.moved(m_rc_cell_u32(2), tmp_1 = nil)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_rc_cell_u32(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_2 = v.iter.rev.cloned.owning).next
    tmp_2 = Rust.drop(tmp_2)
    d = v.iter.cloned.owning.last
    e = (tmp_3 = v.iter.cloned.owning).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    f = (tmp_4 = v.iter.cloned.owning.rev.owning).nth(1)
    tmp_4 = Rust.drop(tmp_4)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    tmp_4 = Rust.drop(tmp_4)
    e = Rust.drop(e)
    tmp_3 = Rust.drop(tmp_3)
    d = Rust.drop(d)
    c = Rust.drop(c)
    tmp_2 = Rust.drop(tmp_2)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_rc_cell_u32
  begin
    a = Rust::Iter.repeat(m_rc_cell_u32(1)).owning.take(2).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a_2 = Rust::Iter.repeat_n(m_rc_cell_u32(1), 3).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a_2)
    it_ = Rust::Iter.repeat_n(m_rc_cell_u32(1), 3).owning
    Rust.drop(it_.next)
    j = it_.deep_dup.owning
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", (tmp_1 = Rust.moved(j, j = nil).to_a))
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
    a_2 = Rust.drop(a_2)
    a = Rust.drop(a)
  end
end

def op56_rc_cell_u32
  begin
    a = Tuple[(tmp_1 = [m_rc_cell_u32(1)]), Rust.moved(Some[[m_rc_cell_u32(2)]], tmp_1 = nil)]
    b = a.deep_dup
    a[0].fetch(0).probe_poke
    a[1].unwrap[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op57_rc_cell_u32
  begin
    a = [Tuple[1, [Tuple[m_rc_cell_u32(1), 1]]]].iter.owning.to_h
    b = a.deep_dup
    a.fetch(1).fetch(0)[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op58_rc_cell_u32
  begin
    a = [(tmp_1 = m_rc_cell_u32(1)), (tmp_2 = m_rc_cell_u32(2)), Rust.moved(m_rc_cell_u32(3), tmp_1 = tmp_2 = nil)]
    w = []
    w.concat(a.iter.cloned.owning.to_a)
    w.tidy.resize(5, m_rc_cell_u32(8))
    a.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
  ensure
    w = Rust.drop(w)
    a = Rust.drop(a)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def m_rc_cell_u32(n)
  Rust::Rc.make_(n)
end

def show_rc_cell_u32_vecdeque_rc_cell_u32(what, it_)
  print "#{what}: #{it_.iter.map { |x| Rust.display(x.probe_n) }.to_a.join(" ")}\n"
end

def show_rc_cell_u32_array_rc_cell_u32_1(what, it_)
  print "#{what}: #{Rust.dup_parts(it_, [false, true]).iter.map { |x| Rust.display(x.probe_n) }.to_a.join(" ")}\n"
end

def show_rc_cell_u32_iter_rc_cell_u32_borrowed(what, it_)
  print "#{what}: #{it_.map { |x| Rust.display(x.probe_n) }.to_a.join(" ")}\n"
end

def op0_gen_cell_u32
  a = m_gen_cell_u32(1)
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  e = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
end

def op1_gen_cell_u32
  a = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  b = a.deep_dup
  c = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
end

def op2_gen_cell_u32
  a = Some[m_gen_cell_u32(1)]
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  a.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
end

def op3_gen_cell_u32
  a = Ok[m_gen_cell_u32(1)]
  b = a.deep_dup
  c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
  e = Err[m_gen_cell_u32(3)]
  f = e.deep_dup
  a.ok.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
  show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
end

def op4_gen_cell_u32
  a = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  b = a.deep_dup
  a[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
end

def op5_gen_cell_u32
  a = Tuple[m_gen_cell_u32(1), 5, m_gen_cell_u32(2)]
  b = a.deep_dup
  a[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
end

def op6_gen_cell_u32
  a = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  b = a.deep_dup
  a.pick(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
end

def op7_gen_cell_u32
  a = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  b = a.deep_dup
  a.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
end

def op8_gen_cell_u32
  a = Rust::BTreeMap.from([Tuple[1, m_gen_cell_u32(1)], Tuple[2, m_gen_cell_u32(2)]])
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
end

def op9_gen_cell_u32
  a = [Tuple[1, m_gen_cell_u32(1)]].to_h
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
end

def op10_gen_cell_u32
  a = Rust::RefCell.new(m_gen_cell_u32(1))
  b = a.deep_dup
  a.borrow.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
end

def op11_gen_cell_u32
  a = Rust::OnceCell.new(None)
  a.set_once(m_gen_cell_u32(1))
  b = a.deep_dup
  a.v.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
end

def op12_gen_cell_u32
  a = Rust::OnceLock.new
  a.set(m_gen_cell_u32(1))
  b = a.deep_dup
  a.get.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
end

def op13_gen_cell_u32
  a = Rust::ManuallyDrop[m_gen_cell_u32(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_gen_cell_u32
  a = Rust::Bound::Included[m_gen_cell_u32(1)]
  b = a.deep_dup
  c = a.deep_dup
  if (a in Rust::Bound::Included[x])
    (x.probe_poke; nil)
  end
  if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
    (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
  end
end

def op15_gen_cell_u32
  a = Rust::ControlFlow::Break[m_gen_cell_u32(1)]
  b = a.deep_dup
  if (a in Rust::ControlFlow::Break[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::ControlFlow::Break[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
  end
end

def op16_gen_cell_u32
  a = Rust::Poll::Ready[m_gen_cell_u32(1)]
  b = a.deep_dup
  if (a in Rust::Poll::Ready[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::Poll::Ready[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
  end
end

def op17_gen_cell_u32
  a = Rust.range(m_gen_cell_u32(1), m_gen_cell_u32(2), true)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
end

def op18_gen_cell_u32
  a = Rust.range(m_gen_cell_u32(1), m_gen_cell_u32(2), false)
  b = a.deep_dup
  a.start.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
end

def op19_gen_cell_u32
  a = (m_gen_cell_u32(1)..)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
end

def op20_gen_cell_u32
  a = (nil...m_gen_cell_u32(1))
  b = a.deep_dup
  a.end.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
end

def op21_gen_cell_u32
  a = Std::Wrapping_GEN_REF_CELL_U32[m_gen_cell_u32(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
end

def op22_gen_cell_u32
  a = Rust::Reverse[m_gen_cell_u32(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
end

def op23_gen_cell_u32
  a = m_gen_cell_u32(1)
  b = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
end

def op24_gen_cell_u32
  a = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  b = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
end

def op25_gen_cell_u32
  begin
    a = Rust::Rc.new(m_gen_cell_u32(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [Rust.moved(c, c = nil).unwrap_or_clone])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_gen_cell_u32
  begin
    a = Rust::Rc.new(m_gen_cell_u32(1))
    b = a.deep_dup
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_gen_cell_u32
  begin
    a = Rust::Rc.new([m_gen_cell_u32(1), m_gen_cell_u32(2)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop_parts(b, [false])
    a = Rust.drop_parts(a, [false])
  end
end

def op28_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  a = Rust::Cow::Borrowed[v]
  b = a.deep_dup
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v[0].probe_poke
  d.v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
end

def op29_gen_cell_u32
  v = m_gen_cell_u32(1)
  a = Rust::Cow::Borrowed[v]
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v.probe_poke
  d.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
end

def op30_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  a = v.iter.cloned.to_a
  b = v.deep_dup
  c = v.slice_mut(nil..).deep_dup
  d = v.slice_mut(1..).deep_dup
  e = v.deep_dup
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
end

def op31_gen_cell_u32
  v = Rust.repeat(m_gen_cell_u32(1), 3)
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
end

def op32_gen_cell_u32
  v = [m_gen_cell_u32(1)]
  v.resize(3, m_gen_cell_u32(2))
  v.fetch(1).probe_poke
  v.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
  v.resize(1, m_gen_cell_u32(5))
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
end

def op33_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(3)]
  w.concat(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
  (tmp_1 = 1..; w.concat(w.slice_at(tmp_1).deep_dup))
  w.fetch(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
  (tmp_2 = 0..0; w.concat(w.slice_at(tmp_2).deep_dup))
  show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
end

def op34_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(3)]
  w.concat(v.iter.cloned.to_a)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
end

def op35_gen_cell_u32
  w = [m_gen_cell_u32(3), m_gen_cell_u32(4), m_gen_cell_u32(5)]
  w.fill_with(m_gen_cell_u32(7))
  w.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
end

def op36_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(3), m_gen_cell_u32(4), m_gen_cell_u32(5)]
  w.slice_mut(1..).copy_from_slice(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
end

def op37_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(3), m_gen_cell_u32(4), m_gen_cell_u32(5)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
  w = []
  w.replace(v.deep_dup)
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
end

def op38_gen_cell_u32
  v = Some[m_gen_cell_u32(1)]
  w = Some[m_gen_cell_u32(2)]
  Rust::Ref.new(-> { w }, ->(new) { w = new }).v = v.deep_dup
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
  u = None
  Rust::Ref.new(-> { u }, ->(new) { u = new }).v = v.deep_dup
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
end

def op39_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(2)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
end

def op40_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(2)]
  w.replace(v.deep_dup)
  v.pick(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
end

def op41_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(2)]
  w.replace(v.deep_dup)
  v.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
end

def op42_gen_cell_u32
  v = Rust::BTreeMap.from([Tuple[1, m_gen_cell_u32(1)], Tuple[2, m_gen_cell_u32(2)]])
  w = Rust::BTreeMap.new
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
end

def op43_gen_cell_u32
  v = [Tuple[1, m_gen_cell_u32(1)]].to_h
  w = {}
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
end

def op44_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(3), m_gen_cell_u32(4)]
  w.replace(v.deep_dup)
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
end

def op45_gen_cell_u32
  v = Tuple[m_gen_cell_u32(1), 7]
  w = Tuple[m_gen_cell_u32(3), 8]
  w.replace(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
end

def op46_gen_cell_u32
  v = Rust::RefCell.new(m_gen_cell_u32(1))
  v.borrow.v.probe_poke
  w = begin
    w = Rust::RefCell.new(m_gen_cell_u32(3))
    w.replace(v.deep_dup)
    w
  end
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
end

def op47_gen_cell_u32
  begin
    v = Rust::Rc.new(m_gen_cell_u32(1))
    w = Rust::Rc.new(m_gen_cell_u32(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [m_gen_cell_u32(3)]
  Rust.assign(w, v.slice_mut(nil..).deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
end

def op49_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
  w = [[m_gen_cell_u32(1)], [m_gen_cell_u32(2)]].flatten(1).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
end

def op50_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  s = m_gen_cell_u32(9)
  w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
  v[1].probe_poke
  s.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
  w = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
end

def op51_gen_cell_u32
  v = Some[Rust::T::BoxGenRefCellU32.pointer(m_gen_cell_u32(1)).cell.v]
  w = v.deep_dup
  x = v.iter.cloned.to_a
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
end

def op52_gen_cell_u32
  v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
  w = Array.new(2) { |i| v.fetch(i).deep_dup }
  x_2 = v.map { |x| x.deep_dup }
  y = v.map(&(->(a1) { a1.deep_dup }))
  z = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  u = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  v[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
end

def op53_gen_cell_u32
  begin
    v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    d = Rust.drop_parts(d, [false])
  end
end

def op54_gen_cell_u32
  begin
    v = [m_gen_cell_u32(1), m_gen_cell_u32(2)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_gen_cell_u32(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_1 = v.iter.rev.cloned).next
    tmp_1 = Rust.drop(tmp_1)
    d = v.iter.cloned.last
    e = (tmp_2 = v.iter.cloned).nth(1)
    tmp_2 = Rust.drop(tmp_2)
    f = (tmp_3 = v.iter.cloned.rev).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_gen_cell_u32
  begin
    a = Rust::Iter.repeat(m_gen_cell_u32(1)).take(2).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a = Rust::Iter.repeat_n(m_gen_cell_u32(1), 3).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a)
    it_ = Rust::Iter.repeat_n(m_gen_cell_u32(1), 3)
    it_.next
    j = it_.deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", Rust.moved(j, j = nil).to_a)
  ensure
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
  end
end

def op56_gen_cell_u32
  a = Tuple[[m_gen_cell_u32(1)], Some[[m_gen_cell_u32(2)]]]
  b = a.deep_dup
  a[0].fetch(0).probe_poke
  a[1].unwrap[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
end

def op57_gen_cell_u32
  a = [Tuple[1, [Tuple[m_gen_cell_u32(1), 1]]]].to_h
  b = a.deep_dup
  a.fetch(1).fetch(0)[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
end

def op58_gen_cell_u32
  a = [m_gen_cell_u32(1), m_gen_cell_u32(2), m_gen_cell_u32(3)]
  w = []
  w.concat(a.iter.cloned.to_a)
  w.resize(5, m_gen_cell_u32(8))
  a.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
end

def m_gen_cell_u32(n)
  Gen_REF_CELL_U32.make_(n)
end

def op0_cell_u32
  a = m_cell_u32(1)
  b = a
  c = a
  d = a
  e = a
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
end

def op1_cell_u32
  a = [m_cell_u32(1), m_cell_u32(2)]
  b = Rust.dup_parts(a, [false])
  c = Rust.dup_parts(a, [false])
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
end

def op2_cell_u32
  a = Some[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false])
  c = Rust.dup_parts(a, [false])
  d = Rust.dup_parts(a, [false])
  a.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
end

def op3_cell_u32
  a = Ok[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false, false])
  c = Rust.dup_parts(a, [false, false]).map_err { |_| 0 }
  e = Err[m_cell_u32(3)]
  f = Rust.dup_parts(e, [true, false])
  a.ok.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
  show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
end

def op4_cell_u32
  a = [m_cell_u32(1), m_cell_u32(2)]
  b = Rust.dup_parts(a, [false, true])
  a[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
end

def op5_cell_u32
  a = Tuple[m_cell_u32(1), 5, m_cell_u32(2)]
  b = Rust.dup_parts(a, [false, true, false])
  a[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
end

def op6_cell_u32
  a = [m_cell_u32(1), m_cell_u32(2)]
  b = Rust.dup_parts(a, [false])
  a.pick(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
end

def op7_cell_u32
  a = [m_cell_u32(1), m_cell_u32(2)]
  b = Rust.dup_parts(a, [false])
  a.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
end

def op8_cell_u32
  a = Rust::BTreeMap.from([Tuple[1, m_cell_u32(1)], Tuple[2, m_cell_u32(2)]])
  b = Rust.dup_parts(a, [true, false])
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
end

def op9_cell_u32
  a = [Tuple[1, m_cell_u32(1)]].to_h
  b = Rust.dup_parts(a, [true, false])
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
end

def op10_cell_u32
  a = Rust::RefCell.new(m_cell_u32(1))
  b = Rust.dup_parts(a, [false])
  a.borrow.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
end

def op11_cell_u32
  a = Rust::OnceCell.new(None)
  a.set_once(m_cell_u32(1))
  b = Rust.dup_parts(a, [false])
  a.v.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
end

def op12_cell_u32
  a = Rust::OnceLock.new
  a.set(m_cell_u32(1))
  b = Rust.dup_parts(a, [false])
  a.get.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
end

def op13_cell_u32
  a = Rust::ManuallyDrop[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false])
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_cell_u32
  a = Rust::Bound::Included[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false])
  c = Rust.dup_parts(a, [false])
  if (a in Rust::Bound::Included[x])
    (x.probe_poke; nil)
  end
  if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
    (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
  end
end

def op15_cell_u32
  a = Rust::ControlFlow::Break[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false, false])
  if (a in Rust::ControlFlow::Break[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::ControlFlow::Break[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
  end
end

def op16_cell_u32
  a = Rust::Poll::Ready[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false])
  if (a in Rust::Poll::Ready[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::Poll::Ready[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
  end
end

def op17_cell_u32
  a = Rust.range(m_cell_u32(1), m_cell_u32(2), true)
  b = Rust.dup_parts(a, [false])
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
end

def op18_cell_u32
  a = Rust.range(m_cell_u32(1), m_cell_u32(2), false)
  b = Rust.dup_parts(a, [false])
  a.start.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
end

def op19_cell_u32
  a = (m_cell_u32(1)..)
  b = Rust.dup_parts(a, [false])
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
end

def op20_cell_u32
  a = (nil...m_cell_u32(1))
  b = Rust.dup_parts(a, [false])
  a.end.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
end

def op21_cell_u32
  a = Std::Wrapping_REF_CELL_U32[m_cell_u32(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
end

def op22_cell_u32
  a = Rust::Reverse[m_cell_u32(1)]
  b = Rust.dup_parts(a, [false])
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
end

def op23_cell_u32
  a = m_cell_u32(1)
  b = a
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
end

def op24_cell_u32
  a = [m_cell_u32(1), m_cell_u32(2)]
  b = Rust.dup_parts(a, [false, true])
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
end

def op25_cell_u32
  begin
    a = Rust::Rc.new(m_cell_u32(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| x }
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone { |x| x }
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [Rust.moved(c, c = nil).unwrap_or_clone { |x| x }])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_cell_u32
  begin
    a = Rust::Rc.new(m_cell_u32(1))
    b = a.deep_dup
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| x }
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone { |x| x }
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_cell_u32
  begin
    a = Rust::Rc.new([m_cell_u32(1), m_cell_u32(2)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| Rust.dup_parts(x, [false, true]) }
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop_parts(b, [false])
    a = Rust.drop_parts(a, [false])
  end
end

def op28_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  a = Rust::Cow::Borrowed[v]
  b = Rust.dup_parts(a, [[false, true]])
  c = Rust::Cow.into_owned(Rust.dup_parts(a, [[false, true]])) { |x| Rust.dup_parts(x, [false, true]) }
  d = Rust.dup_parts(a, [[false, true]])
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new })) { |x| Rust.dup_parts(x, [false, true]) }
  e = Rust.dup_parts(d, [[false, true]])
  v[0].probe_poke
  d.v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
end

def op29_cell_u32
  v = m_cell_u32(1)
  a = Rust::Cow::Borrowed[v]
  c = Rust::Cow.into_owned(Rust.dup_parts(a, [false])) { |x| x }
  d = Rust.dup_parts(a, [false])
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new })) { |x| x }
  e = Rust.dup_parts(d, [false])
  v.probe_poke
  d.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
end

def op30_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  a = v.iter.to_a
  b = Rust.dup_parts(v, [false])
  c = Rust.dup_parts(v.slice_mut(nil..), [false])
  d = Rust.dup_parts(v.slice_mut(1..), [false])
  e = Rust.dup_parts(v, [false, true])
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
end

def op31_cell_u32
  v = Array.new(3, m_cell_u32(1))
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
end

def op32_cell_u32
  v = [m_cell_u32(1)]
  v.resize(3, m_cell_u32(2)) { |x| x }
  v.fetch(1).probe_poke
  v.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
  v.resize(1, m_cell_u32(5)) { |x| x }
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
end

def op33_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(3)]
  w.concat(Rust.dup_parts(v, [false]))
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
  (tmp_1 = 1..; w.concat(Rust.dup_parts(w.slice_at(tmp_1), [false])))
  w.fetch(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
  (tmp_2 = 0..0; w.concat(Rust.dup_parts(w.slice_at(tmp_2), [false])))
  show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
end

def op34_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(3)]
  w.concat(v.iter.to_a)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
end

def op35_cell_u32
  w = [m_cell_u32(3), m_cell_u32(4), m_cell_u32(5)]
  w.fill_with(m_cell_u32(7)) { |x| x }
  w.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
end

def op36_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(3), m_cell_u32(4), m_cell_u32(5)]
  w.slice_mut(1..).copy_from_slice(Rust.dup_parts(v, [false]))
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
end

def op37_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(3), m_cell_u32(4), m_cell_u32(5)]
  w.replace(Rust.dup_parts(v, [false]))
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
  w = []
  w.replace(Rust.dup_parts(v, [false]))
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
end

def op38_cell_u32
  v = Some[m_cell_u32(1)]
  w = Some[m_cell_u32(2)]
  Rust::Ref.new(-> { w }, ->(new) { w = new }).v = Rust.dup_parts(v, [false])
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
  u = None
  Rust::Ref.new(-> { u }, ->(new) { u = new }).v = Rust.dup_parts(v, [false])
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
end

def op39_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(2)]
  w.replace(Rust.dup_parts(v, [false, true]))
  v.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
end

def op40_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(2)]
  w.replace(Rust.dup_parts(v, [false]))
  v.pick(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
end

def op41_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(2)]
  w.replace(Rust.dup_parts(v, [false]))
  v.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
end

def op42_cell_u32
  v = Rust::BTreeMap.from([Tuple[1, m_cell_u32(1)], Tuple[2, m_cell_u32(2)]])
  w = Rust::BTreeMap.new
  w.replace(Rust.dup_parts(v, [true, false]))
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
end

def op43_cell_u32
  v = [Tuple[1, m_cell_u32(1)]].to_h
  w = {}
  w.replace(Rust.dup_parts(v, [true, false]))
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
end

def op44_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(3), m_cell_u32(4)]
  w.replace(Rust.dup_parts(v, [false, true]))
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
end

def op45_cell_u32
  v = Tuple[m_cell_u32(1), 7]
  w = Tuple[m_cell_u32(3), 8]
  w.replace(Rust.dup_parts(v, [false, true]))
  v[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
end

def op46_cell_u32
  v = Rust::RefCell.new(m_cell_u32(1))
  v.borrow.v.probe_poke
  w = begin
    w = Rust::RefCell.new(m_cell_u32(3))
    w.replace(Rust.dup_parts(v, [false]))
    w
  end
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
end

def op47_cell_u32
  begin
    v = Rust::Rc.new(m_cell_u32(1))
    w = Rust::Rc.new(m_cell_u32(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = [m_cell_u32(3)]
  Rust.assign(w, Rust.dup_parts(v.slice_mut(nil..), [false, true]))
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
end

def op49_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(1..)].flatten(1), [false])
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
  w = Rust.dup_parts([[m_cell_u32(1)], [m_cell_u32(2)]].flatten(1), [false])
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
end

def op50_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  s = m_cell_u32(9)
  w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]), [false])
  v[1].probe_poke
  s.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
  w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)), [false])
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
end

def op51_cell_u32
  v = Some[Rust::T::BoxRefCellU32.pointer(m_cell_u32(1)).cell.v]
  w = Rust.dup_parts(v, [false])
  x = v.iter.to_a
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
end

def op52_cell_u32
  v = [m_cell_u32(1), m_cell_u32(2)]
  w = Array.new(2) { |i| v.fetch(i) }
  x_2 = v.map { |x| x }
  y = v.map(&(->(a1) { a1 }))
  z = v.iter.map(&(->(a1) { a1 })).to_a
  u = v.iter.map(&(->(a1) { a1 })).to_a
  v[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
end

def op53_cell_u32
  begin
    v = [m_cell_u32(1), m_cell_u32(2)]
    a = v.slice_mut(nil..).dup
    b = v.slice_mut(nil..).dup
    c = v.slice_mut(nil..).dup
    d = Rust::Rc.new(v.slice_mut(nil..).dup)
    e = v.dup
    f = v.dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    d = Rust.drop_parts(d, [false])
  end
end

def op54_cell_u32
  begin
    v = [m_cell_u32(1), m_cell_u32(2)]
    a = Rust.dup_parts(v.first_opt, [false]).unwrap_or_else { m_cell_u32(3) }
    b = v.last_opt.map { |x| x }
    c = (tmp_1 = v.iter.rev).next
    tmp_1 = Rust.drop(tmp_1)
    d = v.iter.last
    e = (tmp_2 = v.iter).nth(1)
    tmp_2 = Rust.drop(tmp_2)
    f = (tmp_3 = v.iter.rev).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_cell_u32
  begin
    a = Rust::Iter.repeat(m_cell_u32(1)) { |x| x }.take(2).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a = Rust::Iter.repeat_n(m_cell_u32(1), 3) { |x| x }.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a)
    it_ = Rust::Iter.repeat_n(m_cell_u32(1), 3) { |x| x }
    it_.next
    j = it_.deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", Rust.moved(j, j = nil).to_a)
  ensure
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
  end
end

def op56_cell_u32
  a = Tuple[[m_cell_u32(1)], Some[[m_cell_u32(2)]]]
  b = Rust.dup_parts(a, [[false], [[false, true]]])
  a[0].fetch(0).probe_poke
  a[1].unwrap[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
end

def op57_cell_u32
  a = [Tuple[1, [Tuple[m_cell_u32(1), 1]]]].to_h
  b = Rust.dup_parts(a, [true, [[false, true]]])
  a.fetch(1).fetch(0)[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
end

def op58_cell_u32
  a = [m_cell_u32(1), m_cell_u32(2), m_cell_u32(3)]
  w = []
  w.concat(a.iter.to_a)
  w.resize(5, m_cell_u32(8)) { |x| x }
  a.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
end

def m_cell_u32(n)
  Rust::Cell.make_(n)
end

def op0_box_dyn_shape_u8
  begin
    a = m_box_dyn_shape_u8(1)
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    c = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    d = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    e = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op1_box_dyn_shape_u8
  begin
    a = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    c = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op2_box_dyn_shape_u8
  begin
    a = Some[m_box_dyn_shape_u8(1)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    c = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    d = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op3_box_dyn_shape_u8
  begin
    a = Ok[m_box_dyn_shape_u8(1)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true], [:clone__on_dyn_shape_on_box, true]])
    c = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true], false]).map_err { |_| 0 }
    e = Err[m_box_dyn_shape_u8(3)]
    f = Rust.dup_parts(e, [true, [:clone__on_dyn_shape_on_box, true]])
    a.ok.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
    show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op4_box_dyn_shape_u8
  begin
    a = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true], true])
    a[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op5_box_dyn_shape_u8
  begin
    a = Tuple[(tmp_1 = m_box_dyn_shape_u8(1)), 5, Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true], true, [:clone__on_dyn_shape_on_box, true]])
    a[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op6_box_dyn_shape_u8
  begin
    a = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.pick(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op7_box_dyn_shape_u8
  begin
    a = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op8_box_dyn_shape_u8
  begin
    a = [(tmp_1 = Tuple[1, m_box_dyn_shape_u8(1)]), Rust.moved(Tuple[2, m_box_dyn_shape_u8(2)], tmp_1 = nil)].iter.owning.to_btree_map
    b = Rust.dup_parts(a, [true, [:clone__on_dyn_shape_on_box, true]])
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op9_box_dyn_shape_u8
  begin
    a = [Tuple[1, m_box_dyn_shape_u8(1)]].iter.owning.to_h
    b = Rust.dup_parts(a, [true, [:clone__on_dyn_shape_on_box, true]])
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op10_box_dyn_shape_u8
  begin
    a = Rust::RefCell.new(m_box_dyn_shape_u8(1))
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.borrow.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op11_box_dyn_shape_u8
  begin
    a = Rust::OnceCell.new(None)
    Rust.drop(a.set_once(m_box_dyn_shape_u8(1)))
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.v.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op12_box_dyn_shape_u8
  begin
    a = Rust::OnceLock.new
    Rust.drop(a.set(m_box_dyn_shape_u8(1)))
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.get.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op13_box_dyn_shape_u8
  a = Rust::ManuallyDrop[m_box_dyn_shape_u8(1)]
  b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_box_dyn_shape_u8
  begin
    a = Rust::Bound::Included[m_box_dyn_shape_u8(1)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    c = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    if (a in Rust::Bound::Included[x])
      (x.probe_poke; nil)
    end
    if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
      (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
    end
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op15_box_dyn_shape_u8
  begin
    a = Rust::ControlFlow::Break[m_box_dyn_shape_u8(1)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true], [:clone__on_dyn_shape_on_box, true]])
    if (a in Rust::ControlFlow::Break[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::ControlFlow::Break[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op16_box_dyn_shape_u8
  begin
    a = Rust::Poll::Ready[m_box_dyn_shape_u8(1)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    if (a in Rust::Poll::Ready[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::Poll::Ready[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op17_box_dyn_shape_u8
  begin
    a = Rust::Span.new((tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil), true)
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op18_box_dyn_shape_u8
  begin
    a = Rust::Span.new((tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil), false)
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.start.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op19_box_dyn_shape_u8
  begin
    a = Rust::Span.new(m_box_dyn_shape_u8(1), nil, true)
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op20_box_dyn_shape_u8
  begin
    a = Rust::Span.new(nil, m_box_dyn_shape_u8(1), true)
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a.end.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op21_box_dyn_shape_u8
  begin
    a = Std::Wrapping_BOX_DYN_SHAPE_U8[m_box_dyn_shape_u8(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op22_box_dyn_shape_u8
  begin
    a = Rust::Reverse[m_box_dyn_shape_u8(1)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op23_box_dyn_shape_u8
  begin
    a = m_box_dyn_shape_u8(1)
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op24_box_dyn_shape_u8
  begin
    a = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true], true])
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op25_box_dyn_shape_u8
  begin
    a = Rust::Rc.new(m_box_dyn_shape_u8(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [(tmp_1 = Rust.moved(c, c = nil).unwrap_or_clone { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) })])
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_box_dyn_shape_u8
  begin
    a = Rust::Rc.new(m_box_dyn_shape_u8(1))
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_box_dyn_shape_u8
  begin
    a = Rust::Rc.new([(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| Rust.dup_parts(x, [[:clone__on_dyn_shape_on_box, true], true]) }
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op28_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    a = Rust::Cow::Borrowed[v]
    b = Rust.dup_parts(a, [[[:clone__on_dyn_shape_on_box, true], true]])
    c = Rust::Cow.into_owned(Rust.dup_parts(a, [[[:clone__on_dyn_shape_on_box, true], true]])) { |x| Rust.dup_parts(x, [[:clone__on_dyn_shape_on_box, true], true]) }
    d = Rust.dup_parts(a, [[[:clone__on_dyn_shape_on_box, true], true]])
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new })) { |x| Rust.dup_parts(x, [[:clone__on_dyn_shape_on_box, true], true]) }
    e = Rust.dup_parts(d, [[[:clone__on_dyn_shape_on_box, true], true]])
    v[0].probe_poke
    d.v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op29_box_dyn_shape_u8
  begin
    v = m_box_dyn_shape_u8(1)
    a = Rust::Cow::Borrowed[v]
    c = Rust::Cow.into_owned(Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    d = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new })) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    e = Rust.dup_parts(d, [[:clone__on_dyn_shape_on_box, true]])
    v.probe_poke
    d.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    a = Rust.drop(a)
    v = Rust.drop(v)
  end
end

def op30_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    a = v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.to_a
    b = Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]])
    c = Rust.dup_parts(v.slice_mut(nil..), [[:clone__on_dyn_shape_on_box, true]])
    d = Rust.dup_parts(v.slice_mut(1..), [[:clone__on_dyn_shape_on_box, true]])
    e = Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true], true])
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op31_box_dyn_shape_u8
  begin
    v = Rust.repeat(m_box_dyn_shape_u8(1), 3, true) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  ensure
    v = Rust.drop(v)
  end
end

def op32_box_dyn_shape_u8
  begin
    v = [m_box_dyn_shape_u8(1)]
    v.tidy.resize(3, m_box_dyn_shape_u8(2)) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    v.fetch(1).probe_poke
    v.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
    v.tidy.resize(1, m_box_dyn_shape_u8(5)) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
  ensure
    v = Rust.drop(v)
  end
end

def op33_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [m_box_dyn_shape_u8(3)]
    w.concat(Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]]))
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
    (tmp_2 = 1..; w.concat(Rust.dup_parts(w.slice_at(tmp_2), [[:clone__on_dyn_shape_on_box, true]])))
    w.fetch(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
    (tmp_3 = 0..0; w.concat(Rust.dup_parts(w.slice_at(tmp_3), [[:clone__on_dyn_shape_on_box, true]])))
    show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op34_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [m_box_dyn_shape_u8(3)]
    w.concat(v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.to_a)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op35_box_dyn_shape_u8
  begin
    w = [(tmp_1 = m_box_dyn_shape_u8(3)), (tmp_2 = m_box_dyn_shape_u8(4)), Rust.moved(m_box_dyn_shape_u8(5), tmp_1 = tmp_2 = nil)]
    w.tidy.fill_with(m_box_dyn_shape_u8(7)) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    w.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op36_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [(tmp_2 = m_box_dyn_shape_u8(3)), (tmp_3 = m_box_dyn_shape_u8(4)), Rust.moved(m_box_dyn_shape_u8(5), tmp_2 = tmp_3 = nil)]
    w.slice_mut(1..).tidy.clone_from_slice(v) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
  ensure
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op37_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [(tmp_2 = m_box_dyn_shape_u8(3)), (tmp_3 = m_box_dyn_shape_u8(4)), Rust.moved(m_box_dyn_shape_u8(5), tmp_2 = tmp_3 = nil)]
    w.tidy.clone_from(v) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
    w_2 = []
    w_2.tidy.clone_from(v) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op38_box_dyn_shape_u8
  begin
    v = Some[m_box_dyn_shape_u8(1)]
    w = Some[m_box_dyn_shape_u8(2)]
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]]))
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
    u = None
    Rust.reset(Rust::Ref.new(-> { u }, ->(new) { u = new }), Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]]))
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
  ensure
    u = Rust.drop(u)
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op39_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [m_box_dyn_shape_u8(2)]
    w.tidy.clone_from(v) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op40_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [m_box_dyn_shape_u8(2)]
    w.tidy.clone_from_deque(v) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    v.pick(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op41_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [m_box_dyn_shape_u8(2)]
    Rust.overwrite(w, Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]]))
    v.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op42_box_dyn_shape_u8
  begin
    v = [(tmp_1 = Tuple[1, m_box_dyn_shape_u8(1)]), Rust.moved(Tuple[2, m_box_dyn_shape_u8(2)], tmp_1 = nil)].iter.owning.to_btree_map
    w = Rust::BTreeMap.new
    w.tidy(false, true).clone_from(v) { |x| Rust.dup_parts(x, [true, [:clone__on_dyn_shape_on_box, true]]) }
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op43_box_dyn_shape_u8
  begin
    v = [Tuple[1, m_box_dyn_shape_u8(1)]].iter.owning.to_h
    w = {}
    w.tidy(false, true).clone_from(v) { |x| Rust.dup_parts(x, [true, [:clone__on_dyn_shape_on_box, true]]) }
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op44_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [(tmp_2 = m_box_dyn_shape_u8(3)), Rust.moved(m_box_dyn_shape_u8(4), tmp_2 = nil)]
    w.tidy(true, false).clone_from(v) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op45_box_dyn_shape_u8
  begin
    v = Tuple[m_box_dyn_shape_u8(1), 7]
    w = Tuple[m_box_dyn_shape_u8(3), 8]
    Rust.overwrite(w, Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true], true]))
    v[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op46_box_dyn_shape_u8
  begin
    v = Rust::RefCell.new(m_box_dyn_shape_u8(1))
    v.borrow.v.probe_poke
    w = begin
      w = Rust::RefCell.new(m_box_dyn_shape_u8(3))
      Rust.overwrite(w, Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]]))
      Rust.moved(w, w = nil)
    ensure
      w = Rust.drop(w)
    end
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op47_box_dyn_shape_u8
  begin
    v = Rust::Rc.new(m_box_dyn_shape_u8(1))
    w = Rust::Rc.new(m_box_dyn_shape_u8(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = [m_box_dyn_shape_u8(3)]
    Rust.assign(w, Rust.dup_parts(v.slice_mut(nil..), [[:clone__on_dyn_shape_on_box, true], true]))
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op49_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(1..)].flatten(1), [[:clone__on_dyn_shape_on_box, true]])
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
    w_2 = Rust.dup_parts((tmp_3 = [(tmp_2 = [m_box_dyn_shape_u8(1)]), Rust.moved([m_box_dyn_shape_u8(2)], tmp_2 = nil)]).flatten(1), [[:clone__on_dyn_shape_on_box, true]])
    tmp_3 = Rust.drop(tmp_3)
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op50_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    s = m_box_dyn_shape_u8(9)
    w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]), [[:clone__on_dyn_shape_on_box, true]])
    v[1].probe_poke
    s.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
    w_2 = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)), [[:clone__on_dyn_shape_on_box, true]])
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    s = Rust.drop(s)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op51_box_dyn_shape_u8
  begin
    v = Some[Rust::T::BoxBoxDynShapeU8.pointer(m_box_dyn_shape_u8(1)).live]
    w = Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true]])
    x = v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.to_a
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
  ensure
    x = Rust.drop(x)
    w = Rust.drop(w)
  end
end

def op52_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    w = (0...2).iter.map { |i| Rust.dup_parts(v.fetch(i), [:clone__on_dyn_shape_on_box, true]) }.owning.to_a
    x_2 = v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.to_a
    y = v.iter.map(&(->(a1) { Rust.dup_parts(a1, [:clone__on_dyn_shape_on_box, true]) })).owning.to_a
    z = v.iter.map(&(->(a1) { Rust.dup_parts(a1, [:clone__on_dyn_shape_on_box, true]) })).owning.to_a
    u = v.iter.map(&(->(a1) { Rust.dup_parts(a1, [:clone__on_dyn_shape_on_box, true]) })).owning.to_a
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
  ensure
    u = Rust.drop(u)
    z = Rust.drop(z)
    y = Rust.drop(y)
    x_2 = Rust.drop(x_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op53_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    a = Rust.dup_parts(v.slice_mut(nil..), [[:clone__on_dyn_shape_on_box, true], true])
    b = Rust.dup_parts(v.slice_mut(nil..), [[:clone__on_dyn_shape_on_box, true], true])
    c = Rust.dup_parts(v.slice_mut(nil..), [[:clone__on_dyn_shape_on_box, true], true])
    d = Rust::Rc.new(Rust.dup_parts(v.slice_mut(nil..), [[:clone__on_dyn_shape_on_box, true], true]))
    e = Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true], true])
    f = Rust.dup_parts(v, [[:clone__on_dyn_shape_on_box, true], true])
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op54_box_dyn_shape_u8
  begin
    v = [(tmp_1 = m_box_dyn_shape_u8(1)), Rust.moved(m_box_dyn_shape_u8(2), tmp_1 = nil)]
    a = Rust.dup_parts(v.first_opt, [[:clone__on_dyn_shape_on_box, true]]).unwrap_or_else { m_box_dyn_shape_u8(3) }
    b = v.last_opt.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    c = (tmp_2 = v.iter.rev.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning).next
    tmp_2 = Rust.drop(tmp_2)
    d = v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.last
    e = (tmp_3 = v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    f = (tmp_4 = v.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.rev.owning).nth(1)
    tmp_4 = Rust.drop(tmp_4)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    tmp_4 = Rust.drop(tmp_4)
    e = Rust.drop(e)
    tmp_3 = Rust.drop(tmp_3)
    d = Rust.drop(d)
    c = Rust.drop(c)
    tmp_2 = Rust.drop(tmp_2)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_box_dyn_shape_u8
  begin
    a = Rust::Iter.repeat(m_box_dyn_shape_u8(1)) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.take(2).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a_2 = Rust::Iter.repeat_n(m_box_dyn_shape_u8(1), 3) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a_2)
    it_ = Rust::Iter.repeat_n(m_box_dyn_shape_u8(1), 3) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning
    Rust.drop(it_.next)
    j = it_.deep_dup.owning
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", (tmp_1 = Rust.moved(j, j = nil).to_a))
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
    a_2 = Rust.drop(a_2)
    a = Rust.drop(a)
  end
end

def op56_box_dyn_shape_u8
  begin
    a = Tuple[(tmp_1 = [m_box_dyn_shape_u8(1)]), Rust.moved(Some[[m_box_dyn_shape_u8(2)]], tmp_1 = nil)]
    b = Rust.dup_parts(a, [[[:clone__on_dyn_shape_on_box, true]], [[[:clone__on_dyn_shape_on_box, true], true]]])
    a[0].fetch(0).probe_poke
    a[1].unwrap[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op57_box_dyn_shape_u8
  begin
    a = [Tuple[1, [Tuple[m_box_dyn_shape_u8(1), 1]]]].iter.owning.to_h
    b = Rust.dup_parts(a, [true, [[[:clone__on_dyn_shape_on_box, true], true]]])
    a.fetch(1).fetch(0)[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op58_box_dyn_shape_u8
  begin
    a = [(tmp_1 = m_box_dyn_shape_u8(1)), (tmp_2 = m_box_dyn_shape_u8(2)), Rust.moved(m_box_dyn_shape_u8(3), tmp_1 = tmp_2 = nil)]
    w = []
    w.concat(a.iter.map { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }.owning.to_a)
    w.tidy.resize(5, m_box_dyn_shape_u8(8)) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    a.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
  ensure
    w = Rust.drop(w)
    a = Rust.drop(a)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def m_box_dyn_shape_u8(n)
  Tuple.make_(n)
end

def op0_gen_box_dyn_shape
  begin
    a = m_gen_box_dyn_shape(1)
    b = a.deep_dup
    c = a.deep_dup
    d = a.deep_dup
    e = a.deep_dup
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op1_gen_box_dyn_shape
  begin
    a = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    b = a.deep_dup
    c = a.deep_dup
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op2_gen_box_dyn_shape
  begin
    a = Some[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    c = a.deep_dup
    d = a.deep_dup
    a.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op3_gen_box_dyn_shape
  begin
    a = Ok[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
    e = Err[m_gen_box_dyn_shape(3)]
    f = e.deep_dup
    a.ok.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
    show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op4_gen_box_dyn_shape
  begin
    a = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    b = a.deep_dup
    a[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op5_gen_box_dyn_shape
  begin
    a = Tuple[(tmp_1 = m_gen_box_dyn_shape(1)), 5, Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    b = a.deep_dup
    a[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op6_gen_box_dyn_shape
  begin
    a = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    b = a.deep_dup
    a.pick(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op7_gen_box_dyn_shape
  begin
    a = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    b = a.deep_dup
    a.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op8_gen_box_dyn_shape
  begin
    a = [(tmp_1 = Tuple[1, m_gen_box_dyn_shape(1)]), Rust.moved(Tuple[2, m_gen_box_dyn_shape(2)], tmp_1 = nil)].iter.owning.to_btree_map
    b = a.deep_dup
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op9_gen_box_dyn_shape
  begin
    a = [Tuple[1, m_gen_box_dyn_shape(1)]].iter.owning.to_h
    b = a.deep_dup
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op10_gen_box_dyn_shape
  begin
    a = Rust::RefCell.new(m_gen_box_dyn_shape(1))
    b = a.deep_dup
    a.borrow.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op11_gen_box_dyn_shape
  begin
    a = Rust::OnceCell.new(None)
    Rust.drop(a.set_once(m_gen_box_dyn_shape(1)))
    b = a.deep_dup
    a.v.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op12_gen_box_dyn_shape
  begin
    a = Rust::OnceLock.new
    Rust.drop(a.set(m_gen_box_dyn_shape(1)))
    b = a.deep_dup
    a.get.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op13_gen_box_dyn_shape
  a = Rust::ManuallyDrop[m_gen_box_dyn_shape(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_gen_box_dyn_shape
  begin
    a = Rust::Bound::Included[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    c = a.deep_dup
    if (a in Rust::Bound::Included[x])
      (x.probe_poke; nil)
    end
    if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
      (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
    end
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op15_gen_box_dyn_shape
  begin
    a = Rust::ControlFlow::Break[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    if (a in Rust::ControlFlow::Break[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::ControlFlow::Break[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op16_gen_box_dyn_shape
  begin
    a = Rust::Poll::Ready[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    if (a in Rust::Poll::Ready[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::Poll::Ready[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op17_gen_box_dyn_shape
  begin
    a = Rust::Span.new((tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil), true)
    b = a.deep_dup
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op18_gen_box_dyn_shape
  begin
    a = Rust::Span.new((tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil), false)
    b = a.deep_dup
    a.start.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op19_gen_box_dyn_shape
  begin
    a = Rust::Span.new(m_gen_box_dyn_shape(1), nil, true)
    b = a.deep_dup
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op20_gen_box_dyn_shape
  begin
    a = Rust::Span.new(nil, m_gen_box_dyn_shape(1), true)
    b = a.deep_dup
    a.end.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op21_gen_box_dyn_shape
  begin
    a = Std::Wrapping_GEN_BOX_DYN_SHAPE[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op22_gen_box_dyn_shape
  begin
    a = Rust::Reverse[m_gen_box_dyn_shape(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op23_gen_box_dyn_shape
  begin
    a = m_gen_box_dyn_shape(1)
    b = a.deep_dup
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op24_gen_box_dyn_shape
  begin
    a = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    b = a.deep_dup
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op25_gen_box_dyn_shape
  begin
    a = Rust::Rc.new(m_gen_box_dyn_shape(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [(tmp_1 = Rust.moved(c, c = nil).unwrap_or_clone)])
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_gen_box_dyn_shape
  begin
    a = Rust::Rc.new(m_gen_box_dyn_shape(1))
    b = a.deep_dup
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_gen_box_dyn_shape
  begin
    a = Rust::Rc.new([(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op28_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    a = Rust::Cow::Borrowed[v]
    b = a.deep_dup
    c = a.deep_dup.into_owned
    d = a.deep_dup
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
    e = d.deep_dup
    v[0].probe_poke
    d.v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op29_gen_box_dyn_shape
  begin
    v = m_gen_box_dyn_shape(1)
    a = Rust::Cow::Borrowed[v]
    c = a.deep_dup.into_owned
    d = a.deep_dup
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
    e = d.deep_dup
    v.probe_poke
    d.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    a = Rust.drop(a)
    v = Rust.drop(v)
  end
end

def op30_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    a = v.iter.cloned.owning.to_a
    b = v.deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = v.slice_mut(1..).deep_dup
    e = v.deep_dup
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op31_gen_box_dyn_shape
  begin
    v = Rust.repeat(m_gen_box_dyn_shape(1), 3, true)
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  ensure
    v = Rust.drop(v)
  end
end

def op32_gen_box_dyn_shape
  begin
    v = [m_gen_box_dyn_shape(1)]
    v.tidy.resize(3, m_gen_box_dyn_shape(2))
    v.fetch(1).probe_poke
    v.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
    v.tidy.resize(1, m_gen_box_dyn_shape(5))
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
  ensure
    v = Rust.drop(v)
  end
end

def op33_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_gen_box_dyn_shape(3)]
    w.tidy.extend_from_slice(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
    w.tidy.extend_from_within(1..)
    w.fetch(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
    w.tidy.extend_from_within(0..0)
    show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op34_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_gen_box_dyn_shape(3)]
    w.concat(v.iter.cloned.owning.to_a)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op35_gen_box_dyn_shape
  begin
    w = [(tmp_1 = m_gen_box_dyn_shape(3)), (tmp_2 = m_gen_box_dyn_shape(4)), Rust.moved(m_gen_box_dyn_shape(5), tmp_1 = tmp_2 = nil)]
    w.tidy.fill_with(m_gen_box_dyn_shape(7))
    w.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op36_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [(tmp_2 = m_gen_box_dyn_shape(3)), (tmp_3 = m_gen_box_dyn_shape(4)), Rust.moved(m_gen_box_dyn_shape(5), tmp_2 = tmp_3 = nil)]
    w.slice_mut(1..).tidy.clone_from_slice(v)
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
  ensure
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op37_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [(tmp_2 = m_gen_box_dyn_shape(3)), (tmp_3 = m_gen_box_dyn_shape(4)), Rust.moved(m_gen_box_dyn_shape(5), tmp_2 = tmp_3 = nil)]
    w.tidy.clone_from(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
    w_2 = []
    w_2.tidy.clone_from(v)
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op38_gen_box_dyn_shape
  begin
    v = Some[m_gen_box_dyn_shape(1)]
    w = Some[m_gen_box_dyn_shape(2)]
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
    u = None
    Rust.reset(Rust::Ref.new(-> { u }, ->(new) { u = new }), v.deep_dup)
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
  ensure
    u = Rust.drop(u)
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op39_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_gen_box_dyn_shape(2)]
    w.tidy.clone_from(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op40_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_gen_box_dyn_shape(2)]
    w.tidy.clone_from_deque(v)
    v.pick(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op41_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_gen_box_dyn_shape(2)]
    Rust.overwrite(w, v.deep_dup)
    v.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op42_gen_box_dyn_shape
  begin
    v = [(tmp_1 = Tuple[1, m_gen_box_dyn_shape(1)]), Rust.moved(Tuple[2, m_gen_box_dyn_shape(2)], tmp_1 = nil)].iter.owning.to_btree_map
    w = Rust::BTreeMap.new
    w.tidy(false, true).clone_from(v)
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op43_gen_box_dyn_shape
  begin
    v = [Tuple[1, m_gen_box_dyn_shape(1)]].iter.owning.to_h
    w = {}
    w.tidy(false, true).clone_from(v)
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op44_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [(tmp_2 = m_gen_box_dyn_shape(3)), Rust.moved(m_gen_box_dyn_shape(4), tmp_2 = nil)]
    w.tidy(true, false).clone_from(v)
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op45_gen_box_dyn_shape
  begin
    v = Tuple[m_gen_box_dyn_shape(1), 7]
    w = Tuple[m_gen_box_dyn_shape(3), 8]
    Rust.overwrite(w, v.deep_dup)
    v[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op46_gen_box_dyn_shape
  begin
    v = Rust::RefCell.new(m_gen_box_dyn_shape(1))
    v.borrow.v.probe_poke
    w = begin
      w = Rust::RefCell.new(m_gen_box_dyn_shape(3))
      Rust.overwrite(w, v.deep_dup)
      Rust.moved(w, w = nil)
    ensure
      w = Rust.drop(w)
    end
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op47_gen_box_dyn_shape
  begin
    v = Rust::Rc.new(m_gen_box_dyn_shape(1))
    w = Rust::Rc.new(m_gen_box_dyn_shape(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_gen_box_dyn_shape(3)]
    Rust.assign(w, v.slice_mut(nil..).deep_dup)
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op49_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
    w_2 = (tmp_3 = [(tmp_2 = [m_gen_box_dyn_shape(1)]), Rust.moved([m_gen_box_dyn_shape(2)], tmp_2 = nil)]).flatten(1).deep_dup
    tmp_3 = Rust.drop(tmp_3)
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op50_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    s = m_gen_box_dyn_shape(9)
    w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
    v[1].probe_poke
    s.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
    w_2 = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    s = Rust.drop(s)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op51_gen_box_dyn_shape
  begin
    v = Some[Rust::T::BoxGenBoxDynShape.pointer(m_gen_box_dyn_shape(1)).cell.v]
    w = v.deep_dup
    x = v.iter.cloned.owning.to_a
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
  ensure
    x = Rust.drop(x)
    w = Rust.drop(w)
  end
end

def op52_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    w = (0...2).iter.map { |i| v.fetch(i).deep_dup }.owning.to_a
    x_2 = v.iter.map { |x| x.deep_dup }.owning.to_a
    y = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    z = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    u = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
  ensure
    u = Rust.drop(u)
    z = Rust.drop(z)
    y = Rust.drop(y)
    x_2 = Rust.drop(x_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op53_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op54_gen_box_dyn_shape
  begin
    v = [(tmp_1 = m_gen_box_dyn_shape(1)), Rust.moved(m_gen_box_dyn_shape(2), tmp_1 = nil)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_gen_box_dyn_shape(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_2 = v.iter.rev.cloned.owning).next
    tmp_2 = Rust.drop(tmp_2)
    d = v.iter.cloned.owning.last
    e = (tmp_3 = v.iter.cloned.owning).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    f = (tmp_4 = v.iter.cloned.owning.rev.owning).nth(1)
    tmp_4 = Rust.drop(tmp_4)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    tmp_4 = Rust.drop(tmp_4)
    e = Rust.drop(e)
    tmp_3 = Rust.drop(tmp_3)
    d = Rust.drop(d)
    c = Rust.drop(c)
    tmp_2 = Rust.drop(tmp_2)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_gen_box_dyn_shape
  begin
    a = Rust::Iter.repeat(m_gen_box_dyn_shape(1)).owning.take(2).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a_2 = Rust::Iter.repeat_n(m_gen_box_dyn_shape(1), 3).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a_2)
    it_ = Rust::Iter.repeat_n(m_gen_box_dyn_shape(1), 3).owning
    Rust.drop(it_.next)
    j = it_.deep_dup.owning
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", (tmp_1 = Rust.moved(j, j = nil).to_a))
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
    a_2 = Rust.drop(a_2)
    a = Rust.drop(a)
  end
end

def op56_gen_box_dyn_shape
  begin
    a = Tuple[(tmp_1 = [m_gen_box_dyn_shape(1)]), Rust.moved(Some[[m_gen_box_dyn_shape(2)]], tmp_1 = nil)]
    b = a.deep_dup
    a[0].fetch(0).probe_poke
    a[1].unwrap[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op57_gen_box_dyn_shape
  begin
    a = [Tuple[1, [Tuple[m_gen_box_dyn_shape(1), 1]]]].iter.owning.to_h
    b = a.deep_dup
    a.fetch(1).fetch(0)[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op58_gen_box_dyn_shape
  begin
    a = [(tmp_1 = m_gen_box_dyn_shape(1)), (tmp_2 = m_gen_box_dyn_shape(2)), Rust.moved(m_gen_box_dyn_shape(3), tmp_1 = tmp_2 = nil)]
    w = []
    w.concat(a.iter.cloned.owning.to_a)
    w.tidy.resize(5, m_gen_box_dyn_shape(8))
    a.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
  ensure
    w = Rust.drop(w)
    a = Rust.drop(a)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def m_gen_box_dyn_shape(n)
  Gen_BOX_DYN_SHAPE.make_(n)
end

def op0_derived
  begin
    a = m_derived(1)
    b = a.deep_dup
    c = a.deep_dup
    d = a.deep_dup
    e = a.deep_dup
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op1_derived
  begin
    a = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    b = a.deep_dup
    c = a.deep_dup
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op2_derived
  begin
    a = Some[m_derived(1)]
    b = a.deep_dup
    c = a.deep_dup
    d = a.deep_dup
    a.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op3_derived
  begin
    a = Ok[m_derived(1)]
    b = a.deep_dup
    c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
    e = Err[m_derived(3)]
    f = e.deep_dup
    a.ok.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
    show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op4_derived
  begin
    a = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    b = a.deep_dup
    a[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op5_derived
  begin
    a = Tuple[(tmp_1 = m_derived(1)), 5, Rust.moved(m_derived(2), tmp_1 = nil)]
    b = a.deep_dup
    a[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op6_derived
  begin
    a = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    b = a.deep_dup
    a.pick(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op7_derived
  begin
    a = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    b = a.deep_dup
    a.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op8_derived
  begin
    a = [(tmp_1 = Tuple[1, m_derived(1)]), Rust.moved(Tuple[2, m_derived(2)], tmp_1 = nil)].iter.owning.to_btree_map
    b = a.deep_dup
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op9_derived
  begin
    a = [Tuple[1, m_derived(1)]].iter.owning.to_h
    b = a.deep_dup
    a.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op10_derived
  begin
    a = Rust::RefCell.new(m_derived(1))
    b = a.deep_dup
    a.borrow.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op11_derived
  begin
    a = Rust::OnceCell.new(None)
    Rust.drop(a.set_once(m_derived(1)))
    b = a.deep_dup
    a.v.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op12_derived
  begin
    a = Rust::OnceLock.new
    Rust.drop(a.set(m_derived(1)))
    b = a.deep_dup
    a.get.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op13_derived
  a = Rust::ManuallyDrop[m_derived(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_derived
  begin
    a = Rust::Bound::Included[m_derived(1)]
    b = a.deep_dup
    c = a.deep_dup
    if (a in Rust::Bound::Included[x])
      (x.probe_poke; nil)
    end
    if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
      (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
    end
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op15_derived
  begin
    a = Rust::ControlFlow::Break[m_derived(1)]
    b = a.deep_dup
    if (a in Rust::ControlFlow::Break[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::ControlFlow::Break[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op16_derived
  begin
    a = Rust::Poll::Ready[m_derived(1)]
    b = a.deep_dup
    if (a in Rust::Poll::Ready[x])
      (x.probe_poke; nil)
    end
    if (b in Rust::Poll::Ready[x])
      (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op17_derived
  begin
    a = Rust::Span.new((tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil), true)
    b = a.deep_dup
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op18_derived
  begin
    a = Rust::Span.new((tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil), false)
    b = a.deep_dup
    a.start.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op19_derived
  begin
    a = Rust::Span.new(m_derived(1), nil, true)
    b = a.deep_dup
    a.begin.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op20_derived
  begin
    a = Rust::Span.new(nil, m_derived(1), true)
    b = a.deep_dup
    a.end.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op21_derived
  begin
    a = Std::Wrapping_DERIVED[m_derived(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op22_derived
  begin
    a = Rust::Reverse[m_derived(1)]
    b = a.deep_dup
    a._0.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op23_derived
  begin
    a = m_derived(1)
    b = a.deep_dup
    a.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op24_derived
  begin
    a = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    b = a.deep_dup
    a.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op25_derived
  begin
    a = Rust::Rc.new(m_derived(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [(tmp_1 = Rust.moved(c, c = nil).unwrap_or_clone)])
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_derived
  begin
    a = Rust::Rc.new(m_derived(1))
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_derived
  begin
    a = Rust::Rc.new([(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op28_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    a = Rust::Cow::Borrowed[v]
    b = a.deep_dup
    c = a.deep_dup.into_owned
    d = a.deep_dup
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
    e = d.deep_dup
    v[0].probe_poke
    d.v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op29_derived
  begin
    v = m_derived(1)
    a = Rust::Cow::Borrowed[v]
    c = a.deep_dup.into_owned
    d = a.deep_dup
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
    e = d.deep_dup
    v.probe_poke
    d.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    a = Rust.drop(a)
    v = Rust.drop(v)
  end
end

def op30_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    a = v.iter.cloned.owning.to_a
    b = v.deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = v.slice_mut(1..).deep_dup
    e = v.deep_dup
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op31_derived
  begin
    v = Rust.repeat(m_derived(1), 3, true)
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  ensure
    v = Rust.drop(v)
  end
end

def op32_derived
  begin
    v = [m_derived(1)]
    v.tidy.resize(3, m_derived(2))
    v.fetch(1).probe_poke
    v.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
    v.tidy.resize(1, m_derived(5))
    show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
  ensure
    v = Rust.drop(v)
  end
end

def op33_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [m_derived(3)]
    w.tidy.extend_from_slice(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
    w.tidy.extend_from_within(1..)
    w.fetch(1).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
    w.tidy.extend_from_within(0..0)
    show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op34_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [m_derived(3)]
    w.concat(v.iter.cloned.owning.to_a)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op35_derived
  begin
    w = [(tmp_1 = m_derived(3)), (tmp_2 = m_derived(4)), Rust.moved(m_derived(5), tmp_1 = tmp_2 = nil)]
    w.tidy.fill_with(m_derived(7))
    w.fetch(2).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op36_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [(tmp_2 = m_derived(3)), (tmp_3 = m_derived(4)), Rust.moved(m_derived(5), tmp_2 = tmp_3 = nil)]
    w.slice_mut(1..).tidy.clone_from_slice(v)
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
  ensure
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op37_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [(tmp_2 = m_derived(3)), (tmp_3 = m_derived(4)), Rust.moved(m_derived(5), tmp_2 = tmp_3 = nil)]
    w.tidy.clone_from(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
    w_2 = []
    w_2.tidy.clone_from(v)
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op38_derived
  begin
    v = Some[m_derived(1)]
    w = Some[m_derived(2)]
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
    u = None
    Rust.reset(Rust::Ref.new(-> { u }, ->(new) { u = new }), v.deep_dup)
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
  ensure
    u = Rust.drop(u)
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op39_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [m_derived(2)]
    w.tidy.clone_from(v)
    v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op40_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [m_derived(2)]
    w.tidy.clone_from_deque(v)
    v.pick(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op41_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [m_derived(2)]
    Rust.overwrite(w, v.deep_dup)
    v.first_opt.unwrap.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op42_derived
  begin
    v = [(tmp_1 = Tuple[1, m_derived(1)]), Rust.moved(Tuple[2, m_derived(2)], tmp_1 = nil)].iter.owning.to_btree_map
    w = Rust::BTreeMap.new
    w.tidy(false, true).clone_from(v)
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op43_derived
  begin
    v = [Tuple[1, m_derived(1)]].iter.owning.to_h
    w = {}
    w.tidy(false, true).clone_from(v)
    v.fetch(1).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op44_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [(tmp_2 = m_derived(3)), Rust.moved(m_derived(4), tmp_2 = nil)]
    w.tidy(true, false).clone_from(v)
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op45_derived
  begin
    v = Tuple[m_derived(1), 7]
    w = Tuple[m_derived(3), 8]
    Rust.overwrite(w, v.deep_dup)
    v[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op46_derived
  begin
    v = Rust::RefCell.new(m_derived(1))
    v.borrow.v.probe_poke
    w = begin
      w = Rust::RefCell.new(m_derived(3))
      Rust.overwrite(w, v.deep_dup)
      Rust.moved(w, w = nil)
    ensure
      w = Rust.drop(w)
    end
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op47_derived
  begin
    v = Rust::Rc.new(m_derived(1))
    w = Rust::Rc.new(m_derived(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [m_derived(3)]
    Rust.assign(w, v.slice_mut(nil..).deep_dup)
    v[0].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op49_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
    v[1].probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
    w_2 = (tmp_3 = [(tmp_2 = [m_derived(1)]), Rust.moved([m_derived(2)], tmp_2 = nil)]).flatten(1).deep_dup
    tmp_3 = Rust.drop(tmp_3)
    show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op50_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    s = m_derived(9)
    w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
    v[1].probe_poke
    s.probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
    w_2 = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("join", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    s = Rust.drop(s)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op51_derived
  begin
    v = Some[Rust::T::BoxDerived.pointer(m_derived(1)).live]
    w = v.deep_dup
    x = v.iter.cloned.owning.to_a
    v.unwrap.probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
  ensure
    x = Rust.drop(x)
    w = Rust.drop(w)
  end
end

def op52_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    w = (0...2).iter.map { |i| v.fetch(i).deep_dup }.owning.to_a
    x_2 = v.iter.map { |x| x.deep_dup }.owning.to_a
    y = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    z = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    u = v.iter.map(&(->(a1) { a1.deep_dup })).owning.to_a
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
  ensure
    u = Rust.drop(u)
    z = Rust.drop(z)
    y = Rust.drop(y)
    x_2 = Rust.drop(x_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op53_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op54_derived
  begin
    v = [(tmp_1 = m_derived(1)), Rust.moved(m_derived(2), tmp_1 = nil)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_derived(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_2 = v.iter.rev.cloned.owning).next
    tmp_2 = Rust.drop(tmp_2)
    d = v.iter.cloned.owning.last
    e = (tmp_3 = v.iter.cloned.owning).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    f = (tmp_4 = v.iter.cloned.owning.rev.owning).nth(1)
    tmp_4 = Rust.drop(tmp_4)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    tmp_4 = Rust.drop(tmp_4)
    e = Rust.drop(e)
    tmp_3 = Rust.drop(tmp_3)
    d = Rust.drop(d)
    c = Rust.drop(c)
    tmp_2 = Rust.drop(tmp_2)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_derived
  begin
    a = Rust::Iter.repeat(m_derived(1)).owning.take(2).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a_2 = Rust::Iter.repeat_n(m_derived(1), 3).owning.to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a_2)
    it_ = Rust::Iter.repeat_n(m_derived(1), 3).owning
    Rust.drop(it_.next)
    j = it_.deep_dup.owning
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", (tmp_1 = Rust.moved(j, j = nil).to_a))
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
    a_2 = Rust.drop(a_2)
    a = Rust.drop(a)
  end
end

def op56_derived
  begin
    a = Tuple[(tmp_1 = [m_derived(1)]), Rust.moved(Some[[m_derived(2)]], tmp_1 = nil)]
    b = a.deep_dup
    a[0].fetch(0).probe_poke
    a[1].unwrap[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op57_derived
  begin
    a = [Tuple[1, [Tuple[m_derived(1), 1]]]].iter.owning.to_h
    b = a.deep_dup
    a.fetch(1).fetch(0)[0].probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op58_derived
  begin
    a = [(tmp_1 = m_derived(1)), (tmp_2 = m_derived(2)), Rust.moved(m_derived(3), tmp_1 = tmp_2 = nil)]
    w = []
    w.concat(a.iter.cloned.owning.to_a)
    w.tidy.resize(5, m_derived(8))
    a.fetch(0).probe_poke
    show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
  ensure
    w = Rust.drop(w)
    a = Rust.drop(a)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def m_derived(n)
  Derived.make_(n)
end

def op0_pick
  a = m_pick(1)
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  e = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
end

def op1_pick
  a = [m_pick(1), m_pick(2)]
  b = a.deep_dup
  c = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
end

def op2_pick
  a = Some[m_pick(1)]
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  a.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
end

def op3_pick
  a = Ok[m_pick(1)]
  b = a.deep_dup
  c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
  e = Err[m_pick(3)]
  f = e.deep_dup
  a.ok.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
  show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
end

def op4_pick
  a = [m_pick(1), m_pick(2)]
  b = a.deep_dup
  a[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
end

def op5_pick
  a = Tuple[m_pick(1), 5, m_pick(2)]
  b = a.deep_dup
  a[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
end

def op6_pick
  a = [m_pick(1), m_pick(2)]
  b = a.deep_dup
  a.pick(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
end

def op7_pick
  a = [m_pick(1), m_pick(2)]
  b = a.deep_dup
  a.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
end

def op8_pick
  a = Rust::BTreeMap.from([Tuple[1, m_pick(1)], Tuple[2, m_pick(2)]])
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
end

def op9_pick
  a = [Tuple[1, m_pick(1)]].to_h
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
end

def op10_pick
  a = Rust::RefCell.new(m_pick(1))
  b = a.deep_dup
  a.borrow.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
end

def op11_pick
  a = Rust::OnceCell.new(None)
  a.set_once(m_pick(1))
  b = a.deep_dup
  a.v.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
end

def op12_pick
  a = Rust::OnceLock.new
  a.set(m_pick(1))
  b = a.deep_dup
  a.get.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
end

def op13_pick
  a = Rust::ManuallyDrop[m_pick(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_pick
  a = Rust::Bound::Included[m_pick(1)]
  b = a.deep_dup
  c = a.deep_dup
  if (a in Rust::Bound::Included[x])
    (x.probe_poke; nil)
  end
  if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
    (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
  end
end

def op15_pick
  a = Rust::ControlFlow::Break[m_pick(1)]
  b = a.deep_dup
  if (a in Rust::ControlFlow::Break[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::ControlFlow::Break[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
  end
end

def op16_pick
  a = Rust::Poll::Ready[m_pick(1)]
  b = a.deep_dup
  if (a in Rust::Poll::Ready[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::Poll::Ready[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
  end
end

def op17_pick
  a = Rust.range(m_pick(1), m_pick(2), true)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
end

def op18_pick
  a = Rust.range(m_pick(1), m_pick(2), false)
  b = a.deep_dup
  a.start.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
end

def op19_pick
  a = (m_pick(1)..)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
end

def op20_pick
  a = (nil...m_pick(1))
  b = a.deep_dup
  a.end.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
end

def op21_pick
  a = Std::Wrapping_PICK[m_pick(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
end

def op22_pick
  a = Rust::Reverse[m_pick(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
end

def op23_pick
  a = m_pick(1)
  b = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
end

def op24_pick
  a = [m_pick(1), m_pick(2)]
  b = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
end

def op25_pick
  begin
    a = Rust::Rc.new(m_pick(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [Rust.moved(c, c = nil).unwrap_or_clone])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_pick
  begin
    a = Rust::Rc.new(m_pick(1))
    b = a.deep_dup
    Rust::Rc.make_mut_ref(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_pick
  begin
    a = Rust::Rc.new([m_pick(1), m_pick(2)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop_parts(b, [false])
    a = Rust.drop_parts(a, [false])
  end
end

def op28_pick
  v = [m_pick(1), m_pick(2)]
  a = Rust::Cow::Borrowed[v]
  b = a.deep_dup
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v[0].probe_poke
  d.v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
end

def op29_pick
  v = m_pick(1)
  a = Rust::Cow::Borrowed[v]
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v.probe_poke
  d.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
end

def op30_pick
  v = [m_pick(1), m_pick(2)]
  a = v.iter.cloned.to_a
  b = v.deep_dup
  c = v.slice_mut(nil..).deep_dup
  d = v.slice_mut(1..).deep_dup
  e = v.deep_dup
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
end

def op31_pick
  v = Rust.repeat(m_pick(1), 3)
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
end

def op32_pick
  v = [m_pick(1)]
  v.resize(3, m_pick(2))
  v.fetch(1).probe_poke
  v.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
  v.resize(1, m_pick(5))
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
end

def op33_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(3)]
  w.concat(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
  (tmp_1 = 1..; w.concat(w.slice_at(tmp_1).deep_dup))
  w.fetch(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
  (tmp_2 = 0..0; w.concat(w.slice_at(tmp_2).deep_dup))
  show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
end

def op34_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(3)]
  w.concat(v.iter.cloned.to_a)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
end

def op35_pick
  w = [m_pick(3), m_pick(4), m_pick(5)]
  Rust::Mem.staying(Rust::T::Pick, :items, 1, w, m_pick(7)) { |x0, x1| x0.fill_with(x1) }
  w.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
end

def op36_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(3), m_pick(4), m_pick(5)]
  w.slice_mut(1..).copy_from_slice(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
end

def op37_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(3), m_pick(4), m_pick(5)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
  w = []
  w.replace(v.deep_dup)
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
end

def op38_pick
  v = Some[m_pick(1)]
  w = Some[m_pick(2)]
  Rust::Ref.new(-> { w }, ->(new) { w = new }).v = v.deep_dup
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
  u = None
  Rust::Ref.new(-> { u }, ->(new) { u = new }).v = v.deep_dup
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
end

def op39_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(2)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
end

def op40_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(2)]
  w.replace(v.deep_dup)
  v.pick(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
end

def op41_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(2)]
  w.replace(v.deep_dup)
  v.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
end

def op42_pick
  v = Rust::BTreeMap.from([Tuple[1, m_pick(1)], Tuple[2, m_pick(2)]])
  w = Rust::BTreeMap.new
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
end

def op43_pick
  v = [Tuple[1, m_pick(1)]].to_h
  w = {}
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
end

def op44_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(3), m_pick(4)]
  w.replace(v.deep_dup)
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
end

def op45_pick
  v = Tuple[m_pick(1), 7]
  w = Tuple[m_pick(3), 8]
  w.replace(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
end

def op46_pick
  v = Rust::RefCell.new(m_pick(1))
  v.borrow.v.probe_poke
  w = begin
    w = Rust::RefCell.new(m_pick(3))
    w.replace(v.deep_dup)
    w
  end
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
end

def op47_pick
  begin
    v = Rust::Rc.new(m_pick(1))
    w = Rust::Rc.new(m_pick(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_pick
  v = [m_pick(1), m_pick(2)]
  w = [m_pick(3)]
  Rust.assign(w, v.slice_mut(nil..).deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
end

def op49_pick
  v = [m_pick(1), m_pick(2)]
  w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
  w = [[m_pick(1)], [m_pick(2)]].flatten(1).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
end

def op50_pick
  v = [m_pick(1), m_pick(2)]
  s = m_pick(9)
  w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
  v[1].probe_poke
  s.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
  w = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
end

def op51_pick
  v = Some[Rust::T::BoxPick.pointer(m_pick(1)).cell.v]
  w = v.deep_dup
  x = v.iter.cloned.to_a
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
end

def op52_pick
  v = [m_pick(1), m_pick(2)]
  w = Array.new(2) { |i| v.fetch(i).deep_dup }
  x_2 = v.map { |x| x.deep_dup }
  y = v.map(&(->(a1) { a1.deep_dup }))
  z = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  u = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  v[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
end

def op53_pick
  begin
    v = [m_pick(1), m_pick(2)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    d = Rust.drop_parts(d, [false])
  end
end

def op54_pick
  begin
    v = [m_pick(1), m_pick(2)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_pick(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_1 = v.iter.rev.cloned).next
    tmp_1 = Rust.drop(tmp_1)
    d = v.iter.cloned.last
    e = (tmp_2 = v.iter.cloned).nth(1)
    tmp_2 = Rust.drop(tmp_2)
    f = (tmp_3 = v.iter.cloned.rev).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_pick
  begin
    a = Rust::Iter.repeat(m_pick(1)).take(2).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a = Rust::Iter.repeat_n(m_pick(1), 3).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a)
    it_ = Rust::Iter.repeat_n(m_pick(1), 3)
    it_.next
    j = it_.deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", Rust.moved(j, j = nil).to_a)
  ensure
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
  end
end

def op56_pick
  a = Tuple[[m_pick(1)], Some[[m_pick(2)]]]
  b = a.deep_dup
  a[0].fetch(0).probe_poke
  a[1].unwrap[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
end

def op57_pick
  a = [Tuple[1, [Tuple[m_pick(1), 1]]]].to_h
  b = a.deep_dup
  a.fetch(1).fetch(0)[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
end

def op58_pick
  a = [m_pick(1), m_pick(2), m_pick(3)]
  w = []
  w.concat(a.iter.cloned.to_a)
  w.resize(5, m_pick(8))
  a.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
end

def m_pick(n)
  Pick.make_(n)
end

def op0_own
  a = m_own(1)
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  e = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
end

def op1_own
  a = [m_own(1), m_own(2)]
  b = a.deep_dup
  c = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
end

def op2_own
  a = Some[m_own(1)]
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  a.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
end

def op3_own
  a = Ok[m_own(1)]
  b = a.deep_dup
  c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
  e = Err[m_own(3)]
  f = e.deep_dup
  a.ok.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
  show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
end

def op4_own
  a = [m_own(1), m_own(2)]
  b = a.deep_dup
  a[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
end

def op5_own
  a = Tuple[m_own(1), 5, m_own(2)]
  b = a.deep_dup
  a[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
end

def op6_own
  a = [m_own(1), m_own(2)]
  b = a.deep_dup
  a.pick(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
end

def op7_own
  a = [m_own(1), m_own(2)]
  b = a.deep_dup
  a.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
end

def op8_own
  a = Rust::BTreeMap.from([Tuple[1, m_own(1)], Tuple[2, m_own(2)]])
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
end

def op9_own
  a = [Tuple[1, m_own(1)]].to_h
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
end

def op10_own
  a = Rust::RefCell.new(m_own(1))
  b = a.deep_dup
  a.borrow.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
end

def op11_own
  a = Rust::OnceCell.new(None)
  a.set_once(m_own(1))
  b = a.deep_dup
  a.v.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
end

def op12_own
  a = Rust::OnceLock.new
  a.set(m_own(1))
  b = a.deep_dup
  a.get.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
end

def op13_own
  a = Rust::ManuallyDrop[m_own(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_own
  a = Rust::Bound::Included[m_own(1)]
  b = a.deep_dup
  c = a.deep_dup
  if (a in Rust::Bound::Included[x])
    (x.probe_poke; nil)
  end
  if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
    (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
  end
end

def op15_own
  a = Rust::ControlFlow::Break[m_own(1)]
  b = a.deep_dup
  if (a in Rust::ControlFlow::Break[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::ControlFlow::Break[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
  end
end

def op16_own
  a = Rust::Poll::Ready[m_own(1)]
  b = a.deep_dup
  if (a in Rust::Poll::Ready[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::Poll::Ready[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
  end
end

def op17_own
  a = Rust.range(m_own(1), m_own(2), true)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
end

def op18_own
  a = Rust.range(m_own(1), m_own(2), false)
  b = a.deep_dup
  a.start.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
end

def op19_own
  a = (m_own(1)..)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
end

def op20_own
  a = (nil...m_own(1))
  b = a.deep_dup
  a.end.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
end

def op21_own
  a = Std::Wrapping_OWN[m_own(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
end

def op22_own
  a = Rust::Reverse[m_own(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
end

def op23_own
  a = m_own(1)
  b = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
end

def op24_own
  a = [m_own(1), m_own(2)]
  b = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
end

def op25_own
  begin
    a = Rust::Rc.new(m_own(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [Rust.moved(c, c = nil).unwrap_or_clone])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_own
  begin
    a = Rust::Rc.new(m_own(1))
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_own
  begin
    a = Rust::Rc.new([m_own(1), m_own(2)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop_parts(b, [false])
    a = Rust.drop_parts(a, [false])
  end
end

def op28_own
  v = [m_own(1), m_own(2)]
  a = Rust::Cow::Borrowed[v]
  b = a.deep_dup
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v[0].probe_poke
  d.v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
end

def op29_own
  v = m_own(1)
  a = Rust::Cow::Borrowed[v]
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v.probe_poke
  d.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
end

def op30_own
  v = [m_own(1), m_own(2)]
  a = v.iter.cloned.to_a
  b = v.deep_dup
  c = v.slice_mut(nil..).deep_dup
  d = v.slice_mut(1..).deep_dup
  e = v.deep_dup
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
end

def op31_own
  v = Rust.repeat(m_own(1), 3)
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
end

def op32_own
  v = [m_own(1)]
  v.resize(3, m_own(2))
  v.fetch(1).probe_poke
  v.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
  v.resize(1, m_own(5))
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
end

def op33_own
  v = [m_own(1), m_own(2)]
  w = [m_own(3)]
  w.concat(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
  (tmp_1 = 1..; w.concat(w.slice_at(tmp_1).deep_dup))
  w.fetch(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
  (tmp_2 = 0..0; w.concat(w.slice_at(tmp_2).deep_dup))
  show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
end

def op34_own
  v = [m_own(1), m_own(2)]
  w = [m_own(3)]
  w.concat(v.iter.cloned.to_a)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
end

def op35_own
  w = [m_own(3), m_own(4), m_own(5)]
  Rust::Mem.staying(Rust::T::Own, :items, 1, w, m_own(7)) { |x0, x1| x0.fill_with(x1) }
  w.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
end

def op36_own
  v = [m_own(1), m_own(2)]
  w = [m_own(3), m_own(4), m_own(5)]
  w.slice_mut(1..).copy_from_slice(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
end

def op37_own
  v = [m_own(1), m_own(2)]
  w = [m_own(3), m_own(4), m_own(5)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
  w = []
  w.replace(v.deep_dup)
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
end

def op38_own
  v = Some[m_own(1)]
  w = Some[m_own(2)]
  Rust::Ref.new(-> { w }, ->(new) { w = new }).v = v.deep_dup
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
  u = None
  Rust::Ref.new(-> { u }, ->(new) { u = new }).v = v.deep_dup
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
end

def op39_own
  v = [m_own(1), m_own(2)]
  w = [m_own(2)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
end

def op40_own
  v = [m_own(1), m_own(2)]
  w = [m_own(2)]
  w.replace(v.deep_dup)
  v.pick(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
end

def op41_own
  v = [m_own(1), m_own(2)]
  w = [m_own(2)]
  w.replace(v.deep_dup)
  v.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
end

def op42_own
  v = Rust::BTreeMap.from([Tuple[1, m_own(1)], Tuple[2, m_own(2)]])
  w = Rust::BTreeMap.new
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
end

def op43_own
  v = [Tuple[1, m_own(1)]].to_h
  w = {}
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
end

def op44_own
  v = [m_own(1), m_own(2)]
  w = [m_own(3), m_own(4)]
  w.replace(v.deep_dup)
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
end

def op45_own
  v = Tuple[m_own(1), 7]
  w = Tuple[m_own(3), 8]
  w.replace(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
end

def op46_own
  v = Rust::RefCell.new(m_own(1))
  v.borrow.v.probe_poke
  w = begin
    w = Rust::RefCell.new(m_own(3))
    w.replace(v.deep_dup)
    w
  end
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
end

def op47_own
  begin
    v = Rust::Rc.new(m_own(1))
    w = Rust::Rc.new(m_own(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_own
  v = [m_own(1), m_own(2)]
  w = [m_own(3)]
  Rust.assign(w, v.slice_mut(nil..).deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
end

def op49_own
  v = [m_own(1), m_own(2)]
  w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
  w = [[m_own(1)], [m_own(2)]].flatten(1).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
end

def op50_own
  v = [m_own(1), m_own(2)]
  s = m_own(9)
  w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
  v[1].probe_poke
  s.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
  w = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
end

def op51_own
  v = Some[Rust::T::BoxOwn.pointer(m_own(1)).live]
  w = v.deep_dup
  x = v.iter.cloned.to_a
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
end

def op52_own
  v = [m_own(1), m_own(2)]
  w = Array.new(2) { |i| v.fetch(i).deep_dup }
  x_2 = v.map { |x| x.deep_dup }
  y = v.map(&(->(a1) { a1.deep_dup }))
  z = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  u = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  v[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
end

def op53_own
  begin
    v = [m_own(1), m_own(2)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    d = Rust.drop_parts(d, [false])
  end
end

def op54_own
  begin
    v = [m_own(1), m_own(2)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_own(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_1 = v.iter.rev.cloned).next
    tmp_1 = Rust.drop(tmp_1)
    d = v.iter.cloned.last
    e = (tmp_2 = v.iter.cloned).nth(1)
    tmp_2 = Rust.drop(tmp_2)
    f = (tmp_3 = v.iter.cloned.rev).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_own
  begin
    a = Rust::Iter.repeat(m_own(1)).take(2).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a = Rust::Iter.repeat_n(m_own(1), 3).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a)
    it_ = Rust::Iter.repeat_n(m_own(1), 3)
    it_.next
    j = it_.deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", Rust.moved(j, j = nil).to_a)
  ensure
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
  end
end

def op56_own
  a = Tuple[[m_own(1)], Some[[m_own(2)]]]
  b = a.deep_dup
  a[0].fetch(0).probe_poke
  a[1].unwrap[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
end

def op57_own
  a = [Tuple[1, [Tuple[m_own(1), 1]]]].to_h
  b = a.deep_dup
  a.fetch(1).fetch(0)[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
end

def op58_own
  a = [m_own(1), m_own(2), m_own(3)]
  w = []
  w.concat(a.iter.cloned.to_a)
  w.resize(5, m_own(8))
  a.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
end

def m_own(n)
  Own.make_(n)
end

def op0_box_plain
  a = m_box_plain(1)
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  e = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("plain", [a, b, c, d, e])
end

def op1_box_plain
  a = [m_box_plain(1), m_box_plain(2)]
  b = a.deep_dup
  c = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec", b.iter.chain(c.iter))
end

def op2_box_plain
  a = Some[m_box_plain(1)]
  b = a.deep_dup
  c = a.deep_dup
  d = a.deep_dup
  a.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
end

def op3_box_plain
  a = Ok[m_box_plain(1)]
  b = a.deep_dup
  c = Rust.dup_parts(a, [true, false]).map_err { |_| 0 }
  e = Err[m_box_plain(3)]
  f = e.deep_dup
  a.ok.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("result", b.iter.chain(c.iter))
  show_rc_cell_u32_array_rc_cell_u32_1("err", [f.err.unwrap])
end

def op4_box_plain
  a = [m_box_plain(1), m_box_plain(2)]
  b = a.deep_dup
  a[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("array", b)
end

def op5_box_plain
  a = Tuple[m_box_plain(1), 5, m_box_plain(2)]
  b = a.deep_dup
  a[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("tuple", [b[0], b[2]])
end

def op6_box_plain
  a = [m_box_plain(1), m_box_plain(2)]
  b = a.deep_dup
  a.pick(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", b)
end

def op7_box_plain
  a = [m_box_plain(1), m_box_plain(2)]
  b = a.deep_dup
  a.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("list", b)
end

def op8_box_plain
  a = Rust::BTreeMap.from([Tuple[1, m_box_plain(1)], Tuple[2, m_box_plain(2)]])
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("btree", b.values.iter)
end

def op9_box_plain
  a = [Tuple[1, m_box_plain(1)]].to_h
  b = a.deep_dup
  a.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("hash", b.values.iter)
end

def op10_box_plain
  a = Rust::RefCell.new(m_box_plain(1))
  b = a.deep_dup
  a.borrow.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("refcell", [b.borrow.v])
end

def op11_box_plain
  a = Rust::OnceCell.new(None)
  a.set_once(m_box_plain(1))
  b = a.deep_dup
  a.v.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncecell", b.v)
end

def op12_box_plain
  a = Rust::OnceLock.new
  a.set(m_box_plain(1))
  b = a.deep_dup
  a.get.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("oncelock", b.get)
end

def op13_box_plain
  a = Rust::ManuallyDrop[m_box_plain(1)]
  b = a.deep_dup
  a.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("manually", [b.v])
end

def op14_box_plain
  a = Rust::Bound::Included[m_box_plain(1)]
  b = a.deep_dup
  c = a.deep_dup
  if (a in Rust::Bound::Included[x])
    (x.probe_poke; nil)
  end
  if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
    (show_rc_cell_u32_array_rc_cell_u32_1("bound", [x, y]); nil)
  end
end

def op15_box_plain
  a = Rust::ControlFlow::Break[m_box_plain(1)]
  b = a.deep_dup
  if (a in Rust::ControlFlow::Break[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::ControlFlow::Break[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("flow", [x]); nil)
  end
end

def op16_box_plain
  a = Rust::Poll::Ready[m_box_plain(1)]
  b = a.deep_dup
  if (a in Rust::Poll::Ready[x])
    (x.probe_poke; nil)
  end
  if (b in Rust::Poll::Ready[x])
    (show_rc_cell_u32_array_rc_cell_u32_1("poll", [x]); nil)
  end
end

def op17_box_plain
  a = Rust.range(m_box_plain(1), m_box_plain(2), true)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("range", [b.begin, b.end])
end

def op18_box_plain
  a = Rust.range(m_box_plain(1), m_box_plain(2), false)
  b = a.deep_dup
  a.start.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeinc", [b.start, b.end])
end

def op19_box_plain
  a = (m_box_plain(1)..)
  b = a.deep_dup
  a.begin.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangefrom", [b.begin])
end

def op20_box_plain
  a = (nil...m_box_plain(1))
  b = a.deep_dup
  a.end.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("rangeto", [b.end])
end

def op21_box_plain
  a = Std::Wrapping_BOX_PLAIN[m_box_plain(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("wrapping", [b._0])
end

def op22_box_plain
  a = Rust::Reverse[m_box_plain(1)]
  b = a.deep_dup
  a._0.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("reverse", [b._0])
end

def op23_box_plain
  a = m_box_plain(1)
  b = a.deep_dup
  a.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("box", [b])
end

def op24_box_plain
  a = [m_box_plain(1), m_box_plain(2)]
  b = a.deep_dup
  a.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("boxslice", b.iter)
end

def op25_box_plain
  begin
    a = Rust::Rc.new(m_box_plain(1))
    b = a.deep_dup
    show_rc_cell_u32_array_rc_cell_u32_1("rc", [b.v])
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone2", [Rust.moved(c, c = nil).unwrap_or_clone])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_box_plain
  begin
    a = Rust::Rc.new(m_box_plain(1))
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone
    c.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("unwrap_or_clone", [c.v, d])
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_box_plain
  begin
    a = Rust::Rc.new([m_box_plain(1), m_box_plain(2)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new }))
    a.v.fetch(0).probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop_parts(b, [false])
    a = Rust.drop_parts(a, [false])
  end
end

def op28_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  a = Rust::Cow::Borrowed[v]
  b = a.deep_dup
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v[0].probe_poke
  d.v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
end

def op29_box_plain
  v = m_box_plain(1)
  a = Rust::Cow::Borrowed[v]
  c = a.deep_dup.into_owned
  d = a.deep_dup
  Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new }))
  e = d.deep_dup
  v.probe_poke
  d.v.probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("cow1", [a.v, c, d.v, e.v])
end

def op30_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  a = v.iter.cloned.to_a
  b = v.deep_dup
  c = v.slice_mut(nil..).deep_dup
  d = v.slice_mut(1..).deep_dup
  e = v.deep_dup
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
end

def op31_box_plain
  v = Rust.repeat(m_box_plain(1), 3)
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("vec!", v)
end

def op32_box_plain
  v = [m_box_plain(1)]
  v.resize(3, m_box_plain(2))
  v.fetch(1).probe_poke
  v.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize", v)
  v.resize(1, m_box_plain(5))
  show_rc_cell_u32_vecdeque_rc_cell_u32("resize down", v)
end

def op33_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(3)]
  w.concat(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend", w)
  (tmp_1 = 1..; w.concat(w.slice_at(tmp_1).deep_dup))
  w.fetch(1).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("within", w)
  (tmp_2 = 0..0; w.concat(w.slice_at(tmp_2).deep_dup))
  show_rc_cell_u32_vecdeque_rc_cell_u32("within2", w)
end

def op34_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(3)]
  w.concat(v.iter.cloned.to_a)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("extend cloned", w)
end

def op35_box_plain
  w = [m_box_plain(3), m_box_plain(4), m_box_plain(5)]
  w.fill_with(m_box_plain(7))
  w.fetch(2).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("fill", w)
end

def op36_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(3), m_box_plain(4), m_box_plain(5)]
  w.slice_mut(1..).copy_from_slice(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from_slice", w)
end

def op37_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(3), m_box_plain(4), m_box_plain(5)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
  w = []
  w.replace(v.deep_dup)
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from", w)
end

def op38_box_plain
  v = Some[m_box_plain(1)]
  w = Some[m_box_plain(2)]
  Rust::Ref.new(-> { w }, ->(new) { w = new }).v = v.deep_dup
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", w.iter)
  u = None
  Rust::Ref.new(-> { u }, ->(new) { u = new }).v = v.deep_dup
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from option", u.iter)
end

def op39_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(2)]
  w.replace(v.deep_dup)
  v.fetch(0).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from box slice", w.iter)
end

def op40_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(2)]
  w.replace(v.deep_dup)
  v.pick(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from deque", w)
end

def op41_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(2)]
  w.replace(v.deep_dup)
  v.first_opt.unwrap.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from list", w)
end

def op42_box_plain
  v = Rust::BTreeMap.from([Tuple[1, m_box_plain(1)], Tuple[2, m_box_plain(2)]])
  w = Rust::BTreeMap.new
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from map", w.values.iter)
end

def op43_box_plain
  v = [Tuple[1, m_box_plain(1)]].to_h
  w = {}
  w.replace(v.deep_dup)
  v.fetch(1).probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("clone_from hash", w.values.iter)
end

def op44_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(3), m_box_plain(4)]
  w.replace(v.deep_dup)
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_from array", w)
end

def op45_box_plain
  v = Tuple[m_box_plain(1), 7]
  w = Tuple[m_box_plain(3), 8]
  w.replace(v.deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from tuple", [w[0]])
end

def op46_box_plain
  v = Rust::RefCell.new(m_box_plain(1))
  v.borrow.v.probe_poke
  w = begin
    w = Rust::RefCell.new(m_box_plain(3))
    w.replace(v.deep_dup)
    w
  end
  show_rc_cell_u32_array_rc_cell_u32_1("clone_from refcell", [w.borrow.v])
end

def op47_box_plain
  begin
    v = Rust::Rc.new(m_box_plain(1))
    w = Rust::Rc.new(m_box_plain(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.probe_poke
    show_rc_cell_u32_array_rc_cell_u32_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [m_box_plain(3)]
  Rust.assign(w, v.slice_mut(nil..).deep_dup)
  v[0].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("clone_into", w)
end

def op49_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = [v.slice_mut(nil..), v.slice_mut(1..)].flatten(1).deep_dup
  v[1].probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
  w = [[m_box_plain(1)], [m_box_plain(2)]].flatten(1).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("concat", w)
end

def op50_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  s = m_box_plain(9)
  w = [v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]).deep_dup
  v[1].probe_poke
  s.probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
  w = [v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)).deep_dup
  show_rc_cell_u32_vecdeque_rc_cell_u32("join", w)
end

def op51_box_plain
  v = Some[Rust::T::BoxBoxPlain.pointer(m_box_plain(1)).live]
  w = v.deep_dup
  x = v.iter.cloned.to_a
  v.unwrap.probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("opt cloned", w.iter.chain(x.iter))
end

def op52_box_plain
  v = [m_box_plain(1), m_box_plain(2)]
  w = Array.new(2) { |i| v.fetch(i).deep_dup }
  x_2 = v.map { |x| x.deep_dup }
  y = v.map(&(->(a1) { a1.deep_dup }))
  z = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  u = v.iter.map(&(->(a1) { a1.deep_dup })).to_a
  v[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
end

def op53_box_plain
  begin
    v = [m_box_plain(1), m_box_plain(2)]
    a = v.slice_mut(nil..).deep_dup
    b = v.slice_mut(nil..).deep_dup
    c = v.slice_mut(nil..).deep_dup
    d = Rust::Rc.new(v.slice_mut(nil..).deep_dup)
    e = v.deep_dup
    f = v.deep_dup
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    d = Rust.drop_parts(d, [false])
  end
end

def op54_box_plain
  begin
    v = [m_box_plain(1), m_box_plain(2)]
    a = v.first_opt.deep_dup.unwrap_or_else { m_box_plain(3) }
    b = v.last_opt.map { |x| x.deep_dup }
    c = (tmp_1 = v.iter.rev.cloned).next
    tmp_1 = Rust.drop(tmp_1)
    d = v.iter.cloned.last
    e = (tmp_2 = v.iter.cloned).nth(1)
    tmp_2 = Rust.drop(tmp_2)
    f = (tmp_3 = v.iter.cloned.rev).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    v[0].probe_poke
    show_rc_cell_u32_iter_rc_cell_u32_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_box_plain
  begin
    a = Rust::Iter.repeat(m_box_plain(1)).take(2).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat", a)
    a = Rust::Iter.repeat_n(m_box_plain(1), 3).to_a
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n", a)
    it_ = Rust::Iter.repeat_n(m_box_plain(1), 3)
    it_.next
    j = it_.deep_dup
    show_rc_cell_u32_vecdeque_rc_cell_u32("repeat_n rest", Rust.moved(j, j = nil).to_a)
  ensure
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
  end
end

def op56_box_plain
  a = Tuple[[m_box_plain(1)], Some[[m_box_plain(2)]]]
  b = a.deep_dup
  a[0].fetch(0).probe_poke
  a[1].unwrap[0].probe_poke
  show_rc_cell_u32_iter_rc_cell_u32_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
end

def op57_box_plain
  a = [Tuple[1, [Tuple[m_box_plain(1), 1]]]].to_h
  b = a.deep_dup
  a.fetch(1).fetch(0)[0].probe_poke
  show_rc_cell_u32_array_rc_cell_u32_1("nested2", [b.fetch(1).fetch(0)[0]])
end

def op58_box_plain
  a = [m_box_plain(1), m_box_plain(2), m_box_plain(3)]
  w = []
  w.concat(a.iter.cloned.to_a)
  w.resize(5, m_box_plain(8))
  a.fetch(0).probe_poke
  show_rc_cell_u32_vecdeque_rc_cell_u32("deque", w)
end

def m_box_plain(n)
  Plain.make_(n)
end

def op0_box_dyn_shape
  begin
    a = m_box_dyn_shape(1)
    b = a.clone__on_dyn_shape_on_box
    c = a.clone__on_dyn_shape_on_box
    d = a.clone__on_dyn_shape_on_box
    e = a.clone__on_dyn_shape_on_box
    a.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("plain", [a, b, c, d, e])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op1_box_dyn_shape
  begin
    a = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    c = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("vec", b.iter.chain(c.iter))
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op2_box_dyn_shape
  begin
    a = Some[m_box_dyn_shape(1)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    c = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    d = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("option", b.iter.chain(c.iter).chain(d.iter))
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op3_box_dyn_shape
  begin
    a = Ok[m_box_dyn_shape(1)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, :clone__on_dyn_shape_on_box])
    c = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, false]).map_err { |_| 0 }
    e = Err[m_box_dyn_shape(3)]
    f = Rust.dup_parts(e, [true, :clone__on_dyn_shape_on_box])
    a.ok.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("result", b.iter.chain(c.iter))
    show_box_dyn_shape_array_box_dyn_shape_1("err", [f.err.unwrap])
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op4_box_dyn_shape
  begin
    a = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    a[1].poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("array", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op5_box_dyn_shape
  begin
    a = Tuple[(tmp_1 = m_box_dyn_shape(1)), 5, Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true, :clone__on_dyn_shape_on_box])
    a[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("tuple", [b[0], b[2]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op6_box_dyn_shape
  begin
    a = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.pick(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("deque", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op7_box_dyn_shape
  begin
    a = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.first_opt.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("list", b)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op8_box_dyn_shape
  begin
    a = [(tmp_1 = Tuple[1, m_box_dyn_shape(1)]), Rust.moved(Tuple[2, m_box_dyn_shape(2)], tmp_1 = nil)].iter.owning.to_btree_map
    b = Rust.dup_parts(a, [true, :clone__on_dyn_shape_on_box])
    a.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("btree", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op9_box_dyn_shape
  begin
    a = [Tuple[1, m_box_dyn_shape(1)]].iter.owning.to_h
    b = Rust.dup_parts(a, [true, :clone__on_dyn_shape_on_box])
    a.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("hash", b.values.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op10_box_dyn_shape
  begin
    a = Rust::RefCell.new(m_box_dyn_shape(1))
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.borrow.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("refcell", [b.borrow.v])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op11_box_dyn_shape
  begin
    a = Rust::OnceCell.new(None)
    Rust.drop(a.set_once(m_box_dyn_shape(1)))
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.v.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("oncecell", b.v)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op12_box_dyn_shape
  begin
    a = Rust::OnceLock.new
    Rust.drop(a.set(m_box_dyn_shape(1)))
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.get.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("oncelock", b.get)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op13_box_dyn_shape
  a = Rust::ManuallyDrop[m_box_dyn_shape(1)]
  b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
  a.v.poke_on_dyn_shape_on_box
  show_box_dyn_shape_array_box_dyn_shape_1("manually", [b.v])
end

def op14_box_dyn_shape
  begin
    a = Rust::Bound::Included[m_box_dyn_shape(1)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    c = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    if (a in Rust::Bound::Included[x])
      (x.poke_on_dyn_shape_on_box; nil)
    end
    if (Tuple[b, c] in [Rust::Bound::Included[x], Rust::Bound::Included[y]])
      (show_box_dyn_shape_array_box_dyn_shape_1("bound", [x, y]); nil)
    end
  ensure
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op15_box_dyn_shape
  begin
    a = Rust::ControlFlow::Break[m_box_dyn_shape(1)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, :clone__on_dyn_shape_on_box])
    if (a in Rust::ControlFlow::Break[x])
      (x.poke_on_dyn_shape_on_box; nil)
    end
    if (b in Rust::ControlFlow::Break[x])
      (show_box_dyn_shape_array_box_dyn_shape_1("flow", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op16_box_dyn_shape
  begin
    a = Rust::Poll::Ready[m_box_dyn_shape(1)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    if (a in Rust::Poll::Ready[x])
      (x.poke_on_dyn_shape_on_box; nil)
    end
    if (b in Rust::Poll::Ready[x])
      (show_box_dyn_shape_array_box_dyn_shape_1("poll", [x]); nil)
    end
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op17_box_dyn_shape
  begin
    a = Rust::Span.new((tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil), true)
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.begin.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("range", [b.begin, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op18_box_dyn_shape
  begin
    a = Rust::Span.new((tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil), false)
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.start.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("rangeinc", [b.start, b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op19_box_dyn_shape
  begin
    a = Rust::Span.new(m_box_dyn_shape(1), nil, true)
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.begin.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("rangefrom", [b.begin])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op20_box_dyn_shape
  begin
    a = Rust::Span.new(nil, m_box_dyn_shape(1), true)
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a.end.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("rangeto", [b.end])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op21_box_dyn_shape
  begin
    a = Std::Wrapping_BOX_DYN_SHAPE[m_box_dyn_shape(1)]
    b = a.deep_dup
    a._0.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("wrapping", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op22_box_dyn_shape
  begin
    a = Rust::Reverse[m_box_dyn_shape(1)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    a._0.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("reverse", [b._0])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op23_box_dyn_shape
  begin
    a = m_box_dyn_shape(1)
    b = a.clone__on_dyn_shape_on_box
    a.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("box", [b])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op24_box_dyn_shape
  begin
    a = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    b = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box, true])
    a.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("boxslice", b.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op25_box_dyn_shape
  begin
    a = Rust::Rc.new(m_box_dyn_shape(1))
    b = a.deep_dup
    show_box_dyn_shape_array_box_dyn_shape_1("rc", [b.v])
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| x.clone__on_dyn_shape_on_box }
    a.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone { |x| x.clone__on_dyn_shape_on_box }
    c.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("unwrap_or_clone", [c.v, d])
    show_box_dyn_shape_array_box_dyn_shape_1("unwrap_or_clone2", [(tmp_1 = Rust.moved(c, c = nil).unwrap_or_clone { |x| x.clone__on_dyn_shape_on_box })])
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op26_box_dyn_shape
  begin
    a = Rust::Rc.new(m_box_dyn_shape(1))
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| x.clone__on_dyn_shape_on_box }
    a.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("make_mut", [a.v, b.v])
    c = b.deep_dup
    d = Rust.moved(b, b = nil).unwrap_or_clone { |x| x.clone__on_dyn_shape_on_box }
    c.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("unwrap_or_clone", [c.v, d])
  ensure
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op27_box_dyn_shape
  begin
    a = Rust::Rc.new([(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)])
    b = a.deep_dup
    Rust::Rc.make_mut(Rust::Ref.new(-> { b }, ->(new) { b = new })) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    a.v.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("make_mut slice", b.v.iter)
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op28_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    a = Rust::Cow::Borrowed[v]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    c = Rust::Cow.into_owned(Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    d = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box, true]])
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new })) { |x| Rust.dup_parts(x, [:clone__on_dyn_shape_on_box, true]) }
    e = Rust.dup_parts(d, [[:clone__on_dyn_shape_on_box, true]])
    v[0].poke_on_dyn_shape_on_box
    d.v.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("cow", b.v.iter.chain(c.iter).chain(d.v.iter).chain(e.v.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op29_box_dyn_shape
  begin
    v = m_box_dyn_shape(1)
    a = Rust::Cow::Borrowed[v]
    c = Rust::Cow.into_owned(Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])) { |x| x.clone__on_dyn_shape_on_box }
    d = Rust.dup_parts(a, [:clone__on_dyn_shape_on_box])
    Rust::Cow.to_mut(Rust::Ref.new(-> { d }, ->(new) { d = new })) { |x| x.clone__on_dyn_shape_on_box }
    e = Rust.dup_parts(d, [:clone__on_dyn_shape_on_box])
    v.poke_on_dyn_shape_on_box
    d.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("cow1", [a.v, c, d.v, e.v])
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    a = Rust.drop(a)
    v = Rust.drop(v)
  end
end

def op30_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    a = v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.to_a
    b = Rust.dup_parts(v, [:clone__on_dyn_shape_on_box])
    c = Rust.dup_parts(v.slice_mut(nil..), [:clone__on_dyn_shape_on_box])
    d = Rust.dup_parts(v.slice_mut(1..), [:clone__on_dyn_shape_on_box])
    e = Rust.dup_parts(v, [:clone__on_dyn_shape_on_box, true])
    v.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("vec1", a.iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter))
  ensure
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op31_box_dyn_shape
  begin
    v = Rust.repeat(m_box_dyn_shape(1), 3, true) { |x| x.clone__on_dyn_shape_on_box }
    show_box_dyn_shape_vecdeque_box_dyn_shape("vec!", v)
    v.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("vec!", v)
  ensure
    v = Rust.drop(v)
  end
end

def op32_box_dyn_shape
  begin
    v = [m_box_dyn_shape(1)]
    v.tidy.resize(3, m_box_dyn_shape(2)) { |x| x.clone__on_dyn_shape_on_box }
    v.fetch(1).poke_on_dyn_shape_on_box
    v.fetch(2).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("resize", v)
    v.tidy.resize(1, m_box_dyn_shape(5)) { |x| x.clone__on_dyn_shape_on_box }
    show_box_dyn_shape_vecdeque_box_dyn_shape("resize down", v)
  ensure
    v = Rust.drop(v)
  end
end

def op33_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_box_dyn_shape(3)]
    w.concat(Rust.dup_parts(v, [:clone__on_dyn_shape_on_box]))
    v.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("extend", w)
    (tmp_2 = 1..; w.concat(Rust.dup_parts(w.slice_at(tmp_2), [:clone__on_dyn_shape_on_box])))
    w.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("within", w)
    (tmp_3 = 0..0; w.concat(Rust.dup_parts(w.slice_at(tmp_3), [:clone__on_dyn_shape_on_box])))
    show_box_dyn_shape_vecdeque_box_dyn_shape("within2", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op34_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_box_dyn_shape(3)]
    w.concat(v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.to_a)
    v.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("extend cloned", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op35_box_dyn_shape
  begin
    w = [(tmp_1 = m_box_dyn_shape(3)), (tmp_2 = m_box_dyn_shape(4)), Rust.moved(m_box_dyn_shape(5), tmp_1 = tmp_2 = nil)]
    w.tidy.fill_with(m_box_dyn_shape(7)) { |x| x.clone__on_dyn_shape_on_box }
    w.fetch(2).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("fill", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op36_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [(tmp_2 = m_box_dyn_shape(3)), (tmp_3 = m_box_dyn_shape(4)), Rust.moved(m_box_dyn_shape(5), tmp_2 = tmp_3 = nil)]
    w.slice_mut(1..).tidy.clone_from_slice(v) { |x| x.clone__on_dyn_shape_on_box }
    v[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_from_slice", w)
  ensure
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op37_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [(tmp_2 = m_box_dyn_shape(3)), (tmp_3 = m_box_dyn_shape(4)), Rust.moved(m_box_dyn_shape(5), tmp_2 = tmp_3 = nil)]
    w.tidy.clone_from(v) { |x| x.clone__on_dyn_shape_on_box }
    v.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_from", w)
    w_2 = []
    w_2.tidy.clone_from(v) { |x| x.clone__on_dyn_shape_on_box }
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_from", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op38_box_dyn_shape
  begin
    v = Some[m_box_dyn_shape(1)]
    w = Some[m_box_dyn_shape(2)]
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), Rust.dup_parts(v, [:clone__on_dyn_shape_on_box]))
    v.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("clone_from option", w.iter)
    u = None
    Rust.reset(Rust::Ref.new(-> { u }, ->(new) { u = new }), Rust.dup_parts(v, [:clone__on_dyn_shape_on_box]))
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("clone_from option", u.iter)
  ensure
    u = Rust.drop(u)
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op39_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_box_dyn_shape(2)]
    w.tidy.clone_from(v) { |x| x.clone__on_dyn_shape_on_box }
    v.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("clone_from box slice", w.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op40_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_box_dyn_shape(2)]
    w.tidy.clone_from_deque(v) { |x| x.clone__on_dyn_shape_on_box }
    v.pick(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_from deque", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op41_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_box_dyn_shape(2)]
    Rust.overwrite(w, Rust.dup_parts(v, [:clone__on_dyn_shape_on_box]))
    v.first_opt.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_from list", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op42_box_dyn_shape
  begin
    v = [(tmp_1 = Tuple[1, m_box_dyn_shape(1)]), Rust.moved(Tuple[2, m_box_dyn_shape(2)], tmp_1 = nil)].iter.owning.to_btree_map
    w = Rust::BTreeMap.new
    w.tidy(false, true).clone_from(v) { |x| Rust.dup_parts(x, [true, :clone__on_dyn_shape_on_box]) }
    v.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("clone_from map", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op43_box_dyn_shape
  begin
    v = [Tuple[1, m_box_dyn_shape(1)]].iter.owning.to_h
    w = {}
    w.tidy(false, true).clone_from(v) { |x| Rust.dup_parts(x, [true, :clone__on_dyn_shape_on_box]) }
    v.fetch(1).poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("clone_from hash", w.values.iter)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op44_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [(tmp_2 = m_box_dyn_shape(3)), Rust.moved(m_box_dyn_shape(4), tmp_2 = nil)]
    w.tidy(true, false).clone_from(v) { |x| x.clone__on_dyn_shape_on_box }
    v[1].poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_from array", w)
  ensure
    w = Rust.drop(w)
    tmp_2 = Rust.drop(tmp_2)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op45_box_dyn_shape
  begin
    v = Tuple[m_box_dyn_shape(1), 7]
    w = Tuple[m_box_dyn_shape(3), 8]
    Rust.overwrite(w, Rust.dup_parts(v, [:clone__on_dyn_shape_on_box, true]))
    v[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("clone_from tuple", [w[0]])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op46_box_dyn_shape
  begin
    v = Rust::RefCell.new(m_box_dyn_shape(1))
    v.borrow.v.poke_on_dyn_shape_on_box
    w = begin
      w = Rust::RefCell.new(m_box_dyn_shape(3))
      Rust.overwrite(w, Rust.dup_parts(v, [:clone__on_dyn_shape_on_box]))
      Rust.moved(w, w = nil)
    ensure
      w = Rust.drop(w)
    end
    show_box_dyn_shape_array_box_dyn_shape_1("clone_from refcell", [w.borrow.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op47_box_dyn_shape
  begin
    v = Rust::Rc.new(m_box_dyn_shape(1))
    w = Rust::Rc.new(m_box_dyn_shape(3))
    Rust.reset(Rust::Ref.new(-> { w }, ->(new) { w = new }), v.deep_dup)
    v.v.poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("clone_from rc", [w.v])
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
  end
end

def op48_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = [m_box_dyn_shape(3)]
    Rust.assign(w, Rust.dup_parts(v.slice_mut(nil..), [:clone__on_dyn_shape_on_box, true]))
    v[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("clone_into", w)
  ensure
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op49_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(1..)].flatten(1), [:clone__on_dyn_shape_on_box])
    v[1].poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("concat", w)
    w_2 = Rust.dup_parts((tmp_3 = [(tmp_2 = [m_box_dyn_shape(1)]), Rust.moved([m_box_dyn_shape(2)], tmp_2 = nil)]).flatten(1), [:clone__on_dyn_shape_on_box])
    tmp_3 = Rust.drop(tmp_3)
    show_box_dyn_shape_vecdeque_box_dyn_shape("concat", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    tmp_3 = Rust.drop(tmp_3)
    tmp_2 = Rust.drop(tmp_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op50_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    s = m_box_dyn_shape(9)
    w = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(1..)].join_slices([s]), [:clone__on_dyn_shape_on_box])
    v[1].poke_on_dyn_shape_on_box
    s.poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("join", w)
    w_2 = Rust.dup_parts([v.slice_mut(nil..), v.slice_mut(nil..)].join_slices(v.slice_mut(nil..)), [:clone__on_dyn_shape_on_box])
    show_box_dyn_shape_vecdeque_box_dyn_shape("join", w_2)
  ensure
    w_2 = Rust.drop(w_2)
    w = Rust.drop(w)
    s = Rust.drop(s)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op51_box_dyn_shape
  begin
    v = Some[Rust::T::BoxBoxDynShape.pointer(m_box_dyn_shape(1)).live]
    w = Rust.dup_parts(v, [:clone__on_dyn_shape_on_box])
    x = v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.to_a
    v.unwrap.poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("opt cloned", w.iter.chain(x.iter))
  ensure
    x = Rust.drop(x)
    w = Rust.drop(w)
  end
end

def op52_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    w = (0...2).iter.map { |i| v.fetch(i).clone__on_dyn_shape_on_box }.owning.to_a
    x_2 = v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.to_a
    y = v.iter.map(&(->(a1) { a1.clone__on_dyn_shape_on_box })).owning.to_a
    z = v.iter.map(&(->(a1) { a1.clone__on_dyn_shape_on_box })).owning.to_a
    u = v.iter.map(&(->(a1) { a1.clone__on_dyn_shape_on_box })).owning.to_a
    v[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("arr", w.iter.chain(x_2.iter).chain(y.iter).chain(z.iter).chain(u.iter))
  ensure
    u = Rust.drop(u)
    z = Rust.drop(z)
    y = Rust.drop(y)
    x_2 = Rust.drop(x_2)
    w = Rust.drop(w)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op53_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    a = Rust.dup_parts(v.slice_mut(nil..), [:clone__on_dyn_shape_on_box, true])
    b = Rust.dup_parts(v.slice_mut(nil..), [:clone__on_dyn_shape_on_box, true])
    c = Rust.dup_parts(v.slice_mut(nil..), [:clone__on_dyn_shape_on_box, true])
    d = Rust::Rc.new(Rust.dup_parts(v.slice_mut(nil..), [:clone__on_dyn_shape_on_box, true]))
    e = Rust.dup_parts(v, [:clone__on_dyn_shape_on_box, true])
    f = Rust.dup_parts(v, [:clone__on_dyn_shape_on_box, true])
    v[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("from slice", a.iter.chain(b.iter).chain(c.iter).chain(d.v.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    e = Rust.drop(e)
    d = Rust.drop(d)
    c = Rust.drop(c)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op54_box_dyn_shape
  begin
    v = [(tmp_1 = m_box_dyn_shape(1)), Rust.moved(m_box_dyn_shape(2), tmp_1 = nil)]
    a = Rust.dup_parts(v.first_opt, [:clone__on_dyn_shape_on_box]).unwrap_or_else { m_box_dyn_shape(3) }
    b = v.last_opt.map { |x| x.clone__on_dyn_shape_on_box }
    c = (tmp_2 = v.iter.rev.map { |x| x.clone__on_dyn_shape_on_box }.owning).next
    tmp_2 = Rust.drop(tmp_2)
    d = v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.last
    e = (tmp_3 = v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning).nth(1)
    tmp_3 = Rust.drop(tmp_3)
    f = (tmp_4 = v.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.rev.owning).nth(1)
    tmp_4 = Rust.drop(tmp_4)
    v[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("few", [a].iter.chain(b.iter).chain(c.iter).chain(d.iter).chain(e.iter).chain(f.iter))
  ensure
    f = Rust.drop(f)
    tmp_4 = Rust.drop(tmp_4)
    e = Rust.drop(e)
    tmp_3 = Rust.drop(tmp_3)
    d = Rust.drop(d)
    c = Rust.drop(c)
    tmp_2 = Rust.drop(tmp_2)
    b = Rust.drop(b)
    a = Rust.drop(a)
    v = Rust.drop(v)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op55_box_dyn_shape
  begin
    a = Rust::Iter.repeat(m_box_dyn_shape(1)) { |x| x.clone__on_dyn_shape_on_box }.owning.take(2).owning.to_a
    show_box_dyn_shape_vecdeque_box_dyn_shape("repeat", a)
    a_2 = Rust::Iter.repeat_n(m_box_dyn_shape(1), 3) { |x| x.clone__on_dyn_shape_on_box }.owning.to_a
    show_box_dyn_shape_vecdeque_box_dyn_shape("repeat_n", a_2)
    it_ = Rust::Iter.repeat_n(m_box_dyn_shape(1), 3) { |x| x.clone__on_dyn_shape_on_box }.owning
    Rust.drop(it_.next)
    j = it_.deep_dup.owning
    show_box_dyn_shape_vecdeque_box_dyn_shape("repeat_n rest", (tmp_1 = Rust.moved(j, j = nil).to_a))
    tmp_1 = Rust.drop(tmp_1)
  ensure
    tmp_1 = Rust.drop(tmp_1)
    j = Rust.drop(j)
    it_ = Rust.drop(it_)
    a_2 = Rust.drop(a_2)
    a = Rust.drop(a)
  end
end

def op56_box_dyn_shape
  begin
    a = Tuple[(tmp_1 = [m_box_dyn_shape(1)]), Rust.moved(Some[[m_box_dyn_shape(2)]], tmp_1 = nil)]
    b = Rust.dup_parts(a, [[:clone__on_dyn_shape_on_box], [[:clone__on_dyn_shape_on_box, true]]])
    a[0].fetch(0).poke_on_dyn_shape_on_box
    a[1].unwrap[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_iter_box_dyn_shape_borrowed("nested", b[0].iter.chain(b[1].unwrap.iter))
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def op57_box_dyn_shape
  begin
    a = [Tuple[1, [Tuple[m_box_dyn_shape(1), 1]]]].iter.owning.to_h
    b = Rust.dup_parts(a, [true, [[:clone__on_dyn_shape_on_box, true]]])
    a.fetch(1).fetch(0)[0].poke_on_dyn_shape_on_box
    show_box_dyn_shape_array_box_dyn_shape_1("nested2", [b.fetch(1).fetch(0)[0]])
  ensure
    b = Rust.drop(b)
    a = Rust.drop(a)
  end
end

def op58_box_dyn_shape
  begin
    a = [(tmp_1 = m_box_dyn_shape(1)), (tmp_2 = m_box_dyn_shape(2)), Rust.moved(m_box_dyn_shape(3), tmp_1 = tmp_2 = nil)]
    w = []
    w.concat(a.iter.map { |x| x.clone__on_dyn_shape_on_box }.owning.to_a)
    w.tidy.resize(5, m_box_dyn_shape(8)) { |x| x.clone__on_dyn_shape_on_box }
    a.fetch(0).poke_on_dyn_shape_on_box
    show_box_dyn_shape_vecdeque_box_dyn_shape("deque", w)
  ensure
    w = Rust.drop(w)
    a = Rust.drop(a)
    tmp_2 = Rust.drop(tmp_2)
    tmp_1 = Rust.drop(tmp_1)
  end
end

def m_box_dyn_shape(n)
  Object.make_on_dyn_shape_on_box(n)
end

def show_box_dyn_shape_vecdeque_box_dyn_shape(what, it_)
  print "#{what}: #{it_.iter.map { |x| Rust.display(x.n_on_dyn_shape_on_box) }.to_a.join(" ")}\n"
end

def show_box_dyn_shape_array_box_dyn_shape_1(what, it_)
  print "#{what}: #{Rust.dup_parts(it_, [false, true]).iter.map { |x| Rust.display(x.n_on_dyn_shape_on_box) }.to_a.join(" ")}\n"
end

def show_box_dyn_shape_iter_box_dyn_shape_borrowed(what, it_)
  print "#{what}: #{it_.map { |x| Rust.display(x.n_on_dyn_shape_on_box) }.to_a.join(" ")}\n"
end

module Rust::T
  BoxCellU32 = box("Box<Cell<u32>>") { Rust::T::CellU32 }
  CellU32 = wrap("Cell<u32>", Rust::T::U32, Rust::Cell)
  Circle = struct("Circle", 4, 4, Circle, [0, Rust::T::CellU32, :_0])
  BEHIND["Circle"] = Circle
  BoxRcCellU32 = box("Box<Rc<Cell<u32>>>", cell: true) { Rust::T::RcCellU32 }
  RcCellU32 = rc("Rc<Cell<u32>>") { Rust::T::CellU32 }
  BoxGenRefCellU32 = box("Box<Gen<&Cell<u32>>>", cell: true) { Rust::T::GenRefCellU32 }
  RefCellU32 = ref("&Cell<u32>") { Rust::T::CellU32 }
  GenRefCellU32 = enum("Gen<&Cell<u32>>", 8, 8, [0, 8], [nil, Gen_REF_CELL_U32::One, [0, Rust::T::RefCellU32, :_0]], [0, Gen_REF_CELL_U32::Two])
  BoxRefCellU32 = box("Box<&Cell<u32>>", cell: true) { Rust::T::RefCellU32 }
  BoxBoxDynShapeU8 = box("Box<(Box<dyn Shape>, u8)>") { Rust::T::BoxDynShapeU8 }
  BoxDynShape = box("Box<dyn Shape>", 16) { Rust::T::DynShape }
  BoxDynShapeU8 = tuple("(Box<dyn Shape>, u8)", 24, 8, [0, Rust::T::BoxDynShape], [16, Rust::T::U8])
  DynShape = dyn("dyn Shape")
  BoxGenBoxDynShape = box("Box<Gen<Box<dyn Shape>>>", cell: true) { Rust::T::GenBoxDynShape }
  GenBoxDynShape = enum("Gen<Box<dyn Shape>>", 16, 8, [0, 8], [nil, Gen_BOX_DYN_SHAPE::One, [0, Rust::T::BoxDynShape, :_0]], [0, Gen_BOX_DYN_SHAPE::Two])
  BoxDerived = box("Box<Derived>") { Rust::T::Derived }
  Derived = struct("Derived", 24, 8, Derived, [0, Rust::T::BoxDynShape, :x], [16, Rust::T::U8, :y])
  BoxPick = box("Box<Pick>", cell: true) { Rust::T::Pick }
  Pick = enum("Pick", 8, 4, [0, 4], [0, Pick::A, [4, Rust::T::CellU32, :_0]], [1, Pick::B])
  BoxOwn = box("Box<Own>") { Rust::T::Own }
  Own = struct("Own", 4, 4, Own, [0, Rust::T::CellU32, :_0])
  BoxBoxPlain = box("Box<Box<Plain>>") { Rust::T::BoxPlain }
  BoxPlain = box("Box<Plain>") { Rust::T::Plain }
  Plain = struct("Plain", 4, 4, Plain, [0, Rust::T::CellU32, :_0])
  BoxBoxDynShape = box("Box<Box<dyn Shape>>") { Rust::T::BoxDynShape }
end

Rust.places 9065, ["", "tests/clones_all_around.rs", "<alloc/src/vec/mod.rs", "<core/src/ops/function.rs"], ";;;;;;;;;;;;;;;;;;;;;kBAAA^;;;;;;;;;;;;;;kBAAA^;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;aCqBKA:;;;;UAGKC:;qCACyB,oBAAmC+;;;gBAEKE:;QACgB,kBAAoB+;;;;;;;;;cAYKG:;;oBAEwB,oBAAkC+;;;mBA0DKI:;oBACwB,;;;aAEKK:;;;;gBAGKM:;QACgB,kBAAoB+;;;;;;;;;cA3DKO:;;kBAEa,oBAAuB+;;;mBA6DKQ:;kBACa,;;;aAEKS:;;;;gBAGKU:;QACgB,kBAAoB+;;;;;;;;;mBAoBKW:;;;;aAGKY:;oCACS+SAAS-;;;gBAEKa:;;;;;;;;;;;;;;;;;;;cApFKc:;;;;;wBAIyB,kBAAmC+;;;;;mBA0DKe:;sBACiB,;;;aAEKgB:;;;;;;;;;gBAMKiB:;;;QAEe,gBAAmB+;;;;;;;;;;;;;gBAyBKkB:;;;;;;;aANKmB:;;;;;;;;;;;;;;;;mBAHKoB:;;;;;;gBASKkB:;;;;;;;aANKmB:;;;;;;;;;;;;;;;;;;;;;;;mBAHKoB:;;;;;;;;gCArHKqB:;;;;;sCAyDKsB:;qCACyB,;;;2BAEKuB:;;;;8BAGKwB:;;;;;;;;gBA4EKyB:;;;;aAHK0B:;;;;mBAHK2B:;;;;;;;;mBAWK4B:;uBACS,mBAA4B,;;;aAEK6B:;;;;gBAGK8B:;SACc,mBAAkB+;;;;;;;mBAIK_B:;YACS,eAAiB,;;;aAEKgC:;;;;gBAGKiC:;WACc,qBAAkB+;;;;QAopBCkC:;;;;;;;;;;;;;;;;;;;;;;;qBAxHCmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;iBAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;WAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;YAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;eAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;yBAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;wBAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;gBAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;oBAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;mBAACmC:;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;;mBA9gBCoC:;;;SAGe,;SACa,;SACa,;SACa,;;;;;;;;;;;;mBAICqC:;;;SAGe,;SACa,;IACM,;;;;;;;;;;mBAGCsC:;;;SAGe,;SACa,;SACwB,;IACgB,;;;;;;;;;;mBAGCuC:;;;SAGe,;YACwB,sCD.OAwC|;;SCiPe,;IACqB,;;iDAE6B,KAAmC,;;;;;;;;;;mBAECyC:;;;SAGe,;IACK,;;;;;;;;;mBAGC0C:;;;SAGe,;;;;;;;;;;mBAIC2C:;;yCAE4C,;SACe,;IACM,;;;;;;;;;mBAGC4C:;;yCAE8C,;SACe,;IACe,CAAO,UAAe,;;;;;;;;;mBAGC6C:;;uBAE0D,;SACe,;IACM,;;;;;;;;;mBAGC8C:;;cAE8C,;SACe,;IACM,;;;;;;;;oBAGC_C:;;qBAEa,;SACe,;IACO,;qDAC0B,;;;;;;;oBAECgD:;;sBAEa,;eACe,;SACe,;IACa,;;;;;;;;oBAGCiD:;;sBAEa,;cACe,;SACe,;IACa,;;;;;;;;oBAGCkD:;wBAEa,;OACe,;;;;;oBAICmD:;;;SAGe,;SACwB,;;;;;;;;;;;;;;oBAQCoD:;;;SAGe,;;;;;;;;;;;;;oBAQCqD:;;;SAGe,;;;;;;;;;;;;;oBAQCsD:;;;SAGe,;;;;;;;;;;oBAICuD:;;;SAGe,;KACO,;uDACyB,SAAoC,;;;;;;;;oBAECwD:;;;SAGe,;;;;;;;;;oBAICyD:;;;SAGe,;;;;;;;;;oBAIC0D:;;;SAGe,;;;;;;;;;oBAIC2D:;;;SAGe,;;;;;;;;;oBAIC4D:;;;SAGe,;;;;;;;;;oBAIC6D:;;yCAE6C,;SACe,;IACK,;;;;;;;;;oBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;uEAGgC,;;;;;;;;;;;oBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;;oBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;;oBAGCiE:;;;;SAIe,;SACe,SAAuB,;SACmB,;aACO,;SACe,;IACK,;IACM,;;;;;;;;;;;;;oBAGCkE:;;;;SAIe,SAAuB,;SACmB,;aACO,;SACe,;;;;;;;;;;;;;oBAKCmE:;;;QAG8B,oBAAuC,;SACe,;QACc,kBAAmB,;QACc,gBAAoB,;SAC0B,;IACM,;;;;;;;;;;;;;oBAGCoE:;;;;IAIM,;;;;;;;oBAGCqE:;;;IAGO,;IACM,;IACM,;;IAEO,;;;;;;;oBAGCsE:;;;;IAIO,;IACM,;;ICkoGqB,;ID.nGM,;;IC_nGqB,;;;;;;;;;oBD1nGCuE:;;;;aAIuB,;IACM,;;;;;;;;;oBAGCwE:;;;UAGO,;IACM,;;;;;;;;;oBAGCyE:;;;;IAIM,gBAAY,;IACK,;;;;;;;;;;;oBAGC0E:;;;;IAIO,;IACM,;;;IAGO,;;;;;;;;;;;;oBAGC2E:;;;;IAIO,;IACgB,;;;IAGO,;;;;;;;;;oBAGC4E:;;yCAE6C,;;IAEO,;IACK,;;;;;;;;;oBAGC6E:;;yCAE4C,;;IAEO,;IACM,;;;;;;;;;oBAGC8E:;;yCAE8C,;;IAEO,;IACe,CAAO,UAAe,;;;;;;;;;oBAGC_E:;;uBAE0D,;sBACiB,;IACO,;IACM,;;;;;;;;;oBAGCgF:;;cAE8C,;;IAEO,;IACM,;;;;;;;;oBAGCiF:;;;;IAIO,;IACK,;;;;;;;;;;oBAGCkF:;;;;IAIO,;;;;;;;;;oBAICmF:;;qBAEa,;IACO,;;uBAEqB,;MACW,;;;;;gEAGqC,;;;;;;;oBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;oBAICqF:;;;;QAIW,WAAM,kBAAW,;IACK,;;;;;;;;;oBAGCsF:;;;SAGgB,oBAAwB,iBAA_B,;IACK,;;sDAE2C,;;;;;;;;;;;;;oBAGCuF:;;;;SAIgB,oBAAwB,iBAA_B,;IACK,;;;WAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;;;;;;;;oBAGCwF:;;kCAEoB,;SACe,;QACmC,oBAA4C,;IACO,;;;;;;;;oBAGCyF:;;;eAGa,WD3pBAwC|KC2pBgD,UAAqD,;sBD3pBA0F|MC4pBoC,;gCEtfK,;QFwf4C,wBExfK,aFwf4C,;QACgD,wBEzfK,aFyfgD,;IACK,;;;;;;;;;;;;;oBAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;;;;;;;;oBAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|MCmrBgC,;iBAC4B,;;QACsB,oBAA_B,;iBACsB,qBAA_B,;;iBACsB,oBAAqC,;;IACK,;;;;;;;;;;;;;;;;;oBAGC6F:;;QAE0D,UAAqB,yBAA0D,;;UAEuD,UAAqB,8BAAuD,;;oBAEkB,;;WAEgB,;oEAC8B,;;;;;;;;;;;oBAEC8F:;;;SAGe,;IACQ,;IACkB,WAAK,;yEACkD,;;;;;;;;oBAEC_F:;;cAE_D,;SACe,;IACM,UAAU,;qDACwB,UAA4B,;;;;;;;oBAECgG:;;;;aAIuB,;IACO,;IACM,;;;;;;;;;;oBA.gBCiG:;;;;oDANCkG:;oBAGmD,cDzMAwC|SCyMsC,UAAmD,gBAAuE,;;;mDAHCkG:;oBAGmD,6CDzMAwC|SCyMsC,UAAmD,gBAAuE,;;;yDAHCkG:;oBAGmD,SDzMAwC|SCyMsC,UAAmD,gBAAuE,;;;oBAOCoC:;;OAGe,;OACa,;OACa,;OACa,;;;;;oBAICqC:;;OAGe,;OACa,;EACM,;;;;oBAGCsC:;;OAGe,;OACa,;OACwB,;EACgB,;;;;oBAGCuC:;;OAGe,;UACwB,sCD.OAwC|;;OCiPe,;EACqB,;;_CAE6B,KAAmC,;;;oBAECyC:;;OAGe,;EACK,;;;;oBAGC0C:;;OAGe,;;;;;oBAIC2C:;;OAGe,;EACM,;;;;oBAGC4C:;;OAGe,;EACe,CAAO,UAAe,;;;;oBAGC6C:;MAE0D,;OACe,;EACM,;;;;oBAGC8C:;YAE8C,;OACe,;EACM,;;;;qBAGC_C:;mBAEa,;OACe,;EACO,;mDAC0B,;;;qBAECgD:;oBAEa,;GACe,;OACe,;EACa,;;;;qBAGCiD:;oBAEa,;EACe,;OACe,;EACa,;;;;qBAGCkD:;wBAEa,;OACe,;;;;;qBAICmD:;;OAGe,;OACwB,;;;;;;;;;qBAQCoD:;;OAGe,;;;;;;;;;qBAQCqD:;;OAGe,;;;;;;;;;qBAQCsD:;;OAGe,;;;;;qBAICuD:;;OAGe,;GACO,;qDACyB,SAAoC,;;;qBAECwD:;;OAGe,;;;;;qBAICyD:;;OAGe,;;;;;qBAIC0D:;;OAGe,;;;;;qBAIC2D:;;OAGe,;;;;;qBAIC4D:;;OAGe,;;;;;qBAIC6D:;;OAGe,;EACK,;;;;qBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;8DAGgC,;;;;;;;;qBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;qBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;qBAGCiE:;;;OAIe,;OACe,SAAuB,;OACmB,;WACO,;OACe,;EACK,;EACM,;;;;qBAGCkE:;;;OAIe,SAAuB,;OACmB,;WACO,;OACe,;;;;;;qBAKCmE:;;MAG8B,aAAuC,;OACe,;MACc,kBAAmB,;MACc,gBAAoB,;OAC0B,;EACM,;;;;qBAGCoE:;;;EAIM,;;;;qBAGCqE:;;EAGO,;EACM,;EACM,;;EAEO,;;;;qBAGCsE:;;;GAIO,;EACM,;;iBCkoGqB,;ED.nGM,;;kBC_nGqB,;;;;qBD1nGCuE:;;;WAIuB,;EACM,;;;;qBAGCwE:;;GAGO,;EACM,;;;;qBAGCyE:;;;EAIM,gBAAY,;EACK,;;;;qBAGC0E:;;;EAIO,;EACM,;;;EAGO,;;;;qBAGC2E:;;;8CAIO,;EACgB,;;;8CAGO,;;;;qBAGC4E:;;;EAIO,;EACK,;;;;qBAGC6E:;;;EAIO,;EACM,;;;;qBAGC8E:;;;EAIO,;EACe,CAAO,UAAe,;;;;qBAGC_E:;MAE0D,;oBACiB,;EACO,;EACM,;;;;qBAGCgF:;YAE8C,;;EAEO,;EACM,;;;;qBAGCiF:;;;EAIO,;EACK,;;;;qBAGCkF:;;;EAIO,;;;;;qBAICmF:;mBAEa,;EACO,;;qBAEqB,;IACW,;;;8DAGqC,;;;qBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;qBAICqF:;;;MAIW,WAAM,kBAAW,;EACK,;;;;qBAGCsF:;;OAGgB,oBAAwB,iBAA_B,;EACK,;;gDAE2C,;;;;qBAGCuF:;;;OAIgB,oBAAwB,iBAA_B,;EACK,;;;OAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;qBAGCwF:;oCAEoB,;OACe,;MACmC,aAA4C,;EACO,;;;;qBAGCyF:;;WAGa,SD3pBAwC|KC2pBgD,UAAqD,;eD3pBA0F|MC4pBoC,;yBEtfK,;MFwf4C,wBExfK,aFwf4C,;MACgD,wBEzfK,aFyfgD,;EACK,;;;;qBAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;qBAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|MCmrBgC,;iBAC4B,;;QACsB,aAA_B,;iBACsB,cAA_B,;;iBACsB,aAAqC,;;IACK,;;;;;;;;;qBAGC6F:;;QAE0D,UAAqB,0BAA0D,;;QAEuD,UAAqB,_BAAuD,;;oBAEkB,;;WAEgB,;2DAC8B,;;;;;;;qBAEC8F:;;OAGe,;EACQ,;EACkB,WAAK,;uEACkD,;;;qBAEC_F:;YAE_D,;OACe,;EACM,UAAU,;mDACwB,UAA4B,;;;qBAECgG:;;;WAIuB,;EACO,;EACM,;;;;qBA.gBCiG:;;;;gBAICoC:;;MAGe,;;;;;;;;gBAOCqC:;;UAGe,;UACa,;EACM,;;;;gBAGCsC:;;UAGe,;UACa,;UACwB,;EACgB,;;;;gBAGCuC:;;UAGe,;UACwB,uCD.OAwC|;;UCiPe,;EACqB,;;_CAE6B,KAAmC,;;;gBAECyC:;;UAGe,;EACK,;;;;gBAGC0C:;;UAGe,;;;;;gBAIC2C:;;UAGe,;EACM,;;;;gBAGC4C:;;UAGe,;EACe,CAAO,UAAe,;;;;gBAGC6C:;MAE0D,;UACe,;EACM,;;;;gBAGC8C:;YAE8C,;UACe,;EACM,;;;;iBAGC_C:;mBAEa,;UACe,;EACO,;mDAC0B,;;;iBAECgD:;oBAEa,;GACe,;UACe,;EACa,;;;;iBAGCiD:;oBAEa,;EACe,;UACe,;EACa,;;;;iBAGCkD:;wBAEa,;UACe,;;;;;iBAICmD:;;UAGe,;UACwB,;;;;;;;;;iBAQCoD:;;UAGe,;;;;;;;;;iBAQCqD:;;UAGe,;;;;;;;;;iBAQCsD:;;UAGe,;;;;;iBAICuD:;;UAGe,;GACO,;qDACyB,SAAoC,;;;iBAECwD:;;UAGe,;;;;;iBAICyD:;;UAGe,;;;;;iBAIC0D:;;OAGe,;;;;;iBAIC2D:;;UAGe,;;;;;iBAIC4D:;;;;;;;iBAOC6D:;;UAGe,;EACK,;;;;iBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;8DAGgC,;;;;;;;;iBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;iBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;iBAGCiE:;;;UAIe,;MACuB,yBAAe,0CAAuB,;UACmB,;EACO,;UACe,;EACK,;EACM,;;;;iBAGCkE:;;;MAIuB,yBAAe,;UACmB,;EACO,;UACe,;;;;;;iBAKCmE:;;MAG8B,MAAuC,;UACe,;UACmB,WAAc,;UACoB,WAAc,;UAC0B,;EACM,;;;;iBAGCoE:;;;EAIM,;;;;iBAGCqE:;;EAGO,;EACM,;EACM,;;EAEO,;;;;iBAGCsE:;;;GAIO,;EACM,;;iBCkoGqB,;ED.nGM,;;kBC_nGqB,;;;;iBD1nGCuE:;;;WAIuB,;EACM,;;;;iBAGCwE:;;GAGO,;EACM,;;;;iBAGCyE:;;;EAIM,gBAAY,;EACK,;;;;iBAGC0E:;;;EAIO,;EACM,;;;EAGO,;;;;iBAGC2E:;;;8CAIO,;EACgB,;;;8CAGO,;;;;iBAGC4E:;;;EAIO,;EACK,;;;;iBAGC6E:;;;EAIO,;EACM,;;;;iBAGC8E:;;;EAIO,;EACe,CAAO,UAAe,;;;;iBAGC_E:;MAE0D,;oBACiB,;EACO,;EACM,;;;;iBAGCgF:;YAE8C,;;EAEO,;EACM,;;;;iBAGCiF:;;;EAIO,;EACK,;;;;iBAGCkF:;;;EAIO,;;;;;iBAICmF:;mBAEa,;EACO,;;qBAEqB,;IACW,;;;8DAGqC,;;;iBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;iBAICqF:;;;MAIW,0BAAM,;EACK,;;;;iBAGCsF:;;MAG_B,gBAAgB,oBAAwB,iBAA_B,;EACK,;;MAE2C,;;;;iBAGCuF:;;;MAI_B,gBAAgB,oBAAwB,iBAA_B,;EACK,;;;MAG8B,gBAAgB,oBAAwB,mBAA8B,aAAqC,;;;;iBAGCwF:;iCAEoB,;UACe,;MACmC,MAA4C,;EACO,;;;;iBAGCyF:;;WAGa,SD3pBAwC|KC2pBgD,;eD3pBA0F|KC4pBoC,;;MAE4C,;MACgD,;EACK,;;;;iBAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;iBAGC4F:;;;YAGuB,iDDlrBAwC|;SCmrBe,eDnrBA0F|KCmrBgC,;iBAC4B,;;QACsB,MAA_B,;iBACsB,OAA_B,;;iBACsB,MAAqC,;;IACK,;;;;;;;;;iBAGC6F:;;QAE0D,UAAqB,gCAA0D,;;QAEuD,UAAqB,qCAAuD,;;oBAEkB,;;WAEgB,;2DAC8B,;;;;;;;iBAEC8F:;;UAGe,;EACQ,;EACkB,WAAK,;uEACkD,;;;iBAEC_F:;YAE_D,;UACe,;EACM,UAAU,;mDACwB,UAA4B,;;;iBAECgG:;;;WAIuB,;EACO,;EACM,;;;;iBA.gBCiG:;;;;wBAICoC:;;;YAGe,;YACa,;YACa,;YACa,;;;;;;;;;;;;wBAICqC:;;;YAGe,;YACa,;IACM,;;;;;;;;;;wBAGCsC:;;;YAGe,;YACa,;YACwB,;IACgB,;;;;;;;;;;wBAGCuC:;;;YAGe,;YACwB,qED.OAwC|;;YCiPe,;IACqB,;;iDAE6B,KAAmC,;;;;;;;;;;wBAECyC:;;;YAGe,;IACK,;;;;;;;;;wBAGC0C:;;;YAGe,;;;;;;;;;;wBAIC2C:;;8CAE4C,;YACe,;IACM,;;;;;;;;;wBAGC4C:;;8CAE8C,;YACe,;IACe,CAAO,UAAe,;;;;;;;;;wBAGC6C:;;uBAE0D,;YACe,;IACM,;;;;;;;;;wBAGC8C:;;cAE8C,;YACe,;IACM,;;;;;;;;yBAGC_C:;;qBAEa,;YACe,;IACO,;qDAC0B,;;;;;;;yBAECgD:;;sBAEa,;eACe,;YACe,;IACa,;;;;;;;;yBAGCiD:;;sBAEa,;cACe,;YACe,;IACa,;;;;;;;;yBAGCkD:;wBAEa,;UACe,;;;;;yBAICmD:;;;YAGe,;YACwB,;;;;;;;;;;;;;;yBAQCoD:;;;YAGe,;;;;;;;;;;;;;yBAQCqD:;;;YAGe,;;;;;;;;;;;;;yBAQCsD:;;;YAGe,;;;;;;;;;;yBAICuD:;;;YAGe,;KACO,;uDACyB,SAAoC,;;;;;;;;yBAECwD:;;;YAGe,;;;;;;;;;yBAICyD:;;;YAGe,;;;;;;;;;yBAIC0D:;;;SAGe,;;;;;;;;;yBAIC2D:;;;YAGe,;;;;;;;;;yBAIC4D:;;;YAGe,;;;;;;;;;yBAIC6D:;;8CAE6C,;YACe,;IACK,;;;;;;;;;yBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;uEAGgC,;;;;;;;;;;;yBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;;yBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;;yBAGCiE:;;;;YAIe,;QACuB,yBAAe,wEAAuB,;YACmB,;IACO,;YACe,;IACK,;IACM,;;;;;;;;;;;;;yBAGCkE:;;;;QAIuB,yBAAe,gEAAuB,;YACmB,;IACO,;YACe,;;;;;;;;;;;;;yBAKCmE:;;;QAG8B,gFAAuC,;YACe,;YACmB,WAAc,;YACoB,WAAc,;YAC0B,;IACM,;;;;;;;;;;;;;yBAGCoE:;;;;IAIM,;;;;;;;yBAGCqE:;;;IAGO,;IACM,;IACM,;;IAEO,;;;;;;;yBAGCsE:;;;;KAIO,;IACM,;;mBCkoGqB,;ID.nGM,;;oBC_nGqB,;;;;;;;;;yBD1nGCuE:;;;;aAIuB,;IACM,;;;;;;;;;yBAGCwE:;;;UAGO,;IACM,;;;;;;;;;yBAGCyE:;;;;IAIM,gBAAY,;IACK,;;;;;;;;;;;yBAGC0E:;;;;IAIO,;IACM,;;;IAGO,;;;;;;;;;;;;yBAGC2E:;;;;IAIO,;IACgB,;;;IAGO,;;;;;;;;;yBAGC4E:;;8CAE6C,;;IAEO,;IACK,;;;;;;;;;yBAGC6E:;;8CAE4C,;;IAEO,;IACM,;;;;;;;;;yBAGC8E:;;8CAE8C,;;IAEO,;IACe,CAAO,UAAe,;;;;;;;;;yBAGC_E:;;uBAE0D,;sBACiB,;IACO,;IACM,;;;;;;;;;yBAGCgF:;;cAE8C,;;IAEO,;IACM,;;;;;;;;yBAGCiF:;;;;IAIO,;IACK,;;;;;;;;;;yBAGCkF:;;;;IAIO,;;;;;;;;;yBAICmF:;;qBAEa,;IACO,;;uBAEqB,;MACW,;;;;;gEAGqC,;;;;;;;yBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;yBAICqF:;;;;QAIW,0BAAM,;IACK,;;;;;;;;;yBAGCsF:;;;QAG_B,gBAAgB,oBAAwB,iBAA_B,;IACK,;;UAE2C,;;;;;;;;;;;;;yBAGCuF:;;;;QAI_B,gBAAgB,oBAAwB,iBAA_B,;IACK,;;;UAG8B,gBAAgB,oBAAwB,mBAA8B,aAAqC,;;;;;;;;;;;yBAGCwF:;;sCAEoB,;YACe,;QACmC,gFAA4C,;IACO,;;;;;;;;yBAGCyF:;;;eAGa,WD3pBAwC|SC2pBqD,WAAgD,;sBD3pBA0F|SC4pBoC,;kCEtfK,;QFwf4C,0BExfK,uDFwf4C,;QACgD,0BEzfK,uDFyfgD,;IACK,;;;;;;;;;;;;;yBAGC2F:;;;QAGqB,eAAiC,;QAC2B,eAAsB,;uBACmC,;gBACsB,oBAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;;;;;;;;yBAGC4F:;;;YAGuB,_EDlrBAwC|;SCmrBe,eDnrBA0F|SCmrBgC,;iBAC4B,;;QACsB,gFAA_B,;iBACsB,iFAA_B,;;iBACsB,gFAAqC,;;IACK,;;;;;;;;;;;;;;;;;yBAGC6F:;;QAE0D,UAAqB,yCAA0D,;;UAEuD,UAAqB,8CAAuD,;;oBAEkB,;;WAEgB,;oEAC8B,;;;;;;;;;;;yBAEC8F:;;;YAGe,;IACQ,;IACkB,WAAK,;yEACkD,;;;;;;;;yBAEC_F:;;cAE_D,;YACe,;IACM,UAAU,;qDACwB,UAA4B,;;;;;;;yBAECgG:;;;;aAIuB,;IACO,;IACM,;;;;;;;;;;yBA.gBCiG:;;;;yBAICoC:;;;SAGe,;SACa,;SACa,;SACa,;;;;;;;;;;;;yBAICqC:;;;SAGe,;SACa,;IACM,;;;;;;;;;;yBAGCsC:;;;SAGe,;SACa,;SACwB,;IACgB,;;;;;;;;;;yBAGCuC:;;;SAGe,;YACwB,sCD.OAwC|;;SCiPe,;IACqB,;;iDAE6B,KAAmC,;;;;;;;;;;yBAECyC:;;;SAGe,;IACK,;;;;;;;;;yBAGC0C:;;;SAGe,;;;;;;;;;;yBAIC2C:;;_CAE4C,;SACe,;IACM,;;;;;;;;;yBAGC4C:;;_CAE8C,;SACe,;IACe,CAAO,UAAe,;;;;;;;;;yBAGC6C:;;uBAE0D,;SACe,;IACM,;;;;;;;;;yBAGC8C:;;cAE8C,;SACe,;IACM,;;;;;;;;0BAGC_C:;;qBAEa,;SACe,;IACO,;qDAC0B,;;;;;;;0BAECgD:;;sBAEa,;eACe,;SACe,;IACa,;;;;;;;;0BAGCiD:;;sBAEa,;cACe,;SACe,;IACa,;;;;;;;;0BAGCkD:;wBAEa,;OACe,;;;;;0BAICmD:;;;SAGe,;SACwB,;;;;;;;;;;;;;;0BAQCoD:;;;SAGe,;;;;;;;;;;;;;0BAQCqD:;;;SAGe,;;;;;;;;;;;;;0BAQCsD:;;;SAGe,;;;;;;;;;;0BAICuD:;;;SAGe,;KACO,;uDACyB,SAAoC,;;;;;;;;0BAECwD:;;;SAGe,;;;;;;;;;0BAICyD:;;;SAGe,;;;;;;;;;0BAIC0D:;;;SAGe,;;;;;;;;;0BAIC2D:;;;SAGe,;;;;;;;;;0BAIC4D:;;;SAGe,;;;;;;;;;0BAIC6D:;;_CAE6C,;SACe,;IACK,;;;;;;;;;0BAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;uEAGgC,;;;;;;;;;;;0BAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;;0BAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;;0BAGCiE:;;;;SAIe,;SACe,SAAuB,;SACmB,;aACO,;SACe,;IACK,;IACM,;;;;;;;;;;;;;0BAGCkE:;;;;SAIe,SAAuB,;SACmB,;aACO,;SACe,;;;;;;;;;;;;;0BAKCmE:;;;QAG8B,oBAAuC,;SACe,;QACc,kBAAmB,;QACc,gBAAoB,;SAC0B,;IACM,;;;;;;;;;;;;;0BAGCoE:;;;;IAIM,;;;;;;;0BAGCqE:;;;IAGO,;IACM,;IACM,;;IAEO,;;;;;;;0BAGCsE:;;;;IAIO,;IACM,;;ICkoGqB,;ID.nGM,;;IC_nGqB,;;;;;;;;;0BD1nGCuE:;;;;aAIuB,;IACM,;;;;;;;;;0BAGCwE:;;;UAGO,;IACM,;;;;;;;;;0BAGCyE:;;;;IAIM,gBAAY,;IACK,;;;;;;;;;;;0BAGC0E:;;;;IAIO,;IACM,;;;IAGO,;;;;;;;;;;;;0BAGC2E:;;;;IAIO,;IACgB,;;;IAGO,;;;;;;;;;0BAGC4E:;;_CAE6C,;;IAEO,;IACK,;;;;;;;;;0BAGC6E:;;_CAE4C,;;IAEO,;IACM,;;;;;;;;;0BAGC8E:;;_CAE8C,;;IAEO,;IACe,CAAO,UAAe,;;;;;;;;;0BAGC_E:;;uBAE0D,;sBACiB,;IACO,;IACM,;;;;;;;;;0BAGCgF:;;cAE8C,;;IAEO,;IACM,;;;;;;;;0BAGCiF:;;;;IAIO,;IACK,;;;;;;;;;;0BAGCkF:;;;;IAIO,;;;;;;;;;0BAICmF:;;qBAEa,;IACO,;;uBAEqB,;MACW,;;;;;gEAGqC,;;;;;;;0BAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;0BAICqF:;;;;QAIW,WAAM,kBAAW,;IACK,;;;;;;;;;0BAGCsF:;;;SAGgB,oBAAwB,iBAA_B,;IACK,;;4DAE2C,;;;;;;;;;;;;;0BAGCuF:;;;;SAIgB,oBAAwB,iBAA_B,;IACK,;;;WAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;;;;;;;;0BAGCwF:;;uCAEoB,;SACe,;QACmC,oBAA4C,;IACO,;;;;;;;;0BAGCyF:;;;eAGa,WD3pBAwC|KC2pBgD,UAAqD,;sBD3pBA0F|MC4pBoC,;gCEtfK,;QFwf4C,wBExfK,aFwf4C,;QACgD,wBEzfK,aFyfgD,;IACK,;;;;;;;;;;;;;0BAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;;;;;;;;0BAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|MCmrBgC,;iBAC4B,;;QACsB,oBAA_B,;iBACsB,qBAA_B,;;iBACsB,oBAAqC,;;IACK,;;;;;;;;;;;;;;;;;0BAGC6F:;;QAE0D,UAAqB,_BAA0D,;;UAEuD,UAAqB,oCAAuD,;;oBAEkB,;;WAEgB,;oEAC8B,;;;;;;;;;;;0BAEC8F:;;;SAGe,;IACQ,;IACkB,WAAK,;yEACkD,;;;;;;;;0BAEC_F:;;cAE_D,;SACe,;IACM,UAAU,;qDACwB,UAA4B,;;;;;;;0BAECgG:;;;;aAIuB,;IACO,;IACM,;;;;;;;;;;0BA.gBCiG:;;;;eAICoC:;;;SAGe,;SACa,;SACa,;SACa,;;;;;;;;;;;;eAICqC:;;;SAGe,;SACa,;IACM,;;;;;;;;;;eAGCsC:;;;SAGe,;SACa,;SACwB,;IACgB,;;;;;;;;;;eAGCuC:;;;SAGe,;YACwB,sCD.OAwC|;;SCiPe,;IACqB,;;iDAE6B,KAAmC,;;;;;;;;;;eAECyC:;;;SAGe,;IACK,;;;;;;;;;eAGC0C:;;;SAGe,;;;;;;;;;;eAIC2C:;;qCAE4C,;SACe,;IACM,;;;;;;;;;eAGC4C:;;qCAE8C,;SACe,;IACe,CAAO,UAAe,;;;;;;;;;eAGC6C:;;uBAE0D,;SACe,;IACM,;;;;;;;;;eAGC8C:;;cAE8C,;SACe,;IACM,;;;;;;;;gBAGC_C:;;qBAEa,;SACe,;IACO,;qDAC0B,;;;;;;;gBAECgD:;;sBAEa,;eACe,;SACe,;IACa,;;;;;;;;gBAGCiD:;;sBAEa,;cACe,;SACe,;IACa,;;;;;;;;gBAGCkD:;wBAEa,;OACe,;;;;;gBAICmD:;;;SAGe,;SACwB,;;;;;;;;;;;;;;gBAQCoD:;;;SAGe,;;;;;;;;;;;;;gBAQCqD:;;;SAGe,;;;;;;;;;;;;;gBAQCsD:;;;SAGe,;;;;;;;;;;gBAICuD:;;;SAGe,;KACO,;uDACyB,SAAoC,;;;;;;;;gBAECwD:;;;SAGe,;;;;;;;;;gBAICyD:;;;SAGe,;;;;;;;;;gBAIC0D:;;;SAGe,;;;;;;;;;gBAIC2D:;;;SAGe,;;;;;;;;;gBAIC4D:;;;SAGe,;;;;;;;;;gBAIC6D:;;qCAE6C,;SACe,;IACK,;;;;;;;;;gBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;uEAGgC,;;;;;;;;;;;gBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;;gBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;;gBAGCiE:;;;;SAIe,;SACe,SAAuB,;SACmB,;aACO,;SACe,;IACK,;IACM,;;;;;;;;;;;;;gBAGCkE:;;;;SAIe,SAAuB,;SACmB,;aACO,;SACe,;;;;;;;;;;;;;gBAKCmE:;;;QAG8B,oBAAuC,;SACe,;QACc,kBAAmB,;QACc,gBAAoB,;SAC0B,;IACM,;;;;;;;;;;;;;gBAGCoE:;;;;IAIM,;;;;;;;gBAGCqE:;;;IAGO,;IACM,;IACM,;;IAEO,;;;;;;;gBAGCsE:;;;;IAIO,;IACM,;;ICkoGqB,;ID.nGM,;;IC_nGqB,;;;;;;;;;gBD1nGCuE:;;;;aAIuB,;IACM,;;;;;;;;;gBAGCwE:;;;UAGO,;IACM,;;;;;;;;;gBAGCyE:;;;;IAIM,gBAAY,;IACK,;;;;;;;;;;;gBAGC0E:;;;;IAIO,;IACM,;;;IAGO,;;;;;;;;;;;;gBAGC2E:;;;;IAIO,;IACgB,;;;IAGO,;;;;;;;;;gBAGC4E:;;qCAE6C,;;IAEO,;IACK,;;;;;;;;;gBAGC6E:;;qCAE4C,;;IAEO,;IACM,;;;;;;;;;gBAGC8E:;;qCAE8C,;;IAEO,;IACe,CAAO,UAAe,;;;;;;;;;gBAGC_E:;;uBAE0D,;sBACiB,;IACO,;IACM,;;;;;;;;;gBAGCgF:;;cAE8C,;;IAEO,;IACM,;;;;;;;;gBAGCiF:;;;;IAIO,;IACK,;;;;;;;;;;gBAGCkF:;;;;IAIO,;;;;;;;;;gBAICmF:;;qBAEa,;IACO,;;uBAEqB,;MACW,;;;;;gEAGqC,;;;;;;;gBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;gBAICqF:;;;;QAIW,WAAM,kBAAW,;IACK,;;;;;;;;;gBAGCsF:;;;SAGgB,oBAAwB,iBAA_B,;IACK,;;kDAE2C,;;;;;;;;;;;;;gBAGCuF:;;;;SAIgB,oBAAwB,iBAA_B,;IACK,;;;WAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;;;;;;;;gBAGCwF:;;gCAEoB,;SACe,;QACmC,oBAA4C,;IACO,;;;;;;;;gBAGCyF:;;;eAGa,WD3pBAwC|KC2pBgD,UAAqD,;sBD3pBA0F|MC4pBoC,;gCEtfK,;QFwf4C,wBExfK,aFwf4C,;QACgD,wBEzfK,aFyfgD,;IACK,;;;;;;;;;;;;;gBAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;;;;;;;;gBAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|MCmrBgC,;iBAC4B,;;QACsB,oBAA_B,;iBACsB,qBAA_B,;;iBACsB,oBAAqC,;;IACK,;;;;;;;;;;;;;;;;;gBAGC6F:;;QAE0D,UAAqB,qBAA0D,;;UAEuD,UAAqB,0BAAuD,;;oBAEkB,;;WAEgB,;oEAC8B,;;;;;;;;;;;gBAEC8F:;;;SAGe,;IACQ,;IACkB,WAAK,;yEACkD,;;;;;;;;gBAEC_F:;;cAE_D,;SACe,;IACM,UAAU,;qDACwB,UAA4B,;;;;;;;gBAECgG:;;;;aAIuB,;IACO,;IACM,;;;;;;;;;;gBA.gBCiG:;;;;YAICoC:;;;;;;;;;;YAUCqC:;;OAGe,;OACa,;EACM,;;;;YAGCsC:;;OAGe,;OACa,;OACwB,;EACgB,;;;;YAGCuC:;;OAGe,;UACwB,sCD.OAwC|;;OCiPe,;EACqB,;;_CAE6B,KAAmC,;;;YAECyC:;;OAGe,;EACK,;;;;YAGC0C:;;OAGe,;;;;;YAIC2C:;;OAGe,;EACM,;;;;YAGC4C:;;OAGe,;EACe,CAAO,UAAe,;;;;YAGC6C:;MAE0D,;OACe,;EACM,;;;;YAGC8C:;YAE8C,;OACe,;EACM,;;;;aAGC_C:;mBAEa,;OACe,;EACO,;mDAC0B,;;;aAECgD:;oBAEa,;GACe,;OACe,;EACa,;;;;aAGCiD:;oBAEa,;EACe,;OACe,;EACa,;;;;aAGCkD:;wBAEa,;OACe,;;;;;aAICmD:;;OAGe,;OACwB,;;;;;;;;;aAQCoD:;;OAGe,;;;;;;;;;aAQCqD:;;OAGe,;;;;;;;;;aAQCsD:;;OAGe,;;;;;aAICuD:;;OAGe,;GACO,;qDACyB,SAAoC,;;;aAECwD:;;OAGe,;;;;;aAICyD:;;OAGe,;;;;;aAIC0D:;;OAGe,;;;;;aAIC2D:;;OAGe,;;;;;aAIC4D:;;;;;;;aAOC6D:;;OAGe,;EACK,;;;;aAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;8DAGgC,;;;;;;;;aAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;aAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;aAGCiE:;;;OAIe,;OACe,SAAuB,;OACmB,;WACO,;OACe,;EACK,;EACM,;;;;aAGCkE:;;;OAIe,SAAuB,;OACmB,;WACO,;OACe,;;;;;;aAKCmE:;;MAG8B,aAAuC,;OACe,;MACc,kBAAmB,;MACc,gBAAoB,;OAC0B,;EACM,;;;;aAGCoE:;;;EAIM,;;;;aAGCqE:;;EAGO,;EACM,;EACM,;;EAEO,;;;;aAGCsE:;;;GAIO,;EACM,;;iBCkoGqB,;ED.nGM,;;kBC_nGqB,;;;;aD1nGCuE:;;;WAIuB,;EACM,;;;;aAGCwE:;;yEAGO,;EACM,;;;;aAGCyE:;;;EAIM,gBAAY,;EACK,;;;;aAGC0E:;;;EAIO,;EACM,;;;EAGO,;;;;aAGC2E:;;;8CAIO,;EACgB,;;;8CAGO,;;;;aAGC4E:;;;EAIO,;EACK,;;;;aAGC6E:;;;EAIO,;EACM,;;;;aAGC8E:;;;EAIO,;EACe,CAAO,UAAe,;;;;aAGC_E:;MAE0D,;oBACiB,;EACO,;EACM,;;;;aAGCgF:;YAE8C,;;EAEO,;EACM,;;;;aAGCiF:;;;EAIO,;EACK,;;;;aAGCkF:;;;EAIO,;;;;;aAICmF:;mBAEa,;EACO,;;qBAEqB,;IACW,;;;8DAGqC,;;;aAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;aAICqF:;;;MAIW,WAAM,kBAAW,;EACK,;;;;aAGCsF:;;OAGgB,oBAAwB,iBAA_B,;EACK,;;gCAE2C,;;;;aAGCuF:;;;OAIgB,oBAAwB,iBAA_B,;EACK,;;;OAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;aAGCwF:;2BAEoB,;OACe,;MACmC,aAA4C,;EACO,;;;;aAGCyF:;;WAGa,SD3pBAwC|KC2pBgD,;eD3pBA0F|;uBGsKK,;MFwf4C,sBExfK,eFwf4C,;MACgD,sBEzfK,eFyfgD,;EACK,;;;;aAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;aAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|;iBCorB4B,;;QACsB,aAA_B,;iBACsB,cAA_B,;;iBACsB,aAAqC,;;IACK,;;;;;;;;;aAGC6F:;;QAE0D,UAAqB,kBAA0D,;;QAEuD,UAAqB,uBAAuD,;;oBAEkB,;;WAEgB,;2DAC8B,;;;;;;;aAEC8F:;;OAGe,;EACQ,;EACkB,WAAK,;uEACkD,;;;aAEC_F:;YAE_D,;OACe,;EACM,UAAU,;mDACwB,UAA4B,;;;aAECgG:;;;WAIuB,;EACO,;EACM,;;;;aA.gBCiG:;;;;WAICoC:;;;;;;;;;;WAUCqC:;;OAGe,;OACa,;EACM,;;;;WAGCsC:;;OAGe,;OACa,;OACwB,;EACgB,;;;;WAGCuC:;;OAGe,;UACwB,sCD.OAwC|;;OCiPe,;EACqB,;;_CAE6B,KAAmC,;;;WAECyC:;;OAGe,;EACK,;;;;WAGC0C:;;OAGe,;;;;;WAIC2C:;;OAGe,;EACM,;;;;WAGC4C:;;OAGe,;EACe,CAAO,UAAe,;;;;WAGC6C:;MAE0D,;OACe,;EACM,;;;;WAGC8C:;YAE8C,;OACe,;EACM,;;;;YAGC_C:;mBAEa,;OACe,;EACO,;mDAC0B,;;;YAECgD:;oBAEa,;GACe,;OACe,;EACa,;;;;YAGCiD:;oBAEa,;EACe,;OACe,;EACa,;;;;YAGCkD:;wBAEa,;OACe,;;;;;YAICmD:;;OAGe,;OACwB,;;;;;;;;;YAQCoD:;;OAGe,;;;;;;;;;YAQCqD:;;OAGe,;;;;;;;;;YAQCsD:;;OAGe,;;;;;YAICuD:;;OAGe,;GACO,;qDACyB,SAAoC,;;;YAECwD:;;OAGe,;;;;;YAICyD:;;OAGe,;;;;;YAIC0D:;;OAGe,;;;;;YAIC2D:;;OAGe,;;;;;YAIC4D:;;;;;;;YAOC6D:;;OAGe,;EACK,;;;;YAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;8DAGgC,;;;;;;;;YAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;YAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;YAGCiE:;;;OAIe,;OACe,SAAuB,;OACmB,;WACO,;OACe,;EACK,;EACM,;;;;YAGCkE:;;;OAIe,SAAuB,;OACmB,;WACO,;OACe,;;;;;;YAKCmE:;;MAG8B,aAAuC,;OACe,;MACc,kBAAmB,;MACc,gBAAoB,;OAC0B,;EACM,;;;;YAGCoE:;;;EAIM,;;;;YAGCqE:;;EAGO,;EACM,;EACM,;;EAEO,;;;;YAGCsE:;;;GAIO,;EACM,;;iBCkoGqB,;ED.nGM,;;kBC_nGqB,;;;;YD1nGCuE:;;;WAIuB,;EACM,;;;;YAGCwE:;;uEAGO,;EACM,;;;;YAGCyE:;;;EAIM,gBAAY,;EACK,;;;;YAGC0E:;;;EAIO,;EACM,;;;EAGO,;;;;YAGC2E:;;;8CAIO,;EACgB,;;;8CAGO,;;;;YAGC4E:;;;EAIO,;EACK,;;;;YAGC6E:;;;EAIO,;EACM,;;;;YAGC8E:;;;EAIO,;EACe,CAAO,UAAe,;;;;YAGC_E:;MAE0D,;oBACiB,;EACO,;EACM,;;;;YAGCgF:;YAE8C,;;EAEO,;EACM,;;;;YAGCiF:;;;EAIO,;EACK,;;;;YAGCkF:;;;EAIO,;;;;;YAICmF:;mBAEa,;EACO,;;qBAEqB,;IACW,;;;8DAGqC,;;;YAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;YAICqF:;;;MAIW,WAAM,kBAAW,;EACK,;;;;YAGCsF:;;OAGgB,oBAAwB,iBAA_B,;EACK,;;8BAE2C,;;;;YAGCuF:;;;OAIgB,oBAAwB,iBAA_B,;EACK,;;;OAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;YAGCwF:;0BAEoB,;OACe,;MACmC,aAA4C,;EACO,;;;;YAGCyF:;;WAGa,SD3pBAwC|KC2pBgD,;eD3pBA0F|;uBGsKK,;MFwf4C,sBExfK,eFwf4C,;MACgD,sBEzfK,eFyfgD,;EACK,;;;;YAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;YAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|;iBCorB4B,;;QACsB,aAA_B,;iBACsB,cAA_B,;;iBACsB,aAAqC,;;IACK,;;;;;;;;;YAGC6F:;;QAE0D,UAAqB,iBAA0D,;;QAEuD,UAAqB,sBAAuD,;;oBAEkB,;;WAEgB,;2DAC8B,;;;;;;;YAEC8F:;;OAGe,;EACQ,;EACkB,WAAK,;uEACkD,;;;YAEC_F:;YAE_D,;OACe,;EACM,UAAU,;mDACwB,UAA4B,;;;YAECgG:;;;WAIuB,;EACO,;EACM,;;;;YA.gBCiG:;;;;iBAICoC:;;;;;;;;;;iBAUCqC:;;OAGe,;OACa,;EACM,;;;;iBAGCsC:;;OAGe,;OACa,;OACwB,;EACgB,;;;;iBAGCuC:;;OAGe,;UACwB,sCD.OAwC|;;OCiPe,;EACqB,;;_CAE6B,KAAmC,;;;iBAECyC:;;OAGe,;EACK,;;;;iBAGC0C:;;OAGe,;;;;;iBAIC2C:;;OAGe,;EACM,;;;;iBAGC4C:;;OAGe,;EACe,CAAO,UAAe,;;;;iBAGC6C:;MAE0D,;OACe,;EACM,;;;;iBAGC8C:;YAE8C,;OACe,;EACM,;;;;kBAGC_C:;mBAEa,;OACe,;EACO,;mDAC0B,;;;kBAECgD:;oBAEa,;GACe,;OACe,;EACa,;;;;kBAGCiD:;oBAEa,;EACe,;OACe,;EACa,;;;;kBAGCkD:;wBAEa,;OACe,;;;;;kBAICmD:;;OAGe,;OACwB,;;;;;;;;;kBAQCoD:;;OAGe,;;;;;;;;;kBAQCqD:;;OAGe,;;;;;;;;;kBAQCsD:;;OAGe,;;;;;kBAICuD:;;OAGe,;GACO,;qDACyB,SAAoC,;;;kBAECwD:;;OAGe,;;;;;kBAICyD:;;OAGe,;;;;;kBAIC0D:;;OAGe,;;;;;kBAIC2D:;;OAGe,;;;;;kBAIC4D:;;OAGe,;;;;;kBAIC6D:;;OAGe,;EACK,;;;;kBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;8DAGgC,;;;;;;;;kBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;kBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;kBAGCiE:;;;OAIe,;OACe,SAAuB,;OACmB,;WACO,;OACe,;EACK,;EACM,;;;;kBAGCkE:;;;OAIe,SAAuB,;OACmB,;WACO,;OACe,;;;;;;kBAKCmE:;;MAG8B,aAAuC,;OACe,;MACc,kBAAmB,;MACc,gBAAoB,;OAC0B,;EACM,;;;;kBAGCoE:;;;EAIM,;;;;kBAGCqE:;;EAGO,;EACM,;EACM,;;EAEO,;;;;kBAGCsE:;;;GAIO,;EACM,;;iBCkoGqB,;ED.nGM,;;kBC_nGqB,;;;;kBD1nGCuE:;;;WAIuB,;EACM,;;;;kBAGCwE:;;GAGO,;EACM,;;;;kBAGCyE:;;;EAIM,gBAAY,;EACK,;;;;kBAGC0E:;;;EAIO,;EACM,;;;EAGO,;;;;kBAGC2E:;;;8CAIO,;EACgB,;;;8CAGO,;;;;kBAGC4E:;;;EAIO,;EACK,;;;;kBAGC6E:;;;EAIO,;EACM,;;;;kBAGC8E:;;;EAIO,;EACe,CAAO,UAAe,;;;;kBAGC_E:;MAE0D,;oBACiB,;EACO,;EACM,;;;;kBAGCgF:;YAE8C,;;EAEO,;EACM,;;;;kBAGCiF:;;;EAIO,;EACK,;;;;kBAGCkF:;;;EAIO,;;;;;kBAICmF:;mBAEa,;EACO,;;qBAEqB,;IACW,;;;8DAGqC,;;;kBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;kBAICqF:;;;MAIW,WAAM,kBAAW,;EACK,;;;;kBAGCsF:;;OAGgB,oBAAwB,iBAA_B,;EACK,;;0CAE2C,;;;;kBAGCuF:;;;OAIgB,oBAAwB,iBAA_B,;EACK,;;;OAGgB,oBAAwB,mBAA8B,aAAqC,mBAA8B,;;;;kBAGCwF:;_BAEoB,;OACe,;MACmC,aAA4C,;EACO,;;;;kBAGCyF:;;WAGa,SD3pBAwC|KC2pBgD,;eD3pBA0F|;uBGsKK,;MFwf4C,sBExfK,eFwf4C,;MACgD,sBEzfK,eFyfgD,;EACK,;;;;kBAGC2F:;;;QAGiC,kBAAqB,;QACsB,kBAA2B,;QACmC,;gBACsB,KAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;kBAGC4F:;;;mBAGuB,0BDlrBAwC|;SCmrBe,eDnrBA0F|;iBCorB4B,;;QACsB,aAA_B,;iBACsB,cAA_B,;;iBACsB,aAAqC,;;IACK,;;;;;;;;;kBAGC6F:;;QAE0D,UAAqB,uBAA0D,;;QAEuD,UAAqB,4BAAuD,;;oBAEkB,;;WAEgB,;2DAC8B,;;;;;;;kBAEC8F:;;OAGe,;EACQ,;EACkB,WAAK,;uEACkD,;;;kBAEC_F:;YAE_D,;OACe,;EACM,UAAU,;mDACwB,UAA4B,;;;kBAECgG:;;;WAIuB,;EACO,;EACM,;;;;kBA.gBCiG:;;;;qBAICoC:;;;;;;;;;;;;;;;;;;qBAUCqC:;;;YAGe,;YACa,;IACM,;;;;;;;;;;qBAGCsC:;;;YAGe,;YACa,;YACwB,;IACgB,;;;;;;;;;;qBAGCuC:;;;YAGe,;YACwB,6DD.OAwC|;;YCiPe,;IACqB,;;qDAE6B,KAAmC,;;;;;;;;;;qBAECyC:;;;YAGe,;IACK,;;;;;;;;;qBAGC0C:;;;YAGe,;;;;;;;;;;qBAIC2C:;;2CAE4C,;YACe,;IACM,;;;;;;;;;qBAGC4C:;;2CAE8C,;YACe,;IACe,CAAO,UAAe,;;;;;;;;;qBAGC6C:;;uBAE0D,;YACe,;IACM,;;;;;;;;;qBAGC8C:;;cAE8C,;YACe,;IACM,;;;;;;;;sBAGC_C:;;qBAEa,;YACe,;IACO,;yDAC0B,;;;;;;;sBAECgD:;;sBAEa,;eACe,;YACe,;IACa,;;;;;;;;sBAGCiD:;;sBAEa,;cACe,;YACe,;IACa,;;;;;;;;sBAGCkD:;wBAEa,;UACe,;;;;;sBAICmD:;;;YAGe,;YACwB,;;;;;;;;;;;;;;sBAQCoD:;;;YAGe,;;;;;;;;;;;;;sBAQCqD:;;;YAGe,;;;;;;;;;;;;;sBAQCsD:;;;YAGe,;;;;;;;;;;sBAICuD:;;;YAGe,;KACO,;2DACyB,SAAoC,;;;;;;;;sBAECwD:;;;YAGe,;;;;;;;;;sBAICyD:;;;YAGe,;;;;;;;;;sBAIC0D:;;;SAGe,;;;;;;;;;sBAIC2D:;;;YAGe,;;;;;;;;;sBAIC4D:;;;SAGe,;;;;;;;;;sBAIC6D:;;2CAE6C,;YACe,;IACK,;;;;;;;;;sBAGC8D:;;gBAEa,;SACmB,;;IAEK,;;;SAGe,;QACa,;;;2EAGgC,;;;;;;;;;;;sBAEC_D:;;gBAEa,;SACmB,;IACK,;;;SAGe,;QACa,;;;;;;;;;;;sBAICgE:;;QAE4C,;SACmB,;IACK,;IACM,;;;;;;;;;sBAGCiE:;;;;YAIe,;QACuB,yBAAe,gEAAuB,;YACmB,;IACO,;YACe,;IACK,;IACM,;;;;;;;;;;;;;sBAGCkE:;;;;QAIuB,yBAAe,qDAAuB,;YACmB,;IACO,;YACe,;;;;;;;;;;;;;sBAKCmE:;;;QAG8B,sDAAuC,;YACe,;YACmB,WAAc,;YACoB,WAAc,;YAC0B,;IACM,;;;;;;;;;;;;;sBAGCoE:;;;;IAIM,;;;;;;;sBAGCqE:;;;IAGO,;IACM,;IACM,;;IAEO,;;;;;;;sBAGCsE:;;;;KAIO,;IACM,;;mBCkoGqB,;ID.nGM,;;oBC_nGqB,;;;;;;;;;sBD1nGCuE:;;;;aAIuB,;IACM,;;;;;;;;;sBAGCwE:;;;UAGO,;IACM,;;;;;;;;;sBAGCyE:;;;;IAIM,gBAAY,;IACK,;;;;;;;;;;;sBAGC0E:;;;;IAIO,;IACM,;;;IAGO,;;;;;;;;;;;;sBAGC2E:;;;;IAIO,;IACgB,;;;IAGO,;;;;;;;;;sBAGC4E:;;2CAE6C,;;IAEO,;IACK,;;;;;;;;;sBAGC6E:;;2CAE4C,;;IAEO,;IACM,;;;;;;;;;sBAGC8E:;;2CAE8C,;;IAEO,;IACe,CAAO,UAAe,;;;;;;;;;sBAGC_E:;;uBAE0D,;sBACiB,;IACO,;IACM,;;;;;;;;;sBAGCgF:;;cAE8C,;;IAEO,;IACM,;;;;;;;;sBAGCiF:;;;;IAIO,;IACK,;;;;;;;;;;sBAGCkF:;;;;IAIO,;;;;;;;;;sBAICmF:;;qBAEa,;IACO,;;uBAEqB,;MACW,;;;;;oEAGqC,;;;;;;;sBAECoF:;;gBAEa,;gBACiB,;IACO,;;;;;;;;;sBAICqF:;;;;QAIW,0BAAM,;IACK,;;;;;;;;;sBAGCsF:;;;QAG_B,gBAAgB,oBAAwB,iBAA_B,;IACK,;;UAE2C,;;;;;;;;;;;;;sBAGCuF:;;;;QAI_B,gBAAgB,oBAAwB,iBAA_B,;IACK,;;;UAG8B,gBAAgB,oBAAwB,mBAA8B,aAAqC,;;;;;;;;;;;sBAGCwF:;;oCAEoB,;YACe,;QACmC,sDAA4C,;IACO,;;;;;;;;sBAGCyF:;;;eAGa,WD3pBAwC|KC2pBgD,;sBD3pBA0F|;8BGsKK,;QFwf4C,sBExfK,iCFwf4C,;QACgD,sBEzfK,iCFyfgD,;IACK,;;;;;;;;;;;;;sBAGC2F:;;;QAGqB,eAAiC,;QAC2B,eAAsB,;uBACmC,;gBACsB,oBAAiC,;QAC0B,;QACqB,;IACK,;;;;;;;;;;;;;;sBAGC4F:;;;YAGuB,uEDlrBAwC|;SCmrBe,eDnrBA0F|;iBCorB4B,;;QACsB,sDAA_B,;iBACsB,uDAA_B,;;iBACsB,sDAAqC,;;IACK,;;;;;;;;;;;;;;;;;sBAGC6F:;;QAE0D,UAAqB,mCAA0D,;;UAEuD,UAAqB,wCAAuD,;;oBAEkB,;;WAEgB,;wEAC8B,;;;;;;;;;;;sBAEC8F:;;;YAGe,;IACQ,;IACkB,WAAK,;6EACkD,;;;;;;;;sBAEC_F:;;cAE_D,;YACe,;IACM,UAAU,;yDACwB,UAA4B,;;;;;;;sBAECgG:;;;;aAIuB,;IACO,;IACM,;;;;;;;;;;sBA.gBCiG:;;;;wDANCkG:;oBAGmD,cDzMAwC|SCyMsC,UAAmD,8BAAuE,;;;uDAHCkG:;oBAGmD,6CDzMAwC|SCyMsC,UAAmD,8BAAuE,;;;6DAHCkG:;oBAGmD,SDzMAwC|SCyMsC,UAAmD,8BAAuE,", names: "<clones_all_around::Circle as clones_all_around::Shape>::n|<clones_all_around::Circle as clones_all_around::Shape>::dup|<clones_all_around::Circle as clones_all_around::Shape>::poke|<alloc::boxed::Box<clones_all_around::Plain> as core::clone::Clone>::clone|<alloc::boxed::Box<clones_all_around::Plain> as clones_all_around::Probe>::make|<alloc::boxed::Box<clones_all_around::Plain> as clones_all_around::Probe>::n|<alloc::boxed::Box<clones_all_around::Plain> as clones_all_around::Probe>::poke|<clones_all_around::Own as core::clone::Clone>::clone|<clones_all_around::Own as clones_all_around::Probe>::make|<clones_all_around::Own as clones_all_around::Probe>::n|<clones_all_around::Own as clones_all_around::Probe>::poke|<clones_all_around::Derived as clones_all_around::Probe>::make|<clones_all_around::Derived as clones_all_around::Probe>::n|<clones_all_around::Derived as clones_all_around::Probe>::poke|<clones_all_around::Pick as core::clone::Clone>::clone|<clones_all_around::Pick as clones_all_around::Probe>::make|<clones_all_around::Pick as clones_all_around::Probe>::n|<clones_all_around::Pick as clones_all_around::Probe>::poke|<clones_all_around::Gen<_> as clones_all_around::Probe>::poke|<clones_all_around::Gen<_> as clones_all_around::Probe>::n|<clones_all_around::Gen<_> as clones_all_around::Probe>::make|<alloc::boxed::Box<dyn clones_all_around::Shape> as core::clone::Clone>::clone|<alloc::boxed::Box<dyn clones_all_around::Shape> as clones_all_around::Probe>::make|<alloc::boxed::Box<dyn clones_all_around::Shape> as clones_all_around::Probe>::n|<alloc::boxed::Box<dyn clones_all_around::Shape> as clones_all_around::Probe>::poke|<(_, u8) as clones_all_around::Probe>::poke|<(_, u8) as clones_all_around::Probe>::n|<(_, u8) as clones_all_around::Probe>::make|<&core::cell::Cell<u32> as clones_all_around::Probe>::make|<&core::cell::Cell<u32> as clones_all_around::Probe>::n|<&core::cell::Cell<u32> as clones_all_around::Probe>::poke|<alloc::rcs::rc::Rc<core::cell::Cell<u32>> as clones_all_around::Probe>::make|<alloc::rcs::rc::Rc<core::cell::Cell<u32>> as clones_all_around::Probe>::n|<alloc::rcs::rc::Rc<core::cell::Cell<u32>> as clones_all_around::Probe>::poke|clones_all_around::main|clones_all_around::all::<_>|clones_all_around::op0::<_>|clones_all_around::op1::<_>|clones_all_around::op2::<_>|clones_all_around::op3::<_>|{closure#0}|clones_all_around::op4::<_>|clones_all_around::op5::<_>|clones_all_around::op6::<_>|clones_all_around::op7::<_>|clones_all_around::op8::<_>|clones_all_around::op9::<_>|clones_all_around::op10::<_>|clones_all_around::op11::<_>|clones_all_around::op12::<_>|clones_all_around::op13::<_>|clones_all_around::op14::<_>|clones_all_around::op15::<_>|clones_all_around::op16::<_>|clones_all_around::op17::<_>|clones_all_around::op18::<_>|clones_all_around::op19::<_>|clones_all_around::op20::<_>|clones_all_around::op21::<_>|clones_all_around::op22::<_>|clones_all_around::op23::<_>|clones_all_around::op24::<_>|clones_all_around::op25::<_>|clones_all_around::op26::<_>|clones_all_around::op27::<_>|clones_all_around::op28::<_>|clones_all_around::op29::<_>|clones_all_around::op30::<_>|clones_all_around::op31::<_>|clones_all_around::op32::<_>|clones_all_around::op33::<_>|clones_all_around::op34::<_>|clones_all_around::op35::<_>|clones_all_around::op36::<_>|clones_all_around::op37::<_>|clones_all_around::op38::<_>|clones_all_around::op39::<_>|clones_all_around::op40::<_>|clones_all_around::op41::<_>|clones_all_around::op42::<_>|clones_all_around::op43::<_>|clones_all_around::op44::<_>|clones_all_around::op45::<_>|clones_all_around::op46::<_>|clones_all_around::op47::<_>|clones_all_around::op48::<_>|clones_all_around::op49::<_>|clones_all_around::op50::<_>|clones_all_around::op51::<_>|clones_all_around::op52::<_>|{closure#1}|clones_all_around::op53::<_>|clones_all_around::op54::<_>|clones_all_around::op55::<_>|clones_all_around::op56::<_>|clones_all_around::op57::<_>|clones_all_around::op58::<_>|clones_all_around::m::<_>|clones_all_around::show::<_, _>"
Rust.run(deep: true) { main }
