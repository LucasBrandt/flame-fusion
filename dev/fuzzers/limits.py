"""How long a program of dev/fuzz gets."""
import signal, subprocess


class CutShort(Exception):
    pass


# The limit is in seconds of the processor, which a busy machine does not take from it, or macOS while it looks a new program over before
# its first run; `wait`, by the clock, is for what only waits. What is over a limit says nothing about what the program does, so nobody
# gets to compare it.
def run(command, who, seconds=60, wait=180):
    limited = ["/bin/sh", "-c", f'ulimit -t {seconds}; exec "$@"', "sh", *command]
    try:
        r = subprocess.run(limited, capture_output=True, timeout=wait, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        raise CutShort(who) from None
    if r.returncode in (-signal.SIGXCPU, -signal.SIGKILL):
        raise CutShort(who)
    return r.returncode, r.stdout, r.stderr.decode(errors="replace")


def twice(command, who):
    try:
        return run(command, who)
    except CutShort:
        return run(command, who)
