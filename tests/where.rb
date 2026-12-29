# Loaded into every Ruby that tests/limit.rb starts: when the time is up, says where each thread is.
# It must not make any difference to a program otherwise.
trap(:USR2) do
  me = Thread.current
  Thread.list.each do |t|
    lines = t.backtrace || []
    lines = lines.first(12) + ["(#{lines.size - 17} more)"] + lines.last(5) if lines.size > 18
    STDERR.puts "#{t == me ? "main thread" : "thread"} (#{t.status}):", lines.reject { |l| l.start_with?(__FILE__) }.map { |l| "  #{l}" }
  end
  # A test script takes along what it was running.
  Limit::RUNNING.each_key { |pid| Limit.kill(:KILL, pid) } if defined?(Limit)
  exit!(124)
end
