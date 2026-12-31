# Locks up whatever runs code that somebody else wrote: crates with their macros and build scripts, programs from GitHub, rustc's
# own tests. macOS's sandbox-exec does it. A program in there writes only where it is told it may, reaches no network, or only this
# machine, and cannot read what is in SECRET. All that it starts is locked up with it, and there is no way out.
#
# Where there is no sandbox-exec, nothing of the kind runs at all, and the scripts say NOT RUN. dev/sandbox shows that it holds.
# A sandbox cannot be started inside of another. What needs the internet comes before, outside, and only downloads.
require "etc"
require "fileutils"
require "tmpdir"

module Sandbox
  PROGRAM = "/usr/bin/sandbox-exec"
  SECRET = %w[.ssh .aws .gnupg .netrc .config/gh Library/Keychains .claude .claude.json .cargo/credentials .cargo/credentials.toml].freeze
  GIVEN = ARGV.dup.freeze # before the script takes them apart
  RULES = <<~SB.freeze
    (version 1)
    (allow default)
    (deny file-write* file-link)
    (deny network*)
    (deny lsopen)
    (deny appleevent-send)
    (deny job-creation)
    (deny signal)
    (allow signal (target self) (target same-sandbox))
    (allow file-write* (literal "/dev/null") (literal "/dev/zero"))
  SB
  # Itself and nobody else: programs under test open sockets, too.
  LOCAL = <<~SB.freeze
    (allow network-bind (local ip))
    (allow network-inbound (local ip "localhost:*"))
    (allow network-outbound (remote ip "localhost:*"))
    (allow network* (local unix-socket))
  SB

  def self.there? = File.executable?(PROGRAM)

  # What to put before a command: it, and all it starts, may write only to these files and directories.
  def self.command(*write, local: false, home: Etc.getpwuid.dir)
    raise "no #{PROGRAM}" unless there?
    write = write.map { |f| real(f) }
    secret = SECRET.map { |f| File.join(home, f) }.flat_map { |f| [f, real(f)] }.uniq
    names = write.each_index.map { |i| "(subpath (param \"W#{i}\"))" }.join(" ")
    rules = "#{RULES}#{LOCAL if local}"
    rules += "(allow file-write* file-link #{names})\n" if write.any?
    rules += "(allow network-outbound (remote unix-socket #{names}))\n" if write.any? && local
    rules += "(deny file-read* file-write* file-link #{secret.each_index.map { |i| "(subpath (param \"S#{i}\"))" }.join(" ")})\n"
    params = [*write.each_with_index.map { |f, i| "W#{i}=#{f}" }, *secret.each_with_index.map { |f, i| "S#{i}=#{f}" }]
    [PROGRAM, *params.flat_map { |x| ["-D", x] }, "-p", rules]
  end

  # Starts this script once more, locked up; the second time, this does nothing. It may also write to the directory for temporary files,
  # where tests/slots.rb has its own, and talk to this machine. The block is for what has to happen before, outside: it must not run
  # anything that was downloaded. `without` is how the script ends if this machine has no sandbox.
  def self.again(*write, without: 0)
    if ENV.delete("FLAME_FUSION_SANDBOX") == Process.pid.to_s
      return if locked?
      abort "the sandbox does not hold"
    end
    unless there?
      puts "!!! NOT RUN, because there is no #{PROGRAM} here, and what this runs was written by others"
      exit without
    end
    yield if block_given?
    one_toolchain
    $stdout.flush
    exec({ "FLAME_FUSION_SANDBOX" => Process.pid.to_s }, *command(*write, Dir.tmpdir, local: true), RbConfig.ruby, File.expand_path($PROGRAM_NAME), *GIVEN)
  end

  def self.locked?
    File.open(File.join(__dir__, ".sandbox"), "w").close
    File.delete(File.join(__dir__, ".sandbox"))
    false
  rescue Errno::EPERM
    true
  end

  # The one that is used here: a package may have a rust-toolchain.toml, and rustup would go and get what that says.
  def self.one_toolchain
    ENV["RUSTUP_TOOLCHAIN"] ||= File.basename(`rustc --print sysroot`.strip)
  rescue Errno::ENOENT
    nil # no rustc, no rustup
  end

  # For what a script writes itself, outside, where something in a sandbox could write before: a link there would lead it anywhere.
  def self.plain(path)
    top = File.expand_path("..", __dir__)
    raise "#{path} is behind a link" unless real(path) == path.sub(/\A#{Regexp.escape(top)}/) { real(top) }
    path
  end

  # The sandbox goes by where files really are. (/var, for one, is a link.)
  def self.real(path)
    File.realpath(path)
  rescue Errno::ENOENT
    parent = File.dirname(path)
    parent == path ? path : File.join(real(parent), File.basename(path))
  end
end
