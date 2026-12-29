# A limit on how many test programs run at once, shared by every test script on this machine:
# several checkouts are often tested at the same time, and each would otherwise start hundreds.
require "etc"
require "tmpdir"

module Slots
  COUNT = [Etc.nprocessors - 4, 2].max

  # One thread of a process looks for a free slot at a time. With hundreds looking, that alone kept a core busy.
  TURN = Mutex.new

  def self.hold
    file = TURN.synchronize { free }
    yield
  ensure
    file&.close
  end

  def self.free
    paths = Array.new(COUNT) { |i| File.join(Dir.tmpdir, "verneuil-slot-#{i}") }.shuffle
    loop do
      paths.each do |path|
        f = File.open(path, File::RDWR | File::CREAT)
        return f if f.flock(File::LOCK_EX | File::LOCK_NB)
        f.close
      end
      sleep 0.01
    end
  end
end
