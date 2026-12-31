"""Traits with arguments: `impl Tr<A>` next to `impl Tr<B>`, associated types and constants, defaults, supertraits, operators between
different types, From and Into, `?` that converts errors, const generics.

A type is a tuple: ('i32',), ('W', T), ('M', 3). Every type can be made of a number and told back as one (`Mk`, `Num`), so whatever
an impl does shows in what is printed, together with the number of the impl.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{collections::BTreeMap, convert::{TryFrom, TryInto}, error::Error, fmt::{self, Debug, Display}, ops::*, rc::Rc, str::FromStr, iter::FromIterator};
trait Num { fn num(&self) -> i32; }
trait Mk: Sized { fn mk(n: i32) -> Self; const TAG: i32 = 1; fn tag(&self) -> i32 { Self::TAG } }
impl Num for i32 { fn num(&self) -> i32 { *self % 1000 } } impl Mk for i32 { fn mk(n: i32) -> i32 { n } }
impl Num for u8 { fn num(&self) -> i32 { *self as i32 } } impl Mk for u8 { fn mk(n: i32) -> u8 { (n & 127) as u8 } const TAG: i32 = 2; }
impl Num for i64 { fn num(&self) -> i32 { (*self % 1000) as i32 } } impl Mk for i64 { fn mk(n: i32) -> i64 { n as i64 * 2 } const TAG: i32 = 3; }
impl Num for f64 { fn num(&self) -> i32 { (*self * 2.0) as i32 % 1000 } } impl Mk for f64 { fn mk(n: i32) -> f64 { n as f64 / 2.0 } const TAG: i32 = 4; }
impl Num for bool { fn num(&self) -> i32 { *self as i32 } } impl Mk for bool { fn mk(n: i32) -> bool { n % 2 == 0 } }
impl Num for String { fn num(&self) -> i32 { self.bytes().map(|b| b as i32).sum::<i32>() % 1000 } } impl Mk for String { fn mk(n: i32) -> String { format!("s{n}") } const TAG: i32 = 5; }
impl Num for &str { fn num(&self) -> i32 { self.len() as i32 } }
#[derive(Debug, Clone, Copy, PartialEq, Default)] struct A(i32); #[derive(Debug, Clone, PartialEq, Default)] struct B { n: i32 } #[derive(Debug, Clone, Copy, PartialEq)] enum C { X, Y(i32) }
impl Num for A { fn num(&self) -> i32 { self.0 % 1000 } } impl Mk for A { fn mk(n: i32) -> A { A(n) } const TAG: i32 = 6; }
impl Num for B { fn num(&self) -> i32 { self.n % 1000 } } impl Mk for B { fn mk(n: i32) -> B { B { n } } const TAG: i32 = 7; fn tag(&self) -> i32 { Self::TAG + self.n % 2 } }
impl Num for C { fn num(&self) -> i32 { match self { C::X => 1, C::Y(n) => *n % 1000 } } } impl Mk for C { fn mk(n: i32) -> C { if n % 3 == 0 { C::X } else { C::Y(n) } } }
#[derive(Debug, Clone, Copy, PartialEq, Default)] struct W<T>(T); #[derive(Debug, Clone, PartialEq)] struct V2<T, U = i32> { a: T, b: U } #[derive(Debug, Clone, Copy, PartialEq)] struct M<const N: usize>([i32; N]);
impl<T: Num> Num for W<T> { fn num(&self) -> i32 { self.0.num() + 1 } } impl<T: Mk> Mk for W<T> { fn mk(n: i32) -> W<T> { W(T::mk(n + 1)) } const TAG: i32 = T::TAG * 10; }
impl<T: Num, U: Num> Num for V2<T, U> { fn num(&self) -> i32 { (self.a.num() + 2 * self.b.num()) % 1000 } } impl<T: Mk, U: Mk> Mk for V2<T, U> { fn mk(n: i32) -> Self { V2 { a: T::mk(n), b: U::mk(n + 2) } } const TAG: i32 = T::TAG * 7 + U::TAG; }
impl<const N: usize> Num for M<N> { fn num(&self) -> i32 { (self.0.iter().sum::<i32>() + N as i32) % 1000 } } impl<const N: usize> Mk for M<N> { fn mk(n: i32) -> Self { M([n; N]) } const TAG: i32 = N as i32 * 100; }
impl<T: Num> Num for Vec<T> { fn num(&self) -> i32 { self.iter().map(|x| x.num()).sum::<i32>() % 1000 } } impl<T: Mk> Mk for Vec<T> { fn mk(n: i32) -> Self { vec![T::mk(n), T::mk(n + 1)] } const TAG: i32 = T::TAG + 1000; }
impl<T: Num> Num for Option<T> { fn num(&self) -> i32 { self.as_ref().map_or(0, |x| x.num()) } } impl<T: Mk> Mk for Option<T> { fn mk(n: i32) -> Self { if n % 4 == 1 { None } else { Some(T::mk(n)) } } const TAG: i32 = T::TAG + 2000; }
impl<T: Num, U: Num> Num for (T, U) { fn num(&self) -> i32 { (self.0.num() * 2 + self.1.num()) % 1000 } } impl<T: Mk, U: Mk> Mk for (T, U) { fn mk(n: i32) -> Self { (T::mk(n), U::mk(n + 5)) } const TAG: i32 = T::TAG - U::TAG; }
impl<T: Num, const N: usize> Num for [T; N] { fn num(&self) -> i32 { (self.iter().map(|x| x.num()).sum::<i32>() + N as i32) % 1000 } } impl<T: Mk, const N: usize> Mk for [T; N] { fn mk(n: i32) -> Self { std::array::from_fn(|i| T::mk(n + i as i32)) } const TAG: i32 = T::TAG + N as i32 * 3; }
impl<T: Num + ?Sized> Num for &T { fn num(&self) -> i32 { (**self).num() } } impl<T: Num + ?Sized> Num for Box<T> { fn num(&self) -> i32 { (**self).num() } } impl<T: Mk> Mk for Box<T> { fn mk(n: i32) -> Self { Box::new(T::mk(n)) } }
fn id<T>(x: T) -> T { x }
fn into<T, U: From<T>>(x: T) -> U { x.into() }
fn into_all<T, U>(x: Vec<T>) -> Vec<U> where T: Into<U> { x.into_iter().map(Into::into).collect() }
fn sum_of<T, O>(a: T, b: T) -> O where T: Add<T, Output = O> { a + b }
fn tags<T: Mk>() -> i32 { T::TAG }
fn len_of<T, const N: usize>(_: &[T; N]) -> usize { N }
'''

LEAF = ["i32", "u8", "i64", "String", "A", "B", "C"]
OPS = {"Add": ("add", "+"), "Sub": ("sub", "-"), "Mul": ("mul", "*"), "Div": ("div", "/"), "Rem": ("rem", "%"), "BitAnd": ("bitand", "&"), "BitOr": ("bitor", "|"), "BitXor": ("bitxor", "^"), "Shl": ("shl", "<<"), "Shr": ("shr", ">>")}
LOCAL = {"A", "B", "C", "W", "V2", "M"}


def show(t):
    if isinstance(t, str): return t
    k = t[0]
    if k == "M": return f"M<{t[1]}>"
    if k == "tup": return f"({show(t[1])}, {show(t[2])})"
    if k == "arr": return f"[{show(t[1])}; {t[2]}]"
    if len(t) == 1: return k
    return f"{k}<{', '.join(show(x) for x in t[1:])}>"


def copies(t): return t[0] in ("i32", "u8", "i64", "bool", "f64", "A", "C", "M") or t[0] in ("W", "tup", "Option", "arr") and all(copies(x) for x in t[1:] if isinstance(x, tuple))
def params(t): return [] if isinstance(t, int) else [t] if isinstance(t, str) and len(t) == 1 else [] if isinstance(t, str) else [p for x in t[1:] for p in params(x)]
def put(t, env): return env.get(t, t) if isinstance(t, str) else t if isinstance(t, int) else (t[0],) + tuple(put(x, env) for x in t[1:])


# Could one type be both? A string of one letter is a type parameter.
def unify(a, b):
    if isinstance(a, int) or isinstance(b, int): return a == b or isinstance(a, str) or isinstance(b, str)
    if isinstance(a, str) or isinstance(b, str): return True
    return a[0] == b[0] and len(a) == len(b) and all(unify(x, y) for x, y in zip(a[1:], b[1:]))


class Generics:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = 0
        s.edition = s.c("2021", "2021", "2024", "2018")

    def c(s, *a): return s.r.choice(a)
    def num(s): s.k += 1; return s.k

    def ty(s, d=1, local=False):
        if local:
            k = s.c("A", "B", "C", "W", "V2", "M")
            return (k,) if k in "ABC" else ("M", s.c(1, 2, 3)) if k == "M" else ("W", s.ty(d - 1)) if k == "W" else ("V2", s.ty(d - 1), s.ty(0))
        k = s.r.randrange(14) if d > 0 else 0
        if k < 6: return (s.r.choice(LEAF),)
        return [("W", s.ty(d - 1)), ("V2", s.ty(d - 1), s.ty(0)), ("M", s.c(1, 2, 3)), ("Vec", s.ty(d - 1)), ("Option", s.ty(d - 1)), ("tup", s.ty(d - 1), s.ty(d - 1)), ("arr", s.ty(0), 2), ("W", s.ty(d - 1))][k - 6]

    # The type an impl is for or takes, perhaps with parameters.
    def pattern(s, local):
        k = s.r.randrange(10)
        if k < 6: return s.ty(1, local)
        if k == 6: return ("W", "T")
        if k == 7: return ("V2", "T", s.ty(0))
        if k == 8: return ("V2", "T", "U")
        return ("W", ("W", "T")) if local else s.c(("Vec", "T"), ("Option", "T"), ("tup", "T", ("i32",)), ("tup", "T", "U"))

    def head(s, *ts, bound="Num + Mk + Clone + Debug + PartialEq"):
        ps = [*{p: 0 for t in ts for p in params(t)}]
        return "<" + ", ".join(f"{p}: {bound}" for p in ps) + ">" if ps else ""

    # A trait `name<X>` with an impl for each of `s.impls[name]`: (self type, argument, output, number)
    def traits(s):
        s.impls, out = {}, []
        for i in range(s.c(1, 2, 2)):
            name = f"Tr{i}"
            style = s.c("assoc", "assoc", "plain", "gat") if i == 0 else s.c("assoc", "plain")
            default = s.c("", " = Self", " = i32")
            sup = s.c("", "", ": Num", ": Mk + Num")
            have = []
            for _ in range(s.r.randrange(3, 7)):
                a, x = s.pattern(s.r.random() < .6), s.pattern(False)
                x = put(x, {"T": s.c("T", "X"), "U": s.c("U", "X")})
                if s.r.random() < .2 and params(a): x = "T"
                if any(p == "X" for p in params(a)): continue
                if any(unify(a, b) and unify(x, y) for b, y, _, _ in have): continue
                o = s.c(s.ty(1), s.ty(0), a, x if not isinstance(x, str) else a)
                if style != "assoc": o = ("i32",) if style == "plain" else o
                have.append((a, x, o, s.num()))
            s.impls[name] = (style, have, default, sup)
            shown = {"assoc": "type Out: Debug + Num + Clone;", "plain": "", "gat": "type Out: Debug + Num + Clone;"}[style]
            ret = "i32" if style == "plain" else "Self::Out"
            where = " where X: Num + Clone, Self: Sized" if s.r.random() < .5 else " where X: Clone, Self: Sized"
            out.append(f"trait {name}<X{default}>{sup if default != ' = Self' or 1 else ''} {{ {shown} const K: i32 = 50; const NAME: &'static str; fn go(&self, x: X) -> {ret}; fn twice(&self, x: X) -> String{where} {{ let a = self.go(x.clone()); let b = self.go(x); format!(\"{{}}{{:?}}{{:?}}{{}}\", Self::NAME, a, b, Self::K) }} fn stat(x: &X) -> i32 where Self: Sized {{ Self::K + 1 }} }}\n")
            for a, x, o, n in have:
                k = s.c("", f"const K: i32 = {n};", f"const K: i32 = <{show(a)} as Mk>::TAG;")
                typ = f"type Out = {show(o)}; " if style != "plain" else ""
                body = f"(self.num() * 3 + x.num() + {n * 100}) % 9973"
                body = body if style == "plain" else f"<{show(o)}>::mk({body})"
                extra = s.c("", "", f" fn stat(x: &{show(x)}) -> i32 {{ {n} + x.num() }}", f" fn twice(&self, x: {show(x)}) -> String {{ format!(\"own{n}{{:?}}\", x) }}")
                out.append(f"impl{s.head(a, x)} {name}<{show(x)}> for {show(a)} {{ {typ}{k} const NAME: &'static str = \"i{n}\"; fn go(&self, x: {show(x)}) -> {'i32' if style == 'plain' else show(o)} {{ {body} }}{extra} }}\n")
            g = "T::Out" if style != "plain" else "i32"
            out.append(f"fn call_{name}<T: {name}<X>, X>(t: &T, x: X) -> {g} {{ t.go(x) }}\n")
            out.append(f"fn both_{name}<T, X: Clone + Num, Y: Clone + Num>(t: &T, x: X, y: Y) -> String where T: {name}<X> + {name}<Y> {{ format!(\"{{}}/{{}}/{{}}\", <T as {name}<X>>::twice(t, x), <T as {name}<Y>>::K, <T as {name}<Y>>::twice(t, y)) }}\n")
            # Traits above it, with and without arguments of their own.
            out.append(f"trait Up_{name}<X>: {name}<X> + Num {{ const UP: i32 = Self::K + 7; fn up(&self, x: X) -> String {{ format!(\"{{:?}}^{{}}^{{}}\", self.go(x), Self::NAME, self.num()) }} fn conv<R: Mk>(&self, x: X) -> R {{ R::mk(self.go(x).num() + Self::UP) }} }} impl<T: {name}<X> + Num, X> Up_{name}<X> for T {{}}\n")
            out.append(f"fn up_{name}<X, T: Up_{name}<X>>(t: T, x: X) -> String {{ t.up(x) }} fn each_{name}<T, X>(t: &[T], x: X) -> Vec<{g}> where T: {name}<X>, X: Clone {{ t.iter().map(|t| t.go(x.clone())).collect() }}\n")
            out.append(f"fn pick_{name}<T: {name}<X>, X, F: Fn(&T, X) -> {g}>(t: &T, x: X, f: F) -> {g} {{ f(t, x) }}\n")
            dyn = f"&dyn Go_{name}<X>"
            out.append(f"trait Go_{name}<X> {{ fn dgo(&self, x: X) -> String; fn dname(&self) -> &'static str; }} impl<T: {name}<X>, X> Go_{name}<X> for T {{ fn dgo(&self, x: X) -> String {{ format!(\"{{:?}}\", self.go(x)) }} fn dname(&self) -> &'static str {{ T::NAME }} }}\n")
            out.append(f"fn dyn_{name}<X>(t: {dyn}, x: X) -> String {{ t.dgo(x) + t.dname() }}\n")
        return out

    def operators(s):
        s.ops, out = [], []
        for _ in range(s.r.randrange(4, 9)):
            op = s.r.choice(list(OPS))
            left = s.r.random() < .75
            a, b = (s.pattern(True), s.pattern(False)) if left else (s.ty(0), s.ty(0, True))
            if s.r.random() < .3: b = a
            if a[0] not in LOCAL and b[0] not in LOCAL: continue
            if any(o == op and unify(a, x) and unify(b, y) for o, x, y, _, _, _ in s.ops): continue
            o = s.c(s.ty(1), a, a)
            n = s.num()
            refs = s.r.random() < .3
            s.ops.append((op, a, b, o, n, False))
            f, sym = OPS[op]
            dflt = "" if b == a and s.r.random() < .5 else f"<{show(b)}>"
            out.append(f"impl{s.head(a, b)} {op}{dflt} for {show(a)} {{ type Output = {show(o)}; fn {f}(self, o: {show(b)}) -> {show(o) if s.r.random() < .5 else 'Self::Output'} {{ <{show(o)}>::mk((self.num() * 2 + o.num() + {n * 100}) % 9973) }} }}\n")
            if refs and not params(a) and not params(b):
                s.ops.append((op, a, b, o, n, True))
                out.append(f"impl<'a> {op}<&'a {show(b)}> for &'a {show(a)} {{ type Output = {show(o)}; fn {f}(self, o: &'a {show(b)}) -> {show(o)} {{ <{show(o)}>::mk((self.num() * 5 + o.num() + {n * 100}) % 9973) }} }}\n")
        s.assigns = []
        for _ in range(s.r.randrange(1, 5)):
            op, a, b = s.r.choice(list(OPS)), s.pattern(True), s.pattern(False)
            if any(o == op and unify(a, x) and unify(b, y) for o, x, y in s.assigns) or a[0] == "C": continue
            s.assigns.append((op, a, b))
            f = OPS[op][0]
            out.append(f"impl{s.head(a, b)} {op}Assign<{show(b)}> for {show(a)} {{ fn {f}_assign(&mut self, o: {show(b)}) {{ *self = <{show(a)}>::mk((self.num() + o.num() * 3 + {s.num()}) % 997); }} }}\n")
        s.eqs = []
        for _ in range(s.r.randrange(0, 4)):
            a, b = s.ty(1, True), s.ty(1)
            if s.r.random() < .3: a, b = ("i32",), s.ty(0, True)
            if a == b or (a[0], b[0]) in (("W", "W"), ("V2", "V2")) or (a[0], b[0]) == ("M", "M") or any(unify(a, x) and unify(b, y) for x, y in s.eqs): continue
            s.eqs.append((a, b))
            out.append(f"impl PartialEq<{show(b)}> for {show(a)} {{ fn eq(&self, o: &{show(b)}) -> bool {{ (self.num() + o.num()) % {s.c(2, 3)} == 0 }} }}\n")
            if s.r.random() < .6: out.append(f"impl PartialOrd<{show(b)}> for {show(a)} {{ fn partial_cmp(&self, o: &{show(b)}) -> Option<std::cmp::Ordering> {{ if o.num() % 7 == 0 {{ None }} else {{ self.num().partial_cmp(&(o.num() + {s.num()})) }} }} }}\n")
        s.neg = []
        for op in ("Neg", "Not"):
            a = s.pattern(True)
            o = s.ty(1)
            s.neg.append((op, a, o))
            out.append(f"impl{s.head(a)} {op} for {show(a)} {{ type Output = {show(o)}; fn {op.lower()}(self) -> Self::Output {{ <{show(o)}>::mk(self.num() + {s.num() * 100}) }} }}\n")
        return out

    def froms(s):
        s.from_, s.gather, out = [], [], []
        for _ in range(s.r.randrange(3, 8)):
            a, b = s.pattern(True), s.pattern(False)
            if a == b or unify(a, b) or any(unify(a, x) and unify(b, y) for x, y in s.from_): continue
            if set(params(a)) - set(params(b)) and s.r.random() < .5: continue
            s.from_.append((a, b))
            if not params(a) and s.r.random() < .4: # collected and summed, too
                n = s.num()
                s.gather.append((a, b))
                out.append(f"impl{s.head(a, b)} FromIterator<{show(b)}> for {show(a)} {{ fn from_iter<I: IntoIterator<Item = {show(b)}>>(i: I) -> Self {{ <{show(a)}>::mk(i.into_iter().map(|x| x.num()).sum::<i32>() % 997 + {n * 1000}) }} }} impl{s.head(a, b)} std::iter::Sum<{show(b)}> for {show(a)} {{ fn sum<I: Iterator<Item = {show(b)}>>(i: I) -> Self {{ <{show(a)}>::mk(i.fold(0, |a, x| (a * 2 + x.num()) % 997) + {n}) }} }}\n")
            out.append(f"impl{s.head(a, b)} From<{show(b)}> for {show(a)} {{ fn from(x: {show(b)}) -> {s.c('Self', show(a))} {{ <{show(a)}>::mk((x.num() + {s.num() * 100}) % 9973) }} }}\n")
        s.tries = []
        for _ in range(s.r.randrange(1, 3)):
            a, b, e = s.ty(1, True), s.ty(1), s.c(("i32",), ("String",), ("A",), ("B",))
            if a == b or any(unify(a, x) and unify(b, y) for x, y in s.from_) or any(x == a and y == b for x, y, _ in s.tries): continue
            s.tries.append((a, b, e))
            out.append(f"impl TryFrom<{show(b)}> for {show(a)} {{ type Error = {show(e)}; fn try_from(x: {show(b)}) -> Result<Self, Self::Error> {{ if x.num() % 2 == 0 {{ Ok(<Self as Mk>::mk(x.num())) }} else {{ Err(<{show(e)}>::mk(x.num())) }} }} }}\n")
        # Errors, and what becomes of them at a `?`
        s.errs = s.r.sample([("i32",), ("String",), ("A",), ("B",), ("&'static str",), ("std::num::ParseIntError",), ("fmt::Error",)], 4)
        s.srcs = {}
        for name in ("Er1", "Er2"):
            srcs = s.srcs[name] = s.r.sample(s.errs, 3)
            out.append(f"#[derive(Debug)] enum {name} {{ {', '.join(f'F{i}({show(e)})' for i, e in enumerate(srcs))}, G(Box<Er1>), H }}\n")
            out.append(f"impl Display for {name} {{ fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{ write!(f, \"{name}<{{:?}}>\", self) }} }} impl Error for {name} {{}}\n")
            for i, e in enumerate(srcs): out.append(f"impl From<{show(e)}> for {name} {{ fn from(e: {show(e)}) -> Self {{ {name}::F{i}(e) }} }}\n")
        out.append("impl From<Er1> for Er2 { fn from(e: Er1) -> Self { Er2::G(Box::new(e)) } }\n")
        return out

    def value(s, t, d=2):
        if isinstance(t, str): t = s.ty(0)
        k = s.r.randrange(20)
        ways = []
        if d > 0:
            for op, a, b, o, n, ref in s.ops:
                env = s.fit(o, t)
                if env is None: continue
                env2 = {p: env.get(p) or s.ty(0) for p in params(a) + params(b)}
                a2, b2 = put(a, env2), put(b, env2)
                sym = OPS[op][1]
                if ref: ways += [lambda a2=a2, b2=b2, sym=sym: f"(&{s.value(a2, 0)} {sym} &{s.value(b2, 0)})"]
                else: ways += [lambda a2=a2, b2=b2, sym=sym, op=op: s.c(f"({s.value(a2, d - 1)} {sym} {s.value(b2, d - 1)})", f"{s.value(a2, d - 1)}.{OPS[op][0]}({s.value(b2, d - 1)})", f"{op}::{OPS[op][0]}({s.value(a2, d - 1)}, {s.value(b2, d - 1)})", f"<{show(a2)} as {op}<{show(b2)}>>::{OPS[op][0]}({s.value(a2, d - 1)}, {s.value(b2, d - 1)})")]
            for op, a, o in s.neg:
                if o == t:
                    a2 = put(a, {p: s.ty(0) for p in params(a)})
                    ways.append(lambda a2=a2, op=op: f"({'-' if op == 'Neg' else '!'}{s.value(a2, d - 1)})")
            for a, b in s.from_:
                env = s.fit(a, t)
                if env is None: continue
                b2 = put(b, {p: env.get(p) or s.ty(0) for p in params(b)})
                ways += [lambda b2=b2: s.c(f"<{show(t)}>::from({s.value(b2, d - 1)})", f"{{ let y: {show(t)} = {s.value(b2, d - 1)}.into(); y }}", f"into::<{show(b2)}, {show(t)}>({s.value(b2, d - 1)})", f"Into::<{show(t)}>::into({s.value(b2, d - 1)})", f"into_all::<_, {show(t)}>(vec![{s.value(b2, d - 1)}]).remove(0)", f"{{ let y: {show(t)} = into({s.value(b2, d - 1)}); y }}")] * 2
            for name, (style, have, default, _) in s.impls.items():
                for a, x, o, n in have:
                    if style == "plain" and t != ("i32",): continue
                    env = {} if style == "plain" else s.fit(o, t)
                    if env is None: continue
                    env2 = {p: env.get(p) or s.ty(0) for p in params(a) + params(x)}
                    a2, x2 = put(a, env2), put(x, env2)
                    ways.append(lambda a2=a2, x2=x2, name=name: s.ask(name, a2, x2, d - 1))
        if ways and k < 15: return s.r.choice(ways)()
        if k == 15 and d > 0: return f"id({s.value(t, d - 1)})"
        if k == 16 and d > 0: return f"(if {s.num()} % 2 == 0 {{ {s.value(t, d - 1)} }} else {{ {s.value(t, d - 1)} }})"
        if k == 17 and t == ("i32",) and d > 0:
            u = s.ty(1)
            return s.c(f"tags::<{show(u)}>()", f"<{show(u)}>::TAG", f"{s.value(u, 0)}.tag()", f"<{show(u)} as Mk>::TAG", f"{s.value(u, d - 1)}.num()", f"(len_of(&{s.value(('arr', s.ty(0), s.c(1, 2, 3)), 0)}) as i32)")
        if t[0] == "W" and d > 0 and k == 18: return f"W({s.value(t[1], d - 1)})"
        if t[0] == "Vec" and d > 0 and k == 18: return f"vec![{s.value(t[1], d - 1)}]"
        if t[0] == "tup" and d > 0 and k == 18: return f"({s.value(t[1], d - 1)}, {s.value(t[2], d - 1)})"
        if t[0] == "V2" and d > 0 and k == 18: return f"V2 {{ b: {s.value(t[2], 0)}, a: {s.value(t[1], d - 1)} }}"
        n = s.r.randrange(1, 60)
        return s.c(f"<{show(t)}>::mk({n})", f"<{show(t)} as Mk>::mk({n})", f"<{show(t)}>::mk({n})", {"i32": f"{n}i32", "u8": f"{n}u8", "i64": f"{n}i64", "String": f'String::from("t{n}")', "A": f"A({n})", "B": f"B {{ n: {n} }}", "C": f"C::Y({n})"}.get(t[0], f"<{show(t)}>::mk({n})"))

    def fit(s, p, t):
        env = {}
        def go(p, t):
            if isinstance(p, int) or isinstance(t, int): return p == t
            if isinstance(p, str):
                if p in env: return env[p] == t
                env[p] = t
                return True
            return p[0] == t[0] and len(p) == len(t) and all(go(x, y) for x, y in zip(p[1:], t[1:]))
        return env if go(p, t) else None

    # One of the ways to call `go` of a trait.
    def ask(s, name, a, x, d):
        va, vx = s.value(a, d), s.value(x, d)
        return s.c(f"{va}.go({vx})", f"<{show(a)} as {name}<{show(x)}>>::go(&{va}, {vx})", f"{name}::go(&{va}, {vx})", f"call_{name}(&{va}, {vx})", f"{name}::<{show(x)}>::go(&{va}, {vx})", f"call_{name}::<{show(a)}, {show(x)}>(&{va}, {vx})", f"{{ let r = &{va}; r.go({vx}) }}")

    def one(s):
        name = s.r.choice(list(s.impls))
        style, have, default, sup = s.impls[name]
        if not have: return ""
        a, x, o, n = s.r.choice(have)
        env = {p: s.ty(0) for p in params(a) + params(x)}
        return name, put(a, env), put(x, env), a

    def st(s):
        k = s.r.randrange(18)
        if k == 17 and s.gather:
            a, b = s.r.choice(s.gather)
            b = put(b, {p: s.ty(0) for p in params(b)})
            l = f"vec![{s.value(b, 1)}, {s.value(b, 1)}].into_iter()"
            return s.c(f'println!("{{:?}}", {l}.collect::<{show(a)}>());', f'let c: {show(a)} = {l}.sum(); println!("{{:?}}", c);', f'println!("{{:?}}", {l}.map(|x| x).filter(|x| x.num() > 5).collect::<{show(a)}>());', f'println!("{{:?}}", <{show(a)}>::from_iter({l}));', f'println!("{{:?}}", {l}.map(Some).collect::<Option<{show(a)}>>());', f'println!("{{:?}}", {l}.sum::<{show(a)}>());', f'println!("{{:?}}", {l}.map(Ok::<_, i32>).collect::<Result<{show(a)}, i32>>());')
        if k < 5: return f'println!("{{:?}}", {s.value(s.ty(s.c(1, 1, 2)), 3)});'
        if k < 10:
            got = s.one()
            if not got: return ""
            name, a, x, pat = got
            va, vx, T, X = s.value(a, 1), s.value(x, 1), show(a), show(x)
            other = [put(y, {p: s.ty(0) for p in params(y)}) for b, y, _, _ in s.impls[name][1] if s.fit(b, a) == {}]
            ways = [f'println!("{{}}", {va}.twice({vx}));', f'println!("{{}} {{}}", <{T} as {name}<{X}>>::K, <{T} as {name}<{X}>>::NAME);', f'println!("{{}}", dyn_{name}(&{va}, {vx}));', f'println!("{{}}", <{T} as {name}<{X}>>::stat(&{vx}));',
                    f'println!("{{}}", dyn_{name}::<{X}>(&{va}, {vx}));', f'println!("{{:?}}", {s.ask(name, a, x, 1)});', f'let b: Box<dyn Go_{name}<{X}>> = Box::new({va}); println!("{{}}{{}}", b.dgo({vx}), b.dname());', f'println!("{{}}", {name}::twice(&{va}, {vx}));',
                    f'println!("{{:?}}", [{vx}].into_iter().map(|x| {va}.go(x)).collect::<Vec<_>>());', f'println!("{{}}", <{T}>::stat(&{vx}));']
            U = show(s.ty(1))
            ways += [f'println!("{{}}", {va}.up({vx}));', f'println!("{{}} {{}}", up_{name}({va}, {vx}), <{T} as Up_{name}<{X}>>::UP);', f'println!("{{:?}}", {va}.conv::<{U}>({vx}));', f'let r: {U} = {va}.conv({vx}); println!("{{r:?}}");', f'println!("{{:?}}", each_{name}(&[{va}, {va}], {vx}));',
                     f'println!("{{:?}}", pick_{name}(&{va}, {vx}, |t, x| t.go(x)));', f'println!("{{:?}}", pick_{name}(&{va}, {vx}, {name}::go));', f'println!("{{:?}}", pick_{name}(&{va}, {vx}, <{T}>::go));', f'let f = <{T} as {name}<{X}>>::go; println!("{{:?}}", f(&{va}, {vx}));',
                     f'println!("{{:?}}", vec![{vx}].into_iter().map(|x| {name}::go(&{va}, x)).map(|r| r.num()).sum::<i32>());']
            if other:
                y = s.r.choice(other)
                ways += [f'println!("{{}}", both_{name}(&{va}, {vx}, {s.value(y, 1)}));'] * 5
            return s.r.choice(ways)
        if k == 10 and s.assigns:
            op, a, b = s.r.choice(s.assigns)
            env = {p: s.ty(0) for p in params(a) + params(b)}
            a, b = put(a, env), put(b, env)
            return f'let mut m: {show(a)} = {s.value(a, 1)}; m {OPS[op][1]}= {s.value(b, 1)}; println!("{{:?}}", m);' + s.c("", f" {OPS[op][0].capitalize()}Assign::{OPS[op][0]}_assign(&mut m, {s.value(b, 1)}); println!(\"{{:?}}\", m);") .replace(OPS[op][0].capitalize() + "Assign", op + "Assign")
        if k == 11 and s.eqs:
            a, b = s.r.choice(s.eqs)
            return f'println!("{{}}", {s.value(a, 1)} {s.c("==", "!=", "<", ">=")} {s.value(b, 1)});'
        if k == 12 and s.tries:
            a, b, e = s.r.choice(s.tries)
            return s.c(f'println!("{{:?}}", <{show(a)}>::try_from({s.value(b, 1)}));', f'let r: Result<{show(a)}, _> = {s.value(b, 1)}.try_into(); println!("{{:?}}", r);', f'let r: Result<{show(a)}, {show(e)}> = TryInto::try_into({s.value(b, 1)}); println!("{{:?}}", r.map_err(|e| e.num()));')
        if k in (13, 14):
            to = s.c("Er1", "Er2", "Er2", "Box<dyn Error>")
            fails = {"i32": "Err(5)", "String": 'Err(String::from("se"))', "A": "Err(A(3))", "B": "Err(B { n: 4 })", "&'static str": 'Err("lit")', "std::num::ParseIntError": '"q".parse::<i32>()', "fmt::Error": "Err(fmt::Error)"}
            lines = []
            for e in s.r.sample(s.srcs.get(to) or [e for e in s.errs if show(e)[0] in "&fSs"] or s.errs, min(2, len(s.srcs.get(to) or "11"), len(s.srcs.get(to) or [e for e in s.errs if show(e)[0] in "&fSs"] or s.errs))):
                t = show(e)
                good = s.r.random() < .5
                if "Parse" in t: lines.append(f'let a = {s.c(chr(34) + "7" + chr(34), chr(34) + "x7" + chr(34))}.parse::<i32>()?; print!("{{a}} ");')
                else: lines.append(f'let a = {"Ok::<i32, " + t + ">(3)" if good else fails[t].replace("Err(", f"Err::<i32, {t}>(", 1)}?; print!("{{a}} ");')
            if to == "Er2" and s.r.random() < .5: lines.append(f"let b = Err::<i32, Er1>(Er1::H)?;")
            tail = s.c("Ok(1)", f"Ok(\"{s.c('8', 'z')}\".parse::<i32>()?)", f"Err({fails[show(s.r.choice(s.srcs.get(to) or s.errs))].replace('Err(', '', 1)[:-1]}.into())" if s.r.random() < .8 else "Ok(2)")
            if "parse" in tail and tail.startswith("Err("): tail = "Ok(3)"
            how = s.c("{:?}", "{:?}")
            return f'fn q() -> Result<i32, {to}> {{ {" ".join(lines)} {tail} }} match q() {{ Ok(n) => println!("ok {{n}}"), Err(e) => println!("{{e}} {{e:?}}") }}'
        if k == 15:
            n = s.c(1, 2, 3)
            return s.c(f'let m: M<{n}> = Mk::mk({s.num()}); println!("{{:?}} {{}}", m, m.num());', f'println!("{{:?}}", <[W<i32>; {n}]>::mk(4));', f'fn z<const N: usize>(a: [i32; N]) -> M<N> {{ M(a.map(|x| x + N as i32)) }} println!("{{:?}}", z([5; {n}]));',
                       f'struct Q<T = i32, const N: usize = 2>([T; N]); impl<T: Mk + Debug, const N: usize> Q<T, N> {{ const Z: usize = N * 2; fn new() -> Self {{ Q(<[T; N]>::mk(N as i32)) }} fn d(&self) -> String {{ format!("{{:?}}{{}}", self.0, Self::Z) }} }} println!("{{}} {{}}", <Q>::new().d(), Q::<{show(s.ty(0))}, {n}>::new().d());')
        t = s.ty(1)
        return s.c(f'let v: Vec<{show(t)}> = (0..3).map(Mk::mk).collect(); println!("{{:?}} {{}}", v, v.num());', f'println!("{{:?}}", <{show(t)} as Mk>::mk(9).tag());', f'fn d<T: Default + Debug>() -> T {{ T::default() }} println!("{{:?}} {{:?}}", d::<W<{s.c("A", "B", "i32", "W<A>")}>>(), <(A, B)>::default());', f'println!("{{:?}}", sum_of::<_, i32>(2, 3));',
                   f'println!("{{}}", {{ fn g<T: Mk + Num>(n: i32) -> i32 {{ T::mk(n).num() + T::TAG }} g::<{show(t)}>(6) + g::<{show(s.ty(1))}>(7) }});')

    def prog(s):
        out = [f"// edition: {s.edition}\n", HEAD] + s.traits() + s.operators() + s.froms()
        n = 24
        for i in range(n): out.append(f"fn f{i}() {{ {' '.join(s.st() for _ in range(s.r.randrange(1, 4)))} }}\n")
        out.append("fn main() {\n" + "".join(f'  print!("f{i}: "); f{i}(); println!();\n' for i in range(n)) + "}\n")
        return "".join(out)


# --- Whose method it is

"""In a generic function a method, a field or an operator is what the bounds say, whatever else the real type has by that name: a method of its
own, one of std's, another trait's. Here all of them have the same few names, every type has every trait, and each method tells who it is.
"""
# Names, and what is given to them. Most of them std has, too, on some of the types.
NAMES = {"len": "", "name": "", "first": "", "count": "", "is_empty": "", "abs": "", "next": "", "iter": "", "last": "", "sum": "", "who": "", "clone": "", "to_string": "", "as_ref": "", "borrow": "", "unwrap": "", "chars": "",
         "floor": "", "to_vec": "", "as_str": "", "get": "0", "pow": "2", "max": "3", "min": "3", "push": "1", "nth": "0", "take": "1", "swap": "0", "eq": "4", "cmp": "4", "add": "5", "index": "0", "map": "1", "deref": "", "rev": "", "sort": "", "signum": "",
         "neg": "", "not": "", "bitand": "5", "shl": "5", "to_owned": "", "into": "", "type_id": "", "ne": "4", "partial_cmp": "4", "hash": ""}
ARGS = {"0": "usize", "1": "u8", "2": "u32", "3": "i32", "4": "&i32", "5": "i32"}
# Types, how one is made, and which of std's traits it has besides Clone and Debug.
REAL = {"A": ("mka({n})", "copy ord disp def add"), "B": ("mkb({n})", "ord disp def add"), "C<i32>": ("C({n})", "ord def"), "C<A>": ("C(mka({n}))", "ord def"), "E": ("E::Y({n})", "ord def"), "i32": ("{n}i32", "copy ord disp def add"), "u8": ("{n}u8", "copy ord disp def add"),
        "f64": ("{n}.5f64", "copy disp def add"), "String": ('String::from("s{n}")', "ord disp def"), "&'static str": ('"t{n}"', "copy ord disp def"), "Vec<u8>": ("vec![{n}u8, 2]", "ord def"), "Vec<A>": ("vec![mka({n})]", "ord def"), "Option<i32>": ("Some({n}i32)", "copy ord def"), "[u8; 3]": ("[{n}u8, 1, 2]", "copy ord def"),
        "std::ops::Range<i32>": ("(0..{n}i32)", "def"), "Box<A>": ("Box::new(mka({n}))", "ord disp def"), "Rc<A>": ("Rc::new(mka({n}))", "ord disp def"), "(A, i32)": ("(mka({n}), 1)", "copy ord def"), "char": ("'c'", "copy ord disp def"), "bool": ("true", "copy ord disp def"), "P<A>": ("P(mka({n}))", ""), "P<B>": ("P(mkb({n}))", ""), "L": ("L(vec![mka({n}), mka(1)], 3)", ""), "&'static A": ("&SA", "copy ord disp")}
STDS = {"copy": "Copy", "ord": "Ord", "disp": "Display", "def": "Default", "add": "Add<Output = {T}>"}
WHOSE = '''#![allow(warnings)]
use std::{borrow::*, collections::BTreeMap, fmt::{self, Debug, Display}, iter::*, ops::*, rc::Rc, cell::{Cell, RefCell}};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] struct A { len: i32, name: i32, first: u8 } #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)] struct B { len: String, count: Vec<i32> }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)] struct C<T>(T); #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)] enum E { #[default] X, Y(i32) }
#[derive(Debug, Clone)] struct P<T> { len: u8, to: T } #[allow(non_snake_case)] fn P<T>(to: T) -> P<T> { P { len: 77, to } } #[derive(Debug, Clone)] struct L(Vec<A>, u8);
static SA: A = A { len: 8, name: 9, first: 10 };
fn mka(n: i32) -> A { A { len: n, name: n + 1, first: 7 } } fn mkb(n: i32) -> B { B { len: format!("b{n}"), count: vec![n] } }
impl Display for A { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "shown A{}", self.len) } } impl Display for B { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "shown B{}", self.len) } }
impl Default for A { fn default() -> A { mka(50) } } impl Default for B { fn default() -> B { mkb(60) } } impl Add for A { type Output = A; fn add(self, o: A) -> A { mka(self.len + o.len) } } impl Add for B { type Output = B; fn add(self, o: B) -> B { mkb(o.count[0] + 1) } }
impl<T> Deref for P<T> { type Target = T; fn deref(&self) -> &T { &self.to } } impl<T> DerefMut for P<T> { fn deref_mut(&mut self) -> &mut T { &mut self.to } } impl<T> AsRef<T> for P<T> { fn as_ref(&self) -> &T { &self.to } } impl<T> Borrow<T> for P<T> { fn borrow(&self) -> &T { &self.to } }
impl Deref for L { type Target = Vec<A>; fn deref(&self) -> &Vec<A> { &self.0 } } impl Iterator for L { type Item = A; fn next(&mut self) -> Option<A> { if self.1 == 0 { None } else { self.1 -= 1; Some(mka(self.1 as i32)) } } fn size_hint(&self) -> (usize, Option<usize>) { (self.1 as usize, Some(self.1 as usize)) } } impl ExactSizeIterator for L {}
impl<T> Index<usize> for P<T> { type Output = T; fn index(&self, _: usize) -> &T { &self.to } } impl<T> IntoIterator for P<T> { type Item = T; type IntoIter = std::iter::Once<T>; fn into_iter(self) -> std::iter::Once<T> { once(self.to) } }
fn id<T>(x: T) -> T { x } fn same<T>(x: &T) -> &T { x } #[derive(Clone)] struct W<T> { t: T, len: u8 }
'''


class Whose:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.edition = s.c("2021", "2021", "2024", "2018")

    def c(s, *a): return s.r.choice(a)
    def some(s, l, lo, hi): return s.r.sample(l, min(len(l), s.r.randrange(lo, hi + 1)))
    def make(s, t): return REAL[t][0].format(n=s.r.randrange(1, 9))

    def method(s, name, takes, who, sized=False):
        arg = f", _: {ARGS[NAMES[name]]}" if NAMES[name] else ""
        bound = " where Self: Sized" if sized and takes in ("self", "mut self") else ""
        return f"fn {name}({takes}{arg}) -> String{bound}" + (f' {{ "{who}".to_string() }}' if who else ";")

    # Traits Q0.. with an impl for every type, S0.. above two of them, H with an associated type; and what the types have by themselves.
    def head(s):
        out = [WHOSE]
        s.names = s.some(list(NAMES), 9, 13)
        s.q = {}
        for i in range(4):
            own = {n: s.c("&self", "&self", "&self", "&mut self", "self") for n in s.some(s.names, 2, 5)}
            given = {n for n in own if s.r.random() < .2}
            s.q[f"Q{i}"] = [(f"Q{i}", n, r) for n, r in own.items()]
            out.append(f"trait Q{i} {{ {' '.join(s.method(n, r, n in given and f'Q{i}.{n} default', True) for n, r in own.items())} }}\n")
            for t in REAL:
                out.append(f"impl Q{i} for {t} {{ {' '.join(s.method(n, r, f'Q{i}.{n} {t}', True) for n, r in own.items() if n not in given or s.r.random() < .5)} }} ")
            out.append("\n")
        for i in range(3):
            up = s.r.sample(["Q0", "Q1", "Q2", "Q3"], 2)
            own = {n: "&self" for n in s.some(s.names, 1, 2)}
            s.q[f"S{i}"] = s.q[up[0]] + s.q[up[1]] + [(f"S{i}", n, r) for n, r in own.items()]
            asks = " ".join(f'/**/fn asks{k}(&self) -> String {{ format!("{{:?}}", self.{n}({NAMES[n]})) }}/**/' for k, n in enumerate(s.some([n for _, n, r in s.q[f"S{i}"] if r == "&self"], 1, 2)))
            out.append(f"trait S{i}: {up[0]} + {up[1]} {{ {' '.join(s.method(n, r, None) for n, r in own.items())} {asks} }}\n")
            for t in REAL: out.append(f"impl S{i} for {t} {{ {' '.join(s.method(n, r, f'S{i}.{n} {t}') for n, r in own.items())} }} ")
            out.append("\n")
        s.hx = s.bound(1)
        out.append(f"trait H {{ type X: {s.hx} + Clone; fn x(&self) -> Self::X; fn xr(&self) -> &Self::X; }} impl<T: {s.hx} + Clone> H for W<T> {{ type X = T; fn x(&self) -> T {{ self.t.clone() }} fn xr(&self) -> &T {{ &self.t }} }}\n")
        for t in ("A", "B", "E", "L"):
            out.append(f"impl {t} {{ {' '.join(s.method(n, s.c('&self', '&self', '&mut self', 'self'), f'OWN {t}.{n}') for n in s.some(s.names, 3, 8))} }}\n")
        for t in ("C", "P", "W"):
            out.append(f"impl<T> {t}<T> {{ {' '.join(s.method(n, s.c('&self', '&self', '&mut self', 'self'), f'OWN {t}.{n}') for n in s.some(s.names, 2, 5))} }}\n")
        if s.r.random() < .5:
            q = s.c("Q0", "Q1")
            out.append(f"impl dyn {q} {{ {' '.join(s.method(n, '&self', f'OWN dyn {q}.{n}') for n in s.some(s.names, 1, 3))} }}\n")
        return out

    def bound(s, n=2): return " + ".join(s.r.sample(list(s.q), s.r.randrange(1, n + 1)))
    def has(s, bound): return [(q, n, r) for b in bound.split(" + ") if b in s.q for q, n, r in s.q[b]]

    # Another way to get at what `e` is, a place of type T.
    def way(s, e, T, clones=True):
        if not clones: return s.c(e, e, f"(&{e})", f"(*same(&{e}))", f"same(&{e})", f"[&{e}][0]", f"Some(&{e}).unwrap()", f"(|| &{e})()", f"(&&{e})", f"(&mut {e})")
        v = f"{e}.clone()"
        return s.c(e, e, e, f"(&{e})", f"(&mut {e})", f"same(&{e})", f"(*same(&{e}))", v, v, f"id({v})", f"Some({v}).unwrap()", f"vec![{v}][0]", f"[{v}, {v}][1]", f"Box::new({v})", f"Rc::new({v})", f"(1, {v}).1", f"W {{ t: {v}, len: 1 }}.t", f"C({v}).0", f"P({v}).to", f"(*P({v}))", f"P({v})",
                   f"(|| {v})()", f"(|x: {T}| x)({v})", f"(|x: &{T}| x.clone())(&{e})", f"{{ let y = {v}; y }}", f"{{ let y: &{T} = &{e}; y }}", f"(match Some({v}) {{ Some(y) => y, None => loop {{}} }})", f"(if true {{ {v} }} else {{ {v} }})", f"std::mem::replace(&mut {e}, {v})", f"RefCell::new({v}).borrow()", f"RefCell::new({v}).into_inner()",
                   f"vec![{v}].into_iter().next().unwrap()", f"[{v}].iter().last().unwrap()", f"vec![{v}].pop().unwrap()", f"vec![{v}].first().unwrap()", f"BTreeMap::from([(1, {v})])[&1]", f"Ok::<{T}, i32>({v}).unwrap()", f"Some({v}).iter().next().unwrap()", f"std::iter::repeat({v}).next().unwrap()", f"Some({v}).unwrap_or({v})", f"[{v}, {v}].iter().rev().cloned().next().unwrap()", f"Some(&{e}).cloned().unwrap()", f"Cow::Borrowed(&{e})", f"Clone::clone(&{e})")

    # (dev/fuzz takes out what is between two `/**/` if rustc says no to it.)
    def ask(s, *a): return f"/**/{s.ask_(*a)}/**/"

    # Statements that ask the place `e`, a T that is all that `bound` says.
    def ask_(s, e, bound, T="T", clones=True):
        has = s.has(bound)
        if not has: return ""
        q, n, r = s.r.choice(has)
        arg = NAMES[n]
        x = s.way(e, T, clones)
        if s.r.random() < .15: x = s.way("{ let mut z = " + x + "; z }", T, clones)
        lend = {"&self": "&", "&mut self": "&mut ", "self": ""}[r]
        full = f"{lend}{x}" + (f", {arg}" if arg else "")
        call = f"{x}.{n}({arg})"
        k = s.r.randrange(16)
        if T == "_" and k in (0, 2, 6): k = 1
        if k == 0: call = f"{T}::{n}({full})" if T.isalpha() else f"<{T}>::{n}({full})"
        if k == 1: call = f"{q}::{n}({full})"
        if k == 2: call = f"<{T} as {q}>::{n}({full})"
        if k == 3: call = f"(|| {call})()"
        if k == 4: call = f"[&{e}].iter().map(|y| y.{n}({arg})).collect::<Vec<_>>()"
        if k == 5: call = f"Some({x}).map(|mut y| y.{n}({arg}))"
        if k == 6 and not arg: call = f"Some({lend}{e}).map({T if T.isalpha() else "<" + T + ">"}::{n})"
        if k == 7: call = f"{{ fn inner<U: {q}>(mut u: U) -> String {{ format!(\"{{:?}}\", u.{n}({arg})) }} inner({x}) }}"
        if k == 8: call = f"(&{e} as &dyn {q}).{n}({arg})"
        if k == 9: return f'for mut y in [{x}] {{ println!("{{:?}}", y.{n}({arg})); }}'
        if k == 10: return f'if let Some(mut y) = Some({x}) {{ println!("{{:?}}", y.{n}({arg})); }}'
        if k == 11: return f'{{ let mut y = {x}; println!("{{:?}}", y.{n}({arg})); }}'
        return f'println!("{{:?}}", {call});'

    def asks(s, e, bound, T="T", clones=True, n=2): return " ".join(s.ask(e, bound, T, clones) for _ in range(s.r.randrange(1, n + 1)))

    def one(s):
        b, b2 = s.bound(), s.bound()
        k = s.r.randrange(27)
        clones = s.r.random() < .75
        cl = " + Clone" if clones else ""
        ts = s.r.sample(list(REAL), 3)
        each = lambda call: " ".join(call.replace("@", s.make(t)).replace("#", t) for t in ts)
        if k < 3: # a T, as such or in something
            form, e = s.c(("T", "t"), ("T", "t"), ("&T", "t"), ("&mut T", "t"), ("Box<T>", "t"), ("Rc<T>", "t"), ("(T, i32)", "t.0"), ("[T; 2]", "t[1]"), ("Vec<T>", "t[0]"), ("Option<T>", "t.as_mut().unwrap()"), ("W<T>", "t.t"), ("P<T>", "t"), ("&&T", "t"), ("Box<&T>", "t"), ("&[T]", "t[0]"), ("P<&T>", "t"))
            val = {"T": "@", "&T": "&@", "&mut T": "&mut @", "Box<T>": "Box::new(@)", "Rc<T>": "Rc::new(@)", "(T, i32)": "(@, 1)", "[T; 2]": "[@, @]", "Vec<T>": "vec![@]", "Option<T>": "Some(@)", "W<T>": "W { t: @, len: 2 }", "P<T>": "P(@)", "&&T": "&&@", "Box<&T>": "Box::new(&@)", "&[T]": "&[@, @]", "P<&T>": "P(&@)"}[form]
            sig = s.c(f"<T: {b}{cl}>(mut t: {form})", f"<T>(mut t: {form}) where T: {b}{cl}", f"<T: {b.split(' + ')[0]}>(mut t: {form}) where T: {' + '.join(b.split(' + ')[1:] + ['Sized'])}{cl}")
            return f"fn g{sig} {{ {s.asks(e, b, 'T', clones, 3)} }} " + each(f"g({val});")
        if k == 3: return f"fn g(mut t: impl {b}{cl}) {{ {' '.join(s.ask('t', b, '_', clones) for _ in range(2))} }} " + each("g(@);")
        if k in (4, 5): # an `impl Q0` that comes back
            o, val, e = s.c(("impl {}", "@", "g()"), ("impl {}", "@", "g()"), ("Option<impl {}>", "Some(@)", "g().unwrap()"), ("(i32, impl {})", "(1, @)", "g().1"), ("Box<impl {}>", "Box::new(@)", "g()"), ("Vec<impl {}>", "vec![@]", "g()[0]"), ("impl Deref<Target = impl {}>", "P(@)", "g()"), ("impl Deref<Target = impl {}>", "Box::new(@)", "g()"), ("impl Iterator<Item = impl {}>", "vec![@].into_iter()", "g().next().unwrap()"), ("impl Fn() -> W<i32>", "|| W { t: 1, len: 1 }", "g()().t"))
            loc = s.c("", "let mut t = g();")
            val = val.replace("@", s.make(ts[0]))
            return f"fn g() -> {o.format(b + cl)} {{ {val} }} {loc} {' '.join(s.ask(e.replace('g()', 't', 1) if loc else e, b, '_', clones) for _ in range(2))}"
        if k in (6, 7): # what an associated type is
            sig, bb = s.c(("<T: H>(mut t: T)", s.hx), (f"<T: H>(mut t: T) where T::X: {b2}", s.hx + " + " + b2), (f"<U: {b2} + Clone, T: H<X = U>>(mut t: T)", b2), (f"(mut t: impl H<X = impl {b2}>)", b2), (f"<T>(mut t: &T) where T: H<X: {b2}>", s.hx + " + " + b2), ("<T: H + Clone>(mut t: T)", s.hx))
            e = s.c("t.x()", "t.xr()", "t.x()", "(*t.xr())", "H::x(&t)")
            return f"fn g{sig} {{ {s.asks(e, bb, 'T::X' if 'T: H' in sig else '_', True)} }} " + each(f"g({'&' if '&T' in sig else ''}W {{ t: @, len: 3 }});")
        if k in (8, 9, 10): # Deref, AsRef, Borrow, Index, Into
            tr = s.c("Deref", "Deref", "Deref", "DerefMut", "AsRef", "Borrow", "Index", "IntoIterator", "IntoIterator", "Iterator", "Into", "Fn")
            also = s.c("", "", " + " + b2)
            if tr in ("Deref", "DerefMut"):
                sig = s.c(f"<U: {b}{cl}, T: {tr}<Target = U>{also}>(mut t: T)", f"<T: {tr}{also}>(mut t: T) where T::Target: {b}{cl} + Sized", f"(mut t: impl {tr}<Target = impl {b}{cl}>)", f"<T>(mut t: T) where T: {tr}<Target: {b}{cl} + Sized>{also}")
                val = s.c("P(@)", "Box::new(@)", "P(@)", "&mut @")
                if also and val not in ("P(@)", "Box::new(@)") or also: ts, val = ["A", "B"], "P(@)"
                q = s.asks(s.c("t", "(*t)", "t.deref()", "t"), b, "U" if "<U" in sig else "_", clones)
                if also and "+ Q" in sig or also and "+ S" in sig: q += s.ask("t", b2, "T", False)
                return f"fn g{sig} {{ {q} }} " + each(f"g({val});")
            sig, e, val = {"AsRef": (f"<U: {b}{cl}, T: AsRef<U>{also}>(mut t: T)", "t.as_ref()", "P(@)"), "Borrow": (f"<U: {b}{cl}, T: Borrow<U>>(mut t: T)", s.c("t.borrow()", "Borrow::<U>::borrow(&t)"), "@"), "Index": (f"<U: {b}{cl}, T: Index<usize, Output = U>>(mut t: T)", s.c("t[0]", "t.index(0)", "(&t)[0]"), s.c("vec![@]", "P(@)")),
                           "IntoIterator": s.c((f"<U: {b}{cl}, T: IntoIterator<Item = U>>(mut t: T)", "t.into_iter().next().unwrap()", s.c("vec![@]", "P(@)", "Some(@)", "[@, @]")), (f"<T: IntoIterator>(mut t: T) where T::Item: {b}{cl}", "t.into_iter().last().unwrap()", s.c("vec![@]", "P(@)", "[@]")), (f"<'a, T, U: {b}{cl} + 'a>(mut t: &'a T) where &'a T: IntoIterator<Item = &'a U>", "t.into_iter().next().unwrap()", "&vec![@]")),
                           "Iterator": s.c((f"<U: {b}{cl}, T: Iterator<Item = U>>(mut t: T)", s.c("t.next().unwrap()", "t.map(|x| x).last().unwrap()", "t.by_ref().next().unwrap()"), "vec![@, @].into_iter()"), (f"(t: &mut dyn Iterator<Item = impl {b}{cl}>)", "t.next().unwrap()", "&mut vec![@, @].into_iter()")), "Into": (f"<U: {b}{cl}, T: Into<U>>(mut t: T, _: Option<U>)", "Into::<U>::into(t)", "@, None"),
                           "Fn": (f"<U: {b}{cl}, T: Fn(i32) -> U>(mut t: T)", "t(1)", "|_| @")}[tr]
            if s.r.random() < .4 and tr == "IntoIterator": return f"fn g{sig} {{ for mut y in t {{ {s.asks('y', b, '_', clones)} }} }} " + each(f"g({val});")
            return f"fn g{sig} {{ {s.ask(e, b, 'U' if 'U:' in sig else '_', clones)} }} " + each(f"g({val});")
        if k in (11, 12): # What std's traits give, next to the type's own of the same name
            std = s.c("copy", "ord", "disp", "def", "add")
            ts = [t for t in REAL if std in REAL[t][1]]
            ts = s.r.sample(ts, min(3, len(ts)))
            e = {"copy": "t", "ord": s.c("t.clone().max(u.clone())", "u.clone().min(t.clone())", "std::cmp::max(t.clone(), u.clone())", "t.clone().clamp(t.clone(), u.clone())", "vec![t.clone(), u.clone()].into_iter().max().unwrap()", "*[&t, &u].iter().min().unwrap()"), "disp": "t", "def": s.c("T::default()", "Default::default()", "Option::<T>::None.unwrap_or_default()", "std::mem::take(&mut t)", "<T as Default>::default()"), "add": s.c("(t.clone() + u.clone())", "t.clone().add(u.clone())", "[t.clone(), u.clone()].into_iter().reduce(|a, b| a + b).unwrap()", "{ let z = t.clone() + u.clone(); z + t.clone() }")}[std]
            if e == "Default::default()": e = "{ let z: T = Default::default(); z }"
            more = {"ord": 'println!("{:?} {:?} {:?}", t.cmp(&u), t < u, t.partial_cmp(&u));', "disp": 'println!("{} {} {:?}", t, u.to_string(), format!("{t}"));', "add": 'println!("{:?}", t.clone() + u.clone());'}.get(std, "") if s.r.random() < .6 else ""
            order = s.c(f"{b} + Clone + Debug + {STDS[std].format(T='T')}", f"Debug + Clone + {STDS[std].format(T='T')} + {b}")
            return f"fn g<T: {order}>(mut t: T, mut u: T) {{ {more} {s.asks(e, b)} {s.ask('t', b)} }} " + each("g(@, @);")
        if k in (13, 14): # `dyn`
            q = b.split(" + ")[0]
            form, val = s.c(("&dyn {}", "&@"), ("Box<dyn {}>", "Box::new(@)"), ("&mut dyn {}", "&mut @"), ("Rc<dyn {}>", "Rc::new(@)"), ("P<Box<dyn {}>>", "P(Box::new(@))"), ("&Box<dyn {}>", "&(Box::new(@) as Box<dyn {}>)"), ("Vec<Box<dyn {}>>", "vec![Box::new(@)]"))
            e = "t[0]" if "Vec" in form else "t"
            return f"fn g(mut t: {form.format(q)}) {{ {' '.join(s.ask(e, q, '_', False) for _ in range(3))} }} " + each(f"g({val.replace('{}', q)});")
        if k in (15, 16, 17): # methods of a generic type, and of a trait for every T
            if k == 17: return f"trait Z {{ fn z(&mut self); }} impl<T: {b}{cl}> Z for T {{ fn z(&mut self) {{ let mut t = self; {s.asks('t', b, 'T', clones)} }} }} " + each("{ let mut y = @; y.z(); Z::z(&mut y); }")
            own = s.c(*s.names)
            return f"struct V<T> {{ t: T, v: Vec<T>, len: i8 }} impl<T: {b}{cl}> V<T> {{ {s.method(own, '&self', 'OWN V.' + own)} fn go(&mut self) {{ {s.asks('self.t', b, 'T', clones)} {s.asks('self.v[0]', b, 'T', clones)} {s.ask('self.v.iter_mut().next().unwrap()', b, 'T', clones)} }} }} " + each("V { t: @, v: vec![@, @], len: 1 }.go();")
        if k == 18: # by the number of something
            return f"fn g<const N: usize, T: {b}{cl}>(mut t: [T; N]) {{ {s.asks('t[N - 1]', b, 'T', clones)} for y in &t {{ {s.asks('y', b, 'T', False)} }} println!(\"{{}}\", t.len()); }} " + each("g([@, @]); g([@]);")
        if k == 19: # fields through pointers
            f = s.c("len", "name", "first")
            return f"fn g<T: Deref<Target = A>{s.c('', ' + ' + b2)}>(mut t: T) {{ println!(\"{{:?}} {{:?}}\", t.{f}, (*t).len); }} g(P(mka(4))); fn h<T: DerefMut<Target = A>>(mut t: T) {{ t.{f} += 1; println!(\"{{:?}}\", *t); }} h(P(mka(4))); h(Box::new(mka(5)));"
        if k == 20: # an L is a list by its Deref and counts down by itself
            n = s.c("len()", "first()", "last()", "iter().count()", "count()", "is_empty()", "get(1)", "contains(&mka(1))", "iter().next()", "nth(1)", "next()", "to_vec()", "size_hint()", "map(|x| x.len).collect::<Vec<_>>()", "iter().map(|x| x.len).collect::<Vec<_>>()")
            bb = s.c("Iterator<Item = A> + Deref<Target = Vec<A>>", "Deref<Target = Vec<A>>", "Iterator<Item = A>", "ExactSizeIterator<Item = A>", "Deref<Target = Vec<A>> + ExactSizeIterator<Item = A>", "Deref<Target = Vec<A>> + " + b2, "Iterator<Item = A> + " + b2)
            return f"fn g<T: {bb}>(mut t: T) {{ println!(\"{{:?}}\", t.{n}); }} g(L(vec![mka(4), mka(1)], 5));" + s.c("", f" fn h(mut t: impl {bb}) {{ println!(\"{{:?}}\", t.{n}); }} h(L(vec![mka(4)], 3));")
        if k == 21: # through two functions, and two parameters with the same names
            return f"fn g<T: {b}{cl}, U: {b2}{cl}>(mut t: T, mut u: U) {{ {s.asks('t', b, 'T', clones)} {s.asks('u', b2, 'U', clones)} }} fn h<T: {b}{cl} + {b2}>(mut t: T, mut u: T) {{ g(t, u) }} " + each("h(@, @);")
        if k == 22: # with a trait bound on a reference
            return f"fn g<T: {b}{cl}>(mut t: T) {{ let f = |mut x: {s.c('T', 'T', '&T')}| {{ {s.asks('x', b, 'T', False)} }}; f({s.c('t', '&t', 't')}); }} " + each("g(@);")
        t, u = ts[:2] # a real type, of which everything is known
        if k > 23: return f"let mut t = {s.make(t)}; " + " ".join(s.ask("t", b, t, True) for _ in range(3))
        q, n, r = s.r.choice(s.has(b))
        return f'let mut t = {s.make(t)}; println!("{{:?}}", t.{n}({NAMES[n]})); let mut t = {s.make(t)}; println!("{{:?}}", {q}::{n}({dict([("&self", "&"), ("&mut self", "&mut "), ("self", "")])[r]}t{", " * bool(NAMES[n])}{NAMES[n]}));'

    def prog(s):
        out = [f"// edition: {s.edition}\n"] + s.head()
        n = 40
        for i in range(n): out.append(f"fn f{i}() {{ {s.one()} }}\n")
        out.append("fn main() {\n" + "".join(f'  println!("f{i}: "); f{i}();\n' for i in range(n)) + "}\n")
        return "".join(out)
