"""Enums that are cloned in every way there is, then taken apart, and what came out changed: who is looked at afterwards must be as it
was. Every function has types of its own, because one pattern that changes an enum from the inside means that all of its clones are
copies (HACKING.md, `Gen::shares_clones`), and then there is nothing left to go wrong.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{borrow::Cow, cell::RefCell, collections::*, fmt::Debug, hash::{DefaultHasher, Hash, Hasher}, mem, panic::{self, AssertUnwindSafe}, rc::Rc};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] struct C { x: i32, y: (i32, i32) }
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)] struct S { a: i32, l: Vec<i32>, s: String, c: C }
impl S { fn bump(&mut self) -> i32 { self.a += 1; self.l.push(self.a); self.a } fn list(&mut self) -> &mut Vec<i32> { &mut self.l } fn with(mut self, n: i32) -> S { self.c.x = n; self.s.push('w'); self } }
fn ms(n: i32) -> S { S { a: n, l: vec![n, n + 1], s: format!("s{n}"), c: C { x: n, y: (n, 0) } } }
fn inc(x: &mut i32) -> i32 { *x += 1; *x }
fn dup<T: Clone>(x: &T) -> T { x.clone() }
fn twice<T: Clone>(x: T) -> (T, T) { (x.clone(), x) }
fn id<T>(x: T) -> T { x }
fn hash<T: Hash>(x: &T) -> u64 { let mut h = DefaultHasher::new(); x.hash(&mut h); h.finish() }
fn show<T: Debug>(x: &T) { print!("{x:?} "); }
struct Hold<T> { e: T, n: i32 }
'''

L, STR, S, C, A3 = "Vec<i32>", "String", "S", "C", "[i32; 3]"


def opt(t): return ("Option", t)
def box(t): return ("Box", t)
def vec(t): return ("Vec", t)


class Clones:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = s.v = 0
        s.lent = set()

    def c(s, *a): return s.r.choice(a)
    def yes(s, p): return s.r.random() < p
    def num(s): s.k += 1; return s.k
    def name(s, p="x"): s.v += 1; return f"{p}{s.v}"

    def text(s, t):
        if isinstance(t, str): return t
        if t[0] == "T": return "(" + ", ".join(s.text(x) for x in t[1:]) + ")"
        if t[0] == "Map": return f"BTreeMap<i32, {s.text(t[1])}>"
        return f"{t[0]}<{s.text(t[1])}>"

    def part(s, d=1): # the type of a field
        k = s.r.randrange(22)
        if k < 5: return s.c(L, L, STR)
        if k < 8: return s.c(S, C, C)
        if k == 8: return A3
        if k == 9: return ("T", s.c("i32", C), s.c(STR, L))
        if k < 12 and d: return opt(s.part(0))
        if k == 12 and d: return box(s.part(0))
        if k < 15: return box(s.E)
        if k == 15: return vec(s.E)
        if k == 16 and d: return vec(s.part(0))
        if k == 17: return s.J or L
        if k == 18: return ("Map", s.c(L, C, STR))
        if k == 19: return opt(box(s.E))
        return "i32"

    def types(s, i):
        s.E, s.J = f"E{i}", None
        s.J = f"J{i}" if s.yes(.4) else None
        s.of = {}
        for e in [s.J, s.E]:
            if e:
                own = s.J
                if e == own: s.J, s.E = None, "i32" # (the inner one has only plain parts)
                s.of[e] = {"N": []}
                for v in "ABDF"[:s.r.randrange(1, 5)]:
                    s.of[e][v] = [s.part() for _ in range(s.c(1, 1, 2, 3))] if s.yes(.75) else {f: s.part() for f in "pqr"[:s.c(1, 2)]}
                s.J, s.E = own, f"E{i}"
        s.O = f"O{i}" if s.yes(.4) else None # with one variant, so that its patterns may stand where they have to fit
        if s.O: s.of[s.O] = {"V": [s.part(), s.c(L, S, STR)]}
        lines = []
        for e, vs in s.of.items():
            each = [v if not p else f"{v} {{ " + ", ".join(f"{f}: {s.text(t)}" for f, t in p.items()) + " }" if isinstance(p, dict) else f"{v}(" + ", ".join(map(s.text, p)) + ")" for v, p in vs.items()]
            lines.append(f"#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)] enum {e} {{ {', '.join(each)} }}")
        return lines

    def make(s, e, v, parts): # `E1::A(x, y)`
        p = s.of[e][v]
        if not p: return f"{e}::{v}"
        if isinstance(p, dict): return f"{e}::{v} {{ " + ", ".join(f"{f}: {x}" if f != x else f for f, x in zip(p, parts)) + " }"
        return f"{e}::{v}(" + ", ".join(parts) + ")"

    def fields(s, e, v): p = s.of[e][v]; return list(p.values()) if isinstance(p, dict) else p

    def val(s, t, d=2):
        n = s.num()
        if t == "i32": return str(n)
        if t == L: return s.c(f"vec![{n}, {n + 1}]", f"vec![{n}]", f"vec![{n}, 0, {n}]", "vec![]" if s.yes(.3) else f"vec![{n}; 2]")
        if t == STR: return s.c(f'"t{n}".to_string()', f"format!(\"f{n}\")", "String::new()" if s.yes(.3) else f'String::from("é{n}")')
        if t == S: return f"ms({n})"
        if t == C: return f"C {{ x: {n}, y: ({n}, 1) }}"
        if t == A3: return f"[{n}, 1, {n}]"
        if t in s.of:
            v = s.r.choice([v for v in s.of[t] if v != "N"]) if d > 0 else "N"
            return s.make(t, v, [s.val(x, d - 1) for x in s.fields(t, v)])
        if t[0] == "T": return "(" + ", ".join(s.val(x, d) for x in t[1:]) + ")"
        if t[0] == "Option": return "None" if s.yes(.2) or d <= 0 else f"Some({s.val(t[1], d)})"
        if t[0] == "Box": return f"Box::new({s.val(t[1], d)})"
        if t[0] == "Vec": return "vec![" + ", ".join(s.val(t[1], d - 1) for _ in range(s.r.randrange(1, 3))) + "]"
        if t[0] == "Map": return f"BTreeMap::from([(1, {s.val(t[1], d)}), (2, {s.val(t[1], d)})])"

    # Statements that change the place x of type t.
    def lend(s, y): s.lent.add(y); return f"(*{y})"
    # What is in the place x, moved out: from behind a reference only if something else is put there.
    def out(s, x, t): return f"mem::replace(&mut {x}, {s.val(t, 0)})" if "[" in x or any(f"(*{y})" in x for y in s.lent) else x

    def change(s, x, t, d=2):
        n = s.num()
        if d < 0: return ""
        if t == "i32": return s.c(f"{x} += {n};", f"{x} = {n};", f"inc(&mut {x});")
        if t == L:
            y = s.name("y")
            return s.c(f"{x}.push({n});", f"{x}[0] = {n};", f"{x}[0] += {n};", f"inc(&mut {x}[0]);", f"{x}.clear();", f"{x}.extend([{n}, 1]);", f"{x}.reverse(); {x}.push({n});", f"for {y} in {x}.iter_mut() {{ *{y} += {n}; }}",
                f"for {y} in &mut {x} {{ *{y} += {n}; }}", f"if let Some({y}) = {x}.last_mut() {{ *{y} = {n}; }}", f"({x}[0], _) = ({n}, 0);", f"{x}.sort_by(|a, b| b.cmp(a)); {x}.insert(0, {n});", f"{x} = {{ let mut {y} = {s.out(x, t)}; {y}.push({n}); {y} }};",
                f"let {y} = {x}.len(); {x}.swap(0, {y} - 1); {x}.truncate(1);", f"{x}.retain(|a| a % 2 == 0);", f"let {y} = mem::take(&mut {x}); show(&{y});", f"show(&{x}.pop());", f"show(&{x}.drain(..).collect::<Vec<_>>());", f"{x}.iter_mut().for_each(|a| *a -= 1);", f"{x} = {s.out(x, t)}.into_iter().map(|a| a + {n}).collect();",
                f"mem::swap(&mut {x}[0], &mut {n});", f"{x}.as_mut_slice()[0] = {n};", f"let {y} = &mut {x}; {y}[0] = {n}; {y}.push(2);", f"{x}.dedup(); {x}.resize(3, {n});", f"(|| {x}.push({n}))();", f"{x}.append(&mut vec![{n}]);")
        if t == STR: return s.c(f"{x}.push('p');", f'{x} += "q{n}";', f"{x}.insert(0, 'i');", f"{x}.clear();", f'{x}.push_str("r{n}");', f"{x}.make_ascii_uppercase();", f'{x} = {s.out(x, t)} + "z";', f"show(&{x}.pop());", f"{x}.truncate(1);", f"let {s.name('y')} = &mut {x}; y{s.v}.push('&');", f"{x}.extend(['x', 'y']);", f"show(&{x}.remove(0));")
        if t == C: return s.c(f"{x}.x = {n};", f"{x}.y.0 += {n};", f"{x}.y = ({n}, {n});", f"inc(&mut {x}.x);", f"let {s.name('y')} = &mut {x}; y{s.v}.y.1 = {n};", f"{x} = C {{ x: {n}, ..{x} }};")
        if t == S: return s.c(lambda: f"{x}.bump();", lambda: s.change(f"{x}.l", L), lambda: s.change(f"{x}.s", STR), lambda: s.change(f"{x}.c", C), lambda: f"{x}.a = {n};", lambda: f"{x} = {s.out(x, t)}.with({n});", lambda: f"{x}.list().push({n});", lambda: f"{x} = S {{ a: {n}, ..{s.out(x, t)} }};")()
        if t == A3: return s.c(f"{x}[1] = {n};", f"{x}[0] += {n};", f"{x}.reverse(); {x}[0] = {n};", f"for a in {x}.iter_mut() {{ *a += 1; }}", f"inc(&mut {x}[2]);", f"{x}.sort(); {x}[2] = {n};")
        if t in s.of:
            if d <= 0 or s.yes(.15): return f"{x} = {s.val(t)};"
            k = s.r.randrange(9)
            if k < 5: return f"{x} = {s.take(s.out(x, t), t, d - 1)};"
            if k == 5: return f"{x} = {s.take(f'mem::replace(&mut {x}, {t}::N)', t, d - 1)};"
            if k == 6: y = s.name("y"); return f"let {y} = {x}.clone(); {x} = {s.take(s.out(x, t), t, d - 1)}; show(&({y} == {x}));"
            if k == 7: return f"{x} = (|{s.name('y')}: {t}| {s.take(f'y{s.v}', t, d - 1)})({x});"
            return f"{x} = {s.val(t)};"
        if t[0] == "T": i = s.r.randrange(len(t) - 1); return s.change(f"{x}.{i}", t[i + 1], d)
        y = s.name("y")
        if t[0] == "Box": return s.c(lambda: s.change(f"(*{x})", t[1], d), lambda: f"{x} = Box::new({{ let mut {y} = {s.out(f'(*{x})', t[1])}; {s.change(y, t[1], d - 1)} {y} }});", lambda: f"*{x} = {s.val(t[1], 1)};")()
        if t[0] == "Option":
            if s.yes(.1): return f"{x} = {s.val(t)};"
            if s.yes(.1): return f"show(&{x}.take());"
            return s.c(lambda: f"{x} = {s.out(x, t)}.map(|mut {y}| {{ {s.change(y, t[1], d - 1)} {y} }});", lambda: f"if let Some(mut {y}) = {s.out(x, t)} {{ {s.change(y, t[1], d - 1)} {x} = Some({y}); }}", lambda: f"if let Some({y}) = &mut {x} {{ {s.change(s.lend(y), t[1], 0)} }}", lambda: f"if let Some(mut {y}) = {x}.take() {{ {s.change(y, t[1], d - 1)} {x} = Some({y}); }}", lambda: f"let mut {y} = {s.out(x, t)}.unwrap(); {s.change(y, t[1], d - 1)} {x} = Some({y});")()
        if t[0] == "Vec":
            return s.c(lambda: f"{x}.push({s.val(t[1], 1)});", lambda: f"{x}[0] = {s.val(t[1], 1)};", lambda: f"show(&{x}.pop());", lambda: f"let mut {y} = {x}.remove(0); {s.change(y, t[1], d - 1)} {x}.push({y});", lambda: f"{x} = {s.out(x, t)}.into_iter().map(|mut {y}| {{ {s.change(y, t[1], d - 1)} {y} }}).collect();", lambda: f"for {y} in {x}.iter_mut() {{ {s.change(s.lend(y), t[1], 0)} }}",
                lambda: s.change(f"{x}[0]", t[1], 0) if t[1] not in s.of else f"{x}.reverse();", lambda: f"let mut {y} = {x}.clone(); {s.change(y, t, 0)}", lambda: f"let {y} = {x}[0].clone(); {x}.push({y});", lambda: f"let mut {y} = {x}.swap_remove(0); {s.change(y, t[1], d - 1)} show(&{y});")()
        if t[0] == "Map": return s.c(lambda: f"{x}.insert({s.c(1, 5)}, {s.val(t[1], 1)});", lambda: f"{{ let {y} = {x}.get_mut(&1).unwrap(); {s.change(s.lend(y), t[1], 0)} }}", lambda: f"let mut {y} = {x}.remove(&2).unwrap(); {s.change(y, t[1], 0)} {x}.insert(3, {y});", lambda: f"{x}.entry(7).or_insert({s.val(t[1], 1)});", lambda: f"for {y} in {x}.values_mut() {{ {s.change(s.lend(y), t[1], 0)} }}", lambda: f"show(&{x}.pop_first());")()

    def look(s, x, t):
        return s.c(f"show(&{x});", f"show(&({x} == {s.val(t, 1)}));", f"show(&{x}.clone());", f"show(&hash(&{x}));" , f"show(&{x}.partial_cmp(&{s.val(t, 1)}));", f'print!("{{:?}} ", {x});', f"let {s.name('z')} = &{x}; show(z{s.v});",
            *([f"show(&{x}.len());", f"show(&{x}.iter().next());"] if t == L else [f"show(&{x}.len());", f"show(&{x}.as_str());", f"show(&({x} == \"t1\"));"] if t == STR else [f"show(&({x}.a, {x}.l.len()));", f"let {s.name('z')} = {x}.l.clone(); show(&z{s.v});"] if t == S else []))

    # A pattern that takes a t, and what to do then with what it has bound; adds what puts it together again.
    def bind(s, t, d=1):
        k = s.r.random()
        if d > 0 and k < .25 and not isinstance(t, str):
            if t[0] == "T": a = [s.bind(x, d - 1) for x in t[1:]]; return "(" + ", ".join(x[0] for x in a) + ")", " ".join(x[1] for x in a), "(" + ", ".join(x[2] for x in a) + ")"
            if t[0] == "Option": a = s.bind(t[1], d - 1); return f"Some({a[0]})", a[1], f"Some({a[2]})"
        if d > 0 and k < .25 and t == S: a, b = s.bind(L, 0), s.bind(STR, 0); m = s.name("m"); return f"S {{ l: {a[0]}, s: {b[0]}, c: c{m}, a: {m} }}", a[1] + " " + b[1], f"S {{ a: {m}, c: c{m}, l: {a[2]}, s: {b[2]} }}"
        if d > 0 and k < .25 and t == s.J: v = s.r.choice(list(s.of[t])); a = [s.bind(x, 0) for x in s.fields(t, v)]; return s.make(t, v, [x[0] for x in a]), " ".join(x[1] for x in a), s.make(t, v, [x[2] for x in a])
        x = s.name()
        if k < .55: return f"mut {x}", " ".join(s.change(x, t, 1) for _ in range(s.c(1, 1, 2))), x
        if k < .70: y = s.name(); return x, f"let mut {y} = {x}; {s.change(y, t, 1)}", y
        if k < .75: return "_", "", s.val(t, 1)
        if k < .78 and t not in s.of: return f"ref {x}", s.look(x + ".clone()", t), f"{x}.clone()"
        return x, s.look(x, t) if s.yes(.7) else "", x

    def arm(s, t, d, v):
        a = [s.bind(x, d) for x in s.fields(t, v)]
        return s.make(t, v, [x[0] for x in a]), " ".join(x[1] for x in a), s.make(t, v, [x[2] for x in a])

    # An expression that uses up x, an enum of type t, and makes another of it.
    def take(s, x, t, d=2):
        vs = [v for v in s.of[t] if v != "N"]
        k = s.r.randrange(8)
        if k < 5:
            arms = []
            for v in s.r.sample(vs, s.r.randrange(1, len(vs) + 1)) + ([s.r.choice(vs)] if s.yes(.3) else []):
                p, do, back = s.arm(t, 1 if d > 0 else 0, v)
                guard = s.guard(p) if s.yes(.35) else ""
                arms.append(f"{p}{guard} => {{ {do} {back if s.yes(.8) else s.val(t, 1)} }}")
            y = s.name()
            return f"match {x} {{ {' '.join(arms)} {s.c(f'{y} => {y}', f'mut {y} => {{ show(&{y}); {y} }}')} }}"
        v = s.r.choice(vs)
        p, do, back = s.arm(t, 1, v)
        if k == 5: return f"if let {p} = {x} {{ {do} {back} }} else {{ {s.val(t, 1)} }}"
        if k == 6: l = s.name("'l"); return f"{l}: {{ let {p} = {x} else {{ break {l} {t}::N; }}; {do} {back} }}"
        l = s.name("'l")
        return f"{l}: {{ if let {p} = {x} {{ {do} break {l} {back}; }} {t}::N }}"

    def guard(s, p):
        names = [w for w in p.replace(",", " ").replace("(", " ").replace(")", " ").replace("}", " ").split() if w[0] == "x" and w[1:].isdigit()]
        if not names or "ref " in p: return s.c(" if c > 1", " if inc(&mut c) > 3")
        x = s.r.choice(names)
        return s.c(f" if hash(&{x}) % 2 == 0", f" if {{ show(&{x}); c > 2 }}", f" if {x} == {x}.clone()", f" if format!(\"{{:?}}\", {x}).len() > 6")

    # Another one like x.
    def clone(s, x, t):
        k = s.r.randrange(26)
        return [f"{x}.clone()", f"{x}.clone()", f"{x}.clone()", f"{x}.clone().clone()", f"dup(&{x})", f"{x}.to_owned()", f"Some(&{x}).cloned().unwrap()", f"vec![{x}.clone(); 3].pop().unwrap()", f"vec![{x}.clone(); 3].swap_remove(0)", f"twice({x}.clone()).0", f"twice({x}.clone()).1",
            f"std::iter::repeat({x}.clone()).nth(1).unwrap()", f"Rc::unwrap_or_clone(Rc::new({x}.clone()))", f"Cow::Borrowed(&{x}).into_owned()", f"[{x}.clone(), {x}.clone()].last().unwrap().clone()", f"*Box::new({x}.clone())", f"(Hold {{ e: {x}.clone(), n: 1 }}).e", f"({x}.clone(), 1).0",
            f"{{ let mut z = {t}::N; z.clone_from(&{x}); z }}", f"[{x}.clone()].to_vec().remove(0)", f"[&{x}, &{x}].into_iter().cloned().last().unwrap()", f"(|| {x}.clone())()", f"id({x}.clone())", f"RefCell::new({x}.clone()).into_inner()", f"{{ let mut z = [{t}::N, {t}::N]; z.fill({x}.clone()); let [_, b] = z; b }}",
            f"HashMap::from([(1, {x}.clone())]).get(&1).cloned().unwrap()"][k]

    def fits(s):
        o, y = s.O, s.name("o")
        a, b = s.arm(o, 1, "V"), s.arm(o, 1, "V")
        other = s.clone(y, o).replace(f"{o}::N", s.val(o))
        return f"let {y} = {s.val(o)}; " + s.c(f"let {a[0]} = {other}; {a[1]} let {b[0]} = {y}.clone(); {b[1]} show(&{b[2]});", f"let g = |{a[0]}: {o}| {{ {a[1]} {a[2]} }}; show(&g({other})); show(&g({y}.clone()));",
            f"for {a[0]} in vec![{y}.clone(); 2] {{ {a[1]} }}", f"for (i, {a[0]}) in [{other}, {y}.clone()].into_iter().enumerate() {{ {a[1]} show(&i); }}", f"fn g({a[0]}: {o}) -> {o} {{ let mut c = 0; {a[1]} {a[2]} }} show(&g({y}.clone())); show(&g({other}));",
            f"let ({a[0]}, _) = twice({y}.clone()); {a[1]} let Hold {{ e: {b[0]}, n }} = (Hold {{ e: {y}.clone(), n: 2 }}); {b[1]}", f"let l: Vec<{o}> = [{y}.clone(), {other}].into_iter().map(|{a[0]}| {{ {a[1]} {a[2]} }}).collect(); show(&l);", f"if let Some({a[0]}) = [{y}.clone()].first().cloned() {{ {a[1]} }}") + f" show(&{y});"

    def st(s, d=2):
        if s.O and s.yes(.25): return s.fits()
        x, t = s.r.choice(s.vars)
        k = s.r.randrange(20)
        y = s.name("v")
        if k < 5:
            s.vars.append((y, t))
            return f"let mut {y} = {s.clone(x, t)};"
        if k < 8: s.vars.append((y, t)); return f"let mut {y} = {s.take(s.clone(x, t), t)};"
        if k < 11: return s.change(x, t)
        if k == 11: s.vars.append((y, t)); return f"let mut {y} = {s.take(x, t)}; {x} = {s.clone(y, t)};"
        if k == 12: return f"let list = vec![{x}.clone(); 2]; for {y} in {s.c('list.clone()', 'list.iter().cloned()', 'list')} {{ show(&{s.take(y, t)}); }}"
        if k == 13: return f"let list = vec![{x}.clone(), {s.val(t)}]; let new: Vec<{t}> = list.iter().map(|z| {s.take('z.clone()', t)}).collect(); show(&list); show(&new);"
        if k == 14: vs = [v for v in s.of[t] if v != "N"]; p, do, back = s.arm(t, 1, s.r.choice(vs)); return f"while let {p} = {s.clone(x, t)} {{ {do} {x} = {s.val(t)}; if inc(&mut c) > 4 {{ break; }} }}"
        if k == 15: vs = [v for v in s.of[t] if v != "N"]; p, do, back = s.arm(t, 0, s.r.choice(vs)); return f"show(&matches!({s.clone(x, t)}, {p.replace('mut ', '').replace('ref ', '')}));"
        if k == 16: return f"let f = move |{y}: {t}| -> {t} {{ {s.take(y, t)} }}; show(&f({x}.clone())); show(&f({s.clone(x, t)}));".replace("inc(&mut c)", "c")
        if k == 17: return f"if {s.c('c < 9', f'{x} != {t}::N')} {{ {s.st(d - 1) if d > 0 else ''} }}" if False else f"show(&({x} == {s.val(t)}, {x}.cmp(&{s.clone(x, t)}), hash(&{x})));"
        if k == 18: # a const is made anew wherever it is said
            v = s.r.choice([v for v in s.of[t] if v != "N"])
            if not all(f in (L, STR, "i32", C, A3) for f in s.fields(t, v)): return f"show(&{x});"
            empty = s.make(t, v, ["Vec::new()" if f == L else "String::new()" if f == STR else s.val(f) for f in s.fields(t, v)])
            return f"const K{y}: {t} = {empty}; for _ in 0..2 {{ show(&{s.take(f'K{y}', t)}); }} show(&K{y});"
        return f"{{ let mut set = BTreeSet::from([{x}.clone(), {s.val(t)}]); let first = set.pop_first().unwrap(); show(&{s.take('first', t)}); show(&set); }}"

    def fn(s, i):
        lines = s.types(i)
        s.vars = [("v", s.E), ("w", s.E)]
        body = " ".join(s.st() + f" show(&{s.r.choice(s.vars)[0]});" for _ in range(s.r.randrange(3, 7)))
        end = " ".join(f"show(&{x});" for x, _ in s.vars if f"let mut {x} " in body or x in "vw")
        return "\n".join(lines) + f"\nfn f{i}() {{ let mut c = 0; let mut v = {s.val(s.E)}; let mut w = v.clone(); {body} {end} }}\n"

    def prog(s):
        out = [HEAD]
        for i in range(16): out.append(s.fn(i))
        out.append('''fn main() {
  panic::set_hook(Box::new(|_| {}));
''')
        out += [f'  print!("f{i}: "); println!("{{}}", panic::catch_unwind(f{i}).is_ok());\n' for i in range(16)]
        return "".join(out) + "}\n"
