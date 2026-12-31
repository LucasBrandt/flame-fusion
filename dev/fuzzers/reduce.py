#!/usr/bin/env python3
"""Makes what dev/fuzz found small: leaves out statements, branches and whole lines for as long as rustc and Flame Fusion still differ
in the same way.

  python3 dev/fuzzers/reduce.py target/fuzz/closures/17.rs         the first function in there that differs
  python3 dev/fuzzers/reduce.py target/fuzz/closures/17.rs f3 f9   these

For programs made of functions `fn f3() { .. }` of one line each, which `main` calls on a line of its own; of any other, or after
`--lines`, it takes out lines, and then parts of those that are left. Prints what is left, and writes it to target/fuzz/reduced/.
Needs rustc, and target/debug/fuse or what $FLAME_FUSION says; $FLAME_FUSION_FLAGS as for dev/fuzz.
"""
import fcntl, itertools, os, re, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from limits import CutShort, run, twice

if len(sys.argv) < 2: sys.exit(__doc__)
FILE = os.path.abspath(sys.argv[1])
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
FLAME_FUSION = os.environ.get("FLAME_FUSION", "target/debug/fuse")
OUT = "target/fuzz/reduced"
os.makedirs(OUT, exist_ok=True)
SOURCE = open(FILE).read()
EDITION = SOURCE[12:16] if SOURCE.startswith("// edition: ") else "2021"
LINES = SOURCE.split("\n")
FUNCTION = re.compile(r"fn (f\d+)\(")
CALL = re.compile(r'\s*(?:all\("(f\d+)"|print!\("(f\d+): "\)|.*(?:catch_unwind|all)\((f\d+)\))')
KEEP = ("// edition", "#!", "use ", "fn main", "fn all(", "  panic", "}")
numbers = itertools.count()
pool = ThreadPoolExecutor(6)


# One of the places that all scripts share: see tests/slots.rb.
@contextmanager
def slot():
    paths = [os.path.join(tempfile.gettempdir(), f"flame-fusion-slot-{i}") for i in range(max(os.cpu_count() - 4, 2))]
    while True:
        for path in paths:
            f = open(path, "a")
            try:
                fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                f.close()
                continue
            try:
                yield
            finally:
                f.close()
            return
        time.sleep(0.05)


def text(ran):
    return ran[0], ran[1].decode(errors="replace"), ran[2]


# What rustc's program does and what ours does; None if rustc says no, or its program takes too long.
def both(source):
    base = f"{OUT}/try-{os.getpid()}-{next(numbers)}"
    with open(base + ".rs", "w") as f: f.write(source)
    lints = [x for lint in ("arithmetic_overflow", "unconditional_panic", "overflowing_literals") for x in ("-A", lint)]
    want = None
    try:
        with slot():
            if run(["rustc", "--edition", EDITION, "-Copt-level=0", "-Cdebuginfo=0", "-Awarnings", *lints, base + ".rs", "-o", base + ".bin"], "rustc")[0]: return None
            want = text(twice([base + ".bin"], "rustc's program"))
            code, _, err = run([FLAME_FUSION, *os.environ.get("FLAME_FUSION_FLAGS", "").split(), "--edition", EDITION, base + ".rs", "-o", base + ".rb"], "fuse")
            return want, (code, "REJECTED " + err.split("\n")[0], err) if code else text(run(["ruby", base + ".rb"], "our program"))
    except CutShort as e:
        return want and (want, (None, f"CUT SHORT: {e}", ""))
    finally:
        for end in (".rs", ".bin", ".rb"):
            if os.path.exists(base + end): os.remove(base + end)


# In which way they differ, if they do.
def way(source):
    found = both(source)
    if found is None or found[0][:2] == found[1][:2]: return None
    code, out, err = found[1]
    if out.startswith("REJECTED") or code is None: return out[:90]
    crash = re.search(r"undefined (?:local variable or )?method '[^']*'|\((\w+Error)\)", err)
    return "CRASH " + re.sub(r"\w*\d\w*", "N", crash.group(0)) if crash and code else "DIFFERENT"


# The program with only these functions: name -> text.
def only(kept):
    out = []
    for line in LINES:
        function = FUNCTION.match(line)
        call = CALL.match(line) if "fn " not in line else None
        name = function.group(1) if function else call and next(g for g in call.groups() if g)
        if name and name not in kept: continue
        out.append(kept[name] if function else line)
    return "\n".join(out)


# Every piece of a body that looks like a statement or an operand, at any depth, longest first.
def pieces(body):
    out, starts, opens, i = set(), [0], [], 0
    while i < len(body):
        c = body[i]
        if c == '"':
            i += 1
            while body[i] != '"': i += 2 if body[i] == "\\" else 1
        elif c == "'" and i + 2 < len(body) and (body[i + 2] == "'" or body[i + 1] == "\\"):
            i = body.index("'", i + 3 if body[i + 1] == "\\" else i + 1)
        elif c in "({[":
            opens.append(c)
            starts.append(i + 1)
        elif c in ")}]":
            out.add((starts.pop(), i))
            if opens.pop() == "{" and not body[i + 1:].lstrip().startswith(("else", ".", ")", ";", ",", "?", "}")):
                out.add((starts[-1], i + 1))
                starts[-1] = i + 1
        elif c == ";" or c == "," and opens:
            out.add((starts[-1], i + 1))
            starts[-1] = i + 1
        i += 1
    return sorted(((a, b) for a, b in out if body[a:b].strip()), key=lambda x: x[0] - x[1])


