# What dev/docs, dev/books, dev/ui and dev/miri-tests share: programs that are compiled by both rustc and Flame Fusion, and run.
# rustc's answers are cached, for every checkout, in the main repository's target/.
require "digest"
require "etc"
require "fileutils"
require "json"
require "open3"
require "tmpdir"
require_relative "../tests/limit"
require_relative "../tests/settle"
require_relative "../tests/slots"

ROOT = File.expand_path("..", __dir__)
MAIN = File.dirname(File.expand_path(`git -C #{ROOT} rev-parse --git-common-dir`.strip, ROOT))
NATIVE = ENV["FLAME_FUSION"] || File.join(ROOT, "target/debug/fuse")
ENV.delete("RUST_BACKTRACE")

# An example from documentation as the program that rustdoc makes of it.
def as_rustdoc(lines)
  attrs, code = lines.partition { |l| l.start_with?("#![") }
  body = code.join("\n")
  unless body.match?(/^\s*(pub )?(async )?fn main\(\)/)
    body = if body.rstrip.end_with?("(())")
      "fn main() {\nfn _inner() -> core::result::Result<(), impl core::fmt::Debug> {\n#{body}\n}\n_inner().unwrap()\n}"
    else
      "fn main() {\n#{body}\n}"
    end
  end
  "#{attrs.join("\n")}\n#{body}\n"
end

# One program. `key` names rustc's answer in the cache, `codes` are the exit codes that count as well
# behaved. `varies` is what no two compilers agree on, by the test's own word: [["stdout" or "stderr", regex, what to
# read instead], ..]. `build` compiles: build.call(:rustc or :flame_fusion, path to write to) => what went wrong, or nil.
# `check`, if there is one, is the same for rustc without making a program: then an example that rustc takes counts even if the
# program does not end by itself, or cannot be linked. An `idle` one is known to do nothing, and only checked. Both are counted apart.
Example = Struct.new(:id, :src, :key, :codes, :env, :args, :varies, :build, :check, :idle, keyword_init: true)

