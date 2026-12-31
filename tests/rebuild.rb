#!/usr/bin/env ruby
# Is a package compiled again when something it is made of has changed, and only then? What fuse-cargo keeps: the
# program, what build scripts said, and macros. tests/run runs this, with FLAME_FUSION and FLAME_FUSION_HOME as for a package.
require "fileutils"
require "rbconfig"
require "tmpdir"
require_relative "limit"

CARGO = [RbConfig.ruby, File.expand_path("../bin/fuse-cargo", __dir__)]
FILES = {
  "Cargo.toml" => <<~TOML,
    [package]
    name = "again"
    version = "0.1.0"
    edition = "2021"

    [dependencies]
    words = { path = "words" }

    [workspace]
  TOML
  "words/Cargo.toml" => <<~TOML,
    [package]
    name = "words"
    version = "0.1.0"
    edition = "2021"

    [lib]
    proc-macro = true
  TOML
  "words/src/lib.rs" => <<~RUST,
    use proc_macro::TokenStream;

    #[proc_macro]
    pub fn word(_: TokenStream) -> TokenStream {
        "\\"macro 1\\"".parse().unwrap()
    }
  RUST
  "build.rs" => <<~RUST,
    use std::{env, fs, path::Path};

    fn main() {
        println!("cargo:rerun-if-changed=input.txt");
        println!("cargo:rerun-if-env-changed=AGAIN_SCRIPT");
        let text = fs::read_to_string("input.txt").unwrap();
        let var = env::var("AGAIN_SCRIPT").unwrap_or_default();
        let out = Path::new(&env::var("OUT_DIR").unwrap()).join("made.rs");
        fs::write(out, format!("const MADE: &str = {:?};", format!("{} {}", text.trim(), var))).unwrap();
        println!("cargo:rustc-env=FROM_SCRIPT=script 1");
    }
  RUST
  "input.txt" => "input 1\n",
  "other.txt" => "nobody reads this\n",
  "src/note.txt" => "note 1\n",
  "src/inner.rs" => "pub const INNER: &str = \"inner 1\";\n",
  "src/main.rs" => <<~RUST,
    mod inner;
    include!(concat!(env!("OUT_DIR"), "/made.rs"));

    fn main() {
        let note = include_str!("note.txt").trim();
        println!("main 1, {}, {}, {}, {}, {}, {:?}", inner::INNER, note, words::word!(), MADE, env!("FROM_SCRIPT"), option_env!("AGAIN_MAIN"));
    }
  RUST
}

FAILED = []

Dir.mktmpdir do |dir|
  FILES.each do |name, text|
    FileUtils.mkdir_p(File.dirname(File.join(dir, name)))
    File.write(File.join(dir, name), text)
  end
  program = File.join(dir, "target/flame-fusion/again.rb")
  said = File.join(dir, "target/flame-fusion/build/again-0.1.0/said")
  # The time of a file that was written again is another, however quick that went.
  old = Time.at(1_000_000_000)
  # `compiled` and `ran`: whether the program should be compiled now, and the script run.
  build = lambda do |what, want, compiled:, ran:, env: {}|
    [program, said].each { |f| File.utime(old, old, f) if File.exist?(f) }
    out, status = Limit.both(*CARGO, "build", "--offline", "--build-scripts", dir, env:)
    next FAILED << "#{what}: it does not compile\n#{out}" unless status.success?
    got, = Limit.both(RbConfig.ruby, program)
    FAILED << "#{what}: it prints\n  #{got}and not\n  #{want}\n" if got.chomp != want
    { "the program was compiled" => [program, compiled], "the build script ran" => [said, ran] }.each do |fact, (file, should)|
      did = File.mtime(file) != old
      FAILED << "#{what}: #{fact}#{" not" unless did}\n" if did != should
    end
  end
  change = ->(name, from, to) { File.write(File.join(dir, name), File.read(File.join(dir, name)).sub(from, to)) }

  build.("the first time", "main 1, inner 1, note 1, macro 1, input 1 , script 1, None", compiled: true, ran: true)
  build.("nothing new", "main 1, inner 1, note 1, macro 1, input 1 , script 1, None", compiled: false, ran: false)
  change.("other.txt", "this", "that")
  build.("a file nobody reads", "main 1, inner 1, note 1, macro 1, input 1 , script 1, None", compiled: false, ran: false)
  change.("src/main.rs", "main 1", "main 2")
  build.("main.rs", "main 2, inner 1, note 1, macro 1, input 1 , script 1, None", compiled: true, ran: false)
  change.("src/inner.rs", "inner 1", "inner 2")
  build.("a module", "main 2, inner 2, note 1, macro 1, input 1 , script 1, None", compiled: true, ran: false)
  change.("src/note.txt", "note 1", "note 2")
  build.("what include_str! reads", "main 2, inner 2, note 2, macro 1, input 1 , script 1, None", compiled: true, ran: false)
  change.("words/src/lib.rs", "macro 1", "macro 2")
  build.("a macro", "main 2, inner 2, note 2, macro 2, input 1 , script 1, None", compiled: true, ran: false)
  change.("input.txt", "input 1", "input 2")
  build.("what the script reads", "main 2, inner 2, note 2, macro 2, input 2 , script 1, None", compiled: true, ran: true)
  change.("build.rs", "script 1", "script 2")
  build.("the script", "main 2, inner 2, note 2, macro 2, input 2 , script 2, None", compiled: true, ran: true)
  env = { "AGAIN_SCRIPT" => "asked" }
  build.("a variable of the script's", "main 2, inner 2, note 2, macro 2, input 2 asked, script 2, None", compiled: true, ran: true, env:)
  env["AGAIN_MAIN"] = "too"
  build.("a variable of the program's", "main 2, inner 2, note 2, macro 2, input 2 asked, script 2, Some(\"too\")", compiled: true, ran: false, env:)
  build.("nothing new again", "main 2, inner 2, note 2, macro 2, input 2 asked, script 2, Some(\"too\")", compiled: false, ran: false, env:)
  File.write(program, "# not what was compiled")
  build.("somebody wrote to the program", "main 2, inner 2, note 2, macro 2, input 2 asked, script 2, Some(\"too\")", compiled: true, ran: false, env:)
end

print FAILED.join
exit FAILED.empty?
