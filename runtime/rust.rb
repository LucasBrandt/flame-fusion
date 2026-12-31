# frozen_string_literal: true

# The Flame Fusion runtime: enough of Rust's standard library, wearing Ruby's clothes.
require "set"
require "monitor"
require "rbconfig"

# What a closure captures of a value if it only mentions some of its fields.
module Parted
  # Paths to the fields to move out of this, and to those to copy.
  def part(*moved, copy: [], dup: [], ways: [])
    hollow.tap do |it|
      moved.each { |path| it.adopt_part(self, *path, &:move_out) }
      Rust.all_made(*dup.each_with_index.map { |path, i| -> { copy_part(path, ways.fetch(i, true)) } }).zip(dup) { |x, path| it.adopt_part(self, *path) { x } } unless dup.empty?
      copy.each { |path| it.adopt_part(self, *path) { |from, name| from.look_in(name).bit_dup } }
    end
  end

  def take_part((*way, name)) = way.inject(self) { |x, n| x.look_in(n) }.move_out(name)
  def copy_part(path, way) = Rust.dup_parts(Array(path).inject(self) { |x, name| x.look_in(name) }, way)

  # The block runs with the parts of `own` that these paths lead to in their places here.
  def with_parts(own, *paths)
    swap = -> { paths.each { |path| trade_part(own, *path) } }
    swap.call
    yield
  ensure
    swap.call
  end

  def trade_part(other, name, *rest)
    return look_in(name).trade_part(other.look_in(name), *rest) unless rest.empty?
    mine = look_in(name)
    put_in(name, other.look_in(name))
    other.put_in(name, mine)
  end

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

  # `vec![(); usize::MAX]` takes no memory at all: more units than Ruby would like to write down.
  class Units < Array
    attr_reader :size
    def initialize(n) = (super(); @size = n; Units.guard)
    def empty? = @size == 0

    # Ruby's own methods would look inside, and find nothing there. Those of this runtime ask for `size` and `[]`.
    def self.guard
      return if @guarded
      @guarded = true
      ::Rust.singleton_class.prepend(Equal)
      ::Array.prepend(Flat)
      (::Array.instance_methods(false) - instance_methods(false)).each do |name|
        next unless ::Array.instance_method(name).source_location.then { |file, _| file.nil? || file.start_with?("<internal:") }
        define_method(name) { |*| ::Kernel.raise(::NotImplementedError, "Flame Fusion cannot do this (#{name}) with a list of #{@size} units") }
      end
    end

    def deep_dup = Units.new(@size)
    # What others do item by item.
    module Equal
      def eq(a, b) = a.is_a?(Units) || b.is_a?(Units) ? a.size == b.size : super
    end

    module Flat
      def flatten(*)
        return super unless any?(Units)
        n = sum(&:size)
        n < 1 << 64 ? Rust.units(n) : Rust.panic_in("alloc/src/vec/mod.rs:3755:36", "the product of vec len and N shouldn't overflow")
      end
    end

    def [](i, n = nil)
      return n && Rust.units([n, @size - i].min) if i.is_a?(::Integer)
      Rust.units([(i.end ? i.end + (i.exclude_end? ? 0 : 1) : @size) - (i.begin || 0), 0].max)
    end

    def slice_at(r) = self[r]
    def fetch(i) = i < @size ? nil : ::Kernel.raise(IndexError)
    def size=(n)
      Rust.panic_in("alloc/src/raw_vec/mod.rs:29:5", "capacity overflow") if n >= 1 << 64
      @size = n
    end
    def <<(_) = (self.size += 1; self)
    def concat(other) = (self.size += other.size; self)
    def slice!(r) = self[r].tap { |gone| @size -= gone.size }
    def resize(n, _ = nil) = (self.size = n; nil)
    def truncate(n) = n < @size ? (@size = n; nil) : nil
    def refs = self
    def to_a = self
    def reverse = self
    def dup = deep_dup
    def pop_opt = @size == 0 ? None : (@size -= 1; Some[nil])
    def each = @size.times { yield nil }
    def first_opt = @size == 0 ? None : Some[nil]
    alias length size
    alias push <<
    alias last_opt first_opt
    def ==(other) = other.respond_to?(:size) && other.size == @size
    alias eql? ==
    def hash = @size.hash
    def iter = ListIter.new(self)
    def clear = (@size = 0; nil)
  end

  # What `--keep-going` leaves behind. Not a panic: nothing written in Rust may catch it.
  class NotCompiled < StandardError; end

  # A constant that it had to leave out.
  def self.not_compiled(name, why)
    before = Object.method(:const_missing)
    Object.define_singleton_method(:const_missing) { |n| n == name ? raise(NotCompiled, why) : before.call(n) }
  end

  class Unsupported < NotImplementedError; end

  # What `unzip` and `partition` make if it is of the program's own.
  class Filled
    attr_reader :list
    def initialize(list, &extend) = (@list, @extend = list, extend)
    def <<(x) = @extend.(@list, x)
  end

  class Panic < StandardError
    attr_accessor :payload, :silent, :place
  end

  # One that carries a value, which goes with it if nobody catches it.
  class Thrown < Panic
    def let_go = Rust.let_go(payload, "drop of the panic payload panicked")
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
  INT_MASKS = INT_BITS.transform_values { |n| (1 << n) - 1 }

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
  ARCH = { "arm64" => "aarch64", "aarch64" => "aarch64", "x86_64" => "x86_64", "x64" => "x86_64", "i686" => "x86" }.find { |k, _| RUBY_PLATFORM.include?(k) }&.last || "x86_64"
  FAMILY = OS == "windows" ? "windows" : "unix"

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

    # As an iterator, if it is one. `at` is where it is, or it itself.
    def iterated(at) = UserIter.new(at)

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
    def description! = "description() is deprecated; use Display"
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
    def debug_names(*names) = @debug_names = names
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
      raise Unsupported, "a `#{other.class}` in the place of a `#{self.class}`" # which would go on as what it was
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

  # The clones of an enum that nobody changes from the inside. Who moves a part out of one asks whether there are any.
  module SharedClones
    def deep_dup = frozen? ? self : (@Shared = true; self)
    def shared? = @Shared || frozen?
  end

  class Enum
    include Value
    include Unwritten
    extend Fields

    def self.[] = allocate

    def shared? = false

    class << self
      attr_reader :discr
      def clones_are_shared = include(SharedClones)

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
    def self.fence(o, line = 4822) = o.equal?(Relaxed) ? Rust.panic_in("core/src/sync/atomic.rs:#{line}:24", "there is no such thing as a relaxed fence") : nil
    def self.of(n) = n < 0 ? Less : (n > 0 ? Greater : Equal)

    def reverse = Ordering.of(-discr)
    def then(other) = equal?(Equal) ? other : self
    def then_with = equal?(Equal) ? yield : self
  end

  class PhantomPinned < Struct; end

  class PhantomData < Struct
    tuple_fields :_0
    def deep_dup = self
    def ==(other) = other.is_a?(PhantomData)
    def fmt_debug(f) = f.write_str("PhantomData<#{@_0 || raise(Unsupported, "Flame Fusion does not know what rustc calls the type in this PhantomData")}>")
  end

  class ControlFlow < Enum
    Continue = tuple(:Continue, 1)
    Break = tuple(:Break, 1)
    def dup_parts(parts, how) = self.class[Rust.dup_parts(@_0, parts[is_break ? 0 : 1], how)]
    def is_break = is_a?(Break)
    def is_continue = is_a?(Continue)
    def break_value = is_break ? Some[@_0] : None
    def break_ok = is_break ? Ok[@_0] : Err[@_0]
    def continue_ok = is_continue ? Ok[@_0] : Err[@_0]
    def continue_value = is_continue ? Some[@_0] : None
    def map_break = is_break ? Break[yield(@_0)] : self
    def map_continue = is_continue ? Continue[yield(@_0)] : self
    def try = is_break ? yield(@_0) : @_0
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

  class RecvError < Struct
    def to_s = "receiving on a closed channel"
  end

  class SendError < Struct
    tuple_fields :_0
    def to_s = "sending on a closed channel"
    def fmt_debug(f) = f.debug_struct("SendError").finish_non_exhaustive
    def drop_fields = @_0 = Rust.drop(@_0)
  end

  class TrySendError < Enum
    Full = tuple(:Full, 1)
    Disconnected = tuple(:Disconnected, 1)
    def drop_fields = @_0 = Rust.drop(@_0)
    def to_s = is_a?(Full) ? "sending on a full channel" : "sending on a closed channel"
    def fmt_debug(f) = f.write_str(is_a?(Full) ? "TrySendError::Full(..)" : "TrySendError::Disconnected(..)")
  end

  class TryRecvError < Enum
    Empty = unit(:Empty)
    Disconnected = unit(:Disconnected)
    def to_s = equal?(Empty) ? "receiving on an empty channel" : "receiving on a closed channel"
  end

  class GetDisjointMutError < Enum
    IndexOutOfBounds = unit(:IndexOutOfBounds)
    OverlappingIndices = unit(:OverlappingIndices)
    def to_s = equal?(IndexOutOfBounds) ? "an index is out of bounds" : "there were overlapping indices"
  end

  class RecvTimeoutError < Enum
    Timeout = unit(:Timeout)
    Disconnected = unit(:Disconnected)
    def to_s = equal?(Timeout) ? "timed out waiting on channel" : "channel is empty and sending half is closed"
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

    # `?` on Poll<Result<..>> and Poll<Option<Result<..>>>: an Err is ready at once.
    def try(&)
      return self unless is_ready
      return Ready[@_0.try(&)] if @_0.is_a?(Result)
      @_0.some? ? Ready[Some[@_0.unwrap.try(&)]] : self
    end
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

    def as_pin_mut = self
    def as_mut = self
    def and(o) = some? ? o : self
    def as_mut_slice = some? ? Slice.new(Lone.new(unwrap), 0, 1) : []
    def iter_mut = iter
    def iter_mut_ref = some? ? Iter.of([ref_at(0)]) : Iter.of([])
    def unzip_opt = some? ? Tuple[Some[unwrap[0]], Some[unwrap[1]]] : Tuple[None, None]
    def is_none_or = none? || yield(unwrap)
    def xor(o) = some? == o.some? ? None : (some? ? self : o)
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
    def or_default = yield
    def map_or(d) = d
    def map_or_else(d) = d.()
    def and_then = self
    def or(o) = o
    def or_else = yield
    def ok_or(e) = Err[e]
    def ok_or_else = Err[yield]
    def filter = self
    def is_some_and = false
    def iter = Iter.of([])
    def zip(_) = self
    def inspect = block_given? ? self : super
    def transpose = Ok[self]
    def try = yield
  end

  class Option::Some
    def some? = true
    def none? = false
    def unwrap = @_0
    def expect(_) = @_0
    def unwrap_or(_) = @_0
    def unwrap_or_else = @_0
    def map = Some[yield(@_0)]
    def or_default = @_0
    def map_or(_) = yield(@_0)
    def map_or_else(_) = yield(@_0)
    def and_then = yield(@_0)
    def or(_) = self
    def or_else = self
    def ok_or(_) = Ok[@_0]
    def ok_or_else = Ok[@_0]
    def filter = yield(@_0) ? self : None
    def is_some_and = yield(@_0)
    def iter = Iter.of([@_0])
    def zip(o) = o.some? ? Some[Tuple[@_0, o.unwrap]] : None
    def transpose = @_0.ok? ? Ok[Some[@_0.unwrap]] : @_0
    def try = @_0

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

    def expect_err(msg) = err? ? unwrap_err : raise(Panic, "#{msg}: #{Rust.debug(unwrap)}")

    # unwrap(), expect() and so on, of something that has to be dropped if it is not what was asked for.
    def or_let_go(how, msg, parts = true)
      return @_0 if ok? == (how == :unwrap || how == :expect)
      begin
        msg ? public_send(how, msg) : public_send(how)
      ensure
        Rust.drop_parts(@_0, parts)
      end
    end
    def or_default = ok? ? unwrap : yield
    def map_or(d) = ok? ? yield(unwrap) : d
    def map_or_else(f) = ok? ? yield(unwrap) : f.(unwrap_err)
    def is_ok_and = ok? && yield(unwrap)
    def is_err_and = err? && yield(unwrap_err)
    def or(o) = ok? ? self : o
    def and(o) = ok? ? o : self
    def as_mut = self
    def as_mut_ref = self.class[ref_at(0)]
    alias as_deref_mut as_mut
    alias as_deref_mut_ref as_mut_ref
    def iter_mut = iter
    def iter_mut_ref = ok? ? Iter.of([ref_at(0)]) : Iter.of([])

    def inspect
      return super unless block_given?
      yield unwrap if ok?
      self
    end

    def inspect_err
      yield unwrap_err if err?
      self
    end

    def transpose = err? ? Some[self] : unwrap.map { |x| Ok[x] }
  end

  class Result
    def either = @_0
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
    def and_then = yield(@_0)
    def or_else = self
    def iter = Iter.of([@_0])
    def try = @_0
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
    def and_then = self
    def or_else = yield(@_0)
    def iter = Iter.of([])
    def try = yield(@_0)
  end

  # ---- references: `&mut` to anything Ruby cannot mutate in place ----

  module Cellular
    # Whether it is compared by where it points, as raw pointers are, not by what is there.
    def address? = false
    def stands_in? = true # for what is in it, and is not itself a cell of the program's
    def as_mut_slice = v.none? ? [] : Slice.new(Lone.new(v.unwrap), 0, 1)
    def as_mut_slice_ref = v.none? ? [] : Slice.new(Lone.new(v.ref_at(0)), 0, 1)
    def call(...) = v.call(...) # a `&mut` to a closure
    def update = self.v = yield(v)
    def swap(x) = v.tap { self.v = x }
    def take = swap(None)
    def swap_some(x) = swap(Some[x])
    def as_mut = v
    def as_pin_mut = as_mut
    def as_pin_mut_ref = as_mut_ref
    def as_mut_ref = v.is_a?(Result) ? v.as_mut_ref : (v.some? ? Some[v.ref_at(0)] : v)
    alias as_deref_mut as_mut
    alias as_deref_mut_ref as_mut_ref
    def as_held_mut = v
    # Of a Result, where only that side needs a cell.
    def as_mut_ok = v.err? ? v : Ok[v.ref_at(0)]
    def as_mut_err = v.err? ? Err[v.ref_at(0)] : v
    def deconstruct = [v]
    def ==(other) = v == (other.is_a?(Cellular) ? other.v : other)
    def <=>(other) = v <=> (other.is_a?(Cellular) ? other.v : other)
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")
    def iter_mut = v.iter_mut
    def iter_mut_ref = v.iter_mut_ref
    def get_mut = v
    def get_mut_ref = self
    # What is in here as something of its own, that does not show as a Mutex or whatever this is.
    def inside = FieldRef.new(self, :@v)

    # For `&mut &[T]`: cut a piece off the slice, and move the slice along.
    def split_off_part(range, mut)
      hi = range.end && range.end + (range.exclude_end? ? 0 : 1)
      s, at = v, hi || range.begin
      return None if at > s.size
      a, b = s.view(0, at, mut), s.view(at, s.size, mut)
      self.v = hi ? b : a
      Some[hi ? a : b]
    end

    def split_off_end(i, mut)
      return None if (s = v).empty?
      self.v = i == 0 ? s.view(1, s.size, mut) : s.view(0, s.size - 1, mut)
      Some[block_given? ? yield(s, i == 0 ? 0 : s.size - 1) : s[i == 0 ? 0 : s.size - 1]]
    end

    def split_off_end_ref(i, mut) = split_off_end(i, mut) { |s, at| s.ref_at(at) }

    # Raw pointer arithmetic, for pointers into arrays.
    def add(n) = raise(Panic, "pointer arithmetic outside an array")

    def insert(x)
      self.v = Some[x]
      x
    end

    def insert_ref(x)
      self.v = Some[x]
      v.ref_at(0)
    end

    def get_or_insert(x) = get_or_insert_with { x }
    def get_or_insert_ref(x) = get_or_insert_with_ref { x }

    def get_or_insert_with
      self.v = Some[yield] if v.none?
      v.unwrap
    end

    def get_or_insert_with_ref
      self.v = Some[yield] if v.none?
      v.ref_at(0)
    end

    def take_if = v.some? && yield(v.unwrap) ? take : None
    def take_if_ref = v.some? && yield(v.ref_at(0)) ? take : None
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
    def recast = (@v = yield(@v); self)
    def stands_in? = false
    def cells = Array.new(@v.size) { |i| CellView.new(@v.ref_at(i)) }
    def swap_with(o) = (@v, o.v = o.v, @v; nil)

    # Another one takes this one's place, with whatever it knows of borrows and locks. (Where it is stays the same.)
    def replace(other)
      return tap { self.v = other.v } unless other.instance_of?(self.class)
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) unless iv.equal?(:@Mem) || iv.equal?(:@Part) }
      self
    end

    def try_borrow_unguarded = @state < 0 ? try_borrow : Ok[@v]
    def replace_with = swap(yield(get_mut))
    def replace_with_ref = swap(yield(FieldRef.new(self, :@v)))

    def try_init
      return Ok[@v.unwrap] if @v.some?
      yield.map { |x| (@v = Some[x]).unwrap }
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
    def deep_dup = @state < 0 ? Rust.cannot_clone : super
    def dup_parts(...) = (borrow; super)
    # Comparing borrows both, on a line of its own in std for each operator.
    { :== => [1484, 15, 34], :<=> => [1498, 14, 43], :< => [1506, 15, 33], :<= => [1514, 15, 34], :> => [1522, 15, 33], :>= => [1530, 15, 34] }.each do |op, (line, *cols)|
      define_method(op) do |other|
        [self, other].zip(cols) { |c, col| Rust.panic_in("core/src/cell.rs:#{line}:#{col}", +"RefCell already mutably borrowed") if c.state < 0 }
        super(other)
      end
    end

    def swap(x) = (borrow_mut; super)
    def swap_with(other) = (borrow_mut; other.borrow_mut; super)
    def replace_with = Rust.using(borrow_mut!) { exchange(yield(get_mut)) }
    def replace_with_ref = Rust.using(borrow_mut!) { exchange(yield(FieldRef.new(self, :@v))) }
    def exchange(x) = @v.tap { @v = x }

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

    def try_borrow = @state < 0 ? Err[StdError.new("BorrowError", "RefCell already mutably borrowed", "BorrowError")] : Ok[borrow!]
    def try_borrow_mut = @state != 0 ? Err[StdError.new("BorrowMutError", "RefCell already borrowed", "BorrowMutError")] : Ok[borrow_mut!]
    def fmt_debug(f) = @state < 0 ? f.debug_struct("RefCell").field("value", Rust::Arguments["<borrowed>"]).finish : super
  end

  # A `RefCell<Log>` as a `RefCell<dyn Listener>`, where what is in it needs a Dyn around it. `wrap` gets a cell.
  class ObjectCell < RefCell
    def initialize(cell, &wrap)
      @cell = cell
      @seen = wrap.(Ref.new(-> { cell.v }, ->(x) { cell.v = x }))
    end

    def v = @seen
    def state = @cell.state
    def borrow = (@cell.borrow; self)
    def borrow_mut = (@cell.borrow_mut; self)

    def borrow!
      guard = @cell.borrow!
      Guard.new(self) { guard.release }
    end

    def borrow_mut!
      guard = @cell.borrow_mut!
      Guard.new(self) { guard.release }
    end

    def try_borrow = @cell.try_borrow.map { |guard| Guard.new(self) { guard.release } }
    def try_borrow_mut = @cell.try_borrow_mut.map { |guard| Guard.new(self) { guard.release } }
  end

  # What borrow(), lock() and friends hand out. Dropping it gives the value back.
  class Guard
    include Cellular
    attr_reader :cell

    # A cell with the guard in it, if this is not one already: what a `&mut` to one is.
    def self.placed(x) = x.is_a?(Guard) ? Temp.new(x) : x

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

    # Two halves of one borrow, which lasts until both are gone.
    def self.map_split(guard, from = false, *to)
      left = 2
      halves = yield(from ? guard : guard.v).zip(to).map { |x, place| new(place ? x : Within.new(x), guard) { guard.release if (left -= 1) == 0 } }
      Tuple.new(halves)
    end
    # Another guard takes this one's place. (Where that is stays the same.)
    def replace(other)
      @cell, @from, @release = other.instance_eval { [@cell, @from, @release] }
      self
    end

    def forget = (@release = nil)
    def abandon = @cell.respond_to?(:abandon) && @cell.abandon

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
    def swap_with(o) = (x = get; self.v = o.v; o.v = x; nil)
    def cells = Array.new(@place.size) { |i| CellView.new(@place.ref_at(i)) }
    def fmt_debug(f) = f.debug_struct("Cell").field("value", v).finish
  end

  # Every clone of an Rc is this same object; it only keeps count.
  # What the program says is Eq, see `Rc.trust`.
  module Reflexive
  end

  module Sure
    def surely?(other) = box.equal?(other.box) && Sure.of?(@v)
    def ==(other) = other.is_a?(Rc) && (surely?(other) || super)
    def eql?(other) = self == other

    def self.of?(x)
      case x
      when Reflexive then true
      when Option::Some, Result, RefCell, Cell then of?(x.v)
      when ::Array then x.all? { |y| of?(y) }
      else false
      end
    end
  end

  class Rc
    include Comparable
    attr_accessor :v, :strong, :weak

    def initialize(v) = (@v, @strong, @weak = v, 1, 0; nil)
    def deep_dup = (@strong += 1; self)
    def downgrade = (@weak += 1; Weak.new(self))
    def to_s = Rust.display(v)
    def fmt_debug(f) = f.fmt(v, "?")
    def ==(other) = other.is_a?(Rc) && v == other.v
    def same_or_equal?(other) = box.equal?(other.box) || Rust.eq(self, other)
    def surely?(_) = false

    # From here on nobody asks a value of these classes whether it equals itself, if it is the same Rc.
    def self.trust(*classes)
      classes.each { |c| c.include(Reflexive) }
      prepend Sure
    end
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

    # Rc::map, which reuses the allocation if nobody else has it.
    def map_in_place
      x = Rc.new(yield(v))
      release
      x
    end

    def as_bytes = RcView.new(box, v.bytes)

    # The other way around from unsize.
    def downcast(tag)
      x = v.downcast_ref(tag)
      return Err[self] if x.none?
      Ok[box.v.equal?(x.unwrap) ? box : RcView.new(box, x.unwrap)]
    end

    def into_inner = @strong == 1 ? try_unwrap.ok : (release; None)
    def refill = (self.v = yield(v); self)

    # The same allocation, seen as a trait object.
    def unsize
      x = yield(v)
      x.equal?(v) ? self : RcView.new(self, x)
    end

    def self.new_cyclic
      rc = new(nil)
      rc.strong = 0
      weak = rc.downgrade
      rc.v = yield(weak)
      rc.strong = 1
      Rust.drop(weak)
      rc
    end

    def self.get_mut(cell) = (rc = Rust.deref(cell); rc.strong == 1 && rc.weak == 0 ? Some[rc.v] : None)
    def self.get_mut_ref(cell) = (rc = Rust.deref(cell); rc.strong == 1 && rc.weak == 0 ? Some[rc.place] : None)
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
    def downgrade = (@box.weak += 1; Weak.new(self))
  end

  class Weak
    attr_reader :rc
    def initialize(rc) = @rc = rc
    def weak = strong > 0 ? @rc.weak : 0
    def ptr_eq(o) = @rc.nil? || o.rc.nil? ? @rc.equal?(o.rc) : @rc.equal?(o.rc)
    def upgrade = @rc && @rc.strong > 0 ? Some[@rc.deep_dup] : None
    def strong = @rc ? @rc.strong : 0
    def deep_dup = (@rc.box.weak += 1 if @rc; Weak.new(@rc))
    def release = (@rc.box.weak -= 1 if @rc; nil)
    def fmt_debug(f) = f.write_str("(Weak)")
  end

  class Lazy
    def initialize(&f) = (@f, @lock = f, Monitor.new)
    def poisoned = ["core/src/cell/lazy.rs:386:5", "LazyCell instance has previously been poisoned"]

    def v
      @lock.synchronize do
        if @f
          Rust.panic_in(*poisoned) if @failed
          @failed = true
          @v = @f.call
          @f = nil
        end
      end
      @v
    end

    def v=(x)
      v
      @v = x
    end

    def force_mut = v
    def force_mut_ref = (v; FieldRef.new(self, :@v))
    def peek = @f ? None : Some[@v]
    def peek_mut = peek
    def peek_mut_ref = @f ? None : Some[FieldRef.new(self, :@v)]
    def fmt_debug(f) = @f ? f.write_str("LazyCell(<uninit>)") : f.debug_tuple("LazyCell").field(@v).finish
  end

  # A trait object whose type Ruby cannot tell from the value alone: an i32 and a u8 are both
  # Integer. Maps each trait method to the version that belongs to the original type.
  # std::any::TypeId goes by the type's name here. Its order is as good as any.
  # `doubt` says what in it could be one of several types; then only a different name is an answer.
  TypeId = ::Struct.new(:name, :doubt) do
    include Comparable
    def sure = doubt ? raise(Unsupported, "Flame Fusion does not know a TypeId for #{doubt}") : self
    def ==(other)
      return name == other.name unless doubt || other.doubt
      # What is not known is in braces, if it is about a function: `fn(&u8) {?}` may be the same as `fn(&u8) {~0'0:0}`.
      name.gsub(/ \{[^{}]*\}/, "") == other.name.gsub(/ \{[^{}]*\}/, "") && other.sure && !sure.nil? && name == other.name
    end
    alias_method :eql?, :==
    def hash = sure.name.hash
    def <=>(other) = sure.name <=> other.sure.name
    def deep_dup = self
    def debug(_) = "TypeId(0x#{sure.name.sum(128).to_s(16).rjust(32, "0")})"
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
    def as_any = DynAny.allocate.share(self)
    def as_error = DynError.allocate.share(self)
    def share(other) = (@cell, @tag = other.cell, other.tag; self)
    def call(...) = v.call(...) # `trait Handler: Fn(i32)`
    def to_s = Rust.display(respond_to?(:fmt) ? self : v)
    def any? = false
    def slot?(name) = !!self.class.table&.key?(name)
    def fmt_debug(f) = f.fmt(v, "?")
    def deep_dup = again(v.deep_dup)
    def copy = deep_dup # of a function behind a trait object
    def ==(other) = v == (other.is_a?(Dyn) ? other.v : other)
    def type_id = TypeId.new(@tag)
    def is_type(tag) = @tag == tag
    def downcast_ref(tag) = @tag == tag ? Some[v] : None
    def downcast_mut(tag) = @tag == tag ? Some[v] : None
    def downcast_mut_ref(tag) = @tag == tag ? Some[@cell.instance_of?(Cell) ? FieldRef.new(@cell, :@v) : @cell] : None
    def downcast(tag) = @tag == tag ? Ok[v] : Err[self]
  end

  # For a trait object with an Ord or a Hash of its own (`impl Ord for dyn Shape`): what Ruby asks for when it sorts, or looks up a key.
  module Keyed
    def <=>(other)
      return cmp(other).discr if respond_to?(:cmp)
      respond_to?(:partial_cmp) ? Rust.option_to_i(partial_cmp(other)) : super
    end

    %i[< <= > >=].each { |op| define_method(op) { |other| Rust.holds?(partial_cmp(other), op) } }

    def eql?(other) = self == other

    def hash
      return super unless respond_to?(:hash_into)
      h = DefaultHasher.new
      hash_into(h)
      h.finish
    end
  end

  # A `dyn Any`, which keeps to itself what it is.
  # See `Rust.unsize`.
  module Seen
    def method_missing(name, ...) = v.public_send(name, ...)
    def respond_to_missing?(name, all = false) = v.respond_to?(name, all)
    def coerce(other) = [other, v]
  end

  class DynAny < Dyn
    def any? = true
    def fmt_debug(f) = f.write_str("Any { .. }")
  end

  # A `dyn Error` in a program that asks what is inside.
  class DynError < Dyn
    def fmt_debug(f) = f.fmt(v, "?")
    def source = v.nil? ? None : v.source # a fmt::Error
    def description! = v.description!
    def cause! = source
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
    def self.once(x) = ListIter.new([x], true)
    def self.empty = ListIter.new([])
    def self.repeat(x, &) = Repeat.new(x, &)
    def self.repeat_n(x, n, &) = RepeatN.new(x, n, &)
    def self.repeat_with(&f) = RepeatWith.new(nil, f)
    def self.once_with(&f) = ArrayIter.new([f], true).owning.map { |g| Rust.call_once(g) }
    # extract_if on hash maps and sets: tests each key when asked, and takes out those that pass.
    def self.picking(keys, test, &take) = new(size: -> { [0, keys.size] }) { (keys.shift until keys.empty? || test.(keys[0])); keys.empty? ? DONE : take.(keys.shift) }

    def replace(other) = (other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) }; self)

    def self.from_fn(&f) = Puller.new(nil, f)
    def self.successors(first, parts = true, place = nil, &f) = Successors.new(first, f).mine(parts).tap { |it| it.cells(place) if place }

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
    # The items come from an array or a deque, say, and not from a Vec.
    def fixed = (@fixed = true; self)
    # They do, and this is how large and aligned they are.
    def sized(size, align) = (@sized = [size, align]; self)
    # Whoever collects these makes a new list, and not one where the old one was: because the items are larger, say.
    def anew = (@anew = true; self)
    # They come from a Vec that a collect() may take over.
    def vec = (@vec = true; self)
    # A LinkedList is made by `for_each`, and not by `next`.
    def linked = (@linked = true; anew)
    def linked? = @linked
    # The same, unless what is collected fits into where it comes from.
    def fit(size, align) = !(was = in_place?) || was == true || size > 0 && was[0] >= size && was[1] == align ? self : anew
    def toss(x) = @owned && !DONE.equal?(x) ? Rust.drop_parts(x, @owned) : nil

    # Marks one whose items are nobody else's, so that a clone of it needs clones of them. (`parts` as for Rust.dup_parts.)
    def mine(parts = true) = (@mine = parts; self)
    def renewed(x) = Rust.dup_parts(x, @mine.nil? || @mine)

    # TrustedLen, and TrustedRandomAccess: std takes shortcuts with these that closures can notice.
    # An owning iterator is only `:mostly` the latter.
    def trusted = (@trusted = true; self)
    def trusted? = @trusted
    def indexed? = false
    # FusedIterator: after the first None there are only more, and Fuse need not see to it.
    def fused? = true

    def left = hint[0]
    alias len left

    # The same for one that may be the program's: `ExactSizeIterator::len` wants to be told one number.
    def exactly
      lo, hi = hint
      return lo if lo == hi
      hi = hi ? Some[hi] : None
      Rust.panic_in("core/src/iter/traits/exact_size.rs:122:9", "assertion `left == right` failed\n  left: #{Rust.debug(hi)}\n right: Some(#{lo})")
    end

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

    # Can one tell that one `try_each` was not many a `next`? (Of a flat_map: by when its inner iterators go. See runtime/drops.rb.)
    def flat? = false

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

    # `by_next`: whoever wants them never goes by `fold`.
    def to_a(by_next = false)
      out = []
      Rust.panic_in(hint[1] ? "alloc/src/raw_vec/mod.rs:29:5" : "alloc/src/vec/spec_from_iter_nested.rs:57:18", "capacity overflow") if trusted? && hint[0] >= 1 << 60
      place = in_place? && !@anew
      if @linked || trusted? && !place && !by_next
        use_up { |x| out << x }
      else
        each { |x| out << x }
        release
      end
      out
    rescue StandardError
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
    def next_or_nil = DONE.equal?(x = pull) ? nil : x # where nobody needs an Option: see src/options.rs
    def next_back = DONE.equal?(x = pull_back) ? None : Some[x]
    def nth(n) = DONE.equal?(x = nth_item(n)) ? None : Some[x]
    def nth_back(n) = DONE.equal?(x = nth_back_item(n)) ? None : Some[x]
    def size_hint = hint.then { |lo, hi| Tuple[lo, hi ? Some[hi] : None] }
    def iter = self
    alias into_iter iter

    # ---- adapters ----

    def map(&f) = Map.new(self, f)
    def cloned(&f) = Cloned.new(self, f || :deep_dup.to_proc)
    def cloned_cells(&f) = ClonedCells.new(self, f || :deep_dup.to_proc)
    def line_up = nil # for a Zip, or so, that takes the items by their numbers
    def copied = Copied.new(self, :deep_dup.to_proc)
    def filter(&f) = Filter.new(self, f)
    def filter_map(&f) = FilterMap.new(self, f)
    def flatten(each = nil, lent = nil) = Flatten.new(self, each, lent)
    def flat_map(each = nil, lent = nil, &f) = Flatten.new(Map.new(self, f), each, lent)
    def enumerate = Enumerate.new(self)
    def rev = Rev.new(self)
    def take(n) = Take.new(self, n)
    def skip(n) = Skip.new(self, n)
    def step_by(n) = n == 0 ? raise(Panic, "assertion failed: step != 0") : StepBy.new(self, n)
    def chain(other) = Chain.new(self, other)
    def cycle = Cycle.new(self)
    def take_while(&f) = TakeWhile.new(self, f)
    def skip_while(&f) = SkipWhile.new(self, f)
    def map_while(&f) = MapWhile.new(self, f)
    def scan(state, &f) = MapWhile.new(self, f, Cell.new(state))
    def scan_ref(state, &f) = MapWhile.new(self, f, Cell.new(state), true)
    def fuse = Fuse.new(self)
    def peekable(owned = false) = Peekable.new(self, owned)
    def intersperse(sep) = Intersperse.new(self, sep)

    # by_ref(), for programs that would notice if dropping the borrower dropped the iterator.
    def lend = ByRef.new(self).tap { |it| it.owned = @owned }
    # A `Box<dyn Iterator>`, of which nobody knows what is in it.
    def boxed = Boxed.new(self).tap { |it| it.owned = @owned }

    # In programs that look at size_hint: this one does not know its length, or will not swear to it.
    def guessing(counted = false) = Guessing.new(self, counted)

    def inspect(&f)
      return super() unless f
      Inspect.new(self, f)
    end

    # ---- consumers ----

    def fold(acc)
      use_up { |x| acc = yield(acc, x) }
      acc
    end

    def rfold(acc, &f) = rev.fold(acc, &f)
    def for_each(&) = use_up(&)

    def reduce
      return None if DONE.equal?(acc = head)
      # (While the block runs, it is the block's.)
      use_up(-> { toss(acc) }) { |x| held, acc = acc, DONE; acc = yield(held, x) }
      Some[acc]
    end

    # `good` is what going on looks like: Some, Ok or ControlFlow::Continue.
    def try_fold(good, acc)
      try_each do |x|
        r = yield(acc, x)
        return r unless r.is_a?(good)
        acc = r.unwrap
      end
      good[acc]
    end

    def try_rfold(good, acc, &f) = rev.try_fold(good, acc, &f)

    def try_for_each(good)
      try_each do |x|
        r = yield(x)
        return r unless r.is_a?(good)
      end
      good[nil]
    end

    def sum(type = nil)
      return fold(-0.0) { |a, b| a + b } if type == :f64
      return fold(-0.0.f32) { |a, b| a + b } if type == :f32
      return fold(0) { |a, b| a + b } unless type
      range = INT_RANGES[type]
      fold(0) { |a, b| range.cover?(a += b) ? a : raise(Panic, "attempt to add with overflow") }
    end

    def product(type = nil)
      return fold(1.0) { |a, b| a * b } if type == :f64
      return fold(1.0.f32) { |a, b| a * b } if type == :f32
      return fold(1) { |a, b| a * b } unless type
      range = INT_RANGES[type]
      fold(1) { |a, b| range.cover?(a *= b) ? a : raise(Panic, "attempt to multiply with overflow") }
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
      if @owned
        try_each { |x| return Some[x] if Rust.or_toss(self, x) { yield x }; toss(x) }
      else
        try_each { |x| return Some[x] if yield(x) }
      end
      None
    end

    def rfind(&) = rev.tap { |r| r.owned = @owned }.find(&)

    def find_map
      try_each { |x| r = yield(x); return r if r.some? }
      None
    end

    def position
      i = 0
      try_each { |x| return Some[i] if yield(x); i += 1 }
      None
    end

    def rposition
      i = left
      back_each { |x| i -= 1; return Some[i] if yield(x) }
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
      Rust.in_spite([other, self], &:release) unless done
    end

    # Where lengths can be trusted, different ones are all it takes.
    # `same` is there if the items are of two types, and says what the program makes of that.
    def eq(other, same = nil)
      return compare(other) { |x, y| (same ? same.(x, y) : Rust.eq(x, y)) ? 0 : 1 } == 0 unless trusted? && other.trusted? && hint[1] != other.hint[1]
      Rust.in_spite([other, self], &:release)
      false
    end

    def ne(other, same = nil) = !eq(other, same)
    def cmp(other) = Ordering.of(compare(other) { |x, y| x <=> y })
    def partial_cmp(other) = (c = compare(other) { |x, y| Rust.order(x, y) }) ? Some[Ordering.of(c)] : None
    def ordered?(op, other) = (c = compare(other) { |x, y| Rust.order(x, y) }) ? c.public_send(op, 0) : false

    def sorted?
      return true if DONE.equal?(a = pull)
      tried([@given]) if @given # see runtime/closures.rb
      try_each do |b|
        unless @owned ? Rust.or_toss(self, b) { yield(a, b) } : yield(a, b)
          toss(b)
          return false
        end
        toss(a)
        a = b
      end
      true
    ensure
      Rust.drop(@given)
      toss(a)
      release
    end

    def is_sorted = sorted? { |a, b| Rust.le?(a, b) }
    def is_sorted_by(&) = sorted?(&)
    def is_sorted_by_key(&f) = map(&f).tap { |keys| keys.owned = @keyed }.is_sorted

    # Marks one whose max_by_key and the like have to drop the keys.
    def keyed(parts) = (@keyed = parts; self)
    def toss_key(k) = @keyed && Rust.drop_parts(k, @keyed)
    def is_partitioned(&f) = all?(&f) || !any?(&f)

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
    def max_by = best(-1) { |a, b| yield(a, b).discr }
    def min_by = best(1) { |a, b| yield(a, b).discr }
    def max_by_key(&) = best_by_key(-1, &)
    def min_by_key(&) = best_by_key(1, &)

    def best_by_key(worse)
      out = head
      return None if DONE.equal?(out)
      key = Rust.or_drop(-> { Rust.in_spite([-> { toss(out) }, method(:release)], &:call) }) { yield(out) }
      use_up(-> { toss_key(key); toss(out) }) do |x|
        k = Rust.or_toss(self, x) { yield(x) }
        less = @owned || @keyed ? Rust.or_drop(-> { toss_key(k); toss(x) }) { Rust.lt?(k, key) } : Rust.lt?(k, key)
        k, key, x, out = key, k, out, x unless less == (worse < 0)
        kept, out, kept_key, key = out, DONE, key, nil
        toss_key(k)
        toss(x)
        out, key = kept, kept_key
      end
      toss_key(key)
      Some[out]
    end

    def partition(into = nil, other = into)
      yes, no = parts(into), parts(other)
      use_up { |x| ((@owned ? Rust.or_toss(self, x) { yield x } : yield(x)) ? yes : no) << x }
      into ? Tuple[gathered(yes, into), gathered(no, other)] : Tuple[yes, no]
    rescue StandardError
      [no, yes].grep(::Array) { |list| list.each { |x| toss(x) } }
      raise
    end

    def unzip(*into)
      lists = into.map { |how| parts(how) }
      use_up { |x| lists.each_with_index { |list, i| list << x[i] } }
      Tuple.new(lists.zip(into).map { |list, how| gathered(list, how) })
    rescue StandardError
      drop_halves(lists) if @owned
      raise
    end

    def drop_halves(lists)
      Rust.in_spite(lists.each_with_index.to_a) do |list, i|
        own = @owned.is_a?(::Array) ? @owned[i] : true
        list = list.list if list.is_a?(Filled)
        case list
        when ::Hash, BTreeMap, HashTable then Rust.drop_parts(list, own)
        when ::Array, ::Set, BTreeSet, HashTableSet then Rust.drop_parts(list, own == true || [own])
        else Rust.drop(list) # the program's own
        end
      end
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
      put = lambda do |x|
        yield x
      rescue StandardError
        parts = @owned.is_a?(::Array) ? @owned : [@owned, @owned]
        sofar.is_a?(::Hash) ? [1, 0].each { |i| Rust.drop_parts(x[i], parts[i]) if parts[i] } : toss(x)
        raise
      end
      # (A set is a map to std, and so its iterator is in a Map that calls its `fold`.)
      sofar.is_a?(::Hash) || sofar.is_a?(HashTable) ? for_each(&put) : use_up(&put)
      sofar
    rescue StandardError
      sofar.each { |*x| toss(sofar.is_a?(Hash) ? Tuple[*x[0]] : x[0]) } if @owned
      raise
    end

    def fill(table) = Rust.fits_table(hint[0], 8) && table.is_a?(HashTable) ? table.merge!(self) : table.merge(self)
    def to_set = Rust.fits_table(hint[0], 8) && Set.new.then { |s| safely(s) { |x| s.add?(x) || toss(x) } }
    def to_btree_map = whole { |all| BTreeMap.from(all) { |pair| toss(pair) } }
    def to_btree_set = whole { |all| BTreeSet.new(all) { |x| toss(x) } }
    def to_heap = whole { |all| BinaryHeap.new(all) }

    def whole
      yield(all = to_a)
    rescue StandardError
      all&.each { |x| toss(x) }
      raise
    end

    def to_string
      Rust.panic_in("alloc/src/raw_vec/mod.rs:29:5", "capacity overflow") if trusted? && hint[0] >= 1 << 60
      +to_a.join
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

    def to_rc = Rc.new(trusted? ? anew.to_a(true) : to_a)
    def to_cow(how) = Cow::Owned[gather(how)]
    def to_unit = (for_each { |x| toss(x) }; nil)

    def try_collect(ok, into)
      shunt = Shunt.new(self, ok)
      shunt.anew if @anew
      shunt.linked if @linked
      shunt.owned = @owned.is_a?(::Array) ? @owned[0] : @owned
      out = begin
        shunt.gather(into)
      rescue StandardError
        Rust.drop_parts(shunt.failed, @owned) if @owned && shunt.failed
        raise
      end
      return ok[out] unless shunt.failed
      Rust.drop(out) if @owned
      shunt.failed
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

    # For one whose closure is not in `@f`.
    def keeping(f)
      define_singleton_method(:release) do
        super()
      ensure
        Rust.drop(f)
      end
      self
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
    def at_once? = !@drained
    def drained = (@drained = true; fixed)
    def simple? = instance_of?(ArrayIter) || instance_of?(CharsIter)
    def rest_array = @a.is_a?(::Array) ? @a[@i, @j - @i] : @a.to_a[@i, @j - @i]
    def into_slice = (@list || @a).slice_mut(@i...@j)
    # `array` is a copy of this list, which into_slice has to go back to.
    def over(list) = (@list = list; self)

    def to_a(*)
      return super if @owned || !simple? && !instance_of?(Pieces)
      rest_array.tap { @i = @j }
    end

    # The items are there, and nobody has to drop any: Ruby can do that by itself.
    def to_set
      return super if @owned || !simple? && !instance_of?(Pieces)
      Rust.fits_table(hint[0], 8)
      Set.new(rest_array).tap { @i = @j }
    end

    def fork
      return unless @mine || @owned
      items = rest_array
      @a, @i, @j = @mine == true || !@mine ? items.deep_dup : Rust.dup_items(items, :deep_dup) { @mine }, 0, @j - @i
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

    def in_place? = (@owned || @vec) && !@fixed && (@sized || true)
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

  # Vec::splice, if somebody can see when: what goes in is only asked for when this is dropped.
  class SpliceIter < ArrayIter
    def indexed? = false

    def initialize(list, range, items, how)
      super(list[Range.new(*list.bounds(range), true)])
      @list, @range, @items, @how = list, range, items, how
    end

    def release
      return unless @list
      list, @list = @list, nil
      got = []
      lo, hi = list.bounds(@range)
      amid = hi < list.size
      begin
        super
        fetch(got, hi - lo) if amid
      ensure
        # What had found its place by the time something panicked stays there.
        list.splice_at(@range, got, *@how)
      end
      Rust.extend(list, @items, :vec, *@how) unless amid
    ensure
      Rust.drop(@items) if list
    end

    # First the gap is filled, then as much room made as there are items for certain. Only the rest is collected.
    def fetch(got, gap)
      @items = Rust.iter(@items)
      least = nil
      until got.size == gap && (least || (gap += least = @items.hint[0]) == got.size)
        return if DONE.equal?(x = @items.pull)
        got << x
      end
      got.concat(collected)
    end

    # As Vec's from_iter: how many more there are is asked after the first.
    def collected
      rest = []
      return rest if DONE.equal?(x = @items.pull)
      rest << x
      @items.hint
      @items.each { |y| rest << y }
      rest
    rescue StandardError
      Rust.in_spite(rest) { |y| @items.toss(y) }
      raise
    end

    # What std leaves of the list if it does not get to put it together again.
    def abandon = @list&.slice!(@list.bounds(@range)[0]..)
  end

  # Vec::drain, where it may be forgotten: std then never gets to put the list together again.
  class DrainIter < ArrayIter
    def initialize(items, list, lo) = (super(items); @list, @lo = list, lo)
    def abandon = @rest = @list.slice!(@lo..)
    def indexed? = false
    def at_once? = false
    # A ManuallyDrop can still be dropped.
    def release = (super; @list.concat(@rest) if @rest)
  end

  # Vec::extract_if. What it has not looked at stays.
  class ExtractIter < Iter
    def initialize(list, lo, hi, f) = (@list, @i, @j, @f = list, lo, hi, f)
    def hint = [0, @j - @i]
    def release = nil

    def pull
      while @i < @j
        if @f.call(@i)
          @j -= 1
          return @list.delete_at(@i)
        end
        @i += 1
      end
      DONE
    end
  end

  # slice.split(..) and its relatives.
  class SplitIter < Iter
    def initialize(list, f, mut) = (@v, @f, @mut, @lo, @hi = list, f, mut, 0, list.size)
    def view(lo, hi) = @v.view(lo, hi, @mut)

    # The separator stays at the end of the piece before it.
    def inclusive
      @inclusive = true
      @over = @hi == 0
      self
    end

    # At most `n` pieces, counted from the back if `back`.
    def limit(n, back = false)
      it = self
      Iter.new(size: -> { it.hint.map { |k| [k, n].min } }) do
        next DONE if n == 0
        (n -= 1) == 0 ? it.finish : (back ? it.pull_back : it.pull)
      end.tap { |s| s.define_singleton_method(:hint) { it.hint.map { |k| [k, n].min } } }
    end

    def hint = @over ? [0, 0] : [1, @inclusive ? [@hi - @lo, 1].max : @hi - @lo + 1]

    def finish
      return DONE if @over
      @over = true
      view(@lo, @hi)
    end

    def pull
      return DONE if @over
      i = @lo
      i += 1 until i == @hi || @f.call(@v[i])
      if @inclusive
        i += 1 if i < @hi
        @over = i == @hi
      elsif i == @hi
        return finish
      end
      from, @lo = @lo, @inclusive ? i : i + 1
      view(from, i)
    end

    def pull_back
      return DONE if @over
      i = @inclusive ? [@hi - 1, @lo].max : @hi
      i -= 1 until i == @lo || @f.call(@v[i - 1])
      if @inclusive
        @over = i == @lo
      elsif i == @lo
        return finish
      end
      to, @hi = @hi, @inclusive ? i : i - 1
      view(i, to)
    end
  end

  class ChunkByIter < Iter
    def initialize(list, f, mut) = (@v, @f, @mut, @lo, @hi = list, f, mut, 0, list.size)
    def hint = @lo == @hi ? [0, 0] : [1, @hi - @lo]

    def pull
      return DONE if @lo == @hi
      i = @lo + 1
      i += 1 while i < @hi && @f.call(@v[i - 1], @v[i])
      from, @lo = @lo, i
      @v.view(from, i, @mut)
    end

    def pull_back
      return DONE if @lo == @hi
      i = @hi - 1
      i -= 1 while i > @lo && @f.call(@v[i - 1], @v[i])
      to, @hi = @hi, i
      @v.view(i, to, @mut)
    end
  end

  # Exact length, but not a slice: maps, sets, lists, options.
  class ListIter < ArrayIter
    def at_once? = false
    def count = @owned ? super : left.tap { @i = @j }
    def indexed? = false
  end

  # iter_mut() over things Ruby cannot change in place.
  class RefIter < ArrayIter
    def pull = @i < @j ? @a.ref_at((@i += 1) - 1) : DONE
    def pull_back = @j > @i ? @a.ref_at(@j -= 1) : DONE

    def each
      while @i < @j
        yield @a.ref_at((@i += 1) - 1)
      end
    end
  end

  # `values_mut()`.
  class ValueRefs < RefIter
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
    def indexed? = false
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

  # `&mut` to a range: every step is written back to where the range lives.
  class RangeCell < Iter
    def initialize(cell, type = nil, wraps = false) = (@cell, @type, @wraps = cell, type, wraps)
    def hint = @cell.v.iter.hint
    def trusted? = true
    def pull = closed? ? nth_item(0) : step(&:pull)
    def pull_back = closed? ? nth_back_item(0) : step(&:pull_back)
    def release = nil
    def fold_each(&) = try_each(&)
    def closed? = (r = @cell.v).end && !r.exclude_end?

    def step
      r = @cell.v
      return DONE if r.void?
      x = yield(it = r.end ? r.iter : r.iter(@type, @wraps))
      @cell.v = it.now
      x
    end

    # Past the end of `a..=b` it leaves the start where it got to. At the end of the type it says so.
    def nth_item(n)
      return step { |it| it.nth_item(n) } unless closed?
      r = @cell.v
      return DONE if r.void?
      x, over = along(r.begin, n)
      start, spent = along(x, 1)
      @cell.v = over || spent ? SpentRange.new(start, r.end) : start..r.end
      !over && (x <=> r.end) <= 0 ? x : DONE
    end

    def nth_back_item(n)
      return step { |it| it.nth_back_item(n) } unless closed?
      r = @cell.v
      return DONE if r.void?
      x, over = along(r.end, -n)
      stop, spent = along(x, -1)
      @cell.v = over || spent ? SpentRange.new(r.begin, stop) : r.begin..stop
      !over && (x <=> r.begin) >= 0 ? x : DONE
    end

    # The one that is n steps further, and whether that was too far.
    def along(x, n)
      if x.is_a?(::Integer)
        all = INT_RANGES[@type]
        x += n
        return all.cover?(x) ? [x, false] : [(x - all.begin) % (all.end - all.begin + 1) + all.begin, true]
      end
      if x.is_a?(Struct)
        i, over = along(x.deconstruct[0], n)
        return [x.class[over || i == 0 ? n.positive? ? INT_RANGES[@type].end : 1 : i], over || i == 0]
      end
      i = x.ord
      i = (i < 0xD800 ? i : i - 0x800) + n
      return [n < 0 ? :"\0" : :"\u{10FFFF}", true] unless i.between?(0, 0x10F7FF)
      [[i < 0xD800 ? i : i + 0x800].pack("U").to_sym, false]
    end

    def try_each
      return super unless closed?
      r = @cell.v
      return if r.void?
      while (r.begin <=> r.end) < 0
        x = r.begin
        @cell.v = r = along(x, 1)[0]..r.end
        yield x
      end
      @cell.v = SpentRange.new(r.begin, r.end)
      yield r.begin
    end

    def back_each
      return super unless closed?
      r = @cell.v
      return if r.void?
      while (r.begin <=> r.end) < 0
        x = r.end
        @cell.v = r = r.begin..along(x, -1)[0]
        yield x
      end
      @cell.v = SpentRange.new(r.begin, r.end)
      yield r.begin
    end
  end

  # One behind a trait object: only its `next` can be reached, whatever it is asked for. That shows in where `a..=b` is left.
  class SteppedRange < RangeCell
    def try_each
      until (x = pull).equal?(DONE)
        yield x
      end
    end

    def back_each
      until (x = pull_back).equal?(DONE)
        yield x
      end
    end
  end

  # encode_utf16(): the same, but the second half of a pair is known to be there.
  class Utf16Iter < ArrayIter
    def hint
      half = @i < @j && (@a[@i] & 0xFC00) == 0xDC00 ? 1 : 0
      bytes = (@i + half...@j).sum { |i| (u = @a[i]) < 0x80 ? 1 : u < 0x800 ? 2 : (u & 0xFC00) == 0xD800 ? 4 : (u & 0xFC00) == 0xDC00 ? 0 : 3 }
      [(bytes + 2) / 3 + half, bytes + half]
    end

    def count = left.tap { @i = @j }
    def trusted? = false
    def indexed? = false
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

  # Where a pattern matches, from either end, never twice over the same text. Matches are [from, to).
  class TextSearch
    def initialize(s, p) = (@s, @p, @a, @b = s, p, 0, s.bytesize)

    def front
      return empty_front if @p.empty?
      i = @s.byteindex(@p, @a)
      return if i.nil? || i + @p.bytesize > @b
      [i, @a = i + @p.bytesize]
    end

    def back
      return empty_back if @p.empty?
      from = @b - @p.bytesize
      return if from < @a
      i = @s.byteslice(0, @b).byterindex(@p)
      return if i.nil? || i < @a
      [@b = i, i + @p.bytesize]
    end

    # An empty pattern matches between any two characters and at both ends.
    def empty_front
      return if @a > @b
      at = @a
      @a += 1
      @a += 1 until @s.is_char_boundary(@a) || @a > @b
      [at, at]
    end

    def empty_back
      return if @b < @a
      at = @b
      @b -= 1
      @b -= 1 until @b <= 0 || @s.is_char_boundary(@b)
      [at, at]
    end
  end

  # The same for a char, a set of them or a closure. Looks at a stretch of text at a time.
  class CharSearch
    def initialize(s, p)
      @s, @a, @b = s, 0, s.bytesize
      @test = s.char_test(p)
      @ahead = @behind = [].freeze
      @i = @j = 0
      @size = 32
    end

    def front
      while @a < @b
        @ahead, @i = stretch(@a, @a + @size), 0 if @i == @ahead.size
        c = @ahead[@i]
        @i += 1
        from = @a
        @a += c.bytesize
        return [from, @a] if @test.(c.to_sym)
      end
    end

    def back
      while @a < @b
        (@behind = stretch(@b - @size, @b); @j = @behind.size) if @j == 0
        c = @behind[@j -= 1]
        to = @b
        @b -= c.bytesize
        return [@b, to] if @test.(c.to_sym)
      end
    end

    def stretch(from, to)
      @size *= 4
      from = from < 0 ? 0 : from
      to = @s.bytesize if to > @s.bytesize
      from -= 1 until @s.is_char_boundary(from)
      to += 1 until @s.is_char_boundary(to)
      @s.byteslice(from...to).chars
    end
  end

  # str::split and its relations.
  class Split < Iter
    def initialize(s, search, limit = nil, trailing: true, inclusive: false, reversed: false)
      @s, @search, @limit, @trailing, @inclusive = s, search, limit, trailing, inclusive
      @a, @b, @over = 0, s.bytesize, false
      @flip = reversed
    end

    def pull = @flip ? from_back : from_front
    def pull_back = @flip ? from_front : from_back
    def fork = @search = @search.dup

    def last?
      return false unless @limit
      @limit -= 1
      return @limit == 0 unless @limit < 0
      @over = true
      false
    end

    def rest
      return DONE if @over
      @over = true
      @trailing || @b > @a ? @s.byteslice(@a...@b) : DONE
    end

    def from_front
      last = last?
      return DONE if @over
      hit = last ? nil : @search.front
      return rest unless hit
      piece = @s.byteslice(@a...(@inclusive ? hit[1] : hit[0]))
      @a = hit[1]
      piece
    end

    def from_back
      last = last?
      return DONE if @over
      unless @trailing
        @trailing = true
        piece = from_back
        return piece unless piece == ""
        return DONE if @over
      end
      hit = last ? nil : @search.back
      unless hit
        @over = true
        return @s.byteslice(@a...@b)
      end
      piece = @s.byteslice(hit[1]...@b)
      @b = @inclusive ? hit[1] : hit[0]
      piece
    end
  end

  # Pieces of text that were easier to find all at once than one by one.
  class Pieces < ArrayIter
    def hint = [0, nil]
    def trusted? = false
    def indexed? = false
  end

  # What each character or byte is escaped to, one after the other. A `flat_map` to std: it knows no more than what it has begun.
  class Escaped < Pieces
    def initialize(each) = (super(each.flatten(1)); @ends = each.inject([0]) { |all, e| all << all[-1] + e.size })

    def hint
      from, to = @ends.find { |k| k >= @i }, @ends.reverse_each.find { |k| k <= @j }
      return [@j - @i, @j - @i] if from >= to
      [from - @i + @j - to, nil]
    end
  end

  # `split_ascii_whitespace`: a slice of bytes that is split, without the empty pieces. That shows in `size_hint`.
  class Words < Pieces
    def initialize(s) = (super(s.ascii_words); @s = s)
    def pull = DONE.equal?(x = super) ? (@over = true; x) : x
    def pull_back = DONE.equal?(x = super) ? (@over = true; x) : x

    def hint
      lo, hi, at = 0, @s.bytesize, 0
      @a.each_with_index do |word, i|
        from = @s.byteindex(word, at)
        at = from + word.bytesize
        @over ||= i == @i - 1 && at == hi || i == @j && from == lo
        lo = at + 1 if i == @i - 1
        break hi = from - 1 if i == @j
      end
      [0, @over ? 0 : hi - lo + 1]
    end
  end

  # What a pattern fits in a text, in the order in which it is asked for.
  class Hits < Iter
    def initialize(search, &made) = (@search, @made = search, made)
    def pull = (hit = @search.front) ? @made.(*hit) : DONE
    def pull_back = (hit = @search.back) ? @made.(*hit) : DONE
    def hint = [0, nil]
    def fork = @search = @search.dup
  end

  class CharIndices < CharsIter
    def initialize(s)
      super(s.chars.map!(&:to_sym))
      @offset = 0
      @tail = s.bytesize
    end

    attr_reader :offset

    def pull
      return DONE if DONE.equal?(c = super)
      at = @offset
      @offset += c.name.bytesize
      Tuple[at, c]
    end

    def pull_back = DONE.equal?(c = super) ? DONE : Tuple[@tail -= c.name.bytesize, c]

    def each
      until DONE.equal?(x = pull)
        yield x
      end
    end

    def nth_item(n) = (n.times { pull }; pull)
    def nth_back_item(n) = (n.times { pull_back }; pull_back)
    def rest_array = @a[@i...@j]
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
    def release = @gone ? nil : (@gone = true; toss(@x))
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

  class Successors < Iter
    def initialize(first, f) = (@cur, @f = first, f)
    def hint = @cur.some? ? [1, nil] : [0, 0]
    def fork = (@cur = @cur.map { |x| renewed(x) } if @cur.some?; super)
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
    def left = can?(:len) ? ask(:len) : exactly
    def len = left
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
    def flat? = !!@it&.flat?
    def folding_back = @it.folding_back

    # The closure that looks at each item. If it panics, the item it looked at is dropped.
    def tester = @owned ? method(:test) : @f
    def test(x) = @owned ? Rust.or_toss(self, x) { @f.call(x) } : @f.call(x)
  end

  class ByRef < Adapter
    module Proxy
      %i[pull pull_back hint left len trusted? indexed? rest_array into_slice release remainder].each { |m| define_method(m) { @it.public_send(m) } }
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
    def fused? = false
    def fold_each(&) = @it.each(&)
    def try_each(&) = @it.each(&)
    def release = @it.release

    def back_each
      until DONE.equal?(x = @it.pull_back)
        yield x
      end
    end
  end

  class Guessing < ByRef
    def initialize(it, counted) = (@it, @counted = it, counted)
    def hint = @counted ? @it.hint : [0, nil]
    def trusted? = false
    def indexed? = false
    def fold_each(&) = @it.fold_each(&)
    def release = @it.release
  end

  class Map < Adapter
    def in_place? = @it.in_place?
    def pull = DONE.equal?(x = @it.pull) ? x : @f.call(x)
    def pull_back = DONE.equal?(x = @it.pull_back) ? x : @f.call(x)
    def trusted? = @it.trusted?
    def indexed? = @it.indexed?
    def left = @it.left
    def len = @it.len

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

  # Of RefCells. Where in std it is that one turns out to be in use depends on how the iterator is run.
  class ClonedCells < Cloned
    def initialize(it, how) = (@how = how; super(it, ->(x) { look(x, @lined_up ? "core/src/iter/adapters/cloned.rs:73:55" : "core/src/ops/function.rs:250:5") }))
    def look(x, place) = x.state < 0 ? Rust.panic_in(place, +"RefCell already mutably borrowed") : @how.call(x)
    def each = @it.each { |x| yield @f.call(x) }
    def fold_each = @it.fold_each { |x| yield(@lined_up ? @f.call(x) : look(x, "core/src/ops/function.rs:166:5")) }
    def back_each = @it.back_each { |x| yield look(x, "core/src/ops/function.rs:166:5") }
    def try_each = @it.try_each { |x| yield look(x, "core/src/iter/adapters/cloned.rs:30:32") }
    def line_up = @lined_up = indexed?
  end

  class Copied < Map
    def nth_item(n) = DONE.equal?(x = @it.nth_item(n)) ? x : x.deep_dup
    def nth_back_item(n) = DONE.equal?(x = @it.nth_back_item(n)) ? x : x.deep_dup
    def count = @it.count
    def rest_array = @it.rest_array
  end

  class Inspect < Adapter
    def in_place? = @it.in_place?
    def left = @it.left
    def len = @it.len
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
    # `each`: how long every inner iterator is, if they are arrays, or :maybe if they have one item at most. `lent`: are they `&[T; N]`?
    def initialize(it, each, lent = nil)
      @it = (@steady = it.fused?) ? it : Fuse.new(it)
      @each, @lent = each, lent
      @front, @rear = nil, nil # (in this order: a clone is made part by part)
    end

    def fused? = @steady

    # How to go through one of them, if that is more than Rust.iter.
    def opening(&f) = (@open = f; self)

    def outer(x)
      return (@open ? @open.(x) : Rust.iter(x)).tap { |it| it.owned ||= @owned } unless DONE.equal?(x)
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
      @it.use_up(-> { x, out = out, DONE; toss(x) }) { |x| parts.(outer(x)) }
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
      by_value = @inner_first == :rear
      @rear&.folding_back if by_value
      @rear&.back_each(&)
      end_of_rear
      @it.folding_back if by_value
      @it.back_each { |x| (old, @rear = @rear, outer(x)); old&.release; @rear.folding_back if by_value; @rear.back_each(&) }
      end_of_rear
      @front&.folding_back if by_value
      @front&.back_each(&)
      end_of_front
    end
  end

  class Enumerate < Adapter
    def in_place? = @it.in_place?
    def initialize(it) = (@it, @n = it, 0; nil)
    def pull = DONE.equal?(x = @it.pull) ? x : Tuple[(@n += 1) - 1, x]
    def pull_back = DONE.equal?(x = @it.pull_back) ? x : Tuple[@n + @it.left, x]
    def left = @it.left
    def len = @it.len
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

  class Rev < Adapter
    def pull = @it.pull_back
    def pull_back = @it.pull
    def nth_item(n) = @it.nth_back_item(n)
    def nth_back_item(n) = @it.nth_item(n)
    def advance(n) = @it.advance_back(n)
    def advance_back(n) = @it.advance(n)
    def trusted? = @it.trusted?
    def left = @it.left
    def len = @it.len
    def fold_each(&)
      @it.folding_back
      @it.back_each(&)
    end

    def folding_back = @by_value = true

    def try_each(&) = @it.back_each(&)
    def back_each(&) = @by_value ? @it.fold_each(&) : @it.try_each(&)
  end

  class Take < Adapter
    def left = exactly
    def len = exactly
    def in_place? = @it.in_place?
    def initialize(it, n) = (@it, @n = it, n)
    def pull = @n > 0 ? (@n -= 1; @it.pull) : DONE
    def trusted? = @it.trusted?
    def fold_each(&) = (@it.line_up; try_each(&))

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
      return if @n == 0 || !past_extra
      @it.folding_back if @by_value
      @it.back_each(&)
    end

    def past_extra
      return true if (more = extra) == 0
      return false if DONE.equal?(x = @it.nth_back_item(more - 1))
      toss(x)
      true
    end

    def folding_back = @by_value = true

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
      n = @it.left
      toss(@it.nth_back_item(n - 1)) if n > 0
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
    def left = exactly
    def len = exactly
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

    def folding_back = nil # it has to stop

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
    def folding_back = nil

    # A fold starts with `next`, and goes on by `nth`.
    def try_each
      if @first
        @first = false
        return if DONE.equal?(x = @it.pull)
        yield x
      end
      yield x until DONE.equal?(x = @it.nth_item(@step - 1))
    end

    def fold_each(&) = try_each(&)

    def back_each
      return if DONE.equal?(x = pull_back)
      yield x
      yield x until DONE.equal?(x = @it.nth_back_item(@step - 1))
    end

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
    def flat? = !!(@a&.flat? || @b&.flat?)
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
    def left = exactly
    def len = exactly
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
      seen, @peeked = @peeked, nil
      Rust.or_drop(-> { release }) { @peeked = [DONE.equal?(seen[0]) ? DONE : renewed(seen[0])] } if seen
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
    def left = @it ? @it.left : 0
    def len = @it ? @it.len : 0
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

  class Puller < Adapter
    def hint = [0, nil]
    def pull = @f.call.unwrap_or(DONE)
    def fused? = false
    def forgets? = false
    def folding_back = nil
    def release = drop_once(@f)
  end

  class RepeatWith < Puller
    def hint = ENDLESS
    def pull = @f.call
    def trusted? = true
    def fused? = true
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
    def fork
      super
      had, @state = @state, nil
      Rust.or_drop(-> { release }) { @state = Cell.new(renewed(had.v)) } if had
    end

    def holding(parts) = (@holding = parts; self)
    def release
      super
    ensure
      how, @holding = @holding, nil
      Rust.drop_parts(@state.v, how) if how && @state
    end
  end

  # Runs until something says None or Err, and keeps that.
  class Shunt < Adapter
    attr_reader :failed
    def hint = [0, @failed ? 0 : @it.hint[1]]

    def pull = try_each { |x| return x }.then { DONE }
    # (Every `next` is a try_fold of its own, as an iterator of the program's may notice.)
    def each(&) = @it.fused? && !@it.flat? ? try_each(&) : super
    def fold_each(&) = try_each(&)
    def in_place? = @it.in_place?

    def try_each
      @it.try_each do |x|
        next yield(x.unwrap) if x.is_a?(@f)
        break @failed = x
      end
    end
  end

  class Intersperse < Adapter
    def initialize(it, sep) = (@it, @sep = Peekable.new(it, false), sep)

    def pull
      return @it.pull unless @started
      @gap = !@gap
      return @it.pull unless @gap
      DONE.equal?(@it.look) ? DONE : @sep.deep_dup
    ensure
      @started = true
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
    alias iter_mut iter
    def iter_mut_ref = PairIter.new(self, 0, size, ref: true)
    def values_mut = ListIter.new(@vs)
    def values_mut_ref = ValueRefs.new(@vs)
    def [](k) = (i = find(k)) && @vs[i]
    def fetch(k) = (i = find(k)) ? @vs[i] : raise(Panic, "no entry found for key")
    def key?(k) = !find(k).nil?
    def get(k) = (i = find(k)) ? Some[@vs[i]] : None
    alias get_mut get
    def get_mut_ref(k) = (i = find(k)) ? Some[@vs.ref_at(i)] : None
    def ref_at(k) = @vs.ref_at(find(k))
    def get_key_value(k) = (i = find(k)) ? Some[pair(i)] : None
    def remove_at(i) = (@rooted = true) && Tuple[@ks.delete_at(i), @vs.delete_at(i)]
    def remove_entry(k) = (i = find(k)) ? Some[remove_at(i)] : None
    def remove(k) = (i = find(k)) ? Some[remove_at(i)[1]] : None
    def entry(k) = Entry.new(self, k)
    def renew(k, v, &) = entry(k).or_insert_ref(v).update(&)
    def first_entry = empty? ? None : Some[Entry.new(self, @ks[0]).bare]
    def last_entry = empty? ? None : Some[Entry.new(self, @ks[-1]).bare]
    def first_pair = empty? ? None : Some[pair(0)]
    def last_pair = empty? ? None : Some[pair(size - 1)]
    def pop_first = empty? ? None : Some[remove_at(0)]
    def pop_last = empty? ? None : Some[remove_at(size - 1)]
    def ==(other) = other.is_a?(BTreeMap) && @ks == other.ks && @vs == other.vs
    def <=>(other) = to_a <=> other.to_a
    def hash = to_a.hash
    alias eql? ==
    def drain_all = PairIter.new(dup, 0, size).tap { clear }
    def clear = (initialize; nil)
    def dup = BTreeMap.new.replace(self)
    def deep_dup = twin(*(Rust.quiet?(@ks) ? [@ks.deep_dup, @vs.deep_dup] : Rust.dup_pairs(@ks, @vs) { |x| x.deep_dup }))
    def twin(ks, vs) = BTreeMap.new.set(ks, vs)
    def dup_parts(parts, how) = twin(*Rust.dup_pairs(@ks, @vs, parts) { |x, i| Rust.dup_parts(x, parts[i], how) })
    def replace(other) = set(other.ks.dup, other.vs.dup).tap { @rooted = other.rooted }
    def set(ks, vs) = (@ks, @vs = ks, vs; self)

    def append_all(o)
      return if o.empty?
      left = empty? && @rooted
      merge!(o)
      o.clear
      o.rooted = left
      nil
    end

    def merge!(other)
      other.is_a?(Iter) ? other.for_each { |k, v| self[k] = v } : other.each { |k, v| self[k] = v }
      self
    end

    def split_off(k)
      return BTreeMap.new if empty?
      i = spot(k)
      @rooted = true
      BTreeMap.new.set(@ks.slice!(i..), @vs.slice!(i..)).tap { |m| m.rooted = true }
    end

    # `toss` gets what goes, once it is out. If something panics, what nobody has looked at stays.
    def retain(toss = nil, &f) = retain_at(toss) { |i| f.(@ks[i], @vs[i]) }
    def retain_ref(toss = nil, &f) = retain_at(toss) { |i| f.(@ks[i], @vs.ref_at(i)) }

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
    def extract_if(r = (nil..), &f) = ExtractPairs.new(self, r, ->(i) { f.(@ks[i], @vs[i]) })
    def extract_if_ref(r = (nil..), &f) = ExtractPairs.new(self, r, ->(i) { f.(@ks[i], @vs.ref_at(i)) })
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
      pairs = rest_array.map { |x| renewed(x) }
      @f, @i, @j = pairs.method(:[]), 0, pairs.size
    end
  end

  # The other bound is looked at on the way, and never refused. If `f` panics, that is the end of it.
  class ExtractPairs < Iter
    def initialize(map, range, f)
      @map, @f = map, f
      lo, @hi = map.bounds(range)
      @i = map.empty? ? nil : map.reach(lo)
    end

    def hint = [0, @map.size]
    def release = nil

    def pull
      while (i = @i) && i < @map.size
        @i = nil
        break if over?(@map.ks[i])
        if @f.call(i)
          @i = i
          return @map.remove_at(i)
        end
        @i = i + 1
      end
      DONE
    end

    def over?(k)
      case @hi
      when Bound::Included then !Rust.le?(k, @hi.v)
      when Bound::Excluded then !Rust.lt?(k, @hi.v)
      end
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
    def remove(x) = @m.remove_entry(x).some?
    def take_item(x) = @m.remove_entry(x).map { |k, _| k }
    def get(x) = (i = @m.find(x)) ? Some[@m.ks[i]] : None

    def replace_item(x)
      old = get(x)
      old.some? ? @m.ks[@m.find(x)] = x : @m[x] = nil
      old
    end

    def to_a = @m.ks.dup
    def each(&) = @m.ks.each(&)
    def iter = ListIter.new(@m.ks)
    def size = @m.size
    def empty? = @m.empty?
    def clear = @m.clear
    def merge(items) = items.is_a?(Iter) ? items.for_each { |x| insert(x) } : items.each { |x| insert(x) }
    def first = @m.first_pair.map { |k, _| k }
    def last = @m.last_pair.map { |k, _| k }
    def pop_first = @m.pop_first.map { |k, _| k }
    def pop_last = @m.pop_last.map { |k, _| k }
    def retain(toss = nil) = @m.retain(toss) { |k, _| yield(k) }
    alias select! retain
    def split_off(x) = BTreeSet.new.tap { |s| s.adopt(@m.split_off(x)) }
    def adopt(m) = (@m = m; self)
    def append_all(o) = (merge(o.to_a); o.clear)

    def range(r)
      lo, hi = @m.span(r, "Set")
      VagueIter.new(@m.ks[lo...hi])
    end

    def extract_if(r = (nil..), &f) = ExtractPairs.new(@m, r, ->(i) { f.(@m.ks[i]) }).map(&:first)
    def |(o) = BTreeSet.new(o.to_a + to_a)
    def &(o) = BTreeSet.new.adopt(@m.dup.tap { |m| m.retain { |k, _| o.include?(k) } })
    def -(o) = BTreeSet.new.adopt(@m.dup.tap { |m| m.retain { |k, _| !o.include?(k) } })
    def ^(o) = (self - o) | (o - self)
    def union(o) = VagueIter.new((self | o).to_a, ->(_) { [size, o.size].max }, ->(_) { size + o.size })
    def intersection(o) = VagueIter.new((self & o).to_a, nil, ->(_) { [size, o.size].min })
    def difference(o) = VagueIter.new((self - o).to_a, ->(_) { [size - o.size, 0].max }, ->(_) { size })
    def symmetric_difference(o) = VagueIter.new((self ^ o).to_a, nil, ->(_) { size + o.size })
    def is_subset(o) = size <= o.size && @m.ks.all? { |x| o.include?(x) }
    def is_disjoint(o) = @m.ks.none? { |x| o.include?(x) }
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
    def capacity = @size + @left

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
      def remove(k) = remove_entry(k).map { |_, v| v }

      def remove_entry(_)
        at, @at = @at, nil
        Some[@table.erase(at)]
      end
    end

    def renew(k, v, &) = entry(k).or_insert_ref(v).update(&)

    def entry(k)
      hash = hash_of(k)
      at = find(k, hash)
      reserve(1) unless at
      Entry.new(Slot.new(self, hash, at), k)
    end

    def swap_key(k)
      hash = hash_of(k)
      reserve(1)
      return (place(k, nil, hash); None) unless (i = find(k, hash))
      old, @ks[i] = @ks[i], k
      Some[old]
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
    alias into_iter iter
    def into_keys = keys.iter
    alias iter_mut iter
    def iter_mut_ref = VagueIter.exact(full.map { |i| pair_ref(i) })
    def values_mut = VagueIter.exact(values)
    def values_mut_ref = VagueIter.exact(full.map { |i| @vs.ref_at(i) })
    def [](k) = (i = find(k)) && @vs[i]
    def fetch(k) = (i = find(k)) ? @vs[i] : raise(Panic, "no entry found for key")
    def key?(k) = !find(k).nil?
    def get(k) = (i = find(k)) ? Some[@vs[i]] : None
    alias get_mut get
    def get_mut_ref(k) = (i = find(k)) ? Some[@vs.ref_at(i)] : None
    def ref_at(k) = @vs.ref_at(find(k))
    def get_key_value(k) = (i = find(k)) ? Some[pair(i)] : None
    def remove_entry(k) = (i = find(k)) ? Some[erase(i)] : None
    def remove(k) = (i = find(k)) ? Some[erase(i)[1]] : None
    def drain_all = iter.fixed.tap { clear }
    def retain(toss = nil) = full.each { |i| yield(@ks[i], @vs[i]) || erase(i).then { |k, v| toss&.call(k, v) } }
    def retain_ref(toss = nil) = full.each { |i| yield(@ks[i], @vs.ref_at(i)) || erase(i).then { |k, v| toss&.call(k, v) } }
    def extract_if(&f) = Iter.picking(full, ->(i) { f.(@ks[i], @vs[i]) }) { |i| erase(i) }
    def extract_if_ref(&f) = Iter.picking(full, ->(i) { f.(@ks[i], @vs.ref_at(i)) }) { |i| erase(i) }
    def ==(other) = @size == other.size && to_a.all? { |k, v| (o = other.get(k)).some? && Rust.eq(v, o.unwrap) }

    def clear
      n = @n
      allot(n)
      nil
    end

    def shrink(least)
      least = [@size, least].max
      return allot(0) if least == 0
      resize(least) if HashTable.buckets_for(least) < @n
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
    def capacity = @m.capacity
    def reserve(n) = @m.reserve(n)
    def shrink(n) = @m.shrink(n)
    def size = @m.size
    def empty? = @m.empty?
    def clear = @m.clear
    def include?(x) = @m.key?(x)
    def insert(x) = @m.insert(x, nil).none?
    def remove(x) = @m.remove_entry(x).some?
    def get(x) = @m.get_key_value(x).map { |k, _| k }
    def take_item(x) = @m.remove_entry(x).map { |k, _| k }

    def replace_item(x)
      @m.swap_key(x)
    end

    def to_a = @m.keys
    def each(&) = to_a.each(&)
    def iter = VagueIter.exact(to_a)
    alias into_iter iter
    def drain_all = iter.fixed.tap { clear }
    def retain(toss = nil) = @m.retain(toss) { |k, _| yield(k) }
    alias select! retain
    def extract_if(&f) = @m.extract_if { |k, _| f.(k) }.map(&:first)
    def merge(items) = (@m.merge!(Rust.iter(items).map { |x| [x, nil] }); self)
    alias union union_iter
    alias intersection intersection_iter
    alias difference difference_iter
    alias symmetric_difference symmetric_difference_iter
    def subset?(o) = size <= o.size && to_a.all? { |x| o.include?(x) }
    def superset?(o) = o.subset?(self)
    def disjoint?(o) = to_a.none? { |x| o.include?(x) }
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
    def drain_all = ListIter.new([*@a]).fixed.tap { @a.clear }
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

    def append_all(o)
      @a, o.a = o.a, @a if size < o.size
      start = size
      @a.append_all(o.a)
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

    def into_sorted_vec
      (@a.size - 1).downto(1) do |n|
        @a[0], @a[n] = @a[n], @a[0]
        sift_down(0, n)
      end
      @a
    end

    # Dropping what peek_mut() gave puts the top back in order.
    def peek_mut_ref = empty? ? None : Some[IndexRef.new(@a, 0)] # `peek`, where a reference has to know its place
    def peek_mut = empty? ? None : Some[Guard.new(Top.new(self)) { sift_down(0) unless @a.empty? }]
    def self.pop_top(guard) = guard.cell.pop

    class Top
      include Cellular
      def initialize(heap) = @heap = heap
      def v = @heap.a[0]
      def v=(x)
        @changed = true
        @heap.a[0] = x
      end
      def pop = @heap.pop.unwrap
      # Until the top is where it belongs, std has a heap of one.
      def abandon = @changed && @heap.a.slice!(1..)
    end
  end

  # std::cell::OnceCell: a Cell that prints differently.
  class OnceCell < Cell
    def dup_parts(parts, how) = OnceCell.new(Rust.dup_parts(@v, parts, how))

    def get_or_insert_with
      return v.unwrap if v.some?
      x = yield
      Rust.panic_in("core/src/cell/once.rs:325:66", "reentrant init") if v.some?
      self.v = Some[x]
      x
    end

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

    # `match map.entry(k) { Entry::Occupied(e) => ..., Entry::Vacant(e) => ... }`
    Occupied = Object.new.tap { |o| def o.===(e) = e.occupied? }
    Vacant = Object.new.tap { |o| def o.===(e) = !e.occupied? }
    def occupied? = @map.key?(@key)
    def deconstruct = [dup.bare]
    def fetch = @map.fetch(@key)

    # A vacant entry still has its key to drop, if that was given away.
    def own(parts) = (@owned = parts; self)
    def release = @owned && !occupied? ? Rust.drop_parts(@key, @owned) : nil

    def move_out(_) = @owned = nil

    def get_mut = fetch
    def get_mut_ref = IndexRef.new(@map, @key)
    def put(v) = fetch.tap { @map[@key] = v }
    def set_to(v) = (@map[@key] = v; bare)
    def take_out = @map.remove(@key).unwrap
    def take_pair = @map.remove_entry(@key).unwrap

    def initialize(map, key) = (@map, @key = map, key)

    def or_insert(v)
      @map[@key] = v unless @map.key?(@key)
      @map.fetch(@key)
    end

    def or_insert_with
      @map[@key] = yield unless @map.key?(@key)
      @map.fetch(@key)
    end

    def or_insert_ref(v) = (or_insert(v); IndexRef.new(@map, @key))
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

    def and_modify
      yield @map.fetch(@key) if @map.key?(@key)
      self
    end

    def and_modify_ref
      yield IndexRef.new(@map, @key) if @map.key?(@key)
      self
    end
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
  NEW_UPPER = "19b>a7dc 264>a7cb 277>a7dd 27c>a7e2 1c8a>1c89 a7cd>a7cc a7cf>a7ce a7d3>a7d2 a7d5>a7d4 a7db>a7da ab4b-ab4c>ab6c 10d70-10d85>10d50 16ebb-16ed3>16ea0 1df41>1df40 1df49>1df48 1df4b>1df4a 1df4e>1df4d 1df52>1df51 1df69>1df68 1df6b>1df6a 1df6d>1df6c 1df6f>1df6e 1df73>1df72 1df75>1df74 1df77>1df76 1df79>1df78 1df7b>1df7a 1df7d>1df7c 1df7f>1df7e 1df95>53"
  NEW_LOWER = "1c89>1c8a a7cb>264 a7cc>a7cd a7ce>a7cf a7d2>a7d3 a7d4>a7d5 a7da>a7db a7dc>19b a7dd>277 a7e2>27c ab6c-ab6d>ab4b 10d50-10d65>10d70 16ea0-16eb8>16ebb 1df40>1df41 1df48>1df49 1df4a>1df4b 1df4d>1df4e 1df51>1df52 1df68>1df69 1df6a>1df6b 1df6c>1df6d 1df6e>1df6f 1df72>1df73 1df74>1df75 1df76>1df77 1df78>1df79 1df7a>1df7b 1df7c>1df7d 1df7e>1df7f"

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

    def case_map(text)
      text.split.each_with_object({}) do |r, map|
        from, to = r.split(">")
        a, b = spans(from)[0]
        (a..b).each { |n| map[[n].pack("U")] = [to.hex + n - a].pack("U") }
      end
    end

    def upcase(s)
      up = s.upcase
      return up if up.ascii_only?
      @upper ||= case_map(NEW_UPPER)
      @upper_set ||= Regexp.union(@upper.keys)
      up.gsub(@upper_set, @upper)
    end

    # The one rule that depends on the neighbours is that a word ends in another small sigma than the others.
    def downcase(s)
      return s.downcase if s.ascii_only?
      s = s.gsub("\u03A3") { $`.match?(/\p{Cased}\p{Case_Ignorable}*\z/) && !$'.match?(/\A\p{Case_Ignorable}*\p{Cased}/) ? "\u03C2" : "\u03C3" }
      @lower ||= case_map(NEW_LOWER)
      @lower_set ||= Regexp.union(@lower.keys)
      s.downcase.gsub(@lower_set, @lower)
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
    def write_fmt(text) = text.is_a?(::String) ? write_str(text) : answer { text.write_to(self) }
    def fmt(x, type) = answer { show(x, type) }
    def pad(s) = answer { put_padded(s) }
    def pad_integral(pos, prefix, digits) = answer { number(pos ? "" : "-", @opts[:alt] ? prefix : "", digits) }

    def pad_whole(s) = with(@opts.merge(prec: nil)).pad(s)
    def fill_char = (@opts[:fill] || " ").to_sym
    def plus? = !!@opts[:plus]
    def minus? = !!@opts[:minus]
    def zero? = !!@opts[:zero]
    def alternate? = !!@opts[:alt]
    def flags = (plus? ? 1 : 0) | (minus? ? 2 : 0) | (alternate? ? 4 : 0) | (zero? ? 8 : 0) | { "x" => 16, "X" => 32 }.fetch(@opts[:hex], 0)
    def width_opt = (w = @opts[:width]) ? Some[w] : None
    def precision_opt = (p = @opts[:prec]) ? Some[p] : None
    def align_opt = (a = @opts[:align]) ? Some[{ "<" => Alignment::Left, ">" => Alignment::Right, "^" => Alignment::Center }[a]] : None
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

  class Alignment < Enum
    %i[Left Right Center].each { |n| const_set(n, unit(n)) }
  end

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
    def as_str = @pieces.all?(::String) ? Some[@pieces.join] : None
    def deliver(&sink) = (f = Formatter.new(&sink)).answer { write_to(f) }
  end

  # fmt::from_fn
  class FromFn
    include Value
    def self.from(&f) = new(f)
    def initialize(f) = @f = f
    def drop_fields = @f = Rust.drop(@f)
    def fmt(f) = @f.call(f)
    def fmt_debug(f) = @f.call(f)
    def deep_dup = self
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
    def source = None
    def description! = "description() is deprecated; use Display"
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

  class TryFromIntError < Struct
    tuple_fields :_0
    def to_s = IntErrorKind::MESSAGES[@_0]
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

  class CharTryFromError < Struct
    tuple_fields :_0
    def to_s = "converted integer out of range for `char`"
  end

  class TryFromCharError < Struct
    tuple_fields :_0
    def to_s = "unicode code point out of range"
  end

  class TryFromSliceError < Struct
    tuple_fields :_0
    def to_s = "could not convert slice to array"
  end

  class DecodeUtf16Error < Struct
    fields :code
    def to_s = "unpaired surrogate found: #{@code.to_s(16)}"
    def fmt(f) = f.write_str(to_s)
  end

  class FromUtf16ErrorKind < Enum
    LoneSurrogate = unit(:LoneSurrogate)
    OddBytes = unit(:OddBytes)
  end

  class FromUtf16Error < Struct
    fields :kind
    def to_s = "invalid utf-16: #{@kind.equal?(FromUtf16ErrorKind::OddBytes) ? "odd number of bytes" : "lone surrogate found"}"
  end

  class Utf8Error < Struct
    fields :valid_up_to, :error_len

    def description! = "description() is deprecated; use Display"
    def cause! = source

    def fmt(f) = f.write_str(to_s) # never padded
    def to_s
      return "incomplete utf-8 byte sequence from index #{@valid_up_to}" if @error_len.none?
      "invalid utf-8 sequence of #{@error_len.unwrap} bytes from index #{@valid_up_to}"
    end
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

  class Utf8Chunk < Struct
    fields :valid, :invalid
  end

  class FromUtf8Error < Struct
    fields :bytes, :error
    def to_s = @error.to_s
    def fmt(f) = @error.fmt(f)
    def into_bytes = @bytes
  end

  # ---- single precision ----

  class FpCategory < Enum
    %i[Nan Infinite Zero Subnormal Normal].each { |n| const_set(n, unit(n)) }
  end

  # What f32 and f64 work out the same way, each in its own precision.
  module Real
    def powi(n)
      r = make(1.0)
      a = self
      k = n.abs
      loop do
        r *= a if k.odd?
        k >>= 1
        break if k == 0
        a *= a
      end
      n < 0 ? make(1.0) / r : r
    end

    def rem_euclid_f(o) = (r = frem(o)) < 0 ? r + o.abs : r

    def div_euclid_f(o)
      q = (self / o).trunc_f
      frem(o) < 0 ? (o > 0 ? q - 1.0 : q + 1.0) : q
    end

    def atanh_f = ((self * 2.0) / (make(1.0) - self)).log1p * 0.5
    def abs_sub(o) = nan? || o.nan? ? make(::Float::NAN) : (self > o ? self - o : make(0.0))
    def max_f(o) = nan? ? o : (o.nan? || self > o || (self == o && !negative_sign?) ? self : o)
    def min_f(o) = nan? ? o : (o.nan? || self < o || (self == o && negative_sign?) ? self : o)

    def clamp_f(a, b)
      raise Panic, "min > max, or either was NaN. min = #{Rust.debug(a)}, max = #{Rust.debug(b)}" unless a <= b
      self < a ? a : (self > b ? b : self)
    end

    def classify
      return FpCategory::Nan if nan?
      return FpCategory::Infinite if infinite?
      return FpCategory::Zero if self == 0
      abs < self.class::MIN_NORMAL ? FpCategory::Subnormal : FpCategory::Normal
    end
  end

  # An f32 is a Float that gets rounded to 24 bits after every step.
  class F32
    include Comparable
    include Real
    attr_reader :to_f

    MAX = 3.4028234663852886e38
    MIN_NORMAL = 1.1754943508222875e-38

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
    def total_key = (b = to_bits) >> 31 == 0 ? b : (1 << 31) - 1 - b
    def +(o) = F32.new(@to_f + o.to_f)
    def -(o) = F32.new(@to_f - o.to_f)
    def *(o) = F32.new(@to_f * o.to_f)
    def /(o) = F32.new(@to_f / o.to_f)
    def -@ = nan? ? F32.from_bits(to_bits ^ 1 << 31) : F32.new(-@to_f)
    def frem(o) = F32.new(@to_f.frem(o.to_f))
    def ==(o) = @to_f == o.to_f
    def <=>(o) = @to_f <=> o.to_f
    %i[< <= > >=].each { |op| define_method(op) { |o| @to_f.public_send(op, o.to_f) } }
    def eql?(o) = o.is_a?(F32) && self == o
    def hash = @to_f.hash
    def to_s = Rust.float(self, false)
    def nan? = @to_f.nan?
    def infinite? = @to_f.infinite?
    def finite? = @to_f.finite?
    def negative_sign? = @to_f.negative_sign?
    def abs = nan? ? F32.from_bits(to_bits & 0x7FFFFFFF) : F32.new(@to_f.abs)
    def trunc_f = F32.new(@to_f.trunc_f)
    def log1p = libm(:log1pf)
    def next_up = nan? || @to_f == ::Float::INFINITY ? self : (@to_f == 0 ? F32.from_bits(1) : F32.from_bits(to_bits + (@to_f > 0 ? 1 : -1)))
    def next_down = -(-self).next_up

    # Rust asks the platform's maths library, so we do as well: its last digit is its own. If Ruby
    # was built without a way to call it, the double-precision answer, rounded, is as good as any.
    def libm(name, o = nil)
      return F32.new(Rust.libm(name, @to_f) { (m = DOUBLES[name]) && @to_f.respond_to?(m) ? @to_f.public_send(m) : Math.public_send(m, @to_f) }) unless o
      F32.new(Rust.libm(name, @to_f, o.to_f) { name == :powf ? @to_f.powf(o.to_f) : Math.public_send(DOUBLES[name], @to_f, o.to_f) })
    end

    DOUBLES = {
      sinf: :sin, cosf: :cos, tanf: :tan, asinf: :asin, acosf: :acos, atanf: :atan, atan2f: :atan2, sinhf: :sinh, coshf: :cosh,
      tanhf: :tanh, asinhf: :asinh, acoshf: :acosh, expf: :exp, exp2f: :exp2, expm1f: :expm1, logf: :ln, log10f: :log10,
      log2f: :log2, log1pf: :log1p, cbrtf: :cbrt, hypotf: :hypot
    }.freeze

    def mul_add(a, b) = F32.new(Rust.libm(:fmaf, @to_f, a.to_f, b.to_f) { Rust.fused(@to_f, a.to_f, b.to_f, 24) })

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
    # What std has left of it when C ends the thread.
    def nameless = ThreadHandle.new(nil, @id)
    def id = ThreadId.new(@id)
    def name = @label ? Some[@label] : None
    def deep_dup = self
    def fmt_debug(f) = f.debug_struct("Thread").field("id", id).field("name", name).finish_non_exhaustive

    def park(limit = nil)
      @m.synchronize do
        limit ? (@cv.wait(@m, limit) unless @token) : (@cv.wait(@m) until @token)
        @token = false
      end
      nil
    end

    def unpark
      @m.synchronize do
        @token = true
        @cv.signal
      end
      nil
    end
  end

  class JoinHandle
    attr_reader :thread

    def initialize(name = nil, &body)
      @thread, @m = ThreadHandle.new(name), ::Thread::Mutex.new
      @task = JoinHandle.start do
        ::Thread.current.report_on_exception = false
        @thread.adopt
        finish(run(body))
      ensure
        LocalKey.finish
        ThreadEnd.finish if defined?(ThreadEnd)
      end
    end

    # Ruby counts the stack of a new thread as if it were garbage to come. Where stacks are large (see `Rust.run`) each
    # thread would have it go through all objects; so whoever makes many tells it to forget about them.
    def self.start(&)
      size = (@stack ||= ENV["RUBY_THREAD_VM_STACK_SIZE"].to_i)
      return ::Thread.new(&) if size < 1 << 24 || (@started = @started.to_i + 1) < 20
      @forget ||= begin
        Rust.load_fiddle
        ::Fiddle::Function.new(::Fiddle::Handle::DEFAULT["rb_gc_adjust_memory_usage"], [::Fiddle::TYPE_LONG_LONG], ::Fiddle::TYPE_VOID, need_gvl: true)
      rescue ::LoadError, ::StandardError
        ->(_) {}
      end
      paused = ::GC.disable
      begin
        ::Thread.new(&).tap { @forget.call(-size) }
      ensure
        ::GC.enable unless paused
      end
    end

    def run(body)
      Ok[body.call]
    rescue *PANICS => e
      Rust.overflowed if e.is_a?(SystemStackError)
      Rust.panic_starts(e)
      Err[Rust.payload(e)]
    rescue ::StandardError, ::ScriptError => e
      raise if Rust.const_defined?(:Tests)
      Rust.broken(e)
    ensure
      Rust.drop(body)
    end

    # What a thread leaves behind belongs to its handle. If that is gone, nobody will ask for it.
    def finish(result)
      @failed = result.is_a?(Err)
      Rust.let_go(result, "thread result panicked on drop") if @m.synchronize { (@result = result; @left) }
      result
    end

    def release
      return if @joined
      result = @m.synchronize { (@left = true; @result) }
      Rust.let_go(result, "thread result panicked on drop") if result
    end

    def failed? = !@joined && @failed
    def join = (@joined = true; @task.value)
    def wait = @task.value
    def is_finished = !@task.alive?
    def fmt_debug(f) = f.write_str("JoinHandle { .. }")
  end

  class Builder
    include Replaced
    def name(s) = (@name = s; self)
    def stack_size(n) = (@size = n; self)
    def spawn(&f) = Ok[JoinHandle.new(checked, &f)]
    def spawn_scoped(scope, &f) = Ok[scope.spawn(checked, &f)]

    def checked
      at = @name&.b&.index("\0") or return @name
      Rust.panic_in("std/src/thread/thread.rs:25:40", "thread name may not contain interior null bytes: NulError(#{at}, #{Rust.debug(@name.bytes)})")
    end

    def fmt_debug(f) = f.debug_struct("Builder").field("name", @name ? Some[@name] : None).field("stack_size", @size ? Some[@size] : None).field("no_hooks", false).finish
  end

  class ThreadId
    attr_reader :n
    def initialize(n) = @n = n
    def fmt_debug(f) = f.write_str("ThreadId(#{@n})")
    def ==(o) = o.is_a?(ThreadId) && @n == o.n
    alias eql? ==
    def hash = @n.hash
  end

  class Scope
    # Leaves only when every thread is done, and complains about panics nobody has looked at.
    def self.run
      s = new
      out = begin
        yield(s)
      ensure
        s.finish
      end
      raise Panic, "a scoped thread panicked" if s.failed?
      out
    end

    def initialize = @handles = []
    def spawn(name = nil, &f) = JoinHandle.new(name, &f).tap { |h| @handles << h }
    def finish = @handles.each(&:wait) # a thread may still add to them
    def failed? = @handles.any?(&:failed?)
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

  # A thread_local!. Values that need dropping go when their thread ends, last one first.
  # C's errno, for programs that look at it. Every thread has one. Ruby's own system calls change the real one all the time,
  # so it only has what the program left there while a C function runs.
  module LastError
    def self.cell = Thread.current.thread_variable_get(:last_error) || Cell.new(0).tap { |c| Thread.current.thread_variable_set(:last_error, c) }
    def self.place = Ptr.of(cell, T::I32)
    def self.failed(e) = (cell.v = e.errno)

    def self.real
      Thread.current.thread_variable_get(:real_error) || begin
        @where ||= Rust.ffi_raw(RUBY_PLATFORM.include?("darwin") ? "__error" : "__errno_location", [], :ptr, nil)
        @where.call.tap { |p| Thread.current.thread_variable_set(:real_error, p) }
      end
    end

    def self.watch(f)
      lambda do |*args|
        c = cell
        real[0, 4] = [c.v].pack("l")
        f.call(*args).tap { c.v = Fiddle.last_error }
      end
    end
  end

  class LocalKey
    def self.table
      t = ::Thread.current
      t.thread_variable_get(:rust_locals) || {}.compare_by_identity.tap { |h| t.thread_variable_set(:rust_locals, h) }
    end

    def self.finish
      ThreadEnd.run_first if defined?(ThreadEnd)
      t = table
      while (key = t.keys.reverse.find { |k| k.drops && t[k] != :gone })
        v, t[key] = t[key], :gone
        Rust.drop(v[0])
      end
    end

    attr_reader :drops
    def initialize(drops = false, &init) = (@drops, @init = drops, init)

    def slot
      t = LocalKey.table
      return if t[self] == :gone
      return t[self] if t[self]
      v = [@init.call]
      t.delete(self)
      t[self] = v
    end

    def v = (slot || raise(Panic, "cannot access a Thread Local Storage value during or after destruction: AccessError"))[0]
    def with = yield(v)

    # Replaces what is in the cell. If there is none yet, this one saves running the initializer.
    def put(cell)
      t = LocalKey.table
      return t[self] = [cell] unless t[self]
      old = v.swap(cell.v)
      Rust.drop(old) if @drops
      nil
    end

    def try_with = (s = slot) ? Ok[yield(s[0])] : Err[AccessError[]]
    def with_borrow = Rust.using(v.borrow!) { |g| yield(g.v) }
    def with_borrow_mut = Rust.using(v.borrow_mut!) { |g| yield(g.v) }
    def with_borrow_mut_ref = Rust.using(v.borrow_mut!) { |g| yield(g) }
    def fmt_debug(f) = f.write_str("LocalKey { .. }")
  end

  class AccessError < Struct
    def to_s = "already destroyed"
  end

  class Mutex < Cell
    attr_reader :m

    def initialize(v) = (@v, @m, @poisoned, @locked = v, ::Thread::Mutex.new, false, 0)
    def is_poisoned = @poisoned
    def clear_poison = (@poisoned = false; nil)
    def checked(x) = @poisoned ? Err[PoisonError.new(x)] : Ok[x]

    # A guard that is dropped by a panic, one that began after the lock was taken, leaves its mark.
    def guard
      calm = !Rust.panicking?
      Guard.new(self) do
        @poisoned = true if calm && Rust.panicking?
        @m.unlock
      end
    end

    # Whoever locks it again and again may be waiting for somebody else to change what is in it. Here only one thread runs
    # at a time, for a tenth of a second, and that would all be spent on looking.
    def lock
      ::Thread.pass if (@locked += 1) & 63 == 0
      @m.lock
      checked(guard)
    end

    def try_guard = @m.try_lock ? Some[checked(guard)] : (::Thread.pass; None)
    def into_inner = checked(@v)
    def get_mut = checked(@v)
    def get_mut_ref = checked(inside)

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
    def get_mut = @inner
    def get_mut_ref = FieldRef.new(self, :@inner)
    def ==(other) = equal?(other)
  end

  class RwLock < Cell
    attr_writer :readers

    def initialize(v) = (@v, @m, @cv, @readers, @poisoned, @claimed = v, ::Thread::Mutex.new, ::Thread::ConditionVariable.new, 0, false, 0)
    def fmt_debug(f) = f.debug_struct("RwLock").field("data", @v).field("poisoned", @poisoned).finish_non_exhaustive
    def is_poisoned = @poisoned
    def clear_poison = (@poisoned = false; nil)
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
    def try_read_guard = claim_read(false) ? Some[checked(reading)] : None
    def try_write_guard = claim_write(false) ? Some[checked(writing)] : None

    def self.downgrade(guard)
      guard.forget
      lock = guard.cell
      lock.update { lock.readers = 1 }
      lock.reading
    end

    def into_inner = checked(@v)
    def get_mut = checked(@v)
    def get_mut_ref = checked(inside)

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

  class Condvar
    include Replaced
    def initialize = @cv = ::Thread::ConditionVariable.new
    def wait(g) = (@cv.wait(g.cell.m); g.cell.checked(g))
    def wait_while(g) = (@cv.wait(g.cell.m) while yield(g.v); g.cell.checked(g))
    def wait_while_ref(g) = (@cv.wait(g.cell.m) while yield(g); g.cell.checked(g))
    # Whether it was woken up in time.
    def wait_up_to(g, ns) = !!@cv.wait(g.cell.m, Rust.seconds(ns))
    def notify_one = (@cv.signal; nil)
    def notify_all = (@cv.broadcast; nil)
    def fmt_debug(f) = f.write_str("Condvar { .. }")
  end

  class Barrier
    include Replaced
    def initialize(n) = (@n, @here, @round, @m, @cv = n, 0, 0, ::Thread::Mutex.new, ::Thread::ConditionVariable.new)
    def fmt_debug(f) = f.write_str("Barrier { .. }")

    # The last one to arrive is the leader.
    def wait
      @m.synchronize do
        round = @round
        if (@here += 1) >= @n
          @here = 0
          @round += 1
          @cv.broadcast
          next true
        end
        @cv.wait(@m) while round == @round
        false
      end
    end
  end

  # std::sync::Once, and what OnceLock and LazyLock are built on.
  class Once
    include Replaced
    def deep_dup = self.class.new # only a constant's, which nobody has used
    def initialize = (@state, @m, @cv = :new, ::Thread::Mutex.new, ::Thread::ConditionVariable.new)
    def is_completed = @state == :done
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
    def get_or_init = (fill { yield } unless @v.some?; @v.unwrap)
    def get_or_init_ref = (fill { yield } unless @v.some?; @v.ref_at(0))
    def get = @v
    def get_mut = @v
    def get_mut_ref = as_mut_ref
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
    def initialize(&f) = (@f, @once = f, Once.new)

    def v
      Rust.panic_in("std/src/sync/lazy_lock.rs:475:5", "LazyLock instance has previously been poisoned") if @once.poisoned?
      @once.call_once { @v = @f.call } unless @once.is_completed
      @v
    end

    def v=(x)
      v
      @v = x
    end

    def inside = Ref.new(-> { v }, ->(x) { self.v = x })
    def get = @once.is_completed ? Some[@v] : None
    def get_mut = get
    def get_mut_ref = @once.is_completed ? Some[inside] : None
    def fmt_debug(f) = f.debug_tuple("LazyLock").field(@once.is_completed ? @v : Arguments["<uninit>"]).finish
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
    def fetch_add(x, _) = step { |v| v + x }
    def fetch_sub(x, _) = step { |v| v - x }
    def fetch_max(x, _) = step { |v| [v, x].max }
    def fetch_min(x, _) = step { |v| [v, x].min }
    def fetch_or(x, _) = step { |v| v | x }
    def fetch_and(x, _) = step { |v| v & x }
    def fetch_xor(x, _) = step { |v| v ^ x }
    def fetch_nand(x, _) = step { |v| @type == :bool ? !(v & x) : ~(v & x) }
    def fetch_not(_) = step { |v| @type == :bool ? !v : ~v }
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

    def compare_exchange(want, new, _, o, at = [4443, 4444])
      return illegal(o, "failure ordering", at) if o.equal?(Ordering::Release) || o.equal?(Ordering::AcqRel)
      old = @m.synchronize do
        old = v
        return Ok[old].tap { self.v = new } if old == want
        old
      end
      Err[look(old)]
    end

    # The closure runs outside the lock, and again if somebody was faster.
    def fetch_update(_, o)
      load(o)
      loop do
        old = v
        new = yield(old)
        return Err[old] if new.none?
        return Ok[old] if @m.synchronize { v.equal?(old) || v == old ? (self.v = new.unwrap; true) : false }
      end
    end

    def atomic_update(a, b) = fetch_update(a, b) { |v| Some[yield(v)] }.unwrap
  end

  # An atomic made from a pointer to an ordinary number.
  class AtomicView < Atomic
    def initialize(cell, type) = (super(nil, type); @cell = cell)
    def v = @cell.v
    def v=(x)
      @cell.v = x
    end
  end

  class Channel
    Parcel = ::Struct.new(:item, :taken)
    attr_accessor :senders, :open

    def self.pair(bound = nil)
      c = bound ? new(bound) : Endless.new
      Tuple[(bound ? SyncSender : Sender).new(c), Receiver.new(c)]
    end

    def initialize(bound)
      @bound, @queue, @senders, @open, @waiting = bound, [], 1, true, 0
      @m, @cv = ::Thread::Mutex.new, ::Thread::ConditionVariable.new
    end

    def rest = @queue.map(&:item)
    def room? = @bound.nil? || @queue.size < [@bound, 1].max

    def send(x)
      @m.synchronize do
        @cv.wait(@m) until !@open || room?
        next Err[SendError[x]] unless @open
        put(x)
      end
    end

    # With no buffer at all, the two ends have to meet.
    def put(x)
      @queue << (parcel = Parcel.new(x, false))
      @cv.broadcast
      if @bound == 0
        @cv.wait(@m) until parcel.taken || !@open
        return Err[SendError[x]] unless parcel.taken || @queue.delete_if { |p| p.equal?(parcel) }.nil?
      end
      Ok[nil]
    end

    def try_send(x)
      @m.synchronize do
        next Err[TrySendError::Disconnected[x]] unless @open
        next Err[TrySendError::Full[x]] unless @bound == 0 ? @waiting > @queue.size : room?
        put(x)
      end
    end

    def recv(limit = nil)
      stop = limit && Process.clock_gettime(Process::CLOCK_MONOTONIC) + limit
      @m.synchronize do
        while @queue.empty?
          return :closed if @senders == 0
          left = stop && stop - Process.clock_gettime(Process::CLOCK_MONOTONIC)
          return :late if left && left <= 0
          @waiting += 1
          begin
            @cv.wait(@m, left)
          ensure
            @waiting -= 1
          end
        end
        parcel = @queue.shift
        parcel.taken = true
        @cv.broadcast
        [parcel.item]
      end
    end

    def leave
      @m.synchronize do
        yield
        @cv.broadcast
      end
      nil
    end
  end

  # Without a bound, Ruby's own queue will do. It never loses its turn halfway, and with it a lock that everybody
  # else then waits for.
  class Endless < Channel
    def initialize = (@queue, @senders, @open, @m, @sent = ::Thread::Queue.new, 1, true, ::Thread::Mutex.new, 0)
    # Every some thousand items the others get a turn: Ruby would only see to that every 100 ms, and by then whoever sends
    # without end is a million ahead, which costs far more to keep than to send.
    def send(x)
      return Err[SendError[x]] unless @open
      @queue << [x]
      ::Thread.pass if (@sent += 1) & 4095 == 0
      Ok[nil]
    end

    def recv(limit = nil) = (limit ? @queue.pop(timeout: limit) : @queue.pop) || (@queue.closed? && @queue.empty? ? :closed : :late)
    def leave = (@m.synchronize { yield; @queue.close if @senders == 0 }; nil)
    def rest = Array.new(@queue.size) { @queue.pop[0] }
  end

  class Sender
    include Replaced
    def initialize(c) = @c = c
    def send(x) = @c.send(x)
    def try_send(x) = @c.try_send(x)
    def deep_dup = (@c.leave { @c.senders += 1 }; self.class.new(@c))
    def release = (c, @c = @c, nil; c&.leave { c.senders -= 1 })
    def fmt_debug(f) = f.write_str("#{is_a?(SyncSender) ? "Sync" : ""}Sender { .. }")
  end

  class SyncSender < Sender; end

  class Receiver
    include Replaced
    def initialize(c) = @c = c
    def recv = (x = @c.recv) == :closed ? Err[RecvError[]] : Ok[x[0]]
    def iter = Iter.new { pull }
    def into_iter = Received.new(self)
    def pull = (x = @c.recv) == :closed ? Iter::DONE : x[0]
    def try_iter = Iter.new { (x = @c.recv(0)).is_a?(Array) ? x[0] : Iter::DONE }
    def fmt_debug(f) = f.write_str("Receiver { .. }")

    def try_recv
      x = @c.recv(0)
      return Ok[x[0]] if x.is_a?(Array)
      Err[x == :late ? TryRecvError::Empty : TryRecvError::Disconnected]
    end

    def recv_timeout(ns)
      x = @c.recv(Rust.seconds(ns))
      return Ok[x[0]] if x.is_a?(Array)
      Err[x == :late ? RecvTimeoutError::Timeout : RecvTimeoutError::Disconnected]
    end

    def release
      c, @c = @c, nil
      return unless c
      c.leave { c.open = false }
      c.rest.each { |x| Rust.drop(x) } # those after one that panics are forgotten, in std too
    end
  end

  # Owns its Receiver, so that senders notice when nobody listens any more.
  class Received < Iter
    def initialize(rx) = @rx = rx
    def pull = @rx.pull
    def release = (rx, @rx = @rx, nil; rx&.release)
  end

  # ---- async ----

  # A Rust future does nothing until polled. So does a Fiber until resumed.
  class Future
    # `unused` drops the arguments of an `async fn` whose body never got to run.
    def initialize(body, unused = nil) = (@body, @code, @unused, @fiber, @done = body, body, unused, nil, false)

    def poll(cx)
      Rust.panic_in(Rust.future_place(@code), "`async fn` resumed after completion") if @done
      @fiber ||= Fiber.new(storage: Rust.polled_by_this) do |first|
        Fiber[:rust_cx] = first
        [@body.call]
      ensure
        finish
      end
      Rust.panic_in(Rust.future_place(@code), "`async fn` resumed after panicking") unless @fiber.alive?
      r = @fiber.resume(cx)
      return Poll::Pending unless r.is_a?(Array)
      @done = true
      Poll::Ready[r[0]]
    end

    # Dropping a half-finished future unwinds it, running its drops. (Not with Fiber#kill, which forgets
    # about a panic in one of them as soon as another fiber has run meanwhile.)
    class Dropped < ::Exception; end
    def release
      begin
        @fiber.raise(Dropped.new) if @fiber&.alive? && !@done
      rescue Dropped
        nil
      end
      unused, @unused = @unused, nil
      unused.call if unused && !@fiber
      finish
    end

    def keep(closure) = (@keeps = closure; self)

    # What it captured goes when it is through, or when nobody will ask again.
    def finish
      cleanup, @cleanup = @cleanup, nil
      cleanup&.call
      body, @body = @body, nil
      Rust.drop(body) if body
      keeps, @keeps = @keeps, nil
      Rust.drop(keeps) if keeps
      nil
    end
  end

  # A future that Ruby cannot change where it is, an enum, as a `dyn Future`: with the place.
  class Placed < Future
    def initialize(place) = @place = place
    def poll(cx) = @place.v.poll(@place, cx)
    def release = Rust.drop(@place)
  end

  class Context
    attr_reader :waker
    def initialize(waker) = @waker = waker
  end

  # A Waker made from an Arc<impl Wake>. The lambdas know how to call the Wake.
  class Waker
    attr_reader :target
    def initialize(target, wake, by_ref) = (@target, @wake, @by_ref = target, wake, by_ref)
    def wake = (t, @target = @target, nil; @wake.(t); nil)
    def wake_by_ref = (@by_ref.(@target); nil)
    def will_wake(other) = other.is_a?(Waker) && target.equal?(other.target)
    def deep_dup = Waker.new(@target.deep_dup, @wake, @by_ref)
    def release = (t, @target = @target, nil; Rust.drop(t))
    def fmt_debug(f) = f.write_str("Waker { .. }")
  end

  # What a Waker is made from: no more than the two.
  class RawWaker
    attr_reader :data, :vtable
    def initialize(data, vtable) = (@data, @vtable = data, vtable)
    def deep_dup = self
    def waker = TableWaker.new(@data, @vtable)
    def ==(other) = other.is_a?(RawWaker) && data == other.data && vtable.equal?(other.vtable)
    def fmt_debug(f) = f.debug_struct("RawWaker").field("data", @data).field("vtable", @vtable).close
  end

  # The Waker made from one.
  class TableWaker < Waker
    SILENT = [->(_) { RawWaker.new(nil, SILENT) }, ->(_) {}, ->(_) {}, ->(_) {}].freeze
    def self.noop = new(nil, SILENT)

    attr_reader :data, :vtable
    def initialize(data, vtable) = (@data, @vtable = data, vtable)
    def deep_dup = @vtable[0].(@data).waker
    def wake = (@gone = true; @vtable[1].(@data); nil)
    def wake_by_ref = (@vtable[2].(@data); nil)
    def will_wake(other) = other.is_a?(TableWaker) && data == other.data && vtable.equal?(other.vtable)
    def release = @gone || (@gone = true; @vtable[3].(@data); nil)
    def fmt_debug(f) = f.write_str("Waker { .. }")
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

    # YJIT compiles no method that needs this much room for arguments. A function with hundreds of variables has a call of this that
    # is never reached, because on ARM the whole process would come to an end where YJIT compiles a call of such a function.
    def wide(*) = nil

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

    # A thread came upon a bug of Flame Fusion's, or something it cannot do. That must not look like a panic of the
    # program's, nor go unnoticed because nobody joins the thread.
    def broken(e)
      $stdout.flush
      $stderr.print e.full_message(highlight: false)
      exit!(1)
    end

    # What a main that returns a Result comes to.
    def finish(result)
      return unless result.is_a?(Err)
      $stderr.print "Error: #{debug(result.unwrap_err)}\n"
      exit(1)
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

    # A panic that carries a value: resume_unwind says nothing on the way.
    def throw_panic(value, silent)
      text = value.is_a?(Dyn) && ["&str", "String"].include?(value.tag)
      e = Thrown.new(text ? value.v : "Box<dyn Any>")
      e.payload, e.silent = value, silent
      raise e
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

    # A panic wants to leave an `extern "C"` function.
    def no_unwind(e)
      overflowed if e.is_a?(SystemStackError)
      panic_starts(e)
      why, at = "panic in a function that cannot unwind", Place.new("#{STD_SOURCE}core/src/panicking.rs", 225, 5)
      if @hook
        @call_hook.(DynAny.new(why, "&str"), Tuple[at.path, at.line, at.col])
      else
        default_panic_hook(why, at, nil, true)
      end
      abort_with("thread caused non-unwinding panic. aborting.")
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

    def set_panic_hook(hook, call) = (@hook, @call_hook = hook, call; nil)

    def take_panic_hook
      hook, @hook = @hook, nil
      hook ? Some[hook] : None
    end

    def hash_keys
      keys = ::Thread.current[:rust_hash_keys] ||= [::Random.rand(1 << 64), ::Random.rand(1 << 64)]
      keys[0] = (keys[0] + 1) % (1 << 64)
      Tuple[*keys]
    end

    # For what a method of std's says about itself, rather than about its caller.
    # Ruby cannot wait for as long as a Duration can say. Nobody lives to see thirty years pass.
    def seconds(ns) = Rational([ns, 10**18].min, 1_000_000_000)
    def cannot_clone = raise(Panic, +"RefCell already mutably borrowed")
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

    def future_place(code)
      _, line, col = code.source_location
      list = (rows[line - @first_row] || []).select { |_, place| place.kind == "~" }
      list = list.take_while { |at, _| at <= col } if col && list.size > 1
      list.empty? ? nil : list.last[1]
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

    def here
      at = panic_place(caller_locations(1))
      Tuple[at.path, at.line, at.col]
    end

    # ---- ownership ----

    # moved(x, x = nil): the old value of x, with x cleared.
    def moved(x, _) = x

    def call_once(f, *args)
      return f.v.(*args) if f.is_a?(Cellular) # `&mut f`, which stays where it is
      begin
        out = f.(*args)
        lent = f.instance_variable_get(:@lends)
        lent ? out.keep(f) : out
      ensure
        drop(f) unless lent
      end
    end

    # For a static that points at itself, which has to be there before what is in it.
    # A constant of a type with parameters that cannot be made for these does not exist.
    def if_it_can
      yield
    rescue StandardError
      nil
    end

    def fill_with(object, made)
      made.instance_variables.each { |iv| object.instance_variable_set(iv, made.instance_variable_get(iv)) }
      object
    end

    def unknowable(what) = raise(Unsupported, what)

    def forget(x) = (x.abandon if x.respond_to?(:abandon); nil)
    def leak(x) = (forget(x); x)
    def map_pin(x) = yield(x)
    def set_pinned(place, x) = (place = yield if block_given?; begin; drop(deref(place)); ensure; assign(place, x); end; nil)

    # The new value for a place, after dropping the one it had. The block is for when that panics.
    # (With the `type`: somebody may point to a part of the old one, and to that of the new one from then on.)
    def swap_in(new, old, type = nil)
      led = type && Mem.pointed(old, type)
      drop(old)
      Mem.lead_on(led, new) if led
      new
    rescue *PANICS
      Mem.lead_on(led, new) if led
      yield(new)
      raise
    end

    # `list[i] = x`, for an x that is dropped if there is no such place.
    def trade_in(list, i, x, type = nil, get = :fetch, set = :set)
      old = begin
        list.public_send(get, i)
      rescue StandardError
        drop(x)
        raise
      end
      led = type && Mem.pointed(old, type)
      begin
        drop(old)
      ensure
        Mem.lead_on(led, x) if led
        list.public_send(set, i, x) # which may change `old` itself
      end
    end

    def reset(cell, x, parts = true)
      old = cell.v
      cell.v = x
      drop_parts(old, parts)
      nil
    end

    # (`heap`: it is only a pointer to something, and that comes along. See runtime/memory.rb.)
    def overwrite(place, x, heap = false)
      old = keep(place)
      place.whole! if place.is_a?(Array) && place.broken?
      heap ? move_in(place, x) : place.replace(x)
      drop(old)
      nil
    end

    def after(x)
      yield
      x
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

    # Hands a closure to something that uses it up.
    def using(f)
      yield(f)
    ensure
      drop(f)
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
      if x.is_a?(::Set)
        items.use_up(&put)
      elsif items.trusted? || items.linked? || !x.is_a?(::Array)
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

    # Capacity means nothing to Ruby. In programs that ask for it, runtime/growth.rb takes over.
    # This much is for std::io, whose reads are as big as the buffer has room.
    # Its limits are the same everywhere, though: `size` is that of an item.
    def with_capacity(x, n, size)
      x.is_a?(::Hash) || x.is_a?(::Set) ? fits_table(n, size) : fits(n, size)
      x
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

    def capacity(x, _)
      cap = x.instance_variable_get(:@cap) || x.size
      cap = [cap * 2, x.size, 8].max if x.size > cap
      x.instance_variable_set(:@cap, cap)
    end

    def reserve_exact(x, n, size) = reserve(x, n, size)
    def reserve_deque(x, n, size, exact = false)
      panic_in("alloc/src/collections/vec_deque/mod.rs:#{exact ? 1111 : 1142}:56", +"capacity overflow") if x.size + n >= 1 << 64
      exact ? reserve_exact(x, n, size) : reserve(x, n, size)
    end

    def shrink(_, _ = 0) = nil
    def shrunk(x) = (shrink(x); x)
    def keep(x) = x.dup
    def deque(x) = x.to_a

    def try_reserve(x, n, size, exact = false)
      full = x.is_a?(::String) ? x.bytesize + n : x.size + n
      over = table?(x) ? n >= 1 << 61 || HashTable.buckets_for(full) * (size + 1) + 32 >= 1 << 63 : full * size >= 1 << 63 || full >= 1 << 64
      return Err[StdError.new("TryReserveError", "memory allocation failed because the computed capacity exceeded the collection's maximum", "TryReserveError { kind: CapacityOverflow }")] if over
      Ok[exact ? reserve_exact(x, n, size) : reserve(x, n, size)]
    end

    def range(lo, hi, open)
      ::Range.new(lo, hi, open)
    rescue ArgumentError
      Span.new(lo, hi, open)
    end

    # Steps a Range held in a variable, writing back where it has got to.
    def range_iter(cell, type = nil, wraps = false) = RangeCell.new(cell, type, wraps)

    # Functions that are written out where they are mentioned, in a program that can tell: always the same object.
    KNOWN_FNS = {}
    def known_fn(n) = KNOWN_FNS[n] ||= yield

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

    # A closure is Copy if everything in it is. (`same` tells what a copy starts with, if that is not what a clone does.)
    def copy_closure(*own, &make)
      f, now, same = make.(*own)
      again = -> { Rust.copy_closure(*now.call, &make) }
      return f.tap { f.again = again; f.copies = same ? -> { Rust.copy_closure(*same.call, &make) } : again } if f.is_a?(Proc)
      f.define_singleton_method(:deep_dup, &again)
      f.singleton_class.alias_method(:copy, :deep_dup)
      f
    end

    # A closure that is given away: whoever had it still does if it is Copy. If it owns something it is not.
    def handed(f) = (copy = copied_code(f)) ? copy : (yield; f)

    # The same for an Option or an array of closures, and what else is in there; nil if it cannot be copied.
    def copied_code(x)
      case x
      when Proc, Method then x.instance_variable_get(:@cleanup) ? nil : (x.respond_to?(:copy) ? x.copy : x)
      when Option::Some, Result then (v = copied_code(x._0)) ? x.class[v] : nil
      when Tuple then x.all? { |v| v.nil? || copied_code(v) } ? Tuple.new(x.map { |v| copied_code(v) }) : nil
      when ::Array then (all = x.map { |v| copied_code(v) }).all? ? all : nil
      when ::Integer, ::Float, F32, ::Symbol, ::String, true, None then x
      when Value then x.respond_to?(:bit_dup) && !x.respond_to?(:drop!) ? x.bit_dup : nil
      end
    end

    # Ties cleanup to a closure: it runs when the closure itself is dropped.
    def owning(f, &cleanup)
      f.instance_variable_set(:@cleanup, cleanup)
      f
    end

    # An async closure: if it is used up, the future it made has the rest of it.
    def lending(f, &cleanup)
      f.instance_variable_set(:@lends, true)
      owning(f, &cleanup)
    end

    # The key in the collection that looks like `q` once it is borrowed.
    def stored(coll, q) = (coll.respond_to?(:keys) ? coll.keys : coll.to_a).find { |k| yield(k) == q } || NOT_STORED

    # A method that takes its receiver's cell. What is in the cell may be a reference itself.
    def choose(which, a, b) = which ? a : b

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
        x = list[i]
        i += 1
        drop(x) unless x.nil?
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
      # (Early on, since the others are asked one after the other, and in many a program these are most of what is dropped.)
      when Rc, Iter, Weak, Guard, Entry, Sender, Receiver, Future, Waker, TableWaker, JoinHandle then x.release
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

    # x without the part that `path` leads to, if there is one: rustc does not know of it, and nobody drops it. Enums may be shared, so what
    # comes back for one is a copy.
    def overlook(x, at, *path, copy: false)
      return x if x.nil?
      return x.tap { x.v = overlook(x.v, at, *path) } if x.is_a?(Cellular) && x.stands_in?
      return x.is_a?(at) ? overlook(x, *path, copy: true) : x if at.is_a?(Class)
      old = at.is_a?(Symbol) ? x.instance_variable_get(at) : x[at]
      new = path.empty? ? nil : overlook(old, *path)
      return x if new.equal?(old)
      x = x.dup if copy
      if at.is_a?(Symbol) then x.instance_variable_set(at, new)
      elsif new.nil? then x.move_out(at)
      else x[at] = new
      end
      x
    end

    # drop, for something of which only parts are owned; `parts` mirrors its type.
    # Says that the array in that place of x goes in pieces, if there is one.
    def cut_part(x, path, *at)
      path.each do |i|
        return if x.nil?
        case i
        when Symbol then x = x.instance_variable_get(i)
        when Class then return unless x.is_a?(i)
        else x = x[i]
        end
      end
      x&.cut_at(*at)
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

    PACK = { u8: "C*", i8: "c*", u16: "S*", i16: "s*", u32: "L*", i32: "l*", u64: "Q*", i64: "q*", usize: "Q*", isize: "q*", f32: "F*", f64: "D*" }.freeze

    # Reinterprets the bytes of a number, or of an array of them.
    def transmute(x, from, count, to, times)
      items = count ? x.to_a : [x]
      # (An f32 by its bits: not every NaN survives becoming a Float.)
      bytes = from == :f32 ? items.map(&:to_bits).pack("L*") : items.pack(PACK.fetch(from))
      out = bytes.unpack(to == :f32 ? "L*" : PACK.fetch(to))
      out.map! { |n| F32.from_bits(n) } if to == :f32
      times ? out : out[0]
    end

    # A function from C's maths library, or what the block says if there is no way to call it.
    def libm(name, *args)
      f = (@libm ||= {}).fetch(name) { @libm[name] = find_libm(name, args.size) }
      f ? f.call(*args) : yield
    end

    def find_libm(name, arity)
      type = name.end_with?("f") ? :f32 : :f64
      ffi_raw(name.to_s, [type] * arity, type, nil)
    rescue LoadError, StandardError
      nil
    end

    # `require "fiddle"`, which needs RubyGems from Ruby 4 on.
    def load_fiddle
      require "fiddle"
    rescue LoadError
      raise if defined?(::Gem)
      require "rubygems"
      require "fiddle"
    end

    # `for (x, y) in list.iter().zip(&other)`
    def side_by_side(list, other)
      i = 0
      size = [list.size, other.size].min
      while i < size
        yield list[i], other[i]
        i += 1
      end
    end

    # x * a + b, rounded once.
    def fused(x, a, b, bits)
      plain = x * a + b
      return plain unless x.finite? && a.finite? && b.finite?
      exact = x.to_r * a.to_r + b.to_r
      exact.zero? ? plain : round_ratio(exact, bits)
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

    # extern "C": the real thing, through Fiddle. `own`: how many arguments it has names for, if it was given more.
    def ffi(name, args, ret, own = nil) = (@ffi ||= {})[[name, args, ret, own]] ||= ffi_function(name, args, ret, own)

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

    def await(f, lent = false)
      cx = Fiber[:rust_cx]
      loop do
        r = f.is_a?(Cellular) ? f.v.poll(f, cx) : f.poll(cx)
        return r.move_out(0) if r.is_a?(Poll::Ready)
        cx = Fiber[:rust_cx] = Fiber.yield(:pending)
      end
    ensure # also if whoever waits is dropped meanwhile, or this panics
      drop(f) unless lent
    end

    LOCALS = {}.compare_by_identity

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

    def option_to_i(o) = o.some? ? o.unwrap.discr : nil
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
      return b.is_a?(BTreeSet) && a.size == b.size && a.m.ks.each_index.all? { |i| eq(a.m.ks[i], b.m.ks[i]) } if a.is_a?(BTreeSet)
      return a.exclude_end? == b.exclude_end? && eq(a.begin, b.begin) && eq(a.end, b.end) if (a.is_a?(Span) || a.instance_of?(::Range)) && !b.is_a?(SpentRange)
      return b.is_a?(BTreeMap) && a.size == b.size && a.ks.each_index.all? { |i| eq(a.ks[i], b.ks[i]) && eq(a.vs[i], b.vs[i]) } if a.is_a?(BTreeMap)
      return a == b unless a.is_a?(Value) && a.method(:==).owner == Value
      a.discr_key == b.discr_key && a.deconstruct.zip(b.deconstruct).all? { |x, y| eq(x, y) }
    end

    def cmp(a, b) = Ordering.of(a <=> b)
    def partial_cmp(a, b) = (c = order(a, b)) && !(c == 0 && nan_in?(a)) ? Some[Ordering.of(c)] : None

    def holds(list, x) = list.any? { |y| eq(y, x) }
    def starts_with(list, some) = eq(some, list.first(some.size))
    def ends_with(list, some) = eq(some, list.last(some.size))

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
    # The second is compared with the first, as in std, for those who listen.
    def max(a, b) = order(b, a) < 0 ? a : b
    def min(a, b) = order(b, a) < 0 ? b : a
    # For what has no `clamp` of its own.
    def clamp(x, lo, hi) = order(lo, hi) > 0 ? panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max") : order(x, lo) < 0 ? lo : order(x, hi) > 0 ? hi : x

    # What std finds with partial_cmp, `<`, `<=` and `>=`. Nearly always that is what cmp says; if a
    # program may tell them apart, runtime/orders.rb does.
    def orders_differ? = false
    def order(a, b) = a <=> b
    def lt?(a, b) = (c = a <=> b) ? c < 0 : false
    def gt?(a, b) = (c = a <=> b) ? c > 0 : false
    def le?(a, b) = (c = a <=> b) ? c < 0 || c == 0 && !nan_in?(a) : false
    def ge?(a, b) = (c = a <=> b) ? c > 0 || c == 0 && !nan_in?(a) : false
    def deref(x) = x.is_a?(Cellular) ? x.v : x
    def ne(a, b) = !eq(a, b)
    def assign(r, x) = r.is_a?(Cellular) && !whole?(r, x) ? r.v = x : r.replace(x)
    def then_some(cond, x) = cond ? Some[x] : None
    def ok_or(ok, e) = ok ? Ok[nil] : Err[e]
    def ok_or_else(ok) = ok ? Ok[nil] : Err[yield]
    def then(cond) = cond ? Some[yield] : None
    def holds?(ordering, op) = ordering.some? && ordering.unwrap.discr.public_send(op, 0)
    def ordered?(a, op, b) = (c = a <=> b) ? c.public_send(op, 0) : false
    def max_by(a, b) = yield(a, b).discr > 0 ? a : b
    def min_by(a, b) = yield(a, b).discr > 0 ? b : a
    def max_by_key(a, b) = (yield(b) <=> yield(a)) < 0 ? a : b
    def min_by_key(a, b) = (yield(b) <=> yield(a)) < 0 ? b : a
    # What was in a Cow, or in one that a coercion has opened already. The block turns what it owned into what it lends.
    def owned(x)
      return yield(x.v) if block_given? && x.is_a?(Cow::Owned)
      (x.is_a?(Cow) ? x : Cow::Borrowed[x]).into_owned
    end
    def to_array_view(x, n) = x.size == n ? Ok[x] : Err[TryFromSliceError[nil]]
    def to_array(x, n, slice: true) = x.size == n ? Ok[x.to_a] : Err[slice ? TryFromSliceError[nil] : x]
    def discriminant(x) = !x.class.respond_to?(:root) ? nil : x.class.root ? [x.class.root, x.discr] : x
    def times(x, n, &copy)
      return x.dup if x.empty?
      held = x.is_a?(::String) ? x.bytesize : x.size
      raise Panic, +"capacity overflow" if held * n >= 1 << 64
      fits(held * n, 1)
      copy ? Array.new(held * n) { |i| copy.(x[i % held]) } : (x * n).deep_dup
    end
    def repeat(x, n) = n > (1 << 40) ? TooMany.new(n) : Array.new(n) { |i| i + 1 < n ? (block_given? ? yield(x) : x.deep_dup) : x }
    def units(n) = n < 1 << 24 ? Array.new(n, nil) : Units.new(n)
    def room_for_units(n) = n < 1 << 24 ? [] : Units.new(0)
    # std asks each item twice: how long it is, and then for what it has. It may change its mind.
    def join_lent(list, sep, borrow)
      return sep.is_a?(::String) ? +"" : [] if list.empty?
      first = list[0].public_send(borrow)
      if sep.is_a?(::String)
        room = list.drop(1).sum { |x| sep.bytesize + x.public_send(borrow).bytesize }
        return list.drop(1).each_with_object(+first) do |x, out|
          [sep, x.public_send(borrow)].each { |s| (room -= s.bytesize) < 0 ? panic_in("alloc/src/str.rs:207:18", "mid > len") : out << s }
        end
      end
      list.drop(1).each { |x| x.public_send(borrow) }
      list.map { |x| x.public_send(borrow).to_a }.join_slices(sep)
    end

    def to_vec(x) = x.is_a?(Cow) ? x.into_owned : (x.is_a?(::String) ? x.bytes : x.iter.to_a)

    # std::range::Range and its siblings, as a Ruby range.
    def span_of(r)
      lo = r.respond_to?(:start) ? r.start : 0
      return (lo..r.last) if r.respond_to?(:last)
      r.respond_to?(:end_) ? (lo...r.end_) : (lo..)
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

    # Struct update with a base that is moved from: untouched fields leave it, the rest stay to be dropped.
    def with_moved(base, changes)
      out = base.dup
      base.class.field_names.each { |n| changes.key?(n) ? out.instance_variable_set(:"@#{n}", changes[n]) : base.move_out(n) }
      out
    end

    def with_last(changes, base) = with(base, changes)
    def with_moved_last(changes, base) = with_moved(base, changes)
    def with(base, changes) = base.dup.tap { |b| changes.each { |k, v| b.instance_variable_set(IVARS[k], v) } }
    def div(a, b) = a.is_a?(::Integer) ? a.tdiv(b) : a / b

    def iter(x)
      return x if x.is_a?(Iter)
      return dyn_iter(x) if x.is_a?(Dyn)
      return x.v.is_a?(Struct) || x.v.is_a?(Dyn) ? iter(x.v) : iter_cell(x) if x.is_a?(Cellular)
      return x.iterated(x.is_a?(Enum) ? Cell.new(x) : x) if x.is_a?(Value) && x.respond_to?(:next)
      x.iter
    end

    def iter_cell(cell) = cell.v.iterated(cell)

    # What a `Box<dyn Tr>` or a `&mut dyn Tr` leads to that is an Iterator, and has a trait of the program's, too.
    def dyn_iter(x)
      case v = x.v
      when ::Range then SteppedRange.new(x.cell, x.tag[/\ARange(?:Inclusive|From)<([iu]\w+)>/, 1]&.to_sym)
      when Enum then iter_cell(x.cell)
      else iter(v)
      end
    end

    # Turns what a struct ends in into a trait object, for `Box<Holder<T>>` as `Box<Holder<dyn Tr>>`. Of a `&mut Holder<T>` it is
    # the struct itself that changes, and whoever owns it still sees the T.
    # What is `lent` still belongs to somebody for whom it ends in the thing itself. `real` is its type there.
    # Of a `&mut Holder<T>` the object is kept `aside`, for those to whom it is a `Holder<dyn Tr>` (`Rust.tail`).
    # And what is compiled `as` the latter may have methods of its own.
    def unsize(x, lent: false, aside: false, depth: 0, real: nil, as: nil, &wrap)
      key = :"@#{x.class.field_names.last}" # (it may also have learnt where it is)
      inner = x.instance_variable_get(key)
      to = lent ? x.clone(freeze: false) : x
      inner = inner.v if inner.is_a?(Seen)
      drop = inner.is_a?(ManuallyDrop)
      to.instance_variable_set(:@tail, nil) if to.instance_variable_defined?(:@tail)
      if aside && !drop && depth == 0
        object = wrap.(FieldRef.new(x, key))
        x.instance_variable_set(:@tail, object) if object.is_a?(Dyn)
        x.instance_variable_set(:@real, [x, real]) if real
        return as ? widen(x, as) : x
      end
      to.instance_variable_set(key, drop || depth > 0 ? unsize(inner, lent:, aside:, depth: drop ? depth : depth - 1, &wrap) : wrap.(inner).tap { |o| o.extend(Seen) if !lent && o.is_a?(Dyn) })
      to.instance_variable_set(:@real, [x, real]) if real
      as ? widen(to, as) : to
    end

    # What a `Holder<dyn Tr>` ends in.
    def tail(x, key) = x.instance_variable_get(:@tail) || x.instance_variable_get(key)
    def tail_at(x, key) = tail(x, key.is_a?(::Integer) ? :"@_#{key}" : :"@#{key}")

    # Gives x the methods that only that class of the same struct has.
    def widen(x, as)
      has = (at = x.is_a?(Rc) ? x.v : x).class
      return x unless (body = as.instance_variable_get(:@body)) && !has.equal?(as)
      more = (as.instance_variable_get(:@parts) || as.instance_variable_set(:@parts, {}))[has] ||= Module.new(&body).tap { |m| (m.instance_methods(false) & has.instance_methods(false)).each { |n| m.remove_method(n) } }
      return at.clone(freeze: false).extend(more) if at.frozen?
      at.extend(more)
      x
    end

    def blank?(byte) = [9, 10, 12, 13, 32].include?(byte)

    def escape_byte(b)
      case b
      when 9 then "\\t"
      when 10 then "\\n"
      when 13 then "\\r"
      when 34, 39, 92 then "\\#{b.chr}"
      else b.between?(32, 126) ? b.chr : format("\\x%02x", b)
      end
    end

    # HashMap::get_disjoint_mut
    def disjoint(ks, &) = ks.uniq.size < ks.size && ks.map(&).any?(&:some?) ? raise(Panic, "duplicate keys found") : ks.map(&)

    # extend(), whatever the collection; a tuple of them takes its items apart.
    # `how`: what the program calls its own ways to do this.
    def extend_all(to, items, how = nil)
      return to.public_send(how, Iter.of(items)) && nil if how.is_a?(::Symbol)
      return how.(to, items) && nil if how.is_a?(::Proc)
      return Rust.iter(items).use_up { |x| to.each_with_index { |part, i| extend_all(part, [x[i]], how && how[i]) } } && nil if to.is_a?(Tuple)
      case to
      when Array then extend(to, items)
      when Hash, BTreeMap, HashTable then items.each { |k, v| to[k] = v }
      when Set, BTreeSet, HashTableSet, BinaryHeap then items.each { |x| to.is_a?(BinaryHeap) ? to.push(x) : to.insert(x) }
      when ::String then items.each { |x| to << x.to_s }
      when nil then items.each { nil }
      else raise Panic, "Flame Fusion cannot extend this"
      end
      nil
    end

    # ---- integers ----

    def overflowing(n, type) = Tuple[n.public_send(:"as_#{type}"), !INT_RANGES[type].cover?(n)]
    def checked_shl(a, n, type) = n < a.bits_of(type) ? Some[(a << n).public_send(:"as_#{type}")] : None
    def from_bytes(b, type)
      code = BYTE_CODES[type] and return b.to_a.pack("C*").unpack1(code)
      b.each_with_index.sum { |x, i| x << (8 * i) }.public_send(:"as_#{type}")
    end

    def checked(n, type) = INT_RANGES[type].cover?(n) ? Some[n] : None
    def checked_shr(a, n, type) = n < a.bits_of(type) ? Some[a >> n] : None
    def checked_div(a, b, type, op = :tdiv) = b == 0 || (b == -1 && a == INT_RANGES[type].begin) ? None : Some[a.public_send(op, op == :modulo ? b.abs : b)]
    def checked_exact(a, b, type) = b != 0 && a.remainder(b) != 0 ? None : checked_div(a, b, type)
    def checked_log(n, base) = n <= 0 || base < 2 ? None : Some[n.ilog(base)]
    def checked_multiple(a, b, type) = b == 0 ? None : checked(a.div_ceil(b) * b, type)

    def overflowing_rem(a, b, type, op)
      raise Panic, "attempt to calculate the remainder with a divisor of zero" if b == 0
      Tuple[a.public_send(op, op == :modulo ? b.abs : b), b == -1 && a == INT_RANGES[type].begin]
    end

    def overflowing_pow(a, n, type) = Tuple[a.wrapping_pow(n, type), !INT_RANGES[type].cover?(a.big_pow(n))]
    def overflowing_shift(a, n, type, op) = Tuple[a.public_send(op, n, type), n >= a.bits_of(type)]

    # A double-width answer as (low, high).
    def wide(n, type) = Tuple[n & INT_RANGES[:"u#{type[1..]}"].end, n >> n.bits_of(type)]

    def funnel_shl(high, low, n, type)
      bits = high.bits_of(type)
      raise Panic, "attempt to funnel shift left with overflow" if n >= bits
      (((high << bits | low) << n) >> bits) & ((1 << bits) - 1)
    end

    def funnel_shr(high, low, n, type)
      bits = high.bits_of(type)
      raise Panic, "attempt to funnel shift right with overflow" if n >= bits
      ((high << bits | low) >> n) & ((1 << bits) - 1)
    end

    def highest_one(x, type) = x == 0 ? None : Some[x < 0 ? x.bits_of(type) - 1 : x.bit_length - 1]
    def lowest_one(x, type) = x == 0 ? None : Some[x.trailing_zeros(type)]
    def midpoint(a, b) = (a + b) < 0 ? -(-(a + b) / 2) : (a + b) / 2
    def saturate(n, type)
      all = INT_RANGES[type]
      n > all.end ? all.end : (n < all.begin ? all.begin : n)
    end
    def float_to_int(x, type) = x.nan? ? 0 : (x.infinite? ? (x > 0 ? INT_RANGES[type].end : INT_RANGES[type].begin) : saturate(x.to_i, type))

    def to_int(x)
      case x
      when true then 1
      when false then 0
      when Symbol then x.ord
      else x
      end
    end

    def try_int(x, type)
      return try_char(x) if type == :char
      if x.is_a?(Symbol)
        return INT_RANGES[type].cover?(x.ord) ? Ok[x.ord] : Err[TryFromCharError[nil]] if type == :u8 || type == :u16
        x = x.ord
      end
      return Ok[to_int(x)] if INT_RANGES[type].cover?(x)
      Err[TryFromIntError[x < 0 ? IntErrorKind::NegOverflow : IntErrorKind::PosOverflow]]
    end

    def try_char(x)
      return Ok[x] if x.is_a?(Symbol)
      c = char_from_u32(x)
      c.some? ? Ok[c.unwrap] : Err[CharTryFromError[nil]]
    end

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
    def char_from_u32(n) = n > 0x10FFFF || (0xD800..0xDFFF).cover?(n) ? None : Some[char(n)]
    def char_from_digit(n, radix) = radix > 36 ? raise(Panic, "from_digit: radix is too high (maximum 36)") : n < radix ? Some[n.to_s(36).to_sym] : None
    def string(x) = x.is_a?(::String) ? x.dup : (x.is_a?(Rc) ? string(x.v) : display(x))

    def from_utf8(bytes, owned: false)
      s = bytes.pack("C*").force_encoding("UTF-8")
      return Ok[s] if s.valid_encoding?
      e = utf8_error(s)
      Err[owned ? FromUtf8Error[bytes: bytes, error: e] : e]
    end

    def str_mut(bytes)
      r = from_utf8(bytes)
      r.ok? ? Ok[StrMut.over(bytes, 0, bytes.size)] : r
    end

    # Text and what is wrong after it, over and over.
    def utf8_chunks(bytes)
      s = bytes.to_a.pack("C*").force_encoding("UTF-8")
      out = []
      until s.empty?
        next (out << Utf8Chunk[valid: s, invalid: []]; s = "") if s.valid_encoding?
        e = utf8_error(s)
        good = e.valid_up_to
        bad = e.error_len.unwrap_or(s.bytesize - good)
        out << Utf8Chunk[valid: s.byteslice(0, good), invalid: s.byteslice(good, bad).bytes]
        s = s.byteslice((good + bad)..)
      end
      Iter.of(out)
    end

    def lossy(bytes)
      s = bytes.pack("C*").force_encoding("UTF-8")
      return Cow::Borrowed[s] if s.valid_encoding?
      Cow::Owned[utf8_chunks(bytes).to_a.map { |c| c.valid + (c.invalid.empty? ? "" : "\u{FFFD}") }.join]
    end

    def from_utf16_bytes(bytes, order)
      return Err[FromUtf16Error[kind: FromUtf16ErrorKind::OddBytes]] if bytes.size.odd?
      from_utf16(bytes.pack("C*").unpack(order))
    end

    def from_utf16_bytes_lossy(bytes, order) = from_utf16_lossy(bytes.pack("C*").unpack(order)) + (bytes.size.odd? ? "\u{FFFD}" : "")

    # Where the text stops being UTF-8, and how many bytes to skip; none if it merely ends too soon.
    def utf8_error(s)
      good = s.each_char.take_while(&:valid_encoding?).sum(&:bytesize)
      rest = s.byteslice(good..).bytes
      Utf8Error[valid_up_to: good, error_len: bad_length(rest) == rest.size && unfinished?(rest) ? None : Some[bad_length(rest)]]
    end

    # How many bytes of a bad sequence could still have become a character.
    def bad_length(b)
      second = { 0xE0 => 0xA0..0xBF, 0xED => 0x80..0x9F, 0xF0 => 0x90..0xBF, 0xF4 => 0x80..0x8F }.fetch(b[0], 0x80..0xBF)
      return 1 unless b[0].between?(0xC2, 0xF4) && b[1] && second.cover?(b[1])
      b[2]&.between?(0x80, 0xBF) && b[0] >= 0xF0 ? 3 : 2
    end

    def unfinished?(b) = b[0].between?(0xC2, 0xF4) && b.size < (b[0] < 0xE0 ? 2 : (b[0] < 0xF0 ? 3 : 4))

    def from_utf16_lossy(units) = units.pack("S<*").force_encoding("UTF-16LE").encode("UTF-8", invalid: :replace, replace: "\u{FFFD}")

    def from_utf16(units)
      s = units.pack("S<*").force_encoding("UTF-16LE")
      s.valid_encoding? ? Ok[s.encode("UTF-8")] : Err[FromUtf16Error[kind: FromUtf16ErrorKind::LoneSurrogate]]
    end

    def decode_utf16(units)
      s = units.to_a.pack("S<*").force_encoding("UTF-16LE")
      Iter.of(s.each_char.map { |c| c.valid_encoding? ? Ok[c.encode("UTF-8").to_sym] : Err[DecodeUtf16Error[code: c.unpack1("S<")]] })
    end

    def io(path)
      Ok[yield]
    rescue SystemCallError => e
      Err[StdError.new("io::Error", "#{e.message[/\A[^@]*/].strip} (os error #{e.errno})", "Os { code: #{e.errno}, message: #{e.message.inspect} }")]
    end

    def read_file(path) = io(path) { File.read(path, encoding: "UTF-8") }
    def write_file(path, s) = io(path) { File.binwrite(path, s); nil }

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

    # The bytes of what {u8,[u8]}::escape_ascii prints.
    def escape_ascii(bytes)
      Iter.of(bytes.flat_map { |b| (ESCAPES[b] || (b.between?(32, 126) ? b.chr : format("\\x%02x", b))).bytes })
    end
    ESCAPES = { 9 => "\\t", 10 => "\\n", 13 => "\\r", 34 => "\\\"", 39 => "\\'", 92 => "\\\\" }.freeze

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
    def static_text(args) = args.is_a?(Arguments) ? args.as_str : None

    # print!, when an argument may refuse half way: what came before it is out already.
    def print_pieces(to, args, tail = "")
      caught = Tests.let_go if defined?(Tests)
      r = args.deliver { |s, _| to.print(s); FINE }
      Tests.catch_again(caught) if defined?(Tests) && caught
      Rust.panic_in("core/src/io/write.rs:411:17", "a formatting trait implementation returned an error when the underlying stream did not") if r.is_a?(Err)
      to.print(tail)
    end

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

    def assert(ok)
      block_given? ? raise(Panic, yield) : raise(Unsaid, "assertion failed") unless ok
    end

    # `same` is there for two types that only their own code can compare.
    # Two lists of different types, whose items compare as `eq` says.
    def same_items?(a, b, eq) = a.size == b.size && a.to_a.zip(b.to_a).all? { |x, y| eq.(x, y) }

    # `same` is `:==` if that is all there is to it, or a closure if somebody has to be asked.
    def alike?(a, b, same) = same == :== ? a == b : (same ? same.(a, b) : eq(a, b))

    def assert_eq(a, b, same = nil)
      return if a.is_a?(::Integer) && a == b && !same
      return if alike?(a, b, same)
      raise Panic, "assertion `left == right` failed#{": #{yield}" if block_given?}\n  left: #{debug(a)}\n right: #{debug(b)}"
    end

    def assert_ne(a, b, same = nil)
      return if a.is_a?(::Integer) && b.is_a?(::Integer) && a != b && !same
      return unless alike?(a, b, same)
      raise Panic, "assertion `left != right` failed#{": #{yield}" if block_given?}\n  left: #{debug(a)}\n right: #{debug(b)}"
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
  def flat_dup = deep_dup # of what the program says is an array of numbers: it may be part of a list, or an iterator by now
  # Only errors that nobody should ever see show this. Ruby would write out all that can be reached from here,
  # which for a large program's data takes hours before it says what went wrong.
  def inspect = "#<#{self.class}>"
end

class Integer
  def clamp(lo, hi = nil) = hi.nil? ? super(lo) : (lo <= hi ? super : raise(Rust::Panic, "min > max. min = #{lo}, max = #{hi}"))

  def tdiv(other)
    raise ZeroDivisionError if other == 0
    q = abs / other.abs
    (self < 0) == (other < 0) ? q : -q
  end

  # The two divisions that can overflow: MIN / -1 and MIN % -1.
  def trem(other, type)
    raise Rust::Panic, "attempt to calculate the remainder with a divisor of zero" if other == 0
    raise Rust::Panic, "attempt to calculate the remainder with overflow" if other == -1 && self == Rust::INT_RANGES[type].begin
    remainder(other)
  end

  def shl(n, type) = n < bits_of(type) && n >= 0 ? (self << n).public_send(:"as_#{type}") : raise(Rust::Panic, "attempt to shift left with overflow")
  def shr(n, type) = n < bits_of(type) && n >= 0 ? self >> n : raise(Rust::Panic, "attempt to shift right with overflow")
  def wrapping_shl(n, type) = (self << (n % bits_of(type))).public_send(:"as_#{type}")
  def wrapping_shr(n, type) = self >> (n % bits_of(type))
  def f32 = Rust::F32.new(to_f_once)
  # Rounding straight to 24 bits; going through a double first could round twice.
  def to_f_once = bit_length <= 53 ? to_f : (s = bit_length - 40; (((self >> s) | ((self & ((1 << s) - 1)).zero? ? 0 : 1)) << s).to_f)
  # `**` for exponents nobody can mean: past every integer type, only the sign still matters.
  def big_pow(n) = n > 128 && abs > 1 ? (self < 0 && n.odd? ? -1 : 1) << 129 : self**n
  def pow_in(n, type) = Rust::INT_RANGES[type].cover?(x = big_pow(n)) ? x : raise(Rust::Panic, "attempt to exponentiate with overflow")
  def wrapping_pow(n, type) = pow(n, 1 << bits_of(type)).public_send(:"as_#{type}")
  def unbounded_shl(n, type) = n < bits_of(type) ? (self << n).public_send(:"as_#{type}") : 0
  def isqrt = self < 0 ? raise(Rust::Panic, "argument of integer square root cannot be negative") : ::Integer.sqrt(self)
  def isolate_lowest_one(type) = (self & -self).public_send(:"as_#{type}")
  def isolate_highest_one(type) = self < 0 ? Rust::INT_RANGES[type].begin : (self == 0 ? 0 : 1 << (bit_length - 1))
  def is_multiple_of(o) = o == 0 ? self == 0 : self % o == 0

  # How often `base` goes into self: the logarithm, rounded down.
  def ilog(base)
    raise Rust::Panic, "base of integer logarithm must be at least 2" if base < 2
    raise Rust::Panic, "argument of integer logarithm must be positive" if self <= 0
    digits(base).size - 1
  end

  def ascii_sym = self < 128 ? chr.to_sym : :"\u{FFFD}"
  def ascii_up = between?(97, 122) ? self - 32 : self
  def ascii_down = between?(65, 90) ? self + 32 : self
  def next_power_of_two = self <= 1 ? 1 : 1 << (self - 1).bit_length
  def div_ceil(o) = -(-self / o)
  def next_multiple_of(o) = self % o == 0 ? self : self + o - self % o
  def to_bytes(type) = (code = Rust::BYTE_CODES[type]) ? [self].pack(code).bytes : Array.new(bits_of(type) / 8) { |i| (self >> (8 * i)) & 0xff }
  def swap_bytes(type) = Rust.from_bytes(to_bytes(type).reverse, type)
  def reverse_bits(type) = (self & ((1 << bits_of(type)) - 1)).to_s(2).rjust(bits_of(type), "0").reverse.to_i(2).public_send(:"as_#{type}")
  def count_zeros(type) = bits_of(type) - count_ones(type)
  def div_euclid(other) = other == 0 ? raise(ZeroDivisionError) : (self - self % other.abs) / other
  def bits_of(type) = Rust::INT_BITS[type]
  def count_ones(type) = (self & Rust::INT_MASKS[type]).to_s(2).count("1")
  def leading_zeros(type) = Rust::INT_BITS[type] - (self & Rust::INT_MASKS[type]).bit_length
  def trailing_zeros(type) = self == 0 ? Rust::INT_BITS[type] : (self & -self).bit_length - 1
end

class Float
  # Ruby makes any NaN a quiet one here.
  def next_up = nan? ? self : next_float
  def next_down = nan? ? self : prev_float
  include Rust::Real
  MIN_NORMAL = MIN
  def f32 = Rust::F32.new(self)
  def to_bits = [self].pack("D").unpack1("Q")
  def make(x) = x
  def total_key = (b = to_bits) >> 63 == 0 ? b : (1 << 63) - 1 - b
  def negative_sign? = self < 0 || (self == 0 && 1 / self < 0) || (nan? && to_bits >> 63 == 1)
  def mul_add(a, b) = Rust.libm(:fma, self, a, b) { Rust.fused(self, a, b, 53) }

  # C's fmod. Ruby's own remainder goes through a rounded modulo and can be off.
  def frem(o)
    return NAN if nan? || o.nan? || infinite? || o == 0
    (abs % o.abs).copysign(self)
  end

  def copysign(o) = o.negative_sign? ? -abs : abs
  def round_even_f = finite? ? round(half: :even).to_f.copysign(self) : self
  def floor_f = finite? ? floor.to_f.copysign(self) : self
  def ceil_f = finite? ? ceil.to_f.copysign(self) : self
  def round_f = finite? ? round.to_f.copysign(self) : self
  def trunc_f = finite? ? truncate.to_f.copysign(self) : self
  def sqrt = self < 0 ? NAN : (self == 0 ? self : Math.sqrt(self))
  def asin = abs > 1 ? NAN : Math.asin(self)
  def acos = abs > 1 ? NAN : Math.acos(self)
  def acosh = self < 1 ? NAN : Math.acosh(self)
  # Ruby goes to the complex numbers for a negative base, which infinity has no business with.
  def powf(n) = infinite? && self < 0 && n.finite? && n % 2 != 1 ? abs**n : (r = self**n).is_a?(Complex) ? NAN : r
  def cbrt = Rust.libm(:cbrt, self) { Math.cbrt(self) }
  def exp2 = Rust.libm(:exp2, self) { 2.0**self }
  def expm1 = Rust.libm(:expm1, self) { abs < 1e-5 ? self + self * self / 2.0 : Math.exp(self) - 1.0 }
  def log1p = Rust.libm(:log1p, self) { abs < 1e-5 ? self - self * self / 2.0 : (1.0 + self).ln }
  def ln = self < 0 || nan? ? NAN : Math.log(self)
  def log10 = self < 0 ? NAN : Math.log10(self)
  def log2 = self < 0 ? NAN : Math.log2(self)
  def signum = nan? ? NAN : (negative_sign? ? -1.0 : 1.0)
  def midpoint(o) = (s = self + o).infinite? && finite? && o.finite? ? self * 0.5 + o * 0.5 : s * 0.5
end

class Symbol
  def clamp(lo, hi) = lo <= hi ? super : Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max")
  def ord = name.ord
  # Asked again and again of the same few characters, so the answers are kept.
  ALPHABETIC = Hash.new { |all, c| name = c.name; all[c] = ((f = Rust.recent(name)) ? f.include?("a") : name.match?(/\A[[:alpha:]]\z/)) }
  def alphabetic? = ALPHABETIC[self]
  NUMERIC = Hash.new { |all, c| name = c.name; all[c] = ((f = Rust.recent(name)) ? f.include?("n") : name.match?(/\A\p{N}\z/)) }
  def numeric? = NUMERIC[self]
  ALPHANUMERIC = Hash.new { |all, c| name = c.name; all[c] = ((f = Rust.recent(name)) ? f.match?(/[an]/) : name.match?(/\A[[:alpha:]\p{N}]\z/)) }
  def alphanumeric? = ALPHANUMERIC[self]
  WHITESPACE = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[[:space:]]\z/) }
  def whitespace? = WHITESPACE[self]
  UPPERCASE = Hash.new { |all, c| name = c.name; all[c] = ((f = Rust.recent(name)) ? f.include?("u") : name.match?(/\A[[:upper:]]\z/)) }
  def uppercase? = UPPERCASE[self]
  LOWERCASE = Hash.new { |all, c| name = c.name; all[c] = ((f = Rust.recent(name)) ? f.include?("l") : name.match?(/\A[[:lower:]]\z/)) }
  def lowercase? = LOWERCASE[self]
  CONTROL = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[[:cntrl:]]\z/) }
  def control? = CONTROL[self]
  ASCII_WHITESPACE = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[ \t\n\f\r]\z/) }
  def ascii_whitespace? = ASCII_WHITESPACE[self]
  ASCII_DIGIT = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[0-9]\z/) }
  def ascii_digit? = ASCII_DIGIT[self]
  ASCII_HEXDIGIT = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[0-9a-fA-F]\z/) }
  def ascii_hexdigit? = ASCII_HEXDIGIT[self]
  ASCII_ALPHABETIC = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[a-zA-Z]\z/) }
  def ascii_alphabetic? = ASCII_ALPHABETIC[self]
  ASCII_ALPHANUMERIC = Hash.new { |all, c| name = c.name; all[c] = name.match?(/\A[a-zA-Z0-9]\z/) }
  def ascii_alphanumeric? = ASCII_ALPHANUMERIC[self]
  def ascii_uppercase? = name.match?(/\A[A-Z]\z/)
  def ascii_lowercase? = name.match?(/\A[a-z]\z/)
  def ascii_punctuation? = ord < 128 && name.match?(/\A[!-\/:-@\[-`{-~]\z/)
  def escape_iter(how) = Rust::Iter.of(name.escaped(how).chars.map!(&:to_sym))
  def is_digit(radix) = to_digit(radix).some?

  def to_digit(radix)
    raise Rust::Panic, "to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive" unless radix.between?(2, 36)
    return None unless ascii_alphanumeric?
    n = name.to_i(36)
    n < radix ? Some[n] : None
  end

  def encode_utf8(buf) = +fill(buf, name.bytes, "UTF-8").to_a.pack("C*").force_encoding("UTF-8")
  def encode_utf16(buf) = fill(buf, name.utf16, "UTF-16")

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

    def contain?(x) = Rust.within?(self, x)
    def start = self.begin
    def both_ends = Tuple[start, self.end]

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
  def contain?(x) = Integer === x || Symbol === x ? cover?(x) : super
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
    def contain?(x) = false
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
  def dup_parts(parts, how) = Rust.dup_items(self, how) { parts[0] }
  def bit_dup = plain? ? [*self] : map(&:bit_dup)
  def flat_dup = [*self]
  # Nothing but numbers or characters: what is in a list is all of one kind.
  def plain? = (x = self[0]).is_a?(::Integer) || x.is_a?(::Float) || x.is_a?(::Symbol)
  # For methods that only rearrange things; runtime/growth.rb tells the two apart.
  def refill(items) = replace(items)
  def iter = Rust::Iter.of(self)
  def iter_mut = iter
  def iter_mut_ref = Rust::RefIter.new(self)
  def ref_at(i) = Rust::IndexRef.new(self, i)
  # `&mut list[i]`, which panics if there is no such item.
  def fetch_ref(i) = i < size ? ref_at(i) : fetch(i)
  def at_unchecked(i) = self[i]
  def at_unchecked_ref(i) = ref_at(i)
  def get(i) = i < size ? Some[self[i]] : None
  def at_or_nil(i) = i < size ? self[i] : nil
  alias get_mut get
  def get_mut_ref(i) = i < size ? Some[ref_at(i)] : None
  def first_opt = empty? ? None : Some[self[0]]
  def last_opt = empty? ? None : Some[self[-1]]
  alias first_mut first_opt
  alias last_mut last_opt
  def join_slices(sep) = each_with_index.flat_map { |x, i| i == 0 ? x : [*sep, *x] }
  def first_mut_ref = get_mut_ref(0)
  def last_mut_ref = empty? ? None : Some[ref_at(size - 1)]
  def item(i) = self[i]
  def item_ref(i) = ref_at(i < 0 ? i + size : i)
  def pop_front_if = !empty? && yield(self[0]) ? shift_opt : None
  def pop_front_if_ref = !empty? && yield(ref_at(0)) ? shift_opt : None
  def truncate_front(n) = n < size ? drain(0...size - n) && nil : nil
  def halves(_, _ = false) = Tuple[self, []]
  def make_contiguous(_) = self
  def pop_opt = empty? ? None : Some[pop]
  def shift_opt = empty? ? None : Some[shift]
  def oob!(i) = raise(Rust::Panic, "index out of bounds: the len is #{size} but the index is #{i}")
  def set(i, x) = i < size ? self[i] = x : oob!(i)
  # The same for a VecDeque or a LinkedList, whose panics say something else.
  def swap_deque(i, j)
    raise Rust::Panic, "assertion failed: i < self.len()" if i >= size
    Rust.panic_in("alloc/src/collections/vec_deque/mod.rs:1063:9", "assertion failed: j < self.len()") if j >= size
    swap(i, j)
  end

  def insert_deque(i, x) = i <= size ? insert(i, x) : raise(Rust::Panic, "index out of bounds")
  def rotate_deque!(n) = n.abs <= size ? refill(rotate(n)) : raise(Rust::Panic, "assertion failed: n <= self.len()")
  def split_deque(i) = i <= size ? slice!(i..) : raise(Rust::Panic, "`at` out of bounds")
  def split_list(i) = i <= size ? slice!(i..) : raise(Rust::Panic, "Cannot split off at a nonexistent index")
  def pick(i) = i < size ? self[i] : raise(Rust::Panic, +"out of bounds access")
  def pick_ref(i) = i < size ? ref_at(i) : pick(i)
  def put_at(i, x) = i < size ? self[i] = x : raise(Rust::Panic, +"out of bounds access")
  def insert_at(i, x) = i <= size ? insert(i, x) : raise(Rust::Panic, "insertion index (is #{i}) should be <= len (is #{size})")
  def remove_at(i) = i < size ? delete_at(i) : raise(Rust::Panic, "removal index (is #{i}) should be < len (is #{size})")
  def truncate(n) = n < size ? pop(size - n) : nil
  def dedup = refill(chunk_while { |a, b| a == b }.map(&:first))
  def retain(&) = select!(&)
  def split_off(i) = i <= size ? slice!(i..) : raise(Rust::Panic, "`at` split index (is #{i}) should be <= len (is #{size})")
  def split_at(i) = i <= size ? Tuple[slice_at(0...i), slice_at(i..)] : raise(Rust::Panic, "mid > len")
  def split_at_mut(i) = i <= size ? Tuple[slice_mut(0...i), slice_mut(i..)] : raise(Rust::Panic, "mid > len")
  def split_first = empty? ? None : Some[Tuple[self[0], self[1..]]]
  def split_last = empty? ? None : Some[Tuple[self[-1], self[0...-1]]]
  def windows(n) = Rust::ViewIter.new(n == 0 ? raise(Rust::Panic, "window size must be non-zero") : [size - n + 1, 0].max) { |i| self[i, n] }
  def move_out(i) = self[i].tap { self[i] = nil; broken_at(i) }
  def broken_at(i) = (@broken ||= []) << i % size
  def move_rest(from, less) = (from...size - less).each { |i| move_out(i) }
  def cut_at(*at) = at.each { |i| [*(0...size).to_a[i]].each { |k| broken_at(k) } }
  def broken? = @broken && !is_a?(Tuple)
  def whole! = @broken = nil
  # What is left of an array that something was moved out of, in the order in which rustc drops it: the last stretch first.
  def pieces = [-1, *@broken.sort.uniq, size].each_cons(2).to_a.reverse.flat_map { |a, b| a < 0 ? self[0...b] : self[a + 1...b] << self[a] }
  def remove_opt(i) = i < size ? Some[delete_at(i)] : None
  # To the left, or to the right if negative.
  def rotate_by!(n) = n.abs <= size ? refill(rotate(n)) : raise(Rust::Panic, "assertion failed: #{n < 0 ? "k" : "mid"} <= self.len()".freeze)
  def as_ptr = ref_at(0)
  alias as_mut_ptr as_ptr
  def is_sorted = each_cons(2).all? { |a, b| (c = Rust.order(a, b)) && c <= 0 } && none? { |x| x.is_a?(Float) && x.nan? && size > 1 }
  def sorted_by? = each_cons(2).all? { |a, b| yield(a, b) }
  def sorted_by_key?(&f) = iter.is_sorted_by_key(&f)

  def get_slice(range, writable)
    range = Rust.limits(range, size) { return None } if range.is_a?(Tuple)
    lo = range.begin || 0
    hi = range.end.nil? ? size : (range.exclude_end? ? range.end : range.end + 1)
    return None if lo > hi || hi > size
    Some[writable ? slice_mut(lo...hi) : slice_at(lo...hi)]
  end

  def split_first_mut = empty? ? None : Some[Tuple[self[0], slice_mut(1..)]]
  def split_last_mut = empty? ? None : Some[Tuple[self[-1], slice_mut(0...size - 1)]]
  def split_first_mut_ref = empty? ? None : Some[Tuple[ref_at(0), slice_mut(1..)]]
  def split_last_mut_ref = empty? ? None : Some[Tuple[ref_at(size - 1), slice_mut(0...size - 1)]]
  def split_at_checked(i) = i <= size ? Some[split_at(i)] : None

  def strip_front(p) = Rust.eq(first(p.size), p.to_a) ? Some[self[p.size..]] : None
  def strip_back(p) = Rust.eq(last(p.size), p.to_a) ? Some[self[0, size - p.size]] : None
  def strip_both(p, q) = size >= p.size + q.size ? strip_front(p).and_then { |x| x.strip_back(q) } : None
  def split_last_chunk(n) = n <= size ? Some[split_at(size - n)] : None
  def first_chunk(n) = n <= size ? Some[first(n)] : None
  def last_chunk(n) = n <= size ? Some[last(n)] : None
  def as_chunks(n) = Tuple[chunks_exact(n).to_a, self[size / n * n..]]
  def as_rchunks(n) = Tuple[self[0, size % n], self[size % n..].chunks_exact(n).to_a]
  def is_partitioned(&) = iter.is_partitioned(&)
  def fill_by = map! { yield }
  def copy_within(range, to)
    lo, hi = bounds(range)
    part = slice_at(lo...hi)
    raise Rust::Panic, "dest is out of bounds" if to > size - part.size
    part = part.to_a.bit_dup unless part[0].is_a?(::Numeric)
    part.each_with_index { |x, i| set(to + i, x) }
  end

  def swap_with_slice(o)
    raise Rust::Panic, "destination and source slices have different lengths" if size != o.size
    mine = to_a.dup
    replace(o.to_a.dup)
    o.replace(mine)
  end

  def resize_by(n) = n < size ? truncate(n) : (Rust.fits(n, 8); push(yield) while size < n)
  def pop_if = !empty? && yield(self[-1]) ? pop_opt : None
  def pop_if_ref = !empty? && yield(ref_at(size - 1)) ? pop_opt : None
  def retain_mut(&) = select!(&)
  def retain_mut_ref = refill((0...size).select { |i| yield(ref_at(i)) }.map { |i| self[i] })
  def swap_remove_front(i) = i < size ? (swap(0, i); shift_opt) : None
  def swap_remove_back(i) = i < size ? (swap(size - 1, i); pop_opt) : None

  def dedup_by
    kept = []
    each { |x| kept << x if kept.empty? || !yield(x, kept[-1]) }
    refill(kept)
  end

  # The closure may change what it looks at.
  def dedup_by_ref
    kept = []
    each do |x|
      cell = Rust::Cell.new(x)
      kept << cell.v if kept.empty? || !yield(cell, kept.ref_at(kept.size - 1))
    end
    refill(kept)
  end

  def dedup_by_key = dedup_by { |a, b| yield(a) == yield(b) }
  def dedup_by_key_ref = dedup_by_ref { |a, b| yield(a) == yield(b) }

  def splice_at(range, items, _ = 8)
    lo, hi = bounds(range)
    gone = self[lo...hi]
    self[lo...hi] = items.to_a
    Rust::Iter.of(gone)
  end

  def splice_later(range, items, *how) = Rust::SpliceIter.new(self, range, items, how)

  def extract_if(range, &f) = Rust::ExtractIter.new(self, *bounds(range), ->(i) { f.(self[i]) })
  def extract_if_ref(range, &f) = Rust::ExtractIter.new(self, *bounds(range), ->(i) { f.(ref_at(i)) })

  def write_fmt(s) = (concat(s.bytes); Ok[nil])
  def write_all(b) = (concat(b); Ok[nil])
  def partition_point = binary_search_by { |x| yield(x) ? Rust::Ordering::Less : Rust::Ordering::Greater }.unwrap_or_else { |i| i }

  def copy_from_slice(other)
    raise Rust::Panic, "copy_from_slice: source slice length (#{other.size}) does not match destination slice length (#{size})" if other.size != size
    instance_of?(Array) ? self[0, size] = other.to_a : refill(other.to_a)
    nil
  end

  def clone_from_slice(copies)
    raise Rust::Panic, "destination and source slices have different lengths" if copies.size != size
    copy_from_slice(copies)
  end

  # Which of several equal items is found is std's business, so this goes the same way.
  def binary_search_by
    return Err[0] if empty?
    at, n = 0, size
    while n > 1
      half = n / 2
      at += half unless yield(self[at + half]).discr > 0
      n -= half
    end
    c = yield(self[at]).discr
    c == 0 ? Ok[at] : Err[c < 0 ? at + 1 : at]
  end

  def binary_search_by_key(k) = binary_search_by { |x| Rust.cmp(yield(x), k) }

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

  def swap_remove(i)
    raise Rust::Panic, "swap_remove index (is #{i}) should be < len (is #{size})" if i >= size
    swap(i, size - 1)
    pop
  end

  def append_all(other)
    concat(other)
    other.clear
  end

  # Only units can be that many.
  def append_deque(other)
    Rust.panic_in("alloc/src/collections/vec_deque/mod.rs:2790:56", "capacity overflow") if size + other.size >= 1 << 64
    append_all(other)
  end

  def drain(range)
    lo, hi = bounds(range)
    Rust::Iter.of(slice!(lo...hi)).drained
  end

  def drain_open(range)
    lo = bounds(range)[0]
    Rust::DrainIter.new(drain(range).to_a, self, lo)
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

  def escape_ascii = Rust::Escaped.new(map { |b| Rust.escape_byte(b).bytes })
  def trim_ascii_start = self[(index { |b| !Rust.blank?(b) } || size)..]
  def trim_ascii_end = self[0, (rindex { |b| !Rust.blank?(b) } || -1) + 1]
  def trim_ascii = trim_ascii_start.trim_ascii_end
  def ascii_case(how) = pack("C*").public_send(how, :ascii).bytes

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

  def binary_search(x) = binary_search_by { |y| Rust.cmp(y, x) }
