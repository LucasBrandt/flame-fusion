"""Closures: what they take along and how (all of it, a field, a copy, a reference), where they are kept, how they are called, what
changes meanwhile, and when what they hold is dropped. With a panic at each step.

What is still there, and what a closure that is still wanted has borrowed, is kept track of roughly; rustc says no to the rest.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{cell::{Cell, RefCell}, fmt::Debug, panic, rc::Rc};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn t(s: &str) { print!("{s};"); N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!!"); panic!("tick") } }) }
fn show<T: Debug>(x: T) { print!("{x:?} "); t("") }
#[derive(Debug, PartialEq)] struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
impl Clone for D { fn clone(&self) -> D { t("cl"); D(self.0 + 100) } }
#[derive(Debug, Clone, Copy, PartialEq)] struct P { x: i32, y: (i32, i32), z: [i32; 2] }
#[derive(Debug, Clone)] struct T { a: i32, d: D, p: P }
#[derive(Debug, Clone)] struct S { n: i32, d: D, p: P, v: Vec<i32>, t: (i32, D), s: String, o: Option<D>, b: Box<T>, _n: i32 }
#[derive(Debug)] struct L { d: D, n: i32, p: P } impl Drop for L { fn drop(&mut self) { print!("~L{} ", self.n); } }
#[derive(Debug, Clone)] enum E { One(D, i32), Two { d: D, n: i32 } }
#[derive(Debug, Clone)] enum U { Only(D, i32) }
fn mp(n: i32) -> P { P { x: n, y: (n + 1, n + 2), z: [n + 3, n + 4] } }
fn mt(n: i32) -> T { T { a: n, d: D(n + 1), p: mp(n + 2) } }
fn ms(n: i32) -> S { S { n, d: D(n + 1), p: mp(n + 2), v: vec![n, n + 1], t: (n + 3, D(n + 4)), s: format!("s{n}"), o: Some(D(n + 5)), b: Box::new(mt(n + 6)), _n: -n } }
struct H<F> { f: F, d: D }
impl<F: Fn(i32) -> R, R> H<F> { fn go(&self) -> R { (self.f)(self.d.0) } }
struct HB<'a, R> { d: D, f: Box<dyn FnMut(i32) -> R + 'a>, e: D }
impl<R> HB<'_, R> { fn go(&mut self) -> R { self.d.0 += 1; (self.f)(self.d.0) } }
fn by_ref<R>(f: &dyn Fn(i32) -> R) -> R { t("br"); f(1) }
fn by_mut<R>(f: &mut dyn FnMut(i32) -> R) -> R { t("bm"); f(1) }
fn gen_ref<R>(f: impl Fn(i32) -> R) -> R { let _d = D(900); f(2); f(3) }
fn gen_mut<R, F: FnMut(i32) -> R>(mut f: F) -> R { let _d = D(901); f(2); f(3) }
fn gen_once<R, F: FnOnce(i32) -> R>(f: F) -> R { let _d = D(902); f(4) }
fn boxed<'a, R>(f: impl FnMut(i32) -> R + 'a) -> Box<dyn FnMut(i32) -> R + 'a> { t("bx"); Box::new(f) }
fn wrap<R>(f: impl Fn(i32) -> R) -> impl Fn(i32) -> R { let d = D(903); move |a| { let _x = &d; f(a + 1) } }
'''

FIELDS = {
    "P": {"x": "i32", "y": "ii", "z": "a2"}, "ii": {"0": "i32", "1": "i32"}, "a2": {}, "T": {"a": "i32", "d": "D", "p": "P"},
    "S": {"n": "i32", "d": "D", "p": "P", "v": "V", "t": "iD", "s": "Str", "o": "O", "b": "BT", "_n": "i32"}, "iD": {"0": "i32", "1": "D"},
    "BT": {"a": "i32", "d": "D", "p": "P"}, "L": {"d": "D", "n": "i32", "p": "P"}, "D": {"0": "i32"},
    "&S": {"n": "i32", "d": "D", "p": "P", "v": "V", "t": "iD", "s": "Str", "o": "O", "b": "BT"}, "&T": {"a": "i32", "d": "D", "p": "P"},
    "&P": {"x": "i32", "y": "ii", "z": "a2"},
}
FIELDS["&mS"], FIELDS["&mT"], FIELDS["&mP"] = FIELDS["&S"], FIELDS["&T"], FIELDS["&P"]
MAKE = {"i32": "{n}", "D": "D({n})", "P": "mp({n})", "T": "mt({n})", "S": "ms({n})", "iD": "({n}, D({n}1))", "V": "vec![{n}, 1]", "Str": 'String::from("x{n}")', "O": "Some(D({n}))",
        "BT": "Box::new(mt({n}))", "L": "L {{ d: D({n}), n: {n}, p: mp({n}) }}", "ii": "({n}, 2)", "a2": "[{n}, 3]", "Rc": "Rc::new(D({n}))", "RC": "Rc::new(RefCell::new({n}))", "E": "E::One(D({n}), 5)",
        "U": "U::Only(D({n}), 6)", "C": "Cell::new({n})", "BD": "Box::new(D({n}))"}
TYPES = {"i32": "i32", "D": "D", "P": "P", "T": "T", "S": "S", "iD": "(i32, D)", "V": "Vec<i32>", "Str": "String", "O": "Option<D>", "BT": "Box<T>", "L": "L", "ii": "(i32, i32)", "a2": "[i32; 2]", "()": "()",
         "Rc": "Rc<D>", "RC": "Rc<RefCell<i32>>", "E": "E", "U": "U", "C": "Cell<i32>", "BD": "Box<D>"}
COPY = {"i32", "P", "ii", "a2"}
NO_CLONE = {"L", "&mS", "&mT", "&mP"}


class Closures:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = 0
        s.names = 0
        s.edition = s.c("2021", "2021", "2021", "2024", "2018")

    def c(s, *a): return s.r.choice(a)
    def num(s): s.k += 1; return s.k
    def name(s, p="v"): s.names += 1; return f"{p}{s.names}"
    def make(s, t): return MAKE[t].format(n=s.num() * 10)

    # Every place in the variables: path, type, whether it can be written, whether it can be moved out of.
    def places(s):
        out = []
        def go(path, t, mut, own, depth):
            out.append((path, t, mut, own))
            if depth == 0: return
            if t.startswith("&"): mut, own = t[1] == "m", False
            if t in ("L", "D"): own = False
            for f, ft in FIELDS.get(t, {}).items(): go(path + (f,), ft, mut, own, depth - 1)
        for v, (t, mut) in s.vars.items(): go((v,), t, mut, True, 3)
        return out

    def there(s, path, whole=True):
        meets = lambda a, b: a[:len(b)] == b or (whole and b[:len(a)] == a)
        return not any(meets(path, g) for g in s.gone)

    # `how`: r read, w write, m move
    def free(s, path, how):
        for held in s.held.values():
            for q, h in held:
                if (path[:len(q)] == q or q[:len(path)] == path) and not (how == "r" and h == "r"): return False
        return True

    def pick(s, how, types=None):
        ps = [p for p in s.places() if (types is None or p[1] in types) and s.there(p[0]) and s.free(p[0], how) and (how == "r" or how == "w" and p[2] or how == "m" and (p[3] or p[1] in COPY) and not p[1].startswith("&m"))]
        if not ps: return None
        roots = [*{p[0][0]: 0 for p in ps}]
        root = s.r.choice(roots)
        p = s.r.choice([p for p in ps if p[0][0] == root])
        s.used.append((p[0], "r" if how == "m" and p[1] in COPY else how, p[1]))
        if how == "m" and p[1] not in COPY and not p[1].startswith("&"): s.gone.append(p[0])
        return ".".join(p[0]), p[1]

    # One thing that is done with what there is.
    def st(s, depth=1):
        k = s.r.randrange(34)
        if k < 5:
            p = s.pick("r")
            return f"show(&{p[0]});" if p else ""
        if k < 9:
            p = s.pick("w", {"i32"})
            return s.c("{} += {};", "{} = {};", "{} *= {};").format(p[0], s.r.randrange(2, 5)) if p else ""
        if k == 9:
            p = s.pick("w", {"D", "P", "iD", "O", "Str", "V", "ii", "T", "BT", "a2", "E"})
            return f"{p[0]} = {s.make(p[1])};" if p else ""
        if k in (10, 11):
            p = s.pick("m")
            if not p: return ""
            v = s.name("m")
            return s.c(f"drop({p[0]});", f"let {v} = {p[0]}; show(&{v});", f"let mut {v} = {p[0]};", f"show({p[0]});", f"let _x = {p[0]};", f"let _ = {p[0]};")
        if k == 12:
            p = s.pick("w", {"V"})
            return s.c("{}.push(7);", "{}.pop();", "{}[0] += 1;", "for x in {}.iter_mut() {{ *x += 1; }}", "{}.truncate(1);").format(p[0]) if p else ""
        if k == 13:
            p = s.pick("w", {"Str"})
            return s.c("{}.push('!');", "{}.clear();", "{} += \"q\";").format(p[0]) if p else ""
        if k == 14:
            p = s.pick("w", {"O"})
            return s.c("if let Some(d) = &mut {} {{ d.0 += 1; }}", "show({}.take());", "{}.replace(D(77));", "if let Some(ref mut d) = {} {{ d.0 += 2; }}", "{}.get_or_insert_with(|| D(78)).0 += 1;").format(p[0]) if p else ""
        if k == 15:
            p = s.pick("r", {"O", "E", "U"})
            if not p: return ""
            return {"O": s.c("if let Some(d) = &{0} {{ show(d.0); }}", "match {0} {{ Some(ref d) if d.0 > 3 => show(d), _ => t(\"no\") }}", "match {0} {{ Some(_) => t(\"some\"), None => {{}} }}", "show({0}.as_ref().map(|d| d.0));", "show({0}.is_some());"),
                    "E": s.c("match &{0} {{ E::One(d, _) => show(d), E::Two {{ n, .. }} => show(n) }}", "if let E::One(_, n) = {0} {{ show(n); }}", "match {0} {{ E::One(ref d, n) => show((d, n)), _ => t(\"two\") }}"),
                    "U": s.c("let U::Only(ref d, _) = {0}; show(d);", "let U::Only(_, n) = {0}; show(n);", "match {0} {{ U::Only(_, _) => t(\"only\") }}")}[p[1]].format(p[0])
        if k == 16:
            p = s.pick("m", {"O", "E", "U"})
            if not p: return ""
            return {"O": s.c("if let Some(d) = {0} {{ show(d.0); }}", "match {0} {{ Some(d) => drop(d), None => {{}} }}", "show({0}.map(|d| d.0));"),
                    "E": "match {0} {{ E::One(d, _) => show(d), E::Two {{ d, n }} => show(n) }}", "U": s.c("let U::Only(d, _) = {0}; show(&d);", "let U::Only(_, _) = {0};")}[p[1]].format(p[0])
        if k in (17, 18):
            p = s.pick(s.c("m", "m", "r"), {"S", "T", "P", "iD", "ii", "L"})
            if not p: return ""
            return {"S": s.c("let S {{ n, d, .. }} = {0}; show((n, &d));", "let S {{ p: P {{ x, .. }}, _n, .. }} = {0}; show(x + _n);", "let S {{ t: (a, _), o, .. }} = {0}; show(a);", "let S {{ ref d, ref s, .. }} = {0}; show((d, s));", "let S {{ d: _, b, .. }} = {0}; show(b.a);"),
                    "T": s.c("let T {{ a, d, .. }} = {0}; show(&d);", "let T {{ p, .. }} = {0}; show(p);", "let T {{ d: ref e, .. }} = {0}; show(e);", "let T {{ .. }} = {0};"),
                    "P": s.c("let P {{ x, y: (q, _), z: [w, ..] }} = {0}; show(x + q + w);", "let P {{ z, .. }} = {0}; show(z);"), "iD": s.c("let (a, b) = {0}; show(&b);", "let (a, _) = {0}; show(a);", "let (_, ref b) = {0}; show(b);"),
                    "ii": "let (a, b) = {0}; show(a * b);", "L": s.c("let L {{ ref d, n, .. }} = {0}; show((d, n));", "let L {{ n, p, .. }} = {0}; show((n, p));")}[p[1]].format(p[0])
        if k == 19:
            p = s.pick("w")
            if not p: return ""
            r = s.name("r")
            if p[1] == "i32": return f"let {r} = &mut {p[0]}; *{r} += 1; show({r});"
            return f"let {r} = &mut {p[0]}; show({r});" if p[1] not in MAKE else s.c(f"let {r} = &mut {p[0]}; *{r} = {s.make(p[1])};", f"show(std::mem::replace(&mut {p[0]}, {s.make(p[1])}));")
        if k == 20:
            p = s.pick("r")
            return f"let {s.name('_r')} = &{p[0]};" if p else ""
        if k == 21:
            p = s.pick("r")
            if not p or p[1] not in MAKE or p[1] in NO_CLONE: return ""
            return f"show({p[0]}.clone());"
        if k == 22:
            p = s.pick("r", {"RC"})
            return s.c("*{}.borrow_mut() += 1;", "show({}.borrow());", "{}.replace(4);").format(p[0]) if p else ""
        if k == 23:
            p = s.pick("r", {"C"})
            return s.c("{0}.set({0}.get() + 1);", "show({0}.get());", "show({0}.replace(8));").format(p[0]) if p else ""
        if k == 24:
            p = s.pick("w", {"a2", "V"})
            return f"{p[0]}[{s.c('1', '0', '0')}] += 5;" if p else ""
        if k == 25:
            c = s.pick("r", {"i32"})
            if not c: return ""
            gone = list(s.gone)
            a = s.st(depth)
            after, s.gone = s.gone, gone
            b = s.st(depth)
            s.gone += [g for g in after if g not in s.gone]
            return f"if {c[0]} % 2 == 0 {{ {a} }} else {{ {b} }}"
        if k == 26: return s.c('t("x");', "let _g = D(%d);" % s.num())
        if k == 27:
            p, q = s.pick("w", {"i32"}), s.pick("r", {"i32"})
            return f"{p[0]} {s.c('=', '+=', '-=')} {q[0]};" if p and q else ""
        if k == 28:
            p = s.pick("r", {"i32"})
            return s.c("let z = [{0}, 1].map(|q| q + {0}); show(z);", "show((0..2).map(|q| q * {0}).sum::<i32>());", "let g = || {0} + 1; show(g());").format(p[0]) if p else ""
        if k > 28 and depth > 0: return s.closure(depth - 1)
        if k == 29:
            fs = [f for f, (t, _) in s.vars.items() if t in ("Fn", "Mu") and s.there((f,)) and s.free((f,), "r" if t == "Fn" else "w")]
            if fs:
                f = s.r.choice(fs)
                s.used.append(((f,), "r" if s.vars[f][0] == "Fn" else "w", s.vars[f][0]))
                return s.c(f"show({f}(5));", f"show({f}(6));", f"show([3].map(|x| {f}(x)));")
        return ""

    # Closures that std calls, or does not.
    def std(s):
        text, kind, ret, held, _ = s.lit(0)
        for path, how in held:
            if how == "m" and s.there(path): s.gone.append(path)
        some = s.c("Some(3)", "None::<i32>", "Some(4)")
        body = text[text.index("{"):]
        move = "move " if text.startswith("move") else ""
        nothing = f"{move}|| {{ let a = 1; {body} }}"
        x = [f"show({some}.map({text}));", f"show({some}.map({text}).is_some());", f"show(Err::<{TYPES[ret]}, i32>(2).unwrap_or_else({text}));", f"show(Ok::<i32, i32>(2).map({text}).is_ok());",
             f"show(None.unwrap_or_else({nothing}));", f"show(panic::catch_unwind(panic::AssertUnwindSafe({nothing})).is_ok());", f"show({some}.is_some_and(|x| {{ show(x); true }}).then({nothing}));", f"show(({text})(3));",
             f"let mut e = None; e.get_or_insert_with({nothing}); show(e);", f"show({some}.map_or(0, |_| 1)); show(false.then({nothing}));"]
        if kind != "FnOnce":
            x += [f"show((0..{s.r.randrange(4)}).map({text}).collect::<Vec<_>>());", f"show((0..2).map({text}).count());", f"let mut it = (0..3).map({text}); show(it.next()); t(\"it\"); drop(it);", f"(0..2).map({text}).for_each(|x| show(x));",
                  f"let mut l = vec![3, 1, 2]; l.retain({'move ' if move else ''}|&a| {{ {body}; a > 1 }}); show(l);", f"let mut f = {text}; show([1, 2].into_iter().map(&mut f).collect::<Vec<_>>()); show(f(1));", f"show(std::iter::repeat_with({nothing}).take(2).collect::<Vec<_>>());"]
        return s.r.choice(x)

    # A closure as text, its kind, what it returns, and what it holds.
    def lit(s, depth, takes=None):
        outer = s.used, list(s.gone), dict(s.held), dict(s.vars)
        s.used, before = [], list(s.gone)
        param = takes or s.c("a", "a", "_a", "mut a", "_")
        if param.endswith("a") and param != "_a": s.vars["a"] = ("i32", param == "mut a")
        body = " ".join(x for x in (s.st(depth) for _ in range(s.r.randrange(1, 4))) if x)
        ret = s.c("i32", "i32", "()", "()", "D", "P", "O", "Str")
        if ret == "()": last = ""
        else:
            p = s.pick("m", {ret}) if s.r.random() < .75 else None
            last = p[0] if p else s.make(ret)
        used = [u for u in s.used if u[0][0] != "a"]
        gone = [g for g in s.gone if g not in before]
        s.used, s.gone, s.held, s.vars = outer
        move = s.r.random() < .45
        kind = "FnOnce" if gone else "FnMut" if any(h == "w" for _, h, _ in used) else "Fn"
        held = []
        for path, how, t in used:
            if move:
                # (Whether only a part goes along is for rustc to say.)
                if t not in COPY and not t.startswith("&S"): held.append((path, "m"))
            else: held.append((path, how))
        s.used += used
        return f"{'move ' if move else ''}|{param}{': i32' if param != '_' or True else ''}| {{ {body} {last} }}", kind, ret, held, not any(h == "w" and not move or t in NO_CLONE for _, h, t in used)

    def closure(s, depth):
        text, kind, ret, held, clone = s.lit(depth)
        f = s.name("f")
        rt = TYPES[ret]
        for path, how in held:
            if how == "m" and s.there(path): s.gone.append(path)
        borrowed = [(p, h) for p, h in held if h != "m"]
        kinds = {"Fn": ["Fn", "FnMut", "FnOnce"], "FnMut": ["FnMut", "FnOnce"], "FnOnce": ["FnOnce"]}[kind]
        def between():
            s.held[f] = borrowed
            x = " ".join(s.st(0) for _ in range(s.r.randrange(0, 3)))
            del s.held[f]
            return x
        a = lambda: str(s.r.randrange(1, 9))
        out = []
        k = s.r.randrange(18)
        use = s.r.choice(kinds)
        if k < 4:
            out.append(f"let mut {f} = {text};")
            if kind == "FnOnce": out += [between(), f"show({f}({a()}));"]
            else:
                for _ in range(s.r.randrange(1, 4)): out += [between(), f"show({f}({a()}));"]
                if s.r.random() < .3: out.append(f"drop({f});")
        elif k == 4:
            call = {"Fn": s.c("by_ref(&{})", "gen_ref(&{})", "gen_ref({})", "wrap({})(1)"), "FnMut": s.c("by_mut(&mut {})", "gen_mut({})", "gen_mut(&mut {})", "boxed({})(5)"), "FnOnce": "gen_once({})"}[use]
            out += [f"let mut {f} = {text};", between(), f"show({call.format(f)});"]
        elif k == 5:
            call = {"Fn": s.c("gen_ref", "gen_ref"), "FnMut": "gen_mut", "FnOnce": "gen_once"}[use]
            out.append(f"show({call}({text}));")
        elif k == 6:
            out.append(f"let mut {f}: Box<dyn {use}(i32) -> {rt}> = Box::new({text});")
            for _ in range(1 if use == "FnOnce" else s.r.randrange(1, 3)): out += [between(), f"show({f}({a()}));"]
            if use != "FnOnce" and s.r.random() < .4: out.append(f"let {f}b = {f}; show(1); drop({f}b);")
        elif k == 7:
            out += [f"let mut {f}h = {s.c('H {{ f: {}, d: D(910) }}', 'H {{ d: D(911), f: {} }}').format(text)};", between()]
            out.append({"Fn": s.c(f"show({f}h.go());", f"show(({f}h.f)(2));"), "FnMut": f"show(({f}h.f)(2)); show(({f}h.f)(3));", "FnOnce": s.c(f"show(({f}h.f)(2));", f"let H {{ f, .. }} = {f}h; show(f(3));", f"let H {{ f, d }} = {f}h; drop(d); show(f(3));")}[use])
        elif k == 8 and use != "FnOnce":
            out += [f"let mut {f}h = HB {{ d: D(920), f: Box::new({text}), e: D(921) }};", between(), f"show({f}h.go());", s.c("", f"drop({f}h.d);", f"let old = std::mem::replace(&mut {f}h.f, Box::new(|_| {s.make(ret) if ret != '()' else '()'})); show({f}h.go()); drop(old);", f"{f}h.f = Box::new(|_| {s.make(ret) if ret != '()' else '()'}); show({f}h.go());"), between()]
        elif k in (9, 10) and use != "FnOnce":
            t2, kind2, ret2, held2, _ = s.lit(0)
            for path, how in held2:
                if how == "m" and s.there(path): s.gone.append(path)
            other = "" if ret2 != ret or kind2 == "FnOnce" else f", Box::new({t2})"
            v = s.c("Vec<Box<dyn FnMut(i32) -> {}>>", "Vec<Box<dyn FnMut(i32) -> {} + '_>>").format(rt)
            borrowed += [(p, h) for p, h in held2 if h != "m"]
            out += [f"let mut {f}: {v} = vec![Box::new({text}){other}];", between()]
            out.append(s.c(f"for f in {f}.iter_mut() {{ show(f(1)); }}", f"for mut f in {f} {{ show(f(1)); }}", f"show({f}[0](4)); {f}.remove(0); t(\"rm\");", f"while let Some(mut f) = {f}.pop() {{ show(f(1)); }}", f"{f}.iter_mut().for_each(|f| show(f(2))); {f}.clear();"))
        elif k == 11 and clone and kind != "FnMut":
            out += [f"let {f} = {text};", f"let {f}c = {f}.clone();", f"show({f}(1));", between() if kind == "FnOnce" else "", f"show({f}c(2));", s.c("", f"drop({f}c);")]
        elif k == 12 and kind == "Fn":
            out += [f"let {f}: Rc<dyn Fn(i32) -> {rt}> = Rc::new({text});", f"let {f}c = {f}.clone();", f"show({f}c(1));", s.c(f"drop({f});", f"drop({f}c);", ""), between()]
        elif k == 13:
            out += [f"let mut {f} = Some({text});", between()]
            out.append(s.c(f"show({f}.take().unwrap()(1));", f"if let Some(f) = {f}.take() {{ show(f(1)); }}", f"show({f}.map(|f| f(1)));") if use == "FnOnce" else s.c(f"if let Some(f) = &mut {f} {{ show(f(1)); show(f(2)); }}", f"show({f}.as_mut().unwrap()(1));", f"{f}.as_mut().map(|f| show(f(1)));"))
            out.append(s.c("", between(), f"show({f}.is_some());"))
        elif k == 14 and use != "FnOnce":
            out += [f"show([1, 2].into_iter().map({text}).collect::<Vec<_>>());"]
        elif k == 15 and kind != "FnOnce":
            out.append(f"let mut {f} = {text};")
            s.vars[f] = ("Fn" if kind == "Fn" else "Mu", True)
            s.held[f + "!"] = borrowed
        elif k == 16 and use != "FnOnce":
            out += [f"let mut {f} = {text};", f"let mut {f}g = {s.c('', 'move ')}|a: i32| {{ t(\"g\"); {f}(a + 1) }};", f"show({f}g(2));", between(), s.c("", f"show({f}g(3));", f"show(gen_{'ref' if kind == 'Fn' else 'mut'}({f}g));")]
        elif k == 17:
            out += [f"let mut {f}: Option<Box<dyn FnOnce(i32) -> {rt}>> = Some(Box::new({text}));", between(), s.c(f"if let Some(f) = {f}.take() {{ show(f(1)); }}", f"show({f}.map(|f| f(2)));", f"{f} = None; t(\"none\");", f"show(({f}.unwrap())(3));")]
        else:
            out += [f"let mut {f} = {text};", between(), s.c(f"drop({f});", f"let _ = {f};", "", f"let _k = {f}; t(\"k\");")]
        return " ".join(x for x in out if x)

    # Made in a loop, or by a function.
    def many(s):
        p = s.r.choice(["D", "P", "S", "T", "iD"])
        saved = s.vars, s.gone, s.held, s.used
        s.vars, s.gone, s.held, s.used = {"q": (p, True), "i": ("i32", False)}, [], {}, []
        text, kind, ret, held, clone = s.lit(0)
        s.vars, s.gone, s.held, s.used = saved
        if not text.startswith("move"): text = "move " + text
        kind = {"Fn": s.c("Fn", "FnMut"), "FnMut": "FnMut", "FnOnce": "FnOnce"}[kind]
        v = s.name("w")
        call = "f(1)" if kind == "FnOnce" else "(f(1), f(2))"
        if s.r.random() < .5:
            made = f"let mut {v}: Vec<Box<dyn {kind}(i32) -> {TYPES[ret]}>> = vec![]; for i in 0..{s.r.randrange(1, 4)} {{ let mut q = {s.make(p)}; {s.c('', 'show(&q);')} {v}.push(Box::new({text})); }}"
        else:
            made = f"fn {v}mk(mut q: {TYPES[p]}, i: i32) -> {s.c('impl ', 'Box<dyn ')}{kind}(i32) -> {TYPES[ret]}"
            made += f"> {{ let _e = D(950); Box::new({text}) }}" if "Box<dyn " in made[:made.index("(i32) ->")].split("->")[1] else f" {{ let _e = D(951); {text} }}"
            made += f" let {v} = vec![{v}mk({s.make(p)}, 1), {v}mk({s.make(p)}, 2)];"
        return made + s.c(f" for mut f in {v} {{ show({call}); }}", f" let mut it = {v}.into_iter(); if let Some(mut f) = it.next() {{ show({call}); }} drop(it);", f" {v}.into_iter().rev().for_each(|mut f| show({call}));")

    def fn(s, i):
        s.vars, s.gone, s.held, s.used = {}, [], {}, []
        head = []
        for _ in range(s.r.randrange(1, 4)):
            t = s.c("i32", "i32", "D", "P", "T", "S", "S", "S", "iD", "V", "Str", "O", "BT", "L", "Rc", "RC", "E", "U", "C", "BD", "&S", "&mS", "&mT", "&mP", "&T")
            v = s.name()
            mut = s.r.random() < .75
            if t[0] == "&":
                base = t.lstrip("&m")
                head.append(f"let mut {v}o = {s.make(base)}; let {'mut ' if mut else ''}{v} = &{'mut ' if t[1] == 'm' else ''}{v}o;")
            else: head.append(f"let {'mut ' if mut else ''}{v} = {s.make(t)};")
            s.vars[v] = (t, mut)
        body = [s.closure(1) if s.r.random() < .5 else s.std() if s.r.random() < .4 else s.many() if s.r.random() < .25 else s.st(1) for _ in range(s.r.randrange(2, 5))]
        end = " ".join(f"show(&{v});" for v, (t, _) in s.vars.items() if t not in ("Fn", "Mu") and s.there((v,)))
        return f"fn f{i}() {{ {' '.join(head + [b for b in body if b])} {end} t(\"end\"); }}"

    def prog(s):
        out = [f"// edition: {s.edition}\n", HEAD]
        n = 20
        for i in range(n): out.append(s.fn(i) + "\n")
        # Whole first, and then once for each thing it does, with that one panicking.
        out.append('''fn all(name: &str, f: fn()) { for n in 0..40 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  panic::set_hook(Box::new(|_| {}));
''')
        out += [f'  all("f{i}", f{i});\n' for i in range(n)]
        return "".join(out) + "}\n"
