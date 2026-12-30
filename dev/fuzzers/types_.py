"""What types are called, and which of them are the same: random ones out of pointers, functions with all kinds of lifetimes, trait
objects, tuples and lists, each next to others that differ in little: another `for<..>`, `mut` for `const`, one Send more.

A line says the name of a type and which of the types before it is the same. rustc cuts out what is no type. The types also stand
where a type parameter does, in an alias, and in an `Any`.
"""
import random

HEAD = """#![allow(warnings)]
use std::any::{type_name, Any, TypeId}; use std::borrow::Cow; use std::fmt::Debug; use std::marker::PhantomData; use std::pin::Pin;
trait T0 {} trait T1<'a> {} trait T2<'a, 'b, X: ?Sized> { type A; } trait T3<X: ?Sized> {}
struct S0; struct S1<'a>(&'a u8); struct S2<'a, 'b: 'a, X: ?Sized>(&'a u8, &'b X); struct W<X: ?Sized>(PhantomData<X>); struct N<const K: usize, const B: bool>;
enum E<'a, X> { A(&'a X), B } type Al0<'a> = &'a str; type Al1<'a, X> = fn(&'a X, X) -> &'a X; type Al2<X> = (X, fn(X, &X)); type Al3<'a> = Box<dyn T1<'a> + 'a>;
static SEEN: std::sync::Mutex<Vec<TypeId>> = std::sync::Mutex::new(Vec::new());
fn seen(id: TypeId) -> usize { let mut all = SEEN.lock().unwrap(); all.push(id); all.iter().position(|x| *x == id).unwrap() }
fn show<X: ?Sized + 'static>() -> String { format!("{} {}", type_name::<X>(), seen(TypeId::of::<X>())) }
fn inside<X: 'static>() -> String { format!("{} | {} | {}", show::<fn(&X) -> W<X>>(), show::<Al2<Option<X>>>(), show::<dyn T3<X>>()) }
fn object<X: 'static>() -> Box<dyn Any> { Box::new(PhantomData::<X>) }
fn is<X: 'static, Y: 'static>() -> bool { object::<X>().is::<PhantomData<Y>>() && object::<Y>().downcast_ref::<PhantomData<X>>().is_some() }
fn main() {
"""


