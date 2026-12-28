# A limit on how many test programs run at once, shared by every test script on this machine:
# several checkouts are often tested at the same time, and each would otherwise start hundreds.
require "etc"
require "tmpdir"

module Slots
  COUNT = [Etc.nprocessors - 4, 2].max

  def self.hold
    files = Array.new(COUNT) { |i| File.join(Dir.tmpdir, "verneuil-slot-#{i}") }.shuffle
    loop do
      files.each do |path|
        File.open(path, File::RDWR | File::CREAT) do |f|
          return yield if f.flock(File::LOCK_EX | File::LOCK_NB)
        end
      end
      sleep 0.05
    end
  end
end
