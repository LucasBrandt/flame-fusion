"""Which impl is chosen: traits with impls for types that are nearly the same, asked in every way there is.

A type is a tuple: ('i32',), ('Vec', T), ('fn', A, R). In the pattern of an impl a string is a type parameter.
"""
import random

LEAF = {
    "i32": ["1", "-7"], "u8": ["2u8", "200u8"], "i64": ["5i64"], "bool": ["true"], "char": ["'c'"], "()": ["()"], "f64": ["1.5"],
    "String": ['String::from("st")', 'String::new()'], "S": ["S(3)", "S(4)"], "E": ["E::A", "E::B(1)"],
}
WRAP = ["&", "&mut", "Box", "Rc", "Vec", "arr2", "arr3", "&[]", "Option", "1", "2", "G", "Cell", "&mut[]", "Ref", "RefMut", "MutexGuard", "RwLockReadGuard", "RwLockWriteGuard"]
# How each of the guards is made, out of something that is never dropped.
GUARDS = {"Ref": "RefCell::new({})).borrow()", "RefMut": "RefCell::new({})).borrow_mut()", "MutexGuard": "Mutex::new({})).lock().unwrap()",
          "RwLockReadGuard": "RwLock::new({})).read().unwrap()", "RwLockWriteGuard": "RwLock::new({})).write().unwrap()"}
SIZED_ONLY = {"str", "[]", "dyn"}


def show(t):
    if isinstance(t, str): return t
    k = t[0]
    a = [show(x) for x in t[1:]]
    if k in LEAF or k == "str": return k
    if k in ("&", "&mut"): return f"{k}{' ' if k == '&mut' else ''}{a[0]}"
    if k in ("Box", "Rc", "Vec", "Option", "Cell", "G"): return f"{k}<{a[0]}>"
    if k in GUARDS: return f"{k}<'_, {a[0]}>"
    if k in ("arr2", "arr3"): return f"[{a[0]}; {k[3]}]"
    if k == "arrN": return f"[{a[0]}; N]"
    if k == "[]": return f"[{a[0]}]"
    if k == "1": return f"({a[0]},)"
    if k == "2": return f"({a[0]}, {a[1]})"
    if k == "fn": return f"fn({', '.join(a[:-1])}) -> {a[-1]}" if t[-1] != ("()",) else f"fn({', '.join(a[:-1])})"
    if k == "dyn": return "dyn W"
    raise ValueError(k)


def params(p):
    if isinstance(p, str): return [p]
    out = ["#N"] if p[0] == "arrN" else []
    for x in p[1:]: out += [q for q in params(x) if q not in out]
    return out


def match(p, t, env):
    if isinstance(p, str):
        if t[0] in SIZED_ONLY and not p.endswith("?"): return False
        if p in env: return env[p] == t
        env[p] = t
        return True
    if p[0] == "arrN" and t[0] in ("arr2", "arr3"): return match(p[1], t[1], env)
    return p[0] == t[0] and len(p) == len(t) and all(match(a, b, env) for a, b in zip(p[1:], t[1:]))


# Could one type fit both? (Bounds are not looked at: rustc says no to what is left.)
def unify(a, b):
    if isinstance(a, str): return not (isinstance(b, tuple) and b[0] in SIZED_ONLY and not a.endswith("?"))
    if isinstance(b, str): return unify(b, a)
    arrays = ("arrN", "arr2", "arr3")
    if a[0] in arrays and b[0] in arrays: return (a[0] == b[0] or "arrN" in (a[0], b[0])) and unify(a[1], b[1])
    return a[0] == b[0] and len(a) == len(b) and all(unify(x, y) for x, y in zip(a[1:], b[1:]))


