# What dev/ui and dev/miri-tests share: the programs in rustc's own repository, and how they say that they want to be compiled.
require_relative "reference"

VERSION = `rustc --version`.split[1]
SOURCE = File.join(MAIN, "target/rust-ui")

# Gets these folders of rustc's repository, as they were when the installed rustc was made, unless they are here already.
# With `here` it does not, and exits with 3.
def fetch(*folders, here:)
  note = File.join(SOURCE, "version")
  old = !(File.exist?(note) && File.read(note) == VERSION)
  return if !old && folders.all? { |f| File.directory?(File.join(SOURCE, f)) }
  if here
    puts "the tests of rustc #{VERSION} are not in #{SOURCE}; #{$PROGRAM_NAME} without -l fetches them"
    exit 3
  end
  if old
    FileUtils.rm_rf(SOURCE)
    system("git", "-c", "advice.detachedHead=false", "clone", "-q", "--depth", "1", "--filter=blob:none", "--sparse", "--branch", VERSION, "https://github.com/rust-lang/rust.git", SOURCE) &&
      system("git", "-C", SOURCE, "sparse-checkout", "set", "--no-cone", *folders.map { |f| "/#{f}/" }) or abort "cannot fetch rustc's tests"
    File.write(note, VERSION)
  else
    system("git", "-C", SOURCE, "sparse-checkout", "add", *folders.map { |f| "/#{f}/" }) or abort "cannot fetch rustc's tests"
  end
end

# What this machine is, in the words of only-x and ignore-x.
HOST = `rustc -vV`[/host: (.*)/, 1]
TRAITS = HOST.split("-") + [HOST, "64bit", "stable", "test"] + (HOST.include?("darwin") ? %w[macos apple unix] : []) + (HOST.include?("linux") ? %w[unix linux] : [])
CFGS = `rustc --print cfg`.lines(chomp: true)

