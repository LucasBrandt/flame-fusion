# The compiler as Ruby takes longer to load than to compile a small program. Here it is loaded once, and
# then forks for each program: what runs is the same as in `ruby bin/verneuil args..`, in a process of its own.
#
#   compiler = Hosted.new("bin/verneuil")
#   compiler.both("tests/hello.rs", "-o", "hello.rb", chdir: root)   => [output, status], like Limit.both
require_relative "limit"

class Hosted
  Exit = Struct.new(:exitstatus, :termsig) { def success? = exitstatus == 0 }

  def initialize(file)
    @file = File.expand_path(file)
    # What Rust.run starts itself again with, for a deep stack; so here it has no reason to.
    stack = File.read(@file)[/^ *STACK = (\{.*?\})/, 1].scan(/"(\w+)" => "(\d+)"/).to_h
    @requests, answers, @process = Open3.popen2(Limit.environment.merge(stack), RbConfig.ruby, File.join(__dir__, "host.rb"), @file, pgroup: true)
    Limit::RUNNING[@process.pid] = true
    @lock, @waiting, @count = Mutex.new, {}, 0
    @listener = Thread.new do
      while (line = answers.gets)
        id, *said = line.split
        @lock.synchronize { @waiting[id.to_i] } << said
      end
      # It is gone: nobody gets an answer any more.
      @lock.synchronize { @waiting.each_value(&:close); @gone = true }
    end
  end

  def both(*args, chdir: Dir.pwd, seconds: Limit::SECONDS)
    Dir.mktmpdir do |dir|
      output = File.join(dir, "output")
      said = Queue.new
      id = @lock.synchronize do
        return ["#{@file} does not load", Exit.new(1)] if @gone
        @waiting[@count += 1] = said
        @requests.write([Marshal.dump([@count, output, chdir, args])].pack("m0"), "\n")
        @count
      end
      pid = said.pop&.first.to_i
      status = said.pop(timeout: seconds)
      late = status.nil? && pid != 0 && !said.closed?
      if late
        Limit.kill(:USR2, pid) # tests/where.rb
        said.pop(timeout: 3)
        Limit.kill(:KILL, pid)
      end
      @lock.synchronize { @waiting.delete(id) }
      out = File.exist?(output) ? (File.read(output, Limit::MOST) || +"").force_encoding(Encoding.default_external) : +""
      return ["stopped after #{seconds} seconds: #{@file} #{args.join(" ")}\n#{out}", Limit::Late.new(124)] if late
      return ["#{out}#{@file} does not load", Exit.new(1)] unless status
      code, signal = status.map { |s| Integer(s, exception: false) }
      return [out, Exit.new(code, signal)]
    end
  end

  def close
    @requests.close
    @process.join
    Limit::RUNNING.delete(@process.pid)
  end
end