class Impls:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.n = 0

    def c(s, *a): return s.r.choice(a)

    # A type to have an impl for: constructors around leaves or a parameter.
    def pattern(s, d, names):
        r = s.r.random()
        if names and r < (.75 if d < 2 else .1): return names.pop(0)
        if d <= 0 or r > .93:
            k = s.r.choice(list(LEAF))
            return (k,)
        k = s.r.choice(WRAP + ["arrN", "[]", "str", "fn", "fn", "dyn", "&", "&", "Box"])
        if k in ("&[]", "&mut[]"): return (k[:-2], ("[]", s.pattern(d - 1, names)))
        if k == "2": return ("2", s.pattern(d - 1, names), s.pattern(d - 1, names))
        if k == "fn": return ("fn", *[(s.c("i32", "u8", "S"),) for _ in range(s.r.randrange(2))], (s.c("i32", "u8", "()", "S"),))
        if k == "str": return ("str",) if d < 2 or s.r.random() < .5 else ("&", ("str",))
        if k == "dyn": return (s.c("&", "Box", "Rc"), ("dyn",))
        inner = s.pattern(d - 1, names)
        if isinstance(inner, tuple) and inner[0] in SIZED_ONLY and k not in ("&", "&mut", "Box", "Rc"): inner = ("i32",)
        if isinstance(inner, str) and k in ("&", "&mut", "Box", "Rc") and s.r.random() < .3: inner = inner.rstrip("?") + "?"
        return (k, inner)

    def has(s, impls, t, depth=0):
        if t == ("dyn",): return impls is s.w
        if depth > 6: return False
        for p, _ in impls:
            env = {}
            if match(p, t, env) and all(s.has(impls, x, depth + 1) for x in env.values()): return True
        return False

    def make(s, count):
        out = []
        for k in s.r.sample(list(LEAF), s.r.randrange(4, 8)): out.append(((k,), len(out)))
        if s.r.random() < .7: out.append((("str",), len(out)))
        for _ in range(count):
            p = s.pattern(2, ["T", "U"])
            if isinstance(p, str) or any(unify(p, q) for q, _ in out): continue
            out.append((p, len(out)))
        return out

    # A type that values can be made of; `sized` or not
    def type(s, d):
        r = s.r.random()
        if d <= 0 or r < .15: return (s.r.choice(list(LEAF)),)
        if r < .6: # one that has an impl
            p = s.r.choice(s.w + s.a)[0]
            return s.fill(p, d)
        k = s.r.choice(WRAP + ["fn", "str", "dyn"])
        if k in ("&[]", "&mut[]"): return (k[:-2], ("[]", s.type(d - 1)))
        if k == "2": return ("2", s.type(d - 1), s.type(d - 1))
        if k == "fn": return ("fn", (s.c("i32", "u8", "S"),), (s.c("i32", "u8", "()"),))
        if k == "str": return ("&", ("str",))
        if k == "dyn": return (s.c("&", "Box", "Rc"), ("dyn",))
        t = s.type(d - 1)
        return (k, ("i32",)) if t[0] in SIZED_ONLY else (k, t)

    def fill(s, p, d):
        env = {}
        def go(p):
            if isinstance(p, str):
                if p not in env:
                    for _ in range(9):
                        t = s.type(d - 1)
                        if t[0] not in SIZED_ONLY and s.has(s.w, t): break
                    env[p] = t if t[0] not in SIZED_ONLY else ("i32",)
                return env[p]
            if p[0] == "arrN": return (s.c("arr2", "arr3"), go(p[1]))
            return (p[0], *[go(x) for x in p[1:]])
        t = go(p)
        return ("&", t) if t[0] in SIZED_ONLY else t

    # What is lent has a variable of its own.
    def ref(s, k, v):
        s.n += 1
        s.lets.append(f"let mut t{s.n} = {v};")
        return f"{k} t{s.n}"

    # An expression of that type. None if there is none
    def value(s, t):
        k = t[0]
        if k in LEAF: return s.r.choice(LEAF[k])
        if k in SIZED_ONLY: return None
        if k == "&" and t[1][0] == "str": return s.c('"s"', '"lit"')
        if k in ("&", "&mut") and t[1][0] == "[]":
            v = s.value(t[1][1])
            w = v and s.value(t[1][1])
            return v and s.ref(k, s.c(f"[{v}, {w}]", f"vec![{v}]")) + "[..]"
        if k in ("&", "&mut", "Box", "Rc") and t[1] == ("dyn",):
            for _ in range(9):
                u = s.type(1)
                if u[0] not in SIZED_ONLY and s.has(s.w, u) and s.owned(u) and s.value(u):
                    v = s.value(u)
                    return s.ref(k, v) if k[0] == "&" else f"{k}::new({v})"
            return None
        if k in ("&", "&mut", "Box", "Rc") and t[1][0] == "str": return None if k in ("&mut", "Box", "Rc") else '"s"'
        if k != "fn" and t[1][0] in SIZED_ONLY: return None
        if k == "fn":
            return f"f_{'_'.join(x[0].replace('()', 'u') for x in t[1:])} as {show(t)}"
        vs = [s.value(x) for x in t[1:]]
        if None in vs: return None
        v = vs[0]
        if k in ("&", "&mut"): return s.ref(k, v)
        if k in ("Box", "Rc", "Cell"): return f"{k}::new({v})"
        if k == "G": return f"G({v})"
        if k in GUARDS: return f"lk({GUARDS[k].format(v)}"
        if k == "Option": return s.c(f"Some({v})", f"Some({v})", "None")
        if k == "Vec": return s.c(f"vec![{v}]", f"vec![{v}, {s.value(t[1]) or v}]", "vec![]")
        if k in ("arr2", "arr3"): return "[" + ", ".join([v] + [s.value(t[1]) or v for _ in range(int(k[3]) - 1)]) + "]"
        if k == "1": return f"({v},)"
        return f"({vs[0]}, {vs[1]})"

    def owned(s, t): return t[0] not in ("&", "&mut") and all(s.owned(x) for x in t[1:])
    def copies(s, t): return t[0] in ("i32", "u8", "i64", "bool", "char", "()", "f64", "&", "fn", "E") or t[0] in ("arr2", "arr3", "Option", "1", "2") and all(s.copies(x) for x in t[1:])

    def generics(s, p, bound):
        ps = params(p)
        out = [f"{q.rstrip('?')}: {bound}{' + ?Sized' if q.endswith('?') else ''}" for q in ps if q != "#N"] + (["const N: usize"] if "#N" in ps else [])
        return f"<{', '.join(out)}>" if out else ""

    # What an impl's method says of the parts it can see.
    def parts(s, p, me, m):
        if isinstance(p, str): return f"{me}.{m}()"
        k = p[0]
        if (k in ("&", "&mut", "Box", "Rc") or k in GUARDS) and p[1:] and isinstance(p[1], str): return s.c(f"(**{me}).{m}()", f"(&**{me}).{m}()" if not p[1].endswith("?") or 1 else "")
        if k in ("arr2", "arr3", "arrN", "Vec", "[]") and isinstance(p[1], str): return s.c(f"{me}.iter().map(|x| x.{m}()).collect::<Vec<_>>().join(\"/\")", f"{me}.first().map_or(String::new(), |x| x.{m}())")
        if k == "Option" and isinstance(p[1], str): return s.c(f"{me}.as_ref().map_or(String::new(), |x| x.{m}())", f"match {me} {{ Some(x) => x.{m}(), None => \"none\".to_string() }}")
        if k in ("1", "G") and isinstance(p[1], str): return f"{me}.0.{m}()"
        if k == "2":
            on = [f"{me}.{i}.{m}()" for i in (0, 1) if isinstance(p[i + 1], str)]
            if on: return s.r.choice(on)
        return None

    def impl_w(s, p, n):
        w, d = s.parts(p, "self", "w"), s.parts(p, "self", "d")
        body = lambda x, tag: f'format!("{tag}{n}({{}})", {x})' if x else f'"{tag}{n}".to_string()'
        out = f"impl{s.generics(p, 'W')} W for {show(p).replace('?', '')} {{ fn w(&self) -> String {{ {body(w, 'w')} }}"
        if s.r.random() < .6: out += f" fn d(&self) -> String {{ {body(d, 'd')} }}"
        if s.r.random() < .5: out += f' fn m(&mut self) -> String {{ "m{n}".to_string() }}'
        if s.r.random() < .5 and p not in (("str",),) and p[0] != "[]": out += f' fn by(self) -> String where Self: Sized {{ format!("by{n} {{}}", self.w()) }}'
        # Methods of the Box or Rc that the type is in.
        if s.r.random() < .5: out += f' fn bx(self: Box<Self>) -> String {{ format!("bx{n} {{}}", self.{s.c("w", "d")}()) }}'
        if s.r.random() < .5: out += f' fn rx(self: Rc<Self>) -> String {{ format!("rx{n} {{}}", self.{s.c("w", "d")}()) }}'
        return out + " }"

    def impl_a(s, p, n):
        ps = [q.rstrip("?") for q in params(p) if q != "#N"]
        q = s.r.choice(ps) if ps else None
        out = s.c("i32", "String", "u8", "()") if not q else s.c(f"{q}::O", f"Option<{q}::O>", f"({q}::O, i32)", f"Vec<{q}::O>", "u8")
        dflt = f"{n} as {out}" if out in ("i32", "u8") else "Default::default()"
        return f"impl{s.generics(p, 'A')} A for {show(p).replace('?', '')} {{ type O = {out}; const K: usize = {n + 1}{f' + 10 * {q}::K' if q else ''}; fn o(&self) -> {out} {{ {dflt} }}{f' fn name() -> String {{ format!({chr(34)}a{n}<{{}}>{chr(34)}, {q}::name()) }}' if q else f' fn name() -> String {{ {chr(34)}a{n}{chr(34)}.to_string() }}' if s.r.random() < .8 else ''} }}"

    def tries(s, x, t):
        out = [f"{x}.x()" if False else f"(&{x}).w()"]
        w, a = s.has(s.w, t), s.has(s.a, t)
        ty = show(t)
        if s.reaches(t): out = [f"{x}.w()", f"(&{x}).w()", f"(&&{x}).w()", f"{x}.d()", f"[&{x}].iter().map(|e| e.w()).collect::<String>()"]
        else: out = []
        if w:
            out += [f"W::w(&{x})", f"<{ty} as W>::w(&{x})", f"g(&{x})", f"g(&{x})", f"dy(&{x})", f"dy(&{x} as &dyn W)", f"both(&{x})", f"Some(&{x}).map(W::w).unwrap()", f"Some(&{x}).map(<{ty}>::w).unwrap()", f"G(&{x}).0.d()", f"h(&&{x})" if s.has(s.w, ("&", t)) else f"g(&{x})", f"H(&{x}).go()", f"<{ty}>::d(&{x})"]
            if s.copies(t): out += [f"gv({x})", f"{x}.by()", f"W::by({x})", f"gv({x})", f"cl(|| {x})", f"(move || {x})().w()", f"{{ let mut c = {x}; mu(&mut c) }}"]
            if s.copies(t):
                out += [f"Box::new({x}).bx()", f"bg({x})", f"bt(Box::new({x}))", f"bd({x})", f"Rc::new({x}).rx()", f"rg({x})", f"rd({x})", f"{{ let mut c = {x}; dm(&mut c) }}"]
                out += [f"hw({x}, {x}, {x}, {x}, {x})", f"Box::pin({x}).w()", f"(*Box::pin({x})).w()", f"Pin::new(&{x}).w()", f"AssertUnwindSafe({x}).w()", f"My({x}).w()", f"(*My({x})).d()", f"RefCell::new({x}).borrow().w()", f"Rc::new({x}).w()"]
                if s.has(s.w, ("&mut", t)): out += [f"{{ let mut c = {x}; dm(&mut &mut c) }}", f"{{ let mut c = {x}; bg(&mut c) }}", f"{{ let mut c = {x}; bd(&mut c) }}", f"{{ let mut c = {x}; rd(&mut c) }}"]
                if s.has(s.w, ("Box", t)): out += [f"bg(Box::new({x}))", f"bd(Box::new({x}))", f"rd(Box::new({x}))", f"Box::new(Box::new({x})).bx()", f"{{ let mut c = Box::new({x}); dm(&mut c) }}"]
        if a:
            out += [f'format!("{{:?}}", {x}.o())', f'format!("{{:?}}", A::o(&{x}))', f"ga(&{x})", f"<{ty}>::name()", f"<{ty} as A>::name()", f"<{ty} as A>::K.to_string()", f"<{ty}>::K.to_string()", f"ks(&{x})", f"tn(<{ty} as A>::O::default())"]
        return s.r.sample(out, min(len(out), s.r.randrange(4, 9)))

    # Does the method call find anything?
    def reaches(s, t):
        while True:
            if s.has(s.w, t) or s.has(s.w, ("&", t)) or t[0] in ("arr2", "arr3") and s.has(s.w, ("[]", t[1])): return True
            if t[0] == "Vec": t = ("[]", t[1])
            elif t[0] == "String": t = ("str",)
            elif t[0] in ("&", "&mut", "Box", "Rc") or t[0] in GUARDS: t = t[1]
            else: return False

    def prog(s):
        s.w, s.a = [], []
        s.w = s.make(s.r.randrange(6, 16))
        s.a = [(p, n) for p, n in s.make(s.r.randrange(4, 12)) if p != ("dyn",) and "dyn" not in str(p)]
        fns = "".join(f"fn f_{a}_{r.replace('()', 'u')}({'x: ' + a if a else ''}) -> {r} {{ {v} }}\n" for a in ("i32", "u8", "S") for r, v in (("i32", "1"), ("u8", "2"), ("()", ""), ("S", "S(1)")))
        fns += "".join(f"fn f_{r.replace('()', 'u')}() -> {r} {{ {v} }}\n" for r, v in (("i32", "1"), ("u8", "2"), ("()", ""), ("S", "S(1)")))
        out = ["""#![allow(warnings)]
use std::{rc::Rc, cell::{Cell, RefCell}, fmt::Debug, mem::ManuallyDrop, ops::Deref, panic::AssertUnwindSafe, pin::Pin, cell::{Ref, RefMut}, sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard}};
#[derive(Debug, Clone, PartialEq, Default)] struct S(i32);
#[derive(Debug, Clone, Copy, PartialEq)] enum E { A, B(i32) }
struct G<T>(T);
trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } fn m(&mut self) -> String { format!("dm {}", self.w()) } fn by(self) -> String where Self: Sized { format!("dby {}", self.d()) } fn bx(self: Box<Self>) -> String { format!("dbx {}", self.w()) } fn rx(self: Rc<Self>) -> String { format!("drx {}", self.w()) } }
trait A { type O: Debug + Default; const K: usize; fn o(&self) -> Self::O; fn name() -> String { "dflt".to_string() } }
fn lk<'a, T: 'a>(x: T) -> &'a T { Box::leak(Box::new(x)) }
fn g<T: W + ?Sized>(x: &T) -> String { x.w() }
fn gv<T: W>(mut x: T) -> String { let a = x.m(); a + &x.by() }
fn mu<T: W + ?Sized>(x: &mut T) -> String { x.m() }
fn h<T: W + ?Sized>(x: &&T) -> String { x.w() + &(**x).d() }
fn dy(x: &dyn W) -> String { x.d() + &x.w() }
fn both<T: W>(x: &T) -> String { let y: &dyn W = x; format!("{} {}", y.w(), T::d(x)) }
fn dm(x: &mut dyn W) -> String { x.m() + &x.w() }
fn bg<T: W>(x: T) -> String { Box::new(x).bx() }
fn bt<T: W>(x: Box<T>) -> String { T::bx(x) }
fn bd<'a, T: W + 'a>(x: T) -> String { let b: Box<dyn W + 'a> = Box::new(x); b.bx() }
struct My<T>(T);
impl<T> Deref for My<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
fn hw<T: W>(a: T, b: T, c: T, d: T, e: T) -> String { let (r, p, q, z, u) = (My(a), Box::pin(b), RefCell::new(c), AssertUnwindSafe(d), ManuallyDrop::new(e)); format!("{} {} {} {} {} {} {}", r.w(), (*r).w(), p.w(), (*p).d(), q.borrow().w(), z.w(), u.d()) }
fn rg<T: W>(x: T) -> String { Rc::new(x).rx() }
fn rd<'a, T: W + 'a>(x: T) -> String { let b: Rc<dyn W + 'a> = Rc::new(x); b.w() + &b.rx() }
fn cl<T: W>(f: impl Fn() -> T) -> String { f().w() }
struct H<'a, T: W>(&'a T);
impl<'a, T: W> H<'a, T> { fn go(&self) -> String { self.0.w() + &(*self.0).d() } }
fn ga<T: A>(x: &T) -> String { format!("{:?} {} {}", x.o(), T::K, T::name()) }
fn ks<T: A>(_: &T) -> String { (T::K + 1).to_string() }
fn tn<T: Debug>(x: T) -> String { format!("{:?}", x) }
""", fns]
        if s.r.random() < .3: out.append('impl S { fn w(&self) -> String { "inherent".to_string() } }\n')
        out += [s.impl_w(p, n) + "\n" for p, n in s.w] + [s.impl_a(p, n) + "\n" for p, n in s.a]
        out.append("fn main() {\n")
        i = 0
        while i < 24:
            t = s.type(3)
            s.lets = []
            v = s.value(t)
            if not v or t[0] in SIZED_ONLY: continue
            i += 1
            out.append(f"  {{ {' '.join(s.lets)} let {s.c('', 'mut ')}x: {show(t)} = {v};\n")
            for e in s.tries("x", t): out.append(f'    println!("{i} {{}}", {e});\n')
            out.append("  }\n")
        return "".join(out) + "}\n"
