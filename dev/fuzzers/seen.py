"""Which of several things of one name is it? Modules that declare functions, constants, types, macros, traits and modules under four
names, seen from near or from everywhere, written out or by a macro, and import them from each other: one by one, by globs, under other names.

Each module asks for each name in each way there is, one to a line. rustc says which of these lines are no program; `mended` takes them out.
"""
import random

NAMES = ["f", "g", "A", "B"]
TRAITS = ["C", "D"]  # and some types


class Seen:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.n = 0
        s.modules = []  # paths
        s.enums = []
        s.out = []

    def c(s, *a): return s.r.choice(a)
    def num(s): s.n += 1; return s.n

    def vis(s, path):
        k = s.r.randrange(12)
        if k < 5: return "pub "
        if k < 8 or not path: return ""
        if k == 8: return "pub(crate) "
        if k == 9: return "pub(super) "
        return "pub(in crate" + "".join("::" + p for p in path[:s.r.randrange(len(path))]) + ") "

    # Something of that name: what it is, the namespaces it takes, and its text.
    def item(s, path, name):
        v, n = s.vis(path), s.num()
        k = s.r.randrange(10)
        shown = f"impl {name} {{ pub fn id() -> i32 {{ {n} }} }}"
        derive = s.c("", "", "#[derive(Clone)] ")
        if name in TRAITS:
            if s.r.random() < .3: return "t", f"{derive}{s.c('', '', v)}struct {name} {{}} {shown}"
            return "t", f"{v}trait {name} {{ const TOLD: i32 = {n}; fn told(&self) -> i32 {{ {n} }} fn tell() -> i32 {{ {n} }} }} impl {name} for u8 {{}}"
        if k < 3: return "v", f"{v}fn {name}() -> i32 {{ {n} }}"
        if k == 3: return "v", f"{v}{s.c('const', 'static')} {name}: i32 = {n};"
        if k == 4: return "t", f"{derive}{v}struct {name} {{}} {shown}"
        if k == 5: return "vt", f"{derive}{v}struct {name}; {shown}"
        if k == 6: return "vt", f"{derive}{v}struct {name}({s.c('', 'pub ', 'pub(crate) ')}i32); {shown}"
        if k == 7: return "t", f"{v}type {name} = crate::Told<{n}>;"
        if k == 8:
            s.enums.append(path + [name])
            some = s.r.sample(NAMES, 2)
            return "t", f"{derive}{v}enum {name} {{ {some[0]}{s.c('', '(i32)', ' { x: i32 }')}, {some[1]} }} {shown}"
        return "m", f"macro_rules! m{n} {{ () => {{ {n} }} }} {s.c('', 'pub(crate) ', 'pub(super) ' if path else '')}use m{n} as {name};"

    def module(s, path, depth):
        s.modules.append(path)
        pad = ""
        taken, uses = set(), s.out
        for _ in range(s.r.randrange(1, 5)):
            name = s.r.choice(NAMES + TRAITS)
            spaces, text = s.item(path, name)
            if any((x, name) in taken for x in spaces):
                continue
            taken |= {(x, name) for x in spaces}
            if s.r.random() < .15 and spaces != "m" and "enum" not in text:
                n = s.num()
                text = f"macro_rules! w{n} {{ () => {{ {text} }} }} w{n}!();"
            s.out.append(pad + text)
        # Where the imports go is known once all modules are.
        for _ in range(s.r.randrange(1, 5)):
            s.out.append(("use", path))
        if depth:
            for _ in range(s.r.randrange(0, 3) if path else 3):
                n = s.num()
                name = s.r.choice(NAMES) if path and s.r.random() < .4 else f"m{n}"
                if ("t", name) in taken:
                    continue
                taken.add(("t", name))
                s.out.append(f"{s.vis(path)}mod {name} {{ pub fn who() -> i32 {{ {n} }}")
                s.module(path + [name], depth - 1)
                s.out.append("}")
        s.out.append(("ask", path))

    def use(s, path):
        crate = lambda p: "::".join(["crate"] + p)
        if s.enums and s.r.random() < .15:
            return f"use {crate(s.r.choice(s.enums))}::*;"
        to = crate(s.r.choice([m for m in s.modules if m != path]))
        k = s.r.randrange(10)
        name = s.r.choice(NAMES + TRAITS)
        if k < 5: return f"use {to}::*;"
        if k < 8: return f"use {to}::{name};"
        if k == 8: return f"use {to}::{name} as {s.r.choice(TRAITS if name in TRAITS else NAMES)};"
        return f"use {to}::{name}::{{self}};"

    def forms(s, x):
        return [f"{x}()", f"{x} + 0", f"{x}::id()", f"{x}::who()", f"{x}!()", f"{{ match 0 {{ {x} => 0, _ => 1 }} }}"]

    def ask(s, path):
        out = [f"pub fn ask{'_'.join([''] + path)}() {{"]
        n = 0
        def line(text):
            nonlocal n
            n += 1
            out.append(f'    println!("{"/".join(path)} {n}: {{}}", {text});')
        for x in NAMES:
            for form in s.forms(x):
                line(form)
        for form in ["5u8.told()", "u8::tell()", "u8::TOLD", "C::id()", "D::id()", "{ fn all<T: C>(t: T) -> i32 { t.told() } all(5u8) }", "{ use C as E; 5u8.told() }"]:
            line(form)
        # The same in a block, with imports of its own, and variables around it.
        for _ in range(10):
            x = s.r.choice(NAMES)
            form = s.r.choice(s.forms(x) + ["5u8.told()", "u8::tell()", "u8::TOLD"])
            around = s.c("", f"let {x} = || -1; ", f"let {x} = -2; ", f"fn {x}() -> i32 {{ -3 }} ", f"const {x}: i32 = -4; ")
            line(f"{{ {around}{{ {s.use(path)} {form} }} }}")
        for m in s.r.sample(s.modules, min(2, len(s.modules))):
            line("::".join(["crate"] + m) + "::" + s.r.choice(s.forms(s.r.choice(NAMES))[:5]))
        return out + ["}"]

    def prog(s):
        s.module([], 2)
        out = ["#![allow(warnings)]", "pub struct Told<const N: i32>; impl<const N: i32> Told<N> { pub fn id() -> i32 { N } }"]
        for x in s.out:
            if isinstance(x, str): out.append(x)
            elif x[0] == "use": out.append(s.vis(x[1]) + s.use(x[1]))
            else: out += s.ask(x[1])
        out.append("fn main() {")
        # A module that cannot be seen from here has to be asked by one that can: each asks those in it.
        text = []
        for line in out:
            text.append(line)
        inner = {tuple(m): [k for k in s.modules if k[:-1] == m and k] for m in s.modules}
        for i, line in enumerate(text):
            for m in s.modules:
                if line == f"pub fn ask{'_'.join([''] + m)}() {{":
                    text[i] = line + "".join(f" self::{k[-1]}::ask{'_'.join([''] + k)}();" for k in inner[tuple(m)])
        return "\n".join(text + ["    ask();", "}"]) + "\n"