# [["compile-flags", "-O"], ..]: the directives that hold for this revision.
def directives(src, revision = nil)
  src.scan(%r{^\s*//@\s*(?:\[([^\]]*)\])?\s*([\w-]+)(?::?[ \t]*(.*?))?[ \t]*$}).filter_map do |revs, name, value|
    [name, value] if revs.nil? || revs.split(",").map(&:strip).include?(revision)
  end
end

# One file and how to compile it, for either compiler.
class Unit
  attr_reader :path, :src, :edition, :name
  # For a program with crates of others: how rustc gets to know them, and what the plan says before the program itself.
  attr_accessor :externs, :crates, :names
  # Is only what stable rustc makes of it of interest? What is asked of a nightly one is mostly another way to do the same.
  class << self; attr_accessor :stable; end

  # `edition` is that of files that do not say.
  def initialize(path, revision = nil, macro: false, edition: "2015")
    @path, @revision = path, revision
    @src = File.read(path, encoding: "UTF-8").scrub
    @all = directives(@src, revision)
    @macro = macro || @src.match?(/^#!\[crate_type *= *"proc-macro"\]/)
    @edition = self["edition"].last&.then { |e| e[/\d{4}/] } || self["compile-flags"].join(" ")[/--edition[ =](\d{4})/, 1] || edition
    @name = @src[/^#!\[crate_name *= *"(\w+)"\]/, 1] || File.basename(path, ".rs").tr("-", "_")
  end

  def [](directive) = @all.filter_map { |n, v| v if n == directive }

  def flags
    @flags ||= self["compile-flags"].join(" ").split.then { |f| f.join("\0").gsub(/--edition[=\0]\d{4}/, "").gsub(/-([CZ])\0/, '-\1').split("\0").reject { |x| x.empty? || Unit.stable && x.start_with?("-Z") } } +
      (@revision ? ["--cfg", @revision, "-Aunexpected_cfgs"] : [])
  end

  def test? = flags.include?("--test")

  # => [[name to use, or nil if only `extern crate` finds it, unit], ..]
  def aux
    @aux ||= [["aux-build", false], ["proc-macro", true], ["aux-crate", false]].flat_map do |directive, macro|
      self[directive].map do |v|
        file = v.split("=").last.strip.sub(/^\w+:(?=\w)/, "")
        unit = Unit.new(File.join(@path[%r{.*/auxiliary(?=/)}] || File.join(File.dirname(@path), "auxiliary"), file), macro:)
        [v.include?("=") ? v.split("=").first.sub(/.*:/, "").strip : (unit.name if macro), unit]
      end
    end
  end

  def macro? = @macro
  def everything = [@src, @edition, flags, aux.map { |n, u| [n, u.everything] }]

  # What `-C name` or `-C name=yes` says, or nil.
  def codegen(name) = flags.join(" ").tr("_", "-")[/#{name}(=\w+)?/]&.then { |given| !given.match?(/=(no|n|off|false)$/) }

  def debug_assertions?
    given = codegen("debug-assertions")
    given.nil? ? !flags.join(" ").match?(/(^| )-O\b|opt-level=[^0]/) : given
  end

  def overflow_checks? = codegen("overflow-checks").then { |given| given.nil? ? debug_assertions? : given }

  # Is there anything to run? A program without a `main` is only accepted if it says that it is a library.
  def library? = !test? && (@macro || @src.match?(/^\s*#!\[crate_type\s*=/) || flags.join(" ").include?("--crate-type"))
  def does_nothing? = library? || (@src.gsub(%r{//.*|/\*.*?\*/}, "").match?(/\bfn main\(\)\s*\{\s*\}/) && !test?)

  # => what rustc has to say, or nil if all is well. `check`: without making a program of it.
  def rustc(dir, out, main: true, check: false)
    externs = aux.flat_map do |name, u|
      kind = u.macro? ? "proc-macro" : "rlib"
      file = File.join(dir, u.macro? ? "lib#{u.name}.#{RbConfig::CONFIG["host_os"].include?("darwin") ? "dylib" : "so"}" : "lib#{u.name}.rlib")
      err = u.rustc(dir, file, main: false) unless File.exist?(file)
      return err if err
      name ? ["--extern", "#{name}=#{file}"] : []
    end
    type = main ? [] : ["--crate-type", @macro ? "proc-macro" : "rlib", "--crate-name", @name]
    type += ["--extern", "proc_macro"] if @macro
    _, err, status = Comparison.run("rustc", "--edition", @edition, "-A", "warnings", *flags, *type, *(["--emit", "metadata"] if check), *externs, *@externs, "-L", dir, @path, "-o", out)
    return err if status != 0
    "it makes no program" if main && !check && !File.executable?(out)
  end

  def cfgs = flags.flat_map { |f| f.split(/(?<=\A--cfg)=/) }.each_cons(2).filter_map { |a, b| b if a == "--cfg" } + (test? ? ["test"] : [])

  # Adds this and what it needs to the plan; => its number.
  def plan(lines, seen, dir)
    seen[@path] ||= begin
      deps = aux.map { |name, u| [name || u.name, u.plan(lines, seen, dir)] }
      # `extern crate` also finds what was built before, by way of `-L`.
      built = lines.grep(/\Acrate /).map.with_index { |l, i| [l.split[1], i] }
      deps += (@names || {}).to_a # what cargo calls them here
      deps += built.reject { |n, i| deps.any? { |name, at| name == n || at == i } }
      path = @path
      if @macro && !test? # (its own tests do not go by way of a macro)
        path = File.join(dir, "#{File.basename(dir)}.#{@name}.macro.rb")
        own = CFGS.map { |c| "cfg #{c}" }
        host = {}
        ours = aux.map { |name, u| [name || u.name, u.plan(own, host, dir)] }
        own.push("crate #{@name} #{@edition} #{@path}", *cfgs.map { |c| "cfg #{c}" }, *ours.map { |n, i| "dep #{n} #{i}" }, "proc-macro")
        err = Unit.flame_fusion(own, path, []) and throw :failed, err
        deps = []
      end
      lines.push("crate #{@name} #{@edition} #{path}", *cfgs.map { |c| "cfg #{c}" }, *deps.map { |n, i| "dep #{n} #{i}" })
      lines << "overflow-checks #{overflow_checks? ? "on" : "off"}"
      lines << "proc-macro" if @macro
      lines.count { |l| l.start_with?("crate ") } - 1
    end
  end

  def self.flame_fusion(lines, out, options)
    File.write("#{out}.plan", lines.join("\n") + "\n")
    _, err, status = Comparison.run(NATIVE, "--plan", *options, "#{out}.plan", "-o", out, limit: 20)
    err if status != 0
  end

  def flame_fusion(out)
    dir = out.delete_suffix(".rb")
    FileUtils.mkdir_p(dir)
    if @macro && !test?
      err = catch(:failed) { plan([], {}, dir) && nil }
      FileUtils.mv(File.join(dir, "#{File.basename(dir)}.#{@name}.macro.rb"), out) unless err
      return err
    end
    lines = CFGS.reject { |c| c == "debug_assertions" }.map { |c| "cfg #{c}" }
    lines.map! { |l| l.sub('panic="unwind"', 'panic="abort"') } if flags.include?("-Cpanic=abort")
    lines << "cfg debug_assertions" if debug_assertions?
    lines.concat(@crates || [])
    catch(:failed) do
      plan(lines, {}, dir)
      lines << "test" if test?
      Unit.flame_fusion(lines, out, (overflow_checks? ? [] : ["--unchecked"]) + (flags & ["-g"]))
    end
  end
end