class Types:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.names = 0

    def c(s, *a): return s.r.choice(a)

    # `lives`: what may be written for a lifetime here. A `_` stands for one that is left out.
    def life(s, lives): return s.r.choice(lives)
    def ref(s, lives):
        l = s.life(lives)
        return "&" if l == "_" else f"&{l} "

    def sized(s, d, lives):
        k = s.r.randrange(20) if d > 0 else s.r.randrange(4)
        t = lambda: s.sized(d - 1, lives)
        u = lambda: s.unsized(d - 1, lives) if s.r.random() < 0.4 else t()
        given = lambda n: ", ".join("'_" if (l := s.life(lives)) == "_" else l for _ in range(n))
        if k < 3: return s.c("u8", "()", "bool", "String", "S0", "char", "N<3, true>", "N<0, false>")
        if k == 3: return f"{s.ref(lives)}{s.c('str', 'u8', '[u8]', 'S0')}"
        if k < 6: return f"{s.ref(lives)}{s.c('', '', 'mut ')}{s.wrapped(u())}"
        if k < 8: return f"*{s.c('const', 'mut')} {s.wrapped(u())}"
        if k == 8: return f"({t()}, {t()})"
        if k == 9: return s.c(f"({t()},)", f"[{t()}; {s.c(0, 2)}]", f"Vec<{t()}>")
        if k == 10: return f"Option<{t()}>"
        if k == 11: return f"S1<{given(1)}>" if s.r.random() < 0.8 else "S1"
        if k == 12: return s.c(f"S2<{given(2)}, {u()}>", f"E<{given(1)}, {t()}>", f"Cow<{given(1)}, str>")
        if k == 13: return s.c(f"Al0<{given(1)}>", f"Al1<{given(1)}, {t()}>", f"Al2<{t()}>", f"Al3<{given(1)}>")
        if k == 14: return f"W<{u()}>"
        if k == 15: return f"Box<{u()}>"
        if k == 16: return s.c(f"Pin<Box<{u()}>>", f"Pin<{s.ref(lives)}mut {t()}>")
        return s.function(d, lives)

    # Bounds need brackets behind a `&` or `*`.
    def wrapped(s, t): return f"({t})" if t.startswith("dyn ") and " + " in t else t

    def unsized(s, d, lives):
        k = s.r.randrange(4)
        if k == 0: return s.c("str", f"[{s.sized(d, lives)}]")
        return s.object(d, lives)

    # A `for<..>` with one or two names, and what may be written inside of it.
    def binder(s, lives, left_out):
        n = s.c(0, 0, 1, 1, 2)
        new = []
        for _ in range(n): s.names += 1; new.append(f"'l{s.names}")
        old = [l for l in lives if l != "_"]
        return f"for<{', '.join(new)}> " if new else "", old + new * 3 + (["_"] if left_out else [])

    def function(s, d, lives):
        bound, inner = s.binder(lives, True)
        args = [s.sized(d - 1, inner) for _ in range(s.r.randrange(4))]
        ret = "" if s.r.random() < 0.4 else " -> " + ("!" if s.r.random() < 0.1 else s.sized(d - 1, inner))
        how = s.c("", "", "", "unsafe ", 'extern "C" ', 'unsafe extern "C" ')
        more = ", ..." if '"C"' in how and args and s.r.random() < 0.3 else ""
        return f"{bound}{how}fn({', '.join(args)}{more}){ret}"

    def object(s, d, lives):
        k = s.r.randrange(9)
        if k < 3:
            bound, inner = s.binder(lives, True)
            args = [s.sized(d - 1, inner) for _ in range(s.r.randrange(3))]
            t = f"{bound}{s.c('Fn', 'FnMut', 'FnOnce')}({', '.join(args)})" + ("" if s.r.random() < 0.5 else " -> " + s.sized(d - 1, inner))
        elif k == 3: return "dyn " + " + ".join(s.r.sample(["Send", "Sync", "Unpin"], s.r.randrange(1, 4)))
        elif k == 4: t = s.c("T0", "Debug", "std::error::Error", "Any")
        else:
            bound, inner = s.binder(lives, False)
            inner = inner or ["'static"]
            l = lambda: s.life(inner)
            t = bound + s.c(f"T1<{l()}>", f"T2<{l()}, {l()}, {s.sized(d - 1, inner)}, A = {s.sized(d - 1, inner)}>", f"T3<{s.sized(d - 1, inner)}>", f"T3<{s.ref(inner)}u8>")
        also = s.r.sample(["Send", "Sync", "Unpin"], s.c(0, 0, 0, 1, 2)) + (["'static"] if s.r.random() < 0.15 else [])
        return "dyn " + " + ".join([t] + also)

    # The same with something small changed, or nothing but the names of lifetimes.
    def near(s, t):
        swaps = [("*const", "*mut"), ("*mut", "*const"), (" + Send", ""), ("dyn Fn(", "dyn FnMut("), ("unsafe ", ""), ('extern "C" ', ""), ("&'static ", "&"),
                 (" -> !", ""), ("&mut ", "&"), ("Send + Sync", "Sync + Send"), ("Pin<", "Option<"), (", ...", ""), ("u8", "&u8"), (", true>", ", false>")]
        for a, b in s.r.sample(swaps, len(swaps)):
            if a in t: return t.replace(a, b, 1)
        return t

    def renamed(s, t):
        for i in range(s.names, 0, -1): t = t.replace(f"'l{i}>", f"'r{i}>").replace(f"'l{i},", f"'r{i},").replace(f"'l{i} ", f"'r{i} ")
        return t

    def prog(s):
        out = [HEAD]
        all = []
        for _ in range(9):
            t = s.sized(3, ["'static"]) if s.r.random() < 0.75 else s.unsized(3, ["'static"])
            all += [t, s.near(t), s.renamed(t)]
        s.r.shuffle(all)
        for t in all: out.append(f'    println!("{{}}", show::<{t}>());\n')
        for t in s.r.sample(all, 5): out.append(f'    println!("{{}}", inside::<{t}>());\n')
        for _ in range(8):
            a = s.r.choice(all)
            out.append(f'    println!("{{}} {{:?}}", is::<{a}, {s.c(s.near(a), s.renamed(a))}>(), PhantomData::<{a}>);\n')
        return "".join(out) + "}\n"
