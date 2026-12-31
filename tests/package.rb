# How a package in tests/packages is tested, for tests/run and dev/modes. What its .out files are is said in tests/run.
require "fileutils"
require "rbconfig"
require_relative "limit"
require_relative "settle"

PACKAGES = Dir[File.join(__dir__, "packages/*/{run,test,fail}.out")].sort

def package_name(want) = "#{File.basename(File.dirname(want))} (#{File.basename(want, ".out")})"

def difference(ours, theirs, where = "stderr")
  a, b = ours.lines, theirs.lines
  i = (0..a.size).find { |k| a[k] != b[k] }
  "#{where}, line #{i + 1}:\n- #{b[i]}+ #{a[i]}"
end

# The first error in what a compiler said, on one line: `cargo run` of a package with a fail.out and
# Flame Fusion have to agree on this. rustc keeps what a macro panicked with for a note further down.
def first_error(text)
  message, place = text.match(/^error(?:\[E\d+\])?: (.*)\n *--> (.*?:\d+)/)&.captures || text.match(/^error: (.*)\n(?:.*\n)*? *--> (.*?:\d+)/)&.captures
  help = text[/help: message: (.*)/, 1]
  "#{[message, help].compact.join(": ")} at #{place}\n"
end

# Is it as in the file `want`, and what was there instead? Happens in `copy`, a directory that does not exist yet.
def package(want, copy, env)
  FileUtils.cp_r(File.dirname(want), copy)
  command = File.basename(want, ".out")
  cargo = [RbConfig.ruby, File.expand_path("../bin/fuse-cargo", __dir__)]
  env = { "CARGO_BUILD_JOBS" => "1" }.merge(env)
  if command == "fail"
    got = Dir[File.join(copy, "src/bin/*.rs")].sort.map do |f|
      bin = File.basename(f, ".rs")
      out, status = Limit.both(*cargo, "build", "--offline", "--bin", bin, copy, env:)
      "#{bin}: #{status.success? ? "compiled\n" : first_error(out)}"
    end
    return got.join == File.read(want), got.join
  end
  allowed = Dir[File.join(copy, "**/build.rs")].any? ? ["--build-scripts"] : [] # ours, not from crates.io
  out, err, status = Limit.run(*cargo, command, "--offline", *allowed, copy, env:)
  # The order of the lines, and how long it took, are not the point.
  out = out.lines.grep(/^test .* \.\.\. /).sort.join if command == "test"
  said = want.sub(/out\z/, "err")
  err, said = settle(err.gsub(/^  compiling macros .*\n/, "")), File.exist?(said) ? File.read(said) : ""
  return false, difference(err, said) if command == "run" && status.success? && err != said
  return false, difference(out, File.read(want), "stdout") if command == "run" && status.success? && out != File.read(want)
  [status.success? && !out.empty? && out == File.read(want), "exit #{status.exitstatus}\n#{err}#{out}"]
end
