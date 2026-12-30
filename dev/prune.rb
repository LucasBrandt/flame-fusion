# Takes out of a crate what the installed rustc does not build, item by item, until it builds the rest:
# what the standard library's own tests need of unstable features, or of what is private in there.
# Whatever goes is replaced by spaces, so everything else stays in its line and column.
require "json"
require "open3"

class Prune
  TOKEN = %r~
    (?<space>\s+|//[^\n]*)
    | (?<comment>/\*)
    | (?<string>(?:b|c|br|cr|r)?(?:(?<=r)(?<hash>\#*)"(?m:.*?)"\k<hash>|"(?m:\\.|[^"\\])*"))
    | (?<char>b?'(?:\\(?:u\{[^}]*\}|x\h\h|.)|[\x00-\x7f&&[^\\'\n]]|[\xc0-\xff][\x80-\xbf]+)')
    | (?<word>(?:r\#)?[A-Za-z_\x80-\xff][\w\x80-\xff]*|'[A-Za-z_]\w*|\d[\w]*)
    | (?<other>.)
  ~nx
  Token = Struct.new(:text, :from, :to, :close, :open)
  Item = Struct.new(:kind, :from, :to, :name)
  OPEN = { "{" => "}", "(" => ")", "[" => "]" }.freeze
  KINDS = %w[fn struct enum union impl mod use const static trait type macro_rules macro extern].freeze

  # One file: where its items are, those in the bodies and arguments of macros too.
  class Source
    attr_reader :path, :text, :items, :tokens

    def initialize(path)
      @path = path
      @text = File.binread(path)
      scan
    end

    def scan
      @tokens = lex
      @items = []
      stack = []
      @tokens.each_with_index do |t, i|
        if OPEN[t.text] then stack << i
        elsif OPEN.value?(t.text) && stack.any?
          t.open = stack.pop
          @tokens[t.open].close = i
        end
      end
      @tokens.each_index { |i| item_at(i) }
    end

    def lex
      list, at = [], 0
      while at < @text.bytesize
        m = TOKEN.match(@text, at) or break
        if m[:comment]
          depth, at = 1, at + 2
          while depth.positive? && (c = @text.match(%r{/\*|\*/}n, at))
            depth += c[0] == "/*" ? 1 : -1
            at = c.end(0)
          end
          next
        end
        list << Token.new(m[0], m.begin(0), m.end(0)) unless m[:space]
        at = m.end(0)
      end
      list
    end

    def item_at(i)
      kind = @tokens[i].text
      if KINDS.include?(kind)
        after = @tokens[i + 1]&.text or return
        return if kind == "fn" && after == "("
        return if kind == "const" && (%w[fn unsafe async extern { |].include?(after) || @tokens[i - 1]&.text == "*")
        return if kind == "extern" && after != "crate"
        return if kind == "union" && !after.match?(/\A[A-Z]/)
        return if kind == "macro_rules" && after != "!"
        return if kind == "macro" && !(after.match?(/\A\w+\z/n) && %w[{ (].include?(@tokens[i + 2]&.text))
        return if kind == "impl" && !starts?(i)
        return if kind == "type" && !starts?(i)
        first = start(i)
        last = finish(i, kind)
      elsif @tokens[i + 1]&.text == "!" && kind.match?(/\A\w+\z/n) && OPEN[@tokens[i + 2]&.text] && item_place?(i)
        first, last, kind = start(i), @tokens[i + 2].close, "call"
        last += 1 if last && @tokens[last + 1]&.text == ";"
      end
      return unless last
      name = kind == "call" ? @tokens[i].text : kind == "impl" ? @tokens[i..i + 40].take_while { |t| t.text != "{" }.map(&:text).join(" ") : @tokens[i + 1].text
      @items << Item.new(kind, @tokens[first].from, @tokens[last].to, name)
    end

    def starts?(i) = start(i).then { |f| f.zero? || ["{", "}", ";", ")", "(", ","].include?(@tokens[f - 1].text) || @tokens[f - 1].text == "*" }

    # In a file or an inline module, and not among the statements of a function.
    def item_place?(i)
      f = start(i)
      return false unless f.zero? || ["{", "}", ";", "]", ")"].include?(@tokens[f - 1].text)
      depth = 0
      (f - 1).downto(0) do |k|
        t = @tokens[k]
        if t.open then depth += 1
        elsif t.close
          next depth -= 1 if depth.positive?
          return @tokens[k - 2]&.text == "mod"
        end
      end
      true
    end

    # With visibility, qualifiers and attributes, `$(#[$attr])*` among them.
    def start(i)
      while i.positive?
        t = @tokens[i - 1]
        if %w[pub unsafe const async default auto safe].include?(t.text) then i -= 1
        elsif t.text.match?(/\A"/n) && @tokens[i - 2]&.text == "extern" then i -= 2
        elsif t.text == "extern" then i -= 1
        elsif t.text == ")" && t.open && @tokens[t.open - 1]&.text == "pub" then i = t.open - 1
        elsif t.text == "]" && t.open && @tokens[t.open - 1]&.text == "#" then i = t.open - 1
        elsif %w[* + ?].include?(t.text) && (o = @tokens[i - 2]&.open) && @tokens[o - 1]&.text == "$" && @tokens[(o + 1)..(o + 4)].map(&:text).join.match?(/\A(\$\()?#/n) then i = o - 1
        else break
        end
      end
      i
    end

    def finish(i, kind)
      k = i + 1
      while (t = @tokens[k])
        return nil if t.open
        return k if t.text == ";"
        if t.close
          return t.close if t.text == "{" && !%w[use const static type].include?(kind)
          return t.close if kind == "macro_rules" || (kind == "macro" && t.text == "{")
          k = t.close
        elsif kind == "fn" && t.text == "$" && @tokens[k + 1]&.text.to_s.match?(/\A(block|body|test|code|e|b)\z/n)
          return k + 1
        end
        k += 1
      end
      nil
    end

    # From where to where the statement around `from..to` goes, in the function that is this item; nil if there is none.
    def statement(item, from, to)
      at = @tokens.index { |t| t.from >= item.from && t.text == "{" && t.close && @tokens[t.close].to == item.to } or return
      first = k = at + 1
      while k < @tokens[at].close
        t = @tokens[k]
        k = t.close if t.close
        after = @tokens[k + 1].text
        block = t.text == "{" && t.close && (first == @tokens.index(t) || %w[if match for while loop unsafe fn struct enum impl trait mod].include?(@tokens[first].text) || @tokens[first].text.start_with?("'"))
        if t.text == ";" || k + 1 == @tokens[at].close || (block && !%w[else . ?].include?(after))
          return [@tokens[first].from, @tokens[k].to] if @tokens[first].from <= from && to <= @tokens[k].to
          first = k + 1
        end
        k += 1
      end
    end

    # Doc comments go along with what they are about.
    def blank(from, to)
      from = $~.begin(0) if @text.byteslice(0, from).match(%r{^[ \t]*(?:///[^\n]*\n\s*)+\z}n)
      @text[from...to] = @text[from...to].gsub(/[^\n]/n, " ")
    end

    def save = File.binwrite(@path, @text)
  end

  attr_reader :gone

  # `command` is rustc without what to write; `root` the crate's first file; `dir` holds all there is of it. Of the function
  # called `apart` only single statements go.
  def initialize(dir, root, command, apart: nil)
    @apart = apart
    @dir, @root, @command, @gone = File.realpath(dir), root, command, []
    @sources = {}
  end

  def source(path) = @sources[path] ||= Source.new(path)

  # => the last thing rustc said, or nil if it builds.
  def run(out, most: 60)
    most.times do |n|
      full = @checked
      said, status = Open3.capture2e(*@command, "--error-format=json", *(full ? ["-o", out] : ["--emit=metadata", "-o", "#{out}.rmeta"]), @root, chdir: @dir)
      if status.success?
        return nil if full
        @checked = true
        next
      end
      errors = said.lines.filter_map { |l| JSON.parse(l) if l.start_with?("{") }.select { |d| d["level"].start_with?("error") && d["spans"].any? }
      cuts = choose(errors)
      warn "  round #{n + 1}: #{errors.size} errors, #{cuts.size} items" if ENV["VERBOSE"]
      return errors.first&.fetch("rendered") || said[-2000..] || said if cuts.empty?
      cuts.each_value { |src, from, to, why| src.blank(from, to); @gone << why }
      cuts.values.map(&:first).uniq.each { |s| s.save; s.scan }
    end
    "still not after #{most} rounds"
  end

  private

  def choose(errors)
    found = errors.map { |e| [e, levels(e)] }.reject { |_, l| l.empty? }
    # Something in the body of a macro may only fail for some of those who call it.
    fails = found.group_by { |_, l| l[0] }.transform_values { |all| all.map { |_, l| l[1] }.uniq.size }
    calls = found.group_by { |_, l| l.dig(0, 3) }.transform_values { |all| all.map { |_, l| l[1] }.uniq.size }
    found.each_with_object({}) do |(e, levels), cuts|
      levels = levels.drop(1) if levels.size > 1 && e.dig("code", "code") != "E0658" && fails[levels[0]] * 2 < @uses.fetch(levels[0][3], 1)
      cut = levels.lazy.filter_map { |path, from, to, _| cut_at(path, from, to) }.first || rules_at(*levels.last) or next
      why = [e.dig("code", "code"), e["message"][0, 160], "#{cut[0].path.delete_prefix("#{@dir}/")}:#{cut[0].text.byteslice(0, cut[1]).count("\n") + 1}", cut[3]]
      cuts[[cut[0].path, cut[1], cut[2]]] ||= [*cut.take(3), why]
    end
  end

  # [[file, from, to, macro], ..]: where it is, then where the macro was called that wrote it, and so on.
  def levels(error)
    @uses ||= Hash.new(1)
    span = error["spans"].find { |s| s["is_primary"] } || error["spans"][0]
    list = []
    while span
      path = File.expand_path(span["file_name"], @dir)
      list << [path, span["byte_start"], span["byte_end"], span.dig("expansion", "macro_decl_name")] if path.start_with?("#{@dir}/")
      span = span.dig("expansion", "span")
    end
    list.each { |l| @uses[l[3]] = count(l[3]) if l[3] && !@uses.key?(l[3]) }
    list
  end

  def count(name) = @sources.values.sum { |s| s.text.scan(/(?<!\w)#{Regexp.escape(name)}\s*[({\[]/n).size }.clamp(1..)

  def rules_at(path, from, to, _)
    item = source(path).items.find { |i| i.kind == "macro_rules" && i.from <= from && to <= i.to }
    item && [source(path), item.from, item.to, "macro #{source(path).text.byteslice(item.from, item.to - item.from)[/macro_rules! *(\w+)/, 1]}"]
  end

  def cut_at(path, from, to)
    src = source(path)
    around = src.items.select { |i| i.from <= from && to <= i.to }.sort_by { |i| i.to - i.from }
    rules = around.find { |i| i.kind == "macro_rules" }
    inside = rules ? around.take_while { |i| i != rules } : around
    fns = inside.select { |i| i.kind == "fn" }
    item = inside.find { |i| i.kind == "use" } if inside.first&.kind == "use"
    return part_of(src, item, from, to) if item
    item = fns.last
    if @apart && item&.name == @apart
      part = src.statement(item, from, to) if fns.size == 1
      return [src, *part, "part of #{item.name}"] if part
      item = fns[-2] || item
    end
    owner = inside.find { |i| i.kind == "trait" || (i.kind == "impl" && i.name.include?(" for ")) }
    item = owner if owner && (item.nil? || owner.to - owner.from > item.to - item.from)
    item ||= inside.first
    # A module that is a file of its own: only the line that names it.
    return unless item && !(item.kind == "mod" && item.to - item.from > 20_000 && from > item.from + 200)
    [src, item.from, item.to, "#{item.kind} #{item.name}"]
  end

  # One name out of `use a::{b, c}`.
  def part_of(src, item, from, to)
    toks = src.tokens
    group = toks.each_index.select { |i| toks[i].text == "{" && toks[i].close && toks[i].from >= item.from && toks[i].to <= from && toks[toks[i].close].from >= to }.last
    whole = [src, item.from, item.to, "use #{src.text.byteslice(from, to - from)}"]
    return whole unless group
    a = b = nil
    k = group + 1
    left = k
    while k <= toks[group].close
      if k == toks[group].close || toks[k].text == ","
        a, b = left, k if toks[left].from <= from && to <= toks[k].from
        left = k + 1
      elsif toks[k].close
        k = toks[k].close
      end
      k += 1
    end
    return whole unless a
    comma = toks[b].text == ","
    [src, toks[a].from, comma ? toks[b].to : toks[b].from, "use #{src.text.byteslice(from, to - from)}"]
  end
end
