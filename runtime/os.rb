# frozen_string_literal: true

# The part of the Flame Fusion runtime that talks to the operating system. It is only included in
# programs that need it. The rest of std::fs, std::io and friends is Rust: see src/std/.
module Rust
  # Both Path and PathBuf.
  class Path
    include Comparable
    attr_reader :s

    def self.[](s) = allocate.__init(s)
    def __init(s) = (@s = s; self)
    def deep_dup = Path[+@s.dup]
    def replace(other) = (@s = Rust.keep(+other.s); self)
    def root? = @s.start_with?("/")
    def to_str = @s # Ruby asks for this before it compares a String with something else

    # Where each component starts and ends. "." only counts at the start of a relative path.
    def parts
      out = root? ? [Tuple[0, 1]] : []
      at = 0
      @s.b.split("/", -1).each do |name|
        out << Tuple[at, at + name.bytesize] unless name.empty? || (name == "." && at > 0)
        at += name.bytesize + 1
      end
      out
    end

    def part(range) = @s.byteslice(range[0]...range[1])

    # What std hashes: the names, and a number that says how long each of them is.
    def hash_chunks
      bits = 0
      names = @s.b.split("/", -1).each_with_index.reject { |name, i| name.empty? || (name == "." && i > 0) }.map(&:first)
      names.each { |name| bits = (bits + name.bytesize) & 0xFFFF_FFFF_FFFF_FFFF; bits = bits >> 2 | (bits & 3) << 62 }
      [names, bits]
    end
    def key = @key_of == @s ? @key : (@key_of = @s.dup; @key = parts.map { |r| Path.rank(part(r).b) })

    def self.rank(name)
      case name
      when "/" then [1]
      when "." then [2]
      when ".." then [3]
      else [4, name]
      end
    end

    def ==(other) = key == (other.is_a?(Path) ? other : Path[other]).key
    def eql?(other) = other.is_a?(Path) && self == other
    def hash = key.hash
    def <=>(other) = key <=> other.key
    def fmt_debug(f) = f.fmt(@s, "?")

    def size = @s.bytesize
    # Like the real one, this keeps ".." and only tidies separators.
    def absolute
      return Err[nil] if @s.empty?
      base = root? ? self : Path["#{Dir.pwd}/#{@s}"]
      names = base.parts.map { |r| base.part(r) }.reject { |n| n == "/" || n == "." }
      lead = @s.start_with?("//") && !@s.start_with?("///") ? "//" : "/"
      Ok[Path[+"#{lead}#{names.join("/")}#{"/" if !names.empty? && @s.end_with?("/")}"]]
    end

    def cut(len) = (@s.refill(@s.byteslice(0, len)); nil)

    def join!(other)
      if other.root?
        @s = (+@s).clear << other.s
      else
        @s = +@s
        @s << "/" unless @s.empty? || @s.end_with?("/")
        @s << other.s
      end
      nil
    end
  end

  module Sys
    module_function

    # What a failed system call comes back as: Err with the errno.
    def try
      Ok[yield]
    rescue SystemCallError => e
      LastError.failed(e) if defined?(LastError)
      Err[e.errno]
    rescue ArgumentError => e
      raise unless e.message.include?("null byte")
      Err[-1]
    rescue IOError
      Err[Errno::EBADF::Errno]
    end

    KINDS = {
      ArgumentListTooLong: %i[E2BIG], AddrInUse: %i[EADDRINUSE], AddrNotAvailable: %i[EADDRNOTAVAIL],
      ResourceBusy: %i[EBUSY], ConnectionAborted: %i[ECONNABORTED], ConnectionRefused: %i[ECONNREFUSED],
      ConnectionReset: %i[ECONNRESET], Deadlock: %i[EDEADLK], QuotaExceeded: %i[EDQUOT], AlreadyExists: %i[EEXIST],
      FileTooLarge: %i[EFBIG], HostUnreachable: %i[EHOSTUNREACH], Interrupted: %i[EINTR], InvalidInput: %i[EINVAL],
      IsADirectory: %i[EISDIR], FilesystemLoop: %i[ELOOP], NotFound: %i[ENOENT], OutOfMemory: %i[ENOMEM],
      StorageFull: %i[ENOSPC], TooManyLinks: %i[EMLINK], InvalidFilename: %i[ENAMETOOLONG], NetworkDown: %i[ENETDOWN],
      NetworkUnreachable: %i[ENETUNREACH], NotConnected: %i[ENOTCONN], NotADirectory: %i[ENOTDIR],
      DirectoryNotEmpty: %i[ENOTEMPTY], BrokenPipe: %i[EPIPE], ReadOnlyFilesystem: %i[EROFS], NotSeekable: %i[ESPIPE],
      StaleNetworkFileHandle: %i[ESTALE], TimedOut: %i[ETIMEDOUT], ExecutableFileBusy: %i[ETXTBSY],
      CrossesDevices: %i[EXDEV], InProgress: %i[EINPROGRESS], TooManyOpenFiles: %i[EMFILE ENFILE],
      InputOutputError: %i[EIO], PermissionDenied: %i[EACCES EPERM], Unsupported: %i[ENOSYS EOPNOTSUPP ENOTSUP],
      WouldBlock: %i[EAGAIN EWOULDBLOCK]
    }.flat_map { |kind, names| names.map { |n| [Errno.const_get(n)::Errno, kind] } }.to_h

    def error_kind(code) = Std::ErrorKind.const_get(KINDS.fetch(code, :Uncategorized))
    def strerror(code) = SystemCallError.new(nil, code).message.delete_prefix("unknown error - ")
    def errno = LastError.cell.v
    def cores = (require "etc"; Etc.nprocessors)

    # ---- the environment ----

    def native(s) = (+s.dup).force_encoding("UTF-8")
    ARG0 = ENV.delete("FLAME_FUSION_ARG0") # see `command`
    def args = [ARG0 || $PROGRAM_NAME, *ARGV].map { |s| native(s) }
    def getenv(key) = key.empty? || key.b.match?(/[=\0]/n) ? None : ((v = ENV[key]) ? Some[native(v)] : None)
    def environ = ENV.reject { |k, v| Rust.singleton_class::STACK[k] == v }.map { |k, v| Tuple[native(k), native(v)] }

    def setenv(key, value)
      return Err[-1] if key.include?("\0") || (value.some? && value.unwrap.include?("\0"))
      return Err[Errno::EINVAL::Errno] if key.empty? || key.include?("=")
      try { ENV[key] = value.some? ? value.unwrap : nil; nil }
    end

    def getcwd = try { Path[native(Dir.pwd)] }
    def chdir(path) = try { Dir.chdir(path.s); nil }
    def program = Path[native(File.expand_path($PROGRAM_NAME))]

    def home
      dir = ENV["HOME"].then { |h| h.nil? || h.empty? ? (require "etc"; Etc.getpwuid&.dir) : h }
      dir ? Some[Path[native(dir)]] : None
    end

    def tmpdir
      return Path[native(ENV["TMPDIR"])] if ENV["TMPDIR"]
      Path[OS == "macos" ? native(IO.popen(%w[getconf DARWIN_USER_TEMP_DIR], &:read).chomp) : +"/tmp"]
    end

    def split_path(s)
      first, rest = s.split(":", 2)
      Tuple[first || +"", rest ? Some[rest] : None]
    end

    # ---- the standard streams ----

    def at_once(args, room)
      return None unless args.plain?
      text = args.to_s
      text.bytesize < room ? Some[text] : None
    end

    # What came from stdin and nobody has read yet: bytes, and how many of them are gone. They come 8192 at a
    # time, as to Rust's BufReader; whole lines are left to Ruby, whose own buffer is behind this one.
    @held = [].freeze
    @gone = 0

    # Whoever has the lock goes first.
    def input(&) = $stdin.is_a?(Held) ? $stdin.turn.take { try(&) } : try(&)

    def stdin_fill
      input do
        if @gone >= @held.size
          @held, @gone = [].freeze, 0
          @held = $stdin.readpartial(8192).bytes
        end
        @gone == 0 ? @held : @held[@gone..]
      rescue EOFError
        []
      end
    end

    def stdin_skip(n) = (@gone += n; nil)

    # Whoever has more room than that gets it straight from the system.
    def stdin_read(n)
      return stdin_fill.map { |all| all[0, n].tap { |some| stdin_skip(some.size) } } if n < 8192 || @gone < @held.size
      input do
        $stdin.readpartial(n).bytes
      rescue EOFError
        []
      end
    end

    def stdin_rest
      input do
        first, @held, @gone = @held[@gone..], [].freeze, 0
        first.concat($stdin.read.bytes)
      end
    end

    # Ok(None) is a line that was not UTF-8.
    def stdin_line(buf)
      input do
        line = $stdin.gets || +"" if @gone >= @held.size
        line ||= begin
          rest = @held[@gone..]
          n = rest.index(10)&.succ
          stdin_skip(n || rest.size)
          first = rest[0, n || rest.size].pack("C*")
          (n ? first : first << ($stdin.gets || "").b).force_encoding("UTF-8")
        end
        line.valid_encoding? ? (buf << line; Some[line.bytesize]) : None
      end
    end

    # A stream that one thread at a time can keep to itself. `puts` and `print` go through `write`.
    module Held
      def self.extended(io) = io.instance_variable_set(:@turn, Turn.new)
      def write(*) = @turn.take { super }
      def turn = @turn
    end

    class Turn
      def initialize = (@m, @free, @owner, @depth = ::Thread::Mutex.new, ::Thread::ConditionVariable.new, nil, 0)

      def enter
        me = ::Thread.current
        @m.synchronize do
          @free.wait(@m) until @owner.nil? || @owner == me || !@owner.alive?
          @depth = 0 if @owner != me
          @owner = me
          @depth += 1
        end
      end

      def leave = @m.synchronize { (@owner = nil; @free.signal) if (@depth -= 1) == 0 }

      def take
        enter
        yield
      ensure
        leave
      end
    end

    HOLD = ::Thread::Mutex.new

    def hold(io)
      HOLD.synchronize { io.extend(Held) unless io.is_a?(Held) }
      io.turn.enter
      nil
    end

    def let_go(io) = (io.turn.leave; nil)

    # print_pieces, where there are other threads: they have to wait until the line is done.
    def print_pieces(io, args, tail = "")
      hold(io)
      Rust.print_pieces(io, args, tail)
    ensure
      let_go(io)
    end

    # A macro's own output must not get between its answers, so that goes elsewhere.
    def macro_open
      @from, @to = $stdin.dup, $stdout.dup
      @from.set_encoding("UTF-8")
      $stdin.reopen(File::NULL)
      $stdout.reopen($stderr)
    end

    def macro_line = @from.gets(chomp: true) || +""

    def macro_say(s)
      @to.puts(s)
      @to.flush
    end

    def macro_env(name, value) = ENV[name] = value

    def write_text(io, s) = try { io.print(s); nil }
    def write_bytes(io, b) = try { io.write(b.to_a.pack("C*")); nil }
    def flush(io) = try { io.flush; nil }

    # ---- processes ----

    def abort
      Signal.trap("ABRT", "SYSTEM_DEFAULT")
      Process.kill("ABRT", $$)
      sleep
    end

    # Looked up only when somebody prints them.
    def frames
      found = Rust.with_those_below(caller_locations)
      -> { Rust.backtrace(found).map { |name, file, line, col| Tuple[+name, file ? Some[+file] : None, line || 0, col || 0] } }
    end

    def frames_text(list, full) = Rust.trace_text(list.map { |name, file, line, col| [name, file.some? ? file.unwrap : nil, line, col] }, full)

    def signal_name(n) = n > 0 && (name = Signal.signame(n)) ? Some["SIG#{name}"] : None

    # How Process.spawn and exec like their arguments.
    def command(argv, vars, clear, dir)
      # Nobody checks the names: a variable `a=b` with the value c is one called a in the end.
      vars, odd = vars.partition { |k, _| !k.empty? && !k.include?("=") }
      env = vars.to_h { |k, v| [k, v.some? ? v.unwrap : nil] }
      odd.each { |k, v| k, rest = k.split("=", 2); env[k] ||= "#{rest}=#{v.unwrap}" if v.some? && rest && !k.empty? }
      argv = [in_path(argv[0], env.fetch("PATH") { clear ? nil : ENV["PATH"] }, dir.some? ? dir.unwrap.s : "."), *argv[1..]] if (clear || env.key?("PATH")) && !argv[0].include?("/")
      opts = { unsetenv_others: clear, close_others: true }
      opts[:chdir] = dir.unwrap.s if dir.some?
      env["FLAME_FUSION_ARG0"] = argv[1] if (again = itself?(argv[0].include?("/") ? File.expand_path(argv[0], opts[:chdir] || ".") : argv[0])) && argv[1] != argv[0]
      return [env, [RbConfig.ruby, RbConfig.ruby], *("--disable-gems" unless defined?(Gem)), argv[0], *argv[2..], opts] if again
      [env, [argv[0], argv[1]], *argv[2..], opts]
    end

    # A new PATH already holds for finding the program itself. Ruby would look in its own.
    def in_path(name, path, dir)
      files = (path || "/usr/bin:/bin").split(":", -1).map { |d| File.join(d.empty? ? "." : d, name) }
      files.select! { |f| File.file?(File.expand_path(f, dir)) }
      files.find { |f| (f = File.expand_path(f, dir); File.executable?(f) || itself?(f)) } || raise(files.empty? ? Errno::ENOENT : Errno::EACCES)
    end

    # A program that starts itself again, by the name it got as its first argument. That is not a file the
    # system knows how to run, unless somebody made it one. A copy of it is as good.
    def itself?(program)
      return false if !File.file?(program) || File.executable?(program) || !File.file?($PROGRAM_NAME)
      File.identical?(program, $PROGRAM_NAME) || File.size(program) == File.size($PROGRAM_NAME) && File.binread(program) == File.binread($PROGRAM_NAME)
    end

    # What the streams of a new process are: [options for Process.spawn, our ends of the pipes, those that are ours to close].
    def streams(kinds, given)
      opts, mine, theirs = {}, [], []
      %i[in out err].each_with_index do |name, i|
        case kinds[i]
        when "null" then opts[name] = File::NULL
        when "open" then opts[name] = given[i].unwrap
        when "piped"
          r, w = IO.pipe(binmode: true)
          w.sync = true
          opts[name], mine[i] = i == 0 ? [r, w] : [w, r]
          theirs << opts[name]
        end
      end
      [opts, mine, theirs]
    end

    def spawn(how, kinds, given, first, group)
      try do
        opts, mine, theirs = streams(kinds, given)
        begin
          *cmd, more = command(*how)
          opts.merge!(more)
          next_group = group.some? ? { pgroup: group.unwrap } : {}
          pid = first.some? ? fork_first(first.unwrap, cmd, opts) : Process.spawn(*cmd, opts.merge(next_group))
        rescue SystemCallError
          mine.compact.each(&:close)
          raise
        ensure
          theirs.each(&:close)
        end
        Tuple[pid, *(0..2).map { |i| mine[i] ? Some[mine[i]] : None }]
      end
    end

    # The new process runs some of our program before it becomes another. What goes wrong there comes back through a pipe.
    def fork_first(first, cmd, opts)
      r, w = IO.pipe(binmode: true)
      $stdout.flush
      pid = Process.fork do
        r.close
        Rust.define_singleton_method(:tell) { |e| abort_with("aborting due to panic at #{place_of(e)}:", panic_message(e)) }
        w.write([replace(first, cmd, opts)].pack("l"))
        w.close
        Process.exit!(1)
      end
      w.close
      code = r.read.unpack1("l")
      r.close
      return pid unless code
      Process.wait(pid)
      raise SystemCallError.new(nil, code)
    end

    # Gives back only what went wrong.
    def replace(first, cmd, opts)
      { in: [STDIN, "r"], out: [STDOUT, "w"], err: [STDERR, "w"] }.each do |name, (io, mode)|
        to = opts[name] or next
        to.is_a?(::String) ? io.reopen(to, mode) : io.reopen(to)
        io.sync = true
        opts.delete(name)
      rescue ArgumentError
        next # for output, but only open for reading: Ruby lets only the next program have it like that
      end
      dir = opts.delete(:chdir)
      Dir.chdir(dir) if dir
      code = first.()
      code == 0 ? Process.exec(*cmd, opts) : code
    rescue SystemCallError => e
      e.errno
    end

    def become(group, ids)
      try do
        uid, gid = ids
        Process::Sys.setgid(gid.unwrap) if gid.some?
        if uid.some?
          begin
            Process.groups = []
          rescue Errno::EPERM
            nil
          end
          Process::Sys.setuid(uid.unwrap)
        end
        Process.setpgid(0, group.unwrap) if group.some?
        nil
      end
    end

    def exec(how, kinds, given, first)
      opts, = streams(kinds, given)
      *cmd, more = command(*how)
      replace(first, cmd, opts.merge(more))
    rescue SystemCallError => e
      e.errno
    end

    def wait(pid, block)
      try do
        _, status = Process.wait2(pid, block ? 0 : Process::WNOHANG)
        status ? Some[status.to_i] : None
      end
    end

    def kill(pid) = try { Process.kill("KILL", pid); nil }

    # Reads two pipes at once, so that neither fills up while we wait for the other.
    def read_both(a, b)
      try { Tuple[*[a, b].map { |io| ::Thread.new { io.some? ? io.unwrap.read.bytes : [] } }.map(&:value)] }
    end

    # ---- sockets ----

    def socket(ip, port, type)
      require "socket"
      addr = Addrinfo.new(["AF_INET", port, ip, ip].tap { |a| a[0] = "AF_INET6" if ip.include?(":") }, nil, type)
      [::Socket.new(addr.pfamily, type), addr]
    end

    def opened(ip, port, type)
      sock, addr = socket(ip, port, type)
      yield sock, addr
      sock.binmode
      sock
    rescue SystemCallError
      sock&.close
      raise
    end

    def numbers(addr)
      ip, scope = addr.ip_address.split("%")
      Tuple[+ip, addr.ip_port, scope ? ::Socket.getifaddrs.find { |i| i.name == scope }&.ifindex.to_i : 0]
    end

    def lookup(host)
      require "socket"
      Ok[Addrinfo.getaddrinfo(host, nil, nil, :STREAM).map { |a| +a.ip_address }]
    rescue SocketError => e
      Err[+e.message.sub(/\Agetaddrinfo[^:]*: /, "")]
    end

    # -2 is a connection that took too long.
    def connect(ip, port, limit)
      try do
        opened(ip, port, :STREAM) do |sock, addr|
          next sock.connect(addr) if limit.none?
          begin
            sock.connect_nonblock(addr)
          rescue Errno::EINPROGRESS
            unless sock.wait_writable(seconds(limit.unwrap))
              sock.close
              return Err[-2]
            end
            code = sock.getsockopt(:SOCKET, :ERROR).int
            raise SystemCallError.new(nil, code) unless code == 0
          end
        end
      end
    end

    def listen(ip, port)
      try do
        opened(ip, port, :STREAM) do |sock, addr|
          sock.setsockopt(:SOCKET, :REUSEADDR, true)
          sock.bind(addr)
          sock.listen(128)
        end
      end
    end

    # On BSD, and so on a Mac, a socket that does not wait hands that on to what it accepts.
    def take_in(sock)
      return sock.accept unless manner(sock)[:nonblocking]
      sock.accept_nonblock.tap { |io, _| manner(io)[:nonblocking] = true if RUBY_PLATFORM.match?(/darwin|bsd/) }
    end

    def accept(sock)
      try do
        io, addr = take_in(sock)
        io.binmode
        Tuple[io, numbers(addr)]
      end
    end

    def udp(ip, port) = try { opened(ip, port, :DGRAM) { |sock, addr| sock.bind(addr) } }
    def udp_connect(sock, ip, port) = try { sock.connect(::Socket.sockaddr_in(port, ip)); nil }
    def send_to(sock, bytes, ip, port) = try { patiently(sock, :write) { sock.send(bytes.to_a.pack("C*"), 0, ::Socket.sockaddr_in(port, ip)) } }

    def receive(sock, n, peek)
      try do
        flags = peek ? ::Socket::MSG_PEEK : 0
        data, from = patiently(sock, :read) { manner(sock)[:nonblocking] ? sock.recvfrom_nonblock(n, flags) : sock.recvfrom(n, flags) }
        Tuple[data.to_s.bytes, from&.ip? ? numbers(from) : Tuple[+"0.0.0.0", 0, 0]]
      end
    end

    def unix_connect(path) = unix(path) { |sock, addr| sock.connect(addr) }
    def unix_listen(path) = unix(path) { |sock, addr| sock.bind(addr); sock.listen(128) }

    def unix_datagram(path) = unix(path, :DGRAM) { |sock, addr| sock.bind(addr) }
    def unix_loose = (require "socket"; try { ::Socket.new(:UNIX, :DGRAM).tap(&:binmode) })
    def unix_meet(sock, path) = try { sock.connect(unix_address(path)); nil }
    def unix_send(sock, bytes, path) = try { patiently(sock, :write) { sock.send(bytes.to_a.pack("C*"), 0, unix_address(path)) } }

    def unix_receive(sock, n)
      try do
        data, from = patiently(sock, :read) { manner(sock)[:nonblocking] ? sock.recvfrom_nonblock(n) : sock.recvfrom(n) }
        Tuple[data.to_s.bytes, from&.unix? ? unix_path(from) : None]
      end
    end

    def unix_address(path) = path.s.empty? ? raise(Errno::EINVAL) : ::Socket.sockaddr_un(path.s)

    def unix(path, kind = :STREAM)
      require "socket"
      try do
        sock = ::Socket.new(:UNIX, kind)
        sock.binmode
        yield sock, unix_address(path)
        sock
      rescue SystemCallError
        sock.close
        raise
      end
    end

    def unix_accept(sock)
      try do
        io, addr = take_in(sock)
        io.binmode
        Tuple[io, unix_path(addr)]
      end
    end

    def unix_pair(kind = :STREAM)
      require "socket"
      try { Tuple[*::Socket.pair(:UNIX, kind).each(&:binmode)] }
    end

    def unix_name(sock, peer) = try { unix_path(peer ? sock.remote_address : sock.local_address) }
    def unix_path(addr) = (s = addr.unix_path).empty? ? None : Some[Path[+s]]

    def socket_name(sock, peer) = try { numbers(peer ? sock.remote_address : sock.local_address) }
    def shutdown(sock, how) = try { sock.shutdown({ "read" => :RD, "write" => :WR, "both" => :RDWR }[how]); nil }

    # How a socket reads and writes. That is up to the socket, however many handles there are to it, and a
    # copy of an IO has the same instance variables.
    def manner(io) = io.instance_variable_get(:@manner) || io.instance_variable_set(:@manner, {})

    # The system counts in microseconds, and in at least one of them; its seconds have 64 bits.
    def set_timeout(io, which, ns)
      secs, rest = ns.unwrap.divmod(1_000_000_000) if ns.some?
      manner(io)[which.to_sym] = secs && [[secs, (1 << 63) - 1].min * 1_000_000 + rest / 1000, 1].max * 1000
      nil
    end
    def timeout(io, which) = (ns = manner(io)[which.to_sym]) ? Some[ns] : None

    def set_nonblocking(io, on)
      require "io/nonblock"
      try do
        io.nonblock = on
        manner(io)[:nonblocking] = on
        nil
      end
    end

    OPTIONS = { "broadcast" => %i[SOCKET BROADCAST], "error" => %i[SOCKET ERROR], "nodelay" => %i[TCP NODELAY], "only_v6" => %i[IPV6 V6ONLY],
                "loop_v4" => %i[IP MULTICAST_LOOP], "ttl_v4" => %i[IP MULTICAST_TTL], "loop_v6" => %i[IPV6 MULTICAST_LOOP] }.freeze
    def option(sock, name) = OPTIONS[name] || (sock.local_address.ipv6? ? %i[IPV6 UNICAST_HOPS] : %i[IP TTL])
    def sockopt(sock, name) = try { sock.getsockopt(*option(sock, name)).int }
    def membership(sock, join, group, interface)
      how = group.size == 4 ? [:IP, join ? :ADD_MEMBERSHIP : :DROP_MEMBERSHIP] : [:IPV6, join ? :JOIN_GROUP : :LEAVE_GROUP]
      try { sock.setsockopt(*how, (group.to_a + interface.to_a).pack("C*")); nil }
    end

    def set_sockopt(sock, name, value) = try { sock.setsockopt(*option(sock, name), value); nil }

    # ---- files ----

    def read_file(path) = try { File.binread(path.s).bytes }
    def read_text(path) = try { utf8(File.binread(path.s).force_encoding("UTF-8")) }
    def write_file(path, bytes) = try { File.binwrite(path.s, bytes.to_a.pack("C*")); nil }

    def open_flags(read, write, append, truncate, create)
      flags = if append
        File::APPEND | (read ? File::RDWR : File::WRONLY)
      else
        write ? (read ? File::RDWR : File::WRONLY) : File::RDONLY
      end
      flags |= File::TRUNC if truncate
      flags |= { "new" => File::CREAT | File::EXCL, "yes" => File::CREAT, "no" => 0 }[create]
      flags
    end

    def open(path, flags, mode)
      try { File.for_fd(IO.sysopen(path.s, flags | File::BINARY, mode), flags & ~(File::CREAT | File::EXCL | File::TRUNC)).tap(&:binmode) }
    end

    # For Ruby to wait: macOS counts to three years.
    def seconds(ns) = Rational(ns, 1_000_000_000).clamp(0, 100_000_000)

    # Ruby likes its pipes and sockets non-blocking; Rust's only are if the program says so.
    def patiently(io, how)
      raise Errno::EAGAIN if manner(io)[how] && !ready(io, how)
      yield
    rescue Errno::EAGAIN
      raise if manner(io)[:nonblocking] || !ready(io, how)
      retry
    end

    def ready(io, how)
      ns = manner(io)[how]
      limit = ns && seconds(ns)
      how == :read ? io.wait_readable(limit) : io.wait_writable(limit)
    end

    # (`sysread` waits, even where the socket itself would not.)
    def next_bytes(io, n) = patiently(io, :read) { manner(io)[:nonblocking] ? io.read_nonblock(n) : io.sysread(n) }

    def read(io, n)
      try do
        raise Errno::EBADF if n == 0 && io.is_a?(::File) && io.fcntl(3) & 3 == 1 # F_GETFL: only for writing
        n == 0 ? [] : next_bytes(io, n).bytes
      rescue EOFError
        []
      end
    end

    def read_rest(io)
      try do
        out = +"".b
        begin
          loop { out << next_bytes(io, 65536) }
        rescue EOFError
          nil
        end
        out.bytes
      end
    end

    def write(io, bytes)
      data = bytes.to_a.pack("C*")
      try { patiently(io, :write) { manner(io)[:nonblocking] ? io.write_nonblock(data) : io.syswrite(data) } }
    end

    # What was open when its number was asked for: whoever makes something of the number has that socket's timeouts again.
    KNOWN = {}

    def number(io) = io.fileno.tap { |fd| KNOWN[fd] = manner(io) }
    def release(io) = (io.autoclose = false; number(io))

    def adopt(fd, strict)
      raw = ::File.for_fd(fd, autoclose: false)
      if raw.stat.socket?
        require "socket"
        io = ::Socket.for_fd(fd)
      else
        io = (raw.stat.file? ? ::File : ::IO).for_fd(fd, raw.fcntl(3) & 3) # F_GETFL
      end
      io.binmode
      io.instance_variable_set(:@manner, KNOWN.delete(fd) || (raw.fcntl(3) & ::File::NONBLOCK == 0 ? {} : { nonblocking: true }))
      io
    rescue Errno::EBADF
      Missing.new(fd, strict)
    end

    # A number that nothing is open under. Nobody notices before it is used.
    class Missing
      attr_reader :fileno
      attr_writer :autoclose

      def initialize(fd, strict) = (@fileno, @strict = fd, strict)
      def closed? = !@strict
      def close = Rust.abort_with("fatal runtime error: IO Safety violation: owned file descriptor already closed, aborting")
      def dup = raise(Errno::EBADF)
      def method_missing(*, **) = raise(Errno::EBADF)
      def respond_to_missing?(*) = true
    end
    def close(io) = (io.close unless io.closed?; nil)
    def pipe = try { Tuple[*IO.pipe(binmode: true)] }
    def duplicate(io) = try { manner(io); io.dup }
    def sync(io, metadata) = try { metadata ? io.fsync : io.fdatasync; nil }
    def truncate(io, size)
      try { io.truncate(size); nil }.then { |r| r.is_a?(Err) && r.unwrap_err == Errno::EBADF::Errno ? Err[Errno::EINVAL::Errno] : r }
    end

    def seek(io, offset, whence) = try { io.sysseek(offset, whence) }
    def pwrite(io, bytes, offset) = try { io.pwrite(bytes.to_a.pack("C*"), offset) }

    def pread(io, n, offset)
      try do
        n == 0 ? [] : io.pread(n, offset).bytes
      rescue EOFError
        []
      end
    end

    LOCKS = { "exclusive" => File::LOCK_EX, "shared" => File::LOCK_SH, "unlock" => File::LOCK_UN }.freeze
    def flock(io, how) = try { io.flock(LOCKS[how.delete_prefix("try ")] | (how.start_with?("try") ? File::LOCK_NB : 0)) == 0 }

    def nanos(time) = time.to_i * 1_000_000_000 + time.nsec

    def stat_of(st)
      born = begin
        st.birthtime
      rescue NotImplementedError
        st.ctime
      end
      Std::Stat[mode: st.mode, size: st.size, modified: nanos(st.mtime), accessed: nanos(st.atime), created: nanos(born),
           changed: nanos(st.ctime), dev: st.dev, ino: st.ino, nlink: st.nlink, uid: st.uid, gid: st.gid, rdev: st.rdev,
           blksize: st.blksize, blocks: st.blocks]
    end

    def stat(path, follow) = try { stat_of(follow ? File.stat(path.s) : File.lstat(path.s)) }
    def fstat(io) = try { stat_of(io.stat) }
    def chmod(path, mode) = try { File.chmod(mode & 0o7777, path.s); nil }
    def fchmod(io, mode) = try { io.chmod(mode & 0o7777); nil }
    def moment(ns) = Time.at(ns / 1_000_000_000, ns % 1_000_000_000, :nsec)

    # `at` is a path, or a file that is open. Only those times change that are there.
    def set_times(at, follow, accessed, modified, created)
      try do
        open = !at.is_a?(Path)
        next set_times_on_mac(open ? at.fileno : at.s, follow, 0x200 => created, 0x400 => modified, 0x1000 => accessed) if OS == "macos"
        old = open ? at.stat : follow ? File.stat(at.s) : File.lstat(at.s)
        times = [accessed.some? ? moment(accessed.unwrap) : old.atime, modified.some? ? moment(modified.unwrap) : old.mtime]
        follow ? File.utime(*times, open ? "/dev/fd/#{at.fileno}" : at.s) : File.lutime(*times, at.s)
        nil
      end
    end

    # As std does it: `struct attrlist` says which, and a buffer has a timespec for each, in this order.
    def set_times_on_mac(at, follow, times)
      Rust.load_fiddle
      times = times.select { |_, t| t.some? }
      int, ptr = Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP
      name, type = at.is_a?(::Integer) ? ["fsetattrlist", int] : ["setattrlist", ptr]
      set = Fiddle::Function.new(Fiddle.dlopen(nil)[name], [type, ptr, ptr, Fiddle::TYPE_SIZE_T, int], int)
      buffer = times.values.map { |t| t.unwrap.divmod(1_000_000_000).pack("qq") }.join
      failed = set.call(at, [5, 0, times.keys.sum, 0, 0, 0, 0].pack("SSL5"), buffer, buffer.bytesize, follow ? 0 : 1) != 0
      raise SystemCallError.new(nil, Fiddle.last_error) if failed
    end

    def chown(path, follow, uid, gid)
      ids = [uid, gid].map { |id| id.some? ? id.unwrap : nil }
      try { follow ? File.chown(*ids, path.s) : File.lchown(*ids, path.s); nil }
    end

    def fchown(fd, uid, gid) = try { File.for_fd(fd, autoclose: false).chown(*[uid, gid].map { |id| id.some? ? id.unwrap : nil }); nil }
    def chroot(path) = try { Dir.chroot(path.s); nil }

    # "0o100644 (-rw-r--r--)"
    def show_mode(mode)
      kind = { 0o04 => "d", 0o06 => "b", 0o02 => "c", 0o12 => "l", 0o01 => "p", 0o10 => "-" }[mode >> 12]
      number = format("0o%06o", mode)
      return number unless kind
      bits = 8.downto(0).map { |i| mode[i] == 1 ? "xwr"[i % 3] : "-" }
      [[2, 11, "s"], [5, 10, "s"], [8, 9, "t"]].each { |at, bit, c| bits[at] = bits[at] == "x" ? c : c.upcase if mode[bit] == 1 }
      "#{number} (#{kind}#{bits.join})"
    end

    def describe_file(io)
      flags = io.fcntl(3) & 3 # F_GETFL
      path = if RUBY_PLATFORM.include?("darwin")
        io.fcntl(50, buf = "\0".b * 1024) && buf[/\A[^\0]*/n].force_encoding("UTF-8") # F_GETPATH
      else
        File.readlink("/proc/self/fd/#{io.fileno}")
      end
      "File { fd: #{io.fileno}, path: #{Rust.debug(path)}, read: #{flags != 1}, write: #{flags != 0} }"
    end

    def children(path) = try { Dir.children(path.s, encoding: "UTF-8") }
    def mkdir(path, mode) = try { Dir.mkdir(path.s, mode); nil }
    def rmdir(path) = try { Dir.rmdir(path.s); nil }

    def unlink(path)
      try do
        # Ruby's own check would report a directory as EPERM on some systems.
        File.unlink(path.s)
        nil
      end
    end

    def rename(from, to) = try { File.rename(from.s, to.s); nil }

    # link() on macOS goes to what a symbolic link leads to, linkat() to the link itself.
    def link(from, to)
      try do
        next File.link(from.s, to.s) && nil unless OS == "macos" && File.symlink?(from.s)
        Rust.load_fiddle
        here, int, text = -2, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP
        linkat = Fiddle::Function.new(Fiddle.dlopen(nil)["linkat"], [int, text, int, text, int], int)
        raise SystemCallError.new(nil, Fiddle.last_error) unless linkat.call(here, from.s, here, to.s, 0) == 0
      end
    end

    def symlink(from, to) = try { File.symlink(from.s, to.s); nil }
    def readlink(path) = try { Path[+File.readlink(path.s).force_encoding("UTF-8")] }
    def realpath(path) = try { Path[+File.realpath(path.s).force_encoding("UTF-8")] }

    def copy(from, to)
      try do
        mode = File.stat(from.s).mode & (OS == "macos" && !File.exist?(to.s) ? 0o1777 : 0o7777) # a new file there does not run as its owner
        n = IO.copy_stream(from.s, to.s)
        File.chmod(mode, to.s)
        File.stat(from.s).then { |st| File.utime(st.atime, st.mtime, to.s) } if OS == "macos" && File.file?(to.s)
        n
      end
    end

    def remove_tree(path)
      drop = lambda do |p|
        next File.unlink(p) if File.symlink?(p) || !File.directory?(p)
        Dir.children(p).each { |c| drop.(File.join(p, c)) }
        Dir.rmdir(p)
      end
      try do
        raise Errno::ENOTDIR if !File.lstat(path.s).directory? && !File.symlink?(path.s)
        drop.(path.s)
        nil
      end
    end

    # ---- text ----

    def utf8_bytes(bytes) = utf8(text(bytes))
    def index(byte, bytes) = (i = bytes.index(byte)) ? Some[i] : None
    def text(bytes) = bytes.pack("C*").force_encoding("UTF-8")
    def utf8(s) = s.valid_encoding? ? Some[s] : None
    def into_utf8(s) = s.valid_encoding? ? Ok[s] : Err[s]
    def lossy(s) = s.valid_encoding? ? Cow::Borrowed[s] : Cow::Owned[s.scrub("\u{FFFD}")]
    def swap_case(s, how) = s.b.public_send(how, :ascii).force_encoding("UTF-8")
    def append(to, s) = (to << s; nil)

    # "a.b.c" is "a.b" and "c". Names like ".vimrc" and ".." have no extension.
    def split_at_last_dot(name)
      at = name.b.rindex(".")
      return Tuple[Some[name], None] if at == 0 || name == ".."
      return Tuple[None, Some[name]] unless at
      Tuple[Some[name.byteslice(0, at)], Some[name.byteslice(at + 1..)]]
    end

    def before_first_dot(name)
      at = name == ".." ? nil : name.b.index(".", 1)
      at ? name.byteslice(0, at) : name
    end
  end
end

class String
  def as_path = Rust::Path[self]
end
