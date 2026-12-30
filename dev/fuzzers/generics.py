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