def smaller(body):
    if any(body.count(a) != body.count(b) for a, b in ("()", "[]", "{}")): return []
    out = [body[:a] + body[b:] for a, b in pieces(body)]
    out += [body[:m.start()] + m.group(1) + body[m.end():] for m in re.finditer(r"\{ ([^{}]*) \}", body)]
    for m in re.finditer(r"if [^{}]*? \{ ([^{}]*) \}(?: else \{ ([^{}]*) \})?", body):
        out += [body[:m.start()] + x + body[m.end():] for x in m.groups() if x is not None]
    return [*dict.fromkeys(x for x in out if x != body)]


def first(options, fits):
    for k in range(0, len(options), 12):
        for x, ok in zip(options[k:k + 12], pool.map(fits, options[k:k + 12])):
            if ok: return x
    return None


def shrink(text, fits):
    k, end = text.index("{") + 1, text.rindex("}")
    head, body = text[:k], text[k:end]
    while (less := first(smaller(body), lambda x: fits(head + x + "}"))) is not None: body = less
    return head + body + "}"


def reduce(name, all_functions):
    kept = {name: all_functions[name]}
    want = way(only(kept))
    if want is None: # something in another one has to do with it
        kept = dict(all_functions)
        want = way(only(kept))
        if want is None: return print(name, "does not differ")
        size = len(kept) // 2
        while size:
            for k in range(0, len(all_functions), size):
                gone = [n for n in [*all_functions][k:k + size] if n != name]
                less = {n: x for n, x in kept.items() if n not in gone}
                if less != kept and way(only(less)) == want: kept = less
            size //= 2
    for n in [*kept]: kept[n] = shrink(kept[n], lambda x: way(only({**kept, n: x})) == want)
    lines = only(kept).split("\n")
    size = max(1, len(lines) // 4)
    while size:
        k = 0
        while k < len(lines):
            less = lines[:k] + [x for x in lines[k:k + size] if x.startswith(KEEP)] + lines[k + size:]
            if less != lines and way("\n".join(less)) == want: lines = less
            else: k += size
        size //= 2
    source = "\n".join(lines)
    path = f"{OUT}/{os.path.basename(os.path.dirname(FILE))}-{os.path.basename(FILE)[:-3]}-{name}.rs"
    with open(path, "w") as f: f.write(source)
    tell(path, want, source, *kept.values())


def tell(path, want, source, *shown):
    theirs, ours = both(source)
    print(f"{path}: {want}", *(shown or [source]), sep="\n")
    differ = next(((a, b) for a, b in itertools.zip_longest(theirs[1].split("\n"), ours[1].split("\n"), fillvalue="") if a != b), None)
    if differ: print(f"  - {differ[0][:200]}\n  + {differ[1][:200]}")
    if theirs[0] != ours[0]: print(f"  exit {ours[0]}, not {theirs[0]}: {ours[2][:300]}")


# Half of the lines, a quarter and so on: all of a round that can go at once, else one after another.
def without_lines(lines, fits):
    size = max(1, len(lines) // 2)
    while True:
        k, before = 0, len(lines)
        while k < len(lines):
            cuts = [(i, i + size) for i in range(k, min(len(lines), k + 6 * size), size)]
            cut = lambda some: [x for i, x in enumerate(lines) if not any(a <= i < b for a, b in some)]
            good = [c for c, ok in zip(cuts, pool.map(lambda c: fits("\n".join(cut([c]))), cuts)) if ok]
            while len(good) > 1 and not fits("\n".join(cut(good))): good.pop()
            gone = sum(min(b, len(lines)) - a for a, b in good)
            k = cuts[-1][1] - gone
            lines = cut(good)
        if size == 1 and len(lines) == before: return lines
        size = max(1, size // 2)


def reduce_lines(source):
    want = way(source)
    if want is None: sys.exit("does not differ")
    fits = lambda x: way(x) == want
    lines = without_lines(source.split("\n"), fits)
    for k in range(len(lines)):
        while (less := first(smaller(lines[k]), lambda x: fits("\n".join(lines[:k] + [x] + lines[k + 1:])))) is not None: lines[k] = less
    source = "\n".join(without_lines(lines, fits))
    path = f"{OUT}/{os.path.basename(os.path.dirname(FILE))}-{os.path.basename(FILE)}"
    with open(path, "w") as f: f.write(source)
    tell(path, want, source)


functions = {m.group(1): line for line in LINES if (m := FUNCTION.match(line))}
names = sys.argv[2:]
if names == ["--lines"] or not functions:
    reduce_lines(SOURCE)
    sys.exit()
if not names:
    if way(SOURCE) is None: sys.exit("does not differ")
    one = first([*functions], lambda n: way(only({n: functions[n]})) is not None)
    names = [one or sys.exit("no function differs by itself: say which one to start from")]
for name in names: reduce(name, functions)
