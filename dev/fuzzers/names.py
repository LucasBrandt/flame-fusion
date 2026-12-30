"""Things that are called the same: modules, functions, types, constants, variables, fields, methods, macros and labels take their
names from one small pool, together with what Ruby, its runtime and the compiler itself use.

What a name stands for at each place is kept track of here, as rustc would, so that every program is right as it is written.
"""
import random

LOW = ["x", "a", "b", "me", "tmp_1", "tmp", "tmp", "tmp_2", "x_2", "a_2", "it", "print", "puts", "p", "raise", "format", "send", "hash", "class", "method", "proc", "lambda", "new", "nil", "end", "begin", "ensure", "def",
       "then", "next_", "redo", "object_id", "freeze", "dup", "tap", "string", "test", "exit", "open", "system", "rust", "main_", "v", "i32_", "display", "initialize", "inspect", "name", "to_s", "call", "size",
       "x1", "_1", "__1", "_1_", "_2", "_0", "part", "hollow", "with_parts", "put_in", "caller_locations", "method_added", "singleton_method_added", "gem", "class_", "end_", "nil_", "not", "and", "or", "unless", "when", "module", "yield_", "retry", "undef", "alias", "defined", "_x", "drop_", "fn_a", "a_v2", "a_i32", "w_t", "cur", "loop_", "tuple", "array", "sum", "e", "rescue", "elsif", "until", "case", "catch", "fail", "warn", "gets", "rand", "sleep", "trap", "fork", "exec", "require", "load", "binding", "eval", "srand", "instance_of", "respond_to", "extend", "include", "private_", "public_", "attr", "display_", "itself", "clone_", "equal", "nonzero", "coerce", "to_i", "to_a", "to_str", "each", "map", "first", "last", "min", "max", "count", "zip"]
UP = ["A", "B", "X", "S", "Rust", "Tuple", "Array", "Object", "String_", "Kernel", "Integer", "Hash", "Set", "Struct", "Enum", "Module", "Class", "Comparable", "Range_", "Symbol", "Proc", "Iter", "Ref", "Cell_", "Panic", "Error", "Unit", "Main", "Data", "Method", "Float", "Process", "Thread", "File_", "Dir", "Time", "Random", "Math", "Signal", "Ruby", "None_", "Bool", "Slice", "Dyn", "Rc_", "Tests", "NilClass", "TrueClass", "Encoding", "Exception", "StandardError", "Numeric", "GC", "Ractor", "ENV", "ARGV", "DATA", "K", "N", "AB", "Ab", "A_B"]


