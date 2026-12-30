# ---- an allocator that is asked ----

module Rust
  # For programs whose global allocator wants to see everything (src/heap.rs): what a panic asks it for, as measured with rustc on a Mac.
  # What asks is in src/std/heap.rs, and comes by way of `told`.
  module Heap
    # What std writes piece by piece: numbers, and the text between them.
    SPLIT = /\A(index out of bounds: |(range (start|end)|slice|insertion|removal|swap_remove|`at` split) index |copy_from_slice: |(start|end) byte index \d+ is out|byte range starts|RefCell already )/

    # A String or a Vec<u8> that something is written into.
    class Grown
      def initialize = @size = @room = 0

      def <<(text)
        @size += text.bytesize
        return self if @size <= @room
        room = [8, 2 * @room, @size].max
        @at = @at ? Heap.change(@at, @room, 1, room) : Heap.ask(room, 1)
        @room = room
        self
      end

      def drop = @at && Heap.change(@at, @room, 1, 0)
    end

    class << self
      def told(ask, change, prints, last) = (@ask, @change, @prints, @last = ask, change, prints, last)
      def ask(size, align) = @ask.(size, align)
      def change(at, size, align, n) = @change.(at, size, align, n)
      def give(size, align) = [ask(size, align), size, align]
      def take(given) = change(*given, 0)

      # What a panic says, if it is not known from the start: then it carries a String, which has grown with every piece.
      def text(args, lead = nil)
        args = Arguments[*(args.pieces[0].is_a?(::String) ? [lead + args.pieces[0], *args.pieces.drop(1)] : [lead, *args.pieces])] if lead
        said = args.as_str
        return said.unwrap.freeze if said.some?
        grown, text = Grown.new, +""
        args.deliver { |s| grown << s; text << s; Rust::FINE }
        text.tap { |t| t.instance_variable_set(:@grown, grown) }
      end

      def odd(msg, x) = text(Arguments[[msg], ": ", [x, "?"]])

      def differ(op, a, b, hint)
        more = hint&.call
        text(Arguments["assertion `left ", [op], " right` failed#{": " if more}", *(more ? [*(more.is_a?(Arguments) ? more.pieces : more)] : []), "\n  left: ", [a, "?"], "\n right: ", [b, "?"]])
      end

      def grown(e)
        text = e.message
        return if text.frozen? || e.is_a?(ZeroDivisionError)
        text.instance_variable_get(:@grown) || begin
          text = Rust.panic_message(e)
          stop(e, "what the message of this panic asks for") unless text.match?(SPLIT)
          text.split(/(\d+)/).reduce(Grown.new, :<<)
        end
      end

      # Whatever ran from here on could find out. (In a test, only that one fails.)
      def stop(e, what)
        no = ::NotImplementedError.new("the program's global allocator would have to see #{what}, and Verneuil does not know that")
        raise no if defined?(Tests)
        $stderr.puts "panicked at #{Rust.place_of(e)}: #{Rust.panic_message(e)}"
        Rust.broken(no)
      end

      # The first panic looks at a variable, and a lock is made for all that print.
      def first(e)
        style = ::ENV["RUST_BACKTRACE"] or return
        stop(e, "a backtrace being made") if style != "0"
        take(give(1, 1)) unless @looked
        @looked = true
      end

      # In a test it goes to a list, behind a lock.
      def caught(before)
        said = $stderr.string.byteslice(before..)
        note = said[/^note: run with .*\n\z/].to_s
        head = said.byteslice(0, said.bytesize - note.bytesize)
        [head.bytesize > 512 ? head.match(/\A(\nthread ')(.*?)(' \()(\d+)(\) panicked at )(.*?)(:)(\d+)(:)(\d+)(:\n)(.*)(\n)\z/m).captures : [head], note].flatten.reduce(Grown.new, :<<)
      end

      # When nobody has caught it, or the test is over.
      def over
        left, @left = @left, nil
        left&.each { |x| x.is_a?(Grown) ? x.drop : take(x) }
      end

      def last = @last&.()
      def prints = @prints.(true)

      def start(e)
        stop(e, "a panic during another one") if PANICS.any? { |c| c === e.cause }
        text = grown(e)
        first(e)
        before = $stderr.string.bytesize if defined?(::StringIO) && $stderr.is_a?(::StringIO)
        lock = give(64, 8) if before
        @lock ||= give(64, 8)
        yield
        said = caught(before) if before
        box = give(text ? 24 : 16, 8)
        @left = [give(64, 16), text, box, said, lock].compact
        e.define_singleton_method(:let_go) { Heap.over } unless before
      end
    end
  end

  # `tell` prints what happened, before anything is dropped.
  singleton_class.prepend(Module.new do
    def exit(code) = (Heap.last; super)
    def finish(result) = (Heap.prints if result.is_a?(Err); super)
    def tell(e) = Heap.start(e) { super }
    def assert(ok) = ok || !block_given? ? super : raise(Panic, Heap.text(yield))

    def assert_eq(a, b, same = nil, &hint) = (same ? same.(a, b) : eq(a, b)) ? nil : raise(Panic, Heap.differ("==", a, b, hint))
    def assert_ne(a, b, same = nil, &hint) = (same ? same.(a, b) : eq(a, b)) ? raise(Panic, Heap.differ("!=", a, b, hint)) : nil
  end)

  # (The harness lets go of a panic when it knows how the test went.)
  module Tested
    def try(t) = super.tap { Heap.over }
  end
  Tests.prepend(Tested) if defined?(Tests)

  class Arguments
    attr_reader :pieces
  end

  class Option::NoneClass
    def expect(msg) = raise(Panic, Heap.text(Arguments[[msg]]))
  end

  class Result::Ok
    def unwrap_err = raise(Panic, Heap.odd("called `Result::unwrap_err()` on an `Ok` value", @_0))
    def expect_err(msg) = raise(Panic, Heap.odd(msg, @_0))
  end

  class Result::Err
    def unwrap = raise(Panic, Heap.odd("called `Result::unwrap()` on an `Err` value", @_0))
    def expect(msg) = raise(Panic, Heap.odd(msg, @_0))
  end
end