end

module Rust
  # What arrays and slices share: views of parts, made as they are asked for.
  module Views
    # `mut`: write through to this list, rather than copy.
    def view(lo, hi, mut) = mut ? slice_mut(lo...hi) : slice_at(lo...hi)

    # The same for `n` items that are surely there.
    def piece(at, n, mut) = mut ? Slice.new(self, at, n) : slice_at(at...at + n)

    def chunk_views(n, mut, back: false, exact: false)
      raise Panic, "chunk size must be non-zero" if n == 0
      count = exact ? size / n : (size + n - 1) / n
      it = if back then ViewIter.new(count) { |i| view([size - (i + 1) * n, 0].max, size - i * n, mut) }
           else ViewIter.new(count) { |i| (i += 1) == count && !exact ? view((i - 1) * n, size, mut) : piece((i - 1) * n, n, mut) }
           end
      it.rest = back ? [self, 0, size % n, mut] : [self, count * n, size, mut] if exact
      it
    end

    def windows_mut(n) = ViewIter.new(windows(n).left) { |i| slice_mut(i...i + n) }
    def chunks(n) = chunk_views(n, false)
    def chunks_mut(n) = chunk_views(n, true)
    def chunks_exact(n) = chunk_views(n, false, exact: true)
    def chunks_exact_mut(n) = chunk_views(n, true, exact: true)
    def rchunks(n) = chunk_views(n, false, back: true)
    def rchunks_mut(n) = chunk_views(n, true, back: true)
    def rchunks_exact(n) = chunk_views(n, false, back: true, exact: true)
    def rchunks_exact_mut(n) = chunk_views(n, true, back: true, exact: true)
    def chunk_by(&f) = ChunkByIter.new(self, f, false)
    def chunk_by_mut(&f) = ChunkByIter.new(self, f, true)
    def split_slice(&f) = SplitIter.new(self, f, false)
    def split_slice_mut(&f) = SplitIter.new(self, f, true)
    def split_inclusive(&f) = split_slice(&f).inclusive
    def split_inclusive_mut(&f) = split_slice_mut(&f).inclusive
    def rsplit(&f) = split_slice(&f).rev
    def rsplit_mut(&f) = split_slice_mut(&f).rev
    def splitn(n, &f) = split_slice(&f).limit(n)
    def splitn_mut(n, &f) = split_slice_mut(&f).limit(n)
    def rsplitn(n, &f) = split_slice(&f).limit(n, true)
    def rsplitn_mut(n, &f) = split_slice_mut(&f).limit(n, true)
    def split_slice_once = (i = to_a.index { |x| yield(x) }) ? Some[Tuple[self[0...i], self[i + 1..]]] : None
    def rsplit_slice_once = (i = to_a.rindex { |x| yield(x) }) ? Some[Tuple[self[0...i], self[i + 1..]]] : None
    def split_at_mut_checked(n) = n <= size ? Some[split_at_mut(n)] : None
    def split_last_chunk_mut(n) = n <= size ? Some[split_at_mut(size - n)] : None
    def first_chunk_mut(n) = n <= size ? Some[slice_mut(0...n)] : None
    def last_chunk_mut(n) = n <= size ? Some[slice_mut(size - n...size)] : None
    def grouped(n) = Slice.new(Grouped.new(self, n), 0, size / n)
    def as_chunks_mut(n) = Tuple[slice_mut(0...size / n * n).grouped(n), slice_mut(size / n * n...size)]
    def as_rchunks_mut(n) = Tuple[slice_mut(0...size % n), slice_mut(size % n...size).grouped(n)]
    def flat_mut = empty? ? [] : Slice.new(Flat.new(self, self[0].size), 0, size * self[0].size)
    def refs = to_a.dup
    def refs_ref = Array.new(size) { |i| ref_at(i) }
    def get_disjoint(at) = disjoint(at) { |i| i.is_a?(::Range) ? slice_mut(i) : self[i] }
    def get_disjoint_ref(at) = disjoint(at) { |i| i.is_a?(::Range) ? slice_mut(i) : ref_at(i) }

    def disjoint(at, &)
      spans = at.map { |i| i.is_a?(::Range) ? [i.begin || 0, i.end.nil? ? size : i.end + (i.exclude_end? ? 0 : 1)] : [i, i + 1] }
      bad = GetDisjointMutError::IndexOutOfBounds if spans.any? { |lo, hi| hi > size || lo > hi }
      bad ||= GetDisjointMutError::OverlappingIndices if spans.combination(2).any? { |(a, b), (c, d)| a < d && c < b }
      bad ? Err[bad] : Ok[at.map(&)]
    end

    def parts_around(i) = Tuple[slice_mut(0...i), self[i], slice_mut(i + 1..)]
    def parts_around_ref(i) = Tuple[slice_mut(0...i), ref_at(i), slice_mut(i + 1..)]
  end

  ::Array.include(Views)

  # Behind `&mut [[T; N]]` made from `&mut [T]`, and the other way round.
  class Grouped
    def initialize(list, n) = (@list, @n = list, n)
    def [](i) = @list.slice_mut(i * @n...(i + 1) * @n)
    alias ref_at []
    def []=(i, x)
      self[i].replace(x)
    end
    def slice_at(range) = range.map { |i| self[i] }
    def swap(i, j) = i == j ? nil : self[i].swap_with_slice(self[j])
  end

  class Flat < Grouped
    def [](i) = @list[i / @n][i % @n]
    def []=(i, x)
      @list[i / @n][i % @n] = x
    end
    def ref_at(i) = @list[i / @n].ref_at(i % @n)
    def swap(i, j) = (self[i], self[j] = self[j], self[i]; nil)
  end

  # A list of one, for slice::from_mut and Option::as_mut_slice.
  class Lone
    def initialize(cell) = @cell = cell
    def size = 1
    def replace(list) = (self[0] = list[0]; self)
    def [](_) = Rust.deref(@cell)
    def []=(_, x)
      Rust.assign(@cell, x)
    end
    def ref_at(_) = @cell
    def slice_at(range) = range.map { |i| self[i] }
    def swap(_, _) = nil
  end

  # `&mut v[a..b]`: a window onto someone else's array. Reads copy, writes go through.
  class Slice
    include Comparable
    include Views
    attr_reader :size

    # (A `nil` at the end, or Ruby makes a list of the three to give back.)
    def initialize(base, at, size) = (@base, @at, @size = base, at, size; nil)
    def to_a = @base.instance_of?(::Array) ? @base.excerpt(@at, @size) : @base.slice_at(@at...@at + @size)
    def piece(at, n, mut) = mut ? Slice.new(@base, @at + at, n) : @base.slice_at(@at + at...@at + at + n)
    def to_ary = to_a
    def deconstruct = to_a
    def oob!(i) = raise(Panic, "index out of bounds: the len is #{@size} but the index is #{i}")
    def [](i, n = nil) = i.is_a?(::Integer) && !n ? @base[@at + i] : to_a[i, *n]
    def []=(i, x)
      @base[@at + i] = x
    end
    def fetch(i) = i < @size ? @base[@at + i] : oob!(i)
    def fetch_ref(i) = i < @size ? ref_at(i) : oob!(i)
    def set(i, x) = i < @size ? @base[@at + i] = x : oob!(i)
    def ref_at(i) = @base.ref_at(@at + (i < 0 ? i + @size : i))
    def at_unchecked(i) = self[i]
    def at_unchecked_ref(i) = ref_at(i)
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
    def iter_mut = ArrayIter.new(to_a).over(self)
    def iter_mut_ref = RefIter.new(self)
    def get_mut_ref(i) = i < @size ? Some[ref_at(i)] : None
    def first_mut_ref = get_mut_ref(0)
    def last_mut_ref = @size == 0 ? None : Some[ref_at(@size - 1)]
    def split_at_mut(i) = i <= size ? Tuple[slice_mut(0...i), slice_mut(i..)] : raise(Rust::Panic, "mid > len")
    def split_first_mut_ref = @size == 0 ? None : Some[Tuple[ref_at(0), slice_mut(1..)]]
    def split_last_mut_ref = @size == 0 ? None : Some[Tuple[ref_at(@size - 1), slice_mut(0...@size - 1)]]
    def split_first_mut = @size == 0 ? None : Some[Tuple[self[0], slice_mut(1..)]]
    def split_last_mut = @size == 0 ? None : Some[Tuple[self[@size - 1], slice_mut(0...@size - 1)]]
    def swap_with_slice(o)
      raise Panic, "destination and source slices have different lengths" if size != o.size
      mine = to_a.dup
      replace(o.to_a.dup)
      o.replace(mine)
    end

    def get_slice(range, writable) = to_a.get_slice(range, false).map { |x| writable ? slice_mut(range) : x }
    def swap(i, j) = (oob!(i) if i >= @size; oob!(j) if j >= @size; @base.swap(@at + i, @at + j))
    def copy_from_slice(other)
      return replace(to_a.tap { |a| a.copy_from_slice(other) }) && nil unless other.size == @size && @base.instance_of?(::Array)
      @base[@at, @size] = other.to_a
      nil
    end
    def clone_from_slice(copies)
      raise Panic, "destination and source slices have different lengths" if copies.size != @size
      copy_from_slice(copies)
    end
    def empty? = @size == 0
    def get(i) = i < @size ? Some[@base[@at + i]] : None
    def at_or_nil(i) = i < @size ? @base[@at + i] : nil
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
  # Ruby freezes its own copy of a String that becomes a key. Whoever takes the key out may change it.
  def into_iter = Rust::Iter.of(map { |k, v| Tuple[k.thaw, v] })
  def into_keys = Rust::Iter.of(keys.map!(&:thaw))
  def deep_dup = to_h { |k, v| [k.deep_dup, v.deep_dup] }
  def dup_parts(parts, how) = Rust.dup_pairs(keys, values, parts) { |x, i| Rust.dup_parts(x, parts[i], how) }.transpose.to_h
  def iter = Rust::Iter.of(map { |k, v| Tuple[k, v] })
  def iter_mut = iter
  def remove_entry(k) = get_key_value(k).map { |e| delete(k); Tuple[e[0].thaw, e[1]] }
  def get_key_value(k) = (e = assoc(k)) ? Some[Tuple[*e]] : None
  def ref_at(k) = Rust::IndexRef.new(self, k)
  def drain_all = into_iter.fixed.tap { clear }
  def extract_if(&f) = Rust::Iter.picking(keys, ->(k) { f.(k, self[k]) }) { |k| remove_entry(k).unwrap }
  def extract_if_ref(&f) = Rust::Iter.picking(keys, ->(k) { f.(k, ref_at(k)) }) { |k| remove_entry(k).unwrap }
  def iter_mut_ref = Rust::Iter.of(keys.map { |k| Tuple[k, Rust::IndexRef.new(self, k)] })
  def values_mut = Rust::Iter.of(values)
  def values_mut_ref = Rust::Iter.of(keys.map { |k| Rust::IndexRef.new(self, k) })
  def get(k) = equal?(v = fetch(k, self)) ? None : Some[v] # (it is in no table itself, but nil may be)
  alias get_mut get
  def get_mut_ref(k) = key?(k) ? Some[Rust::IndexRef.new(self, k)] : None
  def get_disjoint_mut(ks) = Rust.disjoint(ks) { |k| get(k) }
  def get_disjoint_mut_ref(ks) = Rust.disjoint(ks) { |k| get_mut_ref(k) }
  alias get_disjoint_unchecked_mut get_disjoint_mut
  alias get_disjoint_unchecked_mut_ref get_disjoint_mut_ref
  def remove(k) = key?(k) ? Some[delete(k)] : None
  def entry(k) = Rust::Entry.new(self, k)
  # `*map.entry(k).or_insert(v) += 1`, for numbers.
  def renew(k, v) = (self[k] = yield(self[k] || v); nil)
  def retain(&) = select!(&)
  def retain_ref = keys.each { |k| delete(k) unless yield(k, Rust::IndexRef.new(self, k)) }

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
  def into_iter = Rust::Iter.of(map(&:thaw)) # as in Hash
  def insert(x) = !add?(x).nil?
  def remove(x) = !delete?(x).nil?
  def get(x) = include?(x) ? Some[find { |y| y == x }] : None
  def extract_if(&f) = Rust::Iter.picking(to_a, f) { |x| delete(x); x.thaw }
  def take_item(x) = get(x).map { |y| delete(y); y.thaw }
  def drain_all = into_iter.fixed.tap { clear }

  def replace_item(x)
    old = take_item(x)
    add(x)
    old
  end
