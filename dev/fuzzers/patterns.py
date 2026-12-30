"""Patterns and control flow: names inside of patterns, `ref` and `@`, slices with `..`, guards that change something, let-else, breaks
that carry a value out of labelled blocks, and how long the temporaries in conditions and match heads live, by the rules of 2021 and
of 2024. With a panic at each step.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{cell::{Cell, RefCell}, fmt::Debug, panic, rc::Rc, sync::Mutex};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn t(s: &str) { print!("{s};"); N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!!"); panic!("tick") } }) }
fn show<T: Debug>(x: T) { print!("{x:?} "); t("") }
#[derive(Debug, PartialEq)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
#[derive(Debug, Clone, Copy, PartialEq)] struct P { x: i32, y: (i32, i32) }
#[derive(Debug, PartialEq)] struct S { n: i32, e: D, o: Option<D>, p: P, t: (i32, D) }
#[derive(Debug, PartialEq)] enum E { A, B(i32, D), C { x: i32, y: Option<D> }, F(Box<D>), G([i32; 3]) }
#[derive(Debug, Clone, Copy, PartialEq)] enum K { X, Y(i32), Z { a: i32, b: char } }
const FIVE: i32 = 5; const LOW: i32 = 2; const PX: K = K::Y(3);
fn d(n: i32) -> D { print!("+{n} "); D(n) }
fn mk(c: bool, n: i32) -> Option<D> { if c { Some(d(n)) } else { None } }
fn rs(c: bool, n: i32) -> Result<D, i32> { t("rs"); if c { Ok(d(n)) } else { Err(n) } }
fn ms(n: i32) -> S { S { n, e: D(n + 1), o: if n % 2 == 0 { Some(D(n + 2)) } else { None }, p: P { x: n % 7, y: (n % 5, n % 3) }, t: (n % 4, D(n + 3)) } }
fn me(n: i32) -> E { match n % 5 { 0 => E::A, 1 => E::B(n % 8, D(n)), 2 => E::C { x: n % 9, y: if n % 3 == 0 { None } else { Some(D(n + 1)) } }, 3 => E::F(Box::new(D(n))), _ => E::G([n % 4, n % 3, n % 5]) } }
fn mk_k(n: i32) -> K { match n % 3 { 0 => K::X, 1 => K::Y(n % 6), _ => K::Z { a: n % 5, b: (b'a' + (n % 5) as u8) as char } } }
impl D {
  fn val(&self) -> i32 { print!("v{} ", self.0); self.0 % 10 } fn opt(&self) -> Option<i32> { t("opt"); if self.0 % 3 == 0 { None } else { Some(self.0) } } fn me(&self) -> &D { self }
  fn oref(&self) -> Option<&D> { if self.0 % 3 == 0 { None } else { Some(self) } } fn list(&self) -> Vec<i32> { vec![self.0, self.0 + 1] } fn yes(&self) -> bool { print!("y{} ", self.0); self.0 % 2 == 0 } fn next(self) -> Option<D> { if self.0 % 4 == 0 { None } else { Some(d(self.0 + 1)) } }
}
struct W<'a>(&'a D, D); impl W<'_> { fn n(&self) -> i32 { print!("w{} ", self.1.0); self.0.0 + self.1.0 } }
fn two(a: &D, b: i32) -> i32 { print!("two{} ", a.0); a.0 + b }
'''

SCALAR = {"i32", "u8", "char", "bool", "str"}
OF = {
    "S": [("n", "i32"), ("e", "D"), ("o", ("O", "D")), ("p", "P"), ("t", ("T", "i32", "D"))], "P": [("x", "i32"), ("y", ("T", "i32", "i32"))],
}
VARIANTS = {"E": {"A": [], "B": ["i32", "D"], "C": {"x": "i32", "y": ("O", "D")}, "F": [("Box", "D")], "G": [("A3", "i32")]}, "K": {"X": [], "Y": ["i32"], "Z": {"a": "i32", "b": "char"}}}
COPY = {"i32", "u8", "char", "bool", "str", "P", "K"}


def copies(t): return t in COPY or isinstance(t, tuple) and t[0] in ("O", "T", "A3", "Ok") and all(copies(x) for x in t[1:]) or isinstance(t, tuple) and t[0] == "&"


class Patterns:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = s.v = 0
        s.edition = s.c("2021", "2024", "2021", "2024", "2018")

    def c(s, *a): return s.r.choice(a)
    def num(s): s.k += 1; return s.k
    def name(s, p="x"): s.v += 1; return f"{p}{s.v}"
    def n(s): return s.r.randrange(0, 40)

    def ty(s, d=2):
        k = s.r.randrange(16)
        if d == 0: return s.c("i32", "D", "K", "P", "i32")
        if k < 2: return s.c("i32", "u8", "char", "bool", "str")
        if k < 4: return "S"
        if k < 7: return "E"
        if k == 7: return s.c("K", "P")
        if k < 10: return ("O", s.ty(d - 1))
        if k < 13: return ("T",) + tuple(s.ty(d - 1) for _ in range(s.r.randrange(2, 4)))
        if k == 13: return ("A3", s.ty(0))
        if k == 14: return ("V", s.ty(0))
        return ("Ok", s.ty(d - 1), "i32")

    def show(s, t):
        if isinstance(t, str): return {"str": "&'static str"}.get(t, t)
        a = [s.show(x) for x in t[1:]]
        return {"O": "Option<{}>", "A3": "[{}; 3]", "V": "Vec<{}>", "Ok": "Result<{}, {}>", "Box": "Box<{}>", "&": "&{}"}[t[0]].format(*a) if t[0] != "T" else f"({', '.join(a)})"

    def value(s, t):
        n = s.n()
        if isinstance(t, str):
            return {"i32": str(n % 12), "u8": f"{n * 5}u8", "char": f"'{s.c('a', 'c', 'x', 'Z', '7')}'", "bool": s.c("true", "false"), "str": f'"{s.c("", "ab", "b")}"', "D": s.c(f"d({n})", f"D({n})"), "S": f"ms({n})", "E": f"me({n})", "K": f"mk_k({n})", "P": f"P {{ x: {n % 7}, y: ({n % 3}, {n % 4}) }}"}[t]
        k = t[0]
        if k == "O": return s.c("None", *[f"Some({s.value(t[1])})"] * 3) if t[1] != "D" else s.c(f"mk({s.c('true', 'true', 'false')}, {n})", f"Some(D({n}))")
        if k == "T": return f"({', '.join(s.value(x) for x in t[1:])})"
        if k == "A3": return f"[{', '.join(s.value(t[1]) for _ in range(3))}]"
        if k == "V": return f"vec![{', '.join(s.value(t[1]) for _ in range(s.r.randrange(0, 5)))}]" if s.r.random() < .9 else f"Vec::<{s.show(t[1])}>::new()"
        if k == "Ok": return s.c(f"Ok::<{s.show(t[1])}, i32>({s.value(t[1])})", f"Ok::<{s.show(t[1])}, i32>({s.value(t[1])})", f"Err::<{s.show(t[1])}, i32>({n})")
        if k == "Box": return f"Box::new({s.value(t[1])})"
        raise ValueError(t)

    # A pattern for a `t`. What it binds goes to `s.bound`: name, type, behind a reference?
    def pat(s, t, ref, d=3):
        k = s.r.randrange(20)
        if d <= 0 or k == 0: return "_"
        if k < 4 or (t == "D" and k < 14) or isinstance(t, tuple) and t[0] == "Box": return s.bind(t, ref)
        if isinstance(t, tuple) and t[0] == "V" and d < 3: return s.bind(t, ref)
        if k == 4 and not s.bare:
            x = s.bind(t, ref, True)
            before = len(s.bound)
            sub = s.pat(t, ref, d - 1)
            return f"{x} @ {sub if ' | ' not in sub or sub[0] in '([' else '(' + sub + ')'}"
        if k == 5 and t not in ("D",):
            save = list(s.bound)
            s.bare = True
            a, b = s.pat(t, ref, 1), s.pat(t, ref, 1)
            s.bare = False
            s.bound = save
            return f"({a} | {b})"
        if t == "i32": return s.c(str(s.n() % 12), "FIVE", f"{s.n() % 6}..={6 + s.n() % 5}", f"..{s.n() % 12}", f"{s.n() % 12}..", "LOW..=FIVE", "0 | 2 | 4", "1..4 | 7", "-3..=0", "LOW")
        if t == "u8": return s.c("0", "b'a'..=b'z'", "100..", "..=50", "5 | 10 | 15", "0..=127")
        if t == "char": return s.c("'a'", "'a'..='m'", "'0'..='9'", "'A'..", "'x' | 'Z'")
        if t == "bool": return s.c("true", "false")
        if t == "str": return s.c('"ab"', '""', '"b" | "ab"')
        if t == "D": return f"D({s.pat('i32', ref, d - 1)})"
        if t in OF:
            fs = s.r.sample(OF[t], s.r.randrange(1, len(OF[t]) + 1))
            return f"{t} {{ {', '.join(s.field(f, ft, ref, d) for f, ft in fs)}{'' if len(fs) == len(OF[t]) else ', ..'} }}"
        if t in VARIANTS:
            v = s.r.choice([*VARIANTS[t]])
            args = VARIANTS[t][v]
            if t == "K" and s.r.random() < .1: return "PX"
            if not args: return f"{t}::{v}"
            if isinstance(args, dict):
                fs = s.r.sample([*args.items()], s.r.randrange(1, 3))
                return f"{t}::{v} {{ {', '.join(s.field(f, ft, ref, d) for f, ft in fs)}{'' if len(fs) == 2 and s.r.random() < .7 else ', ..'} }}"
            return f"{t}::{v}({s.seq(args, ref, d)})"
        k = t[0]
        if k == "O": return s.c("None", *[f"Some({s.pat(t[1], ref, d - 1)})"] * 4)
        if k == "Ok": return s.c(*[f"Ok({s.pat(t[1], ref, d - 1)})"] * 3, f"Err({s.pat(t[2], ref, d - 1)})")
        if k == "T": return f"({s.seq(t[1:], ref, d)})"
        if k == "&": return f"&{s.pat(t[1], True, d - 1)}" if copies(t[1]) else s.pat(t[1], True, d)
        if ref or copies(t): return s.slice(t[1], ref, d, 3 if k == "A3" else None)
        return s.slice(t[1], ref, d, 3)

    def field(s, f, t, ref, d):
        if s.r.random() < .35 and not s.bare and f not in [b[0] for b in s.bound]:
            m = "" if ref else "ref " if s.stays else s.c("", "", "ref ", "ref mut ", "mut ") if not copies(t) or s.r.random() < .3 else ""
            s.bound.append((f, t, ref or m.startswith("ref")))
            return m + f
        return f"{f}: {s.pat(t, ref, d - 1)}"

    def seq(s, ts, ref, d):
        items = [s.pat(x, ref, d - 1) for x in ts]
        if s.r.random() < .25:
            i = s.r.randrange(len(items) + 1); j = s.r.randrange(i, len(items) + 1)
            items[i:j] = [".."]
        return ", ".join(items) + ("," if items == [".."] and False else "")

    def slice(s, t, ref, d, size):
        k = s.r.randrange(7)
        p = lambda: (lambda q: f"({q})" if ".." in q and q[-1] != "}" and q[-1] not in ")]" or " | " in q else q)(s.pat(t, ref, d - 1))
        if k == 0 and size is None: return "[]"
        if k == 1: return f"[{p()}, ..]"
        if k == 2: return f"[{p()}, .., {p()}]"
        rest = f"{s.bind(('&', ('V', t)) if ref else ('A2', t), ref)} @ .." if not s.bare and (ref or size) and s.r.random() < .6 else ".."
        if k == 3: return f"[{p()}, {rest}]"
        if k == 4: return f"[{rest}, {p()}]"
        if k == 5: return f"[{p()}, {rest}, {p()}]"
        return f"[{p()}, {p()}, {p()}]" if size or s.r.random() < .5 else f"[{p()}]"

    def bind(s, t, ref, at=False):
        if s.bare: return "_"
        x = s.name()
        if ref: m = ""
        elif s.stays: m = "ref "
        elif at: m = "" if copies(t) else s.c("ref ", "", "")
        else: m = s.c("", "", "", "mut ", "ref ", "ref mut ") if s.r.random() < .5 else ""
        s.bound.append((x, t, ref or m.startswith("ref")))
        return m + x

    def pattern(s, t, ref=False, d=3):
        s.bound, s.bare, s.stays = [], False, False
        p = s.pat(t, ref, d)
        while p.startswith("(") and p.endswith(")") and " | " in p and p.count("(") == 1: p = p[1:-1]
        return p, list(s.bound)

    # What an arm does with what it has bound.
    def use(s, bound):
        out = [s.c("show(&{0});", "show(&{0});", "drop({0});", "let _m = {0};", "").format(x) for x, _, _ in bound]
        return " ".join(o for o in out if o)

    # Something that is true or false, and does things on the way.
    def cond(s, bound=(), d=1):
        ints = [("*" if r and s.edition else "") + x for x, t, r in bound if t == "i32"]
        k = s.r.randrange(12)
        if ints and k < 6: return s.c("{0} > {1}", "{0} % 2 == {2}", "{{ t(\"g\"); {0} != {1} }}").format(s.r.choice(ints), s.n() % 8, s.n() % 2)
        if k == 6: return f"d({s.n()}).yes()"
        if k == 7: return f"d({s.n()}).val() {s.c('>', '==', '<')} {s.n() % 10}"
        if k == 8 and d: return f"{s.cond(bound, d - 1)} {s.c('&&', '||')} {s.cond(bound, d - 1)}"
        if k == 9: return "{ c += 1; c % 2 == 0 }"
        if k == 10: return f"matches!({s.head(('O', 'i32'))}, Some({s.c('_', '1..=9', 'FIVE')}))"
        return s.c("true", "c > 2", "{ t(\"g\"); true }", "{ t(\"g\"); false }", "c % 2 == 1")

    # An expression with temporaries in it.
    def head(s, t):
        n = s.n()
        if t == "i32": return s.c(f"d({n}).val()", f"d({n}).me().0", f"two(&d({n}), {s.n()})", f"two(&d({n}), d({s.n()}).val())", f"d({n}).0 + d({s.n()}).val()", f"W(&d({n}), d({s.n()})).n()", f"d({n}).list()[1]", f"mk(true, {n}).unwrap().0", f"{{ let _q = d({n}); d({s.n()}).val() }}")
        if t == ("O", "i32"): return s.c(f"d({n}).opt()", f"d({n}).me().opt()", f"d({n}).oref().map(|x| x.0)", f"Some(d({n}).val())", f"mk({s.c('true', 'false')}, {n}).map(|x| x.0)", f"mk(true, {n}).as_ref().map(|x| x.val())")
        if t == ("O", "D"): return s.c(f"mk({s.c('true', 'false')}, {n})", f"d({n}).next()", f"rs({s.c('true', 'false')}, {n}).ok()", f"mk(true, {n}).and_then(|x| x.next())")
        if t == ("O", ("&", "D")): return s.c(f"d({n}).oref()", f"d({n}).me().oref()", f"mk({s.c('true', 'false')}, {n}).as_ref()", f"[d({n}), d({s.n()})].first()", f"Some(&d({n}))", f"Some(d({n}).me())")
        if t == ("T", "i32", ("O", "i32")): return f"({s.head('i32')}, {s.head(('O', 'i32'))})"
        if t == "bool": return s.cond()
        return s.value(t)

    HEADS = ["i32", ("O", "i32"), ("O", "D"), ("O", ("&", "D")), ("T", "i32", ("O", "i32"))]

    def body(s, d, more=""):
        return " ".join(x for x in [more, *(s.st(d - 1) for _ in range(s.r.randrange(0, 2)))] if x)

    def exit(s, value=False):
        ways = ["return;"]
        for label, kind in s.labels:
            if kind == "loop": ways += [f"break {label};", f"continue {label};", f"break;" if label == s.labels[-1][0] else f"break {label};"]
            if kind == "i32": ways += [f"break {label} {s.head('i32')};"] * 3
        return s.r.choice(ways)

    # Something to match on: its text, its type, whether it is behind a reference.
    def subject_(s):
        k = s.r.randrange(10)
        if k < 3:
            t = s.r.choice(s.HEADS)
            return s.head(t), t, False
        have = [v for v in s.vars if v[0] not in s.gone]
        if have and k < 8:
            x, t = s.r.choice(have)
            if isinstance(t, tuple) and t[0] == "V": return s.c(f"&{x}[..]", f"{x}.as_slice()", f"&mut {x}[..]"), t, True
            how = s.c("", "&", "&", "&mut ", "&mut ")
            if how == "" and not copies(t): s.gone.add(x)
            return how + x, t, how != ""
        t = s.ty()
        if isinstance(t, tuple) and t[0] == "V": return f"{s.value(t)}.as_slice()", t, True
        return s.value(t), t, False

    def subject(s):
        x, t, ref = s.subject_()
        return f"({x})" if "{" in x else x, t, ref

    def st(s, d=2):
        k = s.r.randrange(32)
        if d <= 0: k = s.r.choice([0, 1, 2, 20, 21])
        if k < 3: return s.c(f"t(\"s\");", "c += 1;", "show(c);", f"let _{s.name('k')} = d({s.n()});", f"show({s.head('i32')});", f"let {s.name('_h')} = &d({s.n()});", f"let {s.name('_h')} = d({s.n()}).me().0;", f"let {s.name('_w')} = W(&d({s.n()}), d({s.n()})).0.0;")
        if k < 11:
            sub, t, ref = s.subject()
            save, gone = list(s.vars), set(s.gone)
            arms = []
            for _ in range(s.r.randrange(1, 4)):
                p, b = s.pattern(t, ref)
                g = f" if {s.cond(b)}" if s.r.random() < .35 else ""
                arms.append(f"{p}{g} => {{ {s.body(d, s.use(b))} }}")
            x = s.name("z")
            last = s.c("_ => {}", "_ => t(\"other\"),", f"{x} => show(&{x}),", f"ref {x} => show({x})," if not ref else "_ => {}", f"{x} => {{ let _y = {x}; t(\"y\"); }}")
            if s.r.random() < .4: # with a value
                arms = [a[:-1] + (f"; {s.head('i32')} }}" if "{  }" not in a else f"{s.head('i32')} }}") for a in arms]
                return f"let {s.name('r')} = match {sub} {{ {' '.join(arms)} _ => {s.head('i32')} }}; show(r{s.v});"
            return f"match {sub} {{ {' '.join(arms)} {last} }}"
        if k < 14:
            sub, t, ref = s.subject()
            p, b = s.pattern(t, ref)
            more = ""
            if s.edition == "2024" and s.r.random() < .4:
                more = f" && {s.cond(b)}"
                if s.r.random() < .4:
                    sub2, t2, ref2 = s.subject()
                    p2, b2 = s.pattern(t2, ref2)
                    more += f" && let {p2} = {sub2}"
                    b = b + b2
            els = s.c("", f" else {{ {s.body(d, 't(\"else\");')} }}", f" else if {s.cond()} {{ {s.body(d)} }} else {{ t(\"e3\"); }}")
            return f"if let {p} = {sub}{more} {{ {s.body(d, s.use(b))} }}{els}"
        if k < 17:
            sub, t, ref = s.subject()
            p, b = s.pattern(t, ref)
            if " | " in p and p[0] != "(": p = f"({p})"
            return f"let {p} = {sub} else {{ {s.body(d, 't(\"le\");')} {s.exit()} }}; {s.use(b)}"
        if k == 17:
            return f"if {s.cond(d=2)} {{ {s.body(d)} }} else if {s.head('i32')} > {s.n() % 9} {{ {s.body(d)} }}"
        if k == 18:
            l = s.name("'l")
            s.labels.append((l, "loop"))
            x = s.name("i")
            b = f"{s.body(d)} if {s.cond()} {{ {s.exit()} }} {s.body(d)}"
            s.labels.pop()
            return s.c(f"{l}: for {x} in {s.c('0..3', f'd({s.n()}).list()', f'[d({s.n()}), d({s.n()})]')} {{ show(&{x}); {b} }}", f"let mut {x} = 0; {l}: while {x} < 3 && {s.cond()} {{ {x} += 1; {b} }}", f"let mut {x} = 0; {l}: while d({x}).val() < 3 {{ {x} += 1; {b} }}",
                       f"let mut {x} = {s.value(('V', 'D'))}; {l}: while let Some({s.c('y', 'D(y)', 'ref y')}) = {x}.pop() {{ show(&y); {b} }}", f"let mut {x} = 0; {l}: while let Some(y) = d({{ {x} += 2; {x} }}).opt() {{ show(y); if {x} > 6 {{ break; }} {b} }}")
        if k == 19:
            l = s.name("'b")
            s.labels.append((l, "i32"))
            b = f"{s.body(d)} if {s.cond()} {{ {s.exit()} }} {s.body(d)}"
            r = s.name("r")
            x = s.c(f"let {r} = {l}: {{ let _g = d({s.n()}); {b} {s.head('i32')} }}; show({r});", f"let {r} = {l}: loop {{ let _g = d({s.n()}); {b} c += 1; if c > 4 {{ break {s.head('i32')}; }} }}; show({r});", f"show({l}: {{ {b} {s.head('i32')} }} + {s.head('i32')});")
            s.labels.pop()
            return x
        if k in (20, 21):
            t = s.ty()
            x = s.name("v")
            v = s.value(t)
            s.vars.append((x, t))
            return f"let mut {x}: {s.show(t)} = {v};"
        if k == 22:
            a, b = s.name("a"), s.name("a")
            return f"let (mut {a}, mut {b}) = ({s.head('i32')}, {s.head('i32')}); ({a}, {b}) = ({b}, {a} + 1); [{a}, .., _] = [{b}, 2, 3]; (_, P {{ x: {b}, .. }}) = ({a}, P {{ x: {s.head('i32')}, y: (1, 2) }}); show(({a}, {b}));"
        if k == 23: return f"let {s.name('u')} = {{ let _i = d({s.n()}); {s.head('i32')} }}; show(u{s.v});"
        if k == 24: return f"let {s.name('m')} = RefCell::new(D({s.n()})); match {s.c('m{0}.borrow().0', 'm{0}.borrow().val()', '*m{0}.borrow()', 'm{0}.borrow().opt().unwrap_or(1)')} {{ {s.c('n if n > 5', 'ref n', '_')} => {{ show(m{{0}}.try_borrow_mut().is_ok()); }} _ => show(m{{0}}.try_borrow_mut().is_err()), }} show(m{{0}}.try_borrow_mut().is_ok());".replace("{0}", str(s.v)).replace("ref n =>", "ref n =>")
        if k == 25:
            m = s.name("m")
            return f"let {m} = RefCell::new({s.value(('O', 'D'))}); if let Some(x) = {s.c(f'{m}.borrow().as_ref()', f'{m}.borrow_mut().as_mut()', f'{m}.borrow_mut().take()', f'&*{m}.borrow()')} {{ show(&x); show({m}.try_borrow_mut().is_ok()); }} else {{ show({m}.try_borrow_mut().is_ok()); }} show({m}.try_borrow_mut().is_ok());"
        if k == 26: return f"let {s.name('f')} = |{s.irrefutable('S')}: S| {{ {s.use(s.bound)} {s.head('i32')} }}; show(f{s.v}(ms({s.n()})));" if False else s.closure()
        if k == 27: return f"for ({s.c('i', 'mut i', '_')}, {s.pattern('i32')[0] if False else s.c('x', 'D(x)', '_', 'ref x')}) in [d({s.n()}), d({s.n()})].into_iter().enumerate() {{ {s.c('continue;', 't(\"it\");', 'if c > 1 { break; } c += 1;')} }}"
        if k > 29: return s.array()
        if k == 28: return f"let {s.pattern('i32')[0] if False else s.irrefutable(s.c('S', 'P', ('T', 'i32', 'D'), ('A3', 'D')))}"
        return f"show({s.c(f'{s.cond(d=2)}', f'{s.head(chr(105) + str(32))} == {s.head(chr(105) + str(32))}', f'({s.head(chr(105) + str(32))}, d({s.n()}))', f'&d({s.n()})', f'[d({s.n()}).val(), {s.head(chr(105) + str(32))}]')});"

    # Some items of an array of five move out, on one way through or on all of them; the rest goes in rustc's order.
    def array(s):
        a, take = s.name("a"), []
        for _ in range(s.c(1, 1, 2)):
            left, names = s.r.randrange(4), []
            def item():
                k = s.r.randrange(6)
                if k < 3: return "_"
                names.append(s.name("i"))
                return names[-1] if k < 5 or len(names) > 1 else "D(_)"
            before = [item() for _ in range(left)]
            rest = s.c([".."], [".."], ["_"] * (5 - left), [f"{s.name('r')} @ .."]) + ([] if s.r.random() < .5 else [item() for _ in range(s.r.randrange(5 - left))])
            pat = "[" + ", ".join((before + rest)[:5] if ".." in str(rest) else (before + ["_"] * 5)[:5]) + "]"
            do = f"{s.use([(n, 'D', False) for n in names if n in pat.replace(',', ' ').replace(']', ' ').replace('[', ' ').split()])}"
            take.append((pat, do))
        make = f"[{', '.join(f'd({s.n()})' for _ in range(5))}]"
        cond = lambda: s.c("c == 0", "c > 0", s.cond(d=1))
        (p, do), (q, do2) = take[0], take[-1]
        return s.c(f"let {a} = {make}; if {cond()} {{ let {p} = {a}; {do} t(\"in\"); }} t(\"past\");", f"let {a} = {make}; if {cond()} {{ let {p} = {a}; {do} }} else if {cond()} {{ let {q} = {a}; {do2} }} t(\"past\");", f"let {a} = ({make}, d({s.n()})); if {cond()} {{ let ({p}, _) = {a}; {do} }} t(\"past\");",
            f"let {a} = {make}; let {p} = {a}; {do} t(\"past\");", f"let {a} = {make}; match c {{ 0 => {{ let {p} = {a}; {do} }} 1 => {{ let {q} = {a}; {do2} }} _ => t(\"no\") }} t(\"past\");", f"let mut {a} = {make}; if {cond()} {{ let {p} = {a}; {do} }} {a} = {make}; t(\"past\");", f"let f = |{p}: [D; 5]| {{ {do} t(\"in\"); }}; f({make});",
            # Several ways out, with something else gone each time.
            *[f"'w: {{ let {a} = {make}; if {cond()} {{ let {p} = {a}; {do} {s.c("break 'w;", "")} }} else if {cond()} {{ let {q} = {a}; {do2} break 'w; }} else if {cond()} {{ {s.c("break 'w;", f"drop({a}); break 'w;", "return;")} }} t(\"past\"); }}",
              f"for i in 0..3 {{ let {a} = {make}; if i == {s.n() % 3} {{ let {p} = {a}; {do} {s.c('continue', 'break', 'return')}; }} if i == {s.n() % 3} {{ let {q} = {a}; {do2} continue; }} t(\"past\"); }}",
              f"let mut {a} = {make}; for i in 0..3 {{ if i == {s.n() % 3} {{ let {p} = {a}; {do} {a} = {make}; }} if i == {s.n() % 3} {{ let {q} = {a}; {do2} {s.c('break', 'return')}; }} t(\"past\"); }}",
              f"let {a} = {make}; let f = move || {{ if {cond()} {{ let {p} = {a}; {do} return 1; }} if {cond()} {{ let {q} = {a}; {do2} return 2; }} 3 }}; show(f());"] * 2)

    # A `let` or a parameter that takes something apart and always fits.
    def irrefutable(s, t):
        s.bound, s.bare, s.stays = [], False, False
        b = lambda t: s.c("_", s.bind(t, False), s.bind(t, False))
        p = {"S": lambda: s.c(f"S {{ n, e: {b('D')}, .. }}", f"S {{ t: ({b('i32')}, {b('D')}), o: {b(('O', 'D'))}, .. }}", f"S {{ p: P {{ x: {b('i32')}, y: ({b('i32')}, ..) }}, ref e, .. }}"), "P": lambda: f"P {{ x: {b('i32')}, y: ({b('i32')}, _) }}"}.get(t if isinstance(t, str) else "", None)
        if p: p = p()
        elif t[0] == "T": p = s.c(f"({b('i32')}, {b('D')})", f"{s.bind(t, False, True) if False else '(' + b('i32') + ', ..)'}")
        else: p = s.c(f"[{b('D')}, .., {b('D')}]", f"[_, {b(('A2', 'D'))} @ ..]".replace("_ @ ..", ".."), f"[{b('D')}, {b('D')}, {b('D')}]")
        used = [x for x in s.bound if x[0] in p.replace(",", " ").replace(")", " ").replace("]", " ").split()]
        v = s.name("q")
        return s.c(f"{p} = {s.value(t)}; {s.use(used)}", f"mut {v} = {s.value(t)}; let {p} = {v}; {s.use(used)} t(\"after\");", f"mut {v} = {s.value(t)}; let {p.replace('ref mut ', '').replace('ref ', '').replace('mut ', '')} = &mut {v}; {s.use(used)} show(&{v});")

    def closure(s):
        s.bound, s.bare = [], False
        t = s.c("S", ("T", "i32", "D"), "P")
        p = {"S": "S { n, e: ref y, .. }", "P": "P { x: n, y: (y, _) }"}.get(t if isinstance(t, str) else "", "(n, y)")
        f = s.name("f")
        return f"let {f} = |{p}: {s.show(t)}, {s.c('_', '_b', 'b')}: D| {{ show(&y); {s.c('n', s.head('i32'), 'if n > 9 { return 5; } n')} }}; show({f}({s.value(t)}, d({s.n()})));"

    def fn(s, i):
        s.vars, s.gone, s.labels, s.bound, s.bare = [], set(), [], [], False
        head = []
        for _ in range(s.r.randrange(0, 3)):
            t = s.ty()
            x = s.name("v")
            head.append(f"let mut {x}: {s.show(t)} = {s.value(t)};")
            s.vars.append((x, t))
        body = " ".join(s.st(3) for _ in range(s.r.randrange(1, 4)))
        end = " ".join(f"show(&{x});" for x, _ in s.vars if x not in s.gone and x + ":" in " ".join(head))
        if s.r.random() < .2: # what the last expression of all leaves behind
            return f"fn f{i}() {{ fn g() -> i32 {{ let mut c = 0; {' '.join(head)} {body.replace('return;', 'return 7;')} let _z = d(99); {s.head('i32')} }} show(g()); }}"
        return f"fn f{i}() {{ let mut c = 0; {' '.join(head)} {body} {end} t(\"end\"); }}"

    def prog(s):
        out = [f"// edition: {s.edition}\n", HEAD]
        n = 24
        for i in range(n): out.append(s.fn(i) + "\n")
        # Whole first, and then once for each thing it does, with that one panicking.
        out.append('''fn all(name: &str, f: fn()) { for n in 0..25 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  panic::set_hook(Box::new(|_| {}));
''')
        out += [f'  all("f{i}", f{i});\n' for i in range(n)]
        return "".join(out) + "}\n"
