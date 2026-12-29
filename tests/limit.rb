# Runs commands for the test scripts, none of them forever: a program that never ends is a failure
# with a name, and not a night spent waiting. All limits are far above what anything takes, even on a
# busy machine. (Time spent waiting for a slot does not count.)
#
#   ruby tests/limit.rb 300 command arguments ..   the same for a shell script; exits 124 if it was too long
require "open3"
require "rbconfig"

module Limit
  SECONDS = 120
  MOST = 32 << 20 # bytes of output
  Late = Struct.new(:exitstatus, :termsig) { def success? = false }
  RUNNING = {}
  at_exit { RUNNING.each_key { |pid| kill(:KILL, pid) } }

  # [stdout, stderr, status], like Open3.capture3. If it takes too long, stderr starts with why it was
  # stopped and, for Ruby, ends with where its threads were (tests/where.rb); the status is a failure then.
  def self.run(*cmd, env: {}, **opts)
    Open3.popen3(environment.merge(env), *cmd, pgroup: true, **opts.except(:input, :seconds)) do |i, o, e, t|
      watch(cmd, t, i, [o, e], **opts.slice(:input, :seconds))
    end
  end

  # [stdout and stderr as they come, status], like Open3.capture2e.
  def self.both(*cmd, env: {}, **opts)
    Open3.popen2e(environment.merge(env), *cmd, pgroup: true, **opts.except(:input, :seconds)) do |i, o, t|
      watch(cmd, t, i, [o], **opts.slice(:input, :seconds))
    end
  end

  # The same for a block, in a fork of this process.
  def self.forked(name, seconds: SECONDS)
    from, to = IO.pipe
    pid = fork do
      from.close
      Process.setpgid(0, 0)
      RUNNING.clear
      [$stdout, $stderr].each { |io| io.reopen(to) }
      yield
      $stdout.flush
      exit!(0)
    rescue Exception => e # whatever it was
      $stdout.flush
      warn e.full_message(highlight: false)
      exit!(1)
    end
    to.close
    File.open(File::NULL, "w") { |nowhere| watch([name], Process.detach(pid), nowhere, [from], seconds:) }
  ensure
    from.close
  end

  def self.environment = { "RUBYOPT" => [ENV["RUBYOPT"], "-r#{File.join(__dir__, "where.rb")}"].compact.uniq.join(" ") }

  # The process has a group of its own, so that whatever it started goes with it.
  def self.watch(cmd, process, stdin, outputs, input: "", seconds: SECONDS)
    RUNNING[process.pid] = true
    readers = outputs.map { |io| Thread.new { drain(io) } }
    writer = Thread.new { stdin.write(input) rescue Errno::EPIPE; stdin.close }
    # What it left running may keep the pipes open for longer than it lives itself.
    return [*readers.map(&:value), process.value] if within(seconds, process, *readers)
    kill(:USR2, process.pid)
    within(3, process, *readers)
    kill(:KILL, process.pid)
    *said, last = readers.map { |r| r.join(5) ? r.value : "" }
    [*said, "stopped after #{seconds} seconds: #{cmd.join(" ")}\n#{last}", Late.new(124)]
  ensure
    writer&.kill
    RUNNING.delete(process.pid)
  end

  def self.within(seconds, *threads)
    till = clock + seconds
    threads.all? { |t| t.join([till - clock, 0].max) }
  end

  # All of it, but of what never stops only the beginning and the end.
  def self.drain(io)
    text = io.read(MOST) || +""
    last = [+"", +""]
    last = [last[1], more] while (more = io.read(1 << 16))
    (text << last.join).force_encoding(Encoding.default_external)
  end

  def self.clock = Process.clock_gettime(Process::CLOCK_MONOTONIC)

  def self.kill(signal, group)
    Process.kill(signal, -group)
  rescue Errno::ESRCH, Errno::EPERM
    nil
  end
end

if $PROGRAM_NAME == __FILE__
  trap(:TERM) { exit 1 }
  pid = Process.spawn(*ARGV.drop(1), pgroup: true)
  Limit::RUNNING[pid] = true
  waiter = Process.detach(pid)
  unless waiter.join(ARGV[0].to_f)
    Limit.kill(:KILL, pid)
    warn "FAIL stopped after #{ARGV[0]} seconds: #{ARGV.drop(1).join(" ")}"
    exit 124
  end
  Limit::RUNNING.delete(pid)
  exit(waiter.value.exitstatus || 128 + waiter.value.termsig)
end
