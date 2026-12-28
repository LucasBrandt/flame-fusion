# The Verneuil runtime: enough of Rust's standard library, wearing Ruby's clothes.
require "set"
require "monitor"
require "rbconfig"

# A Rust tuple. An Array in every way, except that it knows it is not a Vec.
class Tuple < Array
  def deep_dup = Tuple.new(map(&:deep_dup))
end

module Rust
  class Panic < StandardError
    attr_accessor :payload, :silent
  end

  INT_RANGES = {}
  [8, 16, 32, 64, 128].each do |bits|
    INT_RANGES[:"i#{bits}"] = (-(1 << (bits - 1))..(1 << (bits - 1)) - 1)
    INT_RANGES[:"u#{bits}"] = (0..(1 << bits) - 1)
  end
  INT_RANGES[:isize] = INT_RANGES[:i64]
  INT_RANGES[:usize] = INT_RANGES[:u64]

  # x.i32 is a checked result, x.as_i32 is an `as` cast.
  INT_RANGES.each do |name, range|
    lo, hi = range.begin, range.end
    wrap = lo.zero? ? "self & #{hi}" : "((self + #{-lo}) & #{hi - lo}) - #{-lo}"
    ::Integer.class_eval <<~RUBY, __FILE__, __LINE__ + 1
      def #{name} = (self <= #{hi} && self >= #{lo}) ? self : raise(Rust::Panic, "attempt to compute `\#{self}_#{name}`, which would overflow")
      def as_#{name} = (self <= #{hi} && self >= #{lo}) ? self : #{wrap}
    RUBY
  end

  OS = { "darwin" => "macos", "linux" => "linux", "mswin" => "windows", "mingw" => "windows", "freebsd" => "freebsd" }.find { |k, _| RUBY_PLATFORM.include?(k) }&.last || "linux"
  ARCH = { "arm64" => "aarch64", "aarch64" => "aarch64", "x86_64" => "x86_64", "x64" => "x86_64", "i686" => "x86" }.find { |k, _| RUBY_PLATFORM.include?(k) }&.last || "x86_64"
  FAMILY = OS == "windows" ? "windows" : "unix"

  PANICS = [Panic, ZeroDivisionError, IndexError, FrozenError, SystemStackError].freeze

  # ---- user-defined types ----

  module Value
    include Comparable

    def ==(other) = equal?(other) || (other.is_a?(self.class.root) && other.discr_key == discr_key && other.deconstruct == deconstruct)
    def eql?(other) = self == other
    def discr_key = nil

    def hash
      return [discr_key, *deconstruct].hash unless respond_to?(:hash_into)
      h = DefaultHasher.new
      hash_into(h)
      h.finish
    end

    def <=>(other)
      return cmp(other).discr if respond_to?(:cmp)
      return Rust.option_to_i(partial_cmp(other)) if respond_to?(:partial_cmp)
      order_key <=> other.order_key
    end

    # Comparisons with NaN inside are false, not errors.
    %i[< <= > >=].each do |op|
      define_method(op) { |other| (c = self <=> other) ? c.public_send(op, 0) : false }
    end

    def deep_dup
      copy = dup
      copy.instance_variables.each do |iv|
        copy.instance_variable_set(iv, copy.instance_variable_get(iv).deep_dup)
      end
      copy
    end

    def to_s
      return super unless respond_to?(:fmt)
      f = Formatter.new
      fmt(f)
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

    def ref_at(name) = FieldRef.new(self, name.is_a?(::Integer) ? :"@_#{name}" : :"@#{name}")

    def debug(opts)
      if respond_to?(:fmt_debug)
        f = Formatter.new(opts)
        fmt_debug(f)
        return f.out
      end
      names = self.class.field_names
      return self.class.rust_name if names.empty?
      vals = deconstruct.map { |v| Rust.debug(v, opts) }
      return Rust.debug_group("#{self.class.rust_name}(", vals, ")", opts) if self.class.positional
      Rust.debug_group("#{self.class.rust_name} {", self.class.shown_names.zip(vals).map { |k, v| "#{k}: #{v}" }, "}", opts)
    end
  end

  module Fields
    attr_reader :field_names, :positional, :rust_name, :root

    # For a type whose Ruby name had to differ from its Rust one.
    def named_in_rust(name) = @rust_name = name
    def debug_names(*names) = @debug_names = names
    def shown_names = @debug_names || @field_names

    def define_fields(names, positional)
      @field_names, @positional = names, positional
      ivars = names.map { |n| "@#{n}" }
      own = names - ::Object.instance_methods - Value.instance_methods
      args = positional ? names.map { |n| "arg#{n}" } : names # `_1` is reserved as a parameter name
      params = positional ? args.join(", ") : names.map { |n| "#{n}:" }.join(", ")
      class_eval <<~RUBY, __FILE__, __LINE__ + 1
        #{"attr_reader #{own.map(&:inspect).join(", ")}" unless own.empty?}
        #{"attr_writer #{names.map(&:inspect).join(", ")}" unless names.empty?}
        def self.[](#{params}) = allocate.__init(#{args.join(", ")})
        def __init(#{args.join(", ")})
          #{ivars.zip(args).map { |iv, a| "#{iv} = #{a}" }.join("; ")}
          self
        end
        def deconstruct = [#{ivars.join(", ")}]
        def deconstruct_keys(_) = { #{names.map { |n| "#{n}: @#{n}" }.join(", ")} }
      RUBY
    end
  end

  class Struct
    include Value
    extend Fields

    def self.inherited(sub)
      super
      return if sub.name.nil?
      sub.instance_variable_set(:@rust_name, sub.name.delete_prefix("Rust::"))
      sub.instance_variable_set(:@root, sub)
      sub.define_fields([], true)
    end

    # The version of a generic type for one particular set of type arguments.
    def self.specialize(&body)
      sub = Class.new(self)
      %i[@rust_name @root @field_names @debug_names @positional].each { |iv| sub.instance_variable_set(iv, instance_variable_get(iv)) }
      sub.class_eval(&body)
      sub
    end

    def self.fields(*names) = define_fields(names, false)
    def self.tuple_fields(*names) = define_fields(names, true)
    def order_key = deconstruct

    def replace(other)
      other.instance_variables.each { |iv| instance_variable_set(iv, other.instance_variable_get(iv)) }
      self
    end
  end

  class Enum
    include Value
    extend Fields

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
          sub.define_method(:===) { |o| equal?(o) } if unit
          spec.const_set(c, unit ? sub[] : sub)
        end
        spec
      end

      def tuple(name, count) = variant(name, (0...count).map { |i| :"_#{i}" }, true)
      def named(name, *fields) = variant(name, fields, false)

      def unit(name, discr = nil)
        c = variant(name, [], true, discr)
        c.define_method(:deep_dup) { self }
        # `in Shape::Unit` has to match the unit of any specialised version too.
        c.define_method(:===) { |o| o.is_a?(c) }
        c[]
      end

      def variant(name, fields, positional, discr = nil)
        root = self
        c = Class.new(self)
        c.define_fields(fields, positional)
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
    def order_key = [discr, *deconstruct]
  end

  class Ordering < Enum
    Less = unit(:Less, -1)
    Equal = unit(:Equal, 0)
    Greater = unit(:Greater, 1)
    %i[Relaxed Release Acquire AcqRel SeqCst].each { |n| const_set(n, unit(n, 9)) }
    def self.of(n) = n < 0 ? Less : (n > 0 ? Greater : Equal)

    def reverse = Ordering.of(-discr)
    def then(other) = equal?(Equal) ? other : self
    def then_with = equal?(Equal) ? yield : self
  end

  class PhantomData < Struct
    def to_s = "PhantomData"
  end

  class ControlFlow < Enum
    Continue = tuple(:Continue, 1)
    Break = tuple(:Break, 1)
    def is_break = is_a?(Break)
    def is_continue = is_a?(Continue)
    def break_value = is_break ? Some[@_0] : None
    def unwrap = @_0
  end

  class ErrorKind < Enum
    %i[NotFound PermissionDenied AlreadyExists InvalidInput InvalidData UnexpectedEof Other].each { |n| const_set(n, unit(n)) }
  end

  class ManuallyDrop < Struct
    tuple_fields :_0
    def v = @_0
    def v=(x)
      @_0 = x
    end
  end

  class RecvError < Struct
    def to_s = "receiving on a closed channel"
  end

  class SendError < Struct
    tuple_fields :_0
    def to_s = "sending on a closed channel"
    def debug(_) = "SendError { .. }"
  end

  class TrySendError < Enum
    Full = tuple(:Full, 1)
    Disconnected = tuple(:Disconnected, 1)
    def to_s = is_a?(Full) ? "sending on a full channel" : "sending on a closed channel"
    def debug(_) = is_a?(Full) ? "Full(..)" : "Disconnected(..)"
  end

  class TryRecvError < Enum
    Empty = unit(:Empty)
    Disconnected = unit(:Disconnected)
    def to_s = equal?(Empty) ? "receiving on an empty channel" : "receiving on a closed channel"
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
  end

  class Cow < Enum
    Borrowed = tuple(:Borrowed, 1)
    Owned = tuple(:Owned, 1)
    def v = @_0
    def to_s = Rust.display(@_0)
    def debug(opts) = Rust.debug(@_0, opts)
    def into_owned = is_a?(Owned) ? @_0 : @_0.deep_dup
    def order_key = @_0
    def ==(other) = @_0 == (other.is_a?(Cow) ? other.v : other)
    def hash = @_0.hash
    def self.wrap(x) = x.frozen? || !x.is_a?(::String) ? Borrowed[x] : Owned[x]

    def self.to_mut(cell)
      cell.v = Owned[cell.v.v.deep_dup] unless cell.v.is_a?(Owned)
      cell.v.v
    end
  end

  class Bound < Enum
    Included = tuple(:Included, 1)
    Excluded = tuple(:Excluded, 1)
    Unbounded = unit(:Unbounded)
    def v = @_0
  end

  # ---- Option and Result ----

  class Option < Enum
    NoneClass = variant(:None, [], true)
    NoneClass.define_method(:deep_dup) { self }
    Some = variant(:Some, [:_0], true)
    None = NoneClass[].freeze

    def as_mut = self
    def unwrap_or_owned(d) = some? ? (Rust.drop(d); unwrap) : d
    def or_owned(o) = some? ? (Rust.drop(o); self) : o
    def and_owned(o) = some? ? (Rust.drop(self); o) : (Rust.drop(o); self)
    def and(o) = some? ? o : self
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
    def expect(msg) = raise(Panic, msg)
    def unwrap_or(d) = d
    def unwrap_or_else = yield
    def map = self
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

    def unwrap_or_owned(d) = ok? ? (Rust.drop(d); unwrap) : (Rust.drop(self); d)
    def or_owned(o) = ok? ? (Rust.drop(o); self) : (Rust.drop(self); o)
    def and_owned(o) = ok? ? (Rust.drop(self); o) : (Rust.drop(o); self)
    def ok_owned = ok? ? ok : (Rust.drop(self); None)
    def err_owned = err? ? err : (Rust.drop(self); None)
    def expect_err(msg) = err? ? unwrap_err : raise(Panic, "#{msg}: #{Rust.debug(unwrap)}")
    def map_or(d) = ok? ? yield(unwrap) : d
    def map_or_else(f) = ok? ? yield(unwrap) : f.(unwrap_err)
    def is_ok_and = ok? && yield(unwrap)
    def is_err_and = err? && yield(unwrap_err)
    def or(o) = ok? ? self : o
    def and(o) = ok? ? o : self
    def as_mut = self
    def as_mut_ref = self.class[ref_at(0)]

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
    def update = self.v = yield(v)
    def swap(x) = v.tap { self.v = x }
    def take = swap(None)
    def swap_some(x) = swap(Some[x])
    def as_mut = v
    def as_mut_ref = v.is_a?(Result) ? v.as_mut_ref : (v.some? ? Some[v.ref_at(0)] : v)
    alias as_deref_mut as_mut
    alias as_deref_mut_ref as_mut_ref
    def deconstruct = [v]
    def ==(other) = v == (other.is_a?(Cellular) ? other.v : other)
    def <=>(other) = v <=> (other.is_a?(Cellular) ? other.v : other)
    def to_s = Rust.display(v)
    def debug(opts) = Rust.debug(v, opts)
    def iter_mut = v.iter_mut
    def iter_mut_ref = v.some? ? Iter.of([v.ref_at(0)]) : Iter.of([])
    def get_mut = v
    def get_mut_ref = self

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
    def initialize(get, set) = (@get, @set = get, set)
    def v = @get.()
    def v=(x)
      @set.(x)
    end
  end

  class FieldRef
    include Cellular
    def initialize(obj, ivar) = (@obj, @ivar = obj, ivar)
    def v = @obj.instance_variable_get(@ivar)
    def v=(x)
      @obj.instance_variable_set(@ivar, x)
    end
  end

  class IndexRef
    include Cellular
    def initialize(obj, key) = (@obj, @key = obj, key)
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
    include Cellular
    attr_accessor :v
    def initialize(v) = @v = v
    def get = @v.deep_dup
    def deep_dup = self.class.new(@v.deep_dup)
    def ==(other) = other.is_a?(Cell) && @v == other.v
    def <=>(other) = @v <=> other.v
    def debug(opts) = Rust.debug_group("#{self.class.name[6..]} {", ["value: #{Rust.debug(@v, opts)}"], "}", opts)
    def swap_with(o) = (@v, o.v = o.v, @v; nil)

    def replace(other)
      @v = other.v
      self
    end

    def set_once(x)
      return Err[x] if @v.some?
      @v = Some[x]
      Ok[nil]
    end
  end

  # Counts its borrows: `@state` is how many readers there are, or -1 for a writer.
  class RefCell < Cell
    def initialize(v) = (@v, @state = v, 0)

    # A borrow that is over before anyone else can look: check, do not record.
    def borrow = @state < 0 ? raise(Panic, "RefCell already mutably borrowed") : self
    def borrow_mut = @state == 0 ? self : raise(Panic, busy)
    def busy = @state < 0 ? "RefCell already mutably borrowed" : "RefCell already borrowed"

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

    def try_borrow = @state < 0 ? Err[StdError.new("BorrowError", "already mutably borrowed", "BorrowError")] : Ok[borrow!]
    def try_borrow_mut = @state != 0 ? Err[StdError.new("BorrowMutError", "already borrowed", "BorrowMutError")] : Ok[borrow_mut!]
    def debug(opts) = @state < 0 ? "RefCell { value: <borrowed> }" : super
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

    def self.map(guard)
      x = yield(guard.v)
      Guard.new(x.is_a?(Cellular) ? x : Cell.new(x)) { guard.release }
    end

    def to_s = Rust.display(v)
    def debug(opts) = Rust.debug(v, opts)
    def ==(other) = v == (other.is_a?(Guard) ? other.v : other)
  end

  # Every clone of an Rc is this same object; it only keeps count.
  class Rc
    include Comparable
    attr_accessor :v, :strong, :weak

    def initialize(v) = (@v, @strong, @weak = v, 1, 0)
    def deep_dup = (@strong += 1; self)
    def downgrade = (@weak += 1; Weak.new(self))
    def to_s = Rust.display(@v)
    def debug(opts) = Rust.debug(@v, opts)
    def ==(other) = other.is_a?(Rc) && @v == other.v
    def hash = @v.hash
    alias eql? ==
    def <=>(other) = @v <=> other.v
    def equal?(other) = other.is_a?(Rc) && box.__id__ == other.box.__id__
    def box = self

    def release
      return if (@strong -= 1) != 0
      x, @v = @v, nil
      Rust.drop(x)
    end

    def try_unwrap
      return Err[self] if @strong != 1
      @strong = 0
      Ok[@v]
    end

    # The same allocation, seen as a trait object.
    def unsize
      x = yield(@v)
      x.equal?(@v) ? self : RcView.new(self, x)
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
    def self.get_mut_ref(cell) = (rc = Rust.deref(cell); rc.strong == 1 && rc.weak == 0 ? Some[FieldRef.new(rc, :@v)] : None)
    def self.make_mut(cell) = own(cell).v
    def self.make_mut_ref(cell) = FieldRef.new(own(cell), :@v)

    def self.own(cell)
      rc = cell.v
      return rc if rc.strong == 1 && rc.weak == 0
      fresh = new(rc.v.deep_dup)
      rc.release
      cell.v = fresh
    end
  end

  class RcView < Rc
    attr_reader :box
    def initialize(box, v) = (@box, @v = box, v)
    def strong = @box.strong
    def weak = @box.weak
    def deep_dup = (@box.deep_dup; self)
    def release = @box.release
    def downgrade = (@box.weak += 1; Weak.new(self))
  end

  class Weak
    attr_reader :rc
    def initialize(rc) = @rc = rc
    def upgrade = @rc && @rc.strong > 0 ? Some[@rc.deep_dup] : None
    def strong = @rc ? @rc.strong : 0
    def deep_dup = (@rc.box.weak += 1 if @rc; Weak.new(@rc))
    def release = (@rc.box.weak -= 1 if @rc; nil)
    def debug(_) = "(Weak)"
  end

  class Lazy
    def initialize(&f) = (@f, @lock = f, Monitor.new)

    def v
      @lock.synchronize do
        if @f
          @v = @f.call
          @f = nil
        end
      end
      @v
    end
  end

  # A trait object whose type Ruby cannot tell from the value alone: an i32 and a u8 are both
  # Integer. Maps each trait method to the version that belongs to the original type.
  class Dyn
    attr_reader :cell, :tag

    def initialize(x, table, tag)
      @cell = x.is_a?(Cellular) && !x.is_a?(Cell) ? x : Cell.new(x)
      @table, @tag = table, tag
      table.each do |slot, (name, by_cell)|
        define_singleton_method(slot) do |*args, &f|
          by_cell ? @cell.v.public_send(name, @cell, *args, &f) : @cell.v.public_send(name, *args, &f)
        end
      end
    end

    def v = @cell.v
    def to_s = Rust.display(v)
    def debug(opts) = @tag && @table.empty? ? "Any { .. }" : Rust.debug(v, opts)
    def deep_dup = Dyn.new(v.deep_dup, @table, @tag)
    def ==(other) = other.is_a?(Dyn) && v == other.v
    def is_type(tag) = @tag == tag
    def downcast_ref(tag) = @tag == tag ? Some[v] : None
    def downcast_mut(tag) = @tag == tag ? Some[v] : None
    def downcast_mut_ref(tag) = @tag == tag ? Some[@cell] : None
    def downcast(tag) = @tag == tag ? Ok[v] : Err[self]
    def as_any = self
  end

  # ---- iterators ----

  # Lazy and pull-based, like the real thing. `pull` yields the next item or DONE; `back` does
  # the same from the other end, and `size` says how many are left, where that is known.
  class Iter
    DONE = Object.new.freeze
    attr_reader :size_left
    attr_accessor :owned

    def self.of(array)
      i = 0
      j = array.size
      it = new(back: -> { j > i ? array[j -= 1] : DONE }, size: -> { j - i }) { i < j ? array[(i += 1) - 1] : DONE }
      # A tight loop for the common case. It advances the same `i`, so breaking out is safe.
      it.source = lambda do |f|
        while i < j
          i += 1
          f.call(array[i - 1])
        end
      end
      it
    end

    def self.count_up(lo, hi)
      i = lo
      return new { (i += 1) - 1 }.tap { |it| it.most = :endless } if hi.nil?
      j = hi
      new(back: -> { j > i ? j -= 1 : DONE }, size: -> { j > i ? j - i : 0 }) { i < j ? (i += 1) - 1 : DONE }
    end

    def self.repeat(x) = new { x.deep_dup }
    def self.repeat_with(&f) = new(&f)
    def self.from_fn = new { yield.unwrap_or(DONE) }

    def self.successors(first)
      cur = first
      new do
        next DONE if cur.none?
        x = cur.unwrap
        cur = yield(x)
        x
      end
    end

    attr_writer :source

    def initialize(back: nil, size: nil, &pull)
      @pull = pull
      @back = back
      @size_left = size
      @peeked = nil
      @source = nil
      @owned = false
    end

    def owning = (@owned = true; self)
    def toss(x) = @owned && !DONE.equal?(x) ? Rust.drop(x) : nil

    def pull
      if @peeked
        x = @peeked[0]
        @peeked = nil
        return x
      end
      @pull.call
    end

    # From the back. An adapter that cannot do it (never the case in valid Rust) buffers.
    def pull_back
      unless @back
        rest = []
        until DONE.equal?(x = @pull.call)
          rest << x
        end
        @pull = -> { rest.empty? ? DONE : rest.shift }
        @back = -> { rest.empty? ? DONE : rest.pop }
      end
      x = @back.call
      return x unless DONE.equal?(x) && @peeked
      x = @peeked[0]
      @peeked = nil
      x
    end

    def left = (@size_left ? @size_left.call : nil)&.then { |n| n + (@peeked && !DONE.equal?(@peeked[0]) ? 1 : 0) }

    def each(&f)
      return @source.call(f) if @source && !@peeked
      until DONE.equal?(x = pull)
        yield x
      end
    end

    def to_a
      out = []
      each { |x| out << x }
      out
    end

    def next = DONE.equal?(x = pull) ? None : Some[x]
    def next_back = DONE.equal?(x = pull_back) ? None : Some[x]
    def peek = DONE.equal?(x = (@peeked ||= [@pull.call])[0]) ? None : Some[x]
    def peek_mut = peek
    def peek_mut_ref = peek.some? ? Some[IndexRef.new(@peeked, 0)] : None

    def next_if
      p = peek
      p.some? && yield(p.unwrap) ? self.next : None
    end

    def next_if_eq(x) = next_if { |y| y == x }

    def map
      Iter.new(back: -> { DONE.equal?(x = pull_back) ? DONE : yield(x) }, size: -> { left }) do
        DONE.equal?(x = pull) ? DONE : yield(x)
      end
    end

    def cloned = map { |x| x.deep_dup }

    def filter
      step = lambda do |x, more|
        until DONE.equal?(x) || yield(x)
          toss(x)
          x = more.call
        end
        x
      end
      Iter.new(back: -> { step.(pull_back, -> { pull_back }) }) { step.(pull, -> { pull }) }.at_most(self)
    end

    def filter_map
      step = lambda do |more|
        until DONE.equal?(x = more.call)
          r = yield(x)
          break x = r.unwrap if r.some?
        end
        x
      end
      Iter.new(back: -> { step.(-> { pull_back }) }) { step.(-> { pull }) }.at_most(self)
    end

    def map_while = Iter.new { DONE.equal?(x = pull) ? DONE : yield(x).unwrap_or(DONE) }

    def scan(state)
      cell = Cell.new(state)
      Iter.new { DONE.equal?(x = pull) ? DONE : yield(cell.v, x).unwrap_or(DONE) }
    end

    def scan_ref(state)
      cell = Cell.new(state)
      Iter.new { DONE.equal?(x = pull) ? DONE : yield(cell, x).unwrap_or(DONE) }
    end

    def flatten
      front = rear = nil
      ahead = lambda do
        loop do
          if front
            x = front.pull
            break x unless DONE.equal?(x)
          end
          outer = pull
          break rear ? rear.pull : DONE if DONE.equal?(outer)
          front = Rust.iter(outer)
        end
      end
      behind = lambda do
        loop do
          if rear
            x = rear.pull_back
            break x unless DONE.equal?(x)
          end
          outer = pull_back
          break front ? front.pull_back : DONE if DONE.equal?(outer)
          rear = Rust.iter(outer)
        end
      end
      Iter.new(back: behind, &ahead)
    end

    def flat_map(&f) = map(&f).flatten

    def enumerate
      i = -1
      size = -> { left }
      back = lambda do
        n = left
        x = pull_back
        DONE.equal?(x) ? DONE : Tuple[i + n, x]
      end
      Iter.new(back: @size_left && back, size: size) { DONE.equal?(x = pull) ? DONE : Tuple[i += 1, x] }
    end

    def zip(other)
      back = lambda do
        a, b = left, other.left
        (a - b).times { pull_back } if a > b
        (b - a).times { other.pull_back } if b > a
        x = pull_back
        DONE.equal?(x) ? DONE : Tuple[x, other.pull_back]
      end
      size = -> { [left, other.left].compact.min }
      Iter.new(back: @size_left && other.size_left && back, size: (@size_left || other.size_left) && size) do
        a = pull
        next DONE if DONE.equal?(a)
        b = other.pull
        DONE.equal?(b) ? (toss(a); DONE) : Tuple[a, b]
      end
    end

    def rev = Iter.new(back: -> { pull }, size: @size_left && -> { left }) { pull_back }

    def take(n)
      back = lambda do
        extra = left - n
        extra.times { pull_back } if extra > 0
        n = [n, left].min
        n > 0 ? (n -= 1; pull_back) : DONE
      end
      Iter.new(back: @size_left && back, size: -> { [n, left].compact.min }) { n > 0 ? (n -= 1; pull) : DONE }
    end

    def skip(n)
      rest = lambda do
        while n > 0
          n -= 1
          break if DONE.equal?(x = pull)
          toss(x)
        end
      end
      Iter.new(back: -> { rest.call; pull_back }, size: @size_left && -> { [left - n, 0].max }) do
        rest.call if n > 0
        pull
      end
    end

    def step_by(n)
      first = true
      back = lambda do
        have = left
        have += n - 1 if first
        extra = first ? (left - 1) % n : left % n
        have.zero? || left.zero? ? DONE : (extra.times { pull_back }; x = pull_back; [n - 1, left].min.times { pull_back } if false; x)
      end
      size = -> { first ? (left + n - 1) / n : left / n }
      return Iter.of(to_a.each_slice(n).map(&:first)) if @size_left && @source
      Iter.new(back: nil && back, size: @size_left && size) do
        first ? first = false : (n - 1).times { toss(pull) }
        pull
      end
    end

    def chain(other)
      size = @size_left && other.size_left && -> { left + other.left }
      it = Iter.new(back: -> { DONE.equal?(x = other.pull_back) ? pull_back : x }, size: size) do
        DONE.equal?(x = pull) ? other.pull : x
      end
      it.least = -> { size_hint[0] + other.size_hint[0] }
      it.most = -> { (a = upper) && (b = other.upper) && a + b }
      it
    end

    def cycle
      items = nil
      i = -1
      Iter.new do
        items ||= to_a
        items.empty? ? DONE : items[(i += 1) % items.size].deep_dup
      end
    end

    def intersperse(sep)
      started = false
      waiting = nil
      Iter.new do
        if waiting
          x, waiting = waiting, nil
          next x[0]
        end
        x = pull
        next x if DONE.equal?(x)
        next (started = true; x) unless started
        waiting = [x]
        sep.deep_dup
      end
    end

    def take_while
      done = false
      Iter.new do
        x = done ? DONE : pull
        unless DONE.equal?(x) || yield(x)
          toss(x)
          x = DONE
        end
        done = true if DONE.equal?(x)
        x
      end
    end

    def skip_while
      skipping = true
      Iter.new do
        x = pull
        while skipping && !DONE.equal?(x) && yield(x)
          toss(x)
          x = pull
        end
        skipping = false
        x
      end
    end

    def inspect
      return super() unless block_given?
      map { |x| yield(x); x }
    end

    def fold(acc)
      each { |x| acc = yield(acc, x) }
      acc
    end

    def rfold(acc, &f) = rev.fold(acc, &f)

    def reduce
      first = pull
      return None if DONE.equal?(first)
      Some[fold(first) { |a, b| yield(a, b) }]
    end

    # `good` is what going on looks like: Some, Ok or ControlFlow::Continue.
    def try_fold(good, acc)
      each do |x|
        r = yield(acc, x)
        return r unless r.is_a?(good)
        acc = r.unwrap
      end
      good[acc]
    end

    def try_for_each(good)
      each do |x|
        r = yield(x)
        return r unless r.is_a?(good)
      end
      good[nil]
    end

    def fuse
      over = false
      Iter.new(back: @back, size: @size_left) do
        x = over ? DONE : pull
        over = true if DONE.equal?(x)
        x
      end
    end

    def sum(type)
      return fold(-0.0) { |a, b| a + b } if type == :f64
      return fold(-0.0.f32) { |a, b| a + b } if type == :f32
      range = INT_RANGES[type]
      fold(0) { |a, b| range.cover?(a += b) ? a : raise(Panic, "attempt to add with overflow") }
    end

    def product(type)
      return fold(1.0) { |a, b| a * b } if type == :f64
      return fold(1.0.f32) { |a, b| a * b } if type == :f32
      range = INT_RANGES[type]
      fold(1) { |a, b| range.cover?(a *= b) ? a : raise(Panic, "attempt to multiply with overflow") }
    end

    def count
      n = 0
      each { |x| toss(x); n += 1 }
      n
    end

    def size_hint
      n = left
      return Tuple[n, Some[n]] if n
      return Tuple[INT_RANGES[:usize].end, None] if @most == :endless
      hi = @most&.call
      Tuple[@least ? @least.call : 0, hi ? Some[hi] : None]
    end

    attr_writer :least

    # An upper bound on what is left, or :endless.
    attr_writer :most
    def upper = left || (@most.is_a?(Proc) ? @most.call : nil)
    def at_most(it) = tap { @most = -> { it.upper } }

    def last
      out = DONE
      each { |x| toss(out); out = x }
      DONE.equal?(out) ? None : Some[out]
    end

    def nth(n)
      n.times { toss(pull) }
      self.next
    end

    def all?
      each { |x| return false unless yield(x) }
      true
    end

    def any?
      each { |x| return true if yield(x) }
      false
    end

    def find
      each { |x| return Some[x] if yield(x); toss(x) }
      None
    end

    def rfind(&f) = rev.find(&f)

    def find_map
      each { |x| r = yield(x); return r if r.some? }
      None
    end

    def position
      i = 0
      each { |x| return Some[i] if yield(x); i += 1 }
      None
    end

    def rposition
      until (n = left) == 0
        return Some[n - 1] if yield(pull_back)
      end
      None
    end

    def eq_iter?(other) = to_a == other.to_a
    def is_sorted = to_a.is_sorted
    def nth_back(n) = (n.times { toss(pull_back) }; next_back)
    def rest_array = deep_dup.to_a
    def rest_string = rest_array.join

    def best(keep_last)
      out = DONE
      each do |x|
        next out = x if DONE.equal?(out)
        c = yield(x, out)
        if c > 0 || (c == 0 && keep_last)
          toss(out)
          out = x
        else
          toss(x)
        end
      end
      DONE.equal?(out) ? None : Some[out]
    end

    # On ties Rust's max keeps the last element and min keeps the first.
    def max = best(true) { |a, b| a <=> b }
    def min = best(false) { |a, b| b <=> a }
    def max_by = best(true) { |a, b| yield(a, b).discr }
    def min_by = best(false) { |a, b| yield(b, a).discr }
    def max_by_key = map { |x| [yield(x), x] }.best(true) { |a, b| a[0] <=> b[0] }.map { |x| x[1] }
    def min_by_key = map { |x| [yield(x), x] }.best(false) { |a, b| b[0] <=> a[0] }.map { |x| x[1] }

    def partition
      yes, no = [], []
      each { |x| (yield(x) ? yes : no) << x }
      Tuple[yes, no]
    end

    def unzip(a, b)
      pairs = to_a
      Tuple[Iter.of(pairs.map { |x| x[0] }).public_send(a), Iter.of(pairs.map { |x| x[1] }).public_send(b)]
    end

    def to_h
      out = {}
      each { |k, v| out[k] = v }
      out
    end

    def to_set = to_a.to_set
    def to_btree_map = BTreeMap.from(to_a)
    def to_btree_set = BTreeSet.new(to_a)
    def to_heap = BinaryHeap.new(to_a)
    def to_string = +to_a.join
    def to_s = deep_dup.to_a.join # char::to_uppercase() can be printed
    def to_rc = Rc.new(to_a)
    def to_unit = each {}
    def iter = self
    # The escaping and case-changing iterators can be printed, which shows what is left of them.
    def to_s = deep_dup.to_a.map { |x| x.is_a?(::Integer) ? x.chr : x.name }.join
    def deep_dup = (items = to_a; again = Iter.of(items); @pull = again.method(:pull).to_proc; @back = -> { again.pull_back }; @size_left = -> { again.left }; @source = nil; Iter.of(items.deep_dup))

    def release
      until DONE.equal?(x = pull)
        Rust.drop(x) if @owned
      end
    end

    def try_collect(ok, into)
      failed = nil
      items = Iter.new do
        x = pull
        next DONE if DONE.equal?(x)
        next x.unwrap if x.is_a?(ok)
        failed = x
        DONE
      end
      out = items.public_send(into)
      failed || ok[out]
    end
  end

  # ---- collections Ruby does not have ----

  class BTreeMap
    include Comparable
    attr_reader :h

    def self.from(pairs) = new.tap { |m| pairs.each { |k, v| m[k] = v } }

    def initialize
      @h = {}
      @keys = []
    end

    def keys = @keys ||= @h.keys.sort
    def values = keys.map { |k| @h[k] }
    def to_a = keys.map { |k| Tuple[k, @h[k]] }
    def each = keys.each { |k| yield [k, @h[k]] }
    def iter = Iter.of(to_a)
    def [](k) = @h[k]
    def fetch(k) = @h.fetch(k)
    def key?(k) = @h.key?(k)
    def size = @h.size
    def empty? = @h.empty?
    def get(k) = @h.get(k)
    def get_mut(k) = @h.get_mut(k)
    def get_mut_ref(k) = @h.get_mut_ref(k)
    def entry(k) = Entry.new(self, k)
    def ==(other) = other.is_a?(BTreeMap) && @h == other.h
    def <=>(other) = to_a <=> other.to_a
    def hash = to_a.hash
    alias eql? ==
    def values_mut = Iter.of(values)
    def values_mut_ref = Iter.of(keys.map { |k| IndexRef.new(@h, k) })
    def iter_mut = iter
    def iter_mut_ref = Iter.of(keys.map { |k| Tuple[k, IndexRef.new(@h, k)] })
    def remove_entry(k) = get_key_value(k).map { |e| remove(k); e }
    def get_key_value(k) = (e = @h.assoc(k)) ? Some[Tuple[*e]] : None
    def ref_at(k) = IndexRef.new(@h, k)
    def drain_all = Iter.of(to_a.tap { clear })
    def first_entry = empty? ? None : Some[Entry.new(self, keys[0])]
    def last_entry = empty? ? None : Some[Entry.new(self, keys[-1])]
    def range_mut_ref(r) = Iter.of(keys.select { |k| Rust.within?(r, k) }.map { |k| Tuple[k, IndexRef.new(@h, k)] })
    def range_mut(r) = range(r)
    def append_all(o) = (merge!(o); o.clear)
    def split_off(k) = BTreeMap.from(to_a.select { |x, _| (x <=> k) >= 0 }.each { |x, _| remove(x) })
    def extract_if = Iter.of(to_a.select { |k, v| yield(k, v) }.each { |k, _| remove(k) })
    def extract_if_ref = Iter.of(to_a.select { |k, _| yield(k, IndexRef.new(@h, k)) }.map { |k, _| remove_entry(k).unwrap })
    def deep_dup = BTreeMap.from(to_a.deep_dup)

    def []=(k, v)
      @keys = nil unless @h.key?(k)
      @h[k] = v
    end

    def insert(k, v)
      old = get(k)
      self[k] = v
      old
    end

    def remove(k)
      @keys = nil if @h.key?(k)
      @h.remove(k)
    end

    def clear
      @h.clear
      @keys = []
    end

    def replace(other)
      @h = other.h
      @keys = nil
      self
    end

    def dup = BTreeMap.new.tap { |m| m.replace(self) }

    def merge!(other)
      other.each { |k, v| self[k] = v }
      self
    end

    def retain
      keys.dup.each { |k| remove(k) unless yield(k, @h[k]) }
    end

    def retain_ref
      keys.dup.each { |k| remove(k) unless yield(k, IndexRef.new(@h, k)) }
    end

    def pop_first = empty? ? None : keys[0].then { |k| Some[Tuple[k, remove(k).unwrap]] }
    def pop_last = empty? ? None : keys[-1].then { |k| Some[Tuple[k, remove(k).unwrap]] }
    def range(r) = Iter.of(to_a.select { |k, _| Rust.within?(r, k) })
  end

  class BTreeSet
    include Comparable
    attr_reader :m

    def initialize(items = [])
      @m = BTreeMap.new
      items.each { |x| @m[x] = true }
    end

    def insert(x) = !@m.key?(x) && (@m[x] = true)
    def include?(x) = @m.key?(x)
    def remove(x) = @m.remove(x).some?
    def to_a = @m.keys.dup
    def each(&) = @m.keys.each(&)
    def iter = Iter.of(to_a)
    def size = @m.size
    def empty? = @m.empty?
    def clear = @m.clear
    def merge(items) = items.each { |x| @m[x] = true }
    def pop_first = @m.pop_first.map { |k, _| k }
    def pop_last = @m.pop_last.map { |k, _| k }
    def retain = to_a.each { |x| @m.remove(x) unless yield(x) }
    def range(r) = Iter.of(to_a.select { |x| Rust.within?(r, x) })
    def union(o) = BTreeSet.new(to_a + o.to_a).iter
    def intersection(o) = Iter.of(to_a.select { |x| o.include?(x) })
    def difference(o) = Iter.of(to_a.reject { |x| o.include?(x) })
    def is_subset(o) = to_a.all? { |x| o.include?(x) }
    def |(o) = BTreeSet.new(to_a + o.to_a)
    def &(o) = intersection(o).to_btree_set
    def -(o) = difference(o).to_btree_set
    def ^(o) = (self | o) - (self & o)
    def get(x) = include?(x) ? Some[to_a.find { |y| (y <=> x) == 0 }] : None
    def take_item(x) = get(x).map { |y| remove(y); y }
    def append_all(o) = (merge(o.to_a); o.clear)
    def split_off(x) = BTreeSet.new(to_a.select { |y| (y <=> x) >= 0 }.each { |y| remove(y) })
    def extract_if = Iter.of(to_a.select { |x| yield(x) }.each { |x| remove(x) })
    def deep_dup = BTreeSet.new(to_a.deep_dup)
    def ==(other) = other.is_a?(BTreeSet) && to_a == other.to_a
    def <=>(other) = to_a <=> other.to_a
    def hash = to_a.hash
    alias eql? ==
    def dup = BTreeSet.new(to_a)

    def replace(other)
      @m = other.m
      self
    end

  end

  class BinaryHeap
    def initialize(items = [])
      @a = []
      items.each { |x| push(x) }
    end

    def size = @a.size
    def empty? = @a.empty?
    def peek = @a.first_opt
    def into_sorted_vec = @a.sort
    def to_a = @a.dup
    def iter = Iter.of(@a.dup)
    def clear = @a.clear
    def extend(it) = it.each { |x| push(x) }
    def append_all(o) = o.drain_all.each { |x| push(x) }
    def drain_all = Iter.of(@a.dup.tap { @a.clear })
    def retain = replace(BinaryHeap.new(@a.select { |x| yield(x) }))
    def deep_dup = BinaryHeap.new(@a.deep_dup)
    def replace(o) = (@a = o.to_a; self)

    def push(x)
      i = @a.size
      @a << x
      while i > 0 && (@a[p = (i - 1) / 2] <=> x) < 0
        @a[i] = @a[p]
        i = p
      end
      @a[i] = x
      nil
    end

    def pop
      return None if @a.empty?
      top = @a[0]
      x = @a.pop
      return Some[top] if @a.empty?
      i = 0
      n = @a.size
      while (c = 2 * i + 1) < n
        c += 1 if c + 1 < n && (@a[c + 1] <=> @a[c]) > 0
        break if (@a[c] <=> x) <= 0
        @a[i] = @a[c]
        i = c
      end
      @a[i] = x
      Some[top]
    end
  end

  class Entry
    # `match map.entry(k) { Entry::Occupied(e) => ..., Entry::Vacant(e) => ... }`
    Occupied = Object.new.tap { |o| def o.===(e) = e.occupied? }
    Vacant = Object.new.tap { |o| def o.===(e) = !e.occupied? }
    def occupied? = @map.key?(@key)
    def deconstruct = [self]
    def fetch = @map.fetch(@key)
    def get_mut = fetch
    def get_mut_ref = IndexRef.new(@map, @key)
    def put(v) = fetch.tap { @map[@key] = v }
    def take_out = @map.remove(@key).unwrap
    def take_pair = Tuple[@key, take_out]

    def initialize(map, key) = (@map, @key = map, key)

    def or_insert(v)
      @map[@key] = v unless @map.key?(@key)
      @map.fetch(@key)
    end

    def or_insert_owned(v)
      Rust.drop(v) if @map.key?(@key)
      or_insert(v)
    end

    def or_insert_with
      @map[@key] = yield unless @map.key?(@key)
      @map.fetch(@key)
    end

    def or_insert_ref(v) = (or_insert(v); IndexRef.new(@map, @key))
    def or_insert_with_ref(&f) = (or_insert_with(&f); IndexRef.new(@map, @key))

    def key = @key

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

  class Formatter
    attr_reader :out

    def initialize(opts = nil)
      @opts = opts || {}
      @out = +""
    end

    def write_fmt(s)
      @out << s
      Ok[nil]
    end

    def pad(s)
      s = s[0, @opts[:prec]] if @opts[:prec]
      write_fmt(Rust.pad_to(s, @opts, "<"))
    end

    def pad_whole(s) = write_fmt(Rust.pad_to(s, @opts, "<"))
    def fill_char = (@opts[:fill] || " ").to_sym
    def plus? = !!@opts[:plus]
    def minus? = !!@opts[:minus]
    def zero? = !!@opts[:zero]
    def pad_integral(pos, prefix, s) = write_fmt(Rust.pad_num(pos ? s : "-#{s}", @opts[:alt] ? prefix : "", @opts))
    def width_opt = (w = @opts[:width]) ? Some[w] : None
    def precision_opt = (p = @opts[:prec]) ? Some[p] : None
    def alternate? = !!@opts[:pretty]
    def debug_struct(name) = DebugBuilder.new(self, "#{name} {", "}", @opts)
    def debug_tuple(name) = DebugBuilder.new(self, "#{name}(", ")", @opts)
    def debug_list = DebugBuilder.new(self, "[", "]", @opts)
    def debug_set = DebugBuilder.new(self, "{", "}", @opts)
    alias debug_map debug_set
  end

  class DebugBuilder
    def initialize(f, open, close, opts) = (@f, @open, @close, @opts, @items = f, open, close, opts, [])
    def field(name, x) = (@items << "#{name}: #{Rust.debug(x, @opts)}"; self)
    def entry(x) = (@items << Rust.debug(x, @opts); self)

    def entries(it)
      it.each { |x| @items << (x.is_a?(Tuple) && @open == "{" ? "#{Rust.debug(x[0], @opts)}: #{Rust.debug(x[1], @opts)}" : Rust.debug(x, @opts)) }
      self
    end

    def finish
      open = @items.empty? ? @open.delete_suffix(" {") : @open
      @f.write_fmt(@items.empty? && @open.end_with?(" {") ? open : Rust.debug_group(@open, @items, @close, @opts))
    end
  end

  # Errors from std are plain messages with a name.
  class StdError
    attr_reader :name, :msg
    def initialize(name, msg, dbg) = (@name, @msg, @dbg = name, msg, dbg)
    def to_s = @msg
    def debug(_) = @dbg
    def deep_dup = self
    def ==(other) = other.is_a?(StdError) && @dbg == other.debug(nil)
    def source = None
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

    def to_s
      return "incomplete utf-8 byte sequence from index #{@valid_up_to}" if @error_len.none?
      "invalid utf-8 sequence of #{@error_len.unwrap} bytes from index #{@valid_up_to}"
    end
  end

  class FromUtf8Error < Struct
    fields :bytes, :error
    def to_s = @error.to_s
    def into_bytes = @bytes
  end

  module Stdout
    def self.write_fmt(s)
      print s
      Ok[nil]
    end

    def self.write_all(b)
      $stdout.write(b.pack("C*"))
      Ok[nil]
    end

    def self.flush
      $stdout.flush
      Ok[nil]
    end
  end

  module Stderr
    def self.write_fmt(s)
      $stderr.print s
      Ok[nil]
    end

    def self.flush = Ok[nil]
  end

  module Stdin
    def self.lines = Iter.new { (s = $stdin.gets) ? Ok[s.chomp] : Iter::DONE }
    def self.read_all = Ok[$stdin.read]

    def self.read_line(buf)
      s = $stdin.gets || ""
      buf << s
      Ok[s.bytesize]
    end

    def self.read_into(buf)
      s = $stdin.read
      buf << s
      Ok[s.bytesize]
    end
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
    def -@ = F32.new(-@to_f)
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
    def abs = F32.new(@to_f.abs)
    def trunc_f = F32.new(@to_f.trunc_f)
    def log1p = libm(:log1pf)
    def next_float = nan? || @to_f == ::Float::INFINITY ? self : (@to_f == 0 ? F32.from_bits(1) : F32.from_bits(to_bits + (@to_f > 0 ? 1 : -1)))
    def prev_float = -(-self).next_float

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

  # Rust.current is the JoinHandle of the running thread, if it is not the main one.
  class JoinHandle
    @next_id = 1
    class << self
      def fresh_id = @next_id += 1
    end

    attr_reader :id

    attr_reader :name

    def initialize(name = nil, &body)
      @name = name
      @id = JoinHandle.fresh_id
      @thread = ::Thread.new do
        ::Thread.current[:rust] = self
        ::Thread.current.report_on_exception = false
        begin
          Ok[body.call]
        rescue *PANICS => e
          Rust.report(e, name || "<unnamed>")
          Err[Rust.payload(e)]
        ensure
          Rust.drop(body)
        end
      end
    end

    def join = @thread.value
    def is_finished = !@thread.alive?
  end

  module Thread
    def self.id = ThreadId.new(::Thread.current[:rust]&.id || 1)
    def self.name = (t = ::Thread.current[:rust]) ? (t.name ? Some[t.name] : None) : Some["main"]
  end

  class Builder
    def name(s) = (@name = s; self)
    def spawn(&f) = Ok[JoinHandle.new(@name, &f)]
  end

  class ThreadId
    attr_reader :n
    def initialize(n) = @n = n
    def debug(_) = "ThreadId(#{@n})"
    def ==(o) = o.is_a?(ThreadId) && @n == o.n
    alias eql? ==
    def hash = @n.hash
  end

  class Scope
    def self.run
      s = new
      out = yield(s)
      s.finish
      out
    end

    def initialize = @handles = []
    def spawn(&f) = JoinHandle.new(&f).tap { |h| @handles << h }
    def finish = @handles.map(&:join).any?(&:err?) && raise(Panic, "a scoped thread panicked")
  end

  class Mutex < Cell
    attr_reader :lock_

    def initialize(v) = (@v, @lock_, @poisoned = v, ::Thread::Mutex.new, false)

    def guard
      Guard.new(self) do
        @poisoned = true if $!.is_a?(Panic)
        @lock_.unlock
      end
    end

    def lock
      @lock_.lock
      @poisoned ? Err[PoisonError.new(guard)] : Ok[guard]
    end

    def try_lock = @lock_.try_lock ? Ok[guard] : Err[StdError.new("TryLockError", "try_lock failed because the operation would block", "WouldBlock")]
    def is_poisoned = @poisoned
    def into_inner = @poisoned ? Err[PoisonError.new(@v)] : Ok[@v]
    def debug(opts) = "Mutex { data: #{Rust.debug(@v, opts)}, poisoned: #{@poisoned}, .. }"
  end

  class PoisonError < StdError
    def initialize(inner) = (super("PoisonError", "poisoned lock: another task failed inside", "PoisonError { .. }"); @inner = inner)
    def into_inner = @inner
  end

  class RwLock < Cell
    def initialize(v) = (@v, @m, @cv, @readers = v, ::Thread::Mutex.new, ::Thread::ConditionVariable.new, 0)

    def read
      @m.synchronize do
        @cv.wait(@m) while @readers < 0
        @readers += 1
      end
      Ok[Guard.new(self) { done(@readers - 1) }]
    end

    def write
      @m.synchronize do
        @cv.wait(@m) while @readers != 0
        @readers = -1
      end
      Ok[Guard.new(self) { done(0) }]
    end

    def done(n)
      @m.synchronize do
        @readers = n
        @cv.broadcast
      end
    end

    def into_inner = Ok[@v]
  end

  class Condvar
    def initialize = @cv = ::Thread::ConditionVariable.new
    def wait(g) = (@cv.wait(g.cell.lock_); Ok[g])
    def wait_while(g) = (@cv.wait(g.cell.lock_) while yield(g.v); Ok[g])
    def wait_while_ref(g) = (@cv.wait(g.cell.lock_) while yield(g); Ok[g])
    def notify_one = (@cv.signal; nil)
    def notify_all = (@cv.broadcast; nil)
  end

  class Barrier
    def initialize(n) = (@n, @here, @round, @m, @cv = n, 0, 0, ::Thread::Mutex.new, ::Thread::ConditionVariable.new)

    def wait
      @m.synchronize do
        round = @round
        if (@here += 1) == @n
          @here = 0
          @round += 1
          @cv.broadcast
        else
          @cv.wait(@m) while round == @round
        end
      end
      nil
    end
  end

  class Atomic < Cell
    def initialize(v, type) = (@v, @type, @m = v, type, ::Thread::Mutex.new)
    def load(_) = @v
    def store(x, _) = (@m.synchronize { @v = x }; nil)
    def swap(x, _) = step { x }
    def fetch_add(x, _) = step { |v| v + x }
    def fetch_sub(x, _) = step { |v| v - x }
    def fetch_max(x, _) = step { |v| [v, x].max }
    def fetch_min(x, _) = step { |v| [v, x].min }
    def fetch_or(x, _) = step { |v| v | x }
    def fetch_and(x, _) = step { |v| v & x }
    def fetch_xor(x, _) = step { |v| v ^ x }
    def debug(_) = @v.to_s

    def step
      @m.synchronize do
        old = @v
        new = yield(old)
        @v = @type == :bool ? new : new.public_send(:"as_#{@type}")
        old
      end
    end

    def compare_exchange(want, new, _, _)
      @m.synchronize do
        old = @v
        next Err[old] unless old == want
        @v = new
        Ok[old]
      end
    end
  end

  class Channel
    attr_accessor :senders, :open
    attr_reader :queue, :m, :cv

    def self.pair(bound = nil)
      c = new(bound)
      Tuple[Sender.new(c), Receiver.new(c)]
    end

    def initialize(bound) = (@bound, @queue, @m, @cv, @senders, @open = bound, [], ::Thread::Mutex.new, ::Thread::ConditionVariable.new, 1, true)

    def send(x)
      @m.synchronize do
        @cv.wait(@m) while @open && @bound && @queue.size >= [@bound, 1].max
        next Err[SendError[x]] unless @open
        @queue << x
        @cv.broadcast
        @cv.wait(@m) while @bound == 0 && @open && @queue.include?(x)
        Ok[nil]
      end
    end

    def try_send(x)
      full = @m.synchronize { @open && @bound && @queue.size >= @bound }
      return Err[TrySendError::Full[x]] if full
      send(x).map_err { TrySendError::Disconnected[x] }
    end

    def recv(limit = nil)
      stop = limit && Process.clock_gettime(Process::CLOCK_MONOTONIC) + limit
      @m.synchronize do
        while @queue.empty?
          return :closed if @senders == 0
          left = stop && stop - Process.clock_gettime(Process::CLOCK_MONOTONIC)
          return :late if left && left <= 0
          @cv.wait(@m, left)
        end
        x = @queue.shift
        @cv.broadcast
        [x]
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

  class Sender
    def initialize(c) = @c = c
    def send(x) = @c.send(x)
    def try_send(x) = @c.try_send(x)
    def deep_dup = (@c.leave { @c.senders += 1 }; Sender.new(@c))
    def release = (c, @c = @c, nil; c&.leave { c.senders -= 1 })
    def debug(_) = "Sender { .. }"
  end

  class Receiver
    def initialize(c) = @c = c
    def recv = (x = @c.recv) == :closed ? Err[RecvError[]] : Ok[x[0]]
    def iter = Iter.new { (x = @c.recv) == :closed ? Iter::DONE : x[0] }
    def try_iter = Iter.new { (x = @c.recv(0)).is_a?(Array) ? x[0] : Iter::DONE }

    def try_recv
      x = @c.recv(0)
      return Ok[x[0]] if x.is_a?(Array)
      Err[x == :late ? TryRecvError::Empty : TryRecvError::Disconnected]
    end

    def recv_timeout(ns)
      x = @c.recv(Rational(ns, 1_000_000_000))
      return Ok[x[0]] if x.is_a?(Array)
      Err[x == :late ? RecvTimeoutError::Timeout : RecvTimeoutError::Disconnected]
    end

    def release
      c, @c = @c, nil
      return unless c
      c.leave { c.open = false }
      Rust.drop(c.queue)
    end
  end

  # ---- async ----

  # A Rust future does nothing until polled. So does a Fiber until resumed.
  class Future
    def initialize(body) = (@body, @fiber, @done = body, nil, false)

    def poll(cx)
      raise Panic, "`async fn` resumed after completion" if @done
      @fiber ||= Fiber.new do |first|
        Fiber[:rust_cx] = first
        [@body.call]
      end
      r = @fiber.resume(cx)
      return Poll::Pending unless r.is_a?(Array)
      @done = true
      Poll::Ready[r[0]]
    end

    # Dropping a half-finished future unwinds it, running its drops.
    def release
      @fiber.kill if @fiber&.alive? && !@done
      Rust.drop(@body) unless @fiber
      nil
    end
  end

  class Context
    attr_reader :waker
    def initialize(waker) = @waker = waker
  end

  class Waker
    def initialize(target) = @target = target
    def wake = wake_by_ref
    def deep_dup = Waker.new(@target)

    def wake_by_ref
      return unless @target
      return @target.v.wake(@target) if @target.is_a?(Rc)
      @target.wake_by_ref
      nil
    end
  end

  class RawWaker
    def initialize(data, table) = (@data, @table = data, table)
    def deep_dup = @table[0].(@data)
    def wake = @table[1].(@data)
    def wake_by_ref = @table[2].(@data)
    def release = @table[3].(@data)
  end

  # ---- hashing ----

  # SipHash-1-3 with zero keys: what std's DefaultHasher computes, bit for bit.
  class DefaultHasher
    M = 0xFFFFFFFFFFFFFFFF

    def initialize
      @bytes = "".b
    end

    def write(bytes) = (@bytes << bytes.pack("C*"); nil)
    def write_str(s) = (@bytes << s.b << "\xff".b; nil)
    def write_int(n, type) = (@bytes << n.to_bytes(type).pack("C*"); nil)
    def deep_dup = DefaultHasher.new.tap { |h| h.write(@bytes.bytes) }

    def finish
      v0, v1, v2, v3 = 0x736f6d6570736575, 0x646f72616e646f6d, 0x6c7967656e657261, 0x7465646279746573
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

  class << self
    # Rust gives main 8 MB of stack, Ruby about one. A recursive program starts over with more.
    STACK = { "RUBY_THREAD_VM_STACK_SIZE" => "268435456", "RUBY_THREAD_MACHINE_STACK_SIZE" => "268435456" }.freeze

    def run(deep: false, fallible: false, &main)
      if deep && !ENV["RUBY_THREAD_VM_STACK_SIZE"] && File.file?($PROGRAM_NAME)
        $stdout.flush
        exec(STACK, RbConfig.ruby, $PROGRAM_NAME, *ARGV)
      end
      return ::Thread.new { run_main(fallible, &main) }.join if deep
      run_main(fallible, &main)
    end

    def run_main(fallible)
      result = yield
      if fallible && result.is_a?(Err)
        $stdout.flush
        warn "Error: #{debug(result.unwrap_err)}"
        exit!(1)
      end
      $stdout.flush
      exit!(0)
    rescue *PANICS => e
      report(e, "main")
      exit!(e.is_a?(SystemStackError) ? 134 : 101)
    end

    def panic_message(e)
      case e
      when ZeroDivisionError then +"attempt to divide by zero"
      when SystemStackError then +"stack overflow"
      else e.message.sub(/\Aindex (\d+) outside of array bounds: -?\d+\.\.\.(\d+)\z/) { "index out of bounds: the len is #{$2} but the index is #{$1}" }
      end
    end

    def report(e, name)
      $stdout.flush
      return if @quiet || (e.is_a?(Panic) && e.silent)
      $stderr.puts "thread '#{name}' panicked:\n#{panic_message(e)}"
      $stderr.puts e.backtrace.first(12).join("\n") if ENV["RUST_BACKTRACE"]
    end

    def catch_unwind
      Ok[yield]
    rescue *PANICS => e
      report(e, ::Thread.current[:rust] ? "<unnamed>" : "main")
      Err[payload(e)]
    end

    # A panic that carries a value: resume_unwind says nothing on the way.
    def throw_panic(value, silent)
      e = Panic.new("Box<dyn Any>")
      e.payload, e.silent = value, silent
      raise e
    end

    # panic!("literal") carries a &str, panic!("{x}") a String; only the first is frozen.
    def payload(e) = e.is_a?(Panic) && e.payload || Dyn.new(panic_message(e), {}, e.message.frozen? && e.is_a?(Panic) ? "&str" : "String")

    def quiet_panics! = (@quiet = true; nil)

    # ---- ownership ----

    # moved(x, x = nil): the old value of x, with x cleared.
    def moved(x, _) = x

    # The new value for a place, after dropping the one it had.
    def swap_in(new, old)
      drop(old)
      new
    end

    def overwrite(place, x)
      old = place.dup
      place.replace(x)
      drop(old)
      nil
    end

    def after(x)
      yield
      x
    end

    # Hands a closure to something that uses it up.
    def using(f)
      yield(f)
    ensure
      drop(f)
    end

    # Vec's growth policy, for programs that look at it.
    def with_capacity(x, n) = x.tap { x.instance_variable_set(:@cap, n) }

    def reserve(x, n)
      size = x.is_a?(::String) ? x.bytesize : x.size
      cap = x.instance_variable_get(:@cap) || size
      x.instance_variable_set(:@cap, [cap * 2, size + n].max) if size + n > cap
      nil
    end

    def shrink(x, least = 0)
      size = x.is_a?(::String) ? x.bytesize : x.size
      x.instance_variable_set(:@cap, [size, least].max)
      nil
    end

    def shrunk(x) = (shrink(x); x)

    # Steps a Range held in a variable, writing back where it has got to.
    def range_iter(cell)
      Iter.new(
        back: lambda do
          r = cell.v
          hi = r.exclude_end? ? r.end - 1 : r.end
          next Iter::DONE if hi < r.begin
          cell.v = (r.begin...hi)
          hi
        end,
        size: cell.v.end && -> { r = cell.v; [r.end - r.begin + (r.exclude_end? ? 0 : 1), 0].max }
      ) do
        r = cell.v
        next Iter::DONE if r.void?
        cell.v = Range.new(r.begin + 1, r.end, r.exclude_end?)
        r.begin
      end
    end

    def capacity(x, size, least)
      cap = x.instance_variable_get(:@cap) || size
      cap = [cap * 2, size, least].max if size > cap
      x.instance_variable_set(:@cap, cap)
    end

    # Ties cleanup to a closure: it runs when the closure itself is dropped.
    def owning(f, &cleanup)
      f.instance_variable_set(:@cleanup, cleanup)
      f
    end

    def on(cell) = yield(cell.v, cell)

    # Drops whatever a shrinking operation removed from a collection.
    def dropping(coll)
      before = coll.is_a?(BTreeMap) || coll.is_a?(Hash) ? coll.to_a.flat_map(&:to_a) : coll.to_a.dup
      out = yield
      after = {}.compare_by_identity
      now = coll.is_a?(BTreeMap) || coll.is_a?(Hash) ? coll.to_a.flat_map(&:to_a) : coll.to_a
      now.each { |x| after[x] = (after[x] || 0) + 1 }
      before.each { |x| (after[x] || 0) > 0 ? after[x] -= 1 : drop(x) }
      out
    end

    # Runs a value's Drop impl, then its fields', the way rustc's drop glue does.
    def drop(x)
      case x
      when nil, ::Integer, Float, Symbol, ::String, true, false then nil
      when Option::Some, Result, Poll then x.is_a?(Poll) && x.is_pending ? nil : drop(x.move_out(0))
      when Reverse then drop(x.move_out(0))
      when Value
        x.drop!  if x.respond_to?(:drop!)
        x.drop_fields if x.respond_to?(:drop_fields)
      when Array then x.each { |v| drop(v) }
      when Hash, BTreeMap then x.to_a.each { |k, v| drop(k); drop(v) }
      when Set, BTreeSet, BinaryHeap then x.to_a.each { |v| drop(v) }
      when Rc, Weak, Guard, Iter, Sender, Receiver, Future, RawWaker then x.release
      when Cell then drop(x.v)
      when Dyn then drop(x.v)
      when PoisonError then drop(x.into_inner)
      when Proc
        f = x.instance_variable_get(:@cleanup)
        x.instance_variable_set(:@cleanup, nil) if f
        f&.call
      end
      nil
    end

    # ---- unsafe ----

    PACK = { u8: "C", i8: "c", u16: "S", i16: "s", u32: "L", i32: "l", u64: "Q", i64: "q", usize: "Q", isize: "q", f32: "F", f64: "D" }.freeze

    # Reinterprets the bytes of a number, or of an array of them.
    def transmute(x, from, count, to, times)
      items = count ? x.to_a : [x]
      bytes = items.map { |i| i.is_a?(F32) ? i.to_f : i }.pack("#{PACK.fetch(from)}*")
      out = bytes.unpack("#{PACK.fetch(to)}*")
      out.map!(&:f32) if to == :f32
      times ? out : out[0]
    end

    # A function from C's maths library, or what the block says if there is no way to call it.
    def libm(name, *args)
      f = (@libm ||= {}).fetch(name) { @libm[name] = find_libm(name, args.size) }
      f ? f.call(*args) : yield
    end

    def find_libm(name, arity)
      type = name.end_with?("f") ? :f32 : :f64
      ffi(name.to_s, [type] * arity, type)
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

    # extern "C": the real thing, through Fiddle.
    def ffi(name, args, ret)
      load_fiddle
      (@ffi ||= {})[name] ||= Fiddle::Function.new(Fiddle.dlopen(nil)[name], args.map { |a| ffi_type(a) }, ffi_type(ret))
    end

    def ffi_type(t)
      return Fiddle::TYPE_VOID if t == :void
      return Fiddle::TYPE_FLOAT if t == :f32
      return Fiddle::TYPE_DOUBLE if t == :f64
      base = { i8: Fiddle::TYPE_CHAR, i16: Fiddle::TYPE_SHORT, i32: Fiddle::TYPE_INT, i64: Fiddle::TYPE_LONG_LONG, isize: Fiddle::TYPE_LONG_LONG }
      base[t] || (base[t.to_s.sub("usize", "isize").sub("u", "i").to_sym]&.-@) || Fiddle::TYPE_VOIDP
    end

    # ---- async ----

    def await(f)
      cx = Fiber[:rust_cx]
      loop do
        r = f.is_a?(Cellular) ? f.v.poll(f, cx) : f.poll(cx)
        if r.is_a?(Poll::Ready)
          x = r.move_out(0)
          drop(f)
          return x
        end
        cx = Fiber[:rust_cx] = Fiber.yield(:pending)
      end
    end

    LOCALS = {}.compare_by_identity

    def with_local(init)
      store = (::Thread.current[:rust_locals] ||= {}.compare_by_identity)
      yield(store[init] ||= init.deep_dup)
    end

    def exit(code)
      $stdout.flush
      exit!(code)
    end

    def option_to_i(o) = o.some? ? o.unwrap.discr : nil
    # Equality for types with floats in them, where identity is not enough.
    def eq(a, b)
      a = a.to_a if a.is_a?(Slice)
      b = b.to_a if b.is_a?(Slice)
      return a.size == b.size && a.each_with_index.all? { |x, i| eq(x, b[i]) } if a.is_a?(Array)
      return a.size == b.size && a.all? { |k, v| b.key?(k) && eq(v, b[k]) } if a.is_a?(Hash)
      return a == b unless a.is_a?(Value) && a.method(:==).owner == Value
      a.discr_key == b.discr_key && eq(a.deconstruct, b.deconstruct)
    end

    def cmp(a, b) = Ordering.of(a <=> b)
    def partial_cmp(a, b) = (c = a <=> b) ? Some[Ordering.of(c)] : None
    def max(a, b) = (a <=> b) > 0 ? a : b
    def min(a, b) = (a <=> b) > 0 ? b : a
    def deref(x) = x.is_a?(Cellular) ? x.v : x
    def assign(r, x) = r.is_a?(Cellular) ? r.v = x : r.replace(x)
    def then_some(cond, x) = cond ? Some[x] : None
    def ok_or(ok, e) = ok ? Ok[nil] : Err[e]
    def ok_or_else(ok) = ok ? Ok[nil] : Err[yield]
    def then(cond) = cond ? Some[yield] : None
    def holds?(ordering, op) = ordering.some? && ordering.unwrap.discr.public_send(op, 0)
    def ordered?(a, op, b) = (c = a <=> b) ? c.public_send(op, 0) : false
    def max_by(a, b) = yield(a, b).discr > 0 ? a : b
    def min_by(a, b) = yield(a, b).discr > 0 ? b : a
    def max_by_key(a, b) = (yield(a) <=> yield(b)) > 0 ? a : b
    def min_by_key(a, b) = (yield(a) <=> yield(b)) > 0 ? b : a
    def to_array(x, n, slice: true) = x.size == n ? Ok[x.to_a] : Err[slice ? TryFromSliceError[nil] : x]
    def discriminant(x) = x.class.root ? [x.class.root, x.discr] : x
    def repeat(x, n) = n == 0 ? (drop(x); []) : [x, *Array.new(n - 1) { x.deep_dup }]
    def array_from(n) = Array.new(n) { |i| yield(i) }
    def to_vec(x) = x.is_a?(Cow) ? to_vec(x.v) : (x.is_a?(::String) ? x.bytes : x.iter.to_a)

    def within?(range, x)
      if range.is_a?(Tuple)
        lo, hi = range
        return false if !lo.equal?(Bound::Unbounded) && (x <=> lo.v) < (lo.is_a?(Bound::Excluded) ? 1 : 0)
        return hi.equal?(Bound::Unbounded) || (x <=> hi.v) < (hi.is_a?(Bound::Included) ? 1 : 0)
      end
      return false if range.begin && (x <=> range.begin) < 0
      return true if range.end.nil?
      c = x <=> range.end
      c < 0 || (c == 0 && !range.exclude_end?)
    end

    def replace(r, x)
      return r.swap(x) if r.is_a?(Cellular)
      old = r.dup
      r.replace(x)
      old
    end

    def swap(a, b)
      old = a.is_a?(Cellular) ? a.v : a.dup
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

    def with(base, changes) = base.deep_dup.tap { |b| changes.each { |k, v| b.instance_variable_set(:"@#{k}", v) } }
    def div(a, b) = a.is_a?(::Integer) ? a.tdiv(b) : a / b

    def iter(x)
      return x if x.is_a?(Iter)
      return x.v.is_a?(Struct) ? iter(x.v) : iter_cell(x) if x.is_a?(Cellular)
      if x.is_a?(Value) && x.respond_to?(:next)
        cell = x.is_a?(Enum) ? Cell.new(x) : nil
        return iter_cell(cell) if cell
        back = x.respond_to?(:next_back) ? -> { x.next_back.unwrap_or(Iter::DONE) } : nil
        return Iter.new(back: back) { x.next.unwrap_or(Iter::DONE) }
      end
      x.iter
    end

    def iter_cell(cell) = Iter.new { cell.v.next(cell).unwrap_or(Iter::DONE) }

    # ---- integers ----

    def overflowing(n, type) = Tuple[n.public_send(:"as_#{type}"), !INT_RANGES[type].cover?(n)]
    def checked_shl(a, n, type) = n < a.bits_of(type) ? Some[(a << n).public_send(:"as_#{type}")] : None
    def from_bytes(b, type) = b.each_with_index.sum { |x, i| x << (8 * i) }.public_send(:"as_#{type}")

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
    def saturate(n, type) = n.clamp(INT_RANGES[type])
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
      return int_error(IntErrorKind::Empty) if s.empty?
      raise Panic, "from_ascii_radix: radix must lie in the range `[2, 36]`" unless radix.between?(2, 36)
      digits = [*"0".."9", *"a".."z"].first(radix).join
      sign = type.start_with?("i") ? "[+-]?" : "\\+?"
      return int_error(IntErrorKind::InvalidDigit) unless s.match?(/\A#{sign}[#{digits}]+\z/i)
      n = s.to_i(radix)
      return int_error(IntErrorKind::PosOverflow) if n > INT_RANGES[type].end
      return int_error(IntErrorKind::NegOverflow) if n < INT_RANGES[type].begin
      Ok[n]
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
      when Float then float(x, false)
      when true, false then x.to_s
      else +x.to_s
      end
    end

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
      return float_exp(x, nil, "e") if debug && size != 0 && (size < 1e-4 || size >= 1e16)
      digits, point = digits_of(x)
      sign = x.negative_sign? ? "-" : ""
      return "#{sign}0.#{"0" * -point}#{digits}" if point <= 0
      return "#{sign}#{digits}#{"0" * (point - digits.size)}#{".0" if debug}" if point >= digits.size
      "#{sign}#{digits[0, point]}.#{digits[point..]}"
    end

    # `opts` carries `{:#?}` and `{:.2?}` down to the leaves.
    def debug(x, opts = nil)
      case x
      when nil then "()"
      when Float, F32
        s = opts && opts[:prec] ? float_fixed(x, opts[:prec]) : float(x, true)
        opts ? pad_num(s, "", opts) : s
      when ::String then pad_to("\"#{x.each_char.map { |c| c == "'" ? c : escape(c) }.join}\"", opts, "<")
      when Symbol then pad_to("'#{x == :"\"" ? "\"" : escape(x.name)}'", opts, "<")
      when Tuple
        items = x.map { |v| debug(v, opts) }
        items.size == 1 && !(opts && opts[:pretty]) ? "(#{items[0]},)" : debug_group("(", items, ")", opts)
      when Array, Slice, BinaryHeap then debug_group("[", x.to_a.map { |v| debug(v, opts) }, "]", opts)
      when Hash, BTreeMap
        debug_group("{", x.to_a.map { |k, v| "#{debug(k, opts)}: #{debug(v, opts)}" }, "}", opts)
      when Set, BTreeSet then debug_group("{", x.to_a.map { |v| debug(v, opts) }, "}", opts)
      when Range then "#{debug(x.begin)}#{x.exclude_end? || x.end.nil? ? ".." : "..="}#{debug(x.end) unless x.end.nil?}"
      when ::Integer
        return x.to_s unless opts
        hex = opts[:hex] && x.to_s(16)
        hex = hex.upcase if opts[:hex] == "X"
        pad_num(hex || x.to_s, hex && opts[:alt] ? "0x" : "", opts)
      when true, false then x.to_s
      else x.respond_to?(:debug) ? x.debug(opts) : x.to_s
      end
    end


    # The bytes of what {u8,[u8]}::escape_ascii prints.
    def escape_ascii(bytes)
      Iter.of(bytes.flat_map { |b| (ESCAPES[b] || (b.between?(32, 126) ? b.chr : format("\\x%02x", b))).bytes })
    end
    ESCAPES = { 9 => "\\t", 10 => "\\n", 13 => "\\r", 34 => "\\\"", 39 => "\\'", 92 => "\\\\" }.freeze

    def escape(c)
      case c
      when "\n" then "\\n"
      when "\t" then "\\t"
      when "\r" then "\\r"
      when "\0" then "\\0"
      when "\\" then "\\\\"
      when "\"" then "\\\""
      when "'" then "\\'"
      else c.match?(/[[:cntrl:]]/) ? "\\u{#{c.ord.to_s(16)}}" : c
      end
    end

    def debug_group(open, items, close, opts)
      return "#{open}#{close}" if items.empty?
      return "#{open}\n#{items.map { |i| "    #{i.gsub("\n", "\n    ")},\n" }.join}#{close}" if opts && opts[:pretty]
      pad = open.end_with?(" {") ? " " : ""
      "#{open}#{pad}#{items.join(", ")}#{pad}#{close}"
    end

    SPEC = /\A(?:(.)?([<^>]))?(?:(\+)|(-))?(#)?(0)?(\d+|\$)?(?:\.(\d+|\$))?([xXbeEop]|[xX]?\?)?\z/m
    PREFIX = { "x" => "0x", "X" => "0x", "b" => "0b", "o" => "0o" }.freeze

    def fmt(x, spec, *args)
      m = SPEC.match(spec) or raise(Panic, "unsupported format spec {:#{spec}}")
      fill, align, plus, minus, alt, zero, width, prec, type = m.captures
      width = width == "$" ? args.shift : width&.to_i
      prec = prec == "$" ? args.shift : prec&.to_i
      x = x.v while x.is_a?(Rc) || x.is_a?(Guard)
      num = x.is_a?(Numeric) || x.is_a?(F32)
      hex = type&.size == 2 ? type[0] : nil
      type = "?" if hex
      opts = { width: width, prec: prec, pretty: alt && type == "?", fill: fill, align: align, zero: zero, plus: plus, minus: minus, hex: hex, alt: alt }
      if x.is_a?(Value) || x.is_a?(Dyn)
        # `write!` in a user's Display ignores the width, exactly as it does in Rust.
        return debug(x, opts) if type == "?"
        opts[:pretty] = alt
        x = x.v if x.is_a?(Dyn) && !x.v.is_a?(Value)
        if x.is_a?(Value)
          f = Formatter.new(opts)
          x.public_send({ "x" => :fmt_x, "X" => :fmt_X }[type] || :fmt, f)
          return f.out
        end
        num = x.is_a?(Numeric)
      end
      return debug(x, opts) if type == "?"
      s = case type
          when "x" then x.to_s(16)
          when "X" then x.to_s(16).upcase
          when "b" then x.to_s(2)
          when "o" then x.to_s(8)
          when "p" then "0x#{x.__id__.to_s(16)}"
          when "e", "E" then x.is_a?(::Integer) ? int_exp(x, prec, type) : float_exp(x, prec, type)
          else
            if num && !x.is_a?(::Integer) then prec ? float_fixed(x, prec) : display(x)
            elsif prec && !num then display(x)[0, prec]
            else display(x)
            end
          end
      prefix = alt && PREFIX[type] || ""
      num ? pad_num(s, prefix, opts) : pad_to(prefix + s, opts, "<")
    end

    def pad_num(s, prefix, opts)
      s = "+#{s}" if opts[:plus] && !s.start_with?("-") && s != "NaN"
      sign = s[/\A[+-]/] || ""
      body = s.delete_prefix(sign)
      return "#{sign}#{prefix}#{body.rjust(opts[:width] - sign.size - prefix.size, "0")}" if opts[:zero] && opts[:width]
      pad_to("#{sign}#{prefix}#{body}", opts, ">")
    end

    def pad_to(s, opts, default)
      width = opts && opts[:width]
      return s unless width
      fill = opts[:fill] || " "
      case opts[:align] || default
      when "<" then s.ljust(width, fill)
      when ">" then s.rjust(width, fill)
      else
        left = [(width - s.size) / 2, 0].max
        (fill * left + s).ljust(width, fill)
      end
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

    def assert(ok)
      raise Panic, block_given? ? yield : "assertion failed" unless ok
    end

    def assert_eq(a, b)
      return if eq(a, b)
      raise Panic, "assertion `left == right` failed#{": #{yield}" if block_given?}\n  left: #{debug(a)}\n right: #{debug(b)}"
    end

    def assert_ne(a, b)
      return if a != b
      raise Panic, "assertion `left != right` failed#{": #{yield}" if block_given?}\n  left: #{debug(a)}\n right: #{debug(b)}"
    end
  end
end

Some = Rust::Option::Some
None = Rust::Option::None
Ok = Rust::Result::Ok
Err = Rust::Result::Err

# ---- core extensions: Ruby lets us, so we do ----

class Object
  def deep_dup = self
end

class Integer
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
  def pow_in(n, type) = big_pow(n).public_send(type)
  def wrapping_pow(n, type) = pow(n, 1 << bits_of(type)).public_send(:"as_#{type}")
  def unbounded_shl(n, type) = n < bits_of(type) ? (self << n).public_send(:"as_#{type}") : 0
  def isqrt = self < 0 ? raise(Rust::Panic, "argument of integer square root cannot be negative") : ::Integer.sqrt(self)
  def isolate_lowest_one(type) = (self & -self).public_send(:"as_#{type}")
  def isolate_highest_one(type) = self < 0 ? Rust::INT_RANGES[type].begin : (self == 0 ? 0 : 1 << (bit_length - 1))
  def is_multiple_of(o) = o == 0 ? self == 0 : self % o == 0

  # How often `base` goes into self: the logarithm, rounded down.
  def ilog(base)
    raise Rust::Panic, "argument of integer logarithm must be positive" if self <= 0
    raise Rust::Panic, "base of integer logarithm must be at least 2" if base < 2
    digits(base).size - 1
  end

  def ascii_sym = self < 128 ? chr.to_sym : :"\u{FFFD}"
  def ascii_up = between?(97, 122) ? self - 32 : self
  def ascii_down = between?(65, 90) ? self + 32 : self
  def next_power_of_two = self <= 1 ? 1 : 1 << (self - 1).bit_length
  def div_ceil(o) = -(-self / o)
  def to_bytes(type) = Array.new(bits_of(type) / 8) { |i| (self >> (8 * i)) & 0xff }
  def swap_bytes(type) = Rust.from_bytes(to_bytes(type).reverse, type)
  def reverse_bits(type) = (self & ((1 << bits_of(type)) - 1)).to_s(2).rjust(bits_of(type), "0").reverse.to_i(2).public_send(:"as_#{type}")
  def count_zeros(type) = bits_of(type) - count_ones(type)
  def div_euclid(other) = (self - self % other.abs) / other
  def bits_of(type) = (Rust::INT_RANGES[type].end - Rust::INT_RANGES[type].begin).bit_length
  def count_ones(type) = (self & ((1 << bits_of(type)) - 1)).to_s(2).count("1")
  def leading_zeros(type) = bits_of(type) - (self & ((1 << bits_of(type)) - 1)).bit_length
  def trailing_zeros(type) = self == 0 ? bits_of(type) : (self & -self).bit_length - 1

  def rotate_left(n, type)
    bits = bits_of(type)
    x = self & ((1 << bits) - 1)
    n %= bits
    ((x << n) | (x >> (bits - n))).public_send(:"as_#{type}")
  end
end

class Float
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
  def powf(n) = (r = self**n).is_a?(Complex) ? NAN : r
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
  def ord = name.ord
  def alphabetic? = name.match?(/\A[[:alpha:]]\z/)
  def numeric? = name.match?(/\A\p{N}\z/)
  def alphanumeric? = name.match?(/\A[[:alpha:]\p{N}]\z/)
  def whitespace? = name.match?(/\A[[:space:]]\z/)
  def uppercase? = name.match?(/\A[[:upper:]]\z/)
  def lowercase? = name.match?(/\A[[:lower:]]\z/)
  def control? = name.match?(/\A[[:cntrl:]]\z/)
  def ascii_whitespace? = name.match?(/\A[ \t\n\f\r]\z/)
  def ascii_digit? = name.match?(/\A[0-9]\z/)
  def ascii_hexdigit? = name.match?(/\A[0-9a-fA-F]\z/)
  def ascii_alphabetic? = name.match?(/\A[a-zA-Z]\z/)
  def ascii_alphanumeric? = name.match?(/\A[a-zA-Z0-9]\z/)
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
    raise Rust::Panic, "encode_#{what.downcase.delete("-")}: need #{units.size} units to encode U+#{ord.to_s(16)}, but the buffer has just #{buf.size}" if units.size > buf.size
    units.each_with_index { |u, i| buf[i] = u }
    Rust::Slice.new(buf, 0, units.size)
  end
end

class Range
  def iter
    lo, hi = self.begin, self.end
    return Rust::Iter.of(to_a) if lo.is_a?(Symbol)
    Rust::Iter.count_up(lo, hi && (exclude_end? ? hi : hi + 1))
  end

  def contain?(x) = Rust.within?(self, x)
  def void? = !self.end.nil? && (exclude_end? ? self.begin >= self.end : self.begin > self.end)
  def deep_dup = self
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
end

class Array
  include Comparable
  def deep_dup = map(&:deep_dup)
  def iter = Rust::Iter.of(self)
  def iter_mut = iter
  def iter_mut_ref = (0...size).iter.map { |i| ref_at(i) }
  def ref_at(i) = Rust::IndexRef.new(self, i)
  def get(i) = i < size ? Some[self[i]] : None
  alias get_mut get
  def get_mut_ref(i) = i < size ? Some[ref_at(i)] : None
  def first_opt = empty? ? None : Some[self[0]]
  def last_opt = empty? ? None : Some[self[-1]]
  alias first_mut first_opt
  alias last_mut last_opt
  def join_slices(sep) = each_with_index.flat_map { |x, i| i == 0 ? x : [*(sep.is_a?(Array) ? sep : [sep]), *x] }
  def first_mut_ref = get_mut_ref(0)
  def last_mut_ref = empty? ? None : Some[ref_at(size - 1)]
  def pop_opt = empty? ? None : Some[pop]
  def shift_opt = empty? ? None : Some[shift]
  def oob!(i) = raise(Rust::Panic, "index out of bounds: the len is #{size} but the index is #{i}")
  def set(i, x) = i < size ? self[i] = x : oob!(i)
  def insert_at(i, x) = i <= size ? insert(i, x) : oob!(i)
  def remove_at(i) = i < size ? delete_at(i) : oob!(i)
  def truncate(n) = n < size ? slice!(n..) : nil
  def dedup = replace(chunk_while { |a, b| a == b }.map(&:first))
  def retain(&) = select!(&)
  def split_off(i) = slice!(i..)
  def split_at(i) = Tuple[slice_at(0...i), slice_at(i..)]
  def split_at_mut(i) = Tuple[slice_mut(0...i), slice_mut(i..)]
  def split_first = empty? ? None : Some[Tuple[self[0], self[1..]]]
  def split_last = empty? ? None : Some[Tuple[self[-1], self[0...-1]]]
  def windows(n) = Rust::Iter.of(each_cons(n).to_a)
  def chunks_exact(n) = Rust::Iter.of(each_slice(n).select { |c| c.size == n })
  def chunks_exact_mut(n) = Rust::Iter.of(chunks_mut(n).to_a.select { |c| c.size == n })
  def chunks_mut(n) = Rust::Iter.of((0...size).step(n).map { |i| slice_mut(i...[i + n, size].min) })
  def move_out(i) = self[i].tap { self[i] = nil }
  def remove_opt(i) = i < size ? Some[delete_at(i)] : None
  def rotate_by!(n) = replace(rotate(n))
  def as_ptr = ref_at(0)
  alias as_mut_ptr as_ptr
  def is_sorted = each_cons(2).all? { |a, b| (c = a <=> b) && c <= 0 } && none? { |x| x.is_a?(Float) && x.nan? && size > 1 }
  def sorted_by? = each_cons(2).all? { |a, b| yield(a, b) }
  def sorted_by_key? = each_cons(2).all? { |a, b| (yield(a) <=> yield(b)) <= 0 }

  def get_slice(range, writable)
    lo = range.begin || 0
    hi = range.end.nil? ? size : (range.exclude_end? ? range.end : range.end + 1)
    return None if lo > hi || hi > size
    Some[writable ? slice_mut(lo...hi) : self[lo...hi]]
  end

  def split_first_mut = empty? ? None : Some[Tuple[self[0], slice_mut(1..)]]
  def split_last_mut = empty? ? None : Some[Tuple[self[-1], slice_mut(0...size - 1)]]
  def split_first_mut_ref = empty? ? None : Some[Tuple[ref_at(0), slice_mut(1..)]]
  def split_last_mut_ref = empty? ? None : Some[Tuple[ref_at(size - 1), slice_mut(0...size - 1)]]
  def back_ranges(n) = size.step(1, -n).map { |hi| [hi - n, 0].max...hi }
  def rchunks(n) = Rust::Iter.of(back_ranges(n).map { |r| self[r] })
  def rchunks_mut(n) = Rust::Iter.of(back_ranges(n).map { |r| slice_mut(r) })
  def chunk_by(&f) = Rust::Iter.of(empty? ? [] : chunk_while(&f).to_a)
  def spans(parts, gap = 0) = parts.reduce([[], 0]) { |(out, at), p| [out << (at...at + p.size), at + p.size + gap] }[0].map { |r| slice_mut(r) }
  def chunk_by_mut(&f) = Rust::Iter.of(spans(chunk_by(&f).to_a))
  def split_mut_by(&f) = Rust::Iter.of(spans(split_slice(&f).to_a, 1))
  def split_at_checked(i) = i <= size ? Some[split_at(i)] : None
  def rsplit_slice(&f) = split_slice(&f).rev

  def splitn_slice(n)
    out = [[]]
    each { |x| out.size < n && yield(x) ? out << [] : out[-1] << x }
    Rust::Iter.of(out)
  end

  def strip_front(p) = first(p.size) == p.to_a ? Some[self[p.size..]] : None
  def strip_back(p) = last(p.size) == p.to_a ? Some[self[0, size - p.size]] : None
  def fill_by = map! { yield }
  def copy_within(range, to) = slice_at(range).each_with_index { |x, i| set(to + i, x) }
  def swap_with_slice(o) = (mine = to_a.dup; replace(o.to_a.dup); o.replace(mine))
  def resize_by(n) = n < size ? truncate(n) : (push(yield) while size < n)
  def pop_if = !empty? && yield(self[-1]) ? pop_opt : None
  def pop_if_ref = !empty? && yield(ref_at(size - 1)) ? pop_opt : None
  def retain_mut(&) = select!(&)
  def retain_mut_ref = replace((0...size).select { |i| yield(ref_at(i)) }.map { |i| self[i] })
  def swap_remove_front(i) = i < size ? (swap(0, i); shift_opt) : None
  def swap_remove_back(i) = i < size ? (swap(size - 1, i); pop_opt) : None

  def dedup_by
    kept = []
    each { |x| kept << x if kept.empty? || !yield(x, kept[-1]) }
    replace(kept)
  end

  def dedup_by_ref = dedup_by { |a, b| yield(Rust::Cell.new(a), Rust::Cell.new(b)) }
  def dedup_by_key = dedup_by { |a, b| yield(a) == yield(b) }
  def dedup_by_key_ref = dedup_by { |a, b| yield(Rust::Cell.new(a)) == yield(Rust::Cell.new(b)) }

  def splice_at(range, items)
    lo, hi = bounds(range)
    gone = self[lo...hi]
    self[lo...hi] = items.to_a
    Rust::Iter.of(gone)
  end

  def extract_if_ref(range, &f) = extract_if(range) { |x| f.(Rust::Cell.new(x)) }

  def extract_if(range)
    lo, hi = bounds(range)
    gone, kept = self[lo...hi].partition { |x| yield(x) }
    self[lo...hi] = kept
    Rust::Iter.of(gone)
  end

  def write_fmt(s) = (concat(s.bytes); Ok[nil])
  def write_all(b) = (concat(b); Ok[nil])
  def partition_point = bsearch_index { |x| !yield(x) } || size

  def split_slice(inclusive = false)
    out = [[]]
    each do |x|
      hit = yield(x)
      out[-1] << x if !hit || inclusive
      out << [] if hit
    end
    out.pop if inclusive && out[-1].empty?
    Rust::Iter.of(out)
  end


  def copy_from_slice(other)
    raise Rust::Panic, "copy_from_slice: source slice length (#{other.size}) does not match destination slice length (#{size})" if other.size != size
    replace(other.to_a)
  end

  def binary_search_by
    i = bsearch_index { |y| yield(y).discr >= 0 } || size
    i < size && yield(self[i]).discr == 0 ? Ok[i] : Err[i]
  end

  def binary_search_by_key(k) = binary_search_by { |x| Rust.cmp(yield(x), k) }

  def slice_mut(range)
    lo, hi = bounds(range)
    Rust::Slice.new(self, lo, hi - lo)
  end

  def fill_with(x) = map! { x.deep_dup }
  def resize(n, x) = n < size ? truncate(n) : (push(x.deep_dup) while size < n)

  def swap(i, j)
    oob!(i) if i >= size
    oob!(j) if j >= size
    self[i], self[j] = self[j], self[i]
  end

  def swap_remove(i)
    swap(i, size - 1)
    pop
  end

  def append_all(other)
    concat(other)
    other.clear
  end

  def drain(range)
    lo, hi = bounds(range)
    Rust::Iter.of(slice!(lo...hi))
  end

  def bounds(range)
    lo, hi = range.begin, range.end.nil? ? size : (range.exclude_end? ? range.end : range.end + 1)
    raise Rust::Panic, "slice index starts at #{lo} but ends at #{hi}" if lo > hi
    raise Rust::Panic, "range end index #{hi} out of range for slice of length #{size}" if hi > size
    [lo, hi]
  end

  def slice_at(range)
    lo, hi = bounds(range)
    self[lo...hi]
  end

  # Rust's sorts are stable; Ruby's is not.
  def stable_sort!
    return sort! if all?(Integer) || all?(String)
    i = -1
    replace(map { |x| [x, i += 1] }.sort { |a, b| (c = a[0] <=> b[0]) == 0 ? a[1] <=> b[1] : c }.map!(&:first))
  end

  def stable_sort_by!
    i = -1
    replace(map { |x| [x, i += 1] }.sort { |a, b| (c = yield(a[0], b[0]).discr) == 0 ? a[1] <=> b[1] : c }.map!(&:first))
  end

  def stable_sort_by_key!
    i = -1
    replace(map { |x| [yield(x), i += 1, x] }.sort { |a, b| (c = a[0] <=> b[0]) == 0 ? a[1] <=> b[1] : c }.map!(&:last))
  end

  def binary_search(x)
    i = bsearch_index { |y| (y <=> x) >= 0 } || size
    i < size && self[i] == x ? Ok[i] : Err[i]
  end
end

module Rust
  # `&mut v[a..b]`: a window onto someone else's array. Reads copy, writes go through.
  class Slice
    include Comparable
    attr_reader :size

    def initialize(base, at, size) = (@base, @at, @size = base, at, size)
    def to_a = @base.slice_at(@at...@at + @size)
    def to_ary = to_a
    def deconstruct = to_a
    def oob!(i) = raise(Panic, "index out of bounds: the len is #{@size} but the index is #{i}")
    def [](i) = i.is_a?(::Integer) ? @base[@at + i] : to_a[i]
    def []=(i, x)
      @base[@at + i] = x
    end
    def fetch(i) = i < @size ? @base[@at + i] : oob!(i)
    def set(i, x) = i < @size ? self[i] = x : oob!(i)
    def ref_at(i) = @base.ref_at(@at + i)
    def slice_mut(range) = to_a.bounds(range).then { |lo, hi| Slice.new(@base, @at + lo, hi - lo) }
    def replace(items) = (items.to_a.each_with_index { |x, i| self[i] = x }; self)
    def iter_mut_ref = (0...@size).iter.map { |i| ref_at(i) }
    def get_mut_ref(i) = i < @size ? Some[ref_at(i)] : None
    def first_mut_ref = get_mut_ref(0)
    def last_mut_ref = @size == 0 ? None : Some[ref_at(@size - 1)]
    def split_at_mut(i) = Tuple[slice_mut(0...i), slice_mut(i..)]
    def split_first_mut_ref = @size == 0 ? None : Some[Tuple[ref_at(0), slice_mut(1..)]]
    def split_last_mut_ref = @size == 0 ? None : Some[Tuple[ref_at(@size - 1), slice_mut(0...@size - 1)]]
    def split_first_mut = @size == 0 ? None : Some[Tuple[self[0], slice_mut(1..)]]
    def split_last_mut = @size == 0 ? None : Some[Tuple[self[@size - 1], slice_mut(0...@size - 1)]]
    def rchunks_mut(n) = Iter.of(to_a.back_ranges(n).map { |r| slice_mut(r) })
    def chunk_by_mut(&f) = Iter.of(to_a.chunk_by(&f).to_a.reduce([[], 0]) { |(o, i), c| [o << slice_mut(i...i + c.size), i + c.size] }[0])
    def swap_with_slice(o) = (mine = to_a.dup; replace(o.to_a.dup); o.replace(mine))
    def get_slice(range, writable) = to_a.get_slice(range, false).map { |x| writable ? slice_mut(range) : x }
    def chunks_exact_mut(n) = Iter.of(chunks_mut(n).to_a.select { |c| c.size == n })
    def chunks_mut(n) = Iter.of((0...@size).step(n).map { |i| slice_mut(i...[i + n, @size].min) })
    def swap(i, j) = (oob!(i) if i >= @size; oob!(j) if j >= @size; @base.swap(@at + i, @at + j))
    def dup = to_a.dup
    def deep_dup = to_a.deep_dup
    def ==(other) = to_a == other.to_a
    def <=>(other) = to_a <=> other.to_a
    def each(&) = to_a.each(&)

    # In-place algorithms run on a copy, which is then written back.
    %i[stable_sort! stable_sort_by! stable_sort_by_key! reverse! fill_with fill_by rotate_by! copy_from_slice copy_within].each do |m|
      define_method(m) { |*args, &f| replace(to_a.tap { |a| a.public_send(m, *args, &f) }) && nil }
    end

    def respond_to_missing?(m, _ = false) = Array.method_defined?(m)
    def method_missing(m, ...) = Array.method_defined?(m) ? to_a.public_send(m, ...) : super
  end
end

class Hash
  def deep_dup = to_h { |k, v| [k.deep_dup, v.deep_dup] }
  def iter = Rust::Iter.of(map { |k, v| Tuple[k, v] })
  def iter_mut = iter
  def remove_entry(k) = get_key_value(k).map { |e| delete(k); e }
  def get_key_value(k) = (e = assoc(k)) ? Some[Tuple[*e]] : None
  def ref_at(k) = Rust::IndexRef.new(self, k)
  def drain_all = iter.tap { clear }
  def extract_if = select { |k, v| yield(k, v) }.each_key { |k| delete(k) }.iter
  def extract_if_ref = keys.select { |k| yield(k, ref_at(k)) }.map { |k| remove_entry(k).unwrap }.iter
  def iter_mut_ref = Rust::Iter.of(keys.map { |k| Tuple[k, Rust::IndexRef.new(self, k)] })
  def values_mut = Rust::Iter.of(values)
  def values_mut_ref = Rust::Iter.of(keys.map { |k| Rust::IndexRef.new(self, k) })
  def get(k) = key?(k) ? Some[self[k]] : None
  alias get_mut get
  def get_mut_ref(k) = key?(k) ? Some[Rust::IndexRef.new(self, k)] : None
  def remove(k) = key?(k) ? Some[delete(k)] : None
  def entry(k) = Rust::Entry.new(self, k)
  def retain(&) = select!(&)
  def retain_ref = keys.each { |k| delete(k) unless yield(k, Rust::IndexRef.new(self, k)) }

  def insert(k, v)
    old = get(k)
    self[k] = v
    old
  end
end

class Set
  def deep_dup = map(&:deep_dup).to_set
  def iter = Rust::Iter.of(to_a)
  def insert(x) = !add?(x).nil?
  def remove(x) = !delete?(x).nil?
  def get(x) = include?(x) ? Some[find { |y| y == x }] : None
  def extract_if = Rust::Iter.of(select { |x| yield(x) }.each { |x| delete(x) }.to_a)
  def take_item(x) = get(x).map { |y| delete(y); y }
  def drain_all = iter.tap { clear }

  def replace_item(x)
    old = take_item(x)
    add(x)
    old
  end
end

class String
  def deep_dup = dup
  def chars_iter = Rust::Iter.of(chars.map!(&:to_sym))
  def trim = +gsub(/\A[[:space:]]+|[[:space:]]+\z/, "")
  def trim_start = +sub(/\A[[:space:]]+/, "")
  def trim_end = +sub(/[[:space:]]+\z/, "")
  def write_fmt(s) = (self << s; Ok[nil])
  def rmatch_indices(p)
    out = []
    edge = bytesize
    while edge >= 0 && (i = byteslice(0, edge).byterindex(p.is_a?(String) ? p : pattern(p)))
      hit = p.is_a?(String) ? p : byteslice(i..)[/\A(?:#{pattern(p).source})/]
      out << Tuple[i, hit]
      edge = hit.empty? ? i - 1 : i
    end
    Rust::Iter.of(out)
  end

  def words = split(/[[:space:]]+/).tap { |w| w.shift if w[0] == "" }
  # Greek final sigma is the one lowercase rule that depends on the neighbours.
  def lower = downcase.gsub(/(?<=\p{L})σ(?!\p{L})/, "ς")
  def utf16 = encode("UTF-16LE").unpack("S<*")
  def split_at_checked(i) = is_char_boundary(i) ? Some[split_at(i)] : None
  def floor_char_boundary(i) = i >= bytesize ? bytesize : i.downto(0).find { |k| is_char_boundary(k) }
  def ceil_char_boundary(i) = i >= bytesize ? bytesize : i.upto(bytesize).find { |k| is_char_boundary(k) }
  def split_off_bytes(i) = byte_slice(i..).tap { replace(byteslice(0, i)) }
  def iter_escaped(how) = Rust::Iter.of(escaped(how).chars.map!(&:to_sym))

  def replace_bytes(range, to)
    cut = byte_slice(range)
    lo = range.begin || 0
    replace(byteslice(0, lo) + to + byteslice((lo + cut.bytesize)..))
  end

  def escaped(how)
    each_char.map do |c|
      next "\\u{#{c.ord.to_s(16)}}" if how == :unicode
      next "\\#{c}" if c == "'" || c == "\""
      e = Rust.escape(c)
      how == :default && !c.match?(/[ -~]/) && e == c || c == "\0" && how == :default ? "\\u{#{c.ord.to_s(16)}}" : e
    end.join
  end

  def pop_char = empty? ? None : Some[slice!(-1).to_sym]
  def insert_byte(i, s) = replace(byteslice(0, i) + s + byteslice(i..))

  def char_indices
    at = 0
    Rust::Iter.of(chars.map { |c| Tuple[at, c.to_sym].tap { at += c.bytesize } })
  end

  def remove_char(i)
    c = byteslice(i..)[0]
    replace(byteslice(0, i) + byteslice((i + c.bytesize)..))
    c.to_sym
  end

  def truncate(n) = n < bytesize ? replace(byteslice(0, n)) : nil

  def byte_slice(range)
    lo, hi = range.begin, range.end.nil? ? bytesize : (range.exclude_end? ? range.end : range.end + 1)
    raise Rust::Panic, "range #{lo}..#{hi} out of bounds of `#{self}`" if lo > hi || hi > bytesize
    s = byteslice(lo...hi)
    s.valid_encoding? ? s : raise(Rust::Panic, "byte index is not a char boundary in `#{self}`")
  end

  def get_range(range)
    Some[byte_slice(range)]
  rescue Rust::Panic
    None
  end

  # Patterns: a string, a char, a list of chars, or a closure on chars.
  def pattern(p)
    case p
    when String then Regexp.new(Regexp.escape(p))
    when Symbol then Regexp.new(Regexp.escape(p.name))
    when Array, Rust::Slice then Regexp.union(p.to_a.map(&:to_s))
    else
      hits = chars.uniq.select { |c| p.(c.to_sym) }
      hits.empty? ? /(?!)/ : Regexp.union(hits)
    end
  end

  def split_iter(p, limit = 0)
    return Rust::Iter.of([dup]) if empty?
    return Rust::Iter.of(["", *chars, ""]) if p == ""
    Rust::Iter.of(split(pattern(p), limit > 0 ? limit : -1))
  end

  def split_at(i) = Tuple[byte_slice(0...i), byte_slice(i..)]

  def split_once(p)
    a, sep, b = partition(pattern(p))
    sep.empty? ? None : Some[Tuple[a, b]]
  end

  def rsplit_once(p)
    i = rfind_pat(p)
    return None if i.none?
    i = i.unwrap
    sep = byteslice(i..)[/\A(?:#{pattern(p).source})/]
    Some[Tuple[byteslice(0, i), byteslice((i + sep.bytesize)..)]]
  end

  def rsplit_iter(p, limit = 0)
    out = []
    rest = self
    while (limit == 0 || out.size + 1 < limit) && (hit = rest.rsplit_once(p)).some?
      rest, last = hit.unwrap
      out << last
    end
    Rust::Iter.of(out << rest)
  end

  def split_terminator(p) = Rust::Iter.of(split_iter(p).to_a.tap { |a| a.pop if a.last == "" })
  def split_inclusive(p) = Rust::Iter.of(scan(/(?:(?!#{pattern(p).source}).)*(?:#{pattern(p).source})|(?:(?!#{pattern(p).source}).)+\z/m))
  def matches(p) = Rust::Iter.of(scan(pattern(p)))
  def is_char_boundary(i) = i == bytesize || (i < bytesize && (getbyte(i) & 0xC0) != 0x80)
  def retain_chars = replace(each_char.select { |c| yield(c.to_sym) }.join)

  def match_indices(p)
    out = []
    at = 0
    while (i = byteindex(pattern(p), at))
      hit = byteslice(i..)[/\A(?:#{pattern(p).source})/]
      out << Tuple[i, hit]
      at = i + [hit.bytesize, 1].max
    end
    Rust::Iter.of(out)
  end

  def drain_bytes(range)
    out = byte_slice(range)
    lo = range.begin || 0
    replace(byteslice(0, lo) + byteslice((lo + out.bytesize)..))
    out.chars_iter
  end

  def starts_with(p) = p.is_a?(String) ? start_with?(p) : match?(/\A(?:#{pattern(p).source})/)
  def ends_with(p) = p.is_a?(String) ? end_with?(p) : match?(/(?:#{pattern(p).source})\z/)
  def contains(p) = p.is_a?(String) ? include?(p) : match?(pattern(p))
  def find_pat(p) = (i = byteindex(p.is_a?(String) ? p : pattern(p))) ? Some[i] : None
  def rfind_pat(p) = (i = byterindex(p.is_a?(String) ? p : pattern(p))) ? Some[i] : None
  def replace_pat(p, to, n = nil) = n ? +gsub(pattern(p)) { |m| (n -= 1) >= 0 ? to : m } : +gsub(p.is_a?(String) ? p : pattern(p)) { to }
  def strip_prefix(p) = starts_with(p) ? Some[sub(/\A(?:#{pattern(p).source})/, "")] : None
  def strip_suffix(p) = ends_with(p) ? Some[sub(/(?:#{pattern(p).source})\z/, "")] : None
  def trim_start_matches(p) = +sub(/\A(?:#{pattern(p).source})+/, "")
  def trim_end_matches(p) = +sub(/(?:#{pattern(p).source})+\z/, "")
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