class Comparison
  # Some print it, and everybody has a different one.
  SEARCH = "/usr/bin:/bin:/usr/sbin:/sbin"
  PLAIN_ENV = { "PATH" => SEARCH }.freeze
  ELSEWHERE = %r{(?<![\w:.])/\S+?\.rs\b} # where the program was

  COMPILED = "compiled" # instead of what a program does, if nobody can say

  attr_reader :work

  # `apart`: every program has a directory of its own for temporary files.
  def initialize(name, limit: 20, apart: false)
    @apart = apart
    @cache = File.join(MAIN, "target/#{name}-reference")
    @work = File.join(ROOT, "target/#{name}")
    @failing = File.join(ROOT, "dev/#{name}.failing")
    @limit = limit
    @suite = "rust-#{`rustc --version`.split[1]}"
    [@cache, @work].each { |d| FileUtils.mkdir_p(d) }
  end

  # Where a script for these suites writes, for Sandbox.again.
  def self.places(*names, update: false)
    dirs = names.flat_map { |name| [File.join(MAIN, "target/#{name}-reference"), File.join(ROOT, "target/#{name}")] }
    FileUtils.mkdir_p(dirs)
    dirs + (update ? names.map { |name| File.join(ROOT, "dev/#{name}.failing") } : [])
  end

  def self.run(*cmd, limit: 60, **opts)
    out, err, status = nil
    Dir.mktmpdir do |dir|
      Open3.popen3(*cmd, chdir: dir, pgroup: true, **opts) do |i, o, e, t|
        i.close
        readers = [o, e].map { |io| Thread.new { io.read }.tap { |r| r.report_on_exception = false } }
        return ["", "timeout", 124] unless t.join(limit)
        out, err = readers.map(&:value)
        status = t.value.exitstatus || 128 + t.value.termsig
      ensure
        Limit.kill(:KILL, t.pid) if t.alive? # also if this script is stopped: it would wait for one that never ends
      end
    end
    [out.force_encoding("UTF-8"), err.force_encoding("UTF-8").scrub, status]
  end

  # The list of failures on main, as of where this branch left it: {id => why}. Whatever is not there
  # works on main, no matter what the list in this checkout says. Another suite is another matter.
  def failing_on_main
    base = `git -C #{ROOT} merge-base HEAD main`.strip
    name = File.basename(@failing)
    text = [base, "HEAD"].lazy.map { |at| Open3.capture2e("git", "-C", ROOT, "show", "#{at}:dev/#{name}") }.find { |_, status| status.success? }&.first
    return unless text && text[/\A#.* of (\S+)$/, 1].then { |suite| suite.nil? || suite == @suite }
    text.lines(chomp: true).grep_v(/^#/).to_h { |l| l.split(" ", 2) }
  end

  # `list`, and what to do with the results: with `whole`, say what changed against main, else show each
  # failure; with `update`, write the list of failures, without those that work on main: such a test is
  # named each time until it works again. A block says which part of the suite an id belongs to: with `whole`, each has a
  # summary of its own. => whether nothing got worse.
  # With `quick`, what does nothing is only compiled, unless main's list has something else to say about it.
  def report(list, whole:, update:, quick: false, &part)
    known = failing_on_main || {}
    @load = quick ? known.reject { |_, why| why.start_with?("reject") } : nil
    results = pool(list, Slots::COUNT) { |x| (want = reference(x)) && [x, *verdict(x, want)] }.compact
    # A busy machine can make an example time out: ask again, with less going on, before calling it broken.
    # This time the limit is on what it computes itself, however long the others make it wait for that.
    @patient = true
    again, results = results.partition { |x, kind, _| %w[wrong refuse].include?(kind) && (known[x.id].nil? || fickle?(x.src)) }
    results += pool(again.map(&:first), 3) { |x| [x, *verdict(x, look_again(x, reference(x)))] }
    apart = results.map(&:first).select { |x| x.idle || reference(x) == COMPILED }.to_h { |x| [x.id, true] }
    tell(results.map { |x, *rest| [x.id, *rest] }, whole:, update:, apart:, &part)
  end

  # The same for results that are there already: [[id, kind, why], ..]. `fresh` are those that main does not run at all: they
  # may fail, and are added. `apart` are those that are only compiled.
  def tell(results, whole:, update:, fresh: [], apart: {}, &part)
    main = failing_on_main
    known = main || {}
    results = results.sort_by { |id, *| order(id) }
    little, much = results.partition { |id, *| apart[id] }
    summary = summed(much)
    bad = results.reject { |r| r[1] == "ok" }
    worse = []
    if whole
      worse = main ? bad.reject { |id, *| fresh.include?(id) }.select { |id, kind, _| known[id].nil? || (kind == "wrong" && !known[id].start_with?("wrong")) } : []
      puts "newly passing: #{(known.keys - bad.map(&:first)).size}"
      puts "!!! #{fresh.size} tests are new, that is, main does not run them; #{bad.count { |id, *| fresh.include?(id) }} of these fail" if fresh.any?
      worse.each { |id, kind, why| puts "REGRESSION #{id} #{"is not on main's list, and will not be added: it is " if known[id].nil?}#{kind}: #{why}" }
    else
      bad.each { |id, kind, why| puts "#{"NEW " if known[id].nil?}#{id} #{kind}: #{why}" }
    end
    if update
      broken = worse.map(&:first) - known.keys
      lines = bad.reject { |id, *| broken.include?(id) }.map { |id, kind, why| "#{id} #{kind}: #{lasting(why)[0, 140]}\n" }
      File.write(@failing, "# #{summary} of #{@suite}\n#{"# compiled only: #{summed(little)}\n" if little.any?}#{lines.join}")
    end
    results.group_by { |id, *| part[id] }.each { |name, some| puts "#{name}: #{summed(some)}" } if whole && part
    puts "compiled only: #{summed(little)}" if little.any?
    puts summary
    worse.empty?
  end

  # Refused: compiled, but stopped with an error that says what Ruby cannot do.
  def summed(results)
    count = results.map { |r| r[1] }.tally
    "#{count["ok"].to_i} of #{results.size} pass, #{count["reject"].to_i} rejected, #{"#{count["refuse"]} refused while running, " if count["refuse"]}#{count["wrong"].to_i} wrong"
  end

  # What is the same the next time, on one line: no addresses, numbers of threads, or lines of what is written anew each time.
  def lasting(why)
    why = why.gsub(ROOT, "").gsub(/\s*\n\s*/, " | ").gsub(/0x\h+|\b\d{9,}\b/, "N").gsub(/' \(\d+\)/, "'").gsub(/\.rb:\d+/, ".rb")
    why.start_with?("COMPILER PANIC") ? why.gsub(%r{(src/[\w/]+\.rs):\d+:\d+}, '\1') : why
  end

  # What the block makes of each, in any order: [the item, what else it says ..], or nil. In processes of their own:
  # looking after so many short programs is more than one Ruby can do.
  def pool(list, size)
    todo, feed = IO.pipe
    feed.write(list.each_index.map { |i| [i].pack("N") }.join) # 4 bytes each, so nobody gets half a one; a pipe holds 16384
    feed.close
    me = Process.pid
    Slots.line
    results = Array.new([(ENV["JOBS"] || size).to_i, list.size].min) do
      from, to = IO.pipe(binmode: true)
      worker = fork do
        from.close
        done = []
        rest = true
        while rest
          Slots.hold do
            till = Slots.clock + 1
            # Nobody waits for the results if the script was stopped.
            while Slots.clock < till && (rest = Process.ppid == me && todo.read_nonblock(4, exception: false))
              i = rest.unpack1("N")
              done << [i, yield(list[i])]
            end
          end
        end
        to.write(Marshal.dump(done.map { |n, r| [n, r && r.drop(1)] }))
        to.close
        exit!(0)
      rescue SignalException
        exit!(1)
      rescue Exception => e # whatever it was, the script has to hear of it
        warn e.full_message
        exit!(1)
      end
      to.close
      Thread.new { from.read.tap { Process.wait(worker) } }
    end.flat_map { |t| t.value.then { |s| s.empty? ? [] : Marshal.load(s) } }
    todo.close
    abort "#{list.size - results.size} of #{list.size} got lost" if results.size != list.size
    results.map { |i, r| r && [list[i], *r] }
  end

  # Is it known that rustc does not build it, or that it does not exit as it should?
  def useless?(x) = File.exist?(cached(x)) && File.read(cached(x)) == "null"

  private

  def order(id) = id.split(":").then { |f, n| [f, n.to_i, id] }

  # These may do something else every time they run, though most of the time they do not.
  def fickle?(src) = src.match?(/Hash(Map|Set|er)|RandomState|thread|spawn|Instant|SystemTime/)

  # rustc's test runner runs tests at the same time, and says how each went when it is done: any order will do.
  def in_order(out) = out.sub(/^running \d+ tests\n\K(?:test .*\n)+/) { |block| block.lines.sort.join }

  def start(x, *cmd, **opts)
    cmd = ["/bin/sh", "-c", 'TMPDIR="$(pwd -P)" exec "$0" "$@"', *cmd] if @apart
    self.class.run(PLAIN_ENV.merge(x.env || {}), *cmd, *x.args, **opts)
  end

  # Runs it that often: [stdout, stderr, exit code], with nil for what varies.
  def outcome(x, bin, times)
    seen = []
    # (One that never ends does not get another chance.)
    seen << start(x, bin, limit: @limit) while seen.size < times && seen.last&.last != 124
    3.times.map { |i| seen.map { |s| i == 1 ? settle(s[1]) : i == 0 && s[0].valid_encoding? ? in_order(s[0]) : s[i] }.uniq.then { |all| all.size == 1 ? all[0] : nil } }
  end

  def cached(x) = File.join(@cache, x.key)

  def compiled(x)
    Dir.mktmpdir do |dir|
      bin = File.join(dir, "example")
      yield(x.build.call(:rustc, bin) ? nil : bin)
    end
  end

  def remember(x, want)
    own = "#{cached(x)}.#{Process.pid}.#{Thread.current.object_id}.tmp"
    File.write(own, JSON.dump(want))
    File.rename(own, cached(x))
    want
  end

  # What rustc's binary does: nil if it does not build or misbehaves, else [stdout, exit code, stderr].
  def reference(x)
    if File.exist?(cached(x))
      want = JSON.parse(File.read(cached(x)))
      # What these print depends on who runs the program, and from where.
      want[0] = want[2] = nil if want.is_a?(Array) && x.src.match?(/\benv::(vars|vars_os|args|args_os|current_exe)\b/)
      return want
    end
    want = x.idle ? nil : compiled(x) do |bin|
      out, err, code = bin && outcome(x, bin, fickle?(x.src) ? 12 : 2)
      [out&.valid_encoding? ? out : nil, code, err] if x.codes.include?(code)
    end
    if want.nil? && x.check
      want = Dir.mktmpdir { |dir| x.check.call(File.join(dir, "example")) } ? nil : x.idle ? ["", 0, ""] : COMPILED
    end
    remember(x, want)
  end

  # Something came out differently. Before that counts, look harder for differences between runs.
  def look_again(x, want)
    return want unless want.is_a?(Array) && fickle?(x.src) && !want[3]
    out, err, = compiled(x) { |bin| outcome(x, bin, 60) }
    # What a thread prints that nobody waits for is a race with the end of main, and a rare one.
    out = nil if x.src.include?("spawn(") && !x.src.match?(/\bjoin\(|scope\(/)
    remember(x, [want[0] && want[0] == out ? out : nil, want[1], want[2] && want[2] == err ? err : nil, true])
  end

  def first_difference(ours, theirs)
    a, b = [ours, theirs].map { |s| s.gsub(ELSEWHERE, "main.rs").lines(chomp: true) }
    i = (0..).find { |k| a[k] != b[k] }
    "#{a[i].inspect} for #{b[i].inspect}"[0, 200]
  end

  def verdict(x, want)
    rb = File.join(@work, "#{x.id.tr("/:", "__").sub("_src", "")}.rb")
    if (err = x.build.call(:flame_fusion, rb))
      return ["reject", err.include?("panicked at") ? "COMPILER PANIC #{err.lines[0, 3].join(" ").strip}" : err.lines.first.to_s.strip]
    end
    return ["ok", ""] if x.idle && @load && !@load.key?(x.id)
    if want == COMPILED
      _, err, status = self.class.run(RbConfig.ruby, "--disable-gems", "-c", rb)
      return status == 0 ? ["ok", ""] : ["wrong", "not even Ruby: #{err.lines.first(3).join(" ").strip}"]
    end
    patience = @patient ? { limit: @limit * 5, rlimit_cpu: @limit } : { limit: @limit }
    out, err, status = start(x, RbConfig.ruby, "--disable-gems", rb, **patience)
    # Panics say where they happen, and the two programs are not in the same place.
    err = settle(err)
    out = in_order(out) if out.valid_encoding?
    plain = lambda do |s, name|
      x.varies.to_a.select { |which, *| which == name }.reduce(s) { |text, (_, from, to)| text&.gsub(from) { to } }
    end
    out, err = plain[out, "stdout"], plain[err, "stderr"]
    want = [plain[want[0], "stdout"], want[1], plain[want[2], "stderr"]]
    same = [[out, want[0]], [err, want[2]]].map do |ours, theirs|
      theirs.nil? || [ours, theirs].map { |s| s.gsub(ELSEWHERE, "main.rs").gsub(/; finished in [\d.]+s$/, "") }.uniq.size == 1
    end
    return ["ok", ""] if status == want[1] && same.all?
    return ["wrong", "stderr differs: #{first_difference(err, want[2])}"] if status == want[1] && same[0]
    [err.match?(/\((Rust::Unsupported|NotImplementedError)\)$/) ? "refuse" : "wrong", status == want[1] ? "stdout differs: #{first_difference(out, want[0])}" : "exit #{status}: #{err.strip.gsub(/\s*\n\s*/, " | ").gsub(ROOT, "").gsub(%r{#{MAIN}/target/(rust-(ui/tests/ui|std)|miri-tests-reference/[^/]*)/}, "")[0, 220]}"]
  end
end