end

class String
  def clamp(lo, hi) = lo <= hi ? super : Rust.panic_in("core/src/cmp.rs:1166:9", "assertion failed: min <= max")
  # As a `Box<dyn Error>`.
  def source = None
  def description! = "description() is deprecated; use Display"
  def cause! = source

  def deep_dup = dup
  def thaw = +self
  def refill(s) = replace(s)
  def chars_iter = Rust::CharsIter.new(chars.map!(&:to_sym))
  # What becomes of a single char in another case; how many that are is no secret.
  def case_iter = Rust::ListIter.new(chars.map!(&:to_sym))
  def first_char = empty? ? None : Some[self[0].to_sym]
  def trim = self[/[^[:space:]](?:.*[^[:space:]])?/m] || +""
  def trim_start = +sub(/\A[[:space:]]+/, "")
  # (Looking for blanks at the end would try every blank there is.)
  def trim_end = (last = rindex(/[^[:space:]]/)) ? self[0..last] : +""
  def write_str(s) = (self << s; Rust::FINE)
  def write_char(c) = (self << c.name; Rust::FINE)
  def write_fmt(s) = Rust::Formatter.new(nil, self).write_fmt(s)
  def words = split(/[[:space:]]+/).tap { |w| w.shift if w[0] == "" }
  def ascii_words = split(/[ \t\n\f\r]+/).tap { |w| w.shift if w[0] == "" }
  def text_lines = each_line("\n").map { |l| l.end_with?("\r\n") ? l[0...-2] : l.delete_suffix("\n") }
  def utf16 = encode("UTF-16LE").unpack("S<*")
  def split_at_checked(i) = is_char_boundary(i) ? Some[split_at(i)] : None
  def floor_char_boundary(i) = i >= bytesize ? bytesize : i.downto(0).find { |k| is_char_boundary(k) }
  def ceil_char_boundary(i) = i >= bytesize ? bytesize : i.upto(bytesize).find { |k| is_char_boundary(k) }
  def split_off_bytes(i) = byteslice(boundary(i, "at")..).tap { refill(byteslice(0, i)) }
  def iter_escaped(how) = Rust::Escaped.new(each_char.map { |c| c.escaped(how).chars.map!(&:to_sym) })

  def replace_bytes(range, to)
    range = byte_limits(range) if range.is_a?(Tuple)
    cut = byte_part(range) { |side| "#{side} of range should be a character boundary" }
    lo = range.begin || 0
    refill(byteslice(0, lo) + to + byteslice((lo + cut.bytesize)..))
  end

  def escaped(how)
    each_char.map do |c|
      next "\\u{#{c.ord.to_s(16)}}" if how == :unicode
      next "\\#{c}" if c == "'" || c == "\""
      e = Rust.escape(c)
      how == :default && !c.match?(/[ -~]/) && e == c || c == "\0" && how == :default ? "\\u{#{c.ord.to_s(16)}}" : e
    end.join
  end

  # Panics unless `i` is between two characters; std calls it `what` where it checks.
  def boundary(i, what) = is_char_boundary(i) ? i : raise(Rust::Panic, "assertion failed: self.is_char_boundary(#{what})".freeze)
  def pop_char = empty? ? None : Some[slice!(-1).to_sym]
  def insert_byte(i, s) = refill(byteslice(0, boundary(i, "idx")) + s + byteslice(i..))

  def char_indices = Rust::CharIndices.new(self)

  def remove_char(i)
    c = byte_slice(i..)[0] or raise(Rust::Panic, "cannot remove a char from the end of a string")
    refill(byteslice(0, i) + byteslice((i + c.bytesize)..))
    c.to_sym
  end

  def truncate(n) = n < bytesize ? refill(byteslice(0, boundary(n, "new_len"))) : nil

  # The same for methods that check their range the way slices do.
  def byte_part(range)
    lo, hi = bytes.bounds(range)
    [["start", lo], ["end", hi]].each { |side, i| raise Rust::Panic, yield(side) unless is_char_boundary(i) }
    byteslice(lo...hi)
  end

  # `s.as_bytes()[i]` and the like, without making a list of them all.
  def byte_fetch(i) = i < bytesize && getbyte(i) || bytes.fetch(i)
  def byte_get(i) = i < bytesize && (b = getbyte(i)) ? Some[b] : None

  # `text.as_ref()`, again and again, by whoever reads a long text piece by piece. Nobody writes to it.
  def lent_bytes
    text, was, list = Rust.lent
    return list if equal?(text) && was == self
    bytes.tap { |b| Rust.lent = [self, dup, b] if bytesize > 256 }
  end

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

  def part_mut(range)
    range = Rust.limits(range, bytesize) { return None } if range.is_a?(Tuple)
    s = get_range(range)
    s.some? ? Some[Rust::StrMut.over(self, range.begin || 0, s.unwrap.bytesize)] : None
  end

  def split_at_mut(i)
    byte_slice(0...i)
    Tuple[Rust::StrMut.over(self, 0, i), Rust::StrMut.over(self, i, bytesize - i)]
  end

  def get_range(range)
    range = Rust.limits(range, bytesize) { return None } if range.is_a?(Tuple)
    lo, hi = range.begin || 0, range.end.nil? ? bytesize : (range.exclude_end? ? range.end : range.end + 1)
    lo <= hi && is_char_boundary(lo) && is_char_boundary(hi) ? Some[byteslice(lo...hi)] : None
  end

  # Patterns: a string, a char, a list of chars, or a closure on chars. All but the last are something
  # Ruby can search for by itself.
  def test?(p) = p.is_a?(Proc) || p.is_a?(Method) # a function of the program's is a Method

  def needle(p)
    case p
    when String then p
    when Symbol then p.name
    when Array, Rust::Slice
      # A constant list needs no look at what is in it.
      return FROZEN_NEEDLES[p] ||= Regexp.union(p.map(&:name)) if p.frozen? && p.is_a?(Array)
      list = p.to_a
      NEEDLES.clear if NEEDLES.size > 1000
      NEEDLES[list] ||= Regexp.union(list.map(&:name))
    end
  end
  NEEDLES = {}
  FROZEN_NEEDLES = {}.compare_by_identity

  def search(p) = p.is_a?(String) ? Rust::TextSearch.new(self, p) : Rust::CharSearch.new(self, p)
  def char_test(p) = test?(p) ? p : (p.is_a?(Symbol) ? ->(c) { c == p } : ->(c) { p.include?(c) })

  # For a constant list of characters: all of them, for `tr`, and one of them. Ruby cuts at that one much faster than at any.
  def cutter(p) = CUTTERS[p] ||= [p.map { |c| "\\#{c.name}" }.join, p.find { |c| c != :" " }&.name]
  CUTTERS = {}.compare_by_identity

  # The pieces between matches, all at once if working them out early makes no difference.
  def split_iter(p, limit = nil)
    if limit.nil? && p.is_a?(Array) && p.frozen? && p.size > 1 && !empty?
      all, one = cutter(p)
      return Rust::Pieces.new(tr(all, one).split(one, -1)) if one
    end
    n = needle(p)
    return Rust::Split.new(self, search(p), limit) if n.nil? || n == "" || limit == 0
    return Rust::Pieces.new([+""]) if empty?
    Rust::Pieces.new(split(n == " " ? / / : n, limit || -1))
  end

  def rsplit_iter(p, limit = nil)
    n = needle(p)
    return Rust::Pieces.new(split_iter(p).to_a.reverse) if limit.nil? && (n.is_a?(Regexp) || n&.size == 1)
    Rust::Split.new(self, search(p), limit, reversed: true)
  end

  def split_terminator(p) = Rust::Split.new(self, search(p), trailing: false)
  def rsplit_terminator(p) = Rust::Split.new(self, search(p), trailing: false, reversed: true)
  def split_inclusive(p) = Rust::Split.new(self, search(p), trailing: false, inclusive: true)
  def split_at(i) = Tuple[byte_slice(0...i), byte_slice(i..)]
  def is_char_boundary(i) = i == bytesize || (i < bytesize && (ascii_only? || (getbyte(i) & 0xC0) != 0x80))
  def retain_chars = refill(each_char.select { |c| yield(c.to_sym) }.join)

  def split_around(hit) = hit ? Some[Tuple[byteslice(0, hit[0]), byteslice(hit[1]..)]] : None
  def split_once(p) = split_around(search(p).front)
  def rsplit_once(p) = split_around(search(p).back)

  def match_indices(p)
    n = needle(p)
    return hits(p) { |a, b| Tuple[a, byteslice(a...b)] } if n.nil? || n == ""
    list = []
    at = 0
    while (i = byteindex(n, at))
      list << Tuple[i, m = n.is_a?(String) ? n.dup : $~[0]]
      at = i + m.bytesize
    end
    Rust::Pieces.new(list)
  end

  def matches(p) = (n = needle(p)) && n != "" ? Rust::Pieces.new(scan(n)) : hits(p) { |a, b| byteslice(a...b) }
  # From the end, `aba` is somewhere else in `ababa`.
  def rmatch_indices(p) = hits(p) { |a, b| Tuple[a, byteslice(a...b)] }.rev
  def rmatches(p) = hits(p) { |a, b| byteslice(a...b) }.rev

  def hits(p, &) = Rust::Hits.new(search(p), &)

  def drain_bytes(range)
    range = byte_limits(range) if range.is_a?(Tuple)
    out = byte_part(range) { |side| "assertion failed: self.is_char_boundary(#{side})" }
    lo = range.begin || 0
    refill(byteslice(0, lo) + byteslice((lo + out.bytesize)..))
    out.chars_iter
  end

  def starts_with(p) = p.is_a?(String) ? start_with?(p) : p.is_a?(Symbol) ? start_with?(p.name) : !empty? && char_test(p).(self[0].to_sym)
  def ends_with(p) = p.is_a?(String) ? end_with?(p) : p.is_a?(Symbol) ? end_with?(p.name) : !empty? && char_test(p).(self[-1].to_sym)
  def contains(p) = test?(p) ? !search(p).front.nil? : (n = needle(p)).is_a?(String) ? include?(n) : match?(n)
  def find_pat(p) = (i = test?(p) ? search(p).front&.first : byteindex(needle(p))) ? Some[i] : None
  def rfind_pat(p) = (i = test?(p) ? search(p).back&.first : byterindex(needle(p))) ? Some[i] : None

  def replace_pat(p, to, limit = nil)
    n = needle(p)
    return +gsub(n) { to } if n && n != "" && limit.nil?
    out = +""
    at = 0
    s = search(p)
    while limit != 0 && (hit = s.front)
      out << byteslice(at...hit[0]) << to
      at = hit[1]
      limit -= 1 if limit
    end
    out << byteslice(at..)
  end

  def strip_prefix(p) = starts_with(p) ? Some[byteslice((p.is_a?(String) ? p.bytesize : self[0].bytesize)..)] : None
  def strip_suffix(p) = ends_with(p) ? Some[byteslice(0, bytesize - (p.is_a?(String) ? p.bytesize : self[-1].bytesize))] : None
  def strip_circumfix(p, q) = strip_prefix(p).and_then { |s| s.strip_suffix(q) }
  def trim_prefix(p) = strip_prefix(p).unwrap_or(dup)
  def trim_suffix(p) = strip_suffix(p).unwrap_or(dup)

  def trim_start_matches(p)
    return dup if "" == p
    s = self
    s = s.strip_prefix(p).unwrap while s.starts_with(p)
    s.dup
  end

  def trim_end_matches(p)
    return dup if "" == p
    s = self
    s = s.strip_suffix(p).unwrap while s.ends_with(p)
    s.dup
  end

  def trim_matches(p) = trim_start_matches(p).trim_end_matches(p)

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
