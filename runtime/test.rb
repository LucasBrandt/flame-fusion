# frozen_string_literal: true

# The program that `fuse --test` writes: runs #[test] functions the way cargo test does.
# Takes the arguments that cargo test's own runner takes in a stable rustc, and refuses those it refuses.
module Rust
  Test = ::Struct.new(:path, :ignore, :panics, :at, :fallible, :body) do
    def label = panics ? "#{path} - should panic" : path
  end

  class Tests
    FLAGS = %w[include-ignored ignored test bench list help no-capture nocapture quiet exact show-output].freeze
    NIGHTLY = %w[force-run-in-process exclude-should-panic fail-fast report-time ensure-time shuffle shuffle-seed].freeze
    VALUES = %w[logfile skip test-threads color format Z shuffle-seed].freeze
    SHORT = { "h" => "help", "q" => "quiet", "Z" => "Z" }.freeze

    def initialize(list, args)
      @all = list.map { |t| Test.new(*t) }.sort_by(&:path)
      @filters, @flags, @values = [], [], ::Hash.new { |h, k| h[k] = [] }
      while (a = args.shift)
        if a == "--" then @filters.concat(args.shift(args.size))
        elsif !a.start_with?("-") || a == "-" then @filters << a
        elsif a.start_with?("--")
          name, given = a[2..].split("=", 2)
          option(name, given, args)
        else
          name = SHORT[a[1]] || refuse("Unrecognized option: '#{a[1]}'")
          option(name, name == "Z" && a.size > 2 ? a[2..] : nil, args)
        end
      end
      check
    end

    def refuse(why)
      $stderr.puts "error: #{why}"
      $stderr.flush
      exit!(101)
    end

    def option(name, given, args)
      known = FLAGS.include?(name) || NIGHTLY.include?(name) || VALUES.include?(name) && name != "Z"
      refuse("Unrecognized option: '#{name}'") unless known || name == "Z"
      unless VALUES.include?(name)
        refuse("Option '#{name}' does not take an argument") if given
        return @flags << name
      end
      @values[name] << (given || args.shift || refuse("Argument to option '#{name}' missing"))
    end

    def check
      refuse("the option `Z` is only accepted on the nightly compiler") if @values.key?("Z")
      NIGHTLY.each { |n| refuse("The \"#{n}\" flag is only accepted on the nightly compiler with -Z unstable-options") if flag?(n) || @values.key?(n) }
      refuse("the options --include-ignored and --ignored are mutually exclusive") if flag?("include-ignored") && flag?("ignored")
      threads = @values["test-threads"].last
      refuse("argument for --test-threads must not be 0") if threads == "0"
      refuse("argument for --test-threads must be a number > 0 (error: invalid digit found in string)") if threads && !threads.match?(/\A\+?\d+\z/)
      @threads = threads
      color = @values["color"].last
      refuse("argument for --color must be auto, always, or never (was #{color})") if color && !%w[auto always never].include?(color)
      raise NotImplementedError, "the test runner has no colors" if color == "always"
      format = @values["format"].last
      refuse("The \"#{format}\" format is only accepted on the nightly compiler with -Z unstable-options") if %w[json junit].include?(format)
      refuse("argument for --format must be pretty, terse, json or junit (was #{format})") if format && !%w[pretty terse].include?(format)
      @terse = format ? format == "terse" : flag?("quiet")
      %w[help bench].each { |n| raise NotImplementedError, "the test runner does not know --#{n}" if flag?(n) }
      raise NotImplementedError, "the test runner does not know --logfile" if @values.key?("logfile")
    end

    def flag?(*names) = names.any? { |n| @flags.include?(n) }

    def chosen
      hit = flag?("exact") ? ->(t, f) { t.path == f } : ->(t, f) { t.path.include?(f) }
      list = @all.select { |t| (@filters.empty? || @filters.any? { |f| hit[t, f] }) && @values["skip"].none? { |f| hit[t, f] } }
      list = list.select(&:ignore) if flag?("ignored")
      list
    end

    # The complaint, or nil if the test passed. What a test that passed has printed is in @said.
    def try(t)
      out, log = $stdout, $stderr
      seen = ::StringIO.new(+"")
      unless flag?("nocapture", "no-capture")
        Tests.real = [out, log]
        $stdout = $stderr = seen
      end
      failure = ::Thread.new do
        ThreadHandle.new(t.path).adopt
        result = limited(t.path) { t.body.call }
        # libtest prints an Err like this and counts it as a failure.
        next unless t.fallible
        next result != 0 if result.is_a?(::Integer) # what an ExitCode came to
        next unless result.is_a?(Err)
        $stderr.puts "Error: #{Rust.debug(result.unwrap_err)}"
        true
      rescue *PANICS, ::StandardError, ::NotImplementedError => e
        Rust.panic_starts(e)
        e
      end.value
      return "not compiled: #{failure.message}\n" if failure.is_a?(NotCompiled)
      # Not a panic of the program: `should_panic` must not be satisfied by it.
      return "#{seen.string}error: #{failure.message}\n" if failure.is_a?(::NotImplementedError)
      return "#{seen.string}error: the stack overflowed at #{failure.backtrace&.first}" if failure.is_a?(::SystemStackError)
      # Ruby's own complaints are about what Flame Fusion made, not about the program.
      odd = failure.is_a?(::Exception) && PANICS.none? { |c| c === failure }
      return "#{seen.string}error: #{failure.message.lines.first&.chomp} (#{failure.class}) at #{failure.backtrace&.first}\n" if odd
      if t.panics
        return "#{seen.string}note: test did not panic as expected at #{t.at}" unless failure
        return nil if t.panics.empty?
        thrown = Rust.payload(failure)
        unless ["&str", "String"].include?(thrown.tag)
          return "#{seen.string}note: expected panic with string value,\n found non-string value: `#{Rust.debug(thrown.type_id)}`\n     expected substring: #{Rust.debug(t.panics)}"
        end
        text = thrown.v.to_s
        return nil if text.include?(t.panics)
        return "#{seen.string}note: panic did not contain expected string\n      panic message: #{Rust.debug(text)}\n expected substring: #{Rust.debug(t.panics)}"
      end
      failure && seen.string
    ensure
      @said = seen.string
      $stdout, $stderr = out, log
      Tests.real = nil
    end

    # While a `println!` asks the program for what it prints, nothing is caught, and after a panic in there not until the
    # test is over.
    class << self
      attr_accessor :real

      def let_go
        return unless real
        caught = [$stdout, $stderr]
        $stdout, $stderr = real
        caught
      end

      def catch_again(caught) = ($stdout, $stderr = caught)
    end

    # dev/crates gives up on a test after a while, so that the others get their turn. What counts is the time it
    # was computing, however busy the machine; only a test that does nothing at all is given up by the clock (FLAME_FUSION_TEST_WAIT).
    def limited(name)
      limit = ::ENV["FLAME_FUSION_TEST_LIMIT"]&.to_f or return yield
      test = ::Thread.current
      cpu, wall = %i[CLOCK_PROCESS_CPUTIME_ID CLOCK_MONOTONIC].map { |c| ::Process.const_get(c) }
      busy, till = ::Process.clock_gettime(cpu) + limit, ::Process.clock_gettime(wall) + (::ENV["FLAME_FUSION_TEST_WAIT"]&.to_f || 40 * limit)
      guard = ::Thread.new do
        sleep(0.05) while ::Process.clock_gettime(cpu) < busy && ::Process.clock_gettime(wall) < till
        ::STDERR.puts "too slow: #{name}" # for dev/crates, which may never get to see the list of failures
        test.raise(::NotImplementedError, "took more than #{limit.round} seconds")
      end
      yield
    ensure
      guard&.kill
    end

    def run
      list = chosen
      if flag?("list")
        list.each { |t| puts "#{t.path}: test" }
        puts *("" unless list.empty?), "#{list.size} test#{"s" if list.size != 1}, 0 benchmarks" unless @terse
        return 0
      end
      count = @threads || ENV["RUST_TEST_THREADS"]
      if count && !(count.match?(/\A\+?\d+\z/) && count.to_i.between?(1, (1 << 64) - 1))
        raise Panic.new(+"RUST_TEST_THREADS is `#{count}`, should be a positive integer.").tap { |e| e.place = "test/src/helpers/concurrency.rs:11:18" }
      end
      # One after the other it always goes here, but this decides when the name is printed.
      @one = count.to_i == 1
      started = ::Process.clock_gettime(::Process::CLOCK_MONOTONIC)
      puts "", "running #{list.size} test#{"s" if list.size != 1}"
      $stdout.flush
      failed, passed, ignored = [], [], 0
      @done, @column, @total = 0, 0, list.size
      list.each do |t|
        if t.ignore && !flag?("ignored", "include-ignored")
          ignored += 1
          tell(t, "ignored#{", #{t.ignore}" unless t.ignore.empty?}", "i")
          next
        end
        starts(t) if @one && !@terse
        why = try(t)
        why ? failed << [t.path, why] : passed << [t.path, @said]
        tell(t, why ? "FAILED" : "ok", why ? nil : ".", @one)
      end
      list_all("successes", passed) if flag?("show-output")
      list_all("failures", failed) unless failed.empty?
      took = format("%.2f", ::Process.clock_gettime(::Process::CLOCK_MONOTONIC) - started)
      puts "", "test result: #{failed.empty? ? "ok" : "FAILED"}. #{passed.size} passed; #{failed.size} failed; #{ignored} ignored; 0 measured; #{@all.size - list.size} filtered out; finished in #{took}s", ""
      failed.empty? ? 0 : 101
    end

    def starts(t)
      print "test #{t.label} ... "
      $stdout.flush
    end

    # How it went, in full or as one character; a failure is always named.
    def tell(t, how, short, started = false)
      if !@terse
        starts(t) unless started
        puts how
      elsif short
        print short
        @done += 1
        @column += 1
        progress if @column % 88 == 87
      else
        progress if @column != 0
        @done += 1
        puts "#{t.path} --- FAILED"
      end
      $stdout.flush
    end

    def progress
      puts " #{@done}/#{@total}"
      @column = 0
    end

    def list_all(title, tests)
      puts "", "#{title}:"
      said = tests.reject { |_, text| text.empty? }
      puts "" unless said.empty?
      said.each { |path, text| print "---- #{path} stdout ----\n", text, "\n" }
      puts "", "#{title}:"
      tests.each { |path, _| puts "    #{path}" }
    end
  end

  def self.run_tests(list)
    require "stringio"
    if !ENV["RUBY_THREAD_VM_STACK_SIZE"] && File.file?($PROGRAM_NAME)
      exec(singleton_class::STACK, RbConfig.ruby, "--disable-gems", $PROGRAM_NAME, *ARGV)
    end
    quicken
    TracePoint.new(:raise) { |t| panic_starts(t.raised_exception, t) }.enable(target_thread: nil)
    run_main do
      code = Tests.new(list, ARGV.dup).run
      $stdout.flush
      Foreigner.finish(code) if defined?(Foreigner)
      exit!(code)
    end
  end
end
