# frozen_string_literal: true

# The program that `verneuil --test` writes: runs #[test] functions the way cargo test does.
# Takes cargo test's own arguments: filters, --exact, --skip, --ignored, --include-ignored, --list,
# --nocapture, --quiet.
module Rust
  Test = ::Struct.new(:path, :ignore, :panics, :fallible, :body) do
    def label = panics ? "#{path} - should panic" : path
  end

  class Tests
    def initialize(list, args)
      @all = list.map { |t| Test.new(*t) }.sort_by(&:path)
      @filters, @skips, @flags = [], [], []
      while (a = args.shift)
        if a == "--skip" then @skips << args.shift
        elsif a == "--test-threads" then args.shift
        elsif a.start_with?("--skip=") then @skips << a[7..]
        elsif a.start_with?("-") then @flags << a
        else @filters << a
        end
      end
    end

    def flag?(*names) = names.any? { |n| @flags.include?(n) }

    def chosen
      hit = flag?("--exact") ? ->(t, f) { t.path == f } : ->(t, f) { t.path.include?(f) }
      list = @all.select { |t| (@filters.empty? || @filters.any? { |f| hit[t, f] }) && @skips.none? { |f| hit[t, f] } }
      list = list.select(&:ignore) if flag?("--ignored")
      list
    end

    # The complaint, or nil if the test passed.
    def try(t)
      out, log = $stdout, $stderr
      seen = ::StringIO.new(+"")
      $stdout = $stderr = seen unless flag?("--nocapture", "--no-capture")
      failure = ::Thread.new do
        ThreadHandle.new(t.path).adopt
        result = limited { t.body.call }
        # libtest prints an Err like this and counts it as a failure.
        "Error: #{Rust.debug(result.unwrap_err)}" if t.fallible && result.is_a?(Err)
      rescue *PANICS, ::StandardError, ::NotImplementedError => e
        Rust.panic_starts(e)
        e
      end.value
      return "not compiled: #{failure.message}" if failure.is_a?(NotCompiled)
      # Not a panic of the program: `should_panic` must not be satisfied by it.
      return "#{seen.string}error: #{failure.message}" if failure.is_a?(::NotImplementedError)
      if t.panics
        return "note: test did not panic as expected" unless failure
        text = failure.is_a?(::Exception) ? Rust.panic_message(failure) : ""
        return nil if text.include?(t.panics)
        return "#{seen.string}note: panic did not contain expected string\n      panic message: #{text.inspect}\n expected substring: #{t.panics.inspect}"
      end
      # Ruby's own complaints are about what Verneuil made, not about the program.
      odd = failure.is_a?(::NameError) || failure.is_a?(::TypeError) || failure.is_a?(::ArgumentError)
      return "#{seen.string}error: #{failure.message.lines.first&.chomp} (#{failure.class}) at #{failure.backtrace&.first}" if odd
      failure && "#{seen.string}#{failure if failure.is_a?(::String)}"
    ensure
      $stdout, $stderr = out, log
    end

    # dev/crates gives up on a test after a while, so that the others get their turn.
    def limited(&)
      limit = ::ENV["VERNEUIL_TEST_LIMIT"] or return yield
      require "timeout"
      ::Timeout.timeout(limit.to_f, ::NotImplementedError, "took more than #{limit} seconds", &)
    end

    def run
      list = chosen
      if flag?("--list")
        list.each { |t| puts "#{t.path}: test" }
        puts "", "#{list.size} test#{"s" if list.size != 1}, 0 benchmarks"
        return 0
      end
      started = ::Process.clock_gettime(::Process::CLOCK_MONOTONIC)
      puts "", "running #{list.size} test#{"s" if list.size != 1}"
      failed, passed, ignored = [], 0, 0
      list.each do |t|
        if t.ignore && !flag?("--ignored", "--include-ignored")
          ignored += 1
          puts "test #{t.label} ... ignored#{", #{t.ignore}" unless t.ignore.empty?}" unless flag?("--quiet", "-q")
          next
        end
        why = try(t)
        why ? failed << [t.path, why] : passed += 1
        puts "test #{t.label} ... #{why ? "FAILED" : "ok"}" unless flag?("--quiet", "-q")
        $stdout.flush
      end
      unless failed.empty?
        puts "", "failures:", ""
        failed.each { |path, why| puts "---- #{path} stdout ----", why, "" }
        puts "", "failures:"
        failed.each { |path, _| puts "    #{path}" }
      end
      took = format("%.2f", ::Process.clock_gettime(::Process::CLOCK_MONOTONIC) - started)
      puts "", "test result: #{failed.empty? ? "ok" : "FAILED"}. #{passed} passed; #{failed.size} failed; #{ignored} ignored; 0 measured; #{@all.size - list.size} filtered out; finished in #{took}s", ""
      failed.empty? ? 0 : 101
    end
  end

  def self.run_tests(list)
    require "stringio"
    if !ENV["RUBY_THREAD_VM_STACK_SIZE"] && File.file?($PROGRAM_NAME)
      exec(singleton_class::STACK, RbConfig.ruby, $PROGRAM_NAME, *ARGV)
    end
    TracePoint.new(:raise) { |t| panic_starts(t.raised_exception, t) }.enable(target_thread: nil)
    code = Tests.new(list, ARGV.dup).run
    $stdout.flush
    exit!(code)
  end
end
