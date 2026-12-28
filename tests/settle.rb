# What a program printed on stderr, without what is different every time or everywhere: the numbers of
# threads, the directory std's source is in, and backtraces.
def settle(err)
  err.gsub(/^thread '(.*?)' \(\d+\)/) { "thread '#{$1}'" }.gsub(%r{/rustc/\h+/library/|/\S+/rustlib/src/rust/library/}, "std:")
    .gsub(/^stack backtrace:\n(?: +\d+: .*\n| +at .*\n)*/, "stack backtrace:\n")
end
