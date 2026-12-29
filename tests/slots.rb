# A limit on how many test programs run at once, shared by every test script on this machine:
# several checkouts are often tested at the same time, and each would otherwise start hundreds.
#
# A landing goes first, because everybody waits for it: it takes all slots but a few as they come free,
# keeps them (`Slots.landing`), and lends them to its own checks. The rest is for whoever comes first.
require "etc"
require "fileutils"
require "tmpdir"

module Slots
  COUNT = [Etc.nprocessors - 4, 2].max
  SHARED = 3 # what a landing leaves to others

  # One thread of a process looks for a free slot at a time. With hundreds looking, that alone kept a core busy.
  TURN = Mutex.new
  COUNTS = Mutex.new
  KEPT = Queue.new
  @waiting = 0

  Slot = Struct.new(:file, :since) { def old? = Slots.clock - since > 1 }

  def self.hold
    slot = take
    yield
  ensure
    give(slot) if slot
  end

  def self.take
    COUNTS.synchronize { @waiting += 1 }
    TURN.synchronize { free }
  ensure
    COUNTS.synchronize { KEPT.pop.file.close until KEPT.empty? if (@waiting -= 1) == 0 }
  end

  # On to the next in line in this process, without anybody having to look for it; for a second, then others have a chance.
  def self.give(slot)
    COUNTS.synchronize { @waiting > 0 && !slot.old? ? KEPT << slot : slot.file.close }
  end

  def self.free
    loop do
      paths.each do |path|
        f = File.open(path, File::RDWR | File::CREAT)
        return Slot.new(f, clock) if f.flock(File::LOCK_EX | File::LOCK_NB)
        f.close
      rescue Errno::ENOENT
        nil # the landing is over
      end
      kept = KEPT.pop(timeout: 0.01) and return kept
    end
  end

  def self.paths
    all = Array.new(COUNT) { |i| path(i) }
    lent = ENV["VERNEUIL_LANDING"]
    # (Once a landing has failed, its directory is gone, and what still runs of it is like anybody else.)
    return all.shuffle unless lent && File.exist?(lent)
    Dir[File.join(lent, "*")].shuffle + all.first(SHARED).shuffle
  end

  def self.path(i) = File.join(Dir.tmpdir, "verneuil-slot-#{i}")
  def self.clock = Process.clock_gettime(Process::CLOCK_MONOTONIC)

  # Takes slots for the checks of a landing, until the block, or `over`, which it gets, says that it is over.
  # A slot that is taken has its file in the directory; whoever locks that file has it.
  def self.landing
    dir = ENV["VERNEUIL_LANDING"] = Dir.mktmpdir("verneuil-landing")
    over = Queue.new
    # Waiting in line for the lock, instead of looking now and then, gets it before anybody who only looks.
    (SHARED...COUNT).each do |i|
      Thread.new do
        File.open(path(i), File::RDWR | File::CREAT) do |f|
          f.flock(File::LOCK_EX)
          next if over.closed?
          File.open(File.join(dir, i.to_s), File::RDWR | File::CREAT) do |lent|
            over.pop
            lent.flock(File::LOCK_EX) # once the job in it is done
          end
        end
      rescue Errno::ENOENT
        nil
      end
    end
    finish = -> { over.close; FileUtils.rm_rf(dir) }
    yield finish
  ensure
    finish&.call
  end
end
