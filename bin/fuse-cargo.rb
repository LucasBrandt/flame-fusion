# frozen_string_literal: true

# Cargo packages for Flame Fusion. Reads Cargo.toml and Cargo.lock, works out which crates at which
# versions with which features make up a program, downloads what is missing from crates.io, and
# hands the compiler a plan. Needs only Ruby.
#
# What it downloads is data: checked against the index's sha256, unpacked by a reader that writes
# plain files below one directory and nothing else, and never run while compiling. The exceptions
# are build scripts, and only if you say --build-scripts, and macro crates that come from crates.io or
# use something that does, and only if you say --build-code, which allows both.
require "digest"
require "etc"
require "fileutils"
require "io/console"
require "json"
require "open3"
require "rbconfig"
require "strscan"
require "zlib"

# What is going on. On a terminal the last line says what is being waited for, and for how long, so that nobody thinks
# that it hangs.
module Say
  @lock = Mutex.new
  @now = {}

  def self.clock = Process.clock_gettime(Process::CLOCK_MONOTONIC)

  def self.line(text) = @lock.synchronize { wipe; warn text }

  # `start` is said right away where nobody can see the clock, `done` at the end where they can.
  def self.during(what, start: nil, done: nil)
    line("  #{start}") if start && !$stderr.tty?
    since = clock
    @lock.synchronize { @now[what] = since }
    @ticker ||= Thread.new { loop { sleep 0.5; tick } } if $stderr.tty?
    yield
  ensure
    @lock.synchronize { @now.delete(what); wipe }
    line(format("  %s in %.1f s", done, clock - since)) if done && $stderr.tty? && !$!
  end

  def self.tick
    @lock.synchronize do
      what, since = @now.min_by(&:last)
      next wipe unless what && clock - since > 0.8
      more = @now.size > 1 ? " and #{@now.size - 1} more" : ""
      text = "  #{what}#{more}: #{(clock - since).round} s"
      width = $stderr.winsize[1] rescue 0
      $stderr.print "\r\e[K", text[0, (width > 20 ? width : 80) - 1]
      @shown = true
    end
  end

  def self.wipe
    $stderr.print "\r\e[K" if @shown
    @shown = false
  end
end

USAGE = <<~TEXT
  usage: fuse-cargo COMMAND [options] [path to a package or its Cargo.toml] [-- arguments]

    build     compile to Ruby: into target/flame-fusion/, or wherever -o says
    run       build, then run
    test      build every test target with --test, then run them; arguments go to the runner
    plan      print what the compiler would be told
    fetch     only download

    -o FILE                 where to write the Ruby (- for stdout)
    -p, --package NAME      one member of a workspace
    --bin NAME, --example NAME, --lib, --test NAME, --tests, --bins
    --features A,B          --all-features, --no-default-features
    --build-scripts         allow build.rs of this package and its dependencies to run
    --build-code            allow that, and procedural macros from crates.io, which are
                            programs that run while yours is compiled, too
    --offline               never touch the network
    -r, --release           integers that overflow wrap around, and whatever else the release
                            profile says about that. It does not get any faster.
    --keep-going            leave code that cannot be compiled to fail when it runs
TEXT

class Stop < StandardError; end

def stop(msg) = raise(Stop, msg)

# ---- TOML ----

