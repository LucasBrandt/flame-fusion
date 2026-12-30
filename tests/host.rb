# The other side of tests/hosted.rb: loads the compiler, all but its last line, and runs that in a fork for each request.
# Names no constant and loads nothing, so that the compiler finds the Ruby it is used to.
file = ARGV[0]
*program, start = File.readlines(file)
# What is above __END__ is for starting with a larger stack.
above = (program.index("__END__\n") || -1) + 1
start == "Rust.run(deep: true) { main }\n" or abort "#{file} does not end by running main"
RubyVM::InstructionSequence.compile(program.drop(above).join, file, file, above + 1).eval
start = RubyVM::InstructionSequence.compile(start, file, file, program.size + 1)
# What is loaded stays anyway: no fork needs to go through it again to find that out. (Collecting garbage changes nothing
# but the time it takes; the programs that start the ordinary way do it the ordinary way.)
4.times { GC.start }
GC.config(rgengc_allow_full_mark: false)
answers = $stdout.dup
answers.sync = true
children = {}
loop do
  IO.select([$stdin, *children.keys])[0].each do |io|
    if io != $stdin
      io.close
      id, pid = children.delete(io)
      status = Process.wait2(pid)[1]
      answers.puts "#{id} #{status.exitstatus || "-"} #{status.termsig || "-"}"
      next
    end
    line = $stdin.gets or exit!(0)
    id, output, dir, args = Marshal.load(line.unpack1("m"))
    # Closes when the process is gone.
    gone, alive = IO.pipe
    pid = fork do
      Process.setpgid(0, 0)
      [gone, answers, *children.keys].each(&:close)
      $stdin.reopen(File::NULL)
      $stdout.reopen(output, "a")
      $stderr.reopen($stdout)
      $stderr.sync = true
      $stdout.sync = false
      Dir.chdir(dir)
      ARGV.replace(args)
      $PROGRAM_NAME = file
      start.eval
    end
    alive.close
    children[gone] = [id, pid]
    answers.puts "#{id} #{pid}"
  end
end