class Names:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.low = [*{n: 0 for n in s.r.sample(LOW, 9) + ["x", "a"]}]
        s.up = s.r.sample(UP, 7)
        s.n = 0

    def c(s, *a): return s.r.choice(a)
    def num(s): s.n += 1; return s.n

    # A module: what is in it, by namespace. Values: fn (args, ret i32), const. Types: struct, enum, module.
    # Each entry: kind, and how to make text for a use, given the path to it.
    def module(s, name, depth, path):
        m = {"name": name, "values": {}, "types": {}, "macros": {}, "out": [], "path": path}
        for _ in range(s.r.randrange(3, 8)):
            k = s.r.randrange(10)
            low, up = s.r.choice(s.low), s.r.choice(s.up)
            if k < 3 and low not in m["values"]:
                n = s.r.randrange(3)
                m["values"][low] = ("fn", n)
                ps = ", ".join(f"{p}: i32" for p in s.r.sample(s.low, n))
                m["out"].append(("fn", low, ps))
            elif k == 3 and up not in m["values"]:
                m["values"][up] = (s.c("const", "static"), 0)
                m["out"].append((m["values"][up][0], up, s.num()))
            elif k < 6 and up not in m["types"]:
                kind = s.c("struct", "tuple", "enum", "unit")
                if kind in ("tuple", "unit") and up in m["values"]: continue
                fields = s.r.sample(s.low, s.r.randrange(1, 3))
                vs = s.r.sample(s.up, 2)
                ms = s.r.sample(s.low, 2)
                m["types"][up] = (kind, fields, vs, ms)
                if kind in ("tuple", "unit"): m["values"][up] = ("ctor", None)
                m["out"].append(("type", up, kind, fields, vs, ms))
            elif k < 8 and depth > 0 and low not in m["types"]:
                sub = s.module(low, depth - 1, path + [low])
                m["types"][low] = ("mod", sub)
                m["out"].append(("mod", sub))
            elif k == 8 and low not in m["macros"]:
                m["macros"][low] = True
                m["out"].insert(0, ("macro", low, s.num()))
        return m

    # Every (path, entry) that can be reached from the root.
    def reach(s, m, pre):
        out = [("v", pre + [n], e) for n, e in m["values"].items()] + [("t", pre + [n], e) for n, e in m["types"].items() if e[0] != "mod"]
        for n, e in m["types"].items():
            if e[0] == "mod": out += s.reach(e[1], pre + [n])
        return out

    def path(s, p, m): # from inside module m
        here = m["path"]
        if p[:len(here)] == here and len(p) > len(here) and s.r.random() < .5: # by itself, or through self
            rest = p[len(here):]
            if len(rest) == 1 or rest[0] in m["types"]: return s.c("", "self::") + "::".join(rest) if len(rest) == 1 else "self::" + "::".join(rest)
        if here and p[:len(here) - 1] == here[:-1] and s.r.random() < .4: return "super::" + "::".join(p[len(here) - 1:])
        return "crate::" + "::".join(p)

    # An i32. vars: names of i32 variables in scope, innermost last. sure: the path must not be shadowed.
    def e(s, m, vars, d):
        k = s.r.randrange(12)
        if d <= 0 or k < 3: return s.r.choice(vars) if vars and s.r.random() < .8 else str(s.r.randrange(9))
        if k == 3: return f"({s.e(m, vars, d - 1)} * 3 + {s.e(m, vars, d - 1)}) % 101"
        kind, p, en = s.r.choice(s.all)
        full = s.path(p, m)
        if "::" not in full and full in vars: full = "crate::" + "::".join(p) # a variable is what this would be
        if kind == "v":
            if en[0] == "fn": return f"{full}({', '.join(s.e(m, vars, d - 1) for _ in range(en[1]))})"
            if en[0] in ("const", "static"): return full
            return "1"
        k, fields, vs, ms = en
        make = s.make(full, en, lambda: s.e(m, vars, d - 1))
        if s.r.random() < .3 and k != "enum": return f"{full}::{ms[0]}({s.e(m, vars, d - 1)})"
        if s.r.random() < .4 and k in ("struct", "tuple"): return f"({make}).{fields[0] if k == 'struct' else 0}"
        return f"({make}).{ms[1]}({s.e(m, vars, d - 1)})"

    def make(s, full, en, x):
        k, fields, vs, ms = en
        if k == "struct": return f"{full} {{ {', '.join(f'{f}: {x()}' for f in fields)} }}"
        if k == "tuple": return f"{full}({x()}, {x()})"
        if k == "unit": return full
        return s.c(f"{full}::{vs[0]}", f"{full}::{vs[1]}({x()})")

    # Statements that end in an i32
    def body(s, m, vars, d=3):
        vars = list(vars)
        out = []
        for _ in range(s.r.randrange(1, 5)):
            n = s.r.choice(s.low)
            k = s.r.randrange(15)
            if k < 4:
                v = s.e(m, vars, d); out.append(f"let {n} = {v};"); vars.append(n)
            elif k == 4:
                v = s.e(m, vars, d); out.append(f"let mut {n} = {v}; {n} += 1;"); vars.append(n)
            elif k == 5:
                n2 = s.r.choice([x for x in s.low if x != n]); v, w = s.e(m, vars, d), s.e(m, vars, d); out.append(f"let ({n}, {n2}) = ({v}, {w});"); vars += [n, n2]
            elif k == 6:
                v = s.e(m, vars, 1); out.append(f"let {n} = |{n}: i32| {n} + {v};"); n2 = s.r.choice([x for x in s.low if x != n]); out.append(f"let {n2} = {n}({s.e(m, [x for x in vars if x != n], 1)}); let {n} = {n2};"); vars += [n2, n]
            elif k == 7:
                n2 = s.r.choice(s.low); inner = s.body(m, vars + [n2], d - 1) if d > 0 else n2; out.append(f"let {n} = {{ let {n2} = {s.e(m, vars, 1)}; {inner} }};"); vars.append(n)
            elif k == 8:
                n2 = s.r.choice([x for x in s.low if x != n]); out.append(f"let mut {n2} = 0; for {n} in 0..3 {{ {n2} += {s.e(m, [x for x in vars if x != n2] + [n], 1)}; }}"); vars.append(n2)
            elif k == 9:
                n2 = s.r.choice(s.low); a = s.e(m, vars, 1); out.append(f"let {n} = match Some({a}) {{ Some({n2}) if {n2} > 3 => {s.e(m, vars + [n2], 2)}, Some({n}) => {n}, None => 0 }};"); vars.append(n)
            elif k == 10:
                l = s.r.choice(s.low); out.append(f"let mut {n} = 0; '{l}: loop {{ '{s.r.choice([x for x in s.low if x != l])}: for _ in 0..3 {{ {n} += 1; if {n} > 4 {{ break '{l}; }} }} }}"); vars.append(n)
            elif k == 11 and m["macros"]:
                mac = s.r.choice(list(m["macros"])); v = s.e(m, vars, 1); out.append(f"let {n} = {mac}!({v});"); vars.append(n)
            elif k == 12:
                kind, p, en = s.r.choice(s.all)
                if kind == "t" and en[0] == "struct" and len(set(en[1])) == len(en[1]):
                    full = "crate::" + "::".join(p)
                    mk = s.make(full, en, lambda: s.e(m, vars, 1))
                    f = en[1][0]
                    out.append(s.c(f"let {full} {{ {f}, .. }} = {mk};", f"let {full} {{ {f}: {n}, .. }} = {mk}; let {f} = {n};")); vars.append(f)
                    if out[-1].endswith(f"let {f} = {n};"): vars.append(n) if n != f else None
            elif k == 13:
                n2 = s.r.choice(s.low); out.append(f"fn {n2}({n}: i32) -> i32 {{ {n} * 2 }}" if False else f"let {n} = [{s.e(m, vars, 1)}, 2, 3].iter().map(|{n2}| {n2} + {s.e(m, [x for x in vars if x != n2], 1)}).sum::<i32>();"); vars.append(n)
            else:
                out.append(f'print!("{{}} {{}} ", {s.e(m, vars, 1)}, {s.r.choice(vars) if vars else 0});')
        return " ".join(out) + " " + s.e(m, vars, 2)

    def write(s, m, ind):
        out = []
        for x in m["out"]:
            if x[0] == "macro": out.append(f"{ind}macro_rules! {x[1]} {{ ($e:expr) => {{ {{ let {s.low[0]} = {x[2]}; let {s.low[1]} = $e; {s.low[0]} + {s.low[1]} }} }} }}\n")
        for x in m["out"]:
            if x[0] == "fn":
                ps = [p.split(":")[0] for p in x[2].split(", ") if p]
                out.append(f'{ind}pub fn {x[1]}({x[2]}) -> i32 {{ if !crate::go() {{ return {s.num()}; }} {s.body(m, ps)} }}\n')
            elif x[0] in ("const", "static"): out.append(f"{ind}pub {x[0]} {x[1]}: i32 = {x[2]};\n")
            elif x[0] == "type":
                _, up, kind, fields, vs, ms = x
                d = {"struct": f"struct {up} {{ {', '.join('pub ' + f + ': i32' for f in fields)} }}", "tuple": f"struct {up}(pub i32, pub i32);", "unit": f"struct {up};", "enum": f"enum {up} {{ {vs[0]}, {vs[1]}(i32) }}"}[kind]
                p = s.r.choice(s.low)
                me = {"struct": f"self.{fields[-1]}", "tuple": "self.1", "unit": "5", "enum": f"(match self {{ Self::{vs[0]} => 1, {up}::{vs[1]}({p}) => *{p} }})"}[kind]
                out.append(f"{ind}#[derive(Debug, Clone, PartialEq)] pub {d}\n{ind}impl {up} {{ pub fn {ms[0]}({p}: i32) -> i32 {{ {p} + {s.num()} }} pub fn {ms[1]}(&self, {p}: i32) -> i32 {{ {me} + {p} }} }}\n")
            elif x[0] == "mod":
                out.append(f"{ind}pub mod {x[1]['name']} {{\n" + s.write(x[1], ind + "  ") + f"{ind}}}\n")
        return "".join(out)

    def prog(s):
        root = s.module("", 2, [])
        s.all = s.reach(root, [])
        s.all = [x for x in s.all if not (x[0] == "v" and x[2][0] == "ctor")]
        if not s.all: return "fn main() {}\n"
        text = s.write(root, "")
        out = ["#![allow(warnings)]\nstatic GO: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);\nfn go() -> bool { GO.fetch_sub(1, std::sync::atomic::Ordering::Relaxed) > 0 }\n", text]
        for i in range(8): out.append(f"fn f{i}() -> i32 {{ {s.body(root, [])} }}\n")
        out.append("fn main() {\n")
        for i in range(8): out.append(f'  crate::GO.store(60, std::sync::atomic::Ordering::Relaxed); println!("f{i} 0: {{}}", match std::panic::catch_unwind(f{i}) {{ Ok(n) => n.to_string(), Err(_) => "panic".to_string() }});\n')
        for kind, p, en in s.all:
            if kind == "t": out.append(f'  println!("{{:?}} {{}}", {s.make("crate::" + "::".join(p), en, lambda: "3")}, std::any::type_name::<crate::{"::".join(p)}>());\n')
        return "".join(out) + "}\n"