class Toml
  def self.read(path) = new(File.read(path, encoding: "UTF-8")).parse

  def initialize(text)
    @s = StringScanner.new(text.delete_prefix("\u{feff}").gsub("\r\n", "\n"))
  end

  def parse
    root = {}
    here = root
    blank
    until @s.eos?
      if @s.skip(/\[\[/)
        path = keys
        @s.skip(/[ \t]*\]\]/) or bad
        list = dig(root, path[0..-2])[path.last] ||= []
        list << (here = {})
      elsif @s.skip(/\[/)
        path = keys
        @s.skip(/[ \t]*\]/) or bad
        here = dig(root, path)
      else
        pair(here)
      end
      @s.skip(/[ \t]*(#[^\n]*)?/)
      @s.eos? || @s.skip(/\n/) or bad
      blank
    end
    root
  end

  private

  def bad = stop("line #{@s.string[0...@s.charpos].count("\n") + 1} of a TOML file makes no sense: #{@s.rest[0, 30].inspect}")
  def blank = @s.skip(/(?:\s+|#[^\n]*)*/)

  def dig(from, path)
    path.reduce(from) do |t, k|
      t = t[k] ||= {}
      t.is_a?(Array) ? t.last : t
    end
  end

  def keys
    out = []
    loop do
      @s.skip(/[ \t]*/)
      out << (@s.check(/["']/) ? string : @s.scan(/[A-Za-z0-9_-]+/) || bad)
      @s.skip(/[ \t]*/)
      break out unless @s.skip(/\./)
    end
  end

  def pair(table)
    path = keys
    @s.skip(/[ \t]*=[ \t]*/) or bad
    dig(table, path[0..-2])[path.last] = value
  end

  def value
    if @s.check(/["']/) then string
    elsif @s.skip(/\[/)
      out = []
      loop do
        blank
        break out if @s.skip(/\]/)
        out << value
        blank
        @s.skip(/,/)
      end
    elsif @s.skip(/\{/)
      out = {}
      loop do
        blank
        break out if @s.skip(/\}/)
        pair(out)
        blank
        @s.skip(/,/)
      end
    elsif @s.skip(/true\b/) then true
    elsif @s.skip(/false\b/) then false
    elsif @s.scan(/\d{4}-\d\d-\d\d([Tt ]\d\d:\d\d:\d\d[^\s,\]}]*)?|\d\d:\d\d:\d\d[^\s,\]}]*/) then @s.matched
    elsif @s.scan(/[+-]?(0x[\h_]+|0o[0-7_]+|0b[01_]+)/) then Integer(@s.matched)
    elsif @s.scan(/[+-]?(inf|nan)/) then @s.matched
    elsif @s.scan(/[+-]?\d[\d_]*(\.[\d_]+)?([eE][+-]?\d+)?/)
      text = @s.matched.delete("_")
      text.match?(/[.eE]/) ? text.to_f : text.to_i
    else bad
    end
  end

  def string
    if @s.skip(/'''\n?/) then (@s.scan_until(/'''/) || bad).delete_suffix("'''")
    elsif @s.skip(/'/) then (@s.scan_until(/'/) || bad).chop
    elsif @s.skip(/"""\n?/)
      text = +""
      text << (@s.scan(/[^"\\]+/) || (@s.skip(/\\[ \t]*\n\s*/) ? "" : escape || @s.getch || bad)) until @s.skip(/"""/)
      text
    else
      @s.skip(/"/)
      text = +""
      text << (@s.scan(/[^"\\\n]+/) || escape || bad) until @s.skip(/"/)
      text
    end
  end

  def escape
    return unless @s.skip(/\\/)
    return [@s[1].hex].pack("U") if @s.scan(/u(\h{4})/) || @s.scan(/U(\h{8})/)
    c = @s.getch
    { "n" => "\n", "t" => "\t", "r" => "\r", "b" => "\b", "f" => "\f", "e" => "\e" }[c] || c
  end
end

# ---- versions ----

class Version
  include Comparable
  attr_reader :nums, :pre, :text

  def initialize(text)
    @text = text
    m = text.match(/\A(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?\z/) or stop("`#{text}` is not a version")
    @nums, @pre = m[1..3].map(&:to_i), (m[4] || "").split(".")
  end

  def <=>(other)
    c = nums <=> other.nums
    return c unless c == 0
    return 0 if pre == other.pre
    return pre.empty? ? 1 : -1 if pre.empty? || other.pre.empty?
    pre.zip(other.pre).each do |a, b|
      return 1 if b.nil?
      x, y = [a, b].map { |p| p.match?(/\A\d+\z/) ? [0, p.to_i] : [1, p] }
      c = x <=> y
      return c unless c == 0
    end
    pre.size <=> other.pre.size
  end

  def to_s = text

  # Versions of one family can stand in for each other, so a program holds only one of them.
  def family = nums[0..(nums.index { |n| n > 0 } || 2)]
end

# A requirement as Cargo reads it: `1.2` means ^1.2, commas mean "and".
class Req
  attr_reader :text

  def initialize(text)
    @text = text
    @parts = text.split(",").map(&:strip).reject { |p| p.empty? || p == "*" }.map do |p|
      m = p.match(/\A(=|>=|<=|>|<|~|\^)?\s*v?(\d+)(?:\.(\d+|[*xX]))?(?:\.(\d+|[*xX]))?(?:-([0-9A-Za-z.-]+))?(?:\+\S*)?\z/) or stop("`#{text}` is not a version requirement")
      nums = m[2..4].map { |n| n&.match?(/\A\d+\z/) ? n.to_i : nil }
      wild = m[3..4].any? { |n| n && !n.match?(/\A\d+\z/) }
      [m[1] || (wild ? "=" : "^"), nums, m[5]]
    end
  end

  def match?(version)
    return false unless @parts.all? { |op, nums, pre| part?(op, nums, pre, version) }
    # A pre-release only matches a requirement that mentions one of the same version.
    version.pre.empty? || @parts.any? { |_, nums, pre| pre && nums == version.nums }
  end

  private

  def part?(op, nums, pre, v)
    low = Version.new(nums.map { |n| n || 0 }.join(".") + (pre ? "-#{pre}" : ""))
    given = nums.compact
    same = ->(n) { v.nums[0...n] == given[0...n] }
    case op
    when "=" then given.size == 3 ? v.nums == given && v.pre == low.pre : same[given.size]
    when ">=" then v >= low
    when "<" then v < low
    when ">" then given.size == 3 ? v > low : (v.nums[0...given.size] <=> given) == 1
    when "<=" then given.size == 3 ? v <= low : (v.nums[0...given.size] <=> given) != 1
    when "~" then v >= low && same[[given.size, 2].min]
    else v >= low && same[(given.index { |n| n > 0 } || given.size - 1) + 1]
    end
  end
end

# ---- cfg ----

# What rustc would answer here. The same list as host_cfgs in src/main.rs.
module Cfg
  OSES = { "darwin" => "macos", "linux" => "linux", "mswin" => "windows", "mingw" => "windows", "freebsd" => "freebsd" }.freeze
  ARCHES = { "arm64" => "aarch64", "aarch64" => "aarch64", "x86_64" => "x86_64", "x64" => "x86_64" }.freeze

  FEATURES = {
    %w[macos aarch64] => "aes crc dit dotprod dpb dpb2 fcma fhm flagm fp16 frintts jsconv lor lse neon paca pacg pan pmuv3 ras rcpc rcpc2 rdm sb sha2 sha3 ssbs vh",
    "aarch64" => "neon",
    %w[macos x86_64] => "cmpxchg16b fxsr sse sse2 sse3 sse4.1 ssse3 x87",
    "x86_64" => "fxsr sse sse2 x87",
  }.freeze

  def self.host
    @host ||= begin
      os = OSES.find { |k, _| RbConfig::CONFIG["host_os"].include?(k) }&.last || "linux"
      arch = ARCHES.find { |k, _| RbConfig::CONFIG["host_cpu"].include?(k) }&.last || "x86_64"
      family = os == "windows" ? "windows" : "unix"
      env = { "linux" => "gnu", "windows" => "msvc" }[os] || ""
      vendor = { "macos" => "apple", "windows" => "pc" }[os] || "unknown"
      facts = { "os" => os, "arch" => arch, "family" => family, "env" => env, "abi" => "", "vendor" => vendor, "pointer_width" => "64", "endian" => "little" }
      atomics = ["8", "16", "32", "64", *("128" if arch == "aarch64"), "ptr"]
      [family, "panic=\"unwind\"", *facts.map { |k, v| "target_#{k}=\"#{v}\"" }, *atomics.map { |n| "target_has_atomic=\"#{n}\"" }, *(FEATURES[[os, arch]] || FEATURES[arch]).split.map { |n| "target_feature=\"#{n}\"" }]
    end
  end

  def self.value(name) = host.filter_map { |c| c[/\A#{name}="(.*)"\z/, 1] }.first

  def self.triple
    arch, os = value("target_arch"), value("target_os")
    { "macos" => "#{arch}-apple-darwin", "linux" => "#{arch}-unknown-linux-gnu", "windows" => "#{arch}-pc-windows-msvc" }[os] || "#{arch}-unknown-#{os}"
  end

  # The key of [target.KEY.dependencies]: cfg(...) or a triple.
  def self.match?(key)
    return key == triple unless key =~ /\Acfg\((.*)\)\z/m
    holds?($1.scan(/"[^"]*"|[A-Za-z_][\w-]*|[(),=]/))
  end

  def self.holds?(words)
    name = words.shift
    if words.first == "("
      words.shift
      each = []
      until words.first == ")"
        each << holds?(words)
        words.shift if words.first == ","
      end
      words.shift
      return { "all" => each.all?, "any" => each.any?, "not" => !each[0] }[name]
    end
    if words.first == "="
      words.shift
      return host.include?("#{name}=#{words.shift}")
    end
    name == "true" || host.include?(name)
  end
end

# ---- the registry ----

module Registry
  # Says what kind of program is asking and nothing about whose, or what for.
  AGENT = "crates-index-reader"
  LIMIT = 200 << 20 # unpacked bytes

  class << self
    attr_accessor :offline
  end

  def self.cache = @cache ||= ENV["FLAME_FUSION_HOME"] || File.join(ENV["XDG_CACHE_HOME"] || File.expand_path("~/.cache"), "flame-fusion")
  def self.cargo_home = ENV["CARGO_HOME"] || File.expand_path("~/.cargo")

  # The whole request: a path made of a crate's public name, and these headers.
  def self.headers(tag = nil) = { "User-Agent" => AGENT, "Accept" => "*/*", **(tag ? { "If-None-Match" => tag } : {}) }

  Answer = Struct.new(:code, :body, :etag)

  def self.get(host, path, tag = nil)
    stop "https://#{host}#{path} is needed, but --offline was given" if offline
    tls? ? get_ruby(host, path, tag) : get_curl(host, path, tag)
  rescue Stop
    raise
  rescue StandardError => e # (whichever library it came from may not even be loaded)
    stop "cannot download https://#{host}#{path}: #{e.message}"
  end

  def self.tls?
    return @tls unless @tls.nil?
    require "net/http"
    require "openssl"
    @tls = true
  rescue LoadError
    @tls = false # a Ruby built without OpenSSL, or one that has lost it
  end

  def self.get_ruby(host, path, tag)
    @conns ||= {}
    http = @conns[host] ||= Net::HTTP.start(host, 443, use_ssl: true, open_timeout: 20, read_timeout: 60)
    res = http.get(path, headers(tag))
    Answer.new(res.code, res.body, res["etag"])
  rescue OpenSSL::SSL::SSLError => e
    stop "cannot download https://#{host}#{path}: #{e.message}"
  end

  # -q: whatever the user's own curlrc adds to a request is none of the server's business.
  def self.get_curl(host, path, tag)
    require "tmpdir"
    Dir.mktmpdir do |dir|
      head, body = File.join(dir, "head"), File.join(dir, "body")
      cmd = ["curl", "-q", "-sS", "--proto", "=https", "--connect-timeout", "20", "--max-time", "120", "-D", head, "-o", body, "-w", "%{http_code}"]
      headers(tag).each { |k, v| cmd += ["-H", "#{k}: #{v}"] }
      code, err, status = Open3.capture3(*cmd, "https://#{host}#{path}")
      stop "cannot download https://#{host}#{path}: #{err.strip}" unless status.success?
      Answer.new(code, File.exist?(body) ? File.binread(body) : "", File.read(head)[/^etag:\s*(.*?)\r?$/i, 1])
    end
  rescue Errno::ENOENT
    stop "this Ruby has no working OpenSSL and there is no curl, so nothing can be downloaded"
  end

  def self.check_name(name)
    name.match?(/\A[A-Za-z][A-Za-z0-9_-]*\z/) or stop("`#{name}` is not a crate name")
    name
  end

  # Every published version of a crate, from the sparse index.
  def self.versions(name)
    @versions ||= {}
    @versions[name] ||= begin
      low = check_name(name).downcase
      path = case low.size
             when 1, 2 then "#{low.size}/#{low}"
             when 3 then "3/#{low[0]}/#{low}"
             else "#{low[0, 2]}/#{low[2, 2]}/#{low}"
             end
      file = File.join(cache, "index", path)
      refresh(name, path, file) unless File.exist?(file) && (offline || Time.now - File.mtime(file) < 600)
      File.read(file, encoding: "UTF-8").lines.map { |l| JSON.parse(l) }.select { |e| (e["v"] || 1) <= 2 }
    end
  end

  def self.refresh(name, path, file)
    tag = File.exist?(file) && File.exist?("#{file}.etag") ? File.read("#{file}.etag") : nil
    res = get("index.crates.io", "/#{path}", tag)
    case res.code
    when "200"
      FileUtils.mkdir_p(File.dirname(file))
      File.binwrite(file, res.body)
      File.write("#{file}.etag", res.etag) if res.etag
    when "304" then FileUtils.touch(file)
    when "404", "410", "451" then stop "no crate called `#{name}` on crates.io"
    else stop "the crates.io index answered #{res.code} for `#{name}`"
    end
  end

  # The directory with a crate's source.
  def self.source(name, version, checksum = nil)
    dir = "#{check_name(name)}-#{version}"
    here = File.join(cache, "src", dir)
    return here if File.exist?(File.join(here, ".unpacked"))
    cargo = Dir[File.join(cargo_home, "registry/src/*crates.io*/#{dir}")].find { |d| File.exist?(File.join(d, "Cargo.toml")) }
    return cargo if cargo
    entry = versions(name).find { |e| e["vers"].split("+")[0] == version.to_s.split("+")[0] } or stop("`#{name}` has no version #{version}")
    want = entry["cksum"]
    stop "Cargo.lock and the crates.io index disagree about the checksum of #{name} #{version}" if checksum && checksum != want
    file = File.join(cache, "crates", "#{dir}.crate")
    unless File.exist?(file) && Digest::SHA256.file(file).hexdigest == want
      Say.line("  downloading #{name} #{version}")
      res = get("static.crates.io", "/crates/#{name}/#{dir}.crate")
      stop "crates.io answered #{res.code} for #{name} #{version}" unless res.code == "200"
      stop "#{name} #{version} does not match its checksum; not using it" unless Digest::SHA256.hexdigest(res.body) == want
      FileUtils.mkdir_p(File.dirname(file))
      File.binwrite(file, res.body)
    end
    unpack(file, dir, here)
    here
  end

  # Regular files only, all of them below `dir`, whatever the archive says.
  def self.unpack(file, dir, target)
    fresh = "#{target}.#{Process.pid}"
    FileUtils.rm_rf(fresh)
    total = 0
    each_file(file) do |name, body|
      parts = name.split("/").reject { |p| p.empty? || p == "." }
      odd = name.start_with?("/") || parts.shift != dir || parts.empty? || parts.any? { |p| p == ".." || p.match?(/[\0-\x1f\\:]/) }
      stop "#{File.basename(file)} contains the path #{name.inspect}; refusing to unpack it" if odd
      total += body.bytesize
      stop "#{File.basename(file)} unpacks to more than #{LIMIT >> 20} MB; refusing" if total > LIMIT
      path = File.join(fresh, *parts)
      FileUtils.mkdir_p(File.dirname(path))
      File.open(path, File::WRONLY | File::CREAT | File::EXCL | File::BINARY, 0o644) { |f| f.write(body) }
    end
    File.write(File.join(fresh, ".unpacked"), "")
    FileUtils.rm_rf(target)
    File.rename(fresh, target)
  ensure
    FileUtils.rm_rf(fresh) if fresh
  end

  # The regular files of a .tar.gz. Links, devices and directories are passed over.
  def self.each_file(file)
    Zlib::GzipReader.open(file) do |gz|
      long = nil
      while (head = gz.read(512)) && head.size == 512 && head.count("\0") < 512
        size = head[124, 12][/[0-7]+/].to_i(8)
        stop "#{File.basename(file)} holds a file larger than #{LIMIT >> 20} MB; refusing" if size > LIMIT
        body = size > 0 ? gz.read(size) : ""
        gz.read(-size % 512) if size % 512 != 0
        case head[156]
        when "L" then long = body.unpack1("Z*")
        when "x" then long = body[/^\d+ path=(.*)$/, 1] || long
        when "g" then next
        else
          prefix = head[257, 5] == "ustar" ? head[345, 155].unpack1("Z*") : ""
          name = long || [prefix, head[0, 100].unpack1("Z*")].reject(&:empty?).join("/")
          long = nil
          yield name.dup.force_encoding("UTF-8"), body if ["0", "\0"].include?(head[156])
        end
      end
    end
  end
end

# ---- packages ----

Dep = Struct.new(:key, :name, :req, :path, :optional, :defaults, :features, :kind, :git, keyword_init: true) do
  def extern = key.tr("-", "_")
end

Target = Struct.new(:kind, :name, :path, :harness, :tested, :needs, :edition, :proc_macro, keyword_init: true)

class Package
  SECTIONS = { "dependencies" => :normal, "dev-dependencies" => :dev, "dev_dependencies" => :dev, "build-dependencies" => :build, "build_dependencies" => :build }.freeze
  attr_reader :dir, :name, :version, :edition, :deps, :features, :workspace, :targets, :from_registry

  def self.load(dir, from_registry: false)
    @loaded ||= {}
    @loaded[File.expand_path(dir)] ||= new(File.expand_path(dir), from_registry)
  end

  def initialize(dir, from_registry)
    @dir, @from_registry = dir, from_registry
    @data = Toml.read(File.join(dir, "Cargo.toml"))
    @workspace = from_registry ? nil : find_workspace
    package = @data["package"] || @data["project"] or stop("#{dir}/Cargo.toml describes no package; name a member with --package")
    @package = package.to_h { |k, v| [k, v.is_a?(Hash) && v["workspace"] ? @workspace&.dig("workspace", "package", k) : v] }
    @name = @package["name"] or stop("the package in #{dir} has no name")
    @version = Version.new(@package["version"] || "0.0.0")
    @edition = (@package["edition"] || 2015).to_i
    @features = (@data["features"] || {}).dup
    @deps = []
    collect_deps(@data)
    elsewhere = []
    (@data["target"] || {}).each do |key, table|
      Cfg.match?(key) ? collect_deps(table) : elsewhere.concat(SECTIONS.keys.flat_map { |s| (table[s] || {}).keys })
    end
    # An optional dependency is a feature of its own, unless something says `dep:` about it.
    named = @features.values.flatten.filter_map { |f| f[/\Adep:(.*)/, 1] }
    @deps.select { |d| d.optional && !named.include?(d.key) }.each { |d| @features[d.key] ||= ["dep:#{d.key}"] }
    # Another platform's dependencies can be mentioned as features here too; they do nothing.
    elsewhere.each { |key| @features[key] ||= [] }
    find_targets
  end

  def [](key) = @package[key]
  def id = "#{name} #{version}"
  def lib = targets.find { |t| t.kind == :lib }

  def build_script
    return nil if @package["build"] == false
    file = File.join(dir, @package["build"].is_a?(String) ? @package["build"] : "build.rs")
    File.exist?(file) ? file : nil
  end

  private

  def find_workspace
    return @data.merge("dir" => dir) if @data["workspace"]
    if (up = @data.dig("package", "workspace"))
      return Toml.read(File.join(dir, up, "Cargo.toml")).merge("dir" => File.join(dir, up))
    end
    at = dir
    until at == File.dirname(at)
      at = File.dirname(at)
      file = File.join(at, "Cargo.toml")
      next unless File.exist?(file)
      data = Toml.read(file)
      return data.merge("dir" => at) if data["workspace"]
    end
    nil
  end

  def collect_deps(table)
    SECTIONS.each do |section, kind|
      (table[section] || {}).each do |key, spec|
        spec = { "version" => spec } if spec.is_a?(String)
        base = dir
        if spec["workspace"]
          shared = @workspace&.dig("workspace", "dependencies", key) or stop("#{name}: the workspace has no dependency `#{key}`")
          shared = { "version" => shared } if shared.is_a?(String)
          base = @workspace["dir"]
          spec = shared.merge(spec) { |k, a, b| k == "features" ? a + b : b }
        end
        @deps << Dep.new(
          key:, name: spec["package"] || key, req: Req.new(spec["version"] || "*"), kind:,
          path: !from_registry && spec["path"] ? File.expand_path(spec["path"], base) : nil,
          git: !from_registry && spec["git"], optional: spec["optional"] || false,
          defaults: spec.fetch("default-features", spec.fetch("default_features", true)), features: spec["features"] || []
        )
      end
    end
  end

  def find_targets
    @targets = []
    lib = @data["lib"] || {}
    path = File.join(dir, lib["path"] || "src/lib.rs")
    if File.exist?(path)
      macro = lib["proc-macro"] || lib["proc_macro"] || (lib["crate-type"] || []).include?("proc-macro")
      add_target(:lib, (lib["name"] || name).tr("-", "_"), path, lib, macro)
    end
    main = File.join(dir, "src/main.rs")
    { bin: ["src/bin", "autobins"], example: ["examples", "autoexamples"], test: ["tests", "autotests"] }.each do |kind, (folder, auto)|
      listed = (@data[kind.to_s] || []).to_h { |t| [t["name"], t] }
      found = {}
      if @package[auto] != false
        found[name] = main if kind == :bin && File.exist?(main)
        Dir[File.join(dir, folder, "*.rs")].sort.each { |f| found[File.basename(f, ".rs")] = f }
        Dir[File.join(dir, folder, "*/main.rs")].sort.each { |f| found[File.basename(File.dirname(f))] = f }
      end
      # A file listed under another name is that target, not one more.
      paths = listed.values.filter_map { |t| t["path"] && File.join(dir, t["path"]) }
      found.reject! { |n, f| !listed[n] && paths.include?(f) }
      listed.each do |n, t|
        guess = [File.join(dir, folder, "#{n}.rs"), (main if kind == :bin)].compact.find { |f| File.exist?(f) }
        found[n] = t["path"] ? File.join(dir, t["path"]) : found[n] || guess
      end
      found.compact.each { |n, file| add_target(kind, n, file, listed[n] || {}) }
    end
  end

  def add_target(kind, name, path, spec, macro = false)
    harness, tested = %w[harness test].map { |k| spec.fetch(k, true) }
    @targets << Target.new(kind:, name:, path:, harness:, tested:, needs: spec["required-features"] || [], edition: (spec["edition"] || edition).to_i, proc_macro: macro)
  end
end

# ---- resolving ----

# Chooses one version for every requirement: what Cargo.lock says, else the newest that fits, with
# versions of one semver family shared, and going back on a choice that leads nowhere.
class Resolver
  def initialize(lock)
    @lock = lock
    @on = Hash.new { |h, k| h[k] = [] } # optional dependencies known to be in use
  end

  attr_reader :on

  # The package an edge of the graph leads to.
  def self.find(picks, dep)
    return Package.load(dep.path) if dep.path
    picks.values.select { |p| p.from_registry && p.name == dep.name && dep.req.match?(p.version) }.max_by(&:version)
  end

  def run(name, deps)
    solve(deps.map { |d| [name, d] }, {}) or stop("no set of versions satisfies every dependency#{": #{@why}" if @why}")
  end

  private

  def solve(todo, picks)
    return picks if todo.empty?
    (from, dep), *rest = todo
    stop "#{from} depends on `#{dep.name}` from git; only crates.io and local paths work" if dep.git && !dep.path
    if dep.path
      key = "path #{dep.path}"
      return solve(rest, picks) if picks[key]
      p = Package.load(dep.path)
      return solve(rest + wanted(p), picks.merge(key => p))
    end
    return solve(rest, picks) if Resolver.find(picks, dep)
    options = candidates(dep)
    @why ||= "nothing on crates.io matches #{dep.name} #{dep.req.text}, wanted by #{from}" if options.empty?
    options.each do |v|
      key = "#{dep.name} #{v.family.join(".")}"
      if picks[key]
        @why = "#{from} wants #{dep.name} #{dep.req.text}, but #{picks[key].version} is already in use"
        next
      end
      sum = locked(dep).find { |e| e["version"] == v.text }&.[]("checksum")
      p = Package.load(Registry.source(dep.name, v, sum), from_registry: true)
      found = solve(rest + wanted(p), picks.merge(key => p))
      return found if found
    end
    nil
  end

  def locked(dep) = @lock[dep.name] || []

  def candidates(dep)
    fixed = locked(dep).map { |e| Version.new(e["version"]) }.select { |v| dep.req.match?(v) }.max
    return [fixed] if fixed
    Registry.versions(dep.name).reject { |e| e["yanked"] }.map { |e| Version.new(e["vers"]) }.select { |v| dep.req.match?(v) }.sort.reverse
  end

  def wanted(p) = p.deps.reject { |d| d.kind == :dev || (d.optional && !on[p.id].include?(d.key)) }.map { |d| [p.name, d] }
end

# Works out the features of every package, and with them which optional dependencies are used.
class Features
  attr_reader :on, :deps, :missing

  def initialize(picks)
    @picks = picks
    @on = Hash.new { |h, k| h[k] = {} }   # package id => features
    @deps = Hash.new { |h, k| h[k] = {} } # package id => keys of optional dependencies in use
    @later = Hash.new { |h, k| h[k] = [] } # features to turn on once a dependency is in use
    @seen = {}
    @missing = []
  end

  def visit(p, dev: false)
    return if @seen[p.id]
    @seen[p.id] = true
    p.deps.each { |d| edge(p, d) unless d.optional || (d.kind == :dev && !dev) }
  end

  def edge(p, d)
    to = Resolver.find(@picks, d)
    return @missing << [p, d] unless to
    visit(to)
    enable(to, "default") if d.defaults && to.features["default"]
    (d.features + @later["#{p.id}|#{d.key}"]).each { |f| enable(to, f) }
  end

  def enable(p, f)
    return if @on[p.id][f]
    p.features.key?(f) or f == "default" or stop("#{p.id} has no feature `#{f}`")
    @on[p.id][f] = true
    (p.features[f] || []).each { |x| switch(p, x) }
  end

  # One entry of a feature's list: other, dep:name, name/feature or name?/feature.
  def switch(p, x)
    return use(p, x[4..]) if x.start_with?("dep:")
    return enable(p, x) unless x.include?("/")
    key, f = x.split("/", 2)
    weak = key.end_with?("?")
    key = key.delete_suffix("?")
    deps = p.deps.select { |d| d.key == key && d.kind != :dev }
    if !weak && deps.any?(&:optional)
      use(p, key)
      enable(p, key) if p.features.key?(key)
    end
    @later["#{p.id}|#{key}"] << f
    deps.each { |d| (to = Resolver.find(@picks, d)) && enable(to, f) if active?(p, d) }
  end

  def use(p, key)
    return if @deps[p.id][key]
    @deps[p.id][key] = true
    p.deps.each { |d| edge(p, d) if d.key == key && d.optional && d.kind != :dev }
  end

  def active?(p, d) = !d.optional || @deps[p.id][d.key]
end

# ---- the plan ----

class Plan
  attr_reader :root

  def initialize(opts)
    @opts = opts
    dir = File.expand_path(opts[:path])
    dir = File.dirname(dir) if File.basename(dir) == "Cargo.toml"
    File.exist?(File.join(dir, "Cargo.toml")) or stop("there is no Cargo.toml in #{dir}. For a single file there is `fuse`; for help, fuse-cargo --help")
    @root = choose_member(dir)
    @graphs = {}
    @tasks = {}
    @one_at_a_time = Mutex.new
  end

  def home = root.workspace ? root.workspace["dir"] : root.dir
  def out_dir = File.join(home, "target", "flame-fusion")

  # Versions and features feed on each other: a feature can bring in a dependency, whose own
  # features count too. Repeat until nothing is missing.
  def graph(dev)
    @graphs[dev] ||= begin
      resolver = Resolver.new(lock)
      loop do
        deps = root.deps.select { |d| d.kind == :dev ? dev : !d.optional || resolver.on[root.id].include?(d.key) }
        picks = resolver.run(root.name, deps)
        f = Features.new(picks)
        f.visit(root, dev:)
        names = @opts[:all_features] ? root.features.keys : @opts[:features].dup
        names |= ["default"] if !@opts[:no_default] && root.features["default"]
        names.each { |n| f.switch(root, n) }
        break [picks, f] if f.missing.empty?
        before = resolver.on.sum { |_, v| v.size }
        f.missing.each { |p, d| resolver.on[p.id] |= [d.key] }
        f.deps.each { |id, keys| resolver.on[id] |= keys.keys }
        next if resolver.on.sum { |_, v| v.size } > before
        stop "cannot resolve #{f.missing[0][1].name}, wanted by #{f.missing[0][0].name}"
      end
    end
  end

  # What the profile says about how a program behaves. Tests, macros and build scripts unwind whatever it says.
  def profile(test)
    file = [home, root.dir].map { |d| File.join(d, "Cargo.toml") }.find { |f| File.exist?(f) }
    all = file && Toml.read(file)["profile"] || {}
    says = (@opts[:unchecked] ? ["release"] : ["dev", *("test" if test)]).map { |n| all[n] || {} }.reduce(:merge)
    { "debug-assertions" => !@opts[:unchecked], "overflow-checks" => !@opts[:unchecked], "debug" => !@opts[:unchecked] }.merge(says)
  end

  # The options for the compiler, with what the profile says about overflow, and about the lines in backtraces.
  def flags(test)
    says = profile(test)
    @opts[:flags] - ["--unchecked"] + (says["overflow-checks"] ? [] : ["--unchecked"]) + ([false, 0, "none"].include?(says["debug"]) ? [] : ["-g"])
  end

  # What cargo has in the environment of the programs it runs: about the package, and what its build script set.
  def run_env = package_env(@root).transform_values(&:to_s).merge(script_output(@root)[:env].except("OUT_DIR"))

  # The lines that describe one target and everything it needs.
  def lines(target, test: false)
    @picks, @features = graph(test || target.kind == :example)
    says = profile(test)
    prepare(test || target.kind == :example ? [:normal, :dev] : [:normal])
    fresh(says["debug-assertions"], aborts: !test && says["panic"] == "abort", says:) do
      deps = links(root, test || target.kind == :example ? [:normal, :dev] : [:normal])
      # A binary or an integration test also sees its own package's library.
      deps[root.lib.name] = add_lib(root) if target.kind != :lib && root.lib
      add(root, target, deps, test:)
    end
  end

  private

  def choose_member(dir)
    data = Toml.read(File.join(dir, "Cargo.toml"))
    want = @opts[:package]
    return Package.load(dir) if data["package"] && (!want || data["package"]["name"] == want)
    glob = ->(list) { (list || []).flat_map { |m| Dir[File.expand_path(m, dir)] }.select { |d| File.exist?(File.join(d, "Cargo.toml")) } }
    members = (glob[data.dig("workspace", "members")] - glob[data.dig("workspace", "exclude")]).map { |d| Package.load(d) }
    return members.find { |p| p.name == want } || stop("the workspace has no package `#{want}`") if want
    defaults = glob[data.dig("workspace", "default-members")]
    members = members.select { |p| defaults.include?(p.dir) } unless defaults.empty?
    programs = members.select { |p| p.targets.any? { |t| t.kind == :bin } }
    programs = members if programs.empty?
    programs.size == 1 ? programs[0] : stop("this workspace has several packages; pick one with --package: #{members.map(&:name).join(", ")}")
  end

  def lock
    @lock ||= begin
      file = [root.dir, home].map { |d| File.join(d, "Cargo.lock") }.find { |f| File.exist?(f) }
      list = file ? Toml.read(file)["package"] || [] : []
      list.select { |e| e["source"].to_s.include?("crates.io") }.group_by { |e| e["name"] }
    end
  end

  # Runs the block with an empty plan and returns the lines it wrote. Several threads may be at it, each at its own.
  # Nothing that is kept for other packages may depend on where this one is: no `root` then.
  def fresh(debug, aborts: false, says: {}, root: home)
    saved = [out, index, assumed]
    Thread.current[:says] = { "debug-assertions" => debug }.merge(says)
    Thread.current[:out], Thread.current[:index] = Cfg.host.map { |c| "cfg #{aborts && c == "panic=\"unwind\"" ? "panic=\"abort\"" : c}" }, {}
    out << "root #{root}" if root
    yield
    out
  ensure
    Thread.current[:out], Thread.current[:index], Thread.current[:says] = saved
  end

  def out = Thread.current[:out]
  def index = Thread.current[:index]
  def assumed = Thread.current[:says]

  # What takes a while is done once, and in a thread of its own.
  def task(kind, p, &work)
    @one_at_a_time.synchronize { @tasks[[kind, p.id]] ||= Thread.new(&work).tap { |t| t.report_on_exception = false } }
  end

  # Starts on the build scripts and the macros that the plan is going to ask for, all of them side by side.
  def prepare(kinds)
    first = root.deps.select { |d| kinds.include?(d.kind) && @features.active?(root, d) }.filter_map { |d| Resolver.find(@picks, d) }
    all = first.flat_map { |p| [p, *closure(p)] }.uniq
    all.each { |p| script(p) }
    all.each { |p| macros(p) if p.lib&.proc_macro }
  end

  def links(p, kinds)
    p.deps.select { |d| kinds.include?(d.kind) && @features.active?(p, d) }.to_h do |d|
      to = Resolver.find(@picks, d) or stop("#{p.name} needs #{d.name}, which was not resolved")
      to.lib or stop("#{p.name} depends on #{to.name}, which is not a library")
      [d.key == d.name ? to.lib.name : d.extern, add_lib(to)]
    end
  end

  def add_lib(p) = index[p.id] ||= p.lib.proc_macro ? add_macros(p) : add(p, p.lib, links(p, [:normal]))

  # A macro crate goes into the plan as the program it was compiled to.
  def add_macros(p)
    made = macros(p).value
    n = out.count { |l| l.start_with?("crate ") }
    out << "crate #{p.lib.name.tr("-", "_")} #{p.lib.edition} #{made[:path]}" << "proc-macro"
    out << "blocked #{made[:blocked].gsub("\n", "\\n")}" if made[:blocked]
    n
  end

  def macros(p)
    task(:macros, p) do
      { path: macro_program(p) }
    rescue Stop => e
      { path: p.lib.path, blocked: e.message }
    end
  end

  # Compiles a macro crate, unless the same sources have been through the same compiler before.
  def macro_program(p)
    from = downloaded(p)
    unless from.empty? || @opts[:build_code]
      what = p.from_registry ? "comes from crates.io" : "uses code from crates.io (#{from.map(&:id).join(", ")})"
      stop "#{p.id} has procedural macros, which are programs that run on this computer while yours is compiled, and it #{what}:\n  #{p.dir}\nLook at it, then allow it with --build-code."
    end
    text = fresh(true, root: p.from_registry ? nil : home) { add(p, p.lib, links(p, [:normal])) }.join("\n") + "\n"
    sum = Digest::SHA256.new
    sum << Compiler.digest << text
    dirs = [p, *closure(p)].uniq.flat_map { |x| [x.from_registry ? nil : x.dir, script_output(x)[:env]["OUT_DIR"]] }.compact
    dirs.each { |d| sources(d).each { |f| sum << f << "\0" << File.binread(f) << "\0" } }
    base = File.join(Registry.cache, "macros", "#{p.name}-#{p.version}-#{sum.hexdigest[0, 32]}")
    return "#{base}.rb" if File.exist?("#{base}.rb")
    FileUtils.mkdir_p(File.dirname(base))
    File.write("#{base}.plan", text)
    fresh = "#{base}.#{Process.pid}"
    Say.during("compiling macros of #{p.id} (only the first time)", start: "compiling macros of #{p.id} (only the first time)", done: "compiled macros of #{p.id}") do
      problems, status = Compiler.run("#{base}.plan", fresh)
      stop "the macro crate #{p.id} does not compile:\n#{problems}" unless status.success?
    end
    File.rename(fresh, "#{base}.rb")
    "#{base}.rb"
  ensure
    FileUtils.rm_f(fresh) if fresh.is_a?(String)
  end

  # Everything a package is compiled with, itself not included.
  def closure(p)
    p.deps.select { |d| d.kind == :normal && @features.active?(p, d) }.filter_map { |d| Resolver.find(@picks, d) }.flat_map { |x| [x, *closure(x)] }.uniq
  end

  def downloaded(p) = [p, *closure(p)].select(&:from_registry)

  # The files that can end up in a crate: all of them, short of what builds leave behind.
  def sources(dir)
    Dir.glob("**/*", base: dir).sort.reject { |f| f.start_with?("target/") }.map { |f| File.join(dir, f) }.select { |f| File.file?(f) }
  end

  # Is it part of the workspace? All packages below it are that `root` depends on, short of the excluded.
  def member?(p)
    return true if p == root
    return false if p.from_registry || !root.workspace || !p.dir.start_with?("#{home}/")
    (root.workspace.dig("workspace", "exclude") || []).none? { |e| "#{p.dir}/".start_with?("#{File.expand_path(e, home)}/") }
  end

  # Writes down one crate, and returns its number.
  def add(p, target, deps, test: false)
    built = script_output(p)
    n = out.count { |l| l.start_with?("crate ") }
    name = target.name.tr("-", "_")
    out << "crate #{name} #{target.edition} #{target.path}"
    out << "proc-macro" if target.proc_macro
    out << "test" if test
    # `[profile.dev.package.foo]`, or "*" for all that are not of the workspace.
    own = assumed["package"] || {}
    says = assumed.merge(own[p.name] || (own["*"] unless member?(p)) || {})
    out << "cfg debug_assertions" if says["debug-assertions"]
    out << "overflow-checks #{says["overflow-checks"] ? "on" : "off"}" if says["overflow-checks"] != assumed["overflow-checks"]
    # Libraries leave out their assembly and vector code for miri, which like Ruby can run neither.
    out << "cfg miri" if p.from_registry
    out << "blocked #{built[:blocked].gsub("\n", "\\n")}" if built[:blocked]
    @features.on[p.id].each_key { |f| out << "cfg feature=\"#{f}\"" }
    built[:cfg].each { |c| out << "cfg #{c}" }
    deps.each { |extern, i| out << "dep #{extern} #{i}" }
    env = package_env(p).merge("CARGO_CRATE_NAME" => name).merge(built[:env])
    env["CARGO_BIN_NAME"] = target.name if target.kind == :bin
    env.each { |k, v| out << "env #{k}=#{v.to_s.gsub("\n", "\\n")}" }
    n
  end

  def package_env(p)
    v = p.version
    { "CARGO_PKG_NAME" => p.name, "CARGO_PKG_VERSION" => v.text, "CARGO_PKG_VERSION_MAJOR" => v.nums[0], "CARGO_PKG_VERSION_MINOR" => v.nums[1],
      "CARGO_PKG_VERSION_PATCH" => v.nums[2], "CARGO_PKG_VERSION_PRE" => v.pre.join("."), "CARGO_PKG_AUTHORS" => (p["authors"] || []).join(":"),
      "CARGO_PKG_DESCRIPTION" => p["description"], "CARGO_PKG_HOMEPAGE" => p["homepage"], "CARGO_PKG_REPOSITORY" => p["repository"],
      "CARGO_PKG_LICENSE" => p["license"], "CARGO_PKG_RUST_VERSION" => p["rust-version"], "CARGO_PKG_LICENSE_FILE" => p["license-file"], "CARGO_PKG_README" => readme(p),
      "CARGO_MANIFEST_DIR" => p.dir, "CARGO_MANIFEST_PATH" => File.join(p.dir, "Cargo.toml"), **(p["links"] ? { "CARGO_MANIFEST_LINKS" => p["links"] } : {}) }
  end

  def readme(p)
    given = p["readme"]
    return given if given.is_a?(String)
    return if given == false
    %w[README.md README.txt README].find { |f| File.file?(File.join(p.dir, f)) } || (given && "README.md")
  end


  # What a package's build script had to say.
  def script_output(p) = script(p).value

  def script(p)
    task(:script, p) do
      file = p.build_script
      if !file then { cfg: [], env: {} }
      elsif @opts[:build_scripts]
        begin
          run_script(p, file)
        rescue Stop => e
          # Only a problem if the program turns out to need this crate.
          { cfg: [], env: {}, blocked: e.message }
        end
      else { cfg: [], env: {}, blocked: "#{p.id} has a build script, a program that wants to run on this computer before the crate is compiled:\n  #{file}\nLook at it, then allow it with --build-scripts, or --build-code if it is about procedural macros too." }
      end
    end
  end

  # A crate from crates.io never changes, so what its script made is kept for every package that uses it.
  def run_script(p, script)
    text = fresh(true, root: p.from_registry ? nil : home) do
      deps = links(p, [:build])
      out << "crate build_script_build #{p.edition} #{script}"
      @features.on[p.id].each_key { |f| out << "cfg feature=\"#{f}\"" }
      deps.each { |extern, i| out << "dep #{extern} #{i}" }
      package_env(p).each { |k, v| out << "env #{k}=#{v.to_s.gsub("\n", "\\n")}" }
    end.join("\n") + "\n"
    key = Digest::SHA256.hexdigest([Compiler.digest, Compiler.sum(File.join(__dir__, "fuse-rustc")), text, script_env(p, "")].inspect)
    dir = p.from_registry ? File.join(Registry.cache, "build", "#{p.name}-#{p.version}-#{key[0, 32]}") : File.join(out_dir, "build", "#{p.name}-#{p.version}")
    FileUtils.mkdir_p(File.join(dir, "out"))
    said = File.open(File.join(dir, ".lock"), File::RDWR | File::CREAT) do |lock|
      lock.flock(File::LOCK_EX)
      File.write(File.join(dir, "plan"), text)
      said_before(p, dir, key) || say_again(p, dir, key)
    end
    found = { cfg: [], env: { "OUT_DIR" => File.join(dir, "out") } }
    said.each_line(chomp: true) do |l|
      next unless l =~ /\Acargo::?([a-z-]+)=(.*?)\s*\z/
      case $1
      when "rustc-cfg" then found[:cfg] << $2.sub(/\A(\w+)\s*=\s*/, '\1=')
      when "rustc-env" then found[:env].store(*$2.split("=", 2))
      when "warning" then Say.line("warning: #{p.id}: #{$2}")
      when "error" then stop "#{p.id}: #{$2}"
      end
    end
    found
  end

  # What it printed the last time, if it would do the same again.
  def said_before(p, dir, key)
    said, was = %w[said stamp].map { |f| File.binread(File.join(dir, f)) rescue nil }
    said&.force_encoding("UTF-8") if was && was == script_stamp(p, dir, key, said.dup.force_encoding("UTF-8"))
  end

  def say_again(p, dir, key)
    program, notes = File.join(dir, "build.rb"), File.join(dir, "notes")
    FileUtils.rm_f(File.join(dir, "stamp"))
    said = Say.during("running the build script of #{p.id}") do
      problems, status = Compiler.run(File.join(dir, "plan"), program, notes:)
      stop "the build script of #{p.id} does not compile:\n#{problems}" unless status.success?
      said, err, status = Compiler.turn { Open3.capture3(script_env(p, dir), RbConfig.ruby, program, chdir: p.dir) }
      stop "the build script of #{p.id} failed:\n#{said}#{err}" unless status.success?
      said
    end
    File.binwrite(File.join(dir, "said"), said)
    File.binwrite(File.join(dir, "stamp"), script_stamp(p, dir, key, said))
    said
  end

  # Cargo's rule: a script runs again if a file or a variable that it named has changed, or, if it named no file, any
  # file of its package.
  def script_stamp(p, dir, key, said)
    files = said.scan(/^cargo::?rerun-if-changed=(.*?)\s*$/).map { |f,| File.expand_path(f, p.dir) }
    files = [p.dir] if files.empty? && !p.from_registry
    files = files.flat_map { |f| File.directory?(f) ? sources(f) : [f] }
    names = said.scan(/^cargo::?rerun-if-env-changed=(.*?)\s*$/).flatten
    [key, Compiler.used(File.join(dir, "notes")), *files.map { |f| "#{f} #{Compiler.sum(f)}" }, *names.map { |n| "#{n} #{ENV[n].inspect}" }].join("\n")
  end

  def script_env(p, dir)
    env = package_env(p).transform_values(&:to_s)
    env.merge!("OUT_DIR" => File.join(dir, "out"), "TARGET" => Cfg.triple, "HOST" => Cfg.triple, "PROFILE" => @opts[:unchecked] ? "release" : "debug", "OPT_LEVEL" => @opts[:unchecked] ? "3" : "0", "DEBUG" => (!@opts[:unchecked]).to_s, "NUM_JOBS" => "1", "RUSTC" => File.join(__dir__, "fuse-rustc"), "RUSTDOC" => File.join(__dir__, "fuse-rustdoc"),
      "CARGO_CFG_FEATURE" => @features.on[p.id].keys.sort.join(","), "CARGO_ENCODED_RUSTFLAGS" => "")
    env["CARGO_CFG_DEBUG_ASSERTIONS"] = "" if profile(false)["debug-assertions"]
    @features.on[p.id].each_key { |f| env["CARGO_FEATURE_#{f.upcase.tr("-", "_")}"] = "1" }
    Cfg.host.each do |c|
      key, value = c.split("=", 2)
      key = "CARGO_CFG_#{key.upcase}"
      env[key] = [env[key], (value || "").delete('"')].compact.join(",")
    end
    env
  end
end

module Compiler
  HOSTED = !ENV["FLAME_FUSION"]
  COMMAND = HOSTED ? [RbConfig.ruby, File.join(__dir__, "fuse")] : [File.expand_path(ENV["FLAME_FUSION"])]
  # It would start itself again to get this much stack.
  SETUP = HOSTED ? { "RUBY_THREAD_VM_STACK_SIZE" => "268435456", "RUBY_THREAD_MACHINE_STACK_SIZE" => "268435456" } : {}
  TURNS = SizedQueue.new((ENV["CARGO_BUILD_JOBS"] || Etc.nprocessors).to_i.clamp(1, 64))

  def self.digest = @digest ||= Digest::SHA256.file(COMMAND.last).hexdigest
  def self.sum(file) = File.file?(file) ? Digest::SHA256.file(file).hexdigest : "missing"

  # So many processes at a time and no more.
  def self.turn
    TURNS << true
    yield
  ensure
    TURNS.pop
  end

  # What it says, and its status. It leaves in `notes` which files and variables it looked at.
  def self.run(plan, out, flags = [], notes: nil)
    turn { Open3.capture2e(SETUP, *COMMAND, "--plan", plan, "-o", out, *(["--notes", notes] if notes), *flags) }
  end

  # The files and variables that went into something, as they are now.
  def self.used(notes)
    File.readlines(notes, chomp: true, encoding: "UTF-8").filter_map do |l|
      kind, what = l.split(" ", 2)
      case kind
      when "read" then "#{what} #{sum(what)}"
      when "env" then "#{what[/\A[^=]*/]} #{ENV[what[/\A[^=]*/]].inspect}"
      end
    end.join("\n")
  rescue SystemCallError
    "nothing is known"
  end

  # Compiles BASE.plan, unless the outcome is there already.
  def self.make(name, base, out, flags)
    notes, stamp = "#{base}.notes", "#{base}.stamp"
    now = -> { [digest, sum("#{base}.plan"), flags.inspect, ENV.select { |k, _| k.start_with?("FLAME_FUSION_") }.inspect, used(notes), sum(out)].join("\n") }
    keeps = !flags.include?("--keep-going") # what that has to say is said every time
    return ["", true] if keeps && File.exist?(stamp) && File.exist?(out) && File.binread(stamp) == now.().b
    FileUtils.rm_f(stamp)
    said, status = Say.during("compiling #{name}") { run("#{base}.plan", out, flags, notes:) }
    File.binwrite(stamp, now.()) if keeps && status.success? && said.empty?
    [said, status.success?]
  end
end

def options(args)
  o = { features: [], flags: [], rest: [], pick: [] }
  o[:rest] = args.slice!(args.index("--")..).drop(1) if args.include?("--")
  o[:command] = %w[build run test plan fetch].include?(args.first) ? args.shift : "build"
  while (a = args.shift)
    case a
    when "-o" then o[:out] = args.shift
    when "-p", "--package" then o[:package] = args.shift
    when "--bin", "--example", "--test" then o[:pick] << [a[2..].to_sym, args.shift]
    when "--lib" then o[:pick] << [:lib, nil]
    when "--tests", "--bins" then o[:pick] << [a[2..].to_sym, nil]
    when "--features" then o[:features] += args.shift.split(/[ ,]+/)
    when "--all-features" then o[:all_features] = true
    when "--no-default-features" then o[:no_default] = true
    when "--build-scripts" then o[:build_scripts] = true
    when "--build-code" then o[:build_scripts] = o[:build_code] = true
    when "--offline" then Registry.offline = true
    when "-r", "--release", "--unchecked"
      o[:unchecked] = true
      o[:flags] |= ["--unchecked"]
    when "--keep-going" then o[:flags] << a
    when "-h", "--help"
      puts USAGE
      exit
    when /\A-/ then stop "there is no option #{a}; fuse-cargo --help says what there is"
    else o[:path] ? o[:rest] << a : o[:path] = a
    end
  end
  o[:path] ||= "."
  o
end

def choose_targets(plan, o)
  root = plan.root
  on = plan.graph(o[:command] == "test")[1].on[root.id]
  usable = root.targets.select { |t| t.needs.all? { |f| on[f] } }
  tests = usable.select { |t| t.harness && t.tested && t.kind != :example }
  if o[:pick].any?
    # Whoever is asked for by kind is tested even if the manifest says `test = false`, as with cargo.
    return o[:pick].flat_map do |kind, name|
      case kind
      when :tests then tests
      when :bins then usable.select { |t| t.kind == :bin && t.harness }
      else [root.targets.find { |t| t.kind == kind && (name.nil? || t.name == name) } || stop("#{root.name} has no #{kind} #{name}")]
      end
    end.uniq
  end
  return tests if o[:command] == "test"
  bins = usable.select { |t| t.kind == :bin }
  bins = bins.select { |t| t.name == root["default-run"] } if root["default-run"]
  stop "#{root.name} has several binaries; pick one with --bin: #{bins.map(&:name).join(", ")}" if bins.size > 1 && o[:command] == "run"
  bins = [root.lib].compact if bins.empty?
  bins.empty? ? stop("#{root.name} has nothing to compile") : bins
end

def build(plan, target, o)
  if o[:command] == "plan"
    puts plan_text(plan, target, o)
    return 0
  end
  base = write_plan(plan, target, o)
  out = o[:out] && o[:out] != "-" ? o[:out] : "#{base}.rb"
  said, ok = Compiler.make(target.name, base, out, plan.flags(false))
  $stderr.print said
  return 1 unless ok
  if o[:command] == "run"
    $stdout.flush
    exec(plan.run_env, RbConfig.ruby, out, *o[:rest])
  end
  o[:out] == "-" ? print(File.read(out)) : warn("  wrote #{out}")
  0
end

def plan_text(plan, target, o) = plan.lines(target, test: o[:command] == "test").join("\n") + "\n"

# Says what is to be compiled in a file, and gives its name without the extension.
def write_plan(plan, target, o)
  text = plan_text(plan, target, o)
  FileUtils.mkdir_p(plan.out_dir)
  suffix = { lib: "-lib", test: "-test", example: "-example" }[target.kind].to_s + (o[:command] == "test" && target.kind != :test ? "-unit" : "")
  File.join(plan.out_dir, target.name.tr("-", "_") + suffix).tap { |base| File.write("#{base}.plan", text) }
end

# Several test programs are compiled at a time, and run one after another as they get ready, in order.
def test(plan, targets, o)
  flags = plan.flags(true)
  todo = Queue.new
  said = targets.map { Queue.new }
  outs = targets.each_with_index.map do |target, i|
    base = write_plan(plan, target, o)
    out = o[:out] && targets.size == 1 ? o[:out] : "#{base}.rb"
    todo << [i, target.name, base, out]
    out
  rescue Stop => e
    said[i] << ["error: #{e.message}\n", nil]
  end
  todo.close
  Array.new((ENV["CARGO_BUILD_JOBS"] || Etc.nprocessors).to_i.clamp(1, targets.size)) do
    Thread.new do
      while (i, name, base, out = todo.pop)
        said[i] << begin
          Compiler.make(name, base, out, flags)
        rescue StandardError => e
          ["error: #{e.message}\n", nil] # somebody is waiting for an answer
        end
      end
    end
  end
  targets.zip(outs, said).map do |target, out, answer|
    complaints, ok = answer.pop
    $stderr.print complaints
    next 1 unless ok
    puts "     Running #{target.path.delete_prefix("#{plan.root.dir}/")}"
    $stdout.flush
    run_tests(plan.run_env, out, o[:rest], plan.root.dir)
  end.max
end

# (dev/crates gives each program only so many seconds of a processor, however busy the machine is.)
def run_tests(env, program, args, dir)
  seconds = ENV["FLAME_FUSION_TESTS_CPU"]&.to_i
  return 0 if system(env, RbConfig.ruby, program, *args, chdir: dir, **(seconds ? { rlimit_cpu: [seconds, seconds + 5] } : {}))
  puts "stopped after #{seconds} s of CPU" if seconds && $?.termsig == Signal.list["XCPU"]
  $stdout.flush
  101
end

def main(args)
  ENV["FLAME_FUSION_RUBY"] ||= RbConfig.ruby # for running macros
  o = options(args)
  plan = Plan.new(o)
  if o[:command] == "fetch"
    [false, true].each { |dev| plan.graph(dev) }
    return 0
  end
  # Two builds of one package would write the same files. (`exec` lets go of this again.)
  FileUtils.mkdir_p(plan.out_dir)
  lock = File.open(File.join(plan.out_dir, ".lock"), File::RDWR | File::CREAT)
  unless lock.flock(File::LOCK_EX | File::LOCK_NB)
    warn "  waiting for another build of this package"
    lock.flock(File::LOCK_EX)
  end
  targets = choose_targets(plan, o)
  return test(plan, targets, o) if o[:command] == "test" && targets.any?
  targets.map { |t| build(plan, t, o) }.max || 0
rescue Stop => e
  warn "error: #{e.message}"
  1
end
