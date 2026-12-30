# The tests that live inside a library's sources, `mod tests` in library/std/src and library/alloc/src, as a crate of
# their own. It has a module wherever the library has one with tests, so that `super::` and the names of the tests stay what they are:
# - where a stable program can reach what the module is about, the module here passes that on (`pub use std::fs::*`), along with
#   whatever else the original has imported, since tests start with `use super::*`;
# - where nobody outside can (`sys::os_str::bytes`), the module's source comes along, without the attributes that only the
#   library may use: it is Rust like any other.
# Tests that do not pass each of ten times with rustc are left out by name (`dev/libtests -k _src` says which, and what became of the rest).
# `crate::` means the library then, except for modules that are here. What else only the library can see goes in dev/prune.rb.
require_relative "prune"

class Insides
  Mod = Struct.new(:path, :src, :face, :uses, keyword_init: true) # path: ["net", "tcp"]; src: the file it is in
  # Attributes that stable Rust does not know, and that change nothing for a program, or only what it may do.
  ONLY_THERE = /\A#!?\[\s*(?:(?:un)?stable\b|rustc_\w+|lang\b|fundamental\b|doc\b|cfg_attr\s*\((?:[^()]|\([^()]*\))*,\s*(?:rustc_\w+|(?:un)?stable|doc)\b)/n
  # What the tests use to look at the inside of a collection, and what a program can see of that from outside: [file, [[from, to], ..]].
  STAND_INS = {
    # Four small functions of core that it shows to nobody. What `{:?}` makes of a combining character after another one may differ.
    "alloc/core_wtf8.rs" => [
      ["use core::char::{EscapeDebugExtArgs, encode_utf16_raw};", "#[path = \"given_to_wtf8.rs\"] mod given; pub use given::*;"],
      ["use core::num::niche_types::CodePointInner;", ""], ["use core::str::next_code_point;", ""],
      [/c\.escape_debug_ext\(EscapeDebugExtArgs \{.*?\}\)/m, ->(m) { "if c == '\\'' { '\\''.escape_default().skip(1).collect::<Vec<_>>() } else { c.escape_debug().collect() }#{m.gsub(/[^\n]/, "")}" }]
    ],
    "alloc/wtf8/mod.rs" => [["use core::char::encode_utf8_raw;", "use crate::core_wtf8::encode_utf8_raw;"]],
    "alloc/collections/btree/map/tests.rs" => [
      [/^impl<K, V> BTreeMap<K, V> \{\n.*?^\}/m, lambda do |m|
        kept = m.sub(/^        if let Some\(root\) = &self\.root \{.*?^        \}$/m) { |x| x.gsub(/[^\n]/, " ") }.gsub("self.length", "self.len()")
        %w[height dump_keys compact].each { |name| kept.sub!(/^    fn #{name}\(.*?^    \}/m) { |x| x.gsub(/[^\n]/, " ") } or abort "no #{name}" }
        kept.sub("impl<K, V> BTreeMap<K, V> {", "trait Checks<K, V> { fn check_invariants(&self); fn check(&self) where K: Debug + Ord; fn assert_strictly_ascending(&self) where K: Debug + Ord; } impl<K, V> Checks<K, V> for BTreeMap<K, V> {")
      end]
    ],
    "alloc/collections/linked_list/tests.rs" => [
      [/^fn check_links<T>.*?^\}/m, ->(m) { "fn check_links<T>(list: &LinkedList<T>) { assert_eq!(list.iter().count(), list.len()); assert_eq!(list.iter().rev().count(), list.len()); }#{m.gsub(/[^\n]/, "")}" }]
    ]
  }.freeze
  GIVEN = { "given_to_wtf8.rs" => <<~RUST }.freeze
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct CodePointInner(u32);

    impl CodePointInner {
        pub const unsafe fn new_unchecked(x: u32) -> Self {
            CodePointInner(x)
        }
        pub const fn new(x: u32) -> Option<Self> {
            if x <= 0x10FFFF { Some(CodePointInner(x)) } else { None }
        }
        pub const fn as_inner(self) -> u32 {
            self.0
        }
    }

    pub fn encode_utf8_raw(code: u32, dst: &mut [u8]) -> &mut [u8] {
        let last = |shift: u32| (code >> shift & 0x3F) as u8 | 0x80;
        let len = match (code, &mut *dst) {
            (..0x80, [a, ..]) => { *a = code as u8; 1 }
            (..0x800, [a, b, ..]) => { *a = (code >> 6) as u8 | 0xC0; *b = last(0); 2 }
            (..0x1_0000, [a, b, c, ..]) => { *a = (code >> 12) as u8 | 0xE0; *b = last(6); *c = last(0); 3 }
            (_, [a, b, c, d, ..]) => { *a = (code >> 18) as u8 | 0xF0; *b = last(12); *c = last(6); *d = last(0); 4 }
            _ => panic!("encode_utf8: buffer does not have enough bytes to encode code point"),
        };
        &mut dst[..len]
    }

    pub fn encode_utf16_raw(code: u32, dst: &mut [u16]) -> &mut [u16] {
        if code < 0x1_0000 {
            dst[0] = code as u16;
            return &mut dst[..1];
        }
        dst[0] = (code - 0x1_0000 >> 10) as u16 | 0xD800;
        dst[1] = (code - 0x1_0000 & 0x3FF) as u16 | 0xDC00;
        &mut dst[..2]
    }

    pub unsafe fn next_code_point<'a, I: Iterator<Item = &'a u8>>(bytes: &mut I) -> Option<u32> {
        let first = *bytes.next()? as u32;
        let more = match first { ..0x80 => return Some(first), ..0xE0 => 1, ..0xF0 => 2, _ => 3 };
        (0..more).try_fold(first & (0x3F >> more), |code, _| Some(code << 6 | (*bytes.next()? & 0x3F) as u32))
    }
  RUST
  REAL = { "realstd" => "std", "realalloc" => "alloc", "realcore" => "core" }.freeze

  attr_reader :mods, :elsewhere

  # `name` is std or alloc; `library` where the sources are; `dir` what to make.
  def initialize(name, library, dir)
    @name, @from, @dir = name, File.join(library, name, "src"), dir
    @library = library
    systems = `rustc --print target-list`.split.flat_map { |t| t.split(/[-_]/) }.uniq - `rustc -vV`[/^host: (.*)/, 1].split("-") - `rustc --print cfg`.scan(/"(\w+)"/).flatten - %w[unknown pc none]
    files = Dir.glob("**/*.rs", base: @from).select { |f| File.read(File.join(@from, f)).match?(/^\s*#\[test\]/) }
    @elsewhere, files = files.partition { |f| f.split(%r{[/_.]}).any? { |p| systems.include?(p) } }
    @mods = files.map do |f|
      path = f.delete_suffix(".rs").split("/")
      path.pop if path.last == "tests"
      Mod.new(path:, src: ["#{path.join("/")}.rs", "#{path.join("/")}/mod.rs"].find { |s| File.exist?(File.join(@from, s)) }, uses: [])
    end
    @lost, @mods = @mods.partition { |m| m.src.nil? }
    @elsewhere += @lost.map { |m| "#{m.path.join("/")}/tests.rs" }
  end

  # What all of its tests are called, those for other systems too.
  def tests
    (@mods.map { |m| [m.path, "#{m.path.join("/")}/tests.rs", m.src] }.flat_map { |path, *files| files.map { |f| [path, f] } } + @elsewhere.map { |f| [f.delete_suffix("/tests.rs").delete_suffix(".rs").split("/"), f] }).flat_map do |path, f|
      next [] unless File.exist?(File.join(@from, f))
      src = Prune::Source.new(File.join(@from, f))
      src.items.select { |i| i.kind == "fn" && src.text.byteslice(i.from, i.to - i.from).match?(/\A(?:\s|#\[(?:[^\[\]]|\[[^\[\]]*\])*\])*?#\[test\]/n) }.map do |i|
        around = src.items.select { |m| m.kind == "mod" && m.from < i.from && i.to <= m.to }.sort_by(&:from).map(&:name) - ["tests"]
        [*path, "tests", *around, i.name].join("::")
      end
    end.uniq
  end

  def make
    FileUtils.mkdir_p(@dir)
    @mods.each { |m| m.face = :none }
    faces
    outside = File.join(@library, "#{@name}tests", "lib.rs")
    around = File.exist?(outside) ? Prune::Source.new(outside) : nil
    given = around&.items.to_a.select { |i| i.kind == "mod" && i.name == "test_helpers" }.to_h { |i| [i.name, around.text.byteslice(i.from, i.to - i.from)] }
    helpers = %w[testing test_helpers].select { |h| given[h] || [File.join(@from, "#{h}.rs"), File.join(@library, "#{@name}tests", h)].any? { |f| File.exist?(f) } }
    @own = helpers.map { |h| [h] } + @mods.map { |m| m.path + (m.face ? ["tests"] : []) }
    @mods.each { |m| m.uses = uses(m) if m.face }
    # Everything goes along: a module that comes with its source may have others below it.
    Dir.glob("**/*.rs", base: @from).each { |f| write(f, outside(bare(File.binread(File.join(@from, f))))) unless f == "lib.rs" }
    dir = File.join(@library, "#{@name}tests", "testing")
    Dir.glob("*.rs", base: dir).each { |f| write("testing/#{f}", outside(bare(File.binread(File.join(dir, f))))) } if File.directory?(dir)
    bring_along
    given.each { |h, text| write("#{h}.rs", bare(text[/\{(.*)\}/mn, 1])) }
    write("lib.rs", root(helpers))
  end

  private

  def write(file, text)
    to = File.join(@dir, file)
    FileUtils.mkdir_p(File.dirname(to))
    File.binwrite(to, text)
  end

  # Where a program finds what the module is about. Asks rustc about every name that it could be.
  def faces
    tries = @mods.flat_map do |m|
      names = names_of(m)
      places(m.path).flat_map { |at| [[m, at, nil], *names.map { |n| [m, at, n] }] }
    end
    known = reachable(tries.map { |_, at, n| [@name, *at, *n].join("::") })
    unstable = tries.zip(known).filter_map { |(m, at, n), code| m if code == "E0658" && n.nil? && at == m.path }
    found = tries.zip(known).filter_map { |t, code| t if code.nil? && !unstable.include?(t[0]) }.group_by(&:first)
    @mods.each do |m|
      all = found[m] || []
      best = all.reject { |_, _, n| n.nil? }.group_by { |_, at, _| at }.max_by { |at, list| [list.size, at.size] }&.first
      m.face = all.any? { |_, at, n| n.nil? && at == m.path } ? m.path : best
    end
  end

  # (One that is there, but unstable, is itself what its tests are about, whoever else has the same names.)
  # The module itself, those around it, and the `pub mod hash_map { .. }` that they have for what is hidden.
  def places(path)
    around = path.size.downto(0).map { |n| path.take(n) }
    around.flat_map do |at|
      src = [File.join(@from, at, "mod.rs"), "#{File.join(@from, at)}.rs"].find { |f| File.exist?(f) } unless at.empty?
      [at, *(src ? File.read(src).scan(/^pub (?:mod|use) .*?[;{]/m).flat_map { |s| s.scan(/\b[a-z]\w*(?=\s*[,;{}])/) }.uniq.map { |n| at + [n] } : [])]
    end.uniq
  end

  def names_of(mod)
    src = Prune::Source.new(File.join(@from, mod.src))
    outer(src).select { |i| %w[use fn struct enum union trait type const static macro_rules].include?(i.kind) }.flat_map do |i|
      text = src.text.byteslice(i.from, i.to - i.from)
      next text.match?(/^\s*pub use/n) ? text.scan(/\b[A-Za-z]\w*(?=\s*[,;}])/n) : [] if i.kind == "use"
      next (text[/macro_rules!\s*(\w+)/n, 1] if text.include?("macro_export")) if i.kind == "macro_rules"
      i.name if text.match?(/^\s*pub (?!\()/n) && i.name.match?(/\A[A-Za-z]\w*\z/n)
    end.compact.uniq
  end

  def outer(src)
    last = 0
    src.items.reject { |i| i.kind == "call" }.sort_by { |i| [i.from, -i.to] }.select { |i| i.from >= last && last = i.to }
  end

  # => for each path what a stable rustc has against it, or nil.
  def reachable(paths)
    Dir.mktmpdir do |dir|
      file = File.join(dir, "ask.rs")
      File.write(file, "extern crate alloc;\n" + paths.map { |p| "use #{p} as _;\n" }.join)
      bad = Open3.capture2e("rustc", "--edition", "2024", "--crate-type", "lib", "--emit=metadata", "--error-format=json", "-A", "warnings", "-o", "#{file}.rmeta", file)[0]
      no = bad.lines.filter_map { |l| JSON.parse(l) if l.start_with?("{") }.select { |e| e["level"] == "error" }.flat_map { |e| e["spans"].map { |s| [s["line_start"], e.dig("code", "code") || "?"] } }.to_h
      paths.each_index.map { |i| no[i + 2] }
    end
  end

  # What a module that has its source here takes from core, where no program finds it: `pub use core::wtf8::Wtf8`. Then that one comes, too.
  def bring_along
    files = @mods.reject(&:face).map { |m| File.join(@dir, m.src) }
    names = files.flat_map { |f| File.binread(f).scan(/\bcore::(\w+)::/n).flatten }.uniq.select { |n| File.exist?(File.join(@library, "core/src/#{n}.rs")) }
    @along = names.zip(reachable(names.map { |n| "core::#{n}" })).filter_map { |n, no| n if no }
    @along.each do |n|
      write("core_#{n}.rs", outside(bare(File.binread(File.join(@library, "core/src/#{n}.rs"))), "core"))
      files.each { |f| File.binwrite(f, File.binread(f).gsub(/\bcore::#{n}(?=::)/n, "crate::core_#{n}")) }
    end
    GIVEN.each { |f, text| write(f, text) if @along.any? { |n| f.include?(n) } }
  end

  # The imports of the original, as they read from outside.
  def uses(mod)
    src = Prune::Source.new(File.join(@from, mod.src))
    outer(src).select { |i| i.kind == "use" }.map do |i|
      text = bare(src.text.byteslice(i.from, i.to - i.from)).gsub(%r{//[^\n]*}n, "")
      text = text.gsub(/\b(self|super)::(?=\w)(?<!\w)/n) { $1 == "self" ? "crate::#{mod.path.join("::")}::" : "crate::#{mod.path[0..-2].map { |p| "#{p}::" }.join}" }
      named = text[/\Ause ([A-Z]\w*)::/n, 1]
      text = text.sub("use ", "use #{[@name, *mod.face].join("::")}::") if named && names_of(mod).include?(named)
      outside(text).gsub(/\s+/n, " ").strip
    end
  end

  # A kind of error that no program can name, among others that will do as well.
  UNNAMED = /\b\w+\.kind\(\) == ErrorKind::Uncategorized\b/n

  # Attributes of the library's own become spaces, and so do doc comments, which may not stand before nothing.
  def bare(text)
    text = text.gsub(UNNAMED, "false")
    src = tokens(text)
    [0, *src.map(&:to)].zip([*src.map(&:from), text.bytesize]) do |from, to|
      text[from...to] = text.byteslice(from, to - from).gsub(%r{//[/!][^\n]*}n) { |m| " " * m.bytesize } if to - from > 3
    end
    src.each_with_index do |t, i|
      next unless t.text == "#"
      open = src[i + 1]&.text == "!" ? i + 2 : i + 1
      next unless src[open]&.text == "[" && src[open].close
      to = src[src[open].close].to
      all = text.byteslice(t.from, to - t.from)
      text[t.from...to] = all.gsub(/[^\n]/n, " ") if all.match?(ONLY_THERE)
    end
    text
  end

  def tokens(text)
    src = Prune::Source.allocate
    src.instance_variable_set(:@text, text)
    src.scan
    src.tokens
  end

  # `crate::io::Read` becomes `std::io::Read`, and `crate::net::tests::sa4` stays. A `use` of both kinds becomes two.
  def outside(text, crate = @name)
    toks = tokens(text)
    changes = []
    toks.each_with_index do |t, i|
      if REAL[t.text] && toks[i - 1]&.text != "as" then changes << [t.from, t.to, REAL[t.text]]
      elsif t.text == "crate" && toks[i + 1]&.text == ":"
        next changes << [toks[i - 1].from, t.to, "crate"] && changes << [t.to, toks[t_close(toks, i)].from, ""] if toks[i - 1]&.text == "in"
        path, k = [], i + 1
        while toks[k]&.text == ":" && toks[k + 1]&.text == ":"
          break k += 2 unless toks[k + 2]&.text.to_s.match?(/\A[A-Za-z_]\w*\z/n)
          path << toks[k + 2].text
          k += 3
        end
        next if @own.any? { |o| path.take(o.size) == o }
        group = toks[k]
        if group&.text == "{" && @own.any? { |o| o.take(path.size) == path }
          mine, theirs = parts(toks, k).partition { |a, _| @own.any? { |o| toks[a].text == o[path.size] && (o.size == path.size + 1 || toks[a + 3]&.text == o[path.size + 1]) } }
          if mine.any?
            list = ->(all) { all.map { |a, b| text.byteslice(toks[a].from, toks[b].to - toks[a].from) }.join(", ") }
            front = path.map { |p| "#{p}::" }.join
            changes << [t.from, toks[group.close].to, "crate::#{front}{#{list[mine]}}#{"; use #{crate}::#{front}{#{list[theirs]}}" if theirs.any?}"]
            next
          end
        end
        changes << [t.from, t.to, crate]
      end
    end
    changes.uniq.sort_by(&:first).reverse_each { |from, to, by| text[from...to] = by.b }
    text
  end

  def t_close(toks, i) = (i..).find { |k| toks[k].text == ")" }

  # [[first token, last one], ..] of what is between the commas of a group.
  def parts(toks, open)
    list, from, k = [], open + 1, open + 1
    while k <= toks[open].close
      if k == toks[open].close || toks[k].text == ","
        list << [from, k - 1] if k > from
        from = k + 1
      elsif toks[k].close
        k = toks[k].close
      end
      k += 1
    end
    list
  end

  def root(helpers)
    tree = {}
    @mods.each { |m| m.path.reduce(tree) { |at, p| at[p] ||= {} }[:mod] = m }
    "extern crate alloc;\n#{@along.map { |m| "pub mod core_#{m};\n" }.join}#{helpers.map { |h| "pub mod #{h};\n" }.join}#{written(tree, "")}"
  end

  def written(tree, pad)
    tree.reject { |k, _| k == :mod }.map do |name, inner|
      m = inner[:mod]
      next "#{pad}pub mod #{name};\n" if m && m.face.nil?
      said = m ? ["pub use #{[@name, *m.face].join("::")}::*;", *m.uses].map { |u| "#{pad}  #{u}\n" }.join : ""
      "#{pad}pub mod #{name} {\n#{said}#{written(inner, "#{pad}  ")}#{"#{pad}  mod tests;\n".sub("mod", "pub mod") if m}#{pad}}\n"
    end.join
  end
end

if $0 == __FILE__
  require "tmpdir"
  require "fileutils"
  library = File.join(`rustc --print sysroot`.strip, "lib/rustlib/src/rust/library")
  ARGV.each_slice(2) do |name, dir|
    it = Insides.new(name, library, dir)
    it.make
    it.mods.each { |m| puts "#{m.path.join("::")}: #{m.face ? "as #{[name, *m.face].join("::")}" : "with its source"}" }
    puts "elsewhere: #{it.elsewhere.join(" ")}"
  end
end
